# Записи 1697001–1698000

[По модулям](README.md) · [Предыдущий том](symbols-1697.md) · [Следующий том](symbols-1699.md)

<a id="sym-1697001"></a>

## boost::msm::back::dispatch_table::default_init_cell::default_init_cell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/dispatch_table.hpp, строка 284 · function

```
boost::msm::back::dispatch_table::default_init_cell::default_init_cell(dispatch_table * self_,cell * tofill_entries_)
```

AST · строки 284–286

```
285 Инициализирует — : self(self_),tofill_entries(tofill_entries_)
286 Пустое тело функции.
```

<a id="sym-1697002"></a>

## boost::msm::back::dispatch_table::default_init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/dispatch_table.hpp, строка 289 · function

```
::boost::enable_if<typename has_state_delayed_event<State,Event>::type,void>::type boost::msm::back::dispatch_table::default_init_cell::operator ()(boost::msm::wrap<State> const &,boost::msm::back::dummy<0>=0)
```

AST с фрагментами · строки 289–295

```
291 Операция — typedef typename create_stt<Fsm>::type stt;
292 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,State>::value))
292 Операция — ;
293 Объявляет — cell call_no_transition = &Fsm::defer_transition;
294 Записывает в tofill_entries[state_id+1] значение call_no_transition
```

<a id="sym-1697003"></a>

## boost::msm::back::dispatch_table::default_init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/dispatch_table.hpp, строка 303 · function

```
boost::msm::back::dispatch_table::default_init_cell::operator ()(boost::msm::wrap<State> const &,boost::msm::back::dummy<1>=0)
```

AST с фрагментами · строки 303–309

```
305 Операция — typedef typename create_stt<Fsm>::type stt;
306 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,State>::value))
306 Операция — ;
307 Объявляет — cell call_no_transition = &Fsm::call_no_transition;
308 Записывает в tofill_entries[state_id+1] значение call_no_transition
```

<a id="sym-1697004"></a>

## boost::msm::back::dispatch_table::default_init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/dispatch_table.hpp, строка 318 · function

```
boost::msm::back::dispatch_table::default_init_cell::operator ()(boost::msm::wrap<State> const &,boost::msm::back::dummy<2>=0)
```

AST · строки 318–322

```
320 Объявляет — cell call_no_transition = &Fsm::call_no_transition_internal;
321 Записывает в tofill_entries[0] значение call_no_transition
```

<a id="sym-1697005"></a>

## boost::msm::back::dispatch_table::default_init_cell::default_init_cell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/dispatch_table.hpp, строка 333 · function

```
boost::msm::back::dispatch_table::default_init_cell::default_init_cell(dispatch_table * self_,cell * tofill_entries_)
```

AST · строки 333–335

```
334 Инициализирует — : self(self_),tofill_entries(tofill_entries_)
335 Пустое тело функции.
```

<a id="sym-1697006"></a>

## boost::msm::back::dispatch_table::default_init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/dispatch_table.hpp, строка 344 · function

```
::boost::disable_if<typename::boost::is_same<State,Fsm>::type,void>::type boost::msm::back::dispatch_table::default_init_cell::operator ()(boost::msm::wrap<State> const &,boost::msm::back::dummy<0>=0)
```

AST с фрагментами · строки 344–350

```
346 Операция — typedef typename create_stt<Fsm>::type stt;
347 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,State>::value))
347 Операция — ;
348 Объявляет — cell call_no_transition = &Fsm::default_eventless_transition;
349 Записывает в tofill_entries[state_id+1] значение call_no_transition
```

<a id="sym-1697007"></a>

## boost::msm::back::dispatch_table::default_init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/dispatch_table.hpp, строка 356 · function

```
::boost::enable_if<typename::boost::is_same<State,Fsm>::type,void>::type boost::msm::back::dispatch_table::default_init_cell::operator ()(boost::msm::wrap<State> const &,boost::msm::back::dummy<1>=0)
```

AST · строки 356–360

```
358 Объявляет — cell call_no_transition = &Fsm::default_eventless_transition;
359 Записывает в tofill_entries[0] значение call_no_transition
```

<a id="sym-1697008"></a>

## boost::msm::back::dispatch_table::dispatch_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/dispatch_table.hpp, строка 367 · function

```
boost::msm::back::dispatch_table::dispatch_table()
```

AST · строки 367–423

```
370 Вызывает ::boost::mpl::for_each<typename generate_state_set<Stt>::type, boost::msm::wrap< ::boost::mpl::placeholders::_1> > (default_init_cell<Event>(this,entries))
377 Операция — typedef typename ::boost::mpl::reverse_fold< // filter on event ::boost::mpl::filter_view <Stt, boost::mpl::or_< ::boost::is_base_of<transition_event< ::boost::mpl::placeholders::_>, Event>, ::boost::msm::is_kleene_event<transition_event< ::boost::mpl::placeholders::_> > > >, // build a map ::boost::mpl::map<>, ::boost::mpl::if_< // if we already have a row on this source state ::boost::mpl::has_key< ::boost::mpl::placeholders::_1, transition_source_type< ::boost::mpl::placeholders::_2> >, // insert a new element in the value type ::boost::mpl::insert< ::boost::mpl::placeholders::_1, ::boost::mpl::pair<transition_source_type< ::boost::mpl::placeholders::_2>, ::boost::mpl::push_back< ::boost::mpl::at< ::boost::mpl::placeholders::_1, transition_source_type< ::boost::mpl::placeholders::_2> >, change_frow_event< ::boost::mpl::placeholders::_2 > > > >, // first row on this source state, make a vector with 1 element ::boost::mpl::insert< ::boost::mpl::placeholders::_1, ::boost::mpl::pair<transition_source_type< ::boost::mpl::placeholders::_2>, make_vector< change_frow_event< ::boost::mpl::placeholders::_2> > > > > >::type map_of_row_seq;
408 Операция — typedef typename ::boost::mpl::fold< map_of_row_seq,::boost::mpl::vector0<>, ::boost::mpl::if_< ::boost::mpl::greater< ::boost::mpl::size< ::boost::mpl::second< ::boost::mpl::placeholders::_2> >, ::boost::mpl::int_<1> >, // we need row chaining ::boost::mpl::push_back< ::boost::mpl::placeholders::_1, make_chain_row_from_map_entry< ::boost::mpl::placeholders::_2> >, // just one row, no chaining, we rebuild the row like it was before ::boost::mpl::push_back< ::boost::mpl::placeholders::_1, get_first_element_pair_second< ::boost::mpl::placeholders::_2> > > >::type chained_rows;
422 Вызывает ::boost::mpl::for_each<chained_rows>(init_cell(this))
```

<a id="sym-1697009"></a>

## boost::msm::back::dispatch_table::instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/dispatch_table.hpp, строка 426 · function

```
const dispatch_table & boost::msm::back::dispatch_table::instance()
```

Границы Ctags · строки 426–429

```
427 Объявляет — static dispatch_table table;
428 Возвращает table
```

<a id="sym-1697010"></a>

## boost::msm::back::process_any_event_helper::process_any_event_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 33 · function

```
boost::msm::back::process_any_event_helper::process_any_event_helper(msm::back::HandledEnum & res_,Fsm * self_,::boost::any any_event_)
```

AST · строки 33–34

```
33 Инициализирует — : res(res_),self(self_),any_event(any_event_),finished(false)
34 Пустое тело функции.
```

<a id="sym-1697011"></a>

## boost::msm::back::process_any_event_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 36 · function

```
void boost::msm::back::process_any_event_helper::operator ()(boost::msm::wrap<Event> const &)
```

AST · строки 36–43

```
38 Если ( ! finished && ::boost::any_cast<Event>(&any_event)!=0)
40   Записывает в finished значение true
41   Записывает в res значение self->process_event_internal(::boost::any_cast<Event>(any_event))
```

<a id="sym-1697012"></a>

## boost::msm::back::dispatch_table::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 88 · prototype

```
boost::msm::back::dispatch_table::BOOST_STATIC_CONSTANT(int,max_state=(::boost::mpl::size<state_list>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1697013"></a>

## boost::msm::back::dispatch_table::chain_row::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 92 · function

```
HandledEnum boost::msm::back::dispatch_table::chain_row::operator ()(Fsm & fsm,int region,int state,Event const & evt) const
```

AST · строки 92–107

```
94 Объявляет — HandledEnum res = HANDLED_FALSE;
95 Объявляет — typename std::deque<cell>::const_iterator it = one_state.begin();
96 Цикл с условием — while (it != one_state.end() && (res != HANDLED_TRUE && res != HANDLED_DEFERRED ))
98   Объявляет — HandledEnum handled = (*it)(fsm,region,state,evt);
100   Если ((HANDLED_FALSE==handled) && (HANDLED_GUARD_REJECT==res) )
101     Записывает в res значение HANDLED_GUARD_REJECT
102   Иначе
103     Записывает в res значение handled
104   Операция — ++it
106 Возвращает res
```

<a id="sym-1697014"></a>

## boost::msm::back::dispatch_table::call_submachine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 111 · function

```
HandledEnum boost::msm::back::dispatch_table::call_submachine(Fsm & fsm,int,int,Event const & evt)
```

AST · строки 111–114

```
113 Возвращает (fsm.template get_state<TransitionState&>()).process_any_event( ::boost::any(evt))
```

<a id="sym-1697015"></a>

## boost::msm::back::dispatch_table::init_cell::init_cell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 119 · function

```
boost::msm::back::dispatch_table::init_cell::init_cell(dispatch_table * self_)
```

AST · строки 119–121

```
120 Инициализирует — : self(self_)
121 Пустое тело функции.
```

<a id="sym-1697016"></a>

## boost::msm::back::dispatch_table::init_cell::init_event_base_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 127 · function

```
::boost::disable_if<typename::boost::is_same<typename Transition::current_state_type,Fsm>::type,void>::type boost::msm::back::dispatch_table::init_cell::init_event_base_case(Transition const &,::boost::mpl::true_ const &) const
```

AST с фрагментами · строки 127–133

```
129 Операция — typedef typename create_stt<Fsm>::type stt;
130 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,typename Transition::current_state_type>::value))
131 Операция — ;
132 Вызывает self->entries[state_id+1].one_state.push_front(reinterpret_cast<cell>(&Transition::execute))
```

<a id="sym-1697017"></a>

## boost::msm::back::dispatch_table::init_cell::init_event_base_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 138 · function

```
::boost::enable_if<typename::boost::is_same<typename Transition::current_state_type,Fsm>::type,void>::type boost::msm::back::dispatch_table::init_cell::init_event_base_case(Transition const &,::boost::mpl::true_ const &) const
```

AST · строки 138–141

```
140 Вызывает self->entries[0].one_state.push_front(reinterpret_cast<cell>(&Transition::execute))
```

<a id="sym-1697018"></a>

## boost::msm::back::dispatch_table::init_cell::init_event_base_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 148 · function

```
::boost::disable_if<typename::boost::is_same<typename Transition::current_state_type,Fsm>::type,void>::type boost::msm::back::dispatch_table::init_cell::init_event_base_case(Transition const &,::boost::mpl::false_ const &) const
```

AST с фрагментами · строки 148–154

```
150 Операция — typedef typename create_stt<Fsm>::type stt;
151 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,typename Transition::current_state_type>::value))
152 Операция — ;
153 Вызывает self->entries[state_id+1].one_state.push_front(&Transition::execute)
```

<a id="sym-1697019"></a>

## boost::msm::back::dispatch_table::init_cell::init_event_base_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 159 · function

```
::boost::enable_if<typename::boost::is_same<typename Transition::current_state_type,Fsm>::type,void>::type boost::msm::back::dispatch_table::init_cell::init_event_base_case(Transition const &,::boost::mpl::false_ const &) const
```

AST · строки 159–162

```
161 Вызывает self->entries[0].one_state.push_front(&Transition::execute)
```

<a id="sym-1697020"></a>

## boost::msm::back::dispatch_table::init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 166 · function

```
::boost::enable_if<typename has_not_real_row_tag<Transition>::type,void>::type boost::msm::back::dispatch_table::init_cell::operator ()(Transition const &,boost::msm::back::dummy<0>=0) const
```

AST · строки 166–169

```
167 Пустое тело функции.
```

<a id="sym-1697021"></a>

## boost::msm::back::dispatch_table::init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 172 · function

```
::boost::disable_if<typename has_not_real_row_tag<Transition>::type,void>::type boost::msm::back::dispatch_table::init_cell::operator ()(Transition const & tr,boost::msm::back::dummy<1>=0) const
```

AST · строки 172–178

```
175 Вызывает init_event_base_case(tr, ::boost::mpl::bool_< ::boost::is_base_of<typename Transition::transition_event,Event>::type::value>() )
```

<a id="sym-1697022"></a>

## boost::msm::back::dispatch_table::default_init_cell::default_init_cell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 189 · function

```
boost::msm::back::dispatch_table::default_init_cell::default_init_cell(dispatch_table * self_,chain_row * tofill_entries_)
```

AST · строки 189–191

```
190 Инициализирует — : self(self_),tofill_entries(tofill_entries_)
191 Пустое тело функции.
```

<a id="sym-1697023"></a>

## boost::msm::back::dispatch_table::default_init_cell::helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 198 · function

```
void boost::msm::back::dispatch_table::default_init_cell::helper::execute(boost::msm::wrap<State> const &,chain_row * tofill)
```

AST с фрагментами · строки 198–204

```
200 Операция — typedef typename create_stt<Fsm>::type stt;
201 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,State>::value))
201 Операция — ;
202 Объявляет — cell call_no_transition = &Fsm::defer_transition;
203 Вызывает tofill[state_id+1].one_state.push_back(call_no_transition)
```

<a id="sym-1697024"></a>

## boost::msm::back::dispatch_table::default_init_cell::helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 209 · function

```
void boost::msm::back::dispatch_table::default_init_cell::helper::execute(boost::msm::wrap<State> const &,chain_row * tofill)
```

AST с фрагментами · строки 209–215

```
211 Операция — typedef typename create_stt<Fsm>::type stt;
212 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,State>::value))
212 Операция — ;
213 Объявляет — cell call_no_transition = &Fsm::defer_transition;
214 Вызывает tofill[state_id+1].one_state.push_back(call_no_transition)
```

<a id="sym-1697025"></a>

## boost::msm::back::dispatch_table::default_init_cell::helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 224 · function

```
::boost::enable_if<typename::boost::is_same<State,Fsm>::type,void>::type boost::msm::back::dispatch_table::default_init_cell::helper::execute(boost::msm::wrap<State> const &,chain_row * tofill,boost::msm::back::dummy<0>=0)
```

AST · строки 224–229

```
227 Объявляет — cell call_no_transition_internal = &Fsm::call_no_transition;
228 Вызывает tofill[0].one_state.push_front(call_no_transition_internal)
```

<a id="sym-1697026"></a>

## boost::msm::back::dispatch_table::default_init_cell::helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 235 · function

```
::boost::disable_if<typename::boost::is_same<State,Fsm>::type,void>::type boost::msm::back::dispatch_table::default_init_cell::helper::execute(boost::msm::wrap<State> const &,chain_row * tofill,boost::msm::back::dummy<1>=0)
```

AST с фрагментами · строки 235–241

```
237 Операция — typedef typename create_stt<Fsm>::type stt;
238 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,State>::value))
238 Операция — ;
239 Объявляет — cell call_no_transition = &call_submachine< State >;
240 Вызывает tofill[state_id+1].one_state.push_front(call_no_transition)
```

<a id="sym-1697027"></a>

## boost::msm::back::dispatch_table::default_init_cell::helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 246 · function

```
void boost::msm::back::dispatch_table::default_init_cell::helper::execute(boost::msm::wrap<State> const &,chain_row * tofill)
```

AST с фрагментами · строки 246–252

```
248 Операция — typedef typename create_stt<Fsm>::type stt;
249 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,State>::value))
249 Операция — ;
250 Объявляет — cell call_no_transition = &Fsm::call_no_transition;
251 Вызывает tofill[state_id+1].one_state.push_back(call_no_transition)
```

<a id="sym-1697028"></a>

## boost::msm::back::dispatch_table::default_init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 255 · function

```
void boost::msm::back::dispatch_table::default_init_cell::operator ()(boost::msm::wrap<State> const & s)
```

AST · строки 255–259

```
257 Вызывает helper<has_state_delayed_event<State,Event>::type::value, is_composite_state<State>::type::value>::execute(s,tofill_entries)
```

<a id="sym-1697029"></a>

## boost::msm::back::dispatch_table::default_init_cell::default_init_cell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 270 · function

```
boost::msm::back::dispatch_table::default_init_cell::default_init_cell(dispatch_table * self_,chain_row * tofill_entries_)
```

AST · строки 270–272

```
271 Инициализирует — : self(self_),tofill_entries(tofill_entries_)
272 Пустое тело функции.
```

<a id="sym-1697030"></a>

## boost::msm::back::dispatch_table::default_init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 277 · function

```
void boost::msm::back::dispatch_table::default_init_cell::operator ()(boost::msm::wrap<State> const &)
```

AST с фрагментами · строки 277–283

```
279 Операция — typedef typename create_stt<Fsm>::type stt;
280 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,State>::value))
280 Операция — ;
281 Объявляет — cell call_no_transition = &Fsm::default_eventless_transition;
282 Вызывает tofill_entries[state_id+1].one_state.push_back(call_no_transition)
```

<a id="sym-1697031"></a>

## boost::msm::back::dispatch_table::dispatch_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 291 · function

```
boost::msm::back::dispatch_table::dispatch_table()
```

AST · строки 291–304

```
294 Вызывает ::boost::mpl::for_each< ::boost::mpl::filter_view< Stt, ::boost::is_base_of<transition_event< ::boost::mpl::placeholders::_>, Event> > > (init_cell(this))
299 Вызывает ::boost::mpl::for_each< typename generate_state_set<Stt>::type, boost::msm::wrap< ::boost::mpl::placeholders::_1> > (default_init_cell<Event>(this,entries))
```

<a id="sym-1697032"></a>

## boost::msm::back::dispatch_table::instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/favor_compile_time.hpp, строка 307 · function

```
const dispatch_table & boost::msm::back::dispatch_table::instance()
```

Границы Ctags · строки 307–310

```
308 Объявляет — static dispatch_table table;
309 Возвращает table
```

<a id="sym-1697033"></a>

## boost::msm::back::NoHistoryImpl::NoHistoryImpl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 26 · function

```
boost::msm::back::NoHistoryImpl::NoHistoryImpl()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1697034"></a>

## boost::msm::back::NoHistoryImpl::~NoHistoryImpl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 27 · function

```
boost::msm::back::NoHistoryImpl::~NoHistoryImpl()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1697035"></a>

## boost::msm::back::NoHistoryImpl::set_initial_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 28 · function

```
void boost::msm::back::NoHistoryImpl::set_initial_states(int * const initial_states)
```

AST · строки 28–32

```
30 Цикл — for (int i=0;i<NumberOfRegions;++i)
31   Записывает в m_initialStates[i] значение initial_states[i]
```

<a id="sym-1697036"></a>

## boost::msm::back::NoHistoryImpl::history_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 33 · function

```
void boost::msm::back::NoHistoryImpl::history_exit(int * const)
```

AST · строки 33–36

```
34 Пустое тело функции.
```

<a id="sym-1697037"></a>

## boost::msm::back::NoHistoryImpl::history_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 39 · function

```
const int * boost::msm::back::NoHistoryImpl::history_entry(Event const &)
```

AST · строки 39–43

```
42 Возвращает m_initialStates
```

<a id="sym-1697038"></a>

## boost::msm::back::NoHistoryImpl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 44 · function

```
NoHistoryImpl<NumberOfRegions> & boost::msm::back::NoHistoryImpl::operator =(NoHistoryImpl<NumberOfRegions> const & rhs)
```

Границы Ctags · строки 44–51

```
46 Цикл — for (int i=0; i<NumberOfRegions;++i)
48   Записывает в m_initialStates[i] значение rhs.m_initialStates[i]
50 Возвращает *this
```

<a id="sym-1697039"></a>

## boost::msm::back::NoHistoryImpl::process_deferred_events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 54 · function

```
bool boost::msm::back::NoHistoryImpl::process_deferred_events(Event const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-1697040"></a>

## boost::msm::back::NoHistoryImpl::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 59 · function

```
void boost::msm::back::NoHistoryImpl::serialize(Archive & ar,const unsigned int)
```

AST · строки 59–62

```
61 Объявляет — ar & m_initialStates;
```

<a id="sym-1697041"></a>

## boost::msm::back::AlwaysHistoryImpl::AlwaysHistoryImpl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 72 · function

```
boost::msm::back::AlwaysHistoryImpl::AlwaysHistoryImpl()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1697042"></a>

## boost::msm::back::AlwaysHistoryImpl::~AlwaysHistoryImpl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 73 · function

```
boost::msm::back::AlwaysHistoryImpl::~AlwaysHistoryImpl()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1697043"></a>

## boost::msm::back::AlwaysHistoryImpl::set_initial_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 74 · function

```
void boost::msm::back::AlwaysHistoryImpl::set_initial_states(int * const initial_states)
```

AST · строки 74–78

```
76 Цикл — for (int i=0;i<NumberOfRegions;++i)
77   Записывает в m_initialStates[i] значение initial_states[i]
```

<a id="sym-1697044"></a>

## boost::msm::back::AlwaysHistoryImpl::history_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 79 · function

```
void boost::msm::back::AlwaysHistoryImpl::history_exit(int * const current_states)
```

AST · строки 79–83

```
81 Цикл — for (int i=0;i<NumberOfRegions;++i)
82   Записывает в m_initialStates[i] значение current_states[i]
```

<a id="sym-1697045"></a>

## boost::msm::back::AlwaysHistoryImpl::history_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 86 · function

```
const int * boost::msm::back::AlwaysHistoryImpl::history_entry(Event const &)
```

AST · строки 86–90

```
89 Возвращает m_initialStates
```

<a id="sym-1697046"></a>

## boost::msm::back::AlwaysHistoryImpl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 91 · function

```
AlwaysHistoryImpl<NumberOfRegions> & boost::msm::back::AlwaysHistoryImpl::operator =(AlwaysHistoryImpl<NumberOfRegions> const & rhs)
```

Границы Ctags · строки 91–98

```
93 Цикл — for (int i=0; i<NumberOfRegions;++i)
95   Записывает в m_initialStates[i] значение rhs.m_initialStates[i]
97 Возвращает *this
```

<a id="sym-1697047"></a>

## boost::msm::back::AlwaysHistoryImpl::process_deferred_events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 101 · function

```
bool boost::msm::back::AlwaysHistoryImpl::process_deferred_events(Event const &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–104

```
103 Возвращает true
```

<a id="sym-1697048"></a>

## boost::msm::back::AlwaysHistoryImpl::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 107 · function

```
void boost::msm::back::AlwaysHistoryImpl::serialize(Archive & ar,const unsigned int)
```

AST · строки 107–110

```
109 Объявляет — ar & m_initialStates;
```

<a id="sym-1697049"></a>

## boost::msm::back::ShallowHistoryImpl::ShallowHistoryImpl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 120 · function

```
boost::msm::back::ShallowHistoryImpl::ShallowHistoryImpl()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1697050"></a>

## boost::msm::back::ShallowHistoryImpl::~ShallowHistoryImpl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 121 · function

```
boost::msm::back::ShallowHistoryImpl::~ShallowHistoryImpl()
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1697051"></a>

## boost::msm::back::ShallowHistoryImpl::set_initial_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 122 · function

```
void boost::msm::back::ShallowHistoryImpl::set_initial_states(int * const initial_states)
```

AST · строки 122–129

```
124 Цикл — for (int i=0;i<NumberOfRegions;++i)
126   Записывает в m_currentStates[i] значение initial_states[i]
127   Записывает в m_initialStates[i] значение initial_states[i]
```

<a id="sym-1697052"></a>

## boost::msm::back::ShallowHistoryImpl::history_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 130 · function

```
void boost::msm::back::ShallowHistoryImpl::history_exit(int * const current_states)
```

AST · строки 130–134

```
132 Цикл — for (int i=0;i<NumberOfRegions;++i)
133   Записывает в m_currentStates[i] значение current_states[i]
```

<a id="sym-1697053"></a>

## boost::msm::back::ShallowHistoryImpl::history_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 137 · function

```
const int * boost::msm::back::ShallowHistoryImpl::history_entry(Event const &)
```

AST · строки 137–145

```
139 Если ( ::boost::mpl::contains<Events,Event>::value)
141   Возвращает m_currentStates
144 Возвращает m_initialStates
```

<a id="sym-1697054"></a>

## boost::msm::back::ShallowHistoryImpl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 146 · function

```
ShallowHistoryImpl<Events,NumberOfRegions> & boost::msm::back::ShallowHistoryImpl::operator =(ShallowHistoryImpl<Events,NumberOfRegions> const & rhs)
```

Границы Ctags · строки 146–154

```
148 Цикл — for (int i=0; i<NumberOfRegions;++i)
150   Записывает в m_initialStates[i] значение rhs.m_initialStates[i]
151   Записывает в m_currentStates[i] значение rhs.m_currentStates[i]
153 Возвращает *this
```

<a id="sym-1697055"></a>

## boost::msm::back::ShallowHistoryImpl::process_deferred_events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 157 · function

```
bool boost::msm::back::ShallowHistoryImpl::process_deferred_events(Event const &) const
```

AST · строки 157–160

```
159 Возвращает ::boost::mpl::contains<Events,Event>::value
```

<a id="sym-1697056"></a>

## boost::msm::back::ShallowHistoryImpl::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/history_policies.hpp, строка 162 · function

```
void boost::msm::back::ShallowHistoryImpl::serialize(Archive & ar,const unsigned int)
```

AST · строки 162–166

```
164 Объявляет — ar & m_initialStates;
165 Объявляет — ar & m_currentStates;
```

<a id="sym-1697057"></a>

## boost::msm::back::is_exit_state_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/metafunctions.hpp, строка 936 · function

```
boost::msm::back::is_exit_state_active(FSM & fsm)
```

AST · строки 936–945

```
938 Операция — typedef typename OwnerFct::type Composite;
940 Операция — typedef typename Composite::stt stt;
941 Объявляет — int state_id = get_state_id<stt,StateType>::type::value;
942 Объявляет — Composite& comp = fsm.template get_state<Composite&>();
943 Возвращает (std::find(comp.current_state(),comp.current_state()+Composite::nr_regions::value,state_id) !=comp.current_state()+Composite::nr_regions::value)
```

<a id="sym-1697058"></a>

## boost::msm::back::is_exit_state_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/metafunctions.hpp, строка 950 · function

```
boost::msm::back::is_exit_state_active(FSM &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 950–953

```
952 Возвращает false
```

<a id="sym-1697059"></a>

## boost::msm::back::mpl_graph_fsm_check::check_orthogonality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/mpl_graph_fsm_check.hpp, строка 26 · function

```
void boost::msm::back::mpl_graph_fsm_check::check_orthogonality()
```

AST с фрагментами · строки 26–32

```
28 Фрагмент с неоднозначным синтаксисом — BOOST_MPL_ASSERT_RELATION( ::boost::msm::back::check_regions_orthogonality<Fsm>::states_in_regions_raw, ==, ::boost::msm::back::check_regions_orthogonality<Fsm>::cumulated_states_in_regions_raw )
30 Операция — ;
```

<a id="sym-1697060"></a>

## boost::msm::back::mpl_graph_fsm_check::check_unreachable_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/mpl_graph_fsm_check.hpp, строка 36 · function

```
void boost::msm::back::mpl_graph_fsm_check::check_unreachable_states()
```

AST с фрагментами · строки 36–42

```
38 Фрагмент с неоднозначным синтаксисом — BOOST_MPL_ASSERT_RELATION( ::boost::msm::back::check_no_unreachable_state<Fsm>::states_in_fsm, ==, ::boost::msm::back::check_no_unreachable_state<Fsm>::cumulated_states_in_regions )
40 Операция — ;
```

<a id="sym-1697061"></a>

## boost::msm::back::no_fsm_check::check_orthogonality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/no_fsm_check.hpp, строка 24 · function

```
void boost::msm::back::no_fsm_check::check_orthogonality()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1697062"></a>

## boost::msm::back::no_fsm_check::check_unreachable_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/no_fsm_check.hpp, строка 28 · function

```
void boost::msm::back::no_fsm_check::check_unreachable_states()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1697063"></a>

## boost::msm::back::direct_entry_event::direct_entry_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 97 · function

```
boost::msm::back::direct_entry_event::direct_entry_event(Event const & evt)
```

AST · строки 97–97

```
97 Инициализирует — :m_event(evt)
97 Пустое тело функции.
```

<a id="sym-1697064"></a>

## boost::msm::back::state_machine::visitor_fct_helper::visitor_fct_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 212 · function

```
boost::msm::back::state_machine::visitor_fct_helper::visitor_fct_helper()
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-1697065"></a>

## boost::msm::back::state_machine::visitor_fct_helper::fill_visitors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 213 · function

```
void boost::msm::back::state_machine::visitor_fct_helper::fill_visitors(int)
```

AST · строки 213–215

```
214 Пустое тело функции.
```

<a id="sym-1697066"></a>

## boost::msm::back::state_machine::visitor_fct_helper::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 217 · function

```
void boost::msm::back::state_machine::visitor_fct_helper::insert(int,FCT)
```

AST · строки 217–219

```
218 Пустое тело функции.
```

<a id="sym-1697067"></a>

## boost::msm::back::state_machine::visitor_fct_helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 221 · function

```
void boost::msm::back::state_machine::visitor_fct_helper::execute(int,VISITOR)
```

AST · строки 221–223

```
222 Пустое тело функции.
```

<a id="sym-1697068"></a>

## boost::msm::back::state_machine::visitor_fct_helper::visitor_fct_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 230 · function

```
boost::msm::back::state_machine::visitor_fct_helper::visitor_fct_helper()
```

AST · строки 230–230

```
230 Инициализирует — :m_state_visitors()
230 Пустое тело функции.
```

<a id="sym-1697069"></a>

## boost::msm::back::state_machine::visitor_fct_helper::fill_visitors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 231 · function

```
void boost::msm::back::state_machine::visitor_fct_helper::fill_visitors(int number_of_states)
```

Передаёт управление m_state_visitors.resize с аргументами number_of_states. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает m_state_visitors.resize(number_of_states)
```

<a id="sym-1697070"></a>

## boost::msm::back::state_machine::visitor_fct_helper::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 236 · function

```
void boost::msm::back::state_machine::visitor_fct_helper::insert(int index,FCT fct)
```

AST · строки 236–239

```
238 Записывает в m_state_visitors[index] значение fct
```

<a id="sym-1697071"></a>

## boost::msm::back::state_machine::visitor_fct_helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 240 · function

```
void boost::msm::back::state_machine::visitor_fct_helper::execute(int index)
```

AST · строки 240–243

```
242 Объявляет — m_state_visitors[index]();
```

<a id="sym-1697072"></a>

## boost::msm::back::state_machine::deferred_msg_queue_helper::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 266 · function

```
void boost::msm::back::state_machine::deferred_msg_queue_helper::clear()
```

AST · строки 266–266

```
266 Пустое тело функции.
```

<a id="sym-1697073"></a>

## boost::msm::back::state_machine::deferred_msg_queue_helper::deferred_msg_queue_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 274 · function

```
boost::msm::back::state_machine::deferred_msg_queue_helper::deferred_msg_queue_helper()
```

AST · строки 274–274

```
274 Инициализирует — :m_deferred_events_queue(),m_cur_seq(0)
274 Пустое тело функции.
```

<a id="sym-1697074"></a>

## boost::msm::back::state_machine::deferred_msg_queue_helper::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 275 · function

```
void boost::msm::back::state_machine::deferred_msg_queue_helper::clear()
```

Передаёт управление m_deferred_events_queue.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает m_deferred_events_queue.clear()
```

<a id="sym-1697075"></a>

## boost::msm::back::state_machine::exit_pt::forward_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 333 · function

```
void boost::msm::back::state_machine::exit_pt::forward_event(ForwardEvent const & incomingEvent)
```

AST · строки 333–337

```
336 Вызывает ForwardHelper< ::boost::is_convertible<ForwardEvent,Event>::value>::helper(incomingEvent,m_forward)
```

<a id="sym-1697076"></a>

## boost::msm::back::state_machine::exit_pt::set_forward_fct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 338 · function

```
void boost::msm::back::state_machine::exit_pt::set_forward_fct(::boost::function<execute_return (Event const &)> fct)
```

Выполняет присваивание m_forward из fct. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 338–341

```
340 Записывает в m_forward значение fct
```

<a id="sym-1697077"></a>

## boost::msm::back::state_machine::exit_pt::exit_pt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 342 · function

```
boost::msm::back::state_machine::exit_pt::exit_pt()
```

AST · строки 342–342

```
342 Инициализирует — :m_forward()
342 Пустое тело функции.
```

<a id="sym-1697078"></a>

## boost::msm::back::state_machine::exit_pt::exit_pt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 345 · function

```
boost::msm::back::state_machine::exit_pt::exit_pt(RHS &)
```

AST · строки 345–345

```
345 Инициализирует — :m_forward()
345 Пустое тело функции.
```

<a id="sym-1697079"></a>

## boost::msm::back::state_machine::exit_pt::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 346 · function

```
exit_pt<ExitPoint> & boost::msm::back::state_machine::exit_pt::operator =(const exit_pt<ExitPoint> &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 346–349

```
348 Возвращает *this
```

<a id="sym-1697080"></a>

## boost::msm::back::state_machine::exit_pt::ForwardHelper::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 358 · function

```
void boost::msm::back::state_machine::exit_pt::ForwardHelper::helper(ForwardEvent const &,forwarding_function &)
```

Передаёт управление BOOST_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 358–362

```
361 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1697081"></a>

## boost::msm::back::state_machine::exit_pt::ForwardHelper::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 368 · function

```
void boost::msm::back::state_machine::exit_pt::ForwardHelper::helper(ForwardEvent const & incomingEvent,forwarding_function & forward_fct)
```

AST · строки 368–373

```
371 Если (forward_fct)
372   Вызывает forward_fct(incomingEvent)
```

<a id="sym-1697082"></a>

## boost::msm::back::state_machine::row_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 427 · function

```
bool boost::msm::back::state_machine::row_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 427–435

```
429 Если ( ROW::guard_call(fsm,evt, ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list ) )
433   Возвращает true
434 Возвращает false
```

<a id="sym-1697083"></a>

## boost::msm::back::state_machine::row_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 437 · function

```
HandledEnum boost::msm::back::state_machine::row_::execute(library_sm & fsm,int region_index,int state,transition_event & evt)
```

AST с фрагментами · строки 437–474

```
440 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
440 Операция — ;
441 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, next_state = (get_state_id<stt,next_state_type>::type::value))
441 Операция — ;
442 Вызывает boost::ignore_unused(state)
443 Вызывает BOOST_ASSERT(state == (current_state))
445 Если (has_pseudo_exit<T1>::type::value && !is_exit_state_active<T1,get_owner<T1,library_sm> >(fsm))
448   Возвращает HANDLED_FALSE
450 Если (!check_guard(fsm,evt))
453   Возвращает HANDLED_GUARD_REJECT
455 Записывает в fsm.m_states[region_index] значение active_state_switching::after_guard(current_state,next_state)
458 Вызывает execute_exit<current_state_type> (::boost::fusion::at_key<current_state_type>(fsm.m_substate_list),evt,fsm)
460 Записывает в fsm.m_states[region_index] значение active_state_switching::after_exit(current_state,next_state)
463 Объявляет — HandledEnum res = ROW::action_call(fsm,evt, ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list);
467 Записывает в fsm.m_states[region_index] значение active_state_switching::after_action(current_state,next_state)
470 Вызывает convert_event_and_execute_entry<next_state_type,T2> (::boost::fusion::at_key<next_state_type>(fsm.m_substate_list),evt,fsm)
472 Записывает в fsm.m_states[region_index] значение active_state_switching::after_entry(current_state,next_state)
473 Возвращает res
```

<a id="sym-1697084"></a>

## boost::msm::back::state_machine::g_row_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 508 · function

```
bool boost::msm::back::state_machine::g_row_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 508–516

```
510 Если ( ROW::guard_call(fsm,evt, ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list ))
514   Возвращает true
515 Возвращает false
```

<a id="sym-1697085"></a>

## boost::msm::back::state_machine::g_row_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 518 · function

```
HandledEnum boost::msm::back::state_machine::g_row_::execute(library_sm & fsm,int region_index,int state,transition_event const & evt)
```

AST с фрагментами · строки 518–548

```
520 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
520 Операция — ;
521 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, next_state = (get_state_id<stt,next_state_type>::type::value))
521 Операция — ;
522 Вызывает boost::ignore_unused(state)
523 Вызывает BOOST_ASSERT(state == (current_state))
525 Если (has_pseudo_exit<T1>::type::value && !is_exit_state_active<T1,get_owner<T1,library_sm> >(fsm))
528   Возвращает HANDLED_FALSE
530 Если (!check_guard(fsm,evt))
533   Возвращает HANDLED_GUARD_REJECT
535 Записывает в fsm.m_states[region_index] значение active_state_switching::after_guard(current_state,next_state)
538 Вызывает execute_exit<current_state_type> (::boost::fusion::at_key<current_state_type>(fsm.m_substate_list),evt,fsm)
540 Записывает в fsm.m_states[region_index] значение active_state_switching::after_exit(current_state,next_state)
541 Записывает в fsm.m_states[region_index] значение active_state_switching::after_action(current_state,next_state)
544 Вызывает convert_event_and_execute_entry<next_state_type,T2> (::boost::fusion::at_key<next_state_type>(fsm.m_substate_list),evt,fsm)
546 Записывает в fsm.m_states[region_index] значение active_state_switching::after_entry(current_state,next_state)
547 Возвращает HANDLED_TRUE
```

<a id="sym-1697086"></a>

## boost::msm::back::state_machine::a_row_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 582 · function

```
HandledEnum boost::msm::back::state_machine::a_row_::execute(library_sm & fsm,int region_index,int state,transition_event & evt)
```

AST с фрагментами · строки 582–615

```
584 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
584 Операция — ;
585 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, next_state = (get_state_id<stt,next_state_type>::type::value))
585 Операция — ;
586 Вызывает boost::ignore_unused(state)
587 Вызывает BOOST_ASSERT(state == (current_state))
590 Если (has_pseudo_exit<T1>::type::value && !is_exit_state_active<T1,get_owner<T1,library_sm> >(fsm))
593   Возвращает HANDLED_FALSE
595 Записывает в fsm.m_states[region_index] значение active_state_switching::after_guard(current_state,next_state)
599 Вызывает execute_exit<current_state_type> (::boost::fusion::at_key<current_state_type>(fsm.m_substate_list),evt,fsm)
601 Записывает в fsm.m_states[region_index] значение active_state_switching::after_exit(current_state,next_state)
604 Объявляет — HandledEnum res = ROW::action_call(fsm,evt, ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list);
608 Записывает в fsm.m_states[region_index] значение active_state_switching::after_action(current_state,next_state)
611 Вызывает convert_event_and_execute_entry<next_state_type,T2> (::boost::fusion::at_key<next_state_type>(fsm.m_substate_list),evt,fsm)
613 Записывает в fsm.m_states[region_index] значение active_state_switching::after_entry(current_state,next_state)
614 Возвращает res
```

<a id="sym-1697087"></a>

## boost::msm::back::state_machine::_row_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 649 · function

```
HandledEnum boost::msm::back::state_machine::_row_::execute(library_sm & fsm,int region_index,int state,transition_event const & evt)
```

AST с фрагментами · строки 649–676

```
651 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
651 Операция — ;
652 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, next_state = (get_state_id<stt,next_state_type>::type::value))
652 Операция — ;
653 Вызывает boost::ignore_unused(state)
654 Вызывает BOOST_ASSERT(state == (current_state))
657 Если (has_pseudo_exit<T1>::type::value && !is_exit_state_active<T1,get_owner<T1,library_sm> >(fsm))
660   Возвращает HANDLED_FALSE
662 Записывает в fsm.m_states[region_index] значение active_state_switching::after_guard(current_state,next_state)
665 Вызывает execute_exit<current_state_type> (::boost::fusion::at_key<current_state_type>(fsm.m_substate_list),evt,fsm)
667 Записывает в fsm.m_states[region_index] значение active_state_switching::after_exit(current_state,next_state)
668 Записывает в fsm.m_states[region_index] значение active_state_switching::after_action(current_state,next_state)
672 Вызывает convert_event_and_execute_entry<next_state_type,T2> (::boost::fusion::at_key<next_state_type>(fsm.m_substate_list),evt,fsm)
674 Записывает в fsm.m_states[region_index] значение active_state_switching::after_entry(current_state,next_state)
675 Возвращает HANDLED_TRUE
```

<a id="sym-1697088"></a>

## boost::msm::back::state_machine::irow_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 691 · function

```
bool boost::msm::back::state_machine::irow_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 691–699

```
693 Если ( ROW::guard_call(fsm,evt, ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list))
697   Возвращает true
698 Возвращает false
```

<a id="sym-1697089"></a>

## boost::msm::back::state_machine::irow_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 701 · function

```
HandledEnum boost::msm::back::state_machine::irow_::execute(library_sm & fsm,int,int state,transition_event const & evt)
```

AST с фрагментами · строки 701–719

```
704 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
704 Операция — ;
705 Вызывает boost::ignore_unused(state, current_state)
706 Вызывает BOOST_ASSERT(state == (current_state))
707 Если (!check_guard(fsm,evt))
710   Возвращает HANDLED_GUARD_REJECT
714 Объявляет — HandledEnum res = ROW::action_call(fsm,evt, ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list);
718 Возвращает res
```

<a id="sym-1697090"></a>

## boost::msm::back::state_machine::g_irow_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 735 · function

```
bool boost::msm::back::state_machine::g_irow_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 735–743

```
737 Если ( ROW::guard_call(fsm,evt, ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list) )
741   Возвращает true
742 Возвращает false
```

<a id="sym-1697091"></a>

## boost::msm::back::state_machine::g_irow_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 745 · function

```
HandledEnum boost::msm::back::state_machine::g_irow_::execute(library_sm & fsm,int,int state,transition_event const & evt)
```

AST с фрагментами · строки 745–756

```
747 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
747 Операция — ;
748 Вызывает boost::ignore_unused(state, current_state)
749 Вызывает BOOST_ASSERT(state == (current_state))
750 Если (!check_guard(fsm,evt))
753   Возвращает HANDLED_GUARD_REJECT
755 Возвращает HANDLED_TRUE
```

<a id="sym-1697092"></a>

## boost::msm::back::state_machine::a_irow_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 773 · function

```
HandledEnum boost::msm::back::state_machine::a_irow_::execute(library_sm & fsm,int,int state,transition_event const & evt)
```

AST с фрагментами · строки 773–786

```
775 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
775 Операция — ;
776 Вызывает boost::ignore_unused(state, current_state)
777 Вызывает BOOST_ASSERT(state == (current_state))
780 Объявляет — HandledEnum res = ROW::action_call(fsm,evt, ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list);
785 Возвращает res
```

<a id="sym-1697093"></a>

## boost::msm::back::state_machine::_irow_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 801 · function

```
HandledEnum boost::msm::back::state_machine::_irow_::execute(library_sm &,int,int state,transition_event const &)
```

AST с фрагментами · строки 801–807

```
803 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
803 Операция — ;
804 Вызывает boost::ignore_unused(state, current_state)
805 Вызывает BOOST_ASSERT(state == (current_state))
806 Возвращает HANDLED_TRUE
```

<a id="sym-1697094"></a>

## boost::msm::back::state_machine::internal_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 821 · function

```
bool boost::msm::back::state_machine::internal_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 821–829

```
823 Если ( ROW::guard_call(fsm,evt, ::boost::fusion::at_key<StateType>(fsm.m_substate_list), ::boost::fusion::at_key<StateType>(fsm.m_substate_list), fsm.m_substate_list) )
827   Возвращает true
828 Возвращает false
```

<a id="sym-1697095"></a>

## boost::msm::back::state_machine::internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 831 · function

```
HandledEnum boost::msm::back::state_machine::internal_::execute(library_sm & fsm,int,int,transition_event const & evt)
```

AST · строки 831–845

```
833 Если (!check_guard(fsm,evt))
836   Возвращает HANDLED_GUARD_REJECT
840 Объявляет — HandledEnum res = ROW::action_call(fsm,evt, ::boost::fusion::at_key<StateType>(fsm.m_substate_list), ::boost::fusion::at_key<StateType>(fsm.m_substate_list), fsm.m_substate_list);
844 Возвращает res
```

<a id="sym-1697096"></a>

## boost::msm::back::state_machine::internal_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 857 · function

```
bool boost::msm::back::state_machine::internal_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 857–865

```
859 Если ( ROW::guard_call(fsm,evt, fsm, fsm, fsm.m_substate_list) )
863   Возвращает true
864 Возвращает false
```

<a id="sym-1697097"></a>

## boost::msm::back::state_machine::internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 867 · function

```
HandledEnum boost::msm::back::state_machine::internal_::execute(library_sm & fsm,int,int,transition_event const & evt)
```

AST · строки 867–881

```
869 Если (!check_guard(fsm,evt))
872   Возвращает HANDLED_GUARD_REJECT
876 Объявляет — HandledEnum res = ROW::action_call(fsm,evt, fsm, fsm, fsm.m_substate_list);
880 Возвращает res
```

<a id="sym-1697098"></a>

## boost::msm::back::state_machine::a_internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 895 · function

```
HandledEnum boost::msm::back::state_machine::a_internal_::execute(library_sm & fsm,int,int,transition_event const & evt)
```

AST · строки 895–903

```
898 Объявляет — HandledEnum res = ROW::action_call(fsm,evt, ::boost::fusion::at_key<StateType>(fsm.m_substate_list), ::boost::fusion::at_key<StateType>(fsm.m_substate_list), fsm.m_substate_list);
902 Возвращает res
```

<a id="sym-1697099"></a>

## boost::msm::back::state_machine::a_internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 915 · function

```
HandledEnum boost::msm::back::state_machine::a_internal_::execute(library_sm & fsm,int,int,transition_event const & evt)
```

AST · строки 915–923

```
918 Объявляет — HandledEnum res = ROW::action_call(fsm,evt, fsm, fsm, fsm.m_substate_list);
922 Возвращает res
```

<a id="sym-1697100"></a>

## boost::msm::back::state_machine::g_internal_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 936 · function

```
bool boost::msm::back::state_machine::g_internal_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 936–944

```
938 Если ( ROW::guard_call(fsm,evt, ::boost::fusion::at_key<StateType>(fsm.m_substate_list), ::boost::fusion::at_key<StateType>(fsm.m_substate_list), fsm.m_substate_list) )
942   Возвращает true
943 Возвращает false
```

<a id="sym-1697101"></a>

## boost::msm::back::state_machine::g_internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 946 · function

```
HandledEnum boost::msm::back::state_machine::g_internal_::execute(library_sm & fsm,int,int,transition_event const & evt)
```

AST · строки 946–954

```
948 Если (!check_guard(fsm,evt))
951   Возвращает HANDLED_GUARD_REJECT
953 Возвращает HANDLED_TRUE
```

<a id="sym-1697102"></a>

## boost::msm::back::state_machine::g_internal_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 966 · function

```
bool boost::msm::back::state_machine::g_internal_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 966–974

```
968 Если ( ROW::guard_call(fsm,evt, fsm, fsm, fsm.m_substate_list) )
972   Возвращает true
973 Возвращает false
```

<a id="sym-1697103"></a>

## boost::msm::back::state_machine::g_internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 976 · function

```
HandledEnum boost::msm::back::state_machine::g_internal_::execute(library_sm & fsm,int,int,transition_event const & evt)
```

AST · строки 976–984

```
978 Если (!check_guard(fsm,evt))
981   Возвращает HANDLED_GUARD_REJECT
983 Возвращает HANDLED_TRUE
```

<a id="sym-1697104"></a>

## boost::msm::back::state_machine::_internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 995 · function

```
HandledEnum boost::msm::back::state_machine::_internal_::execute(library_sm &,int,int,transition_event const &)
```

AST · строки 995–998

```
997 Возвращает HANDLED_TRUE
```

<a id="sym-1697105"></a>

## boost::msm::back::state_machine::_internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1008 · function

```
HandledEnum boost::msm::back::state_machine::_internal_::execute(library_sm &,int,int,transition_event const &)
```

AST · строки 1008–1011

```
1010 Возвращает HANDLED_TRUE
```

<a id="sym-1697106"></a>

## boost::msm::back::state_machine::frow::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1027 · function

```
HandledEnum boost::msm::back::state_machine::frow::execute(library_sm & fsm,int region_index,int,transition_event const & evt)
```

AST · строки 1027–1034

```
1030 Объявляет — execute_return res = (::boost::fusion::at_key<current_state_type>(fsm.m_substate_list)).process_event_internal(evt);
1032 Записывает в fsm.m_states[region_index] значение get_state_id<stt,T1>::type::value
1033 Возвращает res
```

<a id="sym-1697107"></a>

## boost::msm::back::state_machine::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1223 · function

```
void boost::msm::back::state_machine::start()
```

AST · строки 1223–1235

```
1226 Вызывает ::boost::mpl::for_each< seq_initial_states, ::boost::msm::wrap<mpl::placeholders::_1> > (init_states(m_states))
1229 Вызывает (static_cast<Derived*>(this))->on_entry(fsm_initial_event(),*this)
1230 Вызывает ::boost::mpl::for_each<initial_states, boost::msm::wrap<mpl::placeholders::_1> > (call_init<fsm_initial_event>(fsm_initial_event(),this))
1233 Объявляет — handle_eventless_transitions_helper<library_sm> eventless_helper(this,true);
1234 Вызывает eventless_helper.process_completion_event()
```

<a id="sym-1697108"></a>

## boost::msm::back::state_machine::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1239 · function

```
void boost::msm::back::state_machine::start(Event const & incomingEvent)
```

AST · строки 1239–1251

```
1242 Вызывает ::boost::mpl::for_each< seq_initial_states, ::boost::msm::wrap<mpl::placeholders::_1> > (init_states(m_states))
1245 Вызывает (static_cast<Derived*>(this))->on_entry(incomingEvent,*this)
1246 Вызывает ::boost::mpl::for_each<initial_states, boost::msm::wrap<mpl::placeholders::_1> > (call_init<Event>(incomingEvent,this))
1249 Объявляет — handle_eventless_transitions_helper<library_sm> eventless_helper(this,true);
1250 Вызывает eventless_helper.process_completion_event()
```

<a id="sym-1697109"></a>

## boost::msm::back::state_machine::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1254 · function

```
void boost::msm::back::state_machine::stop()
```

AST · строки 1254–1257

```
1256 Вызывает do_exit(fsm_final_event(),*this)
```

<a id="sym-1697110"></a>

## boost::msm::back::state_machine::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1261 · function

```
void boost::msm::back::state_machine::stop(Event const & finalEvent)
```

Передаёт управление do_exit с аргументами finalEvent,*this. Сам вызов записан как отдельная инструкция.

AST · строки 1261–1264

```
1263 Вызывает do_exit(finalEvent,*this)
```

<a id="sym-1697111"></a>

## boost::msm::back::state_machine::process_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1268 · function

```
execute_return boost::msm::back::state_machine::process_event(Event const & evt)
```

Возвращает результат process_event_internal с аргументами evt, EVENT_SOURCE_DIRECT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1268–1271

```
1270 Возвращает process_event_internal(evt, EVENT_SOURCE_DIRECT)
```

<a id="sym-1697112"></a>

## boost::msm::back::state_machine::enqueue_event_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1274 · function

```
void boost::msm::back::state_machine::enqueue_event_helper(EventType const & evt,::boost::mpl::false_ const &)
```

AST · строки 1274–1283

```
1276 Объявляет — execute_return (library_sm::*pf) (EventType const&, EventSource) = &library_sm::process_event_internal;
1279 Вызывает m_events_queue.m_events_queue.push_back( ::boost::bind( pf, this, evt, static_cast<EventSource>(EVENT_SOURCE_MSG_QUEUE)))
```

<a id="sym-1697113"></a>

## boost::msm::back::state_machine::enqueue_event_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1285 · function

```
void boost::msm::back::state_machine::enqueue_event_helper(EventType const &,::boost::mpl::true_ const &)
```

AST · строки 1285–1288

```
1286 Пустое тело функции.
```

<a id="sym-1697114"></a>

## boost::msm::back::state_machine::execute_queued_events_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1290 · function

```
void boost::msm::back::state_machine::execute_queued_events_helper(::boost::mpl::false_ const &)
```

AST · строки 1290–1298

```
1292 Цикл с условием — while(!m_events_queue.m_events_queue.empty())
1294   Объявляет — transition_fct to_call = m_events_queue.m_events_queue.front();
1295   Вызывает m_events_queue.m_events_queue.pop_front()
1296   Вызывает to_call()
```

<a id="sym-1697115"></a>

## boost::msm::back::state_machine::execute_queued_events_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1299 · function

```
void boost::msm::back::state_machine::execute_queued_events_helper(::boost::mpl::true_ const &)
```

AST · строки 1299–1302

```
1300 Пустое тело функции.
```

<a id="sym-1697116"></a>

## boost::msm::back::state_machine::execute_single_queued_event_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1303 · function

```
void boost::msm::back::state_machine::execute_single_queued_event_helper(::boost::mpl::false_ const &)
```

AST · строки 1303–1308

```
1305 Объявляет — transition_fct to_call = m_events_queue.m_events_queue.front();
1306 Вызывает m_events_queue.m_events_queue.pop_front()
1307 Вызывает to_call()
```

<a id="sym-1697117"></a>

## boost::msm::back::state_machine::execute_single_queued_event_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1309 · function

```
void boost::msm::back::state_machine::execute_single_queued_event_helper(::boost::mpl::true_ const &)
```

AST · строки 1309–1312

```
1310 Пустое тело функции.
```

<a id="sym-1697118"></a>

## boost::msm::back::state_machine::enqueue_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1318 · function

```
void boost::msm::back::state_machine::enqueue_event(EventType const & evt)
```

AST с фрагментами · строки 1318–1321

```
1320 Фрагмент с неоднозначным синтаксисом — enqueue_event_helper<EventType>(evt, typename is_no_message_queue<library_sm>::type())
1320 Операция — ;
```

<a id="sym-1697119"></a>

## boost::msm::back::state_machine::execute_queued_events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1324 · function

```
void boost::msm::back::state_machine::execute_queued_events()
```

AST с фрагментами · строки 1324–1327

```
1326 Фрагмент с неоднозначным синтаксисом — execute_queued_events_helper(typename is_no_message_queue<library_sm>::type())
1326 Операция — ;
```

<a id="sym-1697120"></a>

## boost::msm::back::state_machine::execute_single_queued_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1328 · function

```
void boost::msm::back::state_machine::execute_single_queued_event()
```

AST с фрагментами · строки 1328–1331

```
1330 Фрагмент с неоднозначным синтаксисом — execute_single_queued_event_helper(typename is_no_message_queue<library_sm>::type())
1330 Операция — ;
```

<a id="sym-1697121"></a>

## boost::msm::back::state_machine::get_message_queue_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1332 · function

```
events_queue_t::size_type boost::msm::back::state_machine::get_message_queue_size() const
```

Возвращает результат m_events_queue.m_events_queue.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1332–1335

```
1334 Возвращает m_events_queue.m_events_queue.size()
```

<a id="sym-1697122"></a>

## boost::msm::back::state_machine::get_message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1337 · function

```
events_queue_t & boost::msm::back::state_machine::get_message_queue()
```

Границы Ctags · строки 1337–1340

```
1339 Возвращает m_events_queue.m_events_queue
```

<a id="sym-1697123"></a>

## boost::msm::back::state_machine::get_message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1342 · function

```
const events_queue_t & boost::msm::back::state_machine::get_message_queue() const
```

Границы Ctags · строки 1342–1345

```
1344 Возвращает m_events_queue.m_events_queue
```

<a id="sym-1697124"></a>

## boost::msm::back::state_machine::clear_deferred_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1347 · function

```
void boost::msm::back::state_machine::clear_deferred_queue()
```

Передаёт управление m_deferred_events_queue.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1347–1350

```
1349 Вызывает m_deferred_events_queue.clear()
```

<a id="sym-1697125"></a>

## boost::msm::back::state_machine::get_deferred_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1352 · function

```
deferred_events_queue_t & boost::msm::back::state_machine::get_deferred_queue()
```

Границы Ctags · строки 1352–1355

```
1354 Возвращает m_deferred_events_queue.m_deferred_events_queue
```

<a id="sym-1697126"></a>

## boost::msm::back::state_machine::get_deferred_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1357 · function

```
const deferred_events_queue_t & boost::msm::back::state_machine::get_deferred_queue() const
```

Границы Ctags · строки 1357–1360

```
1359 Возвращает m_deferred_events_queue.m_deferred_events_queue
```

<a id="sym-1697127"></a>

## boost::msm::back::state_machine::current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1363 · function

```
const int * boost::msm::back::state_machine::current_state() const
```

AST · строки 1363–1366

```
1365 Возвращает this->m_states
```

<a id="sym-1697128"></a>

## boost::msm::back::state_machine::serialize_state::serialize_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1371 · function

```
boost::msm::back::state_machine::serialize_state::serialize_state(Archive & ar)
```

AST · строки 1371–1371

```
1371 Инициализирует — :ar_(ar)
1371 Пустое тело функции.
```

<a id="sym-1697129"></a>

## boost::msm::back::state_machine::serialize_state::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1381 · function

```
boost::msm::back::state_machine::serialize_state::operator ()(T & t) const
```

AST · строки 1381–1384

```
1383 Объявляет — ar_ & t;
```

<a id="sym-1697130"></a>

## boost::msm::back::state_machine::serialize_state::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1393 · function

```
boost::msm::back::state_machine::serialize_state::operator ()(T &) const
```

AST · строки 1393–1396

```
1394 Пустое тело функции.
```

<a id="sym-1697131"></a>

## boost::msm::back::state_machine::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1401 · function

```
void boost::msm::back::state_machine::serialize(Archive & ar,const unsigned int)
```

AST · строки 1401–1413

```
1404 Вызывает (serialize_state<Archive>(ar))(boost::serialization::base_object<Derived>(*this))
1406 Объявляет — ar & m_states;
1408 Объявляет — ar & m_history;
1409 Объявляет — ar & m_event_processing;
1410 Объявляет — ar & m_is_included;
1412 Вызывает ::boost::fusion::for_each(m_substate_list, serialize_state<Archive>(ar))
```

<a id="sym-1697132"></a>

## boost::msm::back::state_machine::get_state_id_helper::get_state_id_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1418 · function

```
boost::msm::back::state_machine::get_state_id_helper::get_state_id_helper(int id,const BaseState ** res,const library_sm * self_)
```

AST · строки 1418–1419

```
1418 Инициализирует — : result_state(res),searched_id(id),self(self_)
1419 Пустое тело функции.
```

<a id="sym-1697133"></a>

## boost::msm::back::state_machine::get_state_id_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1422 · function

```
void boost::msm::back::state_machine::get_state_id_helper::operator ()(boost::msm::wrap<StateType> const &)
```

AST с фрагментами · строки 1422–1430

```
1425 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, id = (get_state_id<stt,StateType>::value))
1425 Операция — ;
1426 Если (!*result_state && (id == searched_id))
1428   Записывает в *result_state значение &::boost::fusion::at_key<StateType>(self->m_substate_list)
```

<a id="sym-1697134"></a>

## boost::msm::back::state_machine::get_state_by_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1438 · function

```
BaseState * boost::msm::back::state_machine::get_state_by_id(int id)
```

AST · строки 1438–1444

```
1440 Объявляет — const BaseState* result_state=0;
1441 Вызывает ::boost::mpl::for_each<state_list, ::boost::msm::wrap< ::boost::mpl::placeholders::_1> > (get_state_id_helper(id,&result_state,this))
1443 Возвращает const_cast<BaseState*>(result_state)
```

<a id="sym-1697135"></a>

## boost::msm::back::state_machine::get_state_by_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1445 · function

```
const BaseState * boost::msm::back::state_machine::get_state_by_id(int id) const
```

AST · строки 1445–1451

```
1447 Объявляет — const BaseState* result_state=0;
1448 Вызывает ::boost::mpl::for_each<state_list, ::boost::msm::wrap< ::boost::mpl::placeholders::_1> > (get_state_id_helper(id,&result_state,this))
1450 Возвращает result_state
```

<a id="sym-1697136"></a>

## boost::msm::back::state_machine::is_contained

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1453 · function

```
bool boost::msm::back::state_machine::is_contained() const
```

AST · строки 1453–1456

```
1455 Возвращает m_is_included
```

<a id="sym-1697137"></a>

## boost::msm::back::state_machine::get_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1458 · function

```
concrete_history & boost::msm::back::state_machine::get_history()
```

Границы Ctags · строки 1458–1461

```
1460 Возвращает m_history
```

<a id="sym-1697138"></a>

## boost::msm::back::state_machine::get_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1462 · function

```
concrete_history const & boost::msm::back::state_machine::get_history() const
```

Границы Ctags · строки 1462–1465

```
1464 Возвращает m_history
```

<a id="sym-1697139"></a>

## boost::msm::back::state_machine::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1470 · function

```
::boost::enable_if<typename::boost::is_pointer<State>::type,State>::type boost::msm::back::state_machine::get_state(::boost::msm::back::dummy<0>=0) const
```

AST · строки 1470–1476

```
1472 Возвращает const_cast<State > (& (::boost::fusion::at_key< typename ::boost::remove_const<typename ::boost::remove_pointer<State>::type>::type>(m_substate_list)))
```

<a id="sym-1697140"></a>

## boost::msm::back::state_machine::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1480 · function

```
::boost::enable_if<typename::boost::is_reference<State>::type,State>::type boost::msm::back::state_machine::get_state(::boost::msm::back::dummy<1>=0) const
```

AST · строки 1480–1485

```
1482 Возвращает const_cast<State > ( ::boost::fusion::at_key< typename ::boost::remove_const<typename ::boost::remove_reference<State>::type>::type>(m_substate_list) )
```

<a id="sym-1697141"></a>

## boost::msm::back::state_machine::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1490 · function

```
::boost::enable_if<typename::boost::is_pointer<State>::type,State>::type boost::msm::back::state_machine::get_state(::boost::msm::back::dummy<0>=0)
```

AST · строки 1490–1494

```
1492 Возвращает &(static_cast<typename boost::add_reference<typename ::boost::remove_pointer<State>::type>::type > (::boost::fusion::at_key<typename ::boost::remove_pointer<State>::type>(m_substate_list)))
```

<a id="sym-1697142"></a>

## boost::msm::back::state_machine::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1498 · function

```
::boost::enable_if<typename::boost::is_reference<State>::type,State>::type boost::msm::back::state_machine::get_state(::boost::msm::back::dummy<1>=0)
```

AST · строки 1498–1501

```
1500 Возвращает ::boost::fusion::at_key<typename ::boost::remove_reference<State>::type>(m_substate_list)
```

<a id="sym-1697143"></a>

## boost::msm::back::state_machine::is_flag_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1504 · function

```
bool boost::msm::back::state_machine::is_flag_active() const
```

AST с фрагментами · строки 1504–1513

```
1506 Объявляет — flag_handler* flags_entries = get_entries_for_flag<Flag>();
1507 Объявляет — bool res = (*flags_entries[ m_states[0] ])(*this);
1508 Цикл — for (int i = 1; i < nr_regions::value ; ++i)
1510   Обновляет res операцией = typename с BinaryOp::type() (res,(*flags_entries[ m_states[i] ])(*this))
1512 Возвращает res
```

<a id="sym-1697144"></a>

## boost::msm::back::state_machine::is_flag_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1516 · function

```
bool boost::msm::back::state_machine::is_flag_active() const
```

AST · строки 1516–1519

```
1518 Возвращает FlagHelper<Flag,(nr_regions::value>1)>::helper(*this,get_entries_for_flag<Flag>())
```

<a id="sym-1697145"></a>

## boost::msm::back::state_machine::visit_current_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1522 · function

```
void boost::msm::back::state_machine::visit_current_states()
```

AST · строки 1522–1528

```
1524 Цикл — for (int i=0; i<nr_regions::value;++i)
1526   Вызывает m_visitors.execute(m_states[i])
```

<a id="sym-1697146"></a>

## boost::msm::back::state_machine::defer_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1546 · function

```
BOOST_PP_REPEAT_FROM_TO (1,BOOST_PP_ADD (BOOST_MSM_VISITOR_ARG_SIZE,1),MSM_VISIT_STATE_EXECUTE,~)typename::boost::disable_if<typename::boost::msm::is_kleene_event<Event>::type,void>::type boost::msm::back::state_machine::defer_event(Event const & e)
```

AST · строки 1546–1562

```
1550 Вызывает BOOST_MPL_ASSERT(( has_fsm_deferred_events<library_sm> ))
1551 Объявляет — execute_return (library_sm::*pf) (Event const&, EventSource) = &library_sm::process_event_internal;
1557 Вызывает m_deferred_events_queue.m_deferred_events_queue.push_back( std::make_pair( ::boost::bind( pf, this, e, static_cast<EventSource>(EVENT_SOURCE_DIRECT|EVENT_SOURCE_DEFERRED)), static_cast<char>(m_deferred_events_queue.m_cur_seq+1)))
```

<a id="sym-1697147"></a>

## boost::msm::back::state_machine::defer_event_kleene_helper::defer_event_kleene_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1567 · function

```
boost::msm::back::state_machine::defer_event_kleene_helper::defer_event_kleene_helper(KleeneEvent const & e,Fsm * fsm,bool & found)
```

AST · строки 1567–1568

```
1568 Инициализирует — : m_event(e), m_fsm(fsm), m_found(found)
1568 Пустое тело функции.
```

<a id="sym-1697148"></a>

## boost::msm::back::state_machine::defer_event_kleene_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1572 · function

```
void boost::msm::back::state_machine::defer_event_kleene_helper::operator ()(Event const & ev)
```

AST · строки 1572–1592

```
1574 Если (m_event.type() == boost::typeindex::type_id<decltype(ev)>().type_info())
1576   Записывает в m_found значение true
1579   Вызывает BOOST_MPL_ASSERT((has_fsm_deferred_events<library_sm>))
1580   Объявляет — ::boost::msm::back::execute_return(library_sm:: * pf) (Event const&, ::boost::msm::back::EventSource) = &library_sm::process_event_internal;
1586   Вызывает m_fsm->m_deferred_events_queue.m_deferred_events_queue.push_back( std::make_pair( ::boost::bind( pf, m_fsm, boost::any_cast<Event>(m_event), static_cast<::boost::msm::back::EventSource>(::boost::msm::back::EVENT_SOURCE_DIRECT | ::boost::msm::back::EVENT_SOURCE_DEFERRED)), static_cast<char>(m_fsm->m_deferred_events_queue.m_cur_seq + 1)))
```

<a id="sym-1697149"></a>

## boost::msm::back::state_machine::defer_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1601 · function

```
::boost::enable_if<typename::boost::msm::is_kleene_event<Event>::type,void>::type boost::msm::back::state_machine::defer_event(Event const & e)
```

AST · строки 1601–1615

```
1603 Операция — typedef typename generate_event_set<stt>::type event_list;
1604 Объявляет — bool found = false;
1605 Вызывает boost::fusion::for_each( event_list(), defer_event_kleene_helper<Event,library_sm>(e,this,found))
1608 Если (!found)
1610   Цикл — for (int i = 0; i < nr_regions::value; ++i)
1612     Вызывает this->no_transition(e, *this, this->m_states[i])
```

<a id="sym-1697150"></a>

## boost::msm::back::state_machine::init_states::init_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1623 · function

```
boost::msm::back::state_machine::init_states::init_states(int * const init)
```

AST · строки 1623–1623

```
1623 Инициализирует — :m_initial_states(init),m_index(-1)
1623 Пустое тело функции.
```

<a id="sym-1697151"></a>

## boost::msm::back::state_machine::init_states::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1627 · function

```
void boost::msm::back::state_machine::init_states::operator ()(::boost::msm::wrap<State> const &)
```

AST · строки 1627–1630

```
1629 Записывает в m_initial_states[++m_index] значение get_state_id<stt,State>::type::value
```

<a id="sym-1697152"></a>

## boost::msm::back::state_machine::update_state::update_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1637 · function

```
boost::msm::back::state_machine::update_state::update_state(substate_list & to_overwrite_)
```

AST · строки 1637–1637

```
1637 Инициализирует — :to_overwrite(&to_overwrite_)
1637 Пустое тело функции.
```

<a id="sym-1697153"></a>

## boost::msm::back::state_machine::update_state::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1639 · function

```
void boost::msm::back::state_machine::update_state::operator ()(StateType const & astate) const
```

AST · строки 1639–1642

```
1641 Записывает в ::boost::fusion::at_key<StateType>(*to_overwrite) значение astate
```

<a id="sym-1697154"></a>

## boost::msm::back::state_machine::set_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1646 · function

```
void boost::msm::back::state_machine::set_states(Expr const & expr)
```

AST · строки 1646–1650

```
1648 Вызывает ::boost::fusion::for_each( ::boost::fusion::as_vector(FoldToList()(expr, boost::fusion::nil_())),update_state(this->m_substate_list))
```

<a id="sym-1697155"></a>

## boost::msm::back::state_machine::state_machine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1653 · function

```
boost::msm::back::state_machine::state_machine()
```

AST · строки 1653–1669

```
1654 Инициализирует — :Derived() ,m_events_queue() ,m_deferred_events_queue() ,m_history() ,m_event_processing(false) ,m_is_included(false) ,m_visitors() ,m_substate_list()
1664 Вызывает ::boost::mpl::for_each< seq_initial_states, ::boost::msm::wrap<mpl::placeholders::_1> > (init_states(m_states))
1666 Вызывает m_history.set_initial_states(m_states)
1668 Вызывает fill_states(this)
```

<a id="sym-1697156"></a>

## boost::msm::back::state_machine::state_machine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1676 · function

```
boost::msm::back::state_machine::state_machine(Expr const & expr,typename::boost::enable_if<typename::boost::proto::is_expr<Expr>::type>::type * =0)
```

AST · строки 1676–1699

```
1678 Инициализирует — :Derived() , m_events_queue() , m_deferred_events_queue() , m_history() , m_event_processing(false) , m_is_included(false) , m_visitors() , m_substate_list()
1687 Вызывает BOOST_MPL_ASSERT_MSG( (::boost::proto::matches<Expr, FoldToList>::value), THE_STATES_EXPRESSION_PASSED_DOES_NOT_MATCH_GRAMMAR, (FoldToList))
1693 Вызывает ::boost::mpl::for_each< seq_initial_states, ::boost::msm::wrap<mpl::placeholders::_1> > (init_states(m_states))
1695 Вызывает m_history.set_initial_states(m_states)
1697 Вызывает set_states(expr)
1698 Вызывает fill_states(this)
```

<a id="sym-1697157"></a>

## boost::msm::back::state_machine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1790 · function

```
boost::msm::back::state_machine::operator =(library_sm const & rhs)
```

Границы Ctags · строки 1790–1798

```
1792 Если (this != &rhs)
1794   Вызывает Derived::operator=(rhs)
1795   Вызывает do_copy(rhs)
1797 Возвращает *this
```

<a id="sym-1697158"></a>

## boost::msm::back::state_machine::state_machine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1799 · function

```
boost::msm::back::state_machine::state_machine(library_sm const & rhs)
```

AST · строки 1799–1808

```
1800 Инициализирует — : Derived(rhs)
1802 Если (this != &rhs)
1805   Вызывает fill_states(this)
1806   Вызывает do_copy(rhs)
```

<a id="sym-1697159"></a>

## boost::msm::back::state_machine::is_event_handling_blocked_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1813 · function

```
bool boost::msm::back::state_machine::is_event_handling_blocked_helper(::boost::mpl::true_ const &)
```

AST · строки 1813–1824

```
1816 Если (is_flag_active< ::boost::msm::TerminateFlag>())
1817   Возвращает true
1820 Если ( is_flag_active< ::boost::msm::InterruptedFlag>() && !is_flag_active< ::boost::msm::EndInterruptFlag<Event> >())
1822   Возвращает true
1823 Возвращает false
```

<a id="sym-1697160"></a>

## boost::msm::back::state_machine::is_event_handling_blocked_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1827 · function

```
bool boost::msm::back::state_machine::is_event_handling_blocked_helper(::boost::mpl::false_ const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1827–1831

```
1830 Возвращает false
```

<a id="sym-1697161"></a>

## boost::msm::back::state_machine::do_handle_prio_msg_queue_deferred_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1832 · function

```
void boost::msm::back::state_machine::do_handle_prio_msg_queue_deferred_queue(EventSource source,HandledEnum handled,::boost::mpl::true_ const &)
```

AST · строки 1832–1846

```
1835 Если (!(EVENT_SOURCE_MSG_QUEUE & source))
1837   Вызывает do_post_msg_queue_helper( ::boost::mpl::bool_< is_no_message_queue<library_sm>::type::value>())
1840   Если (!(EVENT_SOURCE_DEFERRED & source))
1842     Объявляет — handle_defer_helper<library_sm> defer_helper(m_deferred_events_queue);
1843     Вызывает defer_helper.do_handle_deferred(HANDLED_TRUE & handled)
```

<a id="sym-1697162"></a>

## boost::msm::back::state_machine::do_handle_prio_msg_queue_deferred_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1847 · function

```
void boost::msm::back::state_machine::do_handle_prio_msg_queue_deferred_queue(EventSource source,HandledEnum handled,::boost::mpl::false_ const &)
```

AST · строки 1847–1864

```
1850 Если (!(EVENT_SOURCE_DEFERRED & source))
1852   Объявляет — handle_defer_helper<library_sm> defer_helper(m_deferred_events_queue);
1853   Вызывает defer_helper.do_handle_deferred(HANDLED_TRUE & handled)
1857   Если (!(EVENT_SOURCE_MSG_QUEUE & source))
1859     Вызывает do_post_msg_queue_helper( ::boost::mpl::bool_< is_no_message_queue<library_sm>::type::value>())
```

<a id="sym-1697163"></a>

## boost::msm::back::state_machine::do_pre_msg_queue_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1867 · function

```
bool boost::msm::back::state_machine::do_pre_msg_queue_helper(EventType const &,::boost::mpl::true_ const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1867–1871

```
1870 Возвращает true
```

<a id="sym-1697164"></a>

## boost::msm::back::state_machine::do_pre_msg_queue_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1873 · function

```
bool boost::msm::back::state_machine::do_pre_msg_queue_helper(EventType const & evt,::boost::mpl::false_ const &)
```

AST · строки 1873–1893

```
1875 Объявляет — execute_return (library_sm::*pf) (EventType const&, EventSource) = &library_sm::process_event_internal;
1879 Если (m_event_processing)
1882   Вызывает m_events_queue.m_events_queue.push_back( ::boost::bind( pf, this, evt, static_cast<EventSource>(EVENT_SOURCE_DIRECT | EVENT_SOURCE_MSG_QUEUE)))
1887   Возвращает false
1891 Записывает в m_event_processing значение true
1892 Возвращает true
```

<a id="sym-1697165"></a>

## boost::msm::back::state_machine::do_post_msg_queue_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1894 · function

```
void boost::msm::back::state_machine::do_post_msg_queue_helper(::boost::mpl::true_ const &)
```

AST · строки 1894–1897

```
1895 Пустое тело функции.
```

<a id="sym-1697166"></a>

## boost::msm::back::state_machine::do_post_msg_queue_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1898 · function

```
void boost::msm::back::state_machine::do_post_msg_queue_helper(::boost::mpl::false_ const &)
```

Передаёт управление process_message_queue с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1898–1901

```
1900 Вызывает process_message_queue(this)
```

<a id="sym-1697167"></a>

## boost::msm::back::state_machine::do_allow_event_processing_after_transition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1902 · function

```
void boost::msm::back::state_machine::do_allow_event_processing_after_transition(::boost::mpl::true_ const &)
```

AST · строки 1902–1905

```
1903 Пустое тело функции.
```

<a id="sym-1697168"></a>

## boost::msm::back::state_machine::do_allow_event_processing_after_transition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1906 · function

```
void boost::msm::back::state_machine::do_allow_event_processing_after_transition(::boost::mpl::false_ const &)
```

Выполняет присваивание m_event_processing из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1906–1909

```
1908 Записывает в m_event_processing значение false
```

<a id="sym-1697169"></a>

## boost::msm::back::state_machine::do_process_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1912 · function

```
HandledEnum boost::msm::back::state_machine::do_process_helper(EventType const & evt,::boost::mpl::true_ const &,bool is_direct_call)
```

Возвращает результат this->do_process_event с аргументами evt,is_direct_call. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1912–1915

```
1914 Возвращает this->do_process_event(evt,is_direct_call)
```

<a id="sym-1697170"></a>

## boost::msm::back::state_machine::do_process_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1917 · function

```
HandledEnum boost::msm::back::state_machine::do_process_helper(EventType const & evt,::boost::mpl::false_ const &,bool is_direct_call)
```

AST с фрагментами · строки 1917–1935

```
1922 Объявляет — std::exception e;
1923 Операция — BOOST_TRY { return this->do_process_event(evt,is_direct_call)
```

<a id="sym-1697171"></a>

## boost::msm::back::state_machine::handle_defer_helper::handle_defer_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1941 · function

```
boost::msm::back::state_machine::handle_defer_helper::handle_defer_helper(deferred_msg_queue_helper<library_sm> &)
```

AST · строки 1941–1941

```
1941 Пустое тело функции.
```

<a id="sym-1697172"></a>

## boost::msm::back::state_machine::handle_defer_helper::do_handle_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1942 · function

```
void boost::msm::back::state_machine::handle_defer_helper::do_handle_deferred(bool)
```

AST · строки 1942–1944

```
1943 Пустое тело функции.
```

<a id="sym-1697173"></a>

## boost::msm::back::state_machine::handle_defer_helper::sort_greater::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1953 · function

```
bool boost::msm::back::state_machine::handle_defer_helper::sort_greater::operator ()(typename deferred_events_queue_t::value_type const & d1,typename deferred_events_queue_t::value_type const & d2)
```

Результат определяет оператор > для левого операнда d1.second и правого операнда d2.second.

AST · строки 1953–1958

```
1957 Возвращает d1.second > d2.second
```

<a id="sym-1697174"></a>

## boost::msm::back::state_machine::handle_defer_helper::set_sequence::set_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1962 · function

```
boost::msm::back::state_machine::handle_defer_helper::set_sequence::set_sequence(char s)
```

AST · строки 1962–1962

```
1962 Инициализирует — :seq_(s)
1962 Пустое тело функции.
```

<a id="sym-1697175"></a>

## boost::msm::back::state_machine::handle_defer_helper::set_sequence::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1963 · function

```
void boost::msm::back::state_machine::handle_defer_helper::set_sequence::operator ()(typename deferred_events_queue_t::value_type & d)
```

Выполняет присваивание d.second из seq_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1963–1966

```
1965 Записывает в d.second значение seq_
```

<a id="sym-1697176"></a>

## boost::msm::back::state_machine::handle_defer_helper::handle_defer_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1969 · function

```
boost::msm::back::state_machine::handle_defer_helper::handle_defer_helper(deferred_msg_queue_helper<library_sm> & a_queue)
```

AST · строки 1969–1970

```
1969 Инициализирует — : m_events_queue(a_queue)
1970 Пустое тело функции.
```

<a id="sym-1697177"></a>

## boost::msm::back::state_machine::handle_defer_helper::do_handle_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 1971 · function

```
void boost::msm::back::state_machine::handle_defer_helper::do_handle_deferred(bool new_seq=false)
```

AST · строки 1971–2030

```
1977 Если (new_seq)
1979   Операция — ++m_events_queue.m_cur_seq
1982 Объявляет — char& cur_seq = m_events_queue.m_cur_seq;
1987 Объявляет — bool not_only_deferred = false;
1988 Цикл с условием — while (!m_events_queue.m_deferred_events_queue.empty())
1990   Объявляет — typename deferred_events_queue_t::value_type& pair = m_events_queue.m_deferred_events_queue.front();
1993   Если (cur_seq != pair.second)
1995     Выходит из ближайшего цикла или switch — break;
1998   Объявляет — deferred_fct next = pair.first;
1999   Вызывает m_events_queue.m_deferred_events_queue.pop_front()
2000   Объявляет — boost::msm::back::execute_return res = next();
2001   Если (res != ::boost::msm::back::HANDLED_FALSE && res != ::boost::msm::back::HANDLED_DEFERRED)
2003     Записывает в not_only_deferred значение true
2005   Если (not_only_deferred)
2008     Выходит из ближайшего цикла или switch — break;
2011 Если (not_only_deferred)
2016   Вызывает std::stable_sort( m_events_queue.m_deferred_events_queue.begin(), m_events_queue.m_deferred_events_queue.end(), sort_greater() )
2022   Вызывает std::for_each( m_events_queue.m_deferred_events_queue.begin(), m_events_queue.m_deferred_events_queue.end(), set_sequence(m_events_queue.m_cur_seq + 1) )
2028   Вызывает do_handle_deferred(true)
```

<a id="sym-1697178"></a>

## boost::msm::back::state_machine::handle_eventless_transitions_helper::handle_eventless_transitions_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2041 · function

```
boost::msm::back::state_machine::handle_eventless_transitions_helper::handle_eventless_transitions_helper(library_sm *,bool)
```

AST · строки 2041–2041

```
2041 Пустое тело функции.
```

<a id="sym-1697179"></a>

## boost::msm::back::state_machine::handle_eventless_transitions_helper::process_completion_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2042 · function

```
void boost::msm::back::state_machine::handle_eventless_transitions_helper::process_completion_event(EventSource=EVENT_SOURCE_DEFAULT)
```

AST · строки 2042–2042

```
2042 Пустое тело функции.
```

<a id="sym-1697180"></a>

## boost::msm::back::state_machine::handle_eventless_transitions_helper::handle_eventless_transitions_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2049 · function

```
boost::msm::back::state_machine::handle_eventless_transitions_helper::handle_eventless_transitions_helper(library_sm * self_,bool handled_)
```

AST · строки 2049–2049

```
2049 Инициализирует — :self(self_),handled(handled_)
2049 Пустое тело функции.
```

<a id="sym-1697181"></a>

## boost::msm::back::state_machine::handle_eventless_transitions_helper::process_completion_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2050 · function

```
void boost::msm::back::state_machine::handle_eventless_transitions_helper::process_completion_event(EventSource source=EVENT_SOURCE_DEFAULT)
```

AST · строки 2050–2063

```
2052 Операция — typedef typename ::boost::mpl::deref< typename ::boost::mpl::begin< typename find_completion_events<StateType>::type >::type >::type first_completion_event;
2057 Если (handled)
2059   Вызывает self->process_event_internal( first_completion_event(), source | EVENT_SOURCE_DIRECT)
```

<a id="sym-1697182"></a>

## boost::msm::back::state_machine::process_fsm_internal_table::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2077 · function

```
void boost::msm::back::state_machine::process_fsm_internal_table::process(Event const & evt,library_sm * self_,HandledEnum & result)
```

AST · строки 2077–2080

```
2079 Вызывает do_process(evt,self_,result,is_event_processable())
```

<a id="sym-1697183"></a>

## boost::msm::back::state_machine::process_fsm_internal_table::do_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2083 · function

```
void boost::msm::back::state_machine::process_fsm_internal_table::do_process(Event const & evt,library_sm * self_,HandledEnum & result,::boost::mpl::true_)
```

AST · строки 2083–2091

```
2085 Если (result != HANDLED_TRUE)
2087   Операция — typedef dispatch_table<library_sm,complete_table,Event,CompilePolicy> table;
2088   Объявляет — HandledEnum res_internal = table::instance().entries[0](*self_, 0, self_->m_states[0], evt);
2089   Записывает в result значение (HandledEnum)((int)result | (int)res_internal)
```

<a id="sym-1697184"></a>

## boost::msm::back::state_machine::process_fsm_internal_table::do_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2093 · function

```
void boost::msm::back::state_machine::process_fsm_internal_table::do_process(Event const &,library_sm *,HandledEnum &,::boost::mpl::false_)
```

AST · строки 2093–2096

```
2094 Пустое тело функции.
```

<a id="sym-1697185"></a>

## boost::msm::back::state_machine::region_processing_helper::region_processing_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2103 · function

```
boost::msm::back::state_machine::region_processing_helper::region_processing_helper(library_sm * self_,HandledEnum & result_)
```

AST · строки 2103–2104

```
2104 Инициализирует — :self(self_),result(result_)
2104 Пустое тело функции.
```

<a id="sym-1697186"></a>

## boost::msm::back::state_machine::region_processing_helper::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2106 · function

```
void boost::msm::back::state_machine::region_processing_helper::process(Event const & evt)
```

AST · строки 2106–2117

```
2109 Операция — typedef dispatch_table<library_sm,complete_table,Event,CompilePolicy> table;
2111 Объявляет — HandledEnum res = table::instance().entries[self->m_states[0]+1]( *self, 0, self->m_states[0], evt);
2114 Записывает в result значение (HandledEnum)((int)result | (int)res)
2116 Вызывает process_fsm_internal_table<Event>::process(evt,self,result)
```

<a id="sym-1697187"></a>

## boost::msm::back::state_machine::region_processing_helper::In::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2132 · function

```
void boost::msm::back::state_machine::region_processing_helper::In::process(Event const & evt,library_sm * self_,HandledEnum & result_)
```

AST · строки 2132–2142

```
2135 Операция — typedef dispatch_table<library_sm,complete_table,Event,CompilePolicy> table;
2137 Объявляет — HandledEnum res = table::instance().entries[self_->m_states[region_id::value]+1]( *self_, region_id::value , self_->m_states[region_id::value], evt);
2140 Записывает в result_ значение (HandledEnum)((int)result_ | (int)res)
2141 Вызывает In< ::boost::mpl::int_<region_id::value+1> >::process(evt,self_,result_)
```

<a id="sym-1697188"></a>

## boost::msm::back::state_machine::region_processing_helper::In::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2149 · function

```
void boost::msm::back::state_machine::region_processing_helper::In::process(Event const & evt,library_sm * self_,HandledEnum & result_)
```

AST · строки 2149–2153

```
2152 Вызывает process_fsm_internal_table<Event>::process(evt,self_,result_)
```

<a id="sym-1697189"></a>

## boost::msm::back::state_machine::region_processing_helper::region_processing_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2156 · function

```
boost::msm::back::state_machine::region_processing_helper::region_processing_helper(library_sm * self_,HandledEnum & result_)
```

AST · строки 2156–2157

```
2157 Инициализирует — :self(self_),result(result_)
2157 Пустое тело функции.
```

<a id="sym-1697190"></a>

## boost::msm::back::state_machine::region_processing_helper::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2159 · function

```
void boost::msm::back::state_machine::region_processing_helper::process(Event const & evt)
```

AST · строки 2159–2162

```
2161 Вызывает In< ::boost::mpl::int_<0> >::process(evt,self,result)
```

<a id="sym-1697191"></a>

## boost::msm::back::state_machine::process_event_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2171 · function

```
execute_return boost::msm::back::state_machine::process_event_internal(Event const & evt,EventSource source=EVENT_SOURCE_DEFAULT)
```

AST · строки 2171–2214

```
2175 Если (is_event_handling_blocked_helper<Event> ( ::boost::mpl::bool_<has_fsm_blocking_states<library_sm>::type::value>() ) )
2178   Возвращает HANDLED_TRUE
2182 Если (!do_pre_msg_queue_helper<Event> (evt,::boost::mpl::bool_<is_no_message_queue<library_sm>::type::value>()))
2186   Возвращает HANDLED_TRUE
2188 Иначе
2191   Объявляет — HandledEnum handled = this->do_process_helper<Event>( evt, ::boost::mpl::bool_<is_no_exception_thrown<library_sm>::type::value>(), (EVENT_SOURCE_DIRECT & source));
2198   Вызывает do_allow_event_processing_after_transition( ::boost::mpl::bool_<is_no_message_queue<library_sm>::type::value>())
2203   Объявляет — handle_eventless_transitions_helper<library_sm> eventless_helper(this,(HANDLED_TRUE & handled));
2205   Вызывает eventless_helper.process_completion_event(source)
2209   Вызывает do_handle_prio_msg_queue_deferred_queue( source,handled, ::boost::mpl::bool_<has_event_queue_before_deferred_queue<library_sm>::type::value>())
2212   Возвращает handled
```

<a id="sym-1697192"></a>

## boost::msm::back::state_machine::do_process_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2218 · function

```
HandledEnum boost::msm::back::state_machine::do_process_event(Event const & evt,bool is_direct_call)
```

AST · строки 2218–2240

```
2220 Объявляет — HandledEnum handled = HANDLED_FALSE;
2223 Объявляет — region_processing_helper<Derived> helper(this,handled);
2224 Вызывает helper.process(evt)
2232 Если ( (!is_contained() || is_direct_call) && !handled && !is_completion_event<Event>::type::value)
2234   Цикл — for (int i=0; i<nr_regions::value;++i)
2236     Вызывает this->no_transition(evt,*this,this->m_states[i])
2239 Возвращает handled
```

<a id="sym-1697193"></a>

## boost::msm::back::state_machine::no_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2244 · function

```
bool boost::msm::back::state_machine::no_guard(Event const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2244–2244

```
2244 Возвращает true
```

<a id="sym-1697194"></a>

## boost::msm::back::state_machine::no_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2246 · function

```
void boost::msm::back::state_machine::no_action(Event const &)
```

AST · строки 2246–2246

```
2246 Пустое тело функции.
```

<a id="sym-1697195"></a>

## boost::msm::back::state_machine::process_any_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2249 · prototype

```
HandledEnum boost::msm::back::state_machine::process_any_event(::boost::any const & evt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1697196"></a>

## boost::msm::back::state_machine::composite_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2254 · function

```
void boost::msm::back::state_machine::composite_accept()
```

AST · строки 2254–2258

```
2256 Вызывает this->accept()
2257 Вызывает this->visit_current_states()
```

<a id="sym-1697197"></a>

## boost::msm::back::state_machine::call_init::call_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2278 · function

```
boost::msm::back::state_machine::call_init::call_init(Event const & an_event,library_sm * self_)
```

AST · строки 2278–2279

```
2278 Инициализирует — : evt(an_event),self(self_)
2279 Пустое тело функции.
```

<a id="sym-1697198"></a>

## boost::msm::back::state_machine::call_init::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2281 · function

```
void boost::msm::back::state_machine::call_init::operator ()(boost::msm::wrap<State> const &)
```

AST · строки 2281–2284

```
2283 Вызывает execute_entry(::boost::fusion::at_key<State>(self->m_substate_list),evt,*self)
```

<a id="sym-1697199"></a>

## boost::msm::back::state_machine::FlagHelper::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2293 · function

```
bool boost::msm::back::state_machine::FlagHelper::helper(library_sm const & sm,flag_handler *)
```

AST · строки 2293–2297

```
2296 Возвращает sm.is_flag_active<Flag,Flag_OR>()
```

<a id="sym-1697200"></a>

## boost::msm::back::state_machine::FlagHelper::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2302 · function

```
bool boost::msm::back::state_machine::FlagHelper::helper(library_sm const & sm,flag_handler * flags_entries)
```

AST · строки 2302–2306

```
2305 Возвращает flags_entries[sm.current_state()[0]](sm)
```

<a id="sym-1697201"></a>

## boost::msm::back::state_machine::FlagHandler::flag_true

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2313 · function

```
bool boost::msm::back::state_machine::FlagHandler::flag_true(library_sm const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2313–2316

```
2315 Возвращает true
```

<a id="sym-1697202"></a>

## boost::msm::back::state_machine::FlagHandler::flag_false

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2317 · function

```
bool boost::msm::back::state_machine::FlagHandler::flag_false(library_sm const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2317–2320

```
2319 Возвращает false
```

<a id="sym-1697203"></a>

## boost::msm::back::state_machine::FlagHandler::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2321 · function

```
bool boost::msm::back::state_machine::FlagHandler::forward(library_sm const & fsm)
```

AST · строки 2321–2324

```
2323 Возвращает ::boost::fusion::at_key<StateType>(fsm.m_substate_list).template is_flag_active<Flag>()
```

<a id="sym-1697204"></a>

## boost::msm::back::state_machine::init_flags::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2332 · function

```
void boost::msm::back::state_machine::init_flags::helper(flag_handler * an_entry,int offset,::boost::mpl::true_ const &)
```

AST · строки 2332–2336

```
2335 Записывает в an_entry[offset] значение &FlagHandler<T,Flag>::forward
```

<a id="sym-1697205"></a>

## boost::msm::back::state_machine::init_flags::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2338 · function

```
void boost::msm::back::state_machine::init_flags::helper(flag_handler * an_entry,int offset,::boost::mpl::false_ const &)
```

AST · строки 2338–2342

```
2341 Записывает в an_entry[offset] значение &FlagHandler<T,Flag>::flag_false
```

<a id="sym-1697206"></a>

## boost::msm::back::state_machine::init_flags::init_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2347 · function

```
boost::msm::back::state_machine::init_flags::init_flags(flag_handler * entries_)
```

AST · строки 2347–2349

```
2348 Инициализирует — : entries(entries_)
2349 Пустое тело функции.
```

<a id="sym-1697207"></a>

## boost::msm::back::state_machine::init_flags::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2353 · function

```
void boost::msm::back::state_machine::init_flags::operator ()(::boost::msm::wrap<StateType> const &)
```

AST с фрагментами · строки 2353–2374

```
2355 Операция — typedef typename get_flag_list<StateType>::type flags;
2356 Операция — typedef typename ::boost::mpl::contains<flags,Flag >::type found;
2358 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,StateType>::type::value))
2358 Операция — ;
2359 Если (found::type::value)
2362   Записывает в entries[state_id] значение &FlagHandler<StateType,Flag>::flag_true
2364 Иначе
2367   Операция — typedef typename ::boost::mpl::and_< typename is_composite_state<StateType>::type, typename ::boost::mpl::not_< typename has_non_forwarding_flag<Flag>::type>::type >::type composite_no_forward;
2372   Вызывает helper<StateType>(entries,state_id,::boost::mpl::bool_<composite_no_forward::type::value>())
```

<a id="sym-1697208"></a>

## boost::msm::back::state_machine::get_entries_for_flag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2378 · function

```
flag_handler * boost::msm::back::state_machine::get_entries_for_flag() const
```

AST с фрагментами · строки 2378–2389

```
2380 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, max_state = (mpl::size<state_list>::value))
2380 Операция — ;
2382 Объявляет — static flag_handler flags_entries[max_state];
2384 Объявляет — static flag_handler* flags_entries_ptr = (::boost::mpl::for_each<state_list, boost::msm::wrap< ::boost::mpl::placeholders::_1> > (init_flags<Flag>(flags_entries)), flags_entries);
2388 Возвращает flags_entries_ptr
```

<a id="sym-1697209"></a>

## boost::msm::back::state_machine::create_state_helper::set_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2395 · function

```
void boost::msm::back::state_machine::create_state_helper::set_sm(library_sm *)
```

AST · строки 2395–2398

```
2396 Пустое тело функции.
```

<a id="sym-1697210"></a>

## boost::msm::back::state_machine::create_state_helper::set_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2404 · function

```
void boost::msm::back::state_machine::create_state_helper::set_sm(library_sm * sm)
```

AST · строки 2404–2408

```
2407 Вызывает ::boost::fusion::at_key<State>(sm->m_substate_list).set_sm_ptr(sm)
```

<a id="sym-1697211"></a>

## boost::msm::back::state_machine::set_containing_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2451 · function

```
void boost::msm::back::state_machine::set_containing_sm(ContainingSM * sm)
```

AST · строки 2451–2455

```
2453 Записывает в m_is_included значение true
2454 Вызывает ::boost::fusion::for_each(m_substate_list,add_state<ContainingSM>(this,sm))
```

<a id="sym-1697212"></a>

## boost::msm::back::state_machine::add_state::add_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2464 · function

```
boost::msm::back::state_machine::add_state::add_state(library_sm * self_,ContainingSM * sm)
```

AST · строки 2464–2465

```
2465 Инициализирует — : self(self_),containing_sm(sm)
2465 Пустое тело функции.
```

<a id="sym-1697213"></a>

## boost::msm::back::state_machine::add_state::new_state_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2471 · function

```
::boost::enable_if<typename is_composite_state<StateType>::type,void>::type boost::msm::back::state_machine::add_state::new_state_helper(boost::msm::back::dummy<0>=0) const
```

AST · строки 2471–2474

```
2473 Вызывает ::boost::fusion::at_key<StateType>(self->m_substate_list).set_containing_sm(containing_sm)
```

<a id="sym-1697214"></a>

## boost::msm::back::state_machine::add_state::new_state_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2484 · function

```
boost::msm::back::state_machine::add_state::new_state_helper(::boost::msm::back::dummy<1>=0) const
```

AST · строки 2484–2487

```
2485 Пустое тело функции.
```

<a id="sym-1697215"></a>

## boost::msm::back::state_machine::add_state::new_state_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2491 · function

```
::boost::enable_if<typename is_pseudo_exit<StateType>::type,void>::type boost::msm::back::state_machine::add_state::new_state_helper(::boost::msm::back::dummy<2>=0) const
```

AST · строки 2491–2498

```
2493 Объявляет — execute_return (ContainingSM::*pf) (typename StateType::event const& evt)= &ContainingSM::process_event;
2495 Объявляет — ::boost::function<execute_return (typename StateType::event const&)> fct = ::boost::bind(pf,containing_sm,::boost::placeholders::_1);
2497 Вызывает ::boost::fusion::at_key<StateType>(self->m_substate_list).set_forward_fct(fct)
```

<a id="sym-1697216"></a>

## boost::msm::back::state_machine::add_state::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2501 · function

```
void boost::msm::back::state_machine::add_state::operator ()(State const &) const
```

AST с фрагментами · строки 2501–2511

```
2504 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,State>::value))
2504 Операция — ;
2506 Операция — this->new_state_helper<State>(), create_state_helper<State>::set_sm(self)
2509 Вызывает visitor_helper(state_id,::boost::fusion::at_key<State>(self->m_substate_list), ::boost::mpl::bool_<has_accept_sig<State>::type::value>())
```

<a id="sym-1697217"></a>

## boost::msm::back::state_machine::add_state::visitor_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2515 · function

```
void boost::msm::back::state_machine::add_state::visitor_helper(int id,StateType & astate,::boost::mpl::true_ const &) const
```

AST · строки 2515–2519

```
2517 Вызывает visitor_args<StateType,StateType::accept_sig::args_number>:: template helper<StateType>(self,id,astate)
```

<a id="sym-1697218"></a>

## boost::msm::back::state_machine::add_state::visitor_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2521 · function

```
void boost::msm::back::state_machine::add_state::visitor_helper(int,StateType &,::boost::mpl::false_ const &) const
```

AST · строки 2521–2524

```
2522 Пустое тело функции.
```

<a id="sym-1697219"></a>

## boost::msm::back::state_machine::copy_helper::copy_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2533 · function

```
boost::msm::back::state_machine::copy_helper::copy_helper(library_sm * sm)
```

AST · строки 2533–2534

```
2533 Инициализирует — : m_sm(sm)
2534 Пустое тело функции.
```

<a id="sym-1697220"></a>

## boost::msm::back::state_machine::copy_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2536 · function

```
void boost::msm::back::state_machine::copy_helper::operator ()(::boost::msm::wrap<StateType> const &)
```

AST с фрагментами · строки 2536–2544

```
2538 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,StateType>::type::value))
2538 Операция — ;
2540 Вызывает visitor_helper<StateType>(state_id)
2543 Вызывает create_state_helper<StateType>::set_sm(m_sm)
```

<a id="sym-1697221"></a>

## boost::msm::back::state_machine::copy_helper::visitor_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2547 · function

```
::boost::enable_if<typename has_accept_sig<StateType>::type,void>::type boost::msm::back::state_machine::copy_helper::visitor_helper(int id) const
```

AST · строки 2547–2551

```
2549 Вызывает visitor_args<StateType,StateType::accept_sig::args_number>::template helper<StateType> (m_sm,id,::boost::fusion::at_key<StateType>(m_sm->m_substate_list))
```

<a id="sym-1697222"></a>

## boost::msm::back::state_machine::copy_helper::visitor_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2554 · function

```
::boost::disable_if<typename has_accept_sig<StateType>::type,void>::type boost::msm::back::state_machine::copy_helper::visitor_helper(int) const
```

AST · строки 2554–2557

```
2555 Пустое тело функции.
```

<a id="sym-1697223"></a>

## boost::msm::back::state_machine::region_copy_helper::do_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2565 · function

```
void boost::msm::back::state_machine::region_copy_helper::do_copy(library_sm * self_,library_sm const & rhs)
```

AST · строки 2565–2569

```
2567 Записывает в self_->m_states[region_id::value] значение rhs.m_states[region_id::value]
2568 Вызывает region_copy_helper< ::boost::mpl::int_<region_id::value+1> >::do_copy(self_,rhs)
```

<a id="sym-1697224"></a>

## boost::msm::back::state_machine::region_copy_helper::do_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2575 · function

```
void boost::msm::back::state_machine::region_copy_helper::do_copy(library_sm *,library_sm const &)
```

AST · строки 2575–2575

```
2575 Пустое тело функции.
```

<a id="sym-1697225"></a>

## boost::msm::back::state_machine::do_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2578 · function

```
void boost::msm::back::state_machine::do_copy(library_sm const & rhs,::boost::msm::back::dummy<0>=0)
```

AST · строки 2578–2593

```
2582 Вызывает region_copy_helper< ::boost::mpl::int_<0> >::do_copy(this,rhs)
2583 Записывает в m_events_queue значение rhs.m_events_queue
2584 Записывает в m_deferred_events_queue значение rhs.m_deferred_events_queue
2585 Записывает в m_history значение rhs.m_history
2586 Записывает в m_event_processing значение rhs.m_event_processing
2587 Записывает в m_is_included значение rhs.m_is_included
2588 Записывает в m_substate_list значение rhs.m_substate_list
2591 Вызывает ::boost::mpl::for_each<state_list, ::boost::msm::wrap< ::boost::mpl::placeholders::_1> > (copy_helper(this))
```

<a id="sym-1697226"></a>

## boost::msm::back::state_machine::entry_exit_helper::entry_exit_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2600 · function

```
boost::msm::back::state_machine::entry_exit_helper::entry_exit_helper(int id,Event const & e,library_sm * self_)
```

AST · строки 2600–2601

```
2600 Инициализирует — : state_id(id),evt(e),self(self_)
2601 Пустое тело функции.
```

<a id="sym-1697227"></a>

## boost::msm::back::state_machine::entry_exit_helper::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2605 · function

```
::boost::enable_if<typename IsEntry::type,void>::type boost::msm::back::state_machine::entry_exit_helper::helper(::boost::msm::back::dummy<0>=0)
```

AST с фрагментами · строки 2605–2612

```
2607 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, id = (get_state_id<stt,State>::value))
2607 Операция — ;
2608 Если (id == state_id)
2610   Вызывает execute_entry<State>(::boost::fusion::at_key<State>(self->m_substate_list),evt,*self)
```

<a id="sym-1697228"></a>

## boost::msm::back::state_machine::entry_exit_helper::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2616 · function

```
boost::disable_if<typename IsEntry::type,void>::type boost::msm::back::state_machine::entry_exit_helper::helper(::boost::msm::back::dummy<1>=0)
```

AST с фрагментами · строки 2616–2623

```
2618 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, id = (get_state_id<stt,State>::value))
2618 Операция — ;
2619 Если (id == state_id)
2621   Вызывает execute_exit<State>(::boost::fusion::at_key<State>(self->m_substate_list),evt,*self)
```

<a id="sym-1697229"></a>

## boost::msm::back::state_machine::entry_exit_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2626 · function

```
void boost::msm::back::state_machine::entry_exit_helper::operator ()(::boost::msm::wrap<State> const &)
```

AST · строки 2626–2629

```
2628 Вызывает entry_exit_helper<Event,is_entry>::template helper< ::boost::mpl::bool_<is_entry>,State >()
```

<a id="sym-1697230"></a>

## boost::msm::back::state_machine::region_start_helper::do_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2641 · function

```
void boost::msm::back::state_machine::region_start_helper::do_start(library_sm * self_,Event const & incomingEvent)
```

AST · строки 2641–2648

```
2644 Вызывает ::boost::mpl::for_each<state_list, ::boost::msm::wrap< ::boost::mpl::placeholders::_1> > (entry_exit_helper<Event,true>(self_->m_states[region_id::value],incomingEvent,self_))
2646 Вызывает region_start_helper < ::boost::mpl::int_<region_id::value+1> >::do_start(self_,incomingEvent)
```

<a id="sym-1697231"></a>

## boost::msm::back::state_machine::region_start_helper::do_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2655 · function

```
void boost::msm::back::state_machine::region_start_helper::do_start(library_sm *,Event const &)
```

AST · строки 2655–2655

```
2655 Пустое тело функции.
```

<a id="sym-1697232"></a>

## boost::msm::back::state_machine::internal_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2659 · function

```
void boost::msm::back::state_machine::internal_start(Event const & incomingEvent)
```

AST · строки 2659–2665

```
2661 Вызывает region_start_helper< ::boost::mpl::int_<0> >::do_start(this,incomingEvent)
2663 Объявляет — handle_eventless_transitions_helper<library_sm> eventless_helper(this,true);
2664 Вызывает eventless_helper.process_completion_event()
```

<a id="sym-1697233"></a>

## boost::msm::back::state_machine::direct_event_start_helper::direct_event_start_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2690 · function

```
boost::msm::back::state_machine::direct_event_start_helper::direct_event_start_helper(library_sm * self_)
```

AST · строки 2690–2690

```
2690 Инициализирует — :self(self_)
2690 Пустое тело функции.
```

<a id="sym-1697234"></a>

## boost::msm::back::state_machine::direct_event_start_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2694 · function

```
::boost::disable_if<typename has_direct_entry<EventType>::type,void>::type boost::msm::back::state_machine::direct_event_start_helper::operator ()(EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<0>=0)
```

AST · строки 2694–2698

```
2696 Вызывает (static_cast<Derived*>(self))->on_entry(evt,fsm)
2697 Вызывает self->internal_start(evt)
```

<a id="sym-1697235"></a>

## boost::msm::back::state_machine::direct_event_start_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2711 · function

```
boost::msm::back::state_machine::direct_event_start_helper::operator ()(EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<1>=0)
```

AST · строки 2711–2720

```
2713 Вызывает (static_cast<Derived*>(self))->on_entry(evt,fsm)
2714 Объявляет — int state_id = get_state_id<stt,typename EventType::active_state::wrapped_entry>::value;
2715 Вызывает BOOST_STATIC_ASSERT(find_region_id<typename EventType::active_state::wrapped_entry>::region_index >= 0)
2716 Вызывает BOOST_STATIC_ASSERT(find_region_id<typename EventType::active_state::wrapped_entry>::region_index < nr_regions::value)
2718 Записывает в self->m_states[find_region_id<typename EventType::active_state::wrapped_entry>::region_index] значение state_id
2719 Вызывает self->internal_start(evt.m_event)
```

<a id="sym-1697236"></a>

## boost::msm::back::state_machine::direct_event_start_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2733 · function

```
boost::msm::back::state_machine::direct_event_start_helper::operator ()(EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<2>=0)
```

AST · строки 2733–2741

```
2735 Вызывает (static_cast<Derived*>(self))->on_entry(evt,fsm)
2736 Вызывает ::boost::mpl::for_each<typename EventType::active_state, ::boost::msm::wrap< ::boost::mpl::placeholders::_1> > (fork_helper<EventType>(self,evt))
2740 Вызывает self->internal_start(evt.m_event)
```

<a id="sym-1697237"></a>

## boost::msm::back::state_machine::direct_event_start_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2748 · function

```
::boost::enable_if<typename is_pseudo_entry<typename EventType::active_state>::type,void>::type boost::msm::back::state_machine::direct_event_start_helper::operator ()(EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<3>=0)
```

AST · строки 2748–2761

```
2751 Вызывает (static_cast<Derived*>(self))->on_entry(evt,fsm)
2752 Объявляет — int state_id = get_state_id<stt,typename EventType::active_state::wrapped_entry>::value;
2753 Вызывает BOOST_STATIC_ASSERT(find_region_id<typename EventType::active_state::wrapped_entry>::region_index >= 0)
2754 Вызывает BOOST_STATIC_ASSERT(find_region_id<typename EventType::active_state::wrapped_entry>::region_index < nr_regions::value)
2756 Записывает в self->m_states[find_region_id<typename EventType::active_state::wrapped_entry>::region_index] значение state_id
2757 Вызывает self->internal_start(evt.m_event)
2760 Вызывает self->process_event(evt.m_event)
```

<a id="sym-1697238"></a>

## boost::msm::back::state_machine::direct_event_start_helper::fork_helper::fork_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2768 · function

```
boost::msm::back::state_machine::direct_event_start_helper::fork_helper::fork_helper(library_sm * self_,EventType const & evt_)
```

AST · строки 2768–2769

```
2768 Инициализирует — : helper_self(self_),helper_evt(evt_)
2769 Пустое тело функции.
```

<a id="sym-1697239"></a>

## boost::msm::back::state_machine::direct_event_start_helper::fork_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2771 · function

```
void boost::msm::back::state_machine::direct_event_start_helper::fork_helper::operator ()(::boost::msm::wrap<StateType> const &)
```

AST · строки 2771–2777

```
2773 Объявляет — int state_id = get_state_id<stt,typename StateType::wrapped_entry>::value;
2774 Вызывает BOOST_STATIC_ASSERT(find_region_id<typename StateType::wrapped_entry>::region_index >= 0)
2775 Вызывает BOOST_STATIC_ASSERT(find_region_id<typename StateType::wrapped_entry>::region_index < nr_regions::value)
2776 Записывает в helper_self->m_states[find_region_id<typename StateType::wrapped_entry>::region_index] значение state_id
```

<a id="sym-1697240"></a>

## boost::msm::back::state_machine::region_entry_exit_helper::do_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2789 · function

```
void boost::msm::back::state_machine::region_entry_exit_helper::do_entry(library_sm * self_,Event const & incomingEvent)
```

AST · строки 2789–2795

```
2791 Записывает в self_->m_states[region_id::value] значение self_->m_history.history_entry(incomingEvent)[region_id::value]
2793 Вызывает region_entry_exit_helper < ::boost::mpl::int_<region_id::value+1> >::do_entry(self_,incomingEvent)
```

<a id="sym-1697241"></a>

## boost::msm::back::state_machine::region_entry_exit_helper::do_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2797 · function

```
void boost::msm::back::state_machine::region_entry_exit_helper::do_exit(library_sm * self_,Event const & incomingEvent)
```

AST · строки 2797–2803

```
2799 Вызывает ::boost::mpl::for_each<state_list, ::boost::msm::wrap< ::boost::mpl::placeholders::_1> > (entry_exit_helper<Event,false>(self_->m_states[region_id::value],incomingEvent,self_))
2801 Вызывает region_entry_exit_helper < ::boost::mpl::int_<region_id::value+1> >::do_exit(self_,incomingEvent)
```

<a id="sym-1697242"></a>

## boost::msm::back::state_machine::region_entry_exit_helper::do_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2810 · function

```
void boost::msm::back::state_machine::region_entry_exit_helper::do_entry(library_sm *,Event const &)
```

AST · строки 2810–2810

```
2810 Пустое тело функции.
```

<a id="sym-1697243"></a>

## boost::msm::back::state_machine::region_entry_exit_helper::do_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2812 · function

```
void boost::msm::back::state_machine::region_entry_exit_helper::do_exit(library_sm *,Event const &)
```

AST · строки 2812–2812

```
2812 Пустое тело функции.
```

<a id="sym-1697244"></a>

## boost::msm::back::state_machine::do_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2816 · function

```
void boost::msm::back::state_machine::do_entry(Event const & incomingEvent,FsmType & fsm)
```

AST · строки 2816–2830

```
2819 Вызывает region_entry_exit_helper< ::boost::mpl::int_<0> >::do_entry(this,incomingEvent)
2821 Записывает в m_event_processing значение true
2823 Вызывает direct_event_start_helper(this)(incomingEvent,fsm)
2825 Записывает в m_event_processing значение false
2827 Объявляет — handle_defer_helper<library_sm> defer_helper(m_deferred_events_queue);
2828 Вызывает defer_helper.do_handle_deferred(true)
2829 Вызывает process_message_queue(this)
```

<a id="sym-1697245"></a>

## boost::msm::back::state_machine::do_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2832 · function

```
void boost::msm::back::state_machine::do_exit(Event const & incomingEvent,FsmType & fsm)
```

AST · строки 2832–2846

```
2836 Вызывает region_entry_exit_helper< ::boost::mpl::int_<0> >::do_exit(this,incomingEvent)
2838 Вызывает (static_cast<Derived*>(this))->on_exit(incomingEvent,fsm)
2840 Вызывает m_history.history_exit(this->m_states)
2842 Если (!m_history.process_deferred_events(incomingEvent))
2844   Вызывает clear_deferred_queue()
```

<a id="sym-1697246"></a>

## boost::msm::back::state_machine::call_no_transition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2854 · function

```
HandledEnum boost::msm::back::state_machine::call_no_transition(library_sm &,int,int,Event const &)
```

AST · строки 2854–2857

```
2856 Возвращает HANDLED_FALSE
```

<a id="sym-1697247"></a>

## boost::msm::back::state_machine::call_no_transition_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2860 · function

```
HandledEnum boost::msm::back::state_machine::call_no_transition_internal(library_sm &,int,int,Event const &)
```

AST · строки 2860–2865

```
2864 Возвращает HANDLED_FALSE
```

<a id="sym-1697248"></a>

## boost::msm::back::state_machine::defer_transition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2868 · function

```
HandledEnum boost::msm::back::state_machine::defer_transition(library_sm & fsm,int,int,Event const & e)
```

AST · строки 2868–2872

```
2870 Вызывает fsm.defer_event(e)
2871 Возвращает HANDLED_DEFERRED
```

<a id="sym-1697249"></a>

## boost::msm::back::state_machine::default_eventless_transition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2876 · function

```
HandledEnum boost::msm::back::state_machine::default_eventless_transition(library_sm &,int,int,Event const &)
```

AST · строки 2876–2879

```
2878 Возвращает HANDLED_FALSE
```

<a id="sym-1697250"></a>

## boost::msm::back::state_machine::process_message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2885 · function

```
void boost::msm::back::state_machine::process_message_queue(StateType *,typename::boost::disable_if<typename is_no_message_queue<StateType>::type,void>::type * =0)
```

AST · строки 2885–2895

```
2889 Цикл с условием — while (!m_events_queue.m_events_queue.empty())
2891   Объявляет — transition_fct next = m_events_queue.m_events_queue.front();
2892   Вызывает m_events_queue.m_events_queue.pop_front()
2893   Вызывает next()
```

<a id="sym-1697251"></a>

## boost::msm::back::state_machine::process_message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2897 · function

```
void boost::msm::back::state_machine::process_message_queue(StateType *,typename::boost::enable_if<typename is_no_message_queue<StateType>::type,void>::type * =0)
```

AST · строки 2897–2901

```
2899 Пустое тело функции.
```

<a id="sym-1697252"></a>

## boost::msm::back::state_machine::remove_direct_entry_event_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2907 · function

```
boost::enable_if<typename has_direct_entry<EventType>::type,typename EventType::contained_event const &>::type boost::msm::back::state_machine::remove_direct_entry_event_wrapper(EventType const & evt,boost::msm::back::dummy<0>=0)
```

AST · строки 2907–2910

```
2909 Возвращает evt.m_event
```

<a id="sym-1697253"></a>

## boost::msm::back::state_machine::remove_direct_entry_event_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2913 · function

```
boost::disable_if<typename has_direct_entry<EventType>::type,EventType const &>::type boost::msm::back::state_machine::remove_direct_entry_event_wrapper(EventType const & evt,boost::msm::back::dummy<1>=0)
```

AST · строки 2913–2917

```
2916 Возвращает evt
```

<a id="sym-1697254"></a>

## boost::msm::back::state_machine::execute_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2924 · function

```
boost::enable_if<typename is_composite_state<StateType>::type,void>::type boost::msm::back::state_machine::execute_entry(StateType & astate,EventType const & evt,FsmType & fsm,boost::msm::back::dummy<0>=0)
```

Передаёт управление astate.do_entry с аргументами evt,fsm. Сам вызов записан как отдельная инструкция.

AST · строки 2924–2928

```
2927 Вызывает astate.do_entry(evt,fsm)
```

<a id="sym-1697255"></a>

## boost::msm::back::state_machine::execute_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2935 · function

```
boost::msm::back::state_machine::execute_entry(StateType & astate,EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<1>=0)
```

AST · строки 2935–2939

```
2938 Вызывает astate.on_entry(remove_direct_entry_event_wrapper(evt),fsm)
```

<a id="sym-1697256"></a>

## boost::msm::back::state_machine::execute_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2944 · function

```
::boost::enable_if<typename is_pseudo_exit<StateType>::type,void>::type boost::msm::back::state_machine::execute_entry(StateType & astate,EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<2>=0)
```

AST · строки 2944–2950

```
2948 Вызывает astate.on_entry(evt,fsm)
2949 Вызывает astate.forward_event(evt)
```

<a id="sym-1697257"></a>

## boost::msm::back::state_machine::execute_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2954 · function

```
::boost::enable_if<typename is_composite_state<StateType>::type,void>::type boost::msm::back::state_machine::execute_exit(StateType & astate,EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<0>=0)
```

Передаёт управление astate.do_exit с аргументами evt,fsm. Сам вызов записан как отдельная инструкция.

AST · строки 2954–2957

```
2956 Вызывает astate.do_exit(evt,fsm)
```

<a id="sym-1697258"></a>

## boost::msm::back::state_machine::execute_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2961 · function

```
::boost::disable_if<typename is_composite_state<StateType>::type,void>::type boost::msm::back::state_machine::execute_exit(StateType & astate,EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<1>=0)
```

Передаёт управление astate.on_exit с аргументами evt,fsm. Сам вызов записан как отдельная инструкция.

AST · строки 2961–2965

```
2964 Вызывает astate.on_exit(evt,fsm)
```

<a id="sym-1697259"></a>

## boost::msm::back::state_machine::convert_event_and_execute_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2973 · function

```
boost::msm::back::state_machine::convert_event_and_execute_entry(StateType & astate,EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<1>=0)
```

AST · строки 2973–2977

```
2976 Вызывает execute_entry<StateType>(astate,evt,fsm)
```

<a id="sym-1697260"></a>

## boost::msm::back::state_machine::convert_event_and_execute_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2983 · function

```
boost::msm::back::state_machine::convert_event_and_execute_entry(StateType & astate,EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<0>=0)
```

AST · строки 2983–2987

```
2986 Вызывает execute_entry(astate,msm::back::direct_entry_event<TargetType,EventType>(evt),fsm)
```

<a id="sym-1697261"></a>

## boost::msm::back::state_machine::fill_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 2991 · function

```
void boost::msm::back::state_machine::fill_states(ContainingSM * containing_sm=0)
```

AST с фрагментами · строки 2991–3003

```
2994 Вызывает FsmCheckPolicy::template check_orthogonality<library_sm>()
2996 Вызывает FsmCheckPolicy::template check_unreachable_states<library_sm>()
2998 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, max_state = (mpl::size<state_list>::value))
2998 Операция — ;
3000 Вызывает m_visitors.fill_visitors(max_state)
3001 Вызывает ::boost::fusion::for_each(m_substate_list,add_state<ContainingSM>(this,containing_sm))
```

<a id="sym-1697262"></a>

## boost::msm::back::state_machine::msg_queue_helper::msg_queue_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/state_machine.hpp, строка 3010 · function

```
boost::msm::back::state_machine::msg_queue_helper::msg_queue_helper()
```

AST · строки 3010–3010

```
3010 Инициализирует — :m_events_queue()
3010 Пустое тело функции.
```

<a id="sym-1697263"></a>

## boost::msm::back::fill_state_names::fill_state_names

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/tools.hpp, строка 29 · function

```
boost::msm::back::fill_state_names::fill_state_names(char const ** names)
```

AST · строки 29–29

```
29 Инициализирует — :m_names(names)
29 Пустое тело функции.
```

<a id="sym-1697264"></a>

## boost::msm::back::fill_state_names::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/tools.hpp, строка 31 · function

```
void boost::msm::back::fill_state_names::operator ()(boost::msm::wrap<StateType> const &)
```

AST · строки 31–34

```
33 Записывает в m_names[get_state_id<stt,StateType>::value] значение typeid(StateType).name()
```

<a id="sym-1697265"></a>

## boost::msm::back::get_state_name::get_state_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/tools.hpp, строка 43 · function

```
boost::msm::back::get_state_name::get_state_name(std::string & name_to_fill,int state_id)
```

AST · строки 43–43

```
43 Инициализирует — :m_name(name_to_fill),m_state_id(state_id)
43 Пустое тело функции.
```

<a id="sym-1697266"></a>

## boost::msm::back::get_state_name::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/tools.hpp, строка 45 · function

```
void boost::msm::back::get_state_name::operator ()(boost::msm::wrap<StateType> const &)
```

AST · строки 45–51

```
47 Если (get_state_id<stt,StateType>::value == m_state_id)
49   Записывает в m_name значение typeid(StateType).name()
```

<a id="sym-1697267"></a>

## boost::msm::back::display_type::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back/tools.hpp, строка 61 · function

```
void boost::msm::back::display_type::operator ()(boost::msm::wrap<Type> const &)
```

AST · строки 61–64

```
63 Операция — std::cout << typeid(Type).name() << std::endl
```

<a id="sym-1697268"></a>

## boost::msm::back11::dispatch_table::chain_row::execute_helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 67 · function

```
boost::msm::back::HandledEnum boost::msm::back11::dispatch_table::chain_row::execute_helper::execute(Fsm &,int,int,Event &,::boost::mpl::true_ const &)
```

AST · строки 67–71

```
70 Возвращает ::boost::msm::back::HANDLED_FALSE
```

<a id="sym-1697269"></a>

## boost::msm::back11::dispatch_table::chain_row::execute_helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 76 · function

```
boost::msm::back::HandledEnum boost::msm::back11::dispatch_table::chain_row::execute_helper::execute(Fsm & fsm,int region_index,int state,Event & evt,::boost::mpl::false_ const &)
```

AST · строки 76–96

```
80 Операция — typedef typename ::boost::mpl::front<Sequence>::type first_row;
81 Объявляет — boost::msm::back::HandledEnum res = first_row::execute(fsm,region_index,state,evt);
82 Если (::boost::msm::back::HANDLED_TRUE!=res && ::boost::msm::back::HANDLED_DEFERRED!=res)
85   Объявляет — boost::msm::back::HandledEnum sub_res = execute<typename ::boost::mpl::pop_front<Sequence>::type>(fsm,region_index,state,evt, ::boost::mpl::bool_< ::boost::mpl::empty<typename ::boost::mpl::pop_front<Sequence>::type>::type::value>());
90   Если ((::boost::msm::back::HANDLED_FALSE==sub_res) && (::boost::msm::back::HANDLED_GUARD_REJECT==res) )
91     Возвращает ::boost::msm::back::HANDLED_GUARD_REJECT
92   Иначе
93     Возвращает sub_res
95 Возвращает res
```

<a id="sym-1697270"></a>

## boost::msm::back11::dispatch_table::chain_row::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 99 · function

```
boost::msm::back::HandledEnum boost::msm::back11::dispatch_table::chain_row::execute(Fsm & fsm,int region_index,int state,Event & evt)
```

AST · строки 99–104

```
102 Возвращает execute_helper::template execute<Seq>(fsm,region_index,state,evt, ::boost::mpl::bool_< ::boost::mpl::empty<Seq>::type::value>())
```

<a id="sym-1697271"></a>

## boost::msm::back11::dispatch_table::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 189 · prototype

```
boost::msm::back11::dispatch_table::BOOST_STATIC_CONSTANT(int,max_state=(::boost::mpl::size<state_list>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1697272"></a>

## boost::msm::back11::dispatch_table::convert_event_and_forward::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 194 · function

```
boost::msm::back::HandledEnum boost::msm::back11::dispatch_table::convert_event_and_forward::execute(Fsm & fsm,int region_index,int state,Event & evt)
```

AST · строки 194–198

```
196 Объявляет — typename Transition::transition_event forwarded(evt);
197 Возвращает Transition::execute(fsm,region_index,state,forwarded)
```

<a id="sym-1697273"></a>

## boost::msm::back11::dispatch_table::init_cell::init_cell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 225 · function

```
boost::msm::back11::dispatch_table::init_cell::init_cell(dispatch_table * self_)
```

AST · строки 225–227

```
226 Инициализирует — : self(self_)
227 Пустое тело функции.
```

<a id="sym-1697274"></a>

## boost::msm::back11::dispatch_table::init_cell::init_event_base_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 234 · function

```
::boost::disable_if<typename::boost::is_same<typename Transition::current_state_type,Fsm>::type,void>::type boost::msm::back11::dispatch_table::init_cell::init_event_base_case(Transition const &,::boost::mpl::true_ const &,::boost::mpl::false_ const &) const
```

AST с фрагментами · строки 234–242

```
236 Операция — typedef typename create_stt<Fsm>::type stt;
237 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,typename Transition::current_state_type>::value))
238 Операция — ;
240 Записывает в self->entries[state_id+1] значение reinterpret_cast<cell>( reinterpret_cast<std::uintptr_t>(&Transition::execute))
```

<a id="sym-1697275"></a>

## boost::msm::back11::dispatch_table::init_cell::init_event_base_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 247 · function

```
::boost::enable_if<typename::boost::is_same<typename Transition::current_state_type,Fsm>::type,void>::type boost::msm::back11::dispatch_table::init_cell::init_event_base_case(Transition const &,::boost::mpl::true_ const &,::boost::mpl::false_ const &) const
```

AST · строки 247–250

```
249 Записывает в self->entries[0] значение reinterpret_cast<cell>(&Transition::execute)
```

<a id="sym-1697276"></a>

## boost::msm::back11::dispatch_table::init_cell::init_event_base_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 258 · function

```
::boost::disable_if<typename::boost::is_same<typename Transition::current_state_type,Fsm>::type,void>::type boost::msm::back11::dispatch_table::init_cell::init_event_base_case(Transition const &,::boost::mpl::false_ const &,::boost::mpl::true_ const &) const
```

AST с фрагментами · строки 258–264

```
260 Операция — typedef typename create_stt<Fsm>::type stt;
261 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,typename Transition::current_state_type>::value))
262 Операция — ;
263 Записывает в self->entries[state_id+1] значение &convert_event_and_forward<Transition>::execute
```

<a id="sym-1697277"></a>

## boost::msm::back11::dispatch_table::init_cell::init_event_base_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 269 · function

```
::boost::enable_if<typename::boost::is_same<typename Transition::current_state_type,Fsm>::type,void>::type boost::msm::back11::dispatch_table::init_cell::init_event_base_case(Transition const &,::boost::mpl::false_ const &,::boost::mpl::true_ const &) const
```

AST · строки 269–272

```
271 Записывает в self->entries[0] значение &convert_event_and_forward<Transition>::execute
```

<a id="sym-1697278"></a>

## boost::msm::back11::dispatch_table::init_cell::init_event_base_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 277 · function

```
::boost::disable_if<typename::boost::is_same<typename Transition::current_state_type,Fsm>::type,void>::type boost::msm::back11::dispatch_table::init_cell::init_event_base_case(Transition const &,::boost::mpl::true_ const &,::boost::mpl::true_ const &) const
```

AST с фрагментами · строки 277–283

```
279 Операция — typedef typename create_stt<Fsm>::type stt;
280 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,typename Transition::current_state_type>::value))
281 Операция — ;
282 Записывает в self->entries[state_id+1] значение &convert_event_and_forward<Transition>::execute
```

<a id="sym-1697279"></a>

## boost::msm::back11::dispatch_table::init_cell::init_event_base_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 288 · function

```
::boost::enable_if<typename::boost::is_same<typename Transition::current_state_type,Fsm>::type,void>::type boost::msm::back11::dispatch_table::init_cell::init_event_base_case(Transition const &,::boost::mpl::true_ const &,::boost::mpl::true_ const &) const
```

AST · строки 288–291

```
290 Записывает в self->entries[0] значение &convert_event_and_forward<Transition>::execute
```

<a id="sym-1697280"></a>

## boost::msm::back11::dispatch_table::init_cell::init_event_base_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 300 · function

```
::boost::disable_if<typename::boost::is_same<typename Transition::current_state_type,Fsm>::type,void>::type boost::msm::back11::dispatch_table::init_cell::init_event_base_case(Transition const &,::boost::mpl::false_ const &,::boost::mpl::false_ const &) const
```

AST с фрагментами · строки 300–306

```
302 Операция — typedef typename create_stt<Fsm>::type stt;
303 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,typename Transition::current_state_type>::value))
304 Операция — ;
305 Записывает в self->entries[state_id+1] значение &Transition::execute
```

<a id="sym-1697281"></a>

## boost::msm::back11::dispatch_table::init_cell::init_event_base_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 311 · function

```
::boost::enable_if<typename::boost::is_same<typename Transition::current_state_type,Fsm>::type,void>::type boost::msm::back11::dispatch_table::init_cell::init_event_base_case(Transition const &,::boost::mpl::false_ const &,::boost::mpl::false_ const &) const
```

AST · строки 311–314

```
313 Записывает в self->entries[0] значение &Transition::execute
```

<a id="sym-1697282"></a>

## boost::msm::back11::dispatch_table::init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 318 · function

```
::boost::enable_if<typename has_not_real_row_tag<Transition>::type,void>::type boost::msm::back11::dispatch_table::init_cell::operator ()(Transition const &,boost::msm::back::dummy<0>=0) const
```

AST · строки 318–321

```
319 Пустое тело функции.
```

<a id="sym-1697283"></a>

## boost::msm::back11::dispatch_table::init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 324 · function

```
::boost::disable_if<typename has_not_real_row_tag<Transition>::type,void>::type boost::msm::back11::dispatch_table::init_cell::operator ()(Transition const & tr,boost::msm::back::dummy<1>=0) const
```

AST · строки 324–332

```
327 Вызывает init_event_base_case(tr, ::boost::mpl::bool_< ::boost::is_base_of<typename Transition::transition_event,Event>::type::value>(), ::boost::mpl::bool_< ::boost::msm::is_kleene_event<typename Transition::transition_event>::type::value>())
```

<a id="sym-1697284"></a>

## boost::msm::back11::dispatch_table::default_init_cell::default_init_cell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 343 · function

```
boost::msm::back11::dispatch_table::default_init_cell::default_init_cell(dispatch_table * self_,cell * tofill_entries_)
```

AST · строки 343–345

```
344 Инициализирует — : self(self_),tofill_entries(tofill_entries_)
345 Пустое тело функции.
```

<a id="sym-1697285"></a>

## boost::msm::back11::dispatch_table::default_init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 348 · function

```
::boost::enable_if<typename has_state_delayed_event<State,Event>::type,void>::type boost::msm::back11::dispatch_table::default_init_cell::operator ()(boost::msm::wrap<State> const &,boost::msm::back::dummy<0>=0)
```

AST с фрагментами · строки 348–354

```
350 Операция — typedef typename create_stt<Fsm>::type stt;
351 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,State>::value))
351 Операция — ;
352 Объявляет — cell call_no_transition = &Fsm::defer_transition;
353 Записывает в tofill_entries[state_id+1] значение call_no_transition
```

<a id="sym-1697286"></a>

## boost::msm::back11::dispatch_table::default_init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 362 · function

```
boost::msm::back11::dispatch_table::default_init_cell::operator ()(boost::msm::wrap<State> const &,boost::msm::back::dummy<1>=0)
```

AST с фрагментами · строки 362–368

```
364 Операция — typedef typename create_stt<Fsm>::type stt;
365 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,State>::value))
365 Операция — ;
366 Объявляет — cell call_no_transition = &Fsm::call_no_transition;
367 Записывает в tofill_entries[state_id+1] значение call_no_transition
```

<a id="sym-1697287"></a>

## boost::msm::back11::dispatch_table::default_init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 377 · function

```
boost::msm::back11::dispatch_table::default_init_cell::operator ()(boost::msm::wrap<State> const &,boost::msm::back::dummy<2>=0)
```

AST · строки 377–381

```
379 Объявляет — cell call_no_transition = &Fsm::call_no_transition_internal;
380 Записывает в tofill_entries[0] значение call_no_transition
```

<a id="sym-1697288"></a>

## boost::msm::back11::dispatch_table::default_init_cell::default_init_cell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 392 · function

```
boost::msm::back11::dispatch_table::default_init_cell::default_init_cell(dispatch_table * self_,cell * tofill_entries_)
```

AST · строки 392–394

```
393 Инициализирует — : self(self_),tofill_entries(tofill_entries_)
394 Пустое тело функции.
```

<a id="sym-1697289"></a>

## boost::msm::back11::dispatch_table::default_init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 403 · function

```
::boost::disable_if<typename::boost::is_same<State,Fsm>::type,void>::type boost::msm::back11::dispatch_table::default_init_cell::operator ()(boost::msm::wrap<State> const &,boost::msm::back::dummy<0>=0)
```

AST с фрагментами · строки 403–409

```
405 Операция — typedef typename create_stt<Fsm>::type stt;
406 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,State>::value))
406 Операция — ;
407 Объявляет — cell call_no_transition = &Fsm::default_eventless_transition;
408 Записывает в tofill_entries[state_id+1] значение call_no_transition
```

<a id="sym-1697290"></a>

## boost::msm::back11::dispatch_table::default_init_cell::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 415 · function

```
::boost::enable_if<typename::boost::is_same<State,Fsm>::type,void>::type boost::msm::back11::dispatch_table::default_init_cell::operator ()(boost::msm::wrap<State> const &,boost::msm::back::dummy<1>=0)
```

AST · строки 415–419

```
417 Объявляет — cell call_no_transition = &Fsm::default_eventless_transition;
418 Записывает в tofill_entries[0] значение call_no_transition
```

<a id="sym-1697291"></a>

## boost::msm::back11::dispatch_table::dispatch_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 426 · function

```
boost::msm::back11::dispatch_table::dispatch_table()
```

AST с фрагментами · строки 426–475

```
429 Вызывает ::boost::mpl::for_each<typename generate_state_set<Stt>::type, boost::msm::wrap< ::boost::mpl::placeholders::_1> > (default_init_cell<Event>(this,entries))
433 Операция — typedef typename ::boost::mpl::reverse_fold< // filter on event ::boost::mpl::filter_view <Stt, boost::mpl::or_< ::boost::is_base_of<transition_event< ::boost::mpl::placeholders::_>, Event>, ::boost::msm::is_kleene_event<transition_event< ::boost::mpl::placeholders::_> > > >, // build a map ::boost::fusion::map<>, ::boost::mpl::if_< // if we already have a row on this source state ::boost::fusion::result_of::has_key< ::boost::mpl::placeholders::_1, transition_source_type< ::boost::mpl::placeholders::_2> >, // insert a new element in the value type push_to_map_of_vec<::boost::mpl::placeholders::_2, ::boost::mpl::placeholders::_1>, // first row on this source state, make a vector with 1 element boost::fusion::result_of::as_map<boost::fusion::result_of::push_back< ::boost::mpl::placeholders::_1, ::boost::fusion::result_of::make_pair<transition_source_type< ::boost::mpl::placeholders::_2>, boost::msm::back11::make_vector< change_frow_event< ::boost::mpl::placeholders::_2> > > > > > >::type map_of_row_seq;
458 Операция — typedef typename ::boost::mpl::fold< map_of_row_seq,::boost::fusion::vector<>, ::boost::mpl::if_< ::boost::mpl::greater< ::boost::mpl::size< ::boost::fusion::result_of::second< ::boost::mpl::placeholders::_2> >, ::boost::mpl::int_<1> >, // we need row chaining ::boost::mpl::push_back< ::boost::mpl::placeholders::_1, make_chain_row_from_map_entry2< ::boost::mpl::placeholders::_2> >, // just one row, no chaining, we rebuild the row like it was before ::boost::mpl::push_back< ::boost::mpl::placeholders::_1, get_first_element_pair_second2< ::boost::mpl::placeholders::_2> > > >::type chained_rows;
473 Вызывает ::boost::mpl::for_each<chained_rows>(init_cell(this))
```

<a id="sym-1697292"></a>

## boost::msm::back11::dispatch_table::instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/dispatch_table.hpp, строка 478 · function

```
const dispatch_table & boost::msm::back11::dispatch_table::instance()
```

Границы Ctags · строки 478–481

```
479 Объявляет — static dispatch_table table;
480 Возвращает table
```

<a id="sym-1697293"></a>

## boost::msm::back11::is_exit_state_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/metafunctions.hpp, строка 979 · function

```
boost::msm::back11::is_exit_state_active(FSM & fsm)
```

AST · строки 979–988

```
981 Операция — typedef typename OwnerFct::type Composite;
983 Операция — typedef typename Composite::stt stt;
984 Объявляет — int state_id = get_state_id<stt,StateType>::type::value;
985 Объявляет — Composite& comp = fsm.template get_state<Composite&>();
986 Возвращает (std::find(comp.current_state(),comp.current_state()+Composite::nr_regions::value,state_id) !=comp.current_state()+Composite::nr_regions::value)
```

<a id="sym-1697294"></a>

## boost::msm::back11::is_exit_state_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/metafunctions.hpp, строка 993 · function

```
boost::msm::back11::is_exit_state_active(FSM &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 993–996

```
995 Возвращает false
```

<a id="sym-1697295"></a>

## boost::msm::back11::direct_entry_event::direct_entry_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 100 · function

```
boost::msm::back11::direct_entry_event::direct_entry_event(Event const & evt)
```

AST · строки 100–100

```
100 Инициализирует — :m_event(evt)
100 Пустое тело функции.
```

<a id="sym-1697296"></a>

## boost::msm::back11::state_machine::visitor_fct_helper::visitor_fct_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 218 · function

```
boost::msm::back11::state_machine::visitor_fct_helper::visitor_fct_helper()
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-1697297"></a>

## boost::msm::back11::state_machine::visitor_fct_helper::fill_visitors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 219 · function

```
void boost::msm::back11::state_machine::visitor_fct_helper::fill_visitors(int)
```

AST · строки 219–221

```
220 Пустое тело функции.
```

<a id="sym-1697298"></a>

## boost::msm::back11::state_machine::visitor_fct_helper::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 223 · function

```
void boost::msm::back11::state_machine::visitor_fct_helper::insert(int,FCT)
```

AST · строки 223–225

```
224 Пустое тело функции.
```

<a id="sym-1697299"></a>

## boost::msm::back11::state_machine::visitor_fct_helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 227 · function

```
void boost::msm::back11::state_machine::visitor_fct_helper::execute(int,VISITOR)
```

AST · строки 227–229

```
228 Пустое тело функции.
```

<a id="sym-1697300"></a>

## boost::msm::back11::state_machine::visitor_fct_helper::visitor_fct_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 236 · function

```
boost::msm::back11::state_machine::visitor_fct_helper::visitor_fct_helper()
```

AST · строки 236–236

```
236 Инициализирует — :m_state_visitors()
236 Пустое тело функции.
```

<a id="sym-1697301"></a>

## boost::msm::back11::state_machine::visitor_fct_helper::fill_visitors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 237 · function

```
void boost::msm::back11::state_machine::visitor_fct_helper::fill_visitors(int number_of_states)
```

Передаёт управление m_state_visitors.resize с аргументами number_of_states. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает m_state_visitors.resize(number_of_states)
```

<a id="sym-1697302"></a>

## boost::msm::back11::state_machine::visitor_fct_helper::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 242 · function

```
void boost::msm::back11::state_machine::visitor_fct_helper::insert(int index,FCT fct)
```

AST · строки 242–245

```
244 Записывает в m_state_visitors[index] значение fct
```

<a id="sym-1697303"></a>

## boost::msm::back11::state_machine::visitor_fct_helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 246 · function

```
void boost::msm::back11::state_machine::visitor_fct_helper::execute(int index)
```

AST · строки 246–249

```
248 Объявляет — m_state_visitors[index]();
```

<a id="sym-1697304"></a>

## boost::msm::back11::state_machine::deferred_msg_queue_helper::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 272 · function

```
void boost::msm::back11::state_machine::deferred_msg_queue_helper::clear()
```

AST · строки 272–272

```
272 Пустое тело функции.
```

<a id="sym-1697305"></a>

## boost::msm::back11::state_machine::deferred_msg_queue_helper::deferred_msg_queue_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 280 · function

```
boost::msm::back11::state_machine::deferred_msg_queue_helper::deferred_msg_queue_helper()
```

AST · строки 280–280

```
280 Инициализирует — :m_deferred_events_queue(),m_cur_seq(0)
280 Пустое тело функции.
```

<a id="sym-1697306"></a>

## boost::msm::back11::state_machine::deferred_msg_queue_helper::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 281 · function

```
void boost::msm::back11::state_machine::deferred_msg_queue_helper::clear()
```

Передаёт управление m_deferred_events_queue.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает m_deferred_events_queue.clear()
```

<a id="sym-1697307"></a>

## boost::msm::back11::state_machine::exit_pt::forward_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 339 · function

```
void boost::msm::back11::state_machine::exit_pt::forward_event(ForwardEvent const & incomingEvent)
```

AST · строки 339–343

```
342 Вызывает ForwardHelper< ::boost::is_convertible<ForwardEvent,Event>::value>::helper(incomingEvent,m_forward)
```

<a id="sym-1697308"></a>

## boost::msm::back11::state_machine::exit_pt::set_forward_fct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 344 · function

```
void boost::msm::back11::state_machine::exit_pt::set_forward_fct(::boost::function<::boost::msm::back::execute_return (Event const &)> fct)
```

Выполняет присваивание m_forward из fct. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 344–347

```
346 Записывает в m_forward значение fct
```

<a id="sym-1697309"></a>

## boost::msm::back11::state_machine::exit_pt::exit_pt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 348 · function

```
boost::msm::back11::state_machine::exit_pt::exit_pt()
```

AST · строки 348–348

```
348 Инициализирует — :m_forward()
348 Пустое тело функции.
```

<a id="sym-1697310"></a>

## boost::msm::back11::state_machine::exit_pt::exit_pt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 351 · function

```
boost::msm::back11::state_machine::exit_pt::exit_pt(RHS &)
```

AST · строки 351–351

```
351 Инициализирует — :m_forward()
351 Пустое тело функции.
```

<a id="sym-1697311"></a>

## boost::msm::back11::state_machine::exit_pt::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 352 · function

```
exit_pt<ExitPoint> & boost::msm::back11::state_machine::exit_pt::operator =(const exit_pt<ExitPoint> &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 352–355

```
354 Возвращает *this
```

<a id="sym-1697312"></a>

## boost::msm::back11::state_machine::exit_pt::ForwardHelper::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 364 · function

```
void boost::msm::back11::state_machine::exit_pt::ForwardHelper::helper(ForwardEvent const &,forwarding_function &)
```

Передаёт управление BOOST_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 364–368

```
367 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1697313"></a>

## boost::msm::back11::state_machine::exit_pt::ForwardHelper::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 374 · function

```
void boost::msm::back11::state_machine::exit_pt::ForwardHelper::helper(ForwardEvent const & incomingEvent,forwarding_function & forward_fct)
```

AST · строки 374–379

```
377 Если (forward_fct)
378   Вызывает forward_fct(incomingEvent)
```

<a id="sym-1697314"></a>

## boost::msm::back11::state_machine::row_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 433 · function

```
bool boost::msm::back11::state_machine::row_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 433–441

```
435 Если ( ROW::guard_call(fsm,evt, ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list ) )
439   Возвращает true
440 Возвращает false
```

<a id="sym-1697315"></a>

## boost::msm::back11::state_machine::row_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 443 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::row_::execute(library_sm & fsm,int region_index,int state,transition_event & evt)
```

AST с фрагментами · строки 443–480

```
446 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
446 Операция — ;
447 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, next_state = (get_state_id<stt,next_state_type>::type::value))
447 Операция — ;
448 Вызывает boost::ignore_unused(state, current_state)
449 Вызывает BOOST_ASSERT(state == (current_state))
451 Если (has_pseudo_exit<T1>::type::value && !is_exit_state_active<T1,get_owner<T1,library_sm> >(fsm))
454   Возвращает ::boost::msm::back::HANDLED_FALSE
456 Если (!check_guard(fsm,evt))
459   Возвращает ::boost::msm::back::HANDLED_GUARD_REJECT
461 Записывает в fsm.m_states[region_index] значение active_state_switching::after_guard(current_state,next_state)
464 Вызывает execute_exit<current_state_type> (::boost::fusion::at_key<current_state_type>(fsm.m_substate_list),evt,fsm)
466 Записывает в fsm.m_states[region_index] значение active_state_switching::after_exit(current_state,next_state)
469 Объявляет — ::boost::msm::back::HandledEnum res = ROW::action_call(fsm,const_cast<transition_event&>(evt), ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list);
473 Записывает в fsm.m_states[region_index] значение active_state_switching::after_action(current_state,next_state)
476 Вызывает convert_event_and_execute_entry<next_state_type,T2> (::boost::fusion::at_key<next_state_type>(fsm.m_substate_list),evt,fsm)
478 Записывает в fsm.m_states[region_index] значение active_state_switching::after_entry(current_state,next_state)
479 Возвращает res
```

<a id="sym-1697316"></a>

## boost::msm::back11::state_machine::g_row_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 514 · function

```
bool boost::msm::back11::state_machine::g_row_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 514–522

```
516 Если ( ROW::guard_call(fsm,evt, ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list ))
520   Возвращает true
521 Возвращает false
```

<a id="sym-1697317"></a>

## boost::msm::back11::state_machine::g_row_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 524 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::g_row_::execute(library_sm & fsm,int region_index,int state,transition_event const & evt)
```

AST с фрагментами · строки 524–555

```
526 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
526 Операция — ;
527 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, next_state = (get_state_id<stt,next_state_type>::type::value))
527 Операция — ;
528 Вызывает boost::ignore_unused(state, current_state)
529 Вызывает BOOST_ASSERT(state == (current_state))
532 Если (has_pseudo_exit<T1>::type::value && !is_exit_state_active<T1,get_owner<T1,library_sm> >(fsm))
535   Возвращает ::boost::msm::back::HANDLED_FALSE
537 Если (!check_guard(fsm,evt))
540   Возвращает ::boost::msm::back::HANDLED_GUARD_REJECT
542 Записывает в fsm.m_states[region_index] значение active_state_switching::after_guard(current_state,next_state)
545 Вызывает execute_exit<current_state_type> (::boost::fusion::at_key<current_state_type>(fsm.m_substate_list),evt,fsm)
547 Записывает в fsm.m_states[region_index] значение active_state_switching::after_exit(current_state,next_state)
548 Записывает в fsm.m_states[region_index] значение active_state_switching::after_action(current_state,next_state)
551 Вызывает convert_event_and_execute_entry<next_state_type,T2> (::boost::fusion::at_key<next_state_type>(fsm.m_substate_list),evt,fsm)
553 Записывает в fsm.m_states[region_index] значение active_state_switching::after_entry(current_state,next_state)
554 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1697318"></a>

## boost::msm::back11::state_machine::a_row_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 589 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::a_row_::execute(library_sm & fsm,int region_index,int state,transition_event const & evt)
```

AST с фрагментами · строки 589–622

```
591 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
591 Операция — ;
592 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, next_state = (get_state_id<stt,next_state_type>::type::value))
592 Операция — ;
593 Вызывает boost::ignore_unused(state, current_state)
594 Вызывает BOOST_ASSERT(state == (current_state))
597 Если (has_pseudo_exit<T1>::type::value && !is_exit_state_active<T1,get_owner<T1,library_sm> >(fsm))
600   Возвращает ::boost::msm::back::HANDLED_FALSE
602 Записывает в fsm.m_states[region_index] значение active_state_switching::after_guard(current_state,next_state)
606 Вызывает execute_exit<current_state_type> (::boost::fusion::at_key<current_state_type>(fsm.m_substate_list),evt,fsm)
608 Записывает в fsm.m_states[region_index] значение active_state_switching::after_exit(current_state,next_state)
611 Объявляет — ::boost::msm::back::HandledEnum res = ROW::action_call(fsm,const_cast<transition_event&>(evt), ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list);
615 Записывает в fsm.m_states[region_index] значение active_state_switching::after_action(current_state,next_state)
618 Вызывает convert_event_and_execute_entry<next_state_type,T2> (::boost::fusion::at_key<next_state_type>(fsm.m_substate_list),evt,fsm)
620 Записывает в fsm.m_states[region_index] значение active_state_switching::after_entry(current_state,next_state)
621 Возвращает res
```

<a id="sym-1697319"></a>

## boost::msm::back11::state_machine::_row_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 656 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::_row_::execute(library_sm & fsm,int region_index,int state,transition_event const & evt)
```

AST с фрагментами · строки 656–683

```
658 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
658 Операция — ;
659 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, next_state = (get_state_id<stt,next_state_type>::type::value))
659 Операция — ;
660 Вызывает boost::ignore_unused(state, current_state)
661 Вызывает BOOST_ASSERT(state == (current_state))
664 Если (has_pseudo_exit<T1>::type::value && !is_exit_state_active<T1,get_owner<T1,library_sm> >(fsm))
667   Возвращает ::boost::msm::back::HANDLED_FALSE
669 Записывает в fsm.m_states[region_index] значение active_state_switching::after_guard(current_state,next_state)
672 Вызывает execute_exit<current_state_type> (::boost::fusion::at_key<current_state_type>(fsm.m_substate_list),evt,fsm)
674 Записывает в fsm.m_states[region_index] значение active_state_switching::after_exit(current_state,next_state)
675 Записывает в fsm.m_states[region_index] значение active_state_switching::after_action(current_state,next_state)
679 Вызывает convert_event_and_execute_entry<next_state_type,T2> (::boost::fusion::at_key<next_state_type>(fsm.m_substate_list),evt,fsm)
681 Записывает в fsm.m_states[region_index] значение active_state_switching::after_entry(current_state,next_state)
682 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1697320"></a>

## boost::msm::back11::state_machine::irow_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 698 · function

```
bool boost::msm::back11::state_machine::irow_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 698–706

```
700 Если ( ROW::guard_call(fsm,evt, ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list))
704   Возвращает true
705 Возвращает false
```

<a id="sym-1697321"></a>

## boost::msm::back11::state_machine::irow_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 708 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::irow_::execute(library_sm & fsm,int,int state,transition_event const & evt)
```

AST с фрагментами · строки 708–727

```
711 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
711 Операция — ;
712 Вызывает boost::ignore_unused(state, current_state)
713 Вызывает BOOST_ASSERT(state == (current_state))
715 Если (!check_guard(fsm,evt))
718   Возвращает ::boost::msm::back::HANDLED_GUARD_REJECT
722 Объявляет — ::boost::msm::back::HandledEnum res = ROW::action_call(fsm,const_cast<transition_event&>(evt), ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list);
726 Возвращает res
```

<a id="sym-1697322"></a>

## boost::msm::back11::state_machine::g_irow_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 743 · function

```
bool boost::msm::back11::state_machine::g_irow_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 743–751

```
745 Если ( ROW::guard_call(fsm,evt, ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list) )
749   Возвращает true
750 Возвращает false
```

<a id="sym-1697323"></a>

## boost::msm::back11::state_machine::g_irow_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 753 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::g_irow_::execute(library_sm & fsm,int,int state,transition_event const & evt)
```

AST с фрагментами · строки 753–765

```
755 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
755 Операция — ;
756 Вызывает boost::ignore_unused(state, current_state)
757 Вызывает BOOST_ASSERT(state == (current_state))
759 Если (!check_guard(fsm,evt))
762   Возвращает ::boost::msm::back::HANDLED_GUARD_REJECT
764 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1697324"></a>

## boost::msm::back11::state_machine::a_irow_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 782 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::a_irow_::execute(library_sm & fsm,int,int state,transition_event const & evt)
```

AST с фрагментами · строки 782–795

```
784 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
784 Операция — ;
785 Вызывает boost::ignore_unused(state, current_state)
786 Вызывает BOOST_ASSERT(state == (current_state))
789 Объявляет — ::boost::msm::back::HandledEnum res = ROW::action_call(fsm,const_cast<transition_event&>(evt), ::boost::fusion::at_key<current_state_type>(fsm.m_substate_list), ::boost::fusion::at_key<next_state_type>(fsm.m_substate_list), fsm.m_substate_list);
794 Возвращает res
```

<a id="sym-1697325"></a>

## boost::msm::back11::state_machine::_irow_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 810 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::_irow_::execute(library_sm &,int,int state,transition_event const &)
```

AST с фрагментами · строки 810–816

```
812 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, current_state = (get_state_id<stt,current_state_type>::type::value))
812 Операция — ;
813 Вызывает boost::ignore_unused(state, current_state)
814 Вызывает BOOST_ASSERT(state == (current_state))
815 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1697326"></a>

## boost::msm::back11::state_machine::internal_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 830 · function

```
bool boost::msm::back11::state_machine::internal_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 830–838

```
832 Если ( ROW::guard_call(fsm,evt, ::boost::fusion::at_key<StateType>(fsm.m_substate_list), ::boost::fusion::at_key<StateType>(fsm.m_substate_list), fsm.m_substate_list) )
836   Возвращает true
837 Возвращает false
```

<a id="sym-1697327"></a>

## boost::msm::back11::state_machine::internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 840 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::internal_::execute(library_sm & fsm,int,int,transition_event const & evt)
```

AST · строки 840–854

```
842 Если (!check_guard(fsm,evt))
845   Возвращает ::boost::msm::back::HANDLED_GUARD_REJECT
849 Объявляет — ::boost::msm::back::HandledEnum res = ROW::action_call(fsm,const_cast<transition_event&>(evt), ::boost::fusion::at_key<StateType>(fsm.m_substate_list), ::boost::fusion::at_key<StateType>(fsm.m_substate_list), fsm.m_substate_list);
853 Возвращает res
```

<a id="sym-1697328"></a>

## boost::msm::back11::state_machine::internal_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 866 · function

```
bool boost::msm::back11::state_machine::internal_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 866–874

```
868 Если ( ROW::guard_call(fsm,evt, fsm, fsm, fsm.m_substate_list) )
872   Возвращает true
873 Возвращает false
```

<a id="sym-1697329"></a>

## boost::msm::back11::state_machine::internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 876 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::internal_::execute(library_sm & fsm,int,int,transition_event const & evt)
```

AST · строки 876–890

```
878 Если (!check_guard(fsm,evt))
881   Возвращает ::boost::msm::back::HANDLED_GUARD_REJECT
885 Объявляет — ::boost::msm::back::HandledEnum res = ROW::action_call(fsm,const_cast<transition_event&>(evt), fsm, fsm, fsm.m_substate_list);
889 Возвращает res
```

<a id="sym-1697330"></a>

## boost::msm::back11::state_machine::a_internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 904 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::a_internal_::execute(library_sm & fsm,int,int,transition_event const & evt)
```

AST · строки 904–912

```
907 Объявляет — ::boost::msm::back::HandledEnum res = ROW::action_call(fsm,const_cast<transition_event&>(evt), ::boost::fusion::at_key<StateType>(fsm.m_substate_list), ::boost::fusion::at_key<StateType>(fsm.m_substate_list), fsm.m_substate_list);
911 Возвращает res
```

<a id="sym-1697331"></a>

## boost::msm::back11::state_machine::a_internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 924 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::a_internal_::execute(library_sm & fsm,int,int,transition_event const & evt)
```

AST · строки 924–932

```
927 Объявляет — ::boost::msm::back::HandledEnum res = ROW::action_call(fsm,const_cast<transition_event&>(evt), fsm, fsm, fsm.m_substate_list);
931 Возвращает res
```

<a id="sym-1697332"></a>

## boost::msm::back11::state_machine::g_internal_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 945 · function

```
bool boost::msm::back11::state_machine::g_internal_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 945–953

```
947 Если ( ROW::guard_call(fsm,evt, ::boost::fusion::at_key<StateType>(fsm.m_substate_list), ::boost::fusion::at_key<StateType>(fsm.m_substate_list), fsm.m_substate_list) )
951   Возвращает true
952 Возвращает false
```

<a id="sym-1697333"></a>

## boost::msm::back11::state_machine::g_internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 955 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::g_internal_::execute(library_sm & fsm,int,int,transition_event const & evt)
```

AST · строки 955–963

```
957 Если (!check_guard(fsm,evt))
960   Возвращает ::boost::msm::back::HANDLED_GUARD_REJECT
962 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1697334"></a>

## boost::msm::back11::state_machine::g_internal_::check_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 975 · function

```
bool boost::msm::back11::state_machine::g_internal_::check_guard(library_sm & fsm,transition_event const & evt)
```

AST · строки 975–983

```
977 Если ( ROW::guard_call(fsm,evt, fsm, fsm, fsm.m_substate_list) )
981   Возвращает true
982 Возвращает false
```

<a id="sym-1697335"></a>

## boost::msm::back11::state_machine::g_internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 985 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::g_internal_::execute(library_sm & fsm,int,int,transition_event const & evt)
```

AST · строки 985–993

```
987 Если (!check_guard(fsm,evt))
990   Возвращает ::boost::msm::back::HANDLED_GUARD_REJECT
992 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1697336"></a>

## boost::msm::back11::state_machine::_internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1004 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::_internal_::execute(library_sm &,int,int,transition_event const &)
```

AST · строки 1004–1007

```
1006 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1697337"></a>

## boost::msm::back11::state_machine::_internal_::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1017 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::_internal_::execute(library_sm &,int,int,transition_event const &)
```

AST · строки 1017–1020

```
1019 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1697338"></a>

## boost::msm::back11::state_machine::frow::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1036 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::frow::execute(library_sm & fsm,int region_index,int,transition_event & evt)
```

AST · строки 1036–1044

```
1039 Объявляет — ::boost::msm::back::execute_return res = (::boost::fusion::at_key<current_state_type>(fsm.m_substate_list)).process_event_internal(evt);
1041 Записывает в fsm.m_states[region_index] значение get_state_id<stt,T1>::type::value
1043 Возвращает res
```

<a id="sym-1697339"></a>

## boost::msm::back11::state_machine::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1261 · function

```
void boost::msm::back11::state_machine::start()
```

AST · строки 1261–1273

```
1264 Вызывает ::boost::mpl::for_each< seq_initial_states, ::boost::msm::wrap<mpl::placeholders::_1> > (init_states(m_states))
1267 Вызывает (static_cast<Derived*>(this))->on_entry(fsm_initial_event(),*this)
1268 Вызывает ::boost::mpl::for_each<initial_states, boost::msm::wrap<mpl::placeholders::_1> > (call_init<fsm_initial_event>(fsm_initial_event(),this))
1271 Объявляет — handle_eventless_transitions_helper<library_sm> eventless_helper(this,true);
1272 Вызывает eventless_helper.process_completion_event()
```

<a id="sym-1697340"></a>

## boost::msm::back11::state_machine::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1277 · function

```
void boost::msm::back11::state_machine::start(Event const & incomingEvent)
```

AST · строки 1277–1289

```
1280 Вызывает ::boost::mpl::for_each< seq_initial_states, ::boost::msm::wrap<mpl::placeholders::_1> > (init_states(m_states))
1283 Вызывает (static_cast<Derived*>(this))->on_entry(incomingEvent,*this)
1284 Вызывает ::boost::mpl::for_each<initial_states, boost::msm::wrap<mpl::placeholders::_1> > (call_init<Event>(incomingEvent,this))
1287 Объявляет — handle_eventless_transitions_helper<library_sm> eventless_helper(this,true);
1288 Вызывает eventless_helper.process_completion_event()
```

<a id="sym-1697341"></a>

## boost::msm::back11::state_machine::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1292 · function

```
void boost::msm::back11::state_machine::stop()
```

AST · строки 1292–1295

```
1294 Вызывает do_exit(fsm_final_event(),*this)
```

<a id="sym-1697342"></a>

## boost::msm::back11::state_machine::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1299 · function

```
void boost::msm::back11::state_machine::stop(Event const & finalEvent)
```

Передаёт управление do_exit с аргументами finalEvent,*this. Сам вызов записан как отдельная инструкция.

AST · строки 1299–1302

```
1301 Вызывает do_exit(finalEvent,*this)
```

<a id="sym-1697343"></a>

## boost::msm::back11::state_machine::get_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1304 · function

```
UpperFsm * boost::msm::back11::state_machine::get_upper()
```

AST · строки 1304–1307

```
1306 Возвращает m_upper_fsm
```

<a id="sym-1697344"></a>

## boost::msm::back11::state_machine::process_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1311 · function

```
::boost::msm::back::execute_return boost::msm::back11::state_machine::process_event(Event && evt)
```

AST · строки 1311–1314

```
1313 Возвращает process_event_internal(std::forward<Event>(evt), ::boost::msm::back::EVENT_SOURCE_DIRECT)
```

<a id="sym-1697345"></a>

## boost::msm::back11::state_machine::enqueue_event_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1317 · function

```
void boost::msm::back11::state_machine::enqueue_event_helper(EventType const & evt,::boost::mpl::false_ const &)
```

AST · строки 1317–1326

```
1319 Объявляет — ::boost::msm::back::execute_return (library_sm::*pf) (EventType&, ::boost::msm::back::EventSource) = &library_sm::process_event_internal;
1322 Вызывает m_events_queue.m_events_queue.push_back( ::boost::bind( pf, this, evt, static_cast<::boost::msm::back::EventSource>(::boost::msm::back::EVENT_SOURCE_MSG_QUEUE)))
```

<a id="sym-1697346"></a>

## boost::msm::back11::state_machine::enqueue_event_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1328 · function

```
void boost::msm::back11::state_machine::enqueue_event_helper(EventType const &,::boost::mpl::true_ const &)
```

AST · строки 1328–1331

```
1329 Пустое тело функции.
```

<a id="sym-1697347"></a>

## boost::msm::back11::state_machine::execute_queued_events_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1333 · function

```
void boost::msm::back11::state_machine::execute_queued_events_helper(::boost::mpl::false_ const &)
```

AST · строки 1333–1341

```
1335 Цикл с условием — while(!m_events_queue.m_events_queue.empty())
1337   Объявляет — transition_fct to_call = m_events_queue.m_events_queue.front();
1338   Вызывает m_events_queue.m_events_queue.pop_front()
1339   Вызывает to_call()
```

<a id="sym-1697348"></a>

## boost::msm::back11::state_machine::execute_queued_events_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1342 · function

```
void boost::msm::back11::state_machine::execute_queued_events_helper(::boost::mpl::true_ const &)
```

AST · строки 1342–1345

```
1343 Пустое тело функции.
```

<a id="sym-1697349"></a>

## boost::msm::back11::state_machine::execute_single_queued_event_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1346 · function

```
void boost::msm::back11::state_machine::execute_single_queued_event_helper(::boost::mpl::false_ const &)
```

AST · строки 1346–1351

```
1348 Объявляет — transition_fct to_call = m_events_queue.m_events_queue.front();
1349 Вызывает m_events_queue.m_events_queue.pop_front()
1350 Вызывает to_call()
```

<a id="sym-1697350"></a>

## boost::msm::back11::state_machine::execute_single_queued_event_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1352 · function

```
void boost::msm::back11::state_machine::execute_single_queued_event_helper(::boost::mpl::true_ const &)
```

AST · строки 1352–1355

```
1353 Пустое тело функции.
```

<a id="sym-1697351"></a>

## boost::msm::back11::state_machine::enqueue_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1361 · function

```
void boost::msm::back11::state_machine::enqueue_event(EventType const & evt)
```

AST с фрагментами · строки 1361–1364

```
1363 Фрагмент с неоднозначным синтаксисом — enqueue_event_helper<EventType>(evt, typename is_no_message_queue<library_sm>::type())
1363 Операция — ;
```

<a id="sym-1697352"></a>

## boost::msm::back11::state_machine::execute_queued_events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1367 · function

```
void boost::msm::back11::state_machine::execute_queued_events()
```

AST с фрагментами · строки 1367–1370

```
1369 Фрагмент с неоднозначным синтаксисом — execute_queued_events_helper(typename is_no_message_queue<library_sm>::type())
1369 Операция — ;
```

<a id="sym-1697353"></a>

## boost::msm::back11::state_machine::execute_single_queued_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1371 · function

```
void boost::msm::back11::state_machine::execute_single_queued_event()
```

AST с фрагментами · строки 1371–1374

```
1373 Фрагмент с неоднозначным синтаксисом — execute_single_queued_event_helper(typename is_no_message_queue<library_sm>::type())
1373 Операция — ;
```

<a id="sym-1697354"></a>

## boost::msm::back11::state_machine::get_message_queue_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1375 · function

```
events_queue_t::size_type boost::msm::back11::state_machine::get_message_queue_size() const
```

Возвращает результат m_events_queue.m_events_queue.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1375–1378

```
1377 Возвращает m_events_queue.m_events_queue.size()
```

<a id="sym-1697355"></a>

## boost::msm::back11::state_machine::get_message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1380 · function

```
events_queue_t & boost::msm::back11::state_machine::get_message_queue()
```

Границы Ctags · строки 1380–1383

```
1382 Возвращает m_events_queue.m_events_queue
```

<a id="sym-1697356"></a>

## boost::msm::back11::state_machine::get_message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1385 · function

```
const events_queue_t & boost::msm::back11::state_machine::get_message_queue() const
```

Границы Ctags · строки 1385–1388

```
1387 Возвращает m_events_queue.m_events_queue
```

<a id="sym-1697357"></a>

## boost::msm::back11::state_machine::clear_deferred_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1390 · function

```
void boost::msm::back11::state_machine::clear_deferred_queue()
```

Передаёт управление m_deferred_events_queue.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1390–1393

```
1392 Вызывает m_deferred_events_queue.clear()
```

<a id="sym-1697358"></a>

## boost::msm::back11::state_machine::get_deferred_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1395 · function

```
deferred_events_queue_t & boost::msm::back11::state_machine::get_deferred_queue()
```

Границы Ctags · строки 1395–1398

```
1397 Возвращает m_deferred_events_queue.m_deferred_events_queue
```

<a id="sym-1697359"></a>

## boost::msm::back11::state_machine::get_deferred_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1400 · function

```
const deferred_events_queue_t & boost::msm::back11::state_machine::get_deferred_queue() const
```

Границы Ctags · строки 1400–1403

```
1402 Возвращает m_deferred_events_queue.m_deferred_events_queue
```

<a id="sym-1697360"></a>

## boost::msm::back11::state_machine::current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1406 · function

```
const int * boost::msm::back11::state_machine::current_state() const
```

AST · строки 1406–1409

```
1408 Возвращает this->m_states
```

<a id="sym-1697361"></a>

## boost::msm::back11::state_machine::serialize_state::serialize_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1414 · function

```
boost::msm::back11::state_machine::serialize_state::serialize_state(Archive & ar)
```

AST · строки 1414–1414

```
1414 Инициализирует — :ar_(ar)
1414 Пустое тело функции.
```

<a id="sym-1697362"></a>

## boost::msm::back11::state_machine::serialize_state::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1424 · function

```
boost::msm::back11::state_machine::serialize_state::operator ()(T & t) const
```

AST · строки 1424–1427

```
1426 Объявляет — ar_ & t;
```

<a id="sym-1697363"></a>

## boost::msm::back11::state_machine::serialize_state::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1436 · function

```
boost::msm::back11::state_machine::serialize_state::operator ()(T &) const
```

AST · строки 1436–1439

```
1437 Пустое тело функции.
```

<a id="sym-1697364"></a>

## boost::msm::back11::state_machine::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1444 · function

```
void boost::msm::back11::state_machine::serialize(Archive & ar,const unsigned int)
```

AST · строки 1444–1456

```
1447 Вызывает (serialize_state<Archive>(ar))(boost::serialization::base_object<Derived>(*this))
1449 Объявляет — ar & m_states;
1451 Объявляет — ar & m_history;
1452 Объявляет — ar & m_event_processing;
1453 Объявляет — ar & m_is_included;
1455 Вызывает ::boost::fusion::for_each(m_substate_list, serialize_state<Archive>(ar))
```

<a id="sym-1697365"></a>

## boost::msm::back11::state_machine::get_state_id_helper::get_state_id_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1461 · function

```
boost::msm::back11::state_machine::get_state_id_helper::get_state_id_helper(int id,const BaseState ** res,const library_sm * self_)
```

AST · строки 1461–1462

```
1461 Инициализирует — : result_state(res),searched_id(id),self(self_)
1462 Пустое тело функции.
```

<a id="sym-1697366"></a>

## boost::msm::back11::state_machine::get_state_id_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1465 · function

```
void boost::msm::back11::state_machine::get_state_id_helper::operator ()(boost::msm::wrap<StateType> const &)
```

AST с фрагментами · строки 1465–1473

```
1468 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, id = (get_state_id<stt,StateType>::value))
1468 Операция — ;
1469 Если (!*result_state && (id == searched_id))
1471   Записывает в *result_state значение &::boost::fusion::at_key<StateType>(self->m_substate_list)
```

<a id="sym-1697367"></a>

## boost::msm::back11::state_machine::get_state_by_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1481 · function

```
BaseState * boost::msm::back11::state_machine::get_state_by_id(int id)
```

AST · строки 1481–1487

```
1483 Объявляет — const BaseState* result_state=0;
1484 Вызывает ::boost::mpl::for_each<state_list, ::boost::msm::wrap< ::boost::mpl::placeholders::_1> > (get_state_id_helper(id,&result_state,this))
1486 Возвращает const_cast<BaseState*>(result_state)
```

<a id="sym-1697368"></a>

## boost::msm::back11::state_machine::get_state_by_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1488 · function

```
const BaseState * boost::msm::back11::state_machine::get_state_by_id(int id) const
```

AST · строки 1488–1494

```
1490 Объявляет — const BaseState* result_state=0;
1491 Вызывает ::boost::mpl::for_each<state_list, ::boost::msm::wrap< ::boost::mpl::placeholders::_1> > (get_state_id_helper(id,&result_state,this))
1493 Возвращает result_state
```

<a id="sym-1697369"></a>

## boost::msm::back11::state_machine::is_contained

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1496 · function

```
bool boost::msm::back11::state_machine::is_contained() const
```

AST · строки 1496–1499

```
1498 Возвращает m_is_included
```

<a id="sym-1697370"></a>

## boost::msm::back11::state_machine::get_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1501 · function

```
concrete_history & boost::msm::back11::state_machine::get_history()
```

Границы Ctags · строки 1501–1504

```
1503 Возвращает m_history
```

<a id="sym-1697371"></a>

## boost::msm::back11::state_machine::get_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1505 · function

```
concrete_history const & boost::msm::back11::state_machine::get_history() const
```

Границы Ctags · строки 1505–1508

```
1507 Возвращает m_history
```

<a id="sym-1697372"></a>

## boost::msm::back11::state_machine::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1513 · function

```
::boost::enable_if<typename::boost::is_pointer<State>::type,State>::type boost::msm::back11::state_machine::get_state(::boost::msm::back::dummy<0>=0) const
```

AST · строки 1513–1519

```
1515 Возвращает const_cast<State > (& (::boost::fusion::at_key< typename ::boost::remove_const<typename ::boost::remove_pointer<State>::type>::type>(m_substate_list)))
```

<a id="sym-1697373"></a>

## boost::msm::back11::state_machine::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1523 · function

```
::boost::enable_if<typename::boost::is_reference<State>::type,State>::type boost::msm::back11::state_machine::get_state(::boost::msm::back::dummy<1>=0) const
```

AST · строки 1523–1528

```
1525 Возвращает const_cast<State > ( ::boost::fusion::at_key< typename ::boost::remove_const<typename ::boost::remove_reference<State>::type>::type>(m_substate_list) )
```

<a id="sym-1697374"></a>

## boost::msm::back11::state_machine::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1533 · function

```
::boost::enable_if<typename::boost::is_pointer<State>::type,State>::type boost::msm::back11::state_machine::get_state(::boost::msm::back::dummy<0>=0)
```

AST · строки 1533–1537

```
1535 Возвращает &(static_cast<typename boost::add_reference<typename ::boost::remove_pointer<State>::type>::type > (::boost::fusion::at_key<typename ::boost::remove_pointer<State>::type>(m_substate_list)))
```

<a id="sym-1697375"></a>

## boost::msm::back11::state_machine::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1541 · function

```
::boost::enable_if<typename::boost::is_reference<State>::type,State>::type boost::msm::back11::state_machine::get_state(::boost::msm::back::dummy<1>=0)
```

AST · строки 1541–1544

```
1543 Возвращает ::boost::fusion::at_key<typename ::boost::remove_reference<State>::type>(m_substate_list)
```

<a id="sym-1697376"></a>

## boost::msm::back11::state_machine::is_flag_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1547 · function

```
bool boost::msm::back11::state_machine::is_flag_active() const
```

AST с фрагментами · строки 1547–1556

```
1549 Объявляет — flag_handler* flags_entries = get_entries_for_flag<Flag>();
1550 Объявляет — bool res = (*flags_entries[ m_states[0] ])(*this);
1551 Цикл — for (int i = 1; i < nr_regions::value ; ++i)
1553   Обновляет res операцией = typename с BinaryOp::type() (res,(*flags_entries[ m_states[i] ])(*this))
1555 Возвращает res
```

<a id="sym-1697377"></a>

## boost::msm::back11::state_machine::is_flag_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1559 · function

```
bool boost::msm::back11::state_machine::is_flag_active() const
```

AST · строки 1559–1562

```
1561 Возвращает FlagHelper<Flag,(nr_regions::value>1)>::helper(*this,get_entries_for_flag<Flag>())
```

<a id="sym-1697378"></a>

## boost::msm::back11::state_machine::visit_current_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1565 · function

```
void boost::msm::back11::state_machine::visit_current_states()
```

AST · строки 1565–1571

```
1567 Цикл — for (int i=0; i<nr_regions::value;++i)
1569   Вызывает m_visitors.execute(m_states[i])
```

<a id="sym-1697379"></a>

## boost::msm::back11::state_machine::defer_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1589 · function

```
BOOST_PP_REPEAT_FROM_TO (1,BOOST_PP_ADD (BOOST_MSM_VISITOR_ARG_SIZE,1),MSM_VISIT_STATE_EXECUTE,~)typename::boost::disable_if<typename::boost::msm::is_kleene_event<Event>::type,void>::type boost::msm::back11::state_machine::defer_event(Event const & e)
```

AST · строки 1589–1605

```
1593 Вызывает BOOST_MPL_ASSERT(( has_fsm_deferred_events<library_sm> ))
1594 Объявляет — ::boost::msm::back::execute_return (library_sm::*pf) (Event&, ::boost::msm::back::EventSource) = &library_sm::process_event_internal;
1600 Вызывает m_deferred_events_queue.m_deferred_events_queue.push_back( std::make_pair( ::boost::bind( pf, this, e, static_cast<::boost::msm::back::EventSource>(::boost::msm::back::EVENT_SOURCE_DIRECT|::boost::msm::back::EVENT_SOURCE_DEFERRED)), static_cast<char>(m_deferred_events_queue.m_cur_seq+1)))
```

<a id="sym-1697380"></a>

## boost::msm::back11::state_machine::defer_event_kleene_helper::defer_event_kleene_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1611 · function

```
boost::msm::back11::state_machine::defer_event_kleene_helper::defer_event_kleene_helper(KleeneEvent const & e,Fsm * fsm,bool & found)
```

AST · строки 1611–1612

```
1612 Инициализирует — : m_event(e), m_fsm(fsm), m_found(found)
1612 Пустое тело функции.
```

<a id="sym-1697381"></a>

## boost::msm::back11::state_machine::defer_event_kleene_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1616 · function

```
void boost::msm::back11::state_machine::defer_event_kleene_helper::operator ()(Event const & ev)
```

AST · строки 1616–1636

```
1618 Если (m_event.type() == boost::typeindex::type_id<decltype(ev)>().type_info())
1620   Записывает в m_found значение true
1623   Вызывает BOOST_MPL_ASSERT((has_fsm_deferred_events<library_sm>))
1624   Объявляет — ::boost::msm::back::execute_return(library_sm:: * pf) (Event const&, ::boost::msm::back::EventSource) = &library_sm::process_event_internal;
1630   Вызывает m_fsm->m_deferred_events_queue.m_deferred_events_queue.push_back( std::make_pair( ::boost::bind( pf, m_fsm, boost::any_cast<Event>(m_event), static_cast<::boost::msm::back::EventSource>(::boost::msm::back::EVENT_SOURCE_DIRECT | ::boost::msm::back::EVENT_SOURCE_DEFERRED)), static_cast<char>(m_fsm->m_deferred_events_queue.m_cur_seq + 1)))
```

<a id="sym-1697382"></a>

## boost::msm::back11::state_machine::defer_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1645 · function

```
::boost::enable_if<typename::boost::msm::is_kleene_event<Event>::type,void>::type boost::msm::back11::state_machine::defer_event(Event const & e)
```

AST · строки 1645–1659

```
1647 Операция — typedef typename generate_event_set<stt>::type event_list;
1648 Объявляет — bool found = false;
1649 Вызывает boost::fusion::for_each( event_list(), defer_event_kleene_helper<Event,library_sm>(e,this,found))
1652 Если (!found)
1654   Цикл — for (int i = 0; i < nr_regions::value; ++i)
1656     Вызывает this->no_transition(e, *this, this->m_states[i])
```

<a id="sym-1697383"></a>

## boost::msm::back11::state_machine::init_states::init_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1667 · function

```
boost::msm::back11::state_machine::init_states::init_states(int * const init)
```

AST · строки 1667–1667

```
1667 Инициализирует — :m_initial_states(init),m_index(-1)
1667 Пустое тело функции.
```

<a id="sym-1697384"></a>

## boost::msm::back11::state_machine::init_states::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1671 · function

```
void boost::msm::back11::state_machine::init_states::operator ()(::boost::msm::wrap<State> const &)
```

AST · строки 1671–1674

```
1673 Записывает в m_initial_states[++m_index] значение get_state_id<stt,State>::type::value
```

<a id="sym-1697385"></a>

## boost::msm::back11::state_machine::update_state::update_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1681 · function

```
boost::msm::back11::state_machine::update_state::update_state(substate_list & to_overwrite_)
```

AST · строки 1681–1681

```
1681 Инициализирует — :to_overwrite(&to_overwrite_)
1681 Пустое тело функции.
```

<a id="sym-1697386"></a>

## boost::msm::back11::state_machine::update_state::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1683 · function

```
void boost::msm::back11::state_machine::update_state::operator ()(StateType const & astate) const
```

AST · строки 1683–1686

```
1685 Записывает в ::boost::fusion::at_key<StateType>(*to_overwrite) значение astate
```

<a id="sym-1697387"></a>

## boost::msm::back11::state_machine::set_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1690 · function

```
void boost::msm::back11::state_machine::set_states(Expr const & expr)
```

AST · строки 1690–1694

```
1692 Вызывает ::boost::fusion::for_each( ::boost::fusion::as_vector(boost::msm::back::FoldToList()(expr, boost::fusion::nil_())),update_state(this->m_substate_list))
```

<a id="sym-1697388"></a>

## boost::msm::back11::state_machine::state_machine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1697 · function

```
boost::msm::back11::state_machine::state_machine()
```

AST · строки 1697–1713

```
1698 Инициализирует — :Derived() ,m_events_queue() ,m_deferred_events_queue() ,m_history() ,m_event_processing(false) ,m_is_included(false) ,m_visitors() ,m_substate_list()
1708 Вызывает ::boost::mpl::for_each< seq_initial_states, ::boost::msm::wrap<mpl::placeholders::_1> > (init_states(m_states))
1710 Вызывает m_history.set_initial_states(m_states)
1712 Вызывает fill_states(this)
```

<a id="sym-1697389"></a>

## boost::msm::back11::state_machine::state_machine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1720 · function

```
boost::msm::back11::state_machine::state_machine(Expr const & expr,typename::boost::enable_if<typename::boost::proto::is_expr<Expr>::type>::type * =0)
```

AST · строки 1720–1743

```
1722 Инициализирует — :Derived() , m_events_queue() , m_deferred_events_queue() , m_history() , m_event_processing(false) , m_is_included(false) , m_visitors() , m_substate_list()
1731 Вызывает BOOST_MPL_ASSERT_MSG( (::boost::proto::matches<Expr, boost::msm::back::FoldToList>::value), THE_STATES_EXPRESSION_PASSED_DOES_NOT_MATCH_GRAMMAR, (boost::msm::back::FoldToList))
1737 Вызывает ::boost::mpl::for_each< seq_initial_states, ::boost::msm::wrap<mpl::placeholders::_1> > (init_states(m_states))
1739 Вызывает m_history.set_initial_states(m_states)
1741 Вызывает set_states(expr)
1742 Вызывает fill_states(this)
```

<a id="sym-1697390"></a>

## boost::msm::back11::state_machine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1834 · function

```
boost::msm::back11::state_machine::operator =(library_sm const & rhs)
```

Границы Ctags · строки 1834–1842

```
1836 Если (this != &rhs)
1838   Вызывает Derived::operator=(rhs)
1839   Вызывает do_copy(rhs)
1841 Возвращает *this
```

<a id="sym-1697391"></a>

## boost::msm::back11::state_machine::state_machine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1843 · function

```
boost::msm::back11::state_machine::state_machine(library_sm const & rhs)
```

AST · строки 1843–1852

```
1844 Инициализирует — : Derived(rhs)
1846 Если (this != &rhs)
1849   Вызывает fill_states(this)
1850   Вызывает do_copy(rhs)
```

<a id="sym-1697392"></a>

## boost::msm::back11::state_machine::is_event_handling_blocked_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1857 · function

```
bool boost::msm::back11::state_machine::is_event_handling_blocked_helper(::boost::mpl::true_ const &)
```

AST · строки 1857–1868

```
1860 Если (is_flag_active< ::boost::msm::TerminateFlag>())
1861   Возвращает true
1864 Если ( is_flag_active< ::boost::msm::InterruptedFlag>() && !is_flag_active< ::boost::msm::EndInterruptFlag<Event> >())
1866   Возвращает true
1867 Возвращает false
```

<a id="sym-1697393"></a>

## boost::msm::back11::state_machine::is_event_handling_blocked_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1871 · function

```
bool boost::msm::back11::state_machine::is_event_handling_blocked_helper(::boost::mpl::false_ const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1871–1875

```
1874 Возвращает false
```

<a id="sym-1697394"></a>

## boost::msm::back11::state_machine::do_handle_prio_msg_queue_deferred_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1876 · function

```
void boost::msm::back11::state_machine::do_handle_prio_msg_queue_deferred_queue(::boost::msm::back::EventSource source,::boost::msm::back::HandledEnum handled,::boost::mpl::true_ const &)
```

AST · строки 1876–1890

```
1879 Если (!(::boost::msm::back::EVENT_SOURCE_MSG_QUEUE & source))
1881   Вызывает do_post_msg_queue_helper( ::boost::mpl::bool_< is_no_message_queue<library_sm>::type::value>())
1884   Если (!(::boost::msm::back::EVENT_SOURCE_DEFERRED & source))
1886     Объявляет — handle_defer_helper<library_sm> defer_helper(m_deferred_events_queue);
1887     Вызывает defer_helper.do_handle_deferred(::boost::msm::back::HANDLED_TRUE & handled)
```

<a id="sym-1697395"></a>

## boost::msm::back11::state_machine::do_handle_prio_msg_queue_deferred_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1891 · function

```
void boost::msm::back11::state_machine::do_handle_prio_msg_queue_deferred_queue(::boost::msm::back::EventSource source,::boost::msm::back::HandledEnum handled,::boost::mpl::false_ const &)
```

AST · строки 1891–1908

```
1894 Если (!(::boost::msm::back::EVENT_SOURCE_DEFERRED & source))
1896   Объявляет — handle_defer_helper<library_sm> defer_helper(m_deferred_events_queue);
1897   Вызывает defer_helper.do_handle_deferred(::boost::msm::back::HANDLED_TRUE & handled)
1901   Если (!(::boost::msm::back::EVENT_SOURCE_MSG_QUEUE & source))
1903     Вызывает do_post_msg_queue_helper( ::boost::mpl::bool_< is_no_message_queue<library_sm>::type::value>())
```

<a id="sym-1697396"></a>

## boost::msm::back11::state_machine::do_pre_msg_queue_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1911 · function

```
bool boost::msm::back11::state_machine::do_pre_msg_queue_helper(EventType const &,::boost::mpl::true_ const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1911–1915

```
1914 Возвращает true
```

<a id="sym-1697397"></a>

## boost::msm::back11::state_machine::do_pre_msg_queue_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1917 · function

```
bool boost::msm::back11::state_machine::do_pre_msg_queue_helper(EventType const & evt,::boost::mpl::false_ const &)
```

AST · строки 1917–1937

```
1919 Объявляет — ::boost::msm::back::execute_return (library_sm::*pf) (EventType&, ::boost::msm::back::EventSource) = &library_sm::process_event_internal;
1923 Если (m_event_processing)
1926   Вызывает m_events_queue.m_events_queue.push_back( ::boost::bind( pf, this, evt, static_cast<::boost::msm::back::EventSource>(::boost::msm::back::EVENT_SOURCE_DIRECT | ::boost::msm::back::EVENT_SOURCE_MSG_QUEUE)))
1931   Возвращает false
1935 Записывает в m_event_processing значение true
1936 Возвращает true
```

<a id="sym-1697398"></a>

## boost::msm::back11::state_machine::do_post_msg_queue_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1938 · function

```
void boost::msm::back11::state_machine::do_post_msg_queue_helper(::boost::mpl::true_ const &)
```

AST · строки 1938–1941

```
1939 Пустое тело функции.
```

<a id="sym-1697399"></a>

## boost::msm::back11::state_machine::do_post_msg_queue_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1942 · function

```
void boost::msm::back11::state_machine::do_post_msg_queue_helper(::boost::mpl::false_ const &)
```

Передаёт управление process_message_queue с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1942–1945

```
1944 Вызывает process_message_queue(this)
```

<a id="sym-1697400"></a>

## boost::msm::back11::state_machine::do_allow_event_processing_after_transition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1946 · function

```
void boost::msm::back11::state_machine::do_allow_event_processing_after_transition(::boost::mpl::true_ const &)
```

AST · строки 1946–1949

```
1947 Пустое тело функции.
```

<a id="sym-1697401"></a>

## boost::msm::back11::state_machine::do_allow_event_processing_after_transition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1950 · function

```
void boost::msm::back11::state_machine::do_allow_event_processing_after_transition(::boost::mpl::false_ const &)
```

Выполняет присваивание m_event_processing из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1950–1953

```
1952 Записывает в m_event_processing значение false
```

<a id="sym-1697402"></a>

## boost::msm::back11::state_machine::do_process_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1956 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::do_process_helper(EventType && evt,::boost::mpl::true_ const &,bool is_direct_call)
```

AST · строки 1956–1959

```
1958 Возвращает this->do_process_event(std::forward<EventType>(evt),is_direct_call)
```

<a id="sym-1697403"></a>

## boost::msm::back11::state_machine::do_process_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1961 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::do_process_helper(EventType && evt,::boost::mpl::false_ const &,bool is_direct_call)
```

AST с фрагментами · строки 1961–1980

```
1966 Объявляет — std::exception e;
1967 Операция — BOOST_TRY { return this->do_process_event(std::forward<EventType>(evt),is_direct_call)
```

<a id="sym-1697404"></a>

## boost::msm::back11::state_machine::handle_defer_helper::handle_defer_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1986 · function

```
boost::msm::back11::state_machine::handle_defer_helper::handle_defer_helper(deferred_msg_queue_helper<library_sm> &)
```

AST · строки 1986–1986

```
1986 Пустое тело функции.
```

<a id="sym-1697405"></a>

## boost::msm::back11::state_machine::handle_defer_helper::do_handle_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1987 · function

```
void boost::msm::back11::state_machine::handle_defer_helper::do_handle_deferred(bool)
```

AST · строки 1987–1989

```
1988 Пустое тело функции.
```

<a id="sym-1697406"></a>

## boost::msm::back11::state_machine::handle_defer_helper::handle_defer_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1996 · function

```
boost::msm::back11::state_machine::handle_defer_helper::handle_defer_helper(deferred_msg_queue_helper<library_sm> & a_queue)
```

AST · строки 1996–1997

```
1996 Инициализирует — : m_events_queue(a_queue)
1997 Пустое тело функции.
```

<a id="sym-1697407"></a>

## boost::msm::back11::state_machine::handle_defer_helper::do_handle_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 1998 · function

```
void boost::msm::back11::state_machine::handle_defer_helper::do_handle_deferred(bool new_seq=false)
```

AST · строки 1998–2063

```
2004 Если (new_seq)
2006   Операция — ++m_events_queue.m_cur_seq
2009 Объявляет — char& cur_seq = m_events_queue.m_cur_seq;
2014 Объявляет — bool not_only_deferred = false;
2015 Цикл с условием — while (!m_events_queue.m_deferred_events_queue.empty())
2017   Объявляет — typename deferred_events_queue_t::value_type& pair = m_events_queue.m_deferred_events_queue.front();
2020   Если (cur_seq != pair.second)
2022     Выходит из ближайшего цикла или switch — break;
2025   Объявляет — deferred_fct next = pair.first;
2026   Вызывает m_events_queue.m_deferred_events_queue.pop_front()
2027   Объявляет — boost::msm::back::execute_return res = next();
2028   Если (res != ::boost::msm::back::HANDLED_FALSE && res != ::boost::msm::back::HANDLED_DEFERRED)
2030     Записывает в not_only_deferred значение true
2032   Если (not_only_deferred)
2035     Выходит из ближайшего цикла или switch — break;
2038 Если (not_only_deferred)
2043   Вызывает std::stable_sort( m_events_queue.m_deferred_events_queue.begin(), m_events_queue.m_deferred_events_queue.end(), [](typename deferred_events_queue_t::value_type const& d1, typename deferred_events_queue_t::value_type const& d2) { return d1.second > d2.second; } )
2052   Вызывает std::for_each( m_events_queue.m_deferred_events_queue.begin(), m_events_queue.m_deferred_events_queue.end(), [seq = m_events_queue.m_cur_seq](typename deferred_events_queue_t::value_type& d) { d.second = seq+1; } )
2061   Вызывает do_handle_deferred(true)
```

<a id="sym-1697408"></a>

## boost::msm::back11::state_machine::handle_defer_helper::do_handle_deferred::__anon3564b0d30102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2047 · function

```
boost::msm::back11::state_machine::handle_defer_helper::do_handle_deferred::__anon3564b0d30102(typename deferred_events_queue_t::value_type const& d1, typename deferred_events_queue_t::value_type const& d2)
```

Лямбда AST · строки 2047–2049

```
2046 Захват лямбды — []
2048 Возвращает d1.second > d2.second
```

<a id="sym-1697409"></a>

## boost::msm::back11::state_machine::handle_defer_helper::do_handle_deferred::__anon3564b0d30202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2056 · function

```
boost::msm::back11::state_machine::handle_defer_helper::do_handle_deferred::__anon3564b0d30202(typename deferred_events_queue_t::value_type& d)
```

Лямбда AST · строки 2056–2058

```
2055 Захват лямбды — [seq = m_events_queue.m_cur_seq]
2057 Записывает в d.second значение seq+1
```

<a id="sym-1697410"></a>

## boost::msm::back11::state_machine::handle_eventless_transitions_helper::handle_eventless_transitions_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2074 · function

```
boost::msm::back11::state_machine::handle_eventless_transitions_helper::handle_eventless_transitions_helper(library_sm *,bool)
```

AST · строки 2074–2074

```
2074 Пустое тело функции.
```

<a id="sym-1697411"></a>

## boost::msm::back11::state_machine::handle_eventless_transitions_helper::process_completion_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2075 · function

```
void boost::msm::back11::state_machine::handle_eventless_transitions_helper::process_completion_event(::boost::msm::back::EventSource=::boost::msm::back::EVENT_SOURCE_DEFAULT)
```

AST · строки 2075–2075

```
2075 Пустое тело функции.
```

<a id="sym-1697412"></a>

## boost::msm::back11::state_machine::handle_eventless_transitions_helper::handle_eventless_transitions_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2082 · function

```
boost::msm::back11::state_machine::handle_eventless_transitions_helper::handle_eventless_transitions_helper(library_sm * self_,bool handled_)
```

AST · строки 2082–2082

```
2082 Инициализирует — :self(self_),handled(handled_)
2082 Пустое тело функции.
```

<a id="sym-1697413"></a>

## boost::msm::back11::state_machine::handle_eventless_transitions_helper::process_completion_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2083 · function

```
void boost::msm::back11::state_machine::handle_eventless_transitions_helper::process_completion_event(::boost::msm::back::EventSource source=::boost::msm::back::EVENT_SOURCE_DEFAULT)
```

AST · строки 2083–2096

```
2085 Операция — typedef typename ::boost::mpl::deref< typename ::boost::mpl::begin< typename find_completion_events<StateType>::type >::type >::type first_completion_event;
2090 Если (handled)
2092   Вызывает self->process_event_internal( first_completion_event(), source | ::boost::msm::back::EVENT_SOURCE_DIRECT)
```

<a id="sym-1697414"></a>

## boost::msm::back11::state_machine::process_fsm_internal_table::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2110 · function

```
void boost::msm::back11::state_machine::process_fsm_internal_table::process(Event const & evt,library_sm * self_,::boost::msm::back::HandledEnum & result)
```

AST · строки 2110–2113

```
2112 Вызывает do_process(evt,self_,result,is_event_processable())
```

<a id="sym-1697415"></a>

## boost::msm::back11::state_machine::process_fsm_internal_table::do_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2116 · function

```
void boost::msm::back11::state_machine::process_fsm_internal_table::do_process(Event const & evt,library_sm * self_,::boost::msm::back::HandledEnum & result,::boost::mpl::true_)
```

AST · строки 2116–2124

```
2118 Если (result != ::boost::msm::back::HANDLED_TRUE)
2120   Операция — typedef dispatch_table<library_sm,complete_table,Event,CompilePolicy> table;
2121   Объявляет — ::boost::msm::back::HandledEnum res_internal = table::instance().entries[0](*self_, 0, self_->m_states[0], evt);
2122   Записывает в result значение (::boost::msm::back::HandledEnum)((int)result | (int)res_internal)
```

<a id="sym-1697416"></a>

## boost::msm::back11::state_machine::process_fsm_internal_table::do_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2126 · function

```
void boost::msm::back11::state_machine::process_fsm_internal_table::do_process(Event const &,library_sm *,::boost::msm::back::HandledEnum &,::boost::mpl::false_)
```

AST · строки 2126–2129

```
2127 Пустое тело функции.
```

<a id="sym-1697417"></a>

## boost::msm::back11::state_machine::region_processing_helper::region_processing_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2136 · function

```
boost::msm::back11::state_machine::region_processing_helper::region_processing_helper(library_sm * self_,::boost::msm::back::HandledEnum & result_)
```

AST · строки 2136–2137

```
2137 Инициализирует — :self(self_),result(result_)
2137 Пустое тело функции.
```

<a id="sym-1697418"></a>

## boost::msm::back11::state_machine::region_processing_helper::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2139 · function

```
void boost::msm::back11::state_machine::region_processing_helper::process(Event & evt)
```

AST · строки 2139–2150

```
2142 Операция — typedef dispatch_table<library_sm,complete_table,Event,CompilePolicy> table;
2144 Объявляет — ::boost::msm::back::HandledEnum res = table::instance().entries[self->m_states[0]+1]( *self, 0, self->m_states[0], evt);
2147 Записывает в result значение (::boost::msm::back::HandledEnum)((int)result | (int)res)
2149 Вызывает process_fsm_internal_table<Event>::process(evt,self,result)
```

<a id="sym-1697419"></a>

## boost::msm::back11::state_machine::region_processing_helper::In::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2165 · function

```
void boost::msm::back11::state_machine::region_processing_helper::In::process(Event & evt,library_sm * self_,::boost::msm::back::HandledEnum & result_)
```

AST · строки 2165–2175

```
2168 Операция — typedef dispatch_table<library_sm,complete_table,Event,CompilePolicy> table;
2170 Объявляет — ::boost::msm::back::HandledEnum res = table::instance().entries[self_->m_states[region_id::value]+1]( *self_, region_id::value , self_->m_states[region_id::value], evt);
2173 Записывает в result_ значение (::boost::msm::back::HandledEnum)((int)result_ | (int)res)
2174 Вызывает In< ::boost::mpl::int_<region_id::value+1> >::process(evt,self_,result_)
```

<a id="sym-1697420"></a>

## boost::msm::back11::state_machine::region_processing_helper::In::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2182 · function

```
void boost::msm::back11::state_machine::region_processing_helper::In::process(Event & evt,library_sm * self_,::boost::msm::back::HandledEnum & result_)
```

AST · строки 2182–2186

```
2185 Вызывает process_fsm_internal_table<Event>::process(evt,self_,result_)
```

<a id="sym-1697421"></a>

## boost::msm::back11::state_machine::region_processing_helper::region_processing_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2189 · function

```
boost::msm::back11::state_machine::region_processing_helper::region_processing_helper(library_sm * self_,::boost::msm::back::HandledEnum & result_)
```

AST · строки 2189–2190

```
2190 Инициализирует — :self(self_),result(result_)
2190 Пустое тело функции.
```

<a id="sym-1697422"></a>

## boost::msm::back11::state_machine::region_processing_helper::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2192 · function

```
void boost::msm::back11::state_machine::region_processing_helper::process(Event & evt)
```

AST · строки 2192–2195

```
2194 Вызывает In< ::boost::mpl::int_<0> >::process(evt,self,result)
```

<a id="sym-1697423"></a>

## boost::msm::back11::state_machine::process_event_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2204 · function

```
::boost::msm::back::execute_return boost::msm::back11::state_machine::process_event_internal(Event && evt,::boost::msm::back::EventSource source=::boost::msm::back::EVENT_SOURCE_DEFAULT)
```

AST · строки 2204–2247

```
2208 Если (is_event_handling_blocked_helper<Event> ( ::boost::mpl::bool_<has_fsm_blocking_states<library_sm>::type::value>() ) )
2211   Возвращает ::boost::msm::back::HANDLED_TRUE
2215 Если (!do_pre_msg_queue_helper<Event> (evt,::boost::mpl::bool_<is_no_message_queue<library_sm>::type::value>()))
2219   Возвращает ::boost::msm::back::HANDLED_TRUE
2221 Иначе
2224   Объявляет — ::boost::msm::back::HandledEnum handled = this->do_process_helper<Event>( std::forward<Event>(evt), ::boost::mpl::bool_<is_no_exception_thrown<library_sm>::type::value>(), (::boost::msm::back::EVENT_SOURCE_DIRECT & source));
2231   Вызывает do_allow_event_processing_after_transition( ::boost::mpl::bool_<is_no_message_queue<library_sm>::type::value>())
2236   Объявляет — handle_eventless_transitions_helper<library_sm> eventless_helper(this,(::boost::msm::back::HANDLED_TRUE & handled));
2238   Вызывает eventless_helper.process_completion_event(source)
2242   Вызывает do_handle_prio_msg_queue_deferred_queue( source,handled, ::boost::mpl::bool_<has_event_queue_before_deferred_queue<library_sm>::type::value>())
2245   Возвращает handled
```

<a id="sym-1697424"></a>

## boost::msm::back11::state_machine::do_process_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2251 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::do_process_event(Event && evt,bool is_direct_call)
```

AST · строки 2251–2273

```
2253 Объявляет — ::boost::msm::back::HandledEnum handled = ::boost::msm::back::HANDLED_FALSE;
2256 Объявляет — region_processing_helper<Derived> helper(this,handled);
2257 Вызывает helper.process(evt)
2265 Если ( (!is_contained() || is_direct_call) && !handled && !is_completion_event<Event>::type::value)
2267   Цикл — for (int i=0; i<nr_regions::value;++i)
2269     Вызывает this->no_transition(evt,*this,this->m_states[i])
2272 Возвращает handled
```

<a id="sym-1697425"></a>

## boost::msm::back11::state_machine::no_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2277 · function

```
bool boost::msm::back11::state_machine::no_guard(Event const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2277–2277

```
2277 Возвращает true
```

<a id="sym-1697426"></a>

## boost::msm::back11::state_machine::no_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2279 · function

```
void boost::msm::back11::state_machine::no_action(Event const &)
```

AST · строки 2279–2279

```
2279 Пустое тело функции.
```

<a id="sym-1697427"></a>

## boost::msm::back11::state_machine::process_any_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2282 · prototype

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::process_any_event(::boost::any const & evt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1697428"></a>

## boost::msm::back11::state_machine::composite_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2287 · function

```
void boost::msm::back11::state_machine::composite_accept()
```

AST · строки 2287–2291

```
2289 Вызывает this->accept()
2290 Вызывает this->visit_current_states()
```

<a id="sym-1697429"></a>

## boost::msm::back11::state_machine::call_init::call_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2311 · function

```
boost::msm::back11::state_machine::call_init::call_init(Event const & an_event,library_sm * self_)
```

AST · строки 2311–2312

```
2311 Инициализирует — : evt(an_event),self(self_)
2312 Пустое тело функции.
```

<a id="sym-1697430"></a>

## boost::msm::back11::state_machine::call_init::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2314 · function

```
void boost::msm::back11::state_machine::call_init::operator ()(boost::msm::wrap<State> const &)
```

AST · строки 2314–2317

```
2316 Вызывает execute_entry(::boost::fusion::at_key<State>(self->m_substate_list),evt,*self)
```

<a id="sym-1697431"></a>

## boost::msm::back11::state_machine::FlagHelper::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2326 · function

```
bool boost::msm::back11::state_machine::FlagHelper::helper(library_sm const & sm,flag_handler *)
```

AST · строки 2326–2330

```
2329 Возвращает sm.is_flag_active<Flag,Flag_OR>()
```

<a id="sym-1697432"></a>

## boost::msm::back11::state_machine::FlagHelper::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2335 · function

```
bool boost::msm::back11::state_machine::FlagHelper::helper(library_sm const & sm,flag_handler * flags_entries)
```

AST · строки 2335–2339

```
2338 Возвращает flags_entries[sm.current_state()[0]](sm)
```

<a id="sym-1697433"></a>

## boost::msm::back11::state_machine::FlagHandler::flag_true

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2346 · function

```
bool boost::msm::back11::state_machine::FlagHandler::flag_true(library_sm const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2346–2349

```
2348 Возвращает true
```

<a id="sym-1697434"></a>

## boost::msm::back11::state_machine::FlagHandler::flag_false

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2350 · function

```
bool boost::msm::back11::state_machine::FlagHandler::flag_false(library_sm const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2350–2353

```
2352 Возвращает false
```

<a id="sym-1697435"></a>

## boost::msm::back11::state_machine::FlagHandler::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2354 · function

```
bool boost::msm::back11::state_machine::FlagHandler::forward(library_sm const & fsm)
```

AST · строки 2354–2357

```
2356 Возвращает ::boost::fusion::at_key<StateType>(fsm.m_substate_list).template is_flag_active<Flag>()
```

<a id="sym-1697436"></a>

## boost::msm::back11::state_machine::init_flags::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2365 · function

```
void boost::msm::back11::state_machine::init_flags::helper(flag_handler * an_entry,int offset,::boost::mpl::true_ const &)
```

AST · строки 2365–2369

```
2368 Записывает в an_entry[offset] значение &FlagHandler<T,Flag>::forward
```

<a id="sym-1697437"></a>

## boost::msm::back11::state_machine::init_flags::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2371 · function

```
void boost::msm::back11::state_machine::init_flags::helper(flag_handler * an_entry,int offset,::boost::mpl::false_ const &)
```

AST · строки 2371–2375

```
2374 Записывает в an_entry[offset] значение &FlagHandler<T,Flag>::flag_false
```

<a id="sym-1697438"></a>

## boost::msm::back11::state_machine::init_flags::init_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2380 · function

```
boost::msm::back11::state_machine::init_flags::init_flags(flag_handler * entries_)
```

AST · строки 2380–2382

```
2381 Инициализирует — : entries(entries_)
2382 Пустое тело функции.
```

<a id="sym-1697439"></a>

## boost::msm::back11::state_machine::init_flags::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2386 · function

```
void boost::msm::back11::state_machine::init_flags::operator ()(::boost::msm::wrap<StateType> const &)
```

AST с фрагментами · строки 2386–2407

```
2388 Операция — typedef typename get_flag_list<StateType>::type flags;
2389 Операция — typedef typename ::boost::mpl::contains<flags,Flag >::type found;
2391 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,StateType>::type::value))
2391 Операция — ;
2392 Если (found::type::value)
2395   Записывает в entries[state_id] значение &FlagHandler<StateType,Flag>::flag_true
2397 Иначе
2400   Операция — typedef typename ::boost::mpl::and_< typename is_composite_state<StateType>::type, typename ::boost::mpl::not_< typename has_non_forwarding_flag<Flag>::type>::type >::type composite_no_forward;
2405   Вызывает helper<StateType>(entries,state_id,::boost::mpl::bool_<composite_no_forward::type::value>())
```

<a id="sym-1697440"></a>

## boost::msm::back11::state_machine::get_entries_for_flag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2411 · function

```
flag_handler * boost::msm::back11::state_machine::get_entries_for_flag() const
```

AST с фрагментами · строки 2411–2422

```
2413 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, max_state = (mpl::size<state_list>::value))
2413 Операция — ;
2415 Объявляет — static flag_handler flags_entries[max_state];
2417 Объявляет — static flag_handler* flags_entries_ptr = (::boost::mpl::for_each<state_list, boost::msm::wrap< ::boost::mpl::placeholders::_1> > (init_flags<Flag>(flags_entries)), flags_entries);
2421 Возвращает flags_entries_ptr
```

<a id="sym-1697441"></a>

## boost::msm::back11::state_machine::create_state_helper::set_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2428 · function

```
void boost::msm::back11::state_machine::create_state_helper::set_sm(library_sm *)
```

AST · строки 2428–2431

```
2429 Пустое тело функции.
```

<a id="sym-1697442"></a>

## boost::msm::back11::state_machine::create_state_helper::set_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2437 · function

```
void boost::msm::back11::state_machine::create_state_helper::set_sm(library_sm * sm)
```

AST · строки 2437–2441

```
2440 Вызывает ::boost::fusion::at_key<State>(sm->m_substate_list).set_sm_ptr(sm)
```

<a id="sym-1697443"></a>

## boost::msm::back11::state_machine::set_containing_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2484 · function

```
void boost::msm::back11::state_machine::set_containing_sm(ContainingSM * sm)
```

AST · строки 2484–2488

```
2486 Записывает в m_is_included значение true
2487 Вызывает ::boost::fusion::for_each(m_substate_list,add_state<ContainingSM>(this,sm))
```

<a id="sym-1697444"></a>

## boost::msm::back11::state_machine::add_state::add_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2497 · function

```
boost::msm::back11::state_machine::add_state::add_state(library_sm * self_,ContainingSM * sm)
```

AST · строки 2497–2498

```
2498 Инициализирует — : self(self_),containing_sm(sm)
2498 Пустое тело функции.
```

<a id="sym-1697445"></a>

## boost::msm::back11::state_machine::add_state::new_state_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2504 · function

```
::boost::enable_if<typename is_composite_state<StateType>::type,void>::type boost::msm::back11::state_machine::add_state::new_state_helper(boost::msm::back::dummy<0>=0)
```

AST · строки 2504–2508

```
2506 Вызывает ::boost::fusion::at_key<StateType>(self->m_substate_list).set_containing_sm(containing_sm)
2507 Записывает в ::boost::fusion::at_key<StateType>(self->m_substate_list).m_upper_fsm значение containing_sm
```

<a id="sym-1697446"></a>

## boost::msm::back11::state_machine::add_state::new_state_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2518 · function

```
boost::msm::back11::state_machine::add_state::new_state_helper(::boost::msm::back::dummy<1>=0) const
```

AST · строки 2518–2521

```
2519 Пустое тело функции.
```

<a id="sym-1697447"></a>

## boost::msm::back11::state_machine::add_state::new_state_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2525 · function

```
::boost::enable_if<typename is_pseudo_exit<StateType>::type,void>::type boost::msm::back11::state_machine::add_state::new_state_helper(::boost::msm::back::dummy<2>=0) const
```

AST · строки 2525–2532

```
2527 Объявляет — ::boost::msm::back::execute_return (ContainingSM::*pf) (typename StateType::event const& evt)= &ContainingSM::process_event;
2529 Объявляет — ::boost::function<::boost::msm::back::execute_return (typename StateType::event const&)> fct = ::boost::bind(pf,containing_sm,::boost::placeholders::_1);
2531 Вызывает ::boost::fusion::at_key<StateType>(self->m_substate_list).set_forward_fct(fct)
```

<a id="sym-1697448"></a>

## boost::msm::back11::state_machine::add_state::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2535 · function

```
void boost::msm::back11::state_machine::add_state::operator ()(State const &)
```

AST с фрагментами · строки 2535–2545

```
2538 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,State>::value))
2538 Операция — ;
2540 Операция — this->new_state_helper<State>(), create_state_helper<State>::set_sm(self)
2543 Вызывает visitor_helper(state_id,::boost::fusion::at_key<State>(self->m_substate_list), ::boost::mpl::bool_<has_accept_sig<State>::type::value>())
```

<a id="sym-1697449"></a>

## boost::msm::back11::state_machine::add_state::visitor_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2549 · function

```
void boost::msm::back11::state_machine::add_state::visitor_helper(int id,StateType & astate,::boost::mpl::true_ const &) const
```

AST · строки 2549–2553

```
2551 Вызывает visitor_args<StateType,StateType::accept_sig::args_number>:: template helper<StateType>(self,id,astate)
```

<a id="sym-1697450"></a>

## boost::msm::back11::state_machine::add_state::visitor_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2555 · function

```
void boost::msm::back11::state_machine::add_state::visitor_helper(int,StateType &,::boost::mpl::false_ const &) const
```

AST · строки 2555–2558

```
2556 Пустое тело функции.
```

<a id="sym-1697451"></a>

## boost::msm::back11::state_machine::copy_helper::copy_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2567 · function

```
boost::msm::back11::state_machine::copy_helper::copy_helper(library_sm * sm)
```

AST · строки 2567–2568

```
2567 Инициализирует — : m_sm(sm)
2568 Пустое тело функции.
```

<a id="sym-1697452"></a>

## boost::msm::back11::state_machine::copy_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2570 · function

```
void boost::msm::back11::state_machine::copy_helper::operator ()(::boost::msm::wrap<StateType> const &)
```

AST с фрагментами · строки 2570–2578

```
2572 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, state_id = (get_state_id<stt,StateType>::type::value))
2572 Операция — ;
2574 Вызывает visitor_helper<StateType>(state_id)
2577 Вызывает create_state_helper<StateType>::set_sm(m_sm)
```

<a id="sym-1697453"></a>

## boost::msm::back11::state_machine::copy_helper::visitor_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2581 · function

```
::boost::enable_if<typename has_accept_sig<StateType>::type,void>::type boost::msm::back11::state_machine::copy_helper::visitor_helper(int id) const
```

AST · строки 2581–2585

```
2583 Вызывает visitor_args<StateType,StateType::accept_sig::args_number>::template helper<StateType> (m_sm,id,::boost::fusion::at_key<StateType>(m_sm->m_substate_list))
```

<a id="sym-1697454"></a>

## boost::msm::back11::state_machine::copy_helper::visitor_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2588 · function

```
::boost::disable_if<typename has_accept_sig<StateType>::type,void>::type boost::msm::back11::state_machine::copy_helper::visitor_helper(int) const
```

AST · строки 2588–2591

```
2589 Пустое тело функции.
```

<a id="sym-1697455"></a>

## boost::msm::back11::state_machine::region_copy_helper::do_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2599 · function

```
void boost::msm::back11::state_machine::region_copy_helper::do_copy(library_sm * self_,library_sm const & rhs)
```

AST · строки 2599–2603

```
2601 Записывает в self_->m_states[region_id::value] значение rhs.m_states[region_id::value]
2602 Вызывает region_copy_helper< ::boost::mpl::int_<region_id::value+1> >::do_copy(self_,rhs)
```

<a id="sym-1697456"></a>

## boost::msm::back11::state_machine::region_copy_helper::do_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2609 · function

```
void boost::msm::back11::state_machine::region_copy_helper::do_copy(library_sm *,library_sm const &)
```

AST · строки 2609–2609

```
2609 Пустое тело функции.
```

<a id="sym-1697457"></a>

## boost::msm::back11::state_machine::do_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2612 · function

```
void boost::msm::back11::state_machine::do_copy(library_sm const & rhs,::boost::msm::back::dummy<0>=0)
```

AST · строки 2612–2627

```
2616 Вызывает region_copy_helper< ::boost::mpl::int_<0> >::do_copy(this,rhs)
2617 Записывает в m_events_queue значение rhs.m_events_queue
2618 Записывает в m_deferred_events_queue значение rhs.m_deferred_events_queue
2619 Записывает в m_history значение rhs.m_history
2620 Записывает в m_event_processing значение rhs.m_event_processing
2621 Записывает в m_is_included значение rhs.m_is_included
2622 Записывает в m_substate_list значение rhs.m_substate_list
2625 Вызывает ::boost::mpl::for_each<state_list, ::boost::msm::wrap< ::boost::mpl::placeholders::_1> > (copy_helper(this))
```

<a id="sym-1697458"></a>

## boost::msm::back11::state_machine::entry_exit_helper::entry_exit_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2634 · function

```
boost::msm::back11::state_machine::entry_exit_helper::entry_exit_helper(int id,Event const & e,library_sm * self_)
```

AST · строки 2634–2635

```
2634 Инициализирует — : state_id(id),evt(e),self(self_)
2635 Пустое тело функции.
```

<a id="sym-1697459"></a>

## boost::msm::back11::state_machine::entry_exit_helper::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2639 · function

```
::boost::enable_if<typename IsEntry::type,void>::type boost::msm::back11::state_machine::entry_exit_helper::helper(::boost::msm::back::dummy<0>=0)
```

AST с фрагментами · строки 2639–2646

```
2641 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, id = (get_state_id<stt,State>::value))
2641 Операция — ;
2642 Если (id == state_id)
2644   Вызывает execute_entry<State>(::boost::fusion::at_key<State>(self->m_substate_list),evt,*self)
```

<a id="sym-1697460"></a>

## boost::msm::back11::state_machine::entry_exit_helper::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2650 · function

```
boost::disable_if<typename IsEntry::type,void>::type boost::msm::back11::state_machine::entry_exit_helper::helper(::boost::msm::back::dummy<1>=0)
```

AST с фрагментами · строки 2650–2657

```
2652 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, id = (get_state_id<stt,State>::value))
2652 Операция — ;
2653 Если (id == state_id)
2655   Вызывает execute_exit<State>(::boost::fusion::at_key<State>(self->m_substate_list),evt,*self)
```

<a id="sym-1697461"></a>

## boost::msm::back11::state_machine::entry_exit_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2660 · function

```
void boost::msm::back11::state_machine::entry_exit_helper::operator ()(::boost::msm::wrap<State> const &)
```

AST · строки 2660–2663

```
2662 Вызывает entry_exit_helper<Event,is_entry>::template helper< ::boost::mpl::bool_<is_entry>,State >()
```

<a id="sym-1697462"></a>

## boost::msm::back11::state_machine::region_start_helper::do_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2675 · function

```
void boost::msm::back11::state_machine::region_start_helper::do_start(library_sm * self_,Event const & incomingEvent)
```

AST · строки 2675–2682

```
2678 Вызывает ::boost::mpl::for_each<state_list, ::boost::msm::wrap< ::boost::mpl::placeholders::_1> > (entry_exit_helper<Event,true>(self_->m_states[region_id::value],incomingEvent,self_))
2680 Вызывает region_start_helper < ::boost::mpl::int_<region_id::value+1> >::do_start(self_,incomingEvent)
```

<a id="sym-1697463"></a>

## boost::msm::back11::state_machine::region_start_helper::do_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2689 · function

```
void boost::msm::back11::state_machine::region_start_helper::do_start(library_sm *,Event const &)
```

AST · строки 2689–2689

```
2689 Пустое тело функции.
```

<a id="sym-1697464"></a>

## boost::msm::back11::state_machine::internal_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2693 · function

```
void boost::msm::back11::state_machine::internal_start(Event const & incomingEvent)
```

AST · строки 2693–2699

```
2695 Вызывает region_start_helper< ::boost::mpl::int_<0> >::do_start(this,incomingEvent)
2697 Объявляет — handle_eventless_transitions_helper<library_sm> eventless_helper(this,true);
2698 Вызывает eventless_helper.process_completion_event()
```

<a id="sym-1697465"></a>

## boost::msm::back11::state_machine::direct_event_start_helper::direct_event_start_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2724 · function

```
boost::msm::back11::state_machine::direct_event_start_helper::direct_event_start_helper(library_sm * self_)
```

AST · строки 2724–2724

```
2724 Инициализирует — :self(self_)
2724 Пустое тело функции.
```

<a id="sym-1697466"></a>

## boost::msm::back11::state_machine::direct_event_start_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2728 · function

```
::boost::disable_if<typename has_direct_entry<EventType>::type,void>::type boost::msm::back11::state_machine::direct_event_start_helper::operator ()(EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<0>=0)
```

AST · строки 2728–2732

```
2730 Вызывает (static_cast<Derived*>(self))->on_entry(evt,fsm)
2731 Вызывает self->internal_start(evt)
```

<a id="sym-1697467"></a>

## boost::msm::back11::state_machine::direct_event_start_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2745 · function

```
boost::msm::back11::state_machine::direct_event_start_helper::operator ()(EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<1>=0)
```

AST · строки 2745–2754

```
2747 Вызывает (static_cast<Derived*>(self))->on_entry(evt,fsm)
2748 Объявляет — int state_id = get_state_id<stt,typename EventType::active_state::wrapped_entry>::value;
2749 Вызывает BOOST_STATIC_ASSERT(find_region_id<typename EventType::active_state::wrapped_entry>::region_index >= 0)
2750 Вызывает BOOST_STATIC_ASSERT(find_region_id<typename EventType::active_state::wrapped_entry>::region_index < nr_regions::value)
2752 Записывает в self->m_states[find_region_id<typename EventType::active_state::wrapped_entry>::region_index] значение state_id
2753 Вызывает self->internal_start(evt.m_event)
```

<a id="sym-1697468"></a>

## boost::msm::back11::state_machine::direct_event_start_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2767 · function

```
boost::msm::back11::state_machine::direct_event_start_helper::operator ()(EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<2>=0)
```

AST · строки 2767–2775

```
2769 Вызывает (static_cast<Derived*>(self))->on_entry(evt,fsm)
2770 Вызывает ::boost::mpl::for_each<typename EventType::active_state, ::boost::msm::wrap< ::boost::mpl::placeholders::_1> > (fork_helper<EventType>(self,evt))
2774 Вызывает self->internal_start(evt.m_event)
```

<a id="sym-1697469"></a>

## boost::msm::back11::state_machine::direct_event_start_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2782 · function

```
::boost::enable_if<typename is_pseudo_entry<typename EventType::active_state>::type,void>::type boost::msm::back11::state_machine::direct_event_start_helper::operator ()(EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<3>=0)
```

AST · строки 2782–2795

```
2785 Вызывает (static_cast<Derived*>(self))->on_entry(evt,fsm)
2786 Объявляет — int state_id = get_state_id<stt,typename EventType::active_state::wrapped_entry>::value;
2787 Вызывает BOOST_STATIC_ASSERT(find_region_id<typename EventType::active_state::wrapped_entry>::region_index >= 0)
2788 Вызывает BOOST_STATIC_ASSERT(find_region_id<typename EventType::active_state::wrapped_entry>::region_index < nr_regions::value)
2790 Записывает в self->m_states[find_region_id<typename EventType::active_state::wrapped_entry>::region_index] значение state_id
2791 Вызывает self->internal_start(evt.m_event)
2794 Вызывает self->process_event(evt.m_event)
```

<a id="sym-1697470"></a>

## boost::msm::back11::state_machine::direct_event_start_helper::fork_helper::fork_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2802 · function

```
boost::msm::back11::state_machine::direct_event_start_helper::fork_helper::fork_helper(library_sm * self_,EventType const & evt_)
```

AST · строки 2802–2803

```
2802 Инициализирует — : helper_self(self_),helper_evt(evt_)
2803 Пустое тело функции.
```

<a id="sym-1697471"></a>

## boost::msm::back11::state_machine::direct_event_start_helper::fork_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2805 · function

```
void boost::msm::back11::state_machine::direct_event_start_helper::fork_helper::operator ()(::boost::msm::wrap<StateType> const &)
```

AST · строки 2805–2811

```
2807 Объявляет — int state_id = get_state_id<stt,typename StateType::wrapped_entry>::value;
2808 Вызывает BOOST_STATIC_ASSERT(find_region_id<typename StateType::wrapped_entry>::region_index >= 0)
2809 Вызывает BOOST_STATIC_ASSERT(find_region_id<typename StateType::wrapped_entry>::region_index < nr_regions::value)
2810 Записывает в helper_self->m_states[find_region_id<typename StateType::wrapped_entry>::region_index] значение state_id
```

<a id="sym-1697472"></a>

## boost::msm::back11::state_machine::region_entry_exit_helper::do_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2823 · function

```
void boost::msm::back11::state_machine::region_entry_exit_helper::do_entry(library_sm * self_,Event const & incomingEvent)
```

AST · строки 2823–2829

```
2825 Записывает в self_->m_states[region_id::value] значение self_->m_history.history_entry(incomingEvent)[region_id::value]
2827 Вызывает region_entry_exit_helper < ::boost::mpl::int_<region_id::value+1> >::do_entry(self_,incomingEvent)
```

<a id="sym-1697473"></a>

## boost::msm::back11::state_machine::region_entry_exit_helper::do_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2831 · function

```
void boost::msm::back11::state_machine::region_entry_exit_helper::do_exit(library_sm * self_,Event const & incomingEvent)
```

AST · строки 2831–2837

```
2833 Вызывает ::boost::mpl::for_each<state_list, ::boost::msm::wrap< ::boost::mpl::placeholders::_1> > (entry_exit_helper<Event,false>(self_->m_states[region_id::value],incomingEvent,self_))
2835 Вызывает region_entry_exit_helper < ::boost::mpl::int_<region_id::value+1> >::do_exit(self_,incomingEvent)
```

<a id="sym-1697474"></a>

## boost::msm::back11::state_machine::region_entry_exit_helper::do_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2844 · function

```
void boost::msm::back11::state_machine::region_entry_exit_helper::do_entry(library_sm *,Event const &)
```

AST · строки 2844–2844

```
2844 Пустое тело функции.
```

<a id="sym-1697475"></a>

## boost::msm::back11::state_machine::region_entry_exit_helper::do_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2846 · function

```
void boost::msm::back11::state_machine::region_entry_exit_helper::do_exit(library_sm *,Event const &)
```

AST · строки 2846–2846

```
2846 Пустое тело функции.
```

<a id="sym-1697476"></a>

## boost::msm::back11::state_machine::do_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2850 · function

```
void boost::msm::back11::state_machine::do_entry(Event const & incomingEvent,FsmType & fsm)
```

AST · строки 2850–2864

```
2853 Вызывает region_entry_exit_helper< ::boost::mpl::int_<0> >::do_entry(this,incomingEvent)
2855 Записывает в m_event_processing значение true
2857 Вызывает direct_event_start_helper(this)(incomingEvent,fsm)
2859 Записывает в m_event_processing значение false
2861 Объявляет — handle_defer_helper<library_sm> defer_helper(m_deferred_events_queue);
2862 Вызывает defer_helper.do_handle_deferred(true)
2863 Вызывает process_message_queue(this)
```

<a id="sym-1697477"></a>

## boost::msm::back11::state_machine::do_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2866 · function

```
void boost::msm::back11::state_machine::do_exit(Event const & incomingEvent,FsmType & fsm)
```

AST · строки 2866–2880

```
2870 Вызывает region_entry_exit_helper< ::boost::mpl::int_<0> >::do_exit(this,incomingEvent)
2872 Вызывает (static_cast<Derived*>(this))->on_exit(incomingEvent,fsm)
2874 Вызывает m_history.history_exit(this->m_states)
2876 Если (!m_history.process_deferred_events(incomingEvent))
2878   Вызывает clear_deferred_queue()
```

<a id="sym-1697478"></a>

## boost::msm::back11::state_machine::call_no_transition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2888 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::call_no_transition(library_sm &,int,int,Event &)
```

AST · строки 2888–2891

```
2890 Возвращает ::boost::msm::back::HANDLED_FALSE
```

<a id="sym-1697479"></a>

## boost::msm::back11::state_machine::call_no_transition_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2894 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::call_no_transition_internal(library_sm &,int,int,Event &)
```

AST · строки 2894–2899

```
2898 Возвращает ::boost::msm::back::HANDLED_FALSE
```

<a id="sym-1697480"></a>

## boost::msm::back11::state_machine::defer_transition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2902 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::defer_transition(library_sm & fsm,int,int,Event & e)
```

AST · строки 2902–2906

```
2904 Вызывает fsm.defer_event(e)
2905 Возвращает ::boost::msm::back::HANDLED_DEFERRED
```

<a id="sym-1697481"></a>

## boost::msm::back11::state_machine::default_eventless_transition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2910 · function

```
::boost::msm::back::HandledEnum boost::msm::back11::state_machine::default_eventless_transition(library_sm &,int,int,Event &)
```

AST · строки 2910–2913

```
2912 Возвращает ::boost::msm::back::HANDLED_FALSE
```

<a id="sym-1697482"></a>

## boost::msm::back11::state_machine::process_message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2919 · function

```
void boost::msm::back11::state_machine::process_message_queue(StateType *,typename::boost::disable_if<typename is_no_message_queue<StateType>::type,void>::type * =0)
```

AST · строки 2919–2929

```
2923 Цикл с условием — while (!m_events_queue.m_events_queue.empty())
2925   Объявляет — transition_fct next = m_events_queue.m_events_queue.front();
2926   Вызывает m_events_queue.m_events_queue.pop_front()
2927   Вызывает next()
```

<a id="sym-1697483"></a>

## boost::msm::back11::state_machine::process_message_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2931 · function

```
void boost::msm::back11::state_machine::process_message_queue(StateType *,typename::boost::enable_if<typename is_no_message_queue<StateType>::type,void>::type * =0)
```

AST · строки 2931–2935

```
2933 Пустое тело функции.
```

<a id="sym-1697484"></a>

## boost::msm::back11::state_machine::remove_direct_entry_event_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2941 · function

```
boost::enable_if<typename has_direct_entry<EventType>::type,typename EventType::contained_event const &>::type boost::msm::back11::state_machine::remove_direct_entry_event_wrapper(EventType const & evt,boost::msm::back::dummy<0>=0)
```

AST · строки 2941–2944

```
2943 Возвращает evt.m_event
```

<a id="sym-1697485"></a>

## boost::msm::back11::state_machine::remove_direct_entry_event_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2947 · function

```
boost::disable_if<typename has_direct_entry<EventType>::type,EventType const &>::type boost::msm::back11::state_machine::remove_direct_entry_event_wrapper(EventType const & evt,boost::msm::back::dummy<1>=0)
```

AST · строки 2947–2951

```
2950 Возвращает evt
```

<a id="sym-1697486"></a>

## boost::msm::back11::state_machine::execute_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2958 · function

```
boost::enable_if<typename is_composite_state<StateType>::type,void>::type boost::msm::back11::state_machine::execute_entry(StateType & astate,EventType const & evt,FsmType & fsm,boost::msm::back::dummy<0>=0)
```

Передаёт управление astate.do_entry с аргументами evt,fsm. Сам вызов записан как отдельная инструкция.

AST · строки 2958–2962

```
2961 Вызывает astate.do_entry(evt,fsm)
```

<a id="sym-1697487"></a>

## boost::msm::back11::state_machine::execute_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2969 · function

```
boost::msm::back11::state_machine::execute_entry(StateType & astate,EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<1>=0)
```

AST · строки 2969–2973

```
2972 Вызывает astate.on_entry(remove_direct_entry_event_wrapper(evt),fsm)
```

<a id="sym-1697488"></a>

## boost::msm::back11::state_machine::execute_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2978 · function

```
::boost::enable_if<typename is_pseudo_exit<StateType>::type,void>::type boost::msm::back11::state_machine::execute_entry(StateType & astate,EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<2>=0)
```

AST · строки 2978–2984

```
2982 Вызывает astate.on_entry(evt,fsm)
2983 Вызывает astate.forward_event(evt)
```

<a id="sym-1697489"></a>

## boost::msm::back11::state_machine::execute_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2988 · function

```
::boost::enable_if<typename is_composite_state<StateType>::type,void>::type boost::msm::back11::state_machine::execute_exit(StateType & astate,EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<0>=0)
```

Передаёт управление astate.do_exit с аргументами evt,fsm. Сам вызов записан как отдельная инструкция.

AST · строки 2988–2991

```
2990 Вызывает astate.do_exit(evt,fsm)
```

<a id="sym-1697490"></a>

## boost::msm::back11::state_machine::execute_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 2995 · function

```
::boost::disable_if<typename is_composite_state<StateType>::type,void>::type boost::msm::back11::state_machine::execute_exit(StateType & astate,EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<1>=0)
```

Передаёт управление astate.on_exit с аргументами evt,fsm. Сам вызов записан как отдельная инструкция.

AST · строки 2995–2999

```
2998 Вызывает astate.on_exit(evt,fsm)
```

<a id="sym-1697491"></a>

## boost::msm::back11::state_machine::convert_event_and_execute_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 3007 · function

```
boost::msm::back11::state_machine::convert_event_and_execute_entry(StateType & astate,EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<1>=0)
```

AST · строки 3007–3011

```
3010 Вызывает execute_entry<StateType>(astate,evt,fsm)
```

<a id="sym-1697492"></a>

## boost::msm::back11::state_machine::convert_event_and_execute_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 3017 · function

```
boost::msm::back11::state_machine::convert_event_and_execute_entry(StateType & astate,EventType const & evt,FsmType & fsm,::boost::msm::back::dummy<0>=0)
```

AST · строки 3017–3021

```
3020 Вызывает execute_entry(astate,msm::back11::direct_entry_event<TargetType,EventType>(evt),fsm)
```

<a id="sym-1697493"></a>

## boost::msm::back11::state_machine::fill_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 3025 · function

```
void boost::msm::back11::state_machine::fill_states(ContainingSM * containing_sm=0)
```

AST с фрагментами · строки 3025–3037

```
3028 Вызывает FsmCheckPolicy::template check_orthogonality<library_sm>()
3030 Вызывает FsmCheckPolicy::template check_unreachable_states<library_sm>()
3032 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, max_state = (mpl::size<state_list>::value))
3032 Операция — ;
3034 Вызывает m_visitors.fill_visitors(max_state)
3035 Вызывает ::boost::fusion::for_each(m_substate_list,add_state<ContainingSM>(this,containing_sm))
```

<a id="sym-1697494"></a>

## boost::msm::back11::state_machine::msg_queue_helper::msg_queue_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/back11/state_machine.hpp, строка 3044 · function

```
boost::msm::back11::state_machine::msg_queue_helper::msg_queue_helper()
```

AST · строки 3044–3044

```
3044 Инициализирует — :m_events_queue()
3044 Пустое тело функции.
```

<a id="sym-1697495"></a>

## boost::msm::front::default_base_state::~default_base_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/common_states.hpp, строка 26 · function

```
boost::msm::front::default_base_state::~default_base_state()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1697496"></a>

## boost::msm::front::polymorphic_state::~polymorphic_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/common_states.hpp, строка 31 · function

```
boost::msm::front::polymorphic_state::~polymorphic_state()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1697497"></a>

## boost::msm::front::none::none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/completion_event.hpp, строка 21 · function

```
boost::msm::front::none::none()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1697498"></a>

## boost::msm::front::none::none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/completion_event.hpp, строка 23 · function

```
boost::msm::front::none::none(Event const &)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1697499"></a>

## boost::msm::front::detail::inherit_attributes::inherit_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/detail/common_states.hpp, строка 27 · function

```
boost::msm::front::detail::inherit_attributes::inherit_attributes()
```

AST · строки 27–27

```
27 Инициализирует — :m_attributes()
27 Пустое тело функции.
```

<a id="sym-1697500"></a>

## boost::msm::front::detail::inherit_attributes::inherit_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/detail/common_states.hpp, строка 28 · function

```
boost::msm::front::detail::inherit_attributes::inherit_attributes(Attributes const & the_attributes)
```

AST · строки 28–28

```
28 Инициализирует — :m_attributes(the_attributes)
28 Пустое тело функции.
```

<a id="sym-1697501"></a>

## boost::msm::front::detail::inherit_attributes::get_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/detail/common_states.hpp, строка 34 · function

```
::boost::fusion::result_of::at_key<attributes_type,Index>::type boost::msm::front::detail::inherit_attributes::get_attribute(Index const &)
```

AST · строки 34–37

```
36 Возвращает ::boost::fusion::at_key<Index>(m_attributes)
```

<a id="sym-1697502"></a>

## boost::msm::front::detail::inherit_attributes::get_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/detail/common_states.hpp, строка 43 · function

```
::boost::add_const<typename::boost::fusion::result_of::at_key<attributes_type,Index>::type>::type boost::msm::front::detail::inherit_attributes::get_attribute(Index const &) const
```

AST · строки 43–50

```
45 Возвращает const_cast< typename ::boost::add_const< typename ::boost::fusion::result_of::at_key< attributes_type, Index >::type>::type> (::boost::fusion::at_key<Index>(m_attributes))
```

<a id="sym-1697503"></a>

## boost::msm::front::detail::state_base::on_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/detail/common_states.hpp, строка 67 · function

```
void boost::msm::front::detail::state_base::on_entry(Event const &,FSM &)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1697504"></a>

## boost::msm::front::detail::state_base::on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/detail/common_states.hpp, строка 69 · function

```
void boost::msm::front::detail::state_base::on_exit(Event const &,FSM &)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1697505"></a>

## boost::msm::front::detail::row2_action_helper::call_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/detail/row2_helper.hpp, строка 29 · function

```
void boost::msm::front::detail::row2_action_helper::call_helper(FSM &,Evt const & evt,SourceState &,TargetState &,AllStates & all_states,::boost::mpl::false_ const &)
```

AST · строки 29–34

```
33 Вызывает ( ::boost::fusion::at_key<CalledForAction>(all_states).*action)(evt)
```

<a id="sym-1697506"></a>

## boost::msm::front::detail::row2_action_helper::call_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/detail/row2_helper.hpp, строка 36 · function

```
void boost::msm::front::detail::row2_action_helper::call_helper(FSM & fsm,Evt const & evt,SourceState &,TargetState &,AllStates &,::boost::mpl::true_ const &)
```

AST · строки 36–41

```
40 Вызывает (fsm.*action)(evt)
```

<a id="sym-1697507"></a>

## boost::msm::front::detail::row2_guard_helper::call_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/detail/row2_helper.hpp, строка 52 · function

```
bool boost::msm::front::detail::row2_guard_helper::call_helper(FSM &,Evt const & evt,SourceState &,TargetState &,AllStates & all_states,::boost::mpl::false_ const &)
```

AST · строки 52–57

```
56 Возвращает ( ::boost::fusion::at_key<CalledForGuard>(all_states).*guard)(evt)
```

<a id="sym-1697508"></a>

## boost::msm::front::detail::row2_guard_helper::call_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/detail/row2_helper.hpp, строка 59 · function

```
bool boost::msm::front::detail::row2_guard_helper::call_helper(FSM & fsm,Evt const & evt,SourceState &,TargetState &,AllStates &,::boost::mpl::true_ const &)
```

AST · строки 59–64

```
63 Возвращает (fsm.*guard)(evt)
```

<a id="sym-1697509"></a>

## boost::msm::front::euml::No_Exception::No_Exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 282 · function

```
boost::msm::front::euml::No_Exception::No_Exception()
```

AST · строки 282–282

```
282 Пустое тело функции.
```

<a id="sym-1697510"></a>

## boost::msm::front::euml::No_Msg_Queue::No_Msg_Queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 287 · function

```
boost::msm::front::euml::No_Msg_Queue::No_Msg_Queue()
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-1697511"></a>

## boost::msm::front::euml::Deferred_Events::Deferred_Events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 292 · function

```
boost::msm::front::euml::Deferred_Events::Deferred_Events()
```

AST · строки 292–292

```
292 Пустое тело функции.
```

<a id="sym-1697512"></a>

## boost::msm::front::euml::ActiveStateSwitchBeforeTransition::ActiveStateSwitchBeforeTransition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 301 · function

```
boost::msm::front::euml::ActiveStateSwitchBeforeTransition::ActiveStateSwitchBeforeTransition()
```

AST · строки 301–301

```
301 Пустое тело функции.
```

<a id="sym-1697513"></a>

## boost::msm::front::euml::ActiveStateSwitchAfterExit::ActiveStateSwitchAfterExit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 308 · function

```
boost::msm::front::euml::ActiveStateSwitchAfterExit::ActiveStateSwitchAfterExit()
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-1697514"></a>

## boost::msm::front::euml::ActiveStateSwitchAfterAction::ActiveStateSwitchAfterAction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 315 · function

```
boost::msm::front::euml::ActiveStateSwitchAfterAction::ActiveStateSwitchAfterAction()
```

AST · строки 315–315

```
315 Пустое тело функции.
```

<a id="sym-1697515"></a>

## boost::msm::front::euml::make_T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 332 · function

```
T boost::msm::front::euml::make_T(T t)
```

AST · строки 332–332

```
332 Возвращает t
```

<a id="sym-1697516"></a>

## boost::msm::front::euml::NoAction::NoAction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 341 · function

```
boost::msm::front::euml::NoAction::NoAction()
```

AST · строки 341–341

```
341 Пустое тело функции.
```

<a id="sym-1697517"></a>

## boost::msm::front::euml::NoAction::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 358 · function

```
bool boost::msm::front::euml::NoAction::operator ()(Event const &,FSM &,STATE &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 358–362

```
361 Возвращает true
```

<a id="sym-1697518"></a>

## boost::msm::front::euml::NoAction::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 364 · function

```
bool boost::msm::front::euml::NoAction::operator ()(EVT const &,FSM &,SourceState &,TargetState &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 364–368

```
367 Возвращает true
```

<a id="sym-1697519"></a>

## boost::msm::front::euml::GetSource_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 386 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::GetSource_::operator ()(EVT const &,FSM &,SourceState & src,TargetState &) const
```

AST · строки 386–389

```
388 Возвращает src.get_attribute(Index())
```

<a id="sym-1697520"></a>

## boost::msm::front::euml::GetSource_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 403 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::GetSource_::operator ()(EVT const &,FSM &,SourceState & src,TargetState &) const
```

AST · строки 403–406

```
405 Возвращает src
```

<a id="sym-1697521"></a>

## boost::msm::front::euml::GetSource_Helper::GetSource_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 410 · function

```
boost::msm::front::euml::GetSource_Helper::GetSource_Helper()
```

AST · строки 410–410

```
410 Пустое тело функции.
```

<a id="sym-1697522"></a>

## boost::msm::front::euml::GetTarget_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 436 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::GetTarget_::operator ()(EVT const &,FSM &,SourceState &,TargetState & tgt) const
```

AST · строки 436–439

```
438 Возвращает tgt.get_attribute(Index())
```

<a id="sym-1697523"></a>

## boost::msm::front::euml::GetTarget_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 453 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::GetTarget_::operator ()(EVT const &,FSM &,SourceState &,TargetState & tgt) const
```

AST · строки 453–456

```
455 Возвращает tgt
```

<a id="sym-1697524"></a>

## boost::msm::front::euml::GetTarget_Helper::GetTarget_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 460 · function

```
boost::msm::front::euml::GetTarget_Helper::GetTarget_Helper()
```

AST · строки 460–460

```
460 Пустое тело функции.
```

<a id="sym-1697525"></a>

## boost::msm::front::euml::GetState_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 486 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::GetState_::operator ()(Event const &,FSM &,STATE & state)
```

AST · строки 486–489

```
488 Возвращает state.get_attribute(Index())
```

<a id="sym-1697526"></a>

## boost::msm::front::euml::GetState_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 505 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::GetState_::operator ()(Event const &,FSM &,STATE & state)
```

AST · строки 505–508

```
507 Возвращает state
```

<a id="sym-1697527"></a>

## boost::msm::front::euml::GetState_Helper::GetState_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 512 · function

```
boost::msm::front::euml::GetState_Helper::GetState_Helper()
```

AST · строки 512–512

```
512 Пустое тело функции.
```

<a id="sym-1697528"></a>

## boost::msm::front::euml::GetEvent_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 546 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::GetEvent_::operator ()(Event const & evt,FSM &,STATE &)
```

AST · строки 546–549

```
548 Возвращает evt.get_attribute(Index())
```

<a id="sym-1697529"></a>

## boost::msm::front::euml::GetEvent_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 552 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::GetEvent_::operator ()(EVT const & evt,FSM &,SourceState &,TargetState &) const
```

AST · строки 552–555

```
554 Возвращает evt.get_attribute(Index())
```

<a id="sym-1697530"></a>

## boost::msm::front::euml::GetEvent_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 574 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::GetEvent_::operator ()(Event const & evt,FSM &,STATE &)
```

AST · строки 574–577

```
576 Возвращает evt
```

<a id="sym-1697531"></a>

## boost::msm::front::euml::GetEvent_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 580 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::GetEvent_::operator ()(EVT const & evt,FSM &,SourceState &,TargetState &) const
```

AST · строки 580–583

```
582 Возвращает evt
```

<a id="sym-1697532"></a>

## boost::msm::front::euml::GetEvent_Helper::GetEvent_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 587 · function

```
boost::msm::front::euml::GetEvent_Helper::GetEvent_Helper()
```

AST · строки 587–587

```
587 Пустое тело функции.
```

<a id="sym-1697533"></a>

## boost::msm::front::euml::GetFsm_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 619 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::GetFsm_::operator ()(Event const &,FSM & fsm,STATE &)
```

AST · строки 619–622

```
621 Возвращает fsm.get_attribute(Index())
```

<a id="sym-1697534"></a>

## boost::msm::front::euml::GetFsm_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 625 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::GetFsm_::operator ()(EVT const &,FSM & fsm,SourceState &,TargetState &) const
```

AST · строки 625–628

```
627 Возвращает fsm.get_attribute(Index())
```

<a id="sym-1697535"></a>

## boost::msm::front::euml::GetFsm_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 649 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::GetFsm_::operator ()(Event const &,FSM & fsm,STATE &)
```

AST · строки 649–652

```
651 Возвращает fsm
```

<a id="sym-1697536"></a>

## boost::msm::front::euml::GetFsm_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 655 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::GetFsm_::operator ()(EVT const &,FSM & fsm,SourceState &,TargetState &) const
```

AST · строки 655–658

```
657 Возвращает fsm
```

<a id="sym-1697537"></a>

## boost::msm::front::euml::GetFsm_Helper::GetFsm_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 662 · function

```
boost::msm::front::euml::GetFsm_Helper::GetFsm_Helper()
```

AST · строки 662–662

```
662 Пустое тело функции.
```

<a id="sym-1697538"></a>

## boost::msm::front::euml::SubState_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 692 · function

```
StateName & boost::msm::front::euml::SubState_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

Границы Ctags · строки 692–695

```
694 Возвращает (Param1()(evt,fsm,src,tgt)).template get_state<StateName&>()
```

<a id="sym-1697539"></a>

## boost::msm::front::euml::SubState_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 697 · function

```
StateName & boost::msm::front::euml::SubState_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

Границы Ctags · строки 697–700

```
699 Возвращает (Param1()(evt,fsm,state)).template get_state<StateName&>()
```

<a id="sym-1697540"></a>

## boost::msm::front::euml::SubState_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 720 · function

```
StateName & boost::msm::front::euml::SubState_::operator ()(EVT const &,FSM & fsm,SourceState &,TargetState &) const
```

Границы Ctags · строки 720–723

```
722 Возвращает fsm.template get_state<StateName&>()
```

<a id="sym-1697541"></a>

## boost::msm::front::euml::SubState_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 725 · function

```
StateName & boost::msm::front::euml::SubState_::operator ()(Event const &,FSM & fsm,STATE &) const
```

Границы Ctags · строки 725–728

```
727 Возвращает fsm.template get_state<StateName&>()
```

<a id="sym-1697542"></a>

## boost::msm::front::euml::SubState_Helper::SubState_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 733 · function

```
boost::msm::front::euml::SubState_Helper::SubState_Helper()
```

AST · строки 733–733

```
733 Пустое тело функции.
```

<a id="sym-1697543"></a>

## boost::msm::front::euml::GetAttribute_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 779 · function

```
boost::msm::front::euml::GetAttribute_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 779–782

```
781 Возвращает (Target()(evt,fsm,src,tgt)).get_attribute(Index())
```

<a id="sym-1697544"></a>

## boost::msm::front::euml::GetAttribute_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 788 · function

```
boost::msm::front::euml::GetAttribute_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 788–791

```
790 Возвращает (Target()(evt,fsm,state)).get_attribute(Index())
```

<a id="sym-1697545"></a>

## boost::msm::front::euml::GetAttribute_Helper::GetAttribute_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 796 · function

```
boost::msm::front::euml::GetAttribute_Helper::GetAttribute_Helper()
```

AST · строки 796–796

```
796 Пустое тело функции.
```

<a id="sym-1697546"></a>

## boost::msm::front::euml::Source_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 824 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::Source_::operator ()(EVT const &,FSM &,SourceState & src,TargetState &) const
```

AST · строки 824–827

```
826 Возвращает src.get_attribute(Index())
```

<a id="sym-1697547"></a>

## boost::msm::front::euml::Target_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 844 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::Target_::operator ()(EVT const &,FSM &,SourceState &,TargetState & tgt) const
```

AST · строки 844–847

```
846 Возвращает tgt.get_attribute(Index())
```

<a id="sym-1697548"></a>

## boost::msm::front::euml::State_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 865 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::State_::operator ()(Event const &,FSM &,STATE & state)
```

AST · строки 865–868

```
867 Возвращает state.get_attribute(Index())
```

<a id="sym-1697549"></a>

## boost::msm::front::euml::Event_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 893 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::Event_::operator ()(Event const & evt,FSM &,STATE &)
```

AST · строки 893–896

```
895 Возвращает evt.get_attribute(Index())
```

<a id="sym-1697550"></a>

## boost::msm::front::euml::Event_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 899 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::Event_::operator ()(EVT const & evt,FSM &,SourceState &,TargetState &) const
```

AST · строки 899–902

```
901 Возвращает evt.get_attribute(Index())
```

<a id="sym-1697551"></a>

## boost::msm::front::euml::State_Attribute_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 920 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::State_Attribute_::operator ()(Event const &,FSM & fsm,STATE &)
```

AST · строки 920–923

```
922 Возвращает fsm.template get_state<StateType&>().get_attribute(Index())
```

<a id="sym-1697552"></a>

## boost::msm::front::euml::Fsm_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 949 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::Fsm_::operator ()(Event const &,FSM & fsm,STATE &)
```

AST · строки 949–952

```
951 Возвращает fsm.get_attribute(Index())
```

<a id="sym-1697553"></a>

## boost::msm::front::euml::Fsm_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 955 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::Fsm_::operator ()(EVT const &,FSM & fsm,SourceState &,TargetState &) const
```

AST · строки 955–958

```
957 Возвращает fsm.get_attribute(Index())
```

<a id="sym-1697554"></a>

## boost::msm::front::euml::True_::True_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 964 · function

```
boost::msm::front::euml::True_::True_()
```

AST · строки 964–964

```
964 Пустое тело функции.
```

<a id="sym-1697555"></a>

## boost::msm::front::euml::True_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 979 · function

```
bool boost::msm::front::euml::True_::operator ()(EVT const &,FSM &,SourceState &,TargetState &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 979–982

```
981 Возвращает true
```

<a id="sym-1697556"></a>

## boost::msm::front::euml::True_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 984 · function

```
bool boost::msm::front::euml::True_::operator ()(Event const &,FSM &,STATE &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 984–987

```
986 Возвращает true
```

<a id="sym-1697557"></a>

## boost::msm::front::euml::False_::False_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 994 · function

```
boost::msm::front::euml::False_::False_()
```

AST · строки 994–994

```
994 Пустое тело функции.
```

<a id="sym-1697558"></a>

## boost::msm::front::euml::False_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1009 · function

```
bool boost::msm::front::euml::False_::operator ()(EVT const &,FSM &,SourceState &,TargetState &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1009–1012

```
1011 Возвращает false
```

<a id="sym-1697559"></a>

## boost::msm::front::euml::False_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1014 · function

```
bool boost::msm::front::euml::False_::operator ()(Event const &,FSM &,STATE &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1014–1017

```
1016 Возвращает false
```

<a id="sym-1697560"></a>

## boost::msm::front::euml::Int_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1041 · function

```
int boost::msm::front::euml::Int_::operator ()(EVT const &,FSM &,SourceState &,TargetState &)
```

AST · строки 1041–1044

```
1043 Возвращает Val
```

<a id="sym-1697561"></a>

## boost::msm::front::euml::Int_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1046 · function

```
int boost::msm::front::euml::Int_::operator ()(Event const &,FSM &,STATE &)
```

AST · строки 1046–1049

```
1048 Возвращает Val
```

<a id="sym-1697562"></a>

## boost::msm::front::euml::Char_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1070 · function

```
char boost::msm::front::euml::Char_::operator ()(EVT const &,FSM &,SourceState &,TargetState &)
```

AST · строки 1070–1073

```
1072 Возвращает Val
```

<a id="sym-1697563"></a>

## boost::msm::front::euml::Char_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1075 · function

```
char boost::msm::front::euml::Char_::operator ()(Event const &,FSM &,STATE &)
```

AST · строки 1075–1078

```
1077 Возвращает Val
```

<a id="sym-1697564"></a>

## boost::msm::front::euml::Size_t_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1099 · function

```
size_t boost::msm::front::euml::Size_t_::operator ()(EVT const &,FSM &,SourceState &,TargetState &)
```

AST · строки 1099–1102

```
1101 Возвращает Val
```

<a id="sym-1697565"></a>

## boost::msm::front::euml::Size_t_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1104 · function

```
size_t boost::msm::front::euml::Size_t_::operator ()(Event const &,FSM &,STATE &)
```

AST · строки 1104–1107

```
1106 Возвращает Val
```

<a id="sym-1697566"></a>

## boost::msm::front::euml::String_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1130 · function

```
char const * boost::msm::front::euml::String_::operator ()(EVT const &,FSM &,SourceState &,TargetState &)
```

AST · строки 1130–1133

```
1132 Возвращает ::boost::mpl::c_str<T>::value
```

<a id="sym-1697567"></a>

## boost::msm::front::euml::String_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1135 · function

```
char const * boost::msm::front::euml::String_::operator ()(Event const &,FSM &,STATE &)
```

AST · строки 1135–1138

```
1137 Возвращает ::boost::mpl::c_str<T>::value
```

<a id="sym-1697568"></a>

## boost::msm::front::euml::Predicate_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1161 · function

```
T boost::msm::front::euml::Predicate_::operator ()(EVT const &,FSM &,SourceState &,TargetState &)
```

Возвращает результат T без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1161–1164

```
1163 Возвращает T()
```

<a id="sym-1697569"></a>

## boost::msm::front::euml::Predicate_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1166 · function

```
T boost::msm::front::euml::Predicate_::operator ()(Event const &,FSM &,STATE &)
```

Возвращает результат T без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1166–1169

```
1168 Возвращает T()
```

<a id="sym-1697570"></a>

## boost::msm::front::euml::Process_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1189 · function

```
void boost::msm::front::euml::Process_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1189–1195

```
1191 Вызывает (Param1()(evt,fsm,src,tgt)).process_event(ToProcessEvt())
1192 Вызывает (Param2()(evt,fsm,src,tgt)).process_event(ToProcessEvt())
1193 Вызывает (Param3()(evt,fsm,src,tgt)).process_event(ToProcessEvt())
1194 Вызывает (Param4()(evt,fsm,src,tgt)).process_event(ToProcessEvt())
```

<a id="sym-1697571"></a>

## boost::msm::front::euml::Process_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1197 · function

```
void boost::msm::front::euml::Process_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1197–1203

```
1199 Вызывает (Param1()(evt,fsm,state)).process_event(ToProcessEvt())
1200 Вызывает (Param2()(evt,fsm,state)).process_event(ToProcessEvt())
1201 Вызывает (Param3()(evt,fsm,state)).process_event(ToProcessEvt())
1202 Вызывает (Param4()(evt,fsm,state)).process_event(ToProcessEvt())
```

<a id="sym-1697572"></a>

## boost::msm::front::euml::Process_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1223 · function

```
void boost::msm::front::euml::Process_::operator ()(EVT const &,FSM & fsm,SourceState &,TargetState &) const
```

AST · строки 1223–1226

```
1225 Вызывает fsm.process_event(ToProcessEvt())
```

<a id="sym-1697573"></a>

## boost::msm::front::euml::Process_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1228 · function

```
void boost::msm::front::euml::Process_::operator ()(Event const &,FSM & fsm,STATE &) const
```

AST · строки 1228–1231

```
1230 Вызывает fsm.process_event(ToProcessEvt())
```

<a id="sym-1697574"></a>

## boost::msm::front::euml::Process_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1252 · function

```
void boost::msm::front::euml::Process_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1252–1255

```
1254 Вызывает (Param1()(evt,fsm,src,tgt)).process_event(ToProcessEvt())
```

<a id="sym-1697575"></a>

## boost::msm::front::euml::Process_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1257 · function

```
void boost::msm::front::euml::Process_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1257–1260

```
1259 Вызывает (Param1()(evt,fsm,state)).process_event(ToProcessEvt())
```

<a id="sym-1697576"></a>

## boost::msm::front::euml::Process_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1281 · function

```
void boost::msm::front::euml::Process_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1281–1285

```
1283 Вызывает (Param1()(evt,fsm,src,tgt)).process_event(ToProcessEvt())
1284 Вызывает (Param2()(evt,fsm,src,tgt)).process_event(ToProcessEvt())
```

<a id="sym-1697577"></a>

## boost::msm::front::euml::Process_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1287 · function

```
void boost::msm::front::euml::Process_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1287–1291

```
1289 Вызывает (Param1()(evt,fsm,state)).process_event(ToProcessEvt())
1290 Вызывает (Param2()(evt,fsm,state)).process_event(ToProcessEvt())
```

<a id="sym-1697578"></a>

## boost::msm::front::euml::Process_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1312 · function

```
void boost::msm::front::euml::Process_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1312–1317

```
1314 Вызывает (Param1()(evt,fsm,src,tgt)).process_event(ToProcessEvt())
1315 Вызывает (Param2()(evt,fsm,src,tgt)).process_event(ToProcessEvt())
1316 Вызывает (Param3()(evt,fsm,src,tgt)).process_event(ToProcessEvt())
```

<a id="sym-1697579"></a>

## boost::msm::front::euml::Process_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1319 · function

```
void boost::msm::front::euml::Process_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1319–1324

```
1321 Вызывает (Param1()(evt,fsm,state)).process_event(ToProcessEvt())
1322 Вызывает (Param2()(evt,fsm,state)).process_event(ToProcessEvt())
1323 Вызывает (Param3()(evt,fsm,state)).process_event(ToProcessEvt())
```

<a id="sym-1697580"></a>

## boost::msm::front::euml::Process_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1346 · function

```
void boost::msm::front::euml::Process_::operator ()(EVT const & evt,FSM & fsm,SourceState &,TargetState &) const
```

Передаёт управление fsm.process_event с аргументами evt. Сам вызов записан как отдельная инструкция.

AST · строки 1346–1349

```
1348 Вызывает fsm.process_event(evt)
```

<a id="sym-1697581"></a>

## boost::msm::front::euml::Process_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1351 · function

```
void boost::msm::front::euml::Process_::operator ()(Event const & evt,FSM & fsm,STATE &) const
```

Передаёт управление fsm.process_event с аргументами evt. Сам вызов записан как отдельная инструкция.

AST · строки 1351–1354

```
1353 Вызывает fsm.process_event(evt)
```

<a id="sym-1697582"></a>

## boost::msm::front::euml::Process_Helper::Process_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1360 · function

```
boost::msm::front::euml::Process_Helper::Process_Helper()
```

AST · строки 1360–1360

```
1360 Пустое тело функции.
```

<a id="sym-1697583"></a>

## boost::msm::front::euml::Reprocess_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1391 · function

```
void boost::msm::front::euml::Reprocess_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1391–1397

```
1393 Вызывает (Param1()(evt,fsm,src,tgt)).process_event(evt)
1394 Вызывает (Param2()(evt,fsm,src,tgt)).process_event(evt)
1395 Вызывает (Param3()(evt,fsm,src,tgt)).process_event(evt)
1396 Вызывает (Param4()(evt,fsm,src,tgt)).process_event(evt)
```

<a id="sym-1697584"></a>

## boost::msm::front::euml::Reprocess_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1399 · function

```
void boost::msm::front::euml::Reprocess_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1399–1405

```
1401 Вызывает (Param1()(evt,fsm,state)).process_event(evt)
1402 Вызывает (Param2()(evt,fsm,state)).process_event(evt)
1403 Вызывает (Param3()(evt,fsm,state)).process_event(evt)
1404 Вызывает (Param4()(evt,fsm,state)).process_event(evt)
```

<a id="sym-1697585"></a>

## boost::msm::front::euml::Reprocess_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1425 · function

```
void boost::msm::front::euml::Reprocess_::operator ()(EVT const & evt,FSM & fsm,SourceState &,TargetState &) const
```

Передаёт управление fsm.process_event с аргументами evt. Сам вызов записан как отдельная инструкция.

AST · строки 1425–1428

```
1427 Вызывает fsm.process_event(evt)
```

<a id="sym-1697586"></a>

## boost::msm::front::euml::Reprocess_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1430 · function

```
void boost::msm::front::euml::Reprocess_::operator ()(Event const & evt,FSM & fsm,STATE &) const
```

Передаёт управление fsm.process_event с аргументами evt. Сам вызов записан как отдельная инструкция.

AST · строки 1430–1433

```
1432 Вызывает fsm.process_event(evt)
```

<a id="sym-1697587"></a>

## boost::msm::front::euml::Reprocess_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1454 · function

```
void boost::msm::front::euml::Reprocess_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1454–1457

```
1456 Вызывает (Param1()(evt,fsm,src,tgt)).process_event(evt)
```

<a id="sym-1697588"></a>

## boost::msm::front::euml::Reprocess_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1459 · function

```
void boost::msm::front::euml::Reprocess_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1459–1462

```
1461 Вызывает (Param1()(evt,fsm,state)).process_event(evt)
```

<a id="sym-1697589"></a>

## boost::msm::front::euml::Reprocess_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1483 · function

```
void boost::msm::front::euml::Reprocess_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1483–1487

```
1485 Вызывает (Param1()(evt,fsm,src,tgt)).process_event(evt)
1486 Вызывает (Param2()(evt,fsm,src,tgt)).process_event(evt)
```

<a id="sym-1697590"></a>

## boost::msm::front::euml::Reprocess_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1489 · function

```
void boost::msm::front::euml::Reprocess_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1489–1493

```
1491 Вызывает (Param1()(evt,fsm,state)).process_event(evt)
1492 Вызывает (Param2()(evt,fsm,state)).process_event(evt)
```

<a id="sym-1697591"></a>

## boost::msm::front::euml::Reprocess_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1514 · function

```
void boost::msm::front::euml::Reprocess_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1514–1519

```
1516 Вызывает (Param1()(evt,fsm,src,tgt)).process_event(evt)
1517 Вызывает (Param2()(evt,fsm,src,tgt)).process_event(evt)
1518 Вызывает (Param3()(evt,fsm,src,tgt)).process_event(evt)
```

<a id="sym-1697592"></a>

## boost::msm::front::euml::Reprocess_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1521 · function

```
void boost::msm::front::euml::Reprocess_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1521–1526

```
1523 Вызывает (Param1()(evt,fsm,state)).process_event(evt)
1524 Вызывает (Param2()(evt,fsm,state)).process_event(evt)
1525 Вызывает (Param3()(evt,fsm,state)).process_event(evt)
```

<a id="sym-1697593"></a>

## boost::msm::front::euml::Reprocess_Helper::Reprocess_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1531 · function

```
boost::msm::front::euml::Reprocess_Helper::Reprocess_Helper()
```

AST · строки 1531–1531

```
1531 Пустое тело функции.
```

<a id="sym-1697594"></a>

## boost::msm::front::euml::Process2_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1562 · function

```
void boost::msm::front::euml::Process2_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1562–1567

```
1564 Вызывает (Param1()(evt,fsm,src,tgt)).process_event(ToProcessEvt(Value()(evt,fsm,src,tgt)))
1565 Вызывает (Param2()(evt,fsm,src,tgt)).process_event(ToProcessEvt(Value()(evt,fsm,src,tgt)))
1566 Вызывает (Param3()(evt,fsm,src,tgt)).process_event(ToProcessEvt(Value()(evt,fsm,src,tgt)))
```

<a id="sym-1697595"></a>

## boost::msm::front::euml::Process2_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1569 · function

```
void boost::msm::front::euml::Process2_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1569–1574

```
1571 Вызывает (Param1()(evt,fsm,state)).process_event(ToProcessEvt(Value()(evt,fsm,state)))
1572 Вызывает (Param2()(evt,fsm,state)).process_event(ToProcessEvt(Value()(evt,fsm,state)))
1573 Вызывает (Param3()(evt,fsm,state)).process_event(ToProcessEvt(Value()(evt,fsm,state)))
```

<a id="sym-1697596"></a>

## boost::msm::front::euml::Process2_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1595 · function

```
void boost::msm::front::euml::Process2_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1595–1598

```
1597 Вызывает fsm.process_event(ToProcessEvt(Value()(evt,fsm,src,tgt)))
```

<a id="sym-1697597"></a>

## boost::msm::front::euml::Process2_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1600 · function

```
void boost::msm::front::euml::Process2_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1600–1603

```
1602 Вызывает fsm.process_event(ToProcessEvt(Value()(evt,fsm,state)))
```

<a id="sym-1697598"></a>

## boost::msm::front::euml::Process2_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1624 · function

```
void boost::msm::front::euml::Process2_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1624–1627

```
1626 Вызывает (Param1()(evt,fsm,src,tgt)).process_event(ToProcessEvt(Value()(evt,fsm,src,tgt)))
```

<a id="sym-1697599"></a>

## boost::msm::front::euml::Process2_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1629 · function

```
void boost::msm::front::euml::Process2_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1629–1632

```
1631 Вызывает (Param1()(evt,fsm,state)).process_event(ToProcessEvt(Value()(evt,fsm,state)))
```

<a id="sym-1697600"></a>

## boost::msm::front::euml::Process2_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1653 · function

```
void boost::msm::front::euml::Process2_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1653–1657

```
1655 Вызывает (Param1()(evt,fsm,src,tgt)).process_event(ToProcessEvt(Value()(evt,fsm,src,tgt)))
1656 Вызывает (Param2()(evt,fsm,src,tgt)).process_event(ToProcessEvt(Value()(evt,fsm,src,tgt)))
```

<a id="sym-1697601"></a>

## boost::msm::front::euml::Process2_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1659 · function

```
void boost::msm::front::euml::Process2_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1659–1663

```
1661 Вызывает (Param1()(evt,fsm,state)).process_event(ToProcessEvt(Value()(evt,fsm,state)))
1662 Вызывает (Param2()(evt,fsm,state)).process_event(ToProcessEvt(Value()(evt,fsm,state)))
```

<a id="sym-1697602"></a>

## boost::msm::front::euml::Process2_Helper::Process2_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1669 · function

```
boost::msm::front::euml::Process2_Helper::Process2_Helper()
```

AST · строки 1669–1669

```
1669 Пустое тело функции.
```

<a id="sym-1697603"></a>

## boost::msm::front::euml::Get_Flag_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1705 · function

```
bool boost::msm::front::euml::Get_Flag_::operator ()(EVT const &,FSM & fsm,SourceState &,TargetState &) const
```

AST · строки 1705–1708

```
1707 Возвращает fsm.template is_flag_active<Flag>()
```

<a id="sym-1697604"></a>

## boost::msm::front::euml::Get_Flag_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1710 · function

```
bool boost::msm::front::euml::Get_Flag_::operator ()(Event const &,FSM & fsm,STATE &) const
```

AST · строки 1710–1713

```
1712 Возвращает fsm.template is_flag_active<Flag>()
```

<a id="sym-1697605"></a>

## boost::msm::front::euml::Get_Flag_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1737 · function

```
bool boost::msm::front::euml::Get_Flag_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1737–1740

```
1739 Возвращает (Param1()(evt,fsm,src,tgt)).template is_flag_active<Flag>()
```

<a id="sym-1697606"></a>

## boost::msm::front::euml::Get_Flag_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1742 · function

```
bool boost::msm::front::euml::Get_Flag_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1742–1745

```
1744 Возвращает (Param1()(evt,fsm,state)).template is_flag_active<Flag>()
```

<a id="sym-1697607"></a>

## boost::msm::front::euml::Get_Flag_Helper::Get_Flag_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1750 · function

```
boost::msm::front::euml::Get_Flag_Helper::Get_Flag_Helper()
```

AST · строки 1750–1750

```
1750 Пустое тело функции.
```

<a id="sym-1697608"></a>

## boost::msm::front::euml::DeferEvent_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1770 · function

```
void boost::msm::front::euml::DeferEvent_::operator ()(EVT const & evt,FSM & fsm,SourceState &,TargetState &) const
```

Передаёт управление fsm.defer_event с аргументами evt. Сам вызов записан как отдельная инструкция.

AST · строки 1770–1773

```
1772 Вызывает fsm.defer_event(evt)
```

<a id="sym-1697609"></a>

## boost::msm::front::euml::Defer_Helper::Defer_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1777 · function

```
boost::msm::front::euml::Defer_Helper::Defer_Helper()
```

AST · строки 1777–1777

```
1777 Пустое тело функции.
```

<a id="sym-1697610"></a>

## boost::msm::front::euml::Explicit_Helper::Explicit_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1794 · function

```
boost::msm::front::euml::Explicit_Helper::Explicit_Helper()
```

AST · строки 1794–1794

```
1794 Пустое тело функции.
```

<a id="sym-1697611"></a>

## boost::msm::front::euml::Entry_Pt_Helper::Entry_Pt_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1811 · function

```
boost::msm::front::euml::Entry_Pt_Helper::Entry_Pt_Helper()
```

AST · строки 1811–1811

```
1811 Пустое тело функции.
```

<a id="sym-1697612"></a>

## boost::msm::front::euml::Exit_Pt_Helper::Exit_Pt_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 1828 · function

```
boost::msm::front::euml::Exit_Pt_Helper::Exit_Pt_Helper()
```

AST · строки 1828–1828

```
1828 Пустое тело функции.
```

<a id="sym-1697613"></a>

## boost::msm::front::euml::kleene_::kleene_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 2486 · function

```
boost::msm::front::euml::kleene_::kleene_()
```

AST · строки 2486–2486

```
2486 Инициализирует — : boost::any()
2486 Пустое тело функции.
```

<a id="sym-1697614"></a>

## boost::msm::front::euml::kleene_::kleene_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/common.hpp, строка 2488 · function

```
boost::msm::front::euml::kleene_::kleene_(const ValueType & v)
```

AST · строки 2488–2488

```
2488 Инициализирует — : boost::any(v)
2488 Пустое тело функции.
```

<a id="sym-1697615"></a>

## boost::msm::front::euml::Front_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 54 · function

```
boost::msm::front::euml::Front_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 54–57

```
56 Возвращает (T()(evt,fsm,src,tgt)).front()
```

<a id="sym-1697616"></a>

## boost::msm::front::euml::Front_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 63 · function

```
boost::msm::front::euml::Front_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 63–66

```
65 Возвращает (T()(evt,fsm,state)).front()
```

<a id="sym-1697617"></a>

## boost::msm::front::euml::Front_Helper::Front_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 72 · function

```
boost::msm::front::euml::Front_Helper::Front_Helper()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1697618"></a>

## boost::msm::front::euml::Back_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 109 · function

```
boost::msm::front::euml::Back_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 109–112

```
111 Возвращает (T()(evt,fsm,src,tgt)).back()
```

<a id="sym-1697619"></a>

## boost::msm::front::euml::Back_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 118 · function

```
boost::msm::front::euml::Back_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 118–121

```
120 Возвращает (T()(evt,fsm,state)).back()
```

<a id="sym-1697620"></a>

## boost::msm::front::euml::Back_Helper::Back_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 127 · function

```
boost::msm::front::euml::Back_Helper::Back_Helper()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1697621"></a>

## boost::msm::front::euml::Begin_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 164 · function

```
boost::msm::front::euml::Begin_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 164–167

```
166 Возвращает (T()(evt,fsm,src,tgt)).begin()
```

<a id="sym-1697622"></a>

## boost::msm::front::euml::Begin_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 173 · function

```
boost::msm::front::euml::Begin_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 173–176

```
175 Возвращает (T()(evt,fsm,state)).begin()
```

<a id="sym-1697623"></a>

## boost::msm::front::euml::Begin_Helper::Begin_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 182 · function

```
boost::msm::front::euml::Begin_Helper::Begin_Helper()
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1697624"></a>

## boost::msm::front::euml::End_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 219 · function

```
boost::msm::front::euml::End_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 219–222

```
221 Возвращает (T()(evt,fsm,src,tgt)).end()
```

<a id="sym-1697625"></a>

## boost::msm::front::euml::End_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 228 · function

```
boost::msm::front::euml::End_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 228–231

```
230 Возвращает (T()(evt,fsm,state)).end()
```

<a id="sym-1697626"></a>

## boost::msm::front::euml::End_Helper::End_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 236 · function

```
boost::msm::front::euml::End_Helper::End_Helper()
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-1697627"></a>

## boost::msm::front::euml::RBegin_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 273 · function

```
boost::msm::front::euml::RBegin_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 273–276

```
275 Возвращает (T()(evt,fsm,src,tgt)).rbegin()
```

<a id="sym-1697628"></a>

## boost::msm::front::euml::RBegin_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 282 · function

```
boost::msm::front::euml::RBegin_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 282–285

```
284 Возвращает (T()(evt,fsm,state)).rbegin()
```

<a id="sym-1697629"></a>

## boost::msm::front::euml::RBegin_Helper::RBegin_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 291 · function

```
boost::msm::front::euml::RBegin_Helper::RBegin_Helper()
```

AST · строки 291–291

```
291 Пустое тело функции.
```

<a id="sym-1697630"></a>

## boost::msm::front::euml::REnd_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 328 · function

```
boost::msm::front::euml::REnd_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 328–331

```
330 Возвращает (T()(evt,fsm,src,tgt)).rend()
```

<a id="sym-1697631"></a>

## boost::msm::front::euml::REnd_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 337 · function

```
boost::msm::front::euml::REnd_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 337–340

```
339 Возвращает (T()(evt,fsm,state)).rend()
```

<a id="sym-1697632"></a>

## boost::msm::front::euml::REnd_Helper::REnd_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 345 · function

```
boost::msm::front::euml::REnd_Helper::REnd_Helper()
```

AST · строки 345–345

```
345 Пустое тело функции.
```

<a id="sym-1697633"></a>

## boost::msm::front::euml::Push_Back_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 374 · function

```
void boost::msm::front::euml::Push_Back_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 374–377

```
376 Вызывает (Container()(evt,fsm,src,tgt)).push_back(Element()(evt,fsm,src,tgt))
```

<a id="sym-1697634"></a>

## boost::msm::front::euml::Push_Back_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 379 · function

```
void boost::msm::front::euml::Push_Back_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 379–382

```
381 Вызывает (Container()(evt,fsm,state)).push_back(Element()(evt,fsm,state))
```

<a id="sym-1697635"></a>

## boost::msm::front::euml::Push_Back_Helper::Push_Back_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 387 · function

```
boost::msm::front::euml::Push_Back_Helper::Push_Back_Helper()
```

AST · строки 387–387

```
387 Пустое тело функции.
```

<a id="sym-1697636"></a>

## boost::msm::front::euml::Pop_Back_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 416 · function

```
void boost::msm::front::euml::Pop_Back_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 416–419

```
418 Вызывает (Container()(evt,fsm,src,tgt)).pop_back()
```

<a id="sym-1697637"></a>

## boost::msm::front::euml::Pop_Back_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 421 · function

```
void boost::msm::front::euml::Pop_Back_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 421–424

```
423 Вызывает (Container()(evt,fsm,state)).pop_back()
```

<a id="sym-1697638"></a>

## boost::msm::front::euml::Pop_Back_Helper::Pop_Back_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 429 · function

```
boost::msm::front::euml::Pop_Back_Helper::Pop_Back_Helper()
```

AST · строки 429–429

```
429 Пустое тело функции.
```

<a id="sym-1697639"></a>

## boost::msm::front::euml::Push_Front_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 458 · function

```
void boost::msm::front::euml::Push_Front_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 458–461

```
460 Вызывает (Container()(evt,fsm,src,tgt)).push_front(Element()(evt,fsm,src,tgt))
```

<a id="sym-1697640"></a>

## boost::msm::front::euml::Push_Front_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 463 · function

```
void boost::msm::front::euml::Push_Front_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 463–466

```
465 Вызывает (Container()(evt,fsm,state)).push_front(Element()(evt,fsm,state))
```

<a id="sym-1697641"></a>

## boost::msm::front::euml::Push_Front_Helper::Push_Front_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 471 · function

```
boost::msm::front::euml::Push_Front_Helper::Push_Front_Helper()
```

AST · строки 471–471

```
471 Пустое тело функции.
```

<a id="sym-1697642"></a>

## boost::msm::front::euml::Pop_Front_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 500 · function

```
void boost::msm::front::euml::Pop_Front_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 500–503

```
502 Вызывает (Container()(evt,fsm,src,tgt)).pop_front()
```

<a id="sym-1697643"></a>

## boost::msm::front::euml::Pop_Front_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 505 · function

```
void boost::msm::front::euml::Pop_Front_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 505–508

```
507 Вызывает (Container()(evt,fsm,state)).pop_front()
```

<a id="sym-1697644"></a>

## boost::msm::front::euml::Pop_Front_Helper::Pop_Front_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 513 · function

```
boost::msm::front::euml::Pop_Front_Helper::Pop_Front_Helper()
```

AST · строки 513–513

```
513 Пустое тело функции.
```

<a id="sym-1697645"></a>

## boost::msm::front::euml::Clear_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 542 · function

```
void boost::msm::front::euml::Clear_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 542–545

```
544 Вызывает (Container()(evt,fsm,src,tgt)).clear()
```

<a id="sym-1697646"></a>

## boost::msm::front::euml::Clear_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 547 · function

```
void boost::msm::front::euml::Clear_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 547–550

```
549 Вызывает (Container()(evt,fsm,state)).clear()
```

<a id="sym-1697647"></a>

## boost::msm::front::euml::Clear_Helper::Clear_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 555 · function

```
boost::msm::front::euml::Clear_Helper::Clear_Helper()
```

AST · строки 555–555

```
555 Пустое тело функции.
```

<a id="sym-1697648"></a>

## boost::msm::front::euml::ListReverse_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 584 · function

```
void boost::msm::front::euml::ListReverse_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 584–587

```
586 Вызывает (Container()(evt,fsm,src,tgt)).reverse()
```

<a id="sym-1697649"></a>

## boost::msm::front::euml::ListReverse_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 589 · function

```
void boost::msm::front::euml::ListReverse_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 589–592

```
591 Вызывает (Container()(evt,fsm,state)).reverse()
```

<a id="sym-1697650"></a>

## boost::msm::front::euml::ListReverse_Helper::ListReverse_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 597 · function

```
boost::msm::front::euml::ListReverse_Helper::ListReverse_Helper()
```

AST · строки 597–597

```
597 Пустое тело функции.
```

<a id="sym-1697651"></a>

## boost::msm::front::euml::ListUnique_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 626 · function

```
void boost::msm::front::euml::ListUnique_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 626–629

```
628 Вызывает (Container()(evt,fsm,src,tgt)).unique()
```

<a id="sym-1697652"></a>

## boost::msm::front::euml::ListUnique_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 631 · function

```
void boost::msm::front::euml::ListUnique_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 631–634

```
633 Вызывает (Container()(evt,fsm,state)).unique()
```

<a id="sym-1697653"></a>

## boost::msm::front::euml::ListUnique_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 654 · function

```
void boost::msm::front::euml::ListUnique_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 654–657

```
656 Вызывает (Container()(evt,fsm,src,tgt)).unique(Predicate()(evt,fsm,src,tgt))
```

<a id="sym-1697654"></a>

## boost::msm::front::euml::ListUnique_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 659 · function

```
void boost::msm::front::euml::ListUnique_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 659–662

```
661 Вызывает (Container()(evt,fsm,state)).unique(Predicate()(evt,fsm,state))
```

<a id="sym-1697655"></a>

## boost::msm::front::euml::ListUnique_Helper::ListUnique_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 667 · function

```
boost::msm::front::euml::ListUnique_Helper::ListUnique_Helper()
```

AST · строки 667–667

```
667 Пустое тело функции.
```

<a id="sym-1697656"></a>

## boost::msm::front::euml::ListSort_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 696 · function

```
void boost::msm::front::euml::ListSort_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 696–699

```
698 Вызывает (Container()(evt,fsm,src,tgt)).sort()
```

<a id="sym-1697657"></a>

## boost::msm::front::euml::ListSort_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 701 · function

```
void boost::msm::front::euml::ListSort_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 701–704

```
703 Вызывает (Container()(evt,fsm,state)).sort()
```

<a id="sym-1697658"></a>

## boost::msm::front::euml::ListSort_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 724 · function

```
void boost::msm::front::euml::ListSort_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 724–727

```
726 Вызывает (Container()(evt,fsm,src,tgt)).sort(Predicate()(evt,fsm,src,tgt))
```

<a id="sym-1697659"></a>

## boost::msm::front::euml::ListSort_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 729 · function

```
void boost::msm::front::euml::ListSort_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 729–732

```
731 Вызывает (Container()(evt,fsm,state)).sort(Predicate()(evt,fsm,state))
```

<a id="sym-1697660"></a>

## boost::msm::front::euml::ListSort_Helper::ListSort_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 737 · function

```
boost::msm::front::euml::ListSort_Helper::ListSort_Helper()
```

AST · строки 737–737

```
737 Пустое тело функции.
```

<a id="sym-1697661"></a>

## boost::msm::front::euml::Capacity_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 774 · function

```
boost::msm::front::euml::Capacity_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 774–777

```
776 Возвращает (Container()(evt,fsm,src,tgt)).capacity()
```

<a id="sym-1697662"></a>

## boost::msm::front::euml::Capacity_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 783 · function

```
boost::msm::front::euml::Capacity_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 783–786

```
785 Возвращает (Container()(evt,fsm,state)).capacity()
```

<a id="sym-1697663"></a>

## boost::msm::front::euml::Capacity_Helper::Capacity_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 791 · function

```
boost::msm::front::euml::Capacity_Helper::Capacity_Helper()
```

AST · строки 791–791

```
791 Пустое тело функции.
```

<a id="sym-1697664"></a>

## boost::msm::front::euml::Size_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 828 · function

```
boost::msm::front::euml::Size_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 828–831

```
830 Возвращает (Container()(evt,fsm,src,tgt)).size()
```

<a id="sym-1697665"></a>

## boost::msm::front::euml::Size_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 837 · function

```
boost::msm::front::euml::Size_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 837–840

```
839 Возвращает (Container()(evt,fsm,state)).size()
```

<a id="sym-1697666"></a>

## boost::msm::front::euml::Size_Helper::Size_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 845 · function

```
boost::msm::front::euml::Size_Helper::Size_Helper()
```

AST · строки 845–845

```
845 Пустое тело функции.
```

<a id="sym-1697667"></a>

## boost::msm::front::euml::Max_Size_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 882 · function

```
boost::msm::front::euml::Max_Size_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 882–885

```
884 Возвращает (Container()(evt,fsm,src,tgt)).max_size()
```

<a id="sym-1697668"></a>

## boost::msm::front::euml::Max_Size_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 891 · function

```
boost::msm::front::euml::Max_Size_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 891–894

```
893 Возвращает (Container()(evt,fsm,state)).max_size()
```

<a id="sym-1697669"></a>

## boost::msm::front::euml::Max_Size_Helper::Max_Size_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 899 · function

```
boost::msm::front::euml::Max_Size_Helper::Max_Size_Helper()
```

AST · строки 899–899

```
899 Пустое тело функции.
```

<a id="sym-1697670"></a>

## boost::msm::front::euml::Reserve_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 928 · function

```
void boost::msm::front::euml::Reserve_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 928–931

```
930 Вызывает (Container()(evt,fsm,src,tgt)).reserve(Value()(evt,fsm,src,tgt))
```

<a id="sym-1697671"></a>

## boost::msm::front::euml::Reserve_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 933 · function

```
void boost::msm::front::euml::Reserve_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 933–936

```
935 Вызывает (Container()(evt,fsm,state)).reserve(Value()(evt,fsm,state))
```

<a id="sym-1697672"></a>

## boost::msm::front::euml::Reserve_Helper::Reserve_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 941 · function

```
boost::msm::front::euml::Reserve_Helper::Reserve_Helper()
```

AST · строки 941–941

```
941 Пустое тело функции.
```

<a id="sym-1697673"></a>

## boost::msm::front::euml::Resize_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 970 · function

```
void boost::msm::front::euml::Resize_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 970–973

```
972 Вызывает (Container()(evt,fsm,src,tgt)).resize(Num()(evt,fsm,src,tgt))
```

<a id="sym-1697674"></a>

## boost::msm::front::euml::Resize_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 975 · function

```
void boost::msm::front::euml::Resize_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 975–978

```
977 Вызывает (Container()(evt,fsm,state)).resize(Num()(evt,fsm,state))
```

<a id="sym-1697675"></a>

## boost::msm::front::euml::Resize_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 997 · function

```
void boost::msm::front::euml::Resize_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 997–1000

```
999 Вызывает (Container()(evt,fsm,src,tgt)).resize(Num()(evt,fsm,src,tgt),Value()(evt,fsm,src,tgt))
```

<a id="sym-1697676"></a>

## boost::msm::front::euml::Resize_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1002 · function

```
void boost::msm::front::euml::Resize_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1002–1005

```
1004 Вызывает (Container()(evt,fsm,state)).resize(Num()(evt,fsm,state),Value()(evt,fsm,state))
```

<a id="sym-1697677"></a>

## boost::msm::front::euml::Resize_Helper::Resize_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1010 · function

```
boost::msm::front::euml::Resize_Helper::Resize_Helper()
```

AST · строки 1010–1010

```
1010 Пустое тело функции.
```

<a id="sym-1697678"></a>

## boost::msm::front::euml::Insert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1040 · function

```
void boost::msm::front::euml::Insert_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1040–1044

```
1042 Вызывает (Container()(evt,fsm,src,tgt)).insert(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt), Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697679"></a>

## boost::msm::front::euml::Insert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1046 · function

```
void boost::msm::front::euml::Insert_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1046–1050

```
1048 Вызывает (Container()(evt,fsm,state)).insert(Param1()(evt,fsm,state),Param2()(evt,fsm,state), Param3()(evt,fsm,state))
```

<a id="sym-1697680"></a>

## boost::msm::front::euml::Insert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1089 · function

```
boost::msm::front::euml::Insert_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1089–1092

```
1091 Возвращает (Container()(evt,fsm,src,tgt)).insert(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697681"></a>

## boost::msm::front::euml::Insert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1106 · function

```
boost::msm::front::euml::Insert_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1106–1109

```
1108 Вызывает (Container()(evt,fsm,src,tgt)).insert(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697682"></a>

## boost::msm::front::euml::Insert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1125 · function

```
boost::msm::front::euml::Insert_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1125–1128

```
1127 Возвращает (Container()(evt,fsm,state)).insert(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697683"></a>

## boost::msm::front::euml::Insert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1142 · function

```
boost::msm::front::euml::Insert_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1142–1145

```
1144 Вызывает (Container()(evt,fsm,state)).insert(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697684"></a>

## boost::msm::front::euml::Insert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1176 · function

```
boost::msm::front::euml::Insert_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1176–1179

```
1178 Возвращает (Container()(evt,fsm,src,tgt)).insert(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697685"></a>

## boost::msm::front::euml::Insert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1185 · function

```
boost::msm::front::euml::Insert_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1185–1188

```
1187 Возвращает (Container()(evt,fsm,state)).insert(Param1()(evt,fsm,state))
```

<a id="sym-1697686"></a>

## boost::msm::front::euml::Insert_Helper::Insert_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1193 · function

```
boost::msm::front::euml::Insert_Helper::Insert_Helper()
```

AST · строки 1193–1193

```
1193 Пустое тело функции.
```

<a id="sym-1697687"></a>

## boost::msm::front::euml::Swap_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1222 · function

```
void boost::msm::front::euml::Swap_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1222–1225

```
1224 Вызывает (Container1()(evt,fsm,src,tgt)).swap(Container2()(evt,fsm,src,tgt))
```

<a id="sym-1697688"></a>

## boost::msm::front::euml::Swap_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1227 · function

```
void boost::msm::front::euml::Swap_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1227–1230

```
1229 Вызывает (Container1()(evt,fsm,state)).swap(Container2()(evt,fsm,state))
```

<a id="sym-1697689"></a>

## boost::msm::front::euml::Swap_Helper::Swap_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1235 · function

```
boost::msm::front::euml::Swap_Helper::Swap_Helper()
```

AST · строки 1235–1235

```
1235 Пустое тело функции.
```

<a id="sym-1697690"></a>

## boost::msm::front::euml::Erase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1268 · function

```
boost::msm::front::euml::Erase_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1268–1271

```
1270 Возвращает (Container()(evt,fsm,src,tgt)).erase(Iterator1()(evt,fsm,src,tgt))
```

<a id="sym-1697691"></a>

## boost::msm::front::euml::Erase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1277 · function

```
boost::msm::front::euml::Erase_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1277–1280

```
1279 Возвращает (Container()(evt,fsm,state)).erase(Iterator1()(evt,fsm,state))
```

<a id="sym-1697692"></a>

## boost::msm::front::euml::Erase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1304 · function

```
boost::msm::front::euml::Erase_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1304–1307

```
1306 Возвращает (Container()(evt,fsm,src,tgt)).erase(Iterator1()(evt,fsm,src,tgt),Iterator2()(evt,fsm,src,tgt))
```

<a id="sym-1697693"></a>

## boost::msm::front::euml::Erase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1313 · function

```
boost::msm::front::euml::Erase_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1313–1316

```
1315 Возвращает (Container()(evt,fsm,state)).erase(Iterator1()(evt,fsm,state),Iterator2()(evt,fsm,state))
```

<a id="sym-1697694"></a>

## boost::msm::front::euml::Erase_Helper::Erase_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1321 · function

```
boost::msm::front::euml::Erase_Helper::Erase_Helper()
```

AST · строки 1321–1321

```
1321 Пустое тело функции.
```

<a id="sym-1697695"></a>

## boost::msm::front::euml::Empty_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1350 · function

```
bool boost::msm::front::euml::Empty_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1350–1353

```
1352 Возвращает (Container()(evt,fsm,src,tgt)).empty()
```

<a id="sym-1697696"></a>

## boost::msm::front::euml::Empty_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1355 · function

```
bool boost::msm::front::euml::Empty_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1355–1358

```
1357 Возвращает (Container()(evt,fsm,state)).empty()
```

<a id="sym-1697697"></a>

## boost::msm::front::euml::Empty_Helper::Empty_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1363 · function

```
boost::msm::front::euml::Empty_Helper::Empty_Helper()
```

AST · строки 1363–1363

```
1363 Пустое тело функции.
```

<a id="sym-1697698"></a>

## boost::msm::front::euml::ListRemove_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1392 · function

```
void boost::msm::front::euml::ListRemove_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1392–1395

```
1394 Вызывает (Container()(evt,fsm,src,tgt)).remove(Element()(evt,fsm,src,tgt))
```

<a id="sym-1697699"></a>

## boost::msm::front::euml::ListRemove_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1397 · function

```
void boost::msm::front::euml::ListRemove_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1397–1400

```
1399 Вызывает (Container()(evt,fsm,state)).remove(Element()(evt,fsm,state))
```

<a id="sym-1697700"></a>

## boost::msm::front::euml::ListRemove_Helper::ListRemove_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1405 · function

```
boost::msm::front::euml::ListRemove_Helper::ListRemove_Helper()
```

AST · строки 1405–1405

```
1405 Пустое тело функции.
```

<a id="sym-1697701"></a>

## boost::msm::front::euml::ListRemove_If_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1434 · function

```
void boost::msm::front::euml::ListRemove_If_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1434–1437

```
1436 Вызывает (Container()(evt,fsm,src,tgt)).remove_if(Element()(evt,fsm,src,tgt))
```

<a id="sym-1697702"></a>

## boost::msm::front::euml::ListRemove_If_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1439 · function

```
void boost::msm::front::euml::ListRemove_If_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1439–1442

```
1441 Вызывает (Container()(evt,fsm,state)).remove_if(Element()(evt,fsm,state))
```

<a id="sym-1697703"></a>

## boost::msm::front::euml::ListRemove_If_Helper::ListRemove_If_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1447 · function

```
boost::msm::front::euml::ListRemove_If_Helper::ListRemove_If_Helper()
```

AST · строки 1447–1447

```
1447 Пустое тело функции.
```

<a id="sym-1697704"></a>

## boost::msm::front::euml::ListMerge_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1476 · function

```
void boost::msm::front::euml::ListMerge_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1476–1479

```
1478 Вызывает (Container()(evt,fsm,src,tgt)).merge(ToMerge()(evt,fsm,src,tgt))
```

<a id="sym-1697705"></a>

## boost::msm::front::euml::ListMerge_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1481 · function

```
void boost::msm::front::euml::ListMerge_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1481–1484

```
1483 Вызывает (Container()(evt,fsm,state)).merge(ToMerge()(evt,fsm,state))
```

<a id="sym-1697706"></a>

## boost::msm::front::euml::ListMerge_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1504 · function

```
void boost::msm::front::euml::ListMerge_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1504–1507

```
1506 Вызывает (Container()(evt,fsm,src,tgt)).merge(ToMerge()(evt,fsm,src,tgt),Predicate()(evt,fsm,src,tgt))
```

<a id="sym-1697707"></a>

## boost::msm::front::euml::ListMerge_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1509 · function

```
void boost::msm::front::euml::ListMerge_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1509–1512

```
1511 Вызывает (Container()(evt,fsm,state)).merge(ToMerge()(evt,fsm,state),Predicate()(evt,fsm,state))
```

<a id="sym-1697708"></a>

## boost::msm::front::euml::ListMerge_Helper::ListMerge_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1517 · function

```
boost::msm::front::euml::ListMerge_Helper::ListMerge_Helper()
```

AST · строки 1517–1517

```
1517 Пустое тело функции.
```

<a id="sym-1697709"></a>

## boost::msm::front::euml::Splice_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1550 · function

```
boost::msm::front::euml::Splice_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1550–1553

```
1552 Возвращает (Container()(evt,fsm,src,tgt)).splice(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697710"></a>

## boost::msm::front::euml::Splice_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1559 · function

```
boost::msm::front::euml::Splice_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1559–1562

```
1561 Возвращает (Container()(evt,fsm,state)).splice(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697711"></a>

## boost::msm::front::euml::Splice_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1585 · function

```
void boost::msm::front::euml::Splice_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1585–1589

```
1587 Вызывает (Container()(evt,fsm,src,tgt)).splice(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt), Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697712"></a>

## boost::msm::front::euml::Splice_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1591 · function

```
void boost::msm::front::euml::Splice_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1591–1595

```
1593 Вызывает (Container()(evt,fsm,state)).splice(Param1()(evt,fsm,state),Param2()(evt,fsm,state), Param3()(evt,fsm,state))
```

<a id="sym-1697713"></a>

## boost::msm::front::euml::Splice_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1615 · function

```
void boost::msm::front::euml::Splice_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1615–1619

```
1617 Вызывает (Container()(evt,fsm,src,tgt)).splice(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt), Param3()(evt,fsm,src,tgt),Param4()(evt,fsm,src,tgt))
```

<a id="sym-1697714"></a>

## boost::msm::front::euml::Splice_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1621 · function

```
void boost::msm::front::euml::Splice_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1621–1625

```
1623 Вызывает (Container()(evt,fsm,state)).splice(Param1()(evt,fsm,state),Param2()(evt,fsm,state), Param3()(evt,fsm,state),Param4()(evt,fsm,state))
```

<a id="sym-1697715"></a>

## boost::msm::front::euml::Splice_Helper::Splice_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1630 · function

```
boost::msm::front::euml::Splice_Helper::Splice_Helper()
```

AST · строки 1630–1630

```
1630 Пустое тело функции.
```

<a id="sym-1697716"></a>

## boost::msm::front::euml::StringFind_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1666 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFind_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1666–1670

```
1668 Возвращает (Container()(evt,fsm,src,tgt)). find(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt),Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697717"></a>

## boost::msm::front::euml::StringFind_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1673 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFind_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1673–1677

```
1675 Возвращает (Container()(evt,fsm,state)). find(Param1()(evt,fsm,state),Param2()(evt,fsm,state),Param3()(evt,fsm,state))
```

<a id="sym-1697718"></a>

## boost::msm::front::euml::StringFind_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1701 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFind_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1701–1704

```
1703 Возвращает (Container()(evt,fsm,src,tgt)).find(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697719"></a>

## boost::msm::front::euml::StringFind_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1707 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFind_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1707–1710

```
1709 Возвращает (Container()(evt,fsm,state)).find(Param1()(evt,fsm,state))
```

<a id="sym-1697720"></a>

## boost::msm::front::euml::StringFind_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1733 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFind_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1733–1736

```
1735 Возвращает (Container()(evt,fsm,src,tgt)).find(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697721"></a>

## boost::msm::front::euml::StringFind_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1739 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFind_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1739–1742

```
1741 Возвращает (Container()(evt,fsm,state)).find(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697722"></a>

## boost::msm::front::euml::StringFind_Helper::StringFind_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1748 · function

```
boost::msm::front::euml::StringFind_Helper::StringFind_Helper()
```

AST · строки 1748–1748

```
1748 Пустое тело функции.
```

<a id="sym-1697723"></a>

## boost::msm::front::euml::StringRFind_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1792 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringRFind_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1792–1795

```
1794 Возвращает (Container()(evt,fsm,src,tgt)).rfind(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697724"></a>

## boost::msm::front::euml::StringRFind_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1798 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringRFind_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1798–1801

```
1800 Возвращает (Container()(evt,fsm,state)).rfind(Param1()(evt,fsm,state))
```

<a id="sym-1697725"></a>

## boost::msm::front::euml::StringRFind_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1834 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringRFind_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1834–1837

```
1836 Возвращает (Container()(evt,fsm,src,tgt)).rfind(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697726"></a>

## boost::msm::front::euml::StringRFind_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1840 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringRFind_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1840–1843

```
1842 Возвращает (Container()(evt,fsm,state)).rfind(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697727"></a>

## boost::msm::front::euml::StringRFind_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1871 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringRFind_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1871–1875

```
1873 Возвращает (Container()(evt,fsm,src,tgt)). rfind(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt),Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697728"></a>

## boost::msm::front::euml::StringRFind_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1878 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringRFind_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1878–1882

```
1880 Возвращает (Container()(evt,fsm,state)). rfind(Param1()(evt,fsm,state),Param2()(evt,fsm,state),Param3()(evt,fsm,state))
```

<a id="sym-1697729"></a>

## boost::msm::front::euml::StringRFind_Helper::StringRFind_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1888 · function

```
boost::msm::front::euml::StringRFind_Helper::StringRFind_Helper()
```

AST · строки 1888–1888

```
1888 Пустое тело функции.
```

<a id="sym-1697730"></a>

## boost::msm::front::euml::StringFindFirstOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1920 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFindFirstOf_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1920–1924

```
1922 Возвращает (Container()(evt,fsm,src,tgt)). find_first_of(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt),Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697731"></a>

## boost::msm::front::euml::StringFindFirstOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1927 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFindFirstOf_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1927–1931

```
1929 Возвращает (Container()(evt,fsm,state)). find_first_of(Param1()(evt,fsm,state),Param2()(evt,fsm,state),Param3()(evt,fsm,state))
```

<a id="sym-1697732"></a>

## boost::msm::front::euml::StringFindFirstOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1953 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFindFirstOf_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1953–1956

```
1955 Возвращает (Container()(evt,fsm,src,tgt)).find_first_of(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697733"></a>

## boost::msm::front::euml::StringFindFirstOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1959 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFindFirstOf_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1959–1962

```
1961 Возвращает (Container()(evt,fsm,state)).find_first_of(Param1()(evt,fsm,state))
```

<a id="sym-1697734"></a>

## boost::msm::front::euml::StringFindFirstOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1985 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFindFirstOf_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1985–1988

```
1987 Возвращает (Container()(evt,fsm,src,tgt)).find_first_of(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697735"></a>

## boost::msm::front::euml::StringFindFirstOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 1991 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFindFirstOf_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1991–1994

```
1993 Возвращает (Container()(evt,fsm,state)).find_first_of(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697736"></a>

## boost::msm::front::euml::StringFindFirstOf_Helper::StringFindFirstOf_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2001 · function

```
boost::msm::front::euml::StringFindFirstOf_Helper::StringFindFirstOf_Helper()
```

AST · строки 2001–2001

```
2001 Пустое тело функции.
```

<a id="sym-1697737"></a>

## boost::msm::front::euml::StringFindFirstNotOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2045 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFindFirstNotOf_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2045–2048

```
2047 Возвращает (Container()(evt,fsm,src,tgt)).find_first_not_of(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697738"></a>

## boost::msm::front::euml::StringFindFirstNotOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2051 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFindFirstNotOf_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2051–2054

```
2053 Возвращает (Container()(evt,fsm,state)).find_first_not_of(Param1()(evt,fsm,state))
```

<a id="sym-1697739"></a>

## boost::msm::front::euml::StringFindFirstNotOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2087 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFindFirstNotOf_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2087–2090

```
2089 Возвращает (Container()(evt,fsm,src,tgt)).find_first_not_of(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697740"></a>

## boost::msm::front::euml::StringFindFirstNotOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2093 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFindFirstNotOf_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2093–2096

```
2095 Возвращает (Container()(evt,fsm,state)).find_first_not_of(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697741"></a>

## boost::msm::front::euml::StringFindFirstNotOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2124 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFindFirstNotOf_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2124–2128

```
2126 Возвращает (Container()(evt,fsm,src,tgt)). find_first_not_of(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt),Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697742"></a>

## boost::msm::front::euml::StringFindFirstNotOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2131 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFindFirstNotOf_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2131–2135

```
2133 Возвращает (Container()(evt,fsm,state)). find_first_not_of(Param1()(evt,fsm,state),Param2()(evt,fsm,state),Param3()(evt,fsm,state))
```

<a id="sym-1697743"></a>

## boost::msm::front::euml::StringFindFirstNotOf_Helper::StringFindFirstNotOf_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2142 · function

```
boost::msm::front::euml::StringFindFirstNotOf_Helper::StringFindFirstNotOf_Helper()
```

AST · строки 2142–2142

```
2142 Пустое тело функции.
```

<a id="sym-1697744"></a>

## boost::msm::front::euml::StringFindLastOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2186 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFindLastOf_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2186–2189

```
2188 Возвращает (Container()(evt,fsm,src,tgt)).find_last_of(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697745"></a>

## boost::msm::front::euml::StringFindLastOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2192 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFindLastOf_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2192–2195

```
2194 Возвращает (Container()(evt,fsm,state)).find_last_of(Param1()(evt,fsm,state))
```

<a id="sym-1697746"></a>

## boost::msm::front::euml::StringFindLastOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2228 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFindLastOf_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2228–2231

```
2230 Возвращает (Container()(evt,fsm,src,tgt)).find_last_of(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697747"></a>

## boost::msm::front::euml::StringFindLastOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2234 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFindLastOf_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2234–2237

```
2236 Возвращает (Container()(evt,fsm,state)).find_last_of(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697748"></a>

## boost::msm::front::euml::StringFindLastOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2265 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFindLastOf_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2265–2269

```
2267 Возвращает (Container()(evt,fsm,src,tgt)). find_last_of(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt),Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697749"></a>

## boost::msm::front::euml::StringFindLastOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2272 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFindLastOf_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2272–2276

```
2274 Возвращает (Container()(evt,fsm,state)). find_last_of(Param1()(evt,fsm,state),Param2()(evt,fsm,state),Param3()(evt,fsm,state))
```

<a id="sym-1697750"></a>

## boost::msm::front::euml::StringFindLastOf_Helper::StringFindLastOf_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2283 · function

```
boost::msm::front::euml::StringFindLastOf_Helper::StringFindLastOf_Helper()
```

AST · строки 2283–2283

```
2283 Пустое тело функции.
```

<a id="sym-1697751"></a>

## boost::msm::front::euml::StringFindLastNotOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2327 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFindLastNotOf_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2327–2330

```
2329 Возвращает (Container()(evt,fsm,src,tgt)).find_last_not_of(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697752"></a>

## boost::msm::front::euml::StringFindLastNotOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2333 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFindLastNotOf_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2333–2336

```
2335 Возвращает (Container()(evt,fsm,state)).find_last_not_of(Param1()(evt,fsm,state))
```

<a id="sym-1697753"></a>

## boost::msm::front::euml::StringFindLastNotOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2369 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFindLastNotOf_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2369–2372

```
2371 Возвращает (Container()(evt,fsm,src,tgt)).find_last_not_of(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697754"></a>

## boost::msm::front::euml::StringFindLastNotOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2375 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFindLastNotOf_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2375–2378

```
2377 Возвращает (Container()(evt,fsm,state)).find_last_not_of(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697755"></a>

## boost::msm::front::euml::StringFindLastNotOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2406 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringFindLastNotOf_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2406–2410

```
2408 Возвращает (Container()(evt,fsm,src,tgt)). find_last_not_of(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt),Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697756"></a>

## boost::msm::front::euml::StringFindLastNotOf_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2413 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringFindLastNotOf_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2413–2417

```
2415 Возвращает (Container()(evt,fsm,state)). find_last_not_of(Param1()(evt,fsm,state),Param2()(evt,fsm,state),Param3()(evt,fsm,state))
```

<a id="sym-1697757"></a>

## boost::msm::front::euml::StringFindLastNotOf_Helper::StringFindLastNotOf_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2424 · function

```
boost::msm::front::euml::StringFindLastNotOf_Helper::StringFindLastNotOf_Helper()
```

AST · строки 2424–2424

```
2424 Пустое тело функции.
```

<a id="sym-1697758"></a>

## boost::msm::front::euml::Npos_::Npos_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2440 · function

```
boost::msm::front::euml::Npos_::Npos_()
```

AST · строки 2440–2440

```
2440 Пустое тело функции.
```

<a id="sym-1697759"></a>

## boost::msm::front::euml::Npos_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2455 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::Npos_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2455–2458

```
2457 Возвращает Container::npos
```

<a id="sym-1697760"></a>

## boost::msm::front::euml::Npos_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2461 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::Npos_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2461–2464

```
2463 Возвращает Container::npos
```

<a id="sym-1697761"></a>

## boost::msm::front::euml::Associative_Erase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2488 · function

```
boost::msm::front::euml::Associative_Erase_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2488–2491

```
2490 Вызывает (Container()(evt,fsm,src,tgt)).erase(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697762"></a>

## boost::msm::front::euml::Associative_Erase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2497 · function

```
boost::msm::front::euml::Associative_Erase_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2497–2500

```
2499 Вызывает (Container()(evt,fsm,state)).erase(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697763"></a>

## boost::msm::front::euml::Associative_Erase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2537 · function

```
boost::msm::front::euml::Associative_Erase_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2537–2540

```
2539 Вызывает (Container()(evt,fsm,src,tgt)).erase(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697764"></a>

## boost::msm::front::euml::Associative_Erase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2554 · function

```
boost::msm::front::euml::Associative_Erase_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2554–2557

```
2556 Вызывает (Container()(evt,fsm,state)).erase(Param1()(evt,fsm,state))
```

<a id="sym-1697765"></a>

## boost::msm::front::euml::Associative_Erase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2573 · function

```
boost::msm::front::euml::Associative_Erase_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2573–2576

```
2575 Возвращает (Container()(evt,fsm,src,tgt)).erase(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697766"></a>

## boost::msm::front::euml::Associative_Erase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2592 · function

```
boost::msm::front::euml::Associative_Erase_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2592–2595

```
2594 Возвращает (Container()(evt,fsm,state)).erase(Param1()(evt,fsm,state))
```

<a id="sym-1697767"></a>

## boost::msm::front::euml::Associative_Erase_Helper::Associative_Erase_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2601 · function

```
boost::msm::front::euml::Associative_Erase_Helper::Associative_Erase_Helper()
```

AST · строки 2601–2601

```
2601 Пустое тело функции.
```

<a id="sym-1697768"></a>

## boost::msm::front::euml::Associative_Find_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2639 · function

```
boost::msm::front::euml::Associative_Find_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2639–2642

```
2641 Возвращает (T()(evt,fsm,src,tgt)).find(Param()(evt,fsm,src,tgt))
```

<a id="sym-1697769"></a>

## boost::msm::front::euml::Associative_Find_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2648 · function

```
boost::msm::front::euml::Associative_Find_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2648–2651

```
2650 Возвращает (T()(evt,fsm,state)).find(Param()(evt,fsm,state))
```

<a id="sym-1697770"></a>

## boost::msm::front::euml::Associative_Find_Helper::Associative_Find_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2657 · function

```
boost::msm::front::euml::Associative_Find_Helper::Associative_Find_Helper()
```

AST · строки 2657–2657

```
2657 Пустое тело функции.
```

<a id="sym-1697771"></a>

## boost::msm::front::euml::AssociativeCount_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2694 · function

```
boost::msm::front::euml::AssociativeCount_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2694–2697

```
2696 Возвращает (Container()(evt,fsm,src,tgt)).count(Param()(evt,fsm,src,tgt))
```

<a id="sym-1697772"></a>

## boost::msm::front::euml::AssociativeCount_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2703 · function

```
boost::msm::front::euml::AssociativeCount_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2703–2706

```
2705 Возвращает (Container()(evt,fsm,state)).count(Param()(evt,fsm,state))
```

<a id="sym-1697773"></a>

## boost::msm::front::euml::AssociativeCount_Helper::AssociativeCount_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2711 · function

```
boost::msm::front::euml::AssociativeCount_Helper::AssociativeCount_Helper()
```

AST · строки 2711–2711

```
2711 Пустое тело функции.
```

<a id="sym-1697774"></a>

## boost::msm::front::euml::Associative_Lower_Bound_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2748 · function

```
boost::msm::front::euml::Associative_Lower_Bound_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2748–2751

```
2750 Возвращает (T()(evt,fsm,src,tgt)).lower_bound(Param()(evt,fsm,src,tgt))
```

<a id="sym-1697775"></a>

## boost::msm::front::euml::Associative_Lower_Bound_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2757 · function

```
boost::msm::front::euml::Associative_Lower_Bound_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2757–2760

```
2759 Возвращает (T()(evt,fsm,state)).lower_bound(Param()(evt,fsm,state))
```

<a id="sym-1697776"></a>

## boost::msm::front::euml::Associative_Lower_Bound_Helper::Associative_Lower_Bound_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2767 · function

```
boost::msm::front::euml::Associative_Lower_Bound_Helper::Associative_Lower_Bound_Helper()
```

AST · строки 2767–2767

```
2767 Пустое тело функции.
```

<a id="sym-1697777"></a>

## boost::msm::front::euml::Associative_Upper_Bound_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2804 · function

```
boost::msm::front::euml::Associative_Upper_Bound_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2804–2807

```
2806 Возвращает (T()(evt,fsm,src,tgt)).upper_bound(Param()(evt,fsm,src,tgt))
```

<a id="sym-1697778"></a>

## boost::msm::front::euml::Associative_Upper_Bound_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2813 · function

```
boost::msm::front::euml::Associative_Upper_Bound_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2813–2816

```
2815 Возвращает (T()(evt,fsm,state)).upper_bound(Param()(evt,fsm,state))
```

<a id="sym-1697779"></a>

## boost::msm::front::euml::Associative_Upper_Bound_Helper::Associative_Upper_Bound_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2823 · function

```
boost::msm::front::euml::Associative_Upper_Bound_Helper::Associative_Upper_Bound_Helper()
```

AST · строки 2823–2823

```
2823 Пустое тело функции.
```

<a id="sym-1697780"></a>

## boost::msm::front::euml::First_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2860 · function

```
boost::msm::front::euml::First_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2860–2863

```
2862 Возвращает (T()(evt,fsm,src,tgt)).first
```

<a id="sym-1697781"></a>

## boost::msm::front::euml::First_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2869 · function

```
boost::msm::front::euml::First_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2869–2872

```
2871 Возвращает (T()(evt,fsm,state)).first
```

<a id="sym-1697782"></a>

## boost::msm::front::euml::First_Helper::First_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2878 · function

```
boost::msm::front::euml::First_Helper::First_Helper()
```

AST · строки 2878–2878

```
2878 Пустое тело функции.
```

<a id="sym-1697783"></a>

## boost::msm::front::euml::Second_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2915 · function

```
boost::msm::front::euml::Second_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2915–2918

```
2917 Возвращает (T()(evt,fsm,src,tgt)).second
```

<a id="sym-1697784"></a>

## boost::msm::front::euml::Second_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2924 · function

```
boost::msm::front::euml::Second_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2924–2927

```
2926 Возвращает (T()(evt,fsm,state)).second
```

<a id="sym-1697785"></a>

## boost::msm::front::euml::Second_Helper::Second_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2933 · function

```
boost::msm::front::euml::Second_Helper::Second_Helper()
```

AST · строки 2933–2933

```
2933 Пустое тело функции.
```

<a id="sym-1697786"></a>

## boost::msm::front::euml::Associative_Equal_Range_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2978 · function

```
boost::msm::front::euml::Associative_Equal_Range_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 2978–2981

```
2980 Возвращает (T()(evt,fsm,src,tgt)).equal_range(Param()(evt,fsm,src,tgt))
```

<a id="sym-1697787"></a>

## boost::msm::front::euml::Associative_Equal_Range_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2987 · function

```
boost::msm::front::euml::Associative_Equal_Range_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 2987–2990

```
2989 Возвращает (T()(evt,fsm,state)).equal_range(Param()(evt,fsm,state))
```

<a id="sym-1697788"></a>

## boost::msm::front::euml::Associative_Equal_Range_Helper::Associative_Equal_Range_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 2997 · function

```
boost::msm::front::euml::Associative_Equal_Range_Helper::Associative_Equal_Range_Helper()
```

AST · строки 2997–2997

```
2997 Пустое тело функции.
```

<a id="sym-1697789"></a>

## boost::msm::front::euml::Substr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3029 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::Substr_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3029–3033

```
3031 Возвращает (Container()(evt,fsm,src,tgt)). substr(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697790"></a>

## boost::msm::front::euml::Substr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3036 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::Substr_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3036–3040

```
3038 Возвращает (Container()(evt,fsm,state)). substr(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697791"></a>

## boost::msm::front::euml::Substr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3063 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::Substr_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3063–3066

```
3065 Возвращает (Container()(evt,fsm,src,tgt)).substr()
```

<a id="sym-1697792"></a>

## boost::msm::front::euml::Substr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3069 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::Substr_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3069–3072

```
3071 Возвращает (Container()(evt,fsm,state)).substr()
```

<a id="sym-1697793"></a>

## boost::msm::front::euml::Substr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3095 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::Substr_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3095–3098

```
3097 Возвращает (Container()(evt,fsm,src,tgt)).substr(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697794"></a>

## boost::msm::front::euml::Substr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3101 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::Substr_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3101–3104

```
3103 Возвращает (Container()(evt,fsm,state)).substr(Param1()(evt,fsm,state))
```

<a id="sym-1697795"></a>

## boost::msm::front::euml::Substr_Helper::Substr_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3109 · function

```
boost::msm::front::euml::Substr_Helper::Substr_Helper()
```

AST · строки 3109–3109

```
3109 Пустое тело функции.
```

<a id="sym-1697796"></a>

## boost::msm::front::euml::StringCompare_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3142 · function

```
boost::msm::front::euml::StringCompare_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3142–3146

```
3144 Возвращает (Container()(evt,fsm,src,tgt)).compare(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt), Param3()(evt,fsm,src,tgt),Param4()(evt,fsm,src,tgt))
```

<a id="sym-1697797"></a>

## boost::msm::front::euml::StringCompare_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3152 · function

```
boost::msm::front::euml::StringCompare_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3152–3156

```
3154 Возвращает (Container()(evt,fsm,state)).compare(Param1()(evt,fsm,state),Param2()(evt,fsm,state), Param3()(evt,fsm,state),Param4()(evt,fsm,state))
```

<a id="sym-1697798"></a>

## boost::msm::front::euml::StringCompare_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3179 · function

```
boost::msm::front::euml::StringCompare_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3179–3182

```
3181 Возвращает (Container()(evt,fsm,src,tgt)).compare(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697799"></a>

## boost::msm::front::euml::StringCompare_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3188 · function

```
boost::msm::front::euml::StringCompare_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3188–3191

```
3190 Возвращает (Container()(evt,fsm,state)).compare(Param1()(evt,fsm,state))
```

<a id="sym-1697800"></a>

## boost::msm::front::euml::StringCompare_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3215 · function

```
boost::msm::front::euml::StringCompare_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3215–3218

```
3217 Возвращает (Container()(evt,fsm,src,tgt)).compare(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697801"></a>

## boost::msm::front::euml::StringCompare_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3224 · function

```
boost::msm::front::euml::StringCompare_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3224–3227

```
3226 Возвращает (Container()(evt,fsm,state)).compare(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697802"></a>

## boost::msm::front::euml::StringCompare_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3251 · function

```
boost::msm::front::euml::StringCompare_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3251–3255

```
3253 Возвращает (Container()(evt,fsm,src,tgt)).compare(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt), Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697803"></a>

## boost::msm::front::euml::StringCompare_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3261 · function

```
boost::msm::front::euml::StringCompare_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3261–3265

```
3263 Возвращает (Container()(evt,fsm,state)).compare(Param1()(evt,fsm,state),Param2()(evt,fsm,state), Param3()(evt,fsm,state))
```

<a id="sym-1697804"></a>

## boost::msm::front::euml::StringCompare_Helper::StringCompare_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3271 · function

```
boost::msm::front::euml::StringCompare_Helper::StringCompare_Helper()
```

AST · строки 3271–3271

```
3271 Пустое тело функции.
```

<a id="sym-1697805"></a>

## boost::msm::front::euml::Append_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3304 · function

```
boost::msm::front::euml::Append_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3304–3308

```
3306 Возвращает (Container()(evt,fsm,src,tgt)).append (Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt), Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697806"></a>

## boost::msm::front::euml::Append_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3314 · function

```
boost::msm::front::euml::Append_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3314–3318

```
3316 Возвращает (Container()(evt,fsm,state)).append (Param1()(evt,fsm,state),Param2()(evt,fsm,state), Param3()(evt,fsm,state))
```

<a id="sym-1697807"></a>

## boost::msm::front::euml::Append_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3341 · function

```
boost::msm::front::euml::Append_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3341–3344

```
3343 Возвращает (Container()(evt,fsm,src,tgt)).append(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697808"></a>

## boost::msm::front::euml::Append_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3350 · function

```
boost::msm::front::euml::Append_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3350–3353

```
3352 Возвращает (Container()(evt,fsm,state)).append(Param1()(evt,fsm,state))
```

<a id="sym-1697809"></a>

## boost::msm::front::euml::Append_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3377 · function

```
boost::msm::front::euml::Append_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3377–3380

```
3379 Возвращает (Container()(evt,fsm,src,tgt)).append(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697810"></a>

## boost::msm::front::euml::Append_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3386 · function

```
boost::msm::front::euml::Append_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3386–3389

```
3388 Возвращает (Container()(evt,fsm,state)).append(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697811"></a>

## boost::msm::front::euml::Append_Helper::Append_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3395 · function

```
boost::msm::front::euml::Append_Helper::Append_Helper()
```

AST · строки 3395–3395

```
3395 Пустое тело функции.
```

<a id="sym-1697812"></a>

## boost::msm::front::euml::StringInsert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3428 · function

```
boost::msm::front::euml::StringInsert_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3428–3432

```
3430 Возвращает (Container()(evt,fsm,src,tgt)).insert(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt), Param3()(evt,fsm,src,tgt),Param4()(evt,fsm,src,tgt))
```

<a id="sym-1697813"></a>

## boost::msm::front::euml::StringInsert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3438 · function

```
boost::msm::front::euml::StringInsert_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3438–3442

```
3440 Возвращает (Container()(evt,fsm,state)).insert(Param1()(evt,fsm,state),Param2()(evt,fsm,state), Param3()(evt,fsm,state),Param4()(evt,fsm,state))
```

<a id="sym-1697814"></a>

## boost::msm::front::euml::StringInsert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3465 · function

```
boost::msm::front::euml::StringInsert_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3465–3468

```
3467 Возвращает (Container()(evt,fsm,src,tgt)).insert(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697815"></a>

## boost::msm::front::euml::StringInsert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3474 · function

```
boost::msm::front::euml::StringInsert_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3474–3477

```
3476 Возвращает (Container()(evt,fsm,state)).insert(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697816"></a>

## boost::msm::front::euml::StringInsert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3500 · function

```
boost::msm::front::euml::StringInsert_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3500–3504

```
3502 Возвращает (Container()(evt,fsm,src,tgt)).insert(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt), Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697817"></a>

## boost::msm::front::euml::StringInsert_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3510 · function

```
boost::msm::front::euml::StringInsert_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3510–3514

```
3512 Возвращает (Container()(evt,fsm,state)).insert(Param1()(evt,fsm,state),Param2()(evt,fsm,state), Param3()(evt,fsm,state))
```

<a id="sym-1697818"></a>

## boost::msm::front::euml::StringInsert_Helper::StringInsert_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3520 · function

```
boost::msm::front::euml::StringInsert_Helper::StringInsert_Helper()
```

AST · строки 3520–3520

```
3520 Пустое тело функции.
```

<a id="sym-1697819"></a>

## boost::msm::front::euml::StringErase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3550 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringErase_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3550–3554

```
3552 Возвращает (Container()(evt,fsm,src,tgt)). erase(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697820"></a>

## boost::msm::front::euml::StringErase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3557 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringErase_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3557–3561

```
3559 Возвращает (Container()(evt,fsm,state)). erase(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697821"></a>

## boost::msm::front::euml::StringErase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3582 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringErase_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3582–3585

```
3584 Возвращает (Container()(evt,fsm,src,tgt)).erase()
```

<a id="sym-1697822"></a>

## boost::msm::front::euml::StringErase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3588 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringErase_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3588–3591

```
3590 Возвращает (Container()(evt,fsm,state)).erase()
```

<a id="sym-1697823"></a>

## boost::msm::front::euml::StringErase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3612 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringErase_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3612–3615

```
3614 Возвращает (Container()(evt,fsm,src,tgt)).erase(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697824"></a>

## boost::msm::front::euml::StringErase_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3618 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringErase_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3618–3621

```
3620 Возвращает (Container()(evt,fsm,state)).erase(Param1()(evt,fsm,state))
```

<a id="sym-1697825"></a>

## boost::msm::front::euml::StringErase_Helper::StringErase_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3627 · function

```
boost::msm::front::euml::StringErase_Helper::StringErase_Helper()
```

AST · строки 3627–3627

```
3627 Пустое тело функции.
```

<a id="sym-1697826"></a>

## boost::msm::front::euml::StringAssign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3660 · function

```
boost::msm::front::euml::StringAssign_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3660–3664

```
3662 Возвращает (Container()(evt,fsm,src,tgt)).assign (Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt), Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697827"></a>

## boost::msm::front::euml::StringAssign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3670 · function

```
boost::msm::front::euml::StringAssign_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3670–3674

```
3672 Возвращает (Container()(evt,fsm,state)).assign (Param1()(evt,fsm,state),Param2()(evt,fsm,state), Param3()(evt,fsm,state))
```

<a id="sym-1697828"></a>

## boost::msm::front::euml::StringAssign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3698 · function

```
boost::msm::front::euml::StringAssign_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3698–3701

```
3700 Возвращает (Container()(evt,fsm,src,tgt)).assign(Param1()(evt,fsm,src,tgt))
```

<a id="sym-1697829"></a>

## boost::msm::front::euml::StringAssign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3707 · function

```
boost::msm::front::euml::StringAssign_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3707–3710

```
3709 Возвращает (Container()(evt,fsm,state)).assign(Param1()(evt,fsm,state))
```

<a id="sym-1697830"></a>

## boost::msm::front::euml::StringAssign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3734 · function

```
boost::msm::front::euml::StringAssign_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3734–3737

```
3736 Возвращает (Container()(evt,fsm,src,tgt)).assign(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697831"></a>

## boost::msm::front::euml::StringAssign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3743 · function

```
boost::msm::front::euml::StringAssign_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3743–3746

```
3745 Возвращает (Container()(evt,fsm,state)).assign(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697832"></a>

## boost::msm::front::euml::StringAssign_Helper::StringAssign_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3751 · function

```
boost::msm::front::euml::StringAssign_Helper::StringAssign_Helper()
```

AST · строки 3751–3751

```
3751 Пустое тело функции.
```

<a id="sym-1697833"></a>

## boost::msm::front::euml::StringReplace_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3784 · function

```
boost::msm::front::euml::StringReplace_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3784–3788

```
3786 Возвращает (Container()(evt,fsm,src,tgt)).replace (Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt), Param3()(evt,fsm,src,tgt),Param4()(evt,fsm,src,tgt))
```

<a id="sym-1697834"></a>

## boost::msm::front::euml::StringReplace_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3794 · function

```
boost::msm::front::euml::StringReplace_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3794–3798

```
3796 Возвращает (Container()(evt,fsm,state)).replace (Param1()(evt,fsm,state),Param2()(evt,fsm,state), Param3()(evt,fsm,state),Param4()(evt,fsm,state))
```

<a id="sym-1697835"></a>

## boost::msm::front::euml::StringReplace_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3822 · function

```
boost::msm::front::euml::StringReplace_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3822–3826

```
3824 Возвращает (Container()(evt,fsm,src,tgt)).replace(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt), Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697836"></a>

## boost::msm::front::euml::StringReplace_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3832 · function

```
boost::msm::front::euml::StringReplace_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3832–3836

```
3834 Возвращает (Container()(evt,fsm,state)).replace(Param1()(evt,fsm,state),Param2()(evt,fsm,state), Param3()(evt,fsm,state))
```

<a id="sym-1697837"></a>

## boost::msm::front::euml::StringReplace_Helper::StringReplace_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3842 · function

```
boost::msm::front::euml::StringReplace_Helper::StringReplace_Helper()
```

AST · строки 3842–3842

```
3842 Пустое тело функции.
```

<a id="sym-1697838"></a>

## boost::msm::front::euml::CStr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3881 · function

```
boost::msm::front::euml::CStr_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3881–3884

```
3883 Возвращает (Container()(evt,fsm,src,tgt)).c_str()
```

<a id="sym-1697839"></a>

## boost::msm::front::euml::CStr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3890 · function

```
boost::msm::front::euml::CStr_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3890–3893

```
3892 Возвращает (Container()(evt,fsm,state)).c_str()
```

<a id="sym-1697840"></a>

## boost::msm::front::euml::CStr_Helper::CStr_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3898 · function

```
boost::msm::front::euml::CStr_Helper::CStr_Helper()
```

AST · строки 3898–3898

```
3898 Пустое тело функции.
```

<a id="sym-1697841"></a>

## boost::msm::front::euml::StringData_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3937 · function

```
boost::msm::front::euml::StringData_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3937–3940

```
3939 Возвращает (Container()(evt,fsm,src,tgt)).data()
```

<a id="sym-1697842"></a>

## boost::msm::front::euml::StringData_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3946 · function

```
boost::msm::front::euml::StringData_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 3946–3949

```
3948 Возвращает (Container()(evt,fsm,state)).data()
```

<a id="sym-1697843"></a>

## boost::msm::front::euml::StringData_Helper::StringData_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3954 · function

```
boost::msm::front::euml::StringData_Helper::StringData_Helper()
```

AST · строки 3954–3954

```
3954 Пустое тело функции.
```

<a id="sym-1697844"></a>

## boost::msm::front::euml::StringCopy_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 3999 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringCopy_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 3999–4002

```
4001 Возвращает (Container()(evt,fsm,src,tgt)).copy(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt))
```

<a id="sym-1697845"></a>

## boost::msm::front::euml::StringCopy_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 4005 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringCopy_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 4005–4008

```
4007 Возвращает (Container()(evt,fsm,state)).copy(Param1()(evt,fsm,state),Param2()(evt,fsm,state))
```

<a id="sym-1697846"></a>

## boost::msm::front::euml::StringCopy_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 4038 · function

```
transition_action_result<EVT,FSM,SourceState,TargetState>::type boost::msm::front::euml::StringCopy_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 4038–4042

```
4040 Возвращает (Container()(evt,fsm,src,tgt)). copy(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt),Param3()(evt,fsm,src,tgt))
```

<a id="sym-1697847"></a>

## boost::msm::front::euml::StringCopy_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 4045 · function

```
state_action_result<Event,FSM,STATE>::type boost::msm::front::euml::StringCopy_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 4045–4049

```
4047 Возвращает (Container()(evt,fsm,state)). copy(Param1()(evt,fsm,state),Param2()(evt,fsm,state),Param3()(evt,fsm,state))
```

<a id="sym-1697848"></a>

## boost::msm::front::euml::StringCopy_Helper::StringCopy_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/container.hpp, строка 4055 · function

```
boost::msm::front::euml::StringCopy_Helper::StringCopy_Helper()
```

AST · строки 4055–4055

```
4055 Пустое тело функции.
```

<a id="sym-1697849"></a>

## boost::msm::front::euml::Or_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 35 · function

```
bool boost::msm::front::euml::Or_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt)
```

AST · строки 35–38

```
37 Возвращает (T1()(evt,fsm,src,tgt) || T2()(evt,fsm,src,tgt))
```

<a id="sym-1697850"></a>

## boost::msm::front::euml::Or_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 40 · function

```
bool boost::msm::front::euml::Or_::operator ()(Event const & evt,FSM & fsm,STATE & state)
```

AST · строки 40–43

```
42 Возвращает (T1()(evt,fsm,state) || T2()(evt,fsm,state))
```

<a id="sym-1697851"></a>

## boost::msm::front::euml::And_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 49 · function

```
bool boost::msm::front::euml::And_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt)
```

AST · строки 49–52

```
51 Возвращает (T1()(evt,fsm,src,tgt) && T2()(evt,fsm,src,tgt))
```

<a id="sym-1697852"></a>

## boost::msm::front::euml::And_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 54 · function

```
bool boost::msm::front::euml::And_::operator ()(Event const & evt,FSM & fsm,STATE & state)
```

AST · строки 54–57

```
56 Возвращает (T1()(evt,fsm,state) && T2()(evt,fsm,state))
```

<a id="sym-1697853"></a>

## boost::msm::front::euml::Not_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 63 · function

```
bool boost::msm::front::euml::Not_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt)
```

AST · строки 63–66

```
65 Возвращает !(T1()(evt,fsm,src,tgt))
```

<a id="sym-1697854"></a>

## boost::msm::front::euml::Not_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 68 · function

```
bool boost::msm::front::euml::Not_::operator ()(Event const & evt,FSM & fsm,STATE & state)
```

AST · строки 68–71

```
70 Возвращает !(T1()(evt,fsm,state))
```

<a id="sym-1697855"></a>

## boost::msm::front::euml::If_Else_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 99 · function

```
boost::msm::front::euml::If_Else_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 99–106

```
101 Если (Condition()(evt,fsm,src,tgt))
103   Возвращает Action1()(evt,fsm,src,tgt)
105 Возвращает Action2()(evt,fsm,src,tgt)
```

<a id="sym-1697856"></a>

## boost::msm::front::euml::If_Else_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 112 · function

```
boost::msm::front::euml::If_Else_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 112–119

```
114 Если (Condition()(evt,fsm,state))
116   Возвращает Action1()(evt,fsm,state)
118 Возвращает Action2()(evt,fsm,state)
```

<a id="sym-1697857"></a>

## boost::msm::front::euml::If_Else_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 140 · function

```
bool boost::msm::front::euml::If_Else_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 140–147

```
142 Если (Condition()(evt,fsm,src,tgt))
144   Возвращает Action1()(evt,fsm,src,tgt)
146 Возвращает Action2()(evt,fsm,src,tgt)
```

<a id="sym-1697858"></a>

## boost::msm::front::euml::If_Else_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 149 · function

```
bool boost::msm::front::euml::If_Else_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 149–156

```
151 Если (Condition()(evt,fsm,state))
153   Возвращает Action1()(evt,fsm,state)
155 Возвращает Action2()(evt,fsm,state)
```

<a id="sym-1697859"></a>

## boost::msm::front::euml::If::If

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 164 · function

```
boost::msm::front::euml::If::If()
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-1697860"></a>

## boost::msm::front::euml::If_Then_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 203 · function

```
boost::msm::front::euml::If_Then_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 203–209

```
205 Если (Condition()(evt,fsm,src,tgt))
207   Возвращает Action1()(evt,fsm,src,tgt)
```

<a id="sym-1697861"></a>

## boost::msm::front::euml::If_Then_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 215 · function

```
boost::msm::front::euml::If_Then_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 215–221

```
217 Если (Condition()(evt,fsm,state))
219   Возвращает Action1()(evt,fsm,state)
```

<a id="sym-1697862"></a>

## boost::msm::front::euml::If_Then_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 242 · function

```
bool boost::msm::front::euml::If_Then_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 242–248

```
244 Если (Condition()(evt,fsm,src,tgt))
246   Возвращает Action1()(evt,fsm,src,tgt)
```

<a id="sym-1697863"></a>

## boost::msm::front::euml::If_Then_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 250 · function

```
bool boost::msm::front::euml::If_Then_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 250–256

```
252 Если (Condition()(evt,fsm,state))
254   Возвращает Action1()(evt,fsm,state)
```

<a id="sym-1697864"></a>

## boost::msm::front::euml::If_Then::If_Then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 263 · function

```
boost::msm::front::euml::If_Then::If_Then()
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-1697865"></a>

## boost::msm::front::euml::While_Do_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 294 · function

```
void boost::msm::front::euml::While_Do_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 294–302

```
296 Объявляет — Body body_;
297 Объявляет — Condition cond_;
298 Цикл с условием — while (cond_(evt,fsm,src,tgt))
300   Вызывает body_(evt,fsm,src,tgt)
```

<a id="sym-1697866"></a>

## boost::msm::front::euml::While_Do_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 304 · function

```
void boost::msm::front::euml::While_Do_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 304–312

```
306 Объявляет — Body body_;
307 Объявляет — Condition cond_;
308 Цикл с условием — while (cond_(evt,fsm,state))
310   Вызывает body_(evt,fsm,state)
```

<a id="sym-1697867"></a>

## boost::msm::front::euml::While_Do_Helper::While_Do_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 319 · function

```
boost::msm::front::euml::While_Do_Helper::While_Do_Helper()
```

AST · строки 319–319

```
319 Пустое тело функции.
```

<a id="sym-1697868"></a>

## boost::msm::front::euml::Do_While_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 350 · function

```
void boost::msm::front::euml::Do_While_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 350–358

```
352 Объявляет — Condition cond_;
353 Объявляет — Body body_;
354 Тело цикла — do
356   Вызывает body_(evt,fsm,src,tgt)
354 Условие продолжения — (cond_(evt,fsm,src,tgt))
```

<a id="sym-1697869"></a>

## boost::msm::front::euml::Do_While_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 360 · function

```
void boost::msm::front::euml::Do_While_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 360–368

```
362 Объявляет — Condition cond_;
363 Объявляет — Body body_;
364 Тело цикла — do
366   Вызывает body_(evt,fsm,state)
364 Условие продолжения — (cond_(evt,fsm,state))
```

<a id="sym-1697870"></a>

## boost::msm::front::euml::Do_While_Helper::Do_While_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 375 · function

```
boost::msm::front::euml::Do_While_Helper::Do_While_Helper()
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-1697871"></a>

## boost::msm::front::euml::For_Loop_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 406 · function

```
void boost::msm::front::euml::For_Loop_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 406–415

```
408 Объявляет — End end_;
409 Объявляет — EndLoop end_loop_;
410 Объявляет — Body body_;
411 Цикл — for(Begin()(evt,fsm,src,tgt);end_(evt,fsm,src,tgt);end_loop_(evt,fsm,src,tgt))
413   Вызывает body_(evt,fsm,src,tgt)
```

<a id="sym-1697872"></a>

## boost::msm::front::euml::For_Loop_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 417 · function

```
void boost::msm::front::euml::For_Loop_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 417–426

```
419 Объявляет — End end_;
420 Объявляет — EndLoop end_loop_;
421 Объявляет — Body body_;
422 Цикл — for(Begin()(evt,fsm,state);end_(evt,fsm,state);end_loop_(evt,fsm,state))
424   Вызывает body_(evt,fsm,state)
```

<a id="sym-1697873"></a>

## boost::msm::front::euml::For_Loop_Helper::For_Loop_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 433 · function

```
boost::msm::front::euml::For_Loop_Helper::For_Loop_Helper()
```

AST · строки 433–433

```
433 Пустое тело функции.
```

<a id="sym-1697874"></a>

## boost::msm::front::euml::Deref_::Deref_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 453 · function

```
boost::msm::front::euml::Deref_::Deref_()
```

AST · строки 453–453

```
453 Пустое тело функции.
```

<a id="sym-1697875"></a>

## boost::msm::front::euml::Deref_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 480 · function

```
boost::msm::front::euml::Deref_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 480–483

```
482 Возвращает *(T()(evt,fsm,src,tgt))
```

<a id="sym-1697876"></a>

## boost::msm::front::euml::Deref_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 489 · function

```
boost::msm::front::euml::Deref_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 489–492

```
491 Возвращает *(T()(evt,fsm,state))
```

<a id="sym-1697877"></a>

## boost::msm::front::euml::Pre_inc_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 517 · function

```
boost::msm::front::euml::Pre_inc_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 517–520

```
519 Возвращает ++T()(evt,fsm,src,tgt)
```

<a id="sym-1697878"></a>

## boost::msm::front::euml::Pre_inc_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 526 · function

```
boost::msm::front::euml::Pre_inc_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 526–529

```
528 Возвращает ++T()(evt,fsm,state)
```

<a id="sym-1697879"></a>

## boost::msm::front::euml::Pre_dec_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 553 · function

```
boost::msm::front::euml::Pre_dec_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 553–556

```
555 Возвращает --T()(evt,fsm,src,tgt)
```

<a id="sym-1697880"></a>

## boost::msm::front::euml::Pre_dec_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 562 · function

```
boost::msm::front::euml::Pre_dec_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 562–565

```
564 Возвращает --T()(evt,fsm,state)
```

<a id="sym-1697881"></a>

## boost::msm::front::euml::Post_inc_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 591 · function

```
boost::msm::front::euml::Post_inc_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 591–594

```
593 Возвращает T()(evt,fsm,src,tgt)++
```

<a id="sym-1697882"></a>

## boost::msm::front::euml::Post_inc_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 600 · function

```
boost::msm::front::euml::Post_inc_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 600–603

```
602 Возвращает T()(evt,fsm,state)++
```

<a id="sym-1697883"></a>

## boost::msm::front::euml::Post_dec_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 629 · function

```
boost::msm::front::euml::Post_dec_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 629–632

```
631 Возвращает T()(evt,fsm,src,tgt)--
```

<a id="sym-1697884"></a>

## boost::msm::front::euml::Post_dec_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 638 · function

```
boost::msm::front::euml::Post_dec_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 638–641

```
640 Возвращает T()(evt,fsm,state)--
```

<a id="sym-1697885"></a>

## boost::msm::front::euml::Plus_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 666 · function

```
boost::msm::front::euml::Plus_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 666–669

```
668 Возвращает T1()(evt,fsm,src,tgt)+T2()(evt,fsm,src,tgt)
```

<a id="sym-1697886"></a>

## boost::msm::front::euml::Plus_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 675 · function

```
boost::msm::front::euml::Plus_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 675–678

```
677 Возвращает T1()(evt,fsm,state)+T2()(evt,fsm,state)
```

<a id="sym-1697887"></a>

## boost::msm::front::euml::Minus_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 702 · function

```
boost::msm::front::euml::Minus_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 702–705

```
704 Возвращает T1()(evt,fsm,src,tgt)-T2()(evt,fsm,src,tgt)
```

<a id="sym-1697888"></a>

## boost::msm::front::euml::Minus_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 711 · function

```
boost::msm::front::euml::Minus_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 711–714

```
713 Возвращает T1()(evt,fsm,state)-T2()(evt,fsm,state)
```

<a id="sym-1697889"></a>

## boost::msm::front::euml::Multiplies_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 738 · function

```
boost::msm::front::euml::Multiplies_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 738–741

```
740 Возвращает T1()(evt,fsm,src,tgt)*T2()(evt,fsm,src,tgt)
```

<a id="sym-1697890"></a>

## boost::msm::front::euml::Multiplies_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 747 · function

```
boost::msm::front::euml::Multiplies_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 747–750

```
749 Возвращает T1()(evt,fsm,state)*T2()(evt,fsm,state)
```

<a id="sym-1697891"></a>

## boost::msm::front::euml::Divides_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 774 · function

```
boost::msm::front::euml::Divides_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 774–777

```
776 Возвращает T1()(evt,fsm,src,tgt)/T2()(evt,fsm,src,tgt)
```

<a id="sym-1697892"></a>

## boost::msm::front::euml::Divides_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 783 · function

```
boost::msm::front::euml::Divides_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 783–786

```
785 Возвращает T1()(evt,fsm,state)/T2()(evt,fsm,state)
```

<a id="sym-1697893"></a>

## boost::msm::front::euml::Modulus_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 810 · function

```
boost::msm::front::euml::Modulus_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 810–813

```
812 Возвращает T1()(evt,fsm,src,tgt)%T2()(evt,fsm,src,tgt)
```

<a id="sym-1697894"></a>

## boost::msm::front::euml::Modulus_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 819 · function

```
boost::msm::front::euml::Modulus_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 819–822

```
821 Возвращает T1()(evt,fsm,state)%T2()(evt,fsm,state)
```

<a id="sym-1697895"></a>

## boost::msm::front::euml::Bitwise_And_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 846 · function

```
boost::msm::front::euml::Bitwise_And_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 846–849

```
848 Возвращает T1()(evt,fsm,src,tgt)&T2()(evt,fsm,src,tgt)
```

<a id="sym-1697896"></a>

## boost::msm::front::euml::Bitwise_And_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 855 · function

```
boost::msm::front::euml::Bitwise_And_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 855–858

```
857 Возвращает T1()(evt,fsm,state)&T2()(evt,fsm,state)
```

<a id="sym-1697897"></a>

## boost::msm::front::euml::Bitwise_Or_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 882 · function

```
boost::msm::front::euml::Bitwise_Or_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 882–885

```
884 Возвращает T1()(evt,fsm,src,tgt)|T2()(evt,fsm,src,tgt)
```

<a id="sym-1697898"></a>

## boost::msm::front::euml::Bitwise_Or_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 891 · function

```
boost::msm::front::euml::Bitwise_Or_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 891–894

```
893 Возвращает T1()(evt,fsm,state)|T2()(evt,fsm,state)
```

<a id="sym-1697899"></a>

## boost::msm::front::euml::Bitwise_Xor_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 918 · function

```
boost::msm::front::euml::Bitwise_Xor_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 918–921

```
920 Возвращает T1()(evt,fsm,src,tgt)^T2()(evt,fsm,src,tgt)
```

<a id="sym-1697900"></a>

## boost::msm::front::euml::Bitwise_Xor_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 927 · function

```
boost::msm::front::euml::Bitwise_Xor_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 927–930

```
929 Возвращает T1()(evt,fsm,state)^T2()(evt,fsm,state)
```

<a id="sym-1697901"></a>

## boost::msm::front::euml::Subscript_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 982 · function

```
boost::msm::front::euml::Subscript_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 982–985

```
984 Возвращает T1()(evt,fsm,src,tgt)[T2()(evt,fsm,src,tgt)]
```

<a id="sym-1697902"></a>

## boost::msm::front::euml::Subscript_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 991 · function

```
boost::msm::front::euml::Subscript_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 991–994

```
993 Возвращает T1()(evt,fsm,state)[T2()(evt,fsm,state)]
```

<a id="sym-1697903"></a>

## boost::msm::front::euml::Plus_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1016 · function

```
boost::msm::front::euml::Plus_Assign_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1016–1019

```
1018 Возвращает (T1()(evt,fsm,src,tgt)+=T2()(evt,fsm,src,tgt))
```

<a id="sym-1697904"></a>

## boost::msm::front::euml::Plus_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1025 · function

```
boost::msm::front::euml::Plus_Assign_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1025–1028

```
1027 Возвращает (T1()(evt,fsm,state)+=T2()(evt,fsm,state))
```

<a id="sym-1697905"></a>

## boost::msm::front::euml::Minus_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1050 · function

```
boost::msm::front::euml::Minus_Assign_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1050–1053

```
1052 Возвращает (T1()(evt,fsm,src,tgt)-=T2()(evt,fsm,src,tgt))
```

<a id="sym-1697906"></a>

## boost::msm::front::euml::Minus_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1059 · function

```
boost::msm::front::euml::Minus_Assign_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1059–1062

```
1061 Возвращает (T1()(evt,fsm,state)-=T2()(evt,fsm,state))
```

<a id="sym-1697907"></a>

## boost::msm::front::euml::Multiplies_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1084 · function

```
boost::msm::front::euml::Multiplies_Assign_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1084–1087

```
1086 Возвращает (T1()(evt,fsm,src,tgt)*=T2()(evt,fsm,src,tgt))
```

<a id="sym-1697908"></a>

## boost::msm::front::euml::Multiplies_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1093 · function

```
boost::msm::front::euml::Multiplies_Assign_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1093–1096

```
1095 Возвращает (T1()(evt,fsm,state)*=T2()(evt,fsm,state))
```

<a id="sym-1697909"></a>

## boost::msm::front::euml::Divides_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1118 · function

```
boost::msm::front::euml::Divides_Assign_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1118–1121

```
1120 Возвращает (T1()(evt,fsm,src,tgt)/=T2()(evt,fsm,src,tgt))
```

<a id="sym-1697910"></a>

## boost::msm::front::euml::Divides_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1127 · function

```
boost::msm::front::euml::Divides_Assign_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1127–1130

```
1129 Возвращает (T1()(evt,fsm,state)/=T2()(evt,fsm,state))
```

<a id="sym-1697911"></a>

## boost::msm::front::euml::Modulus_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1152 · function

```
boost::msm::front::euml::Modulus_Assign_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1152–1155

```
1154 Возвращает (T1()(evt,fsm,src,tgt)%=T2()(evt,fsm,src,tgt))
```

<a id="sym-1697912"></a>

## boost::msm::front::euml::Modulus_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1161 · function

```
boost::msm::front::euml::Modulus_Assign_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1161–1164

```
1163 Возвращает (T1()(evt,fsm,state)%=T2()(evt,fsm,state))
```

<a id="sym-1697913"></a>

## boost::msm::front::euml::ShiftLeft_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1186 · function

```
boost::msm::front::euml::ShiftLeft_Assign_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1186–1189

```
1188 Возвращает (T1()(evt,fsm,src,tgt)<<=T2()(evt,fsm,src,tgt))
```

<a id="sym-1697914"></a>

## boost::msm::front::euml::ShiftLeft_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1195 · function

```
boost::msm::front::euml::ShiftLeft_Assign_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1195–1198

```
1197 Возвращает (T1()(evt,fsm,state)<<=T2()(evt,fsm,state))
```

<a id="sym-1697915"></a>

## boost::msm::front::euml::ShiftRight_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1220 · function

```
boost::msm::front::euml::ShiftRight_Assign_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1220–1223

```
1222 Возвращает (T1()(evt,fsm,src,tgt)>>=T2()(evt,fsm,src,tgt))
```

<a id="sym-1697916"></a>

## boost::msm::front::euml::ShiftRight_Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1229 · function

```
boost::msm::front::euml::ShiftRight_Assign_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1229–1232

```
1231 Возвращает (T1()(evt,fsm,state)>>=T2()(evt,fsm,state))
```

<a id="sym-1697917"></a>

## boost::msm::front::euml::ShiftLeft_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1254 · function

```
boost::msm::front::euml::ShiftLeft_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1254–1257

```
1256 Возвращает (T1()(evt,fsm,src,tgt)<<T2()(evt,fsm,src,tgt))
```

<a id="sym-1697918"></a>

## boost::msm::front::euml::ShiftLeft_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1263 · function

```
boost::msm::front::euml::ShiftLeft_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1263–1266

```
1265 Возвращает (T1()(evt,fsm,state)<<T2()(evt,fsm,state))
```

<a id="sym-1697919"></a>

## boost::msm::front::euml::ShiftRight_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1288 · function

```
boost::msm::front::euml::ShiftRight_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1288–1291

```
1290 Возвращает (T1()(evt,fsm,src,tgt)>>T2()(evt,fsm,src,tgt))
```

<a id="sym-1697920"></a>

## boost::msm::front::euml::ShiftRight_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1297 · function

```
boost::msm::front::euml::ShiftRight_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1297–1300

```
1299 Возвращает (T1()(evt,fsm,state)>>T2()(evt,fsm,state))
```

<a id="sym-1697921"></a>

## boost::msm::front::euml::Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1323 · function

```
boost::msm::front::euml::Assign_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1323–1326

```
1325 Возвращает (T1()(evt,fsm,src,tgt)=T2()(evt,fsm,src,tgt))
```

<a id="sym-1697922"></a>

## boost::msm::front::euml::Assign_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1332 · function

```
boost::msm::front::euml::Assign_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1332–1335

```
1334 Возвращает (T1()(evt,fsm,state)=T2()(evt,fsm,state))
```

<a id="sym-1697923"></a>

## boost::msm::front::euml::Unary_Plus_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1359 · function

```
boost::msm::front::euml::Unary_Plus_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1359–1362

```
1361 Возвращает +T1()(evt,fsm,src,tgt)
```

<a id="sym-1697924"></a>

## boost::msm::front::euml::Unary_Plus_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1368 · function

```
boost::msm::front::euml::Unary_Plus_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1368–1371

```
1370 Возвращает +T1()(evt,fsm,state)
```

<a id="sym-1697925"></a>

## boost::msm::front::euml::Unary_Minus_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1395 · function

```
boost::msm::front::euml::Unary_Minus_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1395–1398

```
1397 Возвращает -(T1()(evt,fsm,src,tgt))
```

<a id="sym-1697926"></a>

## boost::msm::front::euml::Unary_Minus_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1404 · function

```
boost::msm::front::euml::Unary_Minus_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1404–1407

```
1406 Возвращает -(T1()(evt,fsm,state))
```

<a id="sym-1697927"></a>

## boost::msm::front::euml::Less_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1425 · function

```
bool boost::msm::front::euml::Less_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1425–1428

```
1427 Возвращает (T1()(evt,fsm,src,tgt) < T2()(evt,fsm,src,tgt))
```

<a id="sym-1697928"></a>

## boost::msm::front::euml::Less_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1430 · function

```
bool boost::msm::front::euml::Less_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1430–1433

```
1432 Возвращает (T1()(evt,fsm,state) < T2()(evt,fsm,state))
```

<a id="sym-1697929"></a>

## boost::msm::front::euml::LessEqual_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1451 · function

```
bool boost::msm::front::euml::LessEqual_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1451–1454

```
1453 Возвращает (T1()(evt,fsm,src,tgt) <= T2()(evt,fsm,src,tgt))
```

<a id="sym-1697930"></a>

## boost::msm::front::euml::LessEqual_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1456 · function

```
bool boost::msm::front::euml::LessEqual_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1456–1459

```
1458 Возвращает (T1()(evt,fsm,state) <= T2()(evt,fsm,state))
```

<a id="sym-1697931"></a>

## boost::msm::front::euml::Greater_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1477 · function

```
bool boost::msm::front::euml::Greater_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1477–1480

```
1479 Возвращает (T1()(evt,fsm,src,tgt) > T2()(evt,fsm,src,tgt))
```

<a id="sym-1697932"></a>

## boost::msm::front::euml::Greater_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1482 · function

```
bool boost::msm::front::euml::Greater_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1482–1485

```
1484 Возвращает (T1()(evt,fsm,state) > T2()(evt,fsm,state))
```

<a id="sym-1697933"></a>

## boost::msm::front::euml::GreaterEqual_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1503 · function

```
bool boost::msm::front::euml::GreaterEqual_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1503–1506

```
1505 Возвращает (T1()(evt,fsm,src,tgt) >= T2()(evt,fsm,src,tgt))
```

<a id="sym-1697934"></a>

## boost::msm::front::euml::GreaterEqual_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1508 · function

```
bool boost::msm::front::euml::GreaterEqual_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1508–1511

```
1510 Возвращает (T1()(evt,fsm,state) >= T2()(evt,fsm,state))
```

<a id="sym-1697935"></a>

## boost::msm::front::euml::EqualTo_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1529 · function

```
bool boost::msm::front::euml::EqualTo_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1529–1532

```
1531 Возвращает (T1()(evt,fsm,src,tgt) == T2()(evt,fsm,src,tgt))
```

<a id="sym-1697936"></a>

## boost::msm::front::euml::EqualTo_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1534 · function

```
bool boost::msm::front::euml::EqualTo_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1534–1537

```
1536 Возвращает (T1()(evt,fsm,state) == T2()(evt,fsm,state))
```

<a id="sym-1697937"></a>

## boost::msm::front::euml::NotEqualTo_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1555 · function

```
bool boost::msm::front::euml::NotEqualTo_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 1555–1558

```
1557 Возвращает (T1()(evt,fsm,src,tgt) != T2()(evt,fsm,src,tgt))
```

<a id="sym-1697938"></a>

## boost::msm::front::euml::NotEqualTo_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/operator.hpp, строка 1560 · function

```
bool boost::msm::front::euml::NotEqualTo_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 1560–1563

```
1562 Возвращает (T1()(evt,fsm,state) != T2()(evt,fsm,state))
```

<a id="sym-1697939"></a>

## boost::msm::front::euml::func_state::func_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 54 · function

```
boost::msm::front::euml::func_state::func_state()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1697940"></a>

## boost::msm::front::euml::func_state::on_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 67 · function

```
void boost::msm::front::euml::func_state::on_entry(Event const & evt,FSM & fsm)
```

AST · строки 67–70

```
69 Вызывает EntryFunctor()(evt,fsm,*this)
```

<a id="sym-1697941"></a>

## boost::msm::front::euml::func_state::on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 72 · function

```
void boost::msm::front::euml::func_state::on_exit(Event const & evt,FSM & fsm)
```

AST · строки 72–75

```
74 Вызывает ExitFunctor()(evt,fsm,*this)
```

<a id="sym-1697942"></a>

## boost::msm::front::euml::entry_func_state::entry_func_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 90 · function

```
boost::msm::front::euml::entry_func_state::entry_func_state()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1697943"></a>

## boost::msm::front::euml::entry_func_state::on_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 108 · function

```
void boost::msm::front::euml::entry_func_state::on_entry(Event const & evt,FSM & fsm)
```

AST · строки 108–111

```
110 Вызывает EntryFunctor()(evt,fsm,*this)
```

<a id="sym-1697944"></a>

## boost::msm::front::euml::entry_func_state::on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 113 · function

```
void boost::msm::front::euml::entry_func_state::on_exit(Event const & evt,FSM & fsm)
```

AST · строки 113–116

```
115 Вызывает ExitFunctor()(evt,fsm,*this)
```

<a id="sym-1697945"></a>

## boost::msm::front::euml::explicit_entry_func_state::explicit_entry_func_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 132 · function

```
boost::msm::front::euml::explicit_entry_func_state::explicit_entry_func_state()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1697946"></a>

## boost::msm::front::euml::explicit_entry_func_state::on_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 145 · function

```
void boost::msm::front::euml::explicit_entry_func_state::on_entry(Event const & evt,FSM & fsm)
```

AST · строки 145–148

```
147 Вызывает EntryFunctor()(evt,fsm,*this)
```

<a id="sym-1697947"></a>

## boost::msm::front::euml::explicit_entry_func_state::on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 150 · function

```
void boost::msm::front::euml::explicit_entry_func_state::on_exit(Event const & evt,FSM & fsm)
```

AST · строки 150–153

```
152 Вызывает ExitFunctor()(evt,fsm,*this)
```

<a id="sym-1697948"></a>

## boost::msm::front::euml::exit_func_state::exit_func_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 168 · function

```
boost::msm::front::euml::exit_func_state::exit_func_state()
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1697949"></a>

## boost::msm::front::euml::exit_func_state::on_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 186 · function

```
void boost::msm::front::euml::exit_func_state::on_entry(Evt const & evt,FSM & fsm)
```

AST · строки 186–189

```
188 Вызывает EntryFunctor()(evt,fsm,*this)
```

<a id="sym-1697950"></a>

## boost::msm::front::euml::exit_func_state::on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 191 · function

```
void boost::msm::front::euml::exit_func_state::on_exit(Evt const & evt,FSM & fsm)
```

AST · строки 191–194

```
193 Вызывает ExitFunctor()(evt,fsm,*this)
```

<a id="sym-1697951"></a>

## boost::msm::front::euml::build_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 741 · function

```
boost::msm::front::euml::build_state(Expr1 const &,Expr2 const &,Attr const &,Configure const &,BASE)
```

AST · строки 741–749

```
743 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
744 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
745 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
746 Операция — typedef typename boost::result_of<BuildFlags(Configure)>::type flags_type;
747 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
748 Возвращает func_state<StateNameTag,entry_action,exit_action,attributes_type,flags_type,deferred_type,BASE>()
```

<a id="sym-1697952"></a>

## boost::msm::front::euml::build_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 767 · function

```
boost::msm::front::euml::build_state(Expr1 const &,Expr2 const &,Attr const &,Configure const &)
```

AST · строки 767–775

```
769 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
770 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
771 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
772 Операция — typedef typename boost::result_of<BuildFlags(Configure)>::type flags_type;
773 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
774 Возвращает func_state<StateNameTag,entry_action,exit_action,attributes_type,flags_type,deferred_type>()
```

<a id="sym-1697953"></a>

## boost::msm::front::euml::build_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 791 · function

```
boost::msm::front::euml::build_state(Expr1 const &,Expr2 const &,Attr const &)
```

AST · строки 791–797

```
793 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
794 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
795 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
796 Возвращает func_state<StateNameTag,entry_action,exit_action,attributes_type>()
```

<a id="sym-1697954"></a>

## boost::msm::front::euml::build_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 812 · function

```
boost::msm::front::euml::build_state(Expr1 const &,Expr2 const &)
```

AST · строки 812–817

```
814 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
815 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
816 Возвращает func_state<StateNameTag,entry_action,exit_action>()
```

<a id="sym-1697955"></a>

## boost::msm::front::euml::build_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 829 · function

```
boost::msm::front::euml::build_state(Expr1 const &)
```

AST · строки 829–833

```
831 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
832 Возвращает func_state<StateNameTag,entry_action,NoAction>()
```

<a id="sym-1697956"></a>

## boost::msm::front::euml::build_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 841 · function

```
func_state<StateNameTag,NoAction,NoAction> boost::msm::front::euml::build_state()
```

AST · строки 841–844

```
843 Возвращает func_state<StateNameTag,NoAction,NoAction>()
```

<a id="sym-1697957"></a>

## boost::msm::front::euml::func_state_machine::func_state_machine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 863 · function

```
boost::msm::front::euml::func_state_machine::func_state_machine()
```

AST · строки 863–863

```
863 Пустое тело функции.
```

<a id="sym-1697958"></a>

## boost::msm::front::euml::func_state_machine::on_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 887 · function

```
void boost::msm::front::euml::func_state_machine::on_entry(Event const & evt,FSM & fsm)
```

AST · строки 887–890

```
889 Вызывает EntryFunctor()(evt,fsm,*this)
```

<a id="sym-1697959"></a>

## boost::msm::front::euml::func_state_machine::on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 892 · function

```
void boost::msm::front::euml::func_state_machine::on_exit(Event const & evt,FSM & fsm)
```

AST · строки 892–895

```
894 Вызывает ExitFunctor()(evt,fsm,*this)
```

<a id="sym-1697960"></a>

## boost::msm::front::euml::func_state_machine::no_transition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 899 · function

```
void boost::msm::front::euml::func_state_machine::no_transition(Event const & evt,FSM & fsm,int state)
```

AST · строки 899–902

```
901 Вызывает NoTransitionFunctor()(evt,fsm,state)
```

<a id="sym-1697961"></a>

## boost::msm::front::euml::func_state_machine::exception_caught

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 905 · function

```
void boost::msm::front::euml::func_state_machine::exception_caught(Event const & evt,FSM & fsm,std::exception & e)
```

AST · строки 905–908

```
907 Вызывает OnExceptionFunctor()(evt,fsm,e)
```

<a id="sym-1697962"></a>

## boost::msm::front::euml::build_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 918 · function

```
func_state_machine<StateNameTag,STT,typename boost::result_of<BuildInit (Init)>::type> boost::msm::front::euml::build_sm(STT,Init)
```

AST · строки 918–922

```
920 Операция — typedef typename boost::result_of<BuildInit(Init)>::type init_type;
921 Возвращает func_state_machine<StateNameTag,STT,init_type>()
```

<a id="sym-1697963"></a>

## boost::msm::front::euml::build_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 935 · function

```
boost::msm::front::euml::build_sm(STT,Init,Expr1 const &)
```

AST · строки 935–940

```
937 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
938 Операция — typedef typename boost::result_of<BuildInit(Init)>::type init_type;
939 Возвращает func_state_machine<StateNameTag,STT,init_type,entry_action>()
```

<a id="sym-1697964"></a>

## boost::msm::front::euml::build_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 957 · function

```
boost::msm::front::euml::build_sm(STT,Init,Expr1 const &,Expr2 const &)
```

AST · строки 957–963

```
959 Операция — typedef typename boost::result_of<BuildInit(Init)>::type init_type;
960 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
961 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
962 Возвращает func_state_machine<StateNameTag,STT,init_type,entry_action,exit_action>()
```

<a id="sym-1697965"></a>

## boost::msm::front::euml::build_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 981 · function

```
boost::msm::front::euml::build_sm(STT,Init,Expr1 const &,Expr2 const &,Attr const &)
```

AST · строки 981–988

```
983 Операция — typedef typename boost::result_of<BuildInit(Init)>::type init_type;
984 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
985 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
986 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
987 Возвращает func_state_machine<StateNameTag,STT,init_type,entry_action,exit_action,attributes_type>()
```

<a id="sym-1697966"></a>

## boost::msm::front::euml::build_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1009 · function

```
boost::msm::front::euml::build_sm(STT,Init,Expr1 const &,Expr2 const &,Attr const &,Configure const &)
```

AST · строки 1009–1021

```
1011 Операция — typedef typename boost::result_of<BuildInit(Init)>::type init_type;
1012 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1013 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1014 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1015 Операция — typedef typename boost::result_of<BuildFlags(Configure)>::type flags_type;
1016 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1017 Операция — typedef typename boost::result_of<BuildConfigure(Configure)>::type config_type;
1018 Возвращает func_state_machine<StateNameTag,STT,init_type,entry_action,exit_action,attributes_type,flags_type, deferred_type,config_type>()
```

<a id="sym-1697967"></a>

## boost::msm::front::euml::build_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1046 · function

```
boost::msm::front::euml::build_sm(STT,Init,Expr1 const &,Expr2 const &,Attr const &,Configure const &,Expr3 const &)
```

AST · строки 1046–1058

```
1048 Операция — typedef typename boost::result_of<BuildInit(Init)>::type init_type;
1049 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1050 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1051 Операция — typedef typename boost::result_of<ActionGrammar(Expr3)>::type no_transition_action;
1052 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1053 Операция — typedef typename boost::result_of<BuildFlags(Configure)>::type flags_type;
1054 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1055 Операция — typedef typename boost::result_of<BuildConfigure(Configure)>::type config_type;
1056 Возвращает func_state_machine<StateNameTag,STT,init_type,entry_action,exit_action,attributes_type,flags_type,deferred_type, config_type,no_transition_action>()
```

<a id="sym-1697968"></a>

## boost::msm::front::euml::build_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1087 · function

```
boost::msm::front::euml::build_sm(STT,Init,Expr1 const &,Expr2 const &,Attr const &,Configure const &,Expr3 const &,Expr4 const &)
```

AST · строки 1087–1100

```
1089 Операция — typedef typename boost::result_of<BuildInit(Init)>::type init_type;
1090 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1091 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1092 Операция — typedef typename boost::result_of<BuildFlags(Configure)>::type flags_type;
1093 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1094 Операция — typedef typename boost::result_of<BuildConfigure(Configure)>::type config_type;
1095 Операция — typedef typename boost::result_of<ActionGrammar(Expr3)>::type no_transition_action;
1096 Операция — typedef typename boost::result_of<ActionGrammar(Expr4)>::type on_exception_action;
1097 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1098 Возвращает func_state_machine<StateNameTag,STT,init_type,entry_action,exit_action,attributes_type,flags_type,deferred_type, config_type,no_transition_action,on_exception_action>()
```

<a id="sym-1697969"></a>

## boost::msm::front::euml::build_sm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1130 · function

```
boost::msm::front::euml::build_sm(STT,Init,Expr1 const &,Expr2 const &,Attr const &,Configure const &,Expr3 const &,Expr4 const &,BASE)
```

AST · строки 1130–1143

```
1132 Операция — typedef typename boost::result_of<BuildInit(Init)>::type init_type;
1133 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1134 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1135 Операция — typedef typename boost::result_of<BuildFlags(Configure)>::type flags_type;
1136 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1137 Операция — typedef typename boost::result_of<BuildConfigure(Configure)>::type config_type;
1138 Операция — typedef typename boost::result_of<ActionGrammar(Expr3)>::type no_transition_action;
1139 Операция — typedef typename boost::result_of<ActionGrammar(Expr4)>::type on_exception_action;
1140 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1141 Возвращает func_state_machine<StateNameTag,STT,init_type,entry_action,exit_action,attributes_type,flags_type,deferred_type, config_type,no_transition_action,on_exception_action,BASE>()
```

<a id="sym-1697970"></a>

## boost::msm::front::euml::build_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1148 · function

```
::boost::msm::front::detail::inherit_attributes<typename boost::result_of<BuildAttributes (Expr)>::type> boost::msm::front::euml::build_attributes(Expr const &)
```

AST · строки 1148–1151

```
1150 Возвращает ::boost::msm::front::detail::inherit_attributes<typename boost::result_of<BuildAttributes(Expr)>::type> ()
```

<a id="sym-1697971"></a>

## boost::msm::front::euml::build_terminate_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1171 · function

```
boost::msm::front::euml::build_terminate_state(Expr1 const &,Expr2 const &,Attr const &,Configure const &,BASE)
```

AST · строки 1171–1181

```
1173 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1174 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1175 Операция — typedef typename ::boost::mpl::push_back< typename boost::result_of<BuildFlags(Configure)>::type, ::boost::msm::TerminateFlag >::type flags_type;
1178 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1179 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1180 Возвращает func_state<StateNameTag,entry_action,exit_action,attributes_type,flags_type,deferred_type,BASE>()
```

<a id="sym-1697972"></a>

## boost::msm::front::euml::build_terminate_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1200 · function

```
boost::msm::front::euml::build_terminate_state(Expr1 const &,Expr2 const &,Attr const &,Configure const &)
```

AST · строки 1200–1211

```
1202 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1203 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1204 Операция — typedef typename ::boost::mpl::push_back< typename boost::result_of<BuildFlags(Configure)>::type, ::boost::msm::TerminateFlag >::type flags_type;
1207 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1208 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1210 Возвращает func_state<StateNameTag,entry_action,exit_action,attributes_type,flags_type,deferred_type>()
```

<a id="sym-1697973"></a>

## boost::msm::front::euml::build_terminate_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1228 · function

```
boost::msm::front::euml::build_terminate_state(Expr1 const &,Expr2 const &,Attr const &)
```

AST · строки 1228–1234

```
1230 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1231 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1232 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1233 Возвращает func_state<StateNameTag,entry_action,exit_action,attributes_type, ::boost::fusion::vector< ::boost::msm::TerminateFlag> >()
```

<a id="sym-1697974"></a>

## boost::msm::front::euml::build_terminate_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1251 · function

```
boost::msm::front::euml::build_terminate_state(Expr1 const &,Expr2 const &)
```

AST · строки 1251–1257

```
1253 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1254 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1255 Возвращает func_state<StateNameTag,entry_action,exit_action, ::boost::fusion::vector<>, ::boost::fusion::vector< ::boost::msm::TerminateFlag> >()
```

<a id="sym-1697975"></a>

## boost::msm::front::euml::build_terminate_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1271 · function

```
boost::msm::front::euml::build_terminate_state(Expr1 const &)
```

AST · строки 1271–1275

```
1273 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1274 Возвращает func_state<StateNameTag,entry_action,NoAction,::boost::fusion::vector<>,::boost::fusion::vector<boost::msm::TerminateFlag> >()
```

<a id="sym-1697976"></a>

## boost::msm::front::euml::build_terminate_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1285 · function

```
boost::msm::front::euml::build_terminate_state()
```

AST · строки 1285–1288

```
1287 Возвращает func_state<StateNameTag,NoAction,NoAction,::boost::fusion::vector<>,::boost::fusion::vector<boost::msm::TerminateFlag> >()
```

<a id="sym-1697977"></a>

## boost::msm::front::euml::build_interrupt_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1311 · function

```
boost::msm::front::euml::build_interrupt_state(EndInterruptEvent const &,Expr1 const &,Expr2 const &,Attr const &,Configure const &,BASE)
```

AST · строки 1311–1324

```
1313 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1314 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1315 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1316 Операция — typedef typename ::boost::mpl::push_back< typename ::boost::mpl::push_back< typename boost::result_of<BuildFlags(Configure)>::type, ::boost::msm::InterruptedFlag>::type, boost::msm::EndInterruptFlag<EndInterruptEvent> >::type flags_type;
1322 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1323 Возвращает func_state<StateNameTag,entry_action,exit_action,attributes_type,flags_type,deferred_type,BASE>()
```

<a id="sym-1697978"></a>

## boost::msm::front::euml::build_interrupt_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1346 · function

```
boost::msm::front::euml::build_interrupt_state(EndInterruptEvent const &,Expr1 const &,Expr2 const &,Attr const &,Configure const &)
```

AST · строки 1346–1361

```
1348 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1349 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1350 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1352 Операция — typedef typename ::boost::mpl::push_back< typename ::boost::mpl::push_back< typename boost::result_of<BuildFlags(Configure)>::type, ::boost::msm::InterruptedFlag>::type, boost::msm::EndInterruptFlag<EndInterruptEvent> >::type flags_type;
1358 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1360 Возвращает func_state<StateNameTag,entry_action,exit_action,attributes_type,flags_type,deferred_type>()
```

<a id="sym-1697979"></a>

## boost::msm::front::euml::build_interrupt_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1378 · function

```
boost::msm::front::euml::build_interrupt_state(EndInterruptEvent const &,Expr1 const &,Expr2 const &,Attr const &)
```

AST · строки 1378–1385

```
1380 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1381 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1382 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1383 Возвращает func_state<StateNameTag,entry_action,exit_action,attributes_type, ::boost::fusion::vector< boost::msm::InterruptedFlag, boost::msm::EndInterruptFlag<EndInterruptEvent> > >()
```

<a id="sym-1697980"></a>

## boost::msm::front::euml::build_interrupt_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1402 · function

```
boost::msm::front::euml::build_interrupt_state(EndInterruptEvent const &,Expr1 const &,Expr2 const &)
```

AST · строки 1402–1409

```
1404 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1405 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1406 Возвращает func_state<StateNameTag,entry_action,exit_action, ::boost::fusion::vector<>, ::boost::fusion::vector< boost::msm::InterruptedFlag, boost::msm::EndInterruptFlag<EndInterruptEvent> > >()
```

<a id="sym-1697981"></a>

## boost::msm::front::euml::build_interrupt_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1423 · function

```
boost::msm::front::euml::build_interrupt_state(EndInterruptEvent const &,Expr1 const &)
```

AST · строки 1423–1428

```
1425 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1426 Возвращает func_state<StateNameTag,entry_action,NoAction, ::boost::fusion::vector<>, ::boost::fusion::vector<boost::msm::InterruptedFlag, boost::msm::EndInterruptFlag<EndInterruptEvent> > >()
```

<a id="sym-1697982"></a>

## boost::msm::front::euml::build_interrupt_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1439 · function

```
boost::msm::front::euml::build_interrupt_state(EndInterruptEvent const &)
```

AST · строки 1439–1443

```
1441 Возвращает func_state<StateNameTag,NoAction,NoAction, ::boost::fusion::vector<>, ::boost::fusion::vector<boost::msm::InterruptedFlag, boost::msm::EndInterruptFlag<EndInterruptEvent> > >()
```

<a id="sym-1697983"></a>

## boost::msm::front::euml::build_entry_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1463 · function

```
boost::msm::front::euml::build_entry_state(Expr1 const &,Expr2 const &,Attr const &,Configure const &,BASE)
```

AST · строки 1463–1471

```
1465 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1466 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1467 Операция — typedef typename boost::result_of<BuildFlags(Configure)>::type flags_type;
1468 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1469 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1470 Возвращает entry_func_state<StateNameTag,ZoneIndex,entry_action,exit_action,attributes_type,flags_type,deferred_type,BASE>()
```

<a id="sym-1697984"></a>

## boost::msm::front::euml::build_entry_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1490 · function

```
boost::msm::front::euml::build_entry_state(Expr1 const &,Expr2 const &,Attr const &,Configure const &)
```

AST · строки 1490–1498

```
1492 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1493 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1494 Операция — typedef typename boost::result_of<BuildFlags(Configure)>::type flags_type;
1495 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1496 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1497 Возвращает entry_func_state<StateNameTag,ZoneIndex,entry_action,exit_action,attributes_type,flags_type,deferred_type>()
```

<a id="sym-1697985"></a>

## boost::msm::front::euml::build_entry_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1515 · function

```
boost::msm::front::euml::build_entry_state(Expr1 const &,Expr2 const &,Attr const &)
```

AST · строки 1515–1521

```
1517 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1518 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1519 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1520 Возвращает entry_func_state<StateNameTag,ZoneIndex,entry_action,exit_action,attributes_type>()
```

<a id="sym-1697986"></a>

## boost::msm::front::euml::build_entry_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1537 · function

```
boost::msm::front::euml::build_entry_state(Expr1 const &,Expr2 const &)
```

AST · строки 1537–1542

```
1539 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1540 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1541 Возвращает entry_func_state<StateNameTag,ZoneIndex,entry_action,exit_action>()
```

<a id="sym-1697987"></a>

## boost::msm::front::euml::build_entry_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1555 · function

```
boost::msm::front::euml::build_entry_state(Expr1 const &)
```

AST · строки 1555–1559

```
1557 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1558 Возвращает entry_func_state<StateNameTag,ZoneIndex,entry_action,NoAction>()
```

<a id="sym-1697988"></a>

## boost::msm::front::euml::build_entry_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1569 · function

```
entry_func_state<StateNameTag,ZoneIndex,NoAction,NoAction> boost::msm::front::euml::build_entry_state()
```

AST · строки 1569–1572

```
1571 Возвращает entry_func_state<StateNameTag,ZoneIndex,NoAction,NoAction>()
```

<a id="sym-1697989"></a>

## boost::msm::front::euml::build_exit_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1592 · function

```
boost::msm::front::euml::build_exit_state(Event const &,Expr1 const &,Expr2 const &,Attr const &,Configure const &,BASE)
```

AST · строки 1592–1600

```
1594 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1595 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1596 Операция — typedef typename boost::result_of<BuildFlags(Configure)>::type flags_type;
1597 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1598 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1599 Возвращает exit_func_state<StateNameTag,Event,entry_action,exit_action,attributes_type,flags_type,deferred_type,BASE>()
```

<a id="sym-1697990"></a>

## boost::msm::front::euml::build_exit_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1619 · function

```
boost::msm::front::euml::build_exit_state(Event const &,Expr1 const &,Expr2 const &,Attr const &,Configure const &)
```

AST · строки 1619–1627

```
1621 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1622 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1623 Операция — typedef typename boost::result_of<BuildFlags(Configure)>::type flags_type;
1624 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1625 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1626 Возвращает exit_func_state<StateNameTag,Event,entry_action,exit_action,attributes_type,flags_type,deferred_type>()
```

<a id="sym-1697991"></a>

## boost::msm::front::euml::build_exit_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1644 · function

```
boost::msm::front::euml::build_exit_state(Event const &,Expr1 const &,Expr2 const &,Attr const &)
```

AST · строки 1644–1650

```
1646 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1647 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1648 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1649 Возвращает exit_func_state<StateNameTag,Event,entry_action,exit_action,attributes_type>()
```

<a id="sym-1697992"></a>

## boost::msm::front::euml::build_exit_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1666 · function

```
boost::msm::front::euml::build_exit_state(Event const &,Expr1 const &,Expr2 const &)
```

AST · строки 1666–1671

```
1668 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1669 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1670 Возвращает exit_func_state<StateNameTag,Event,entry_action,exit_action>()
```

<a id="sym-1697993"></a>

## boost::msm::front::euml::build_exit_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1684 · function

```
boost::msm::front::euml::build_exit_state(Event const &,Expr1 const &)
```

AST · строки 1684–1688

```
1686 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1687 Возвращает exit_func_state<StateNameTag,Event,entry_action,NoAction>()
```

<a id="sym-1697994"></a>

## boost::msm::front::euml::build_exit_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1698 · function

```
exit_func_state<StateNameTag,Event,NoAction,NoAction> boost::msm::front::euml::build_exit_state(Event const &)
```

AST · строки 1698–1701

```
1700 Возвращает exit_func_state<StateNameTag,Event,NoAction,NoAction>()
```

<a id="sym-1697995"></a>

## boost::msm::front::euml::build_explicit_entry_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1721 · function

```
boost::msm::front::euml::build_explicit_entry_state(Expr1 const &,Expr2 const &,Attr const &,Configure const &,BASE)
```

AST · строки 1721–1729

```
1723 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1724 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1725 Операция — typedef typename boost::result_of<BuildFlags(Configure)>::type flags_type;
1726 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1727 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1728 Возвращает explicit_entry_func_state<StateNameTag,ZoneIndex,entry_action,exit_action,attributes_type,flags_type,deferred_type,BASE>()
```

<a id="sym-1697996"></a>

## boost::msm::front::euml::build_explicit_entry_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1748 · function

```
boost::msm::front::euml::build_explicit_entry_state(Expr1 const &,Expr2 const &,Attr const &,Configure const &)
```

AST · строки 1748–1756

```
1750 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1751 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1752 Операция — typedef typename boost::result_of<BuildFlags(Configure)>::type flags_type;
1753 Операция — typedef typename boost::result_of<BuildDeferred(Configure)>::type deferred_type;
1754 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1755 Возвращает explicit_entry_func_state<StateNameTag,ZoneIndex,entry_action,exit_action,attributes_type,flags_type,deferred_type>()
```

<a id="sym-1697997"></a>

## boost::msm::front::euml::build_explicit_entry_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1773 · function

```
boost::msm::front::euml::build_explicit_entry_state(Expr1 const &,Expr2 const &,Attr const &)
```

AST · строки 1773–1779

```
1775 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1776 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1777 Операция — typedef typename boost::result_of<BuildAttributes(Attr)>::type attributes_type;
1778 Возвращает explicit_entry_func_state<StateNameTag,ZoneIndex,entry_action,exit_action,attributes_type>()
```

<a id="sym-1697998"></a>

## boost::msm::front::euml::build_explicit_entry_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1795 · function

```
boost::msm::front::euml::build_explicit_entry_state(Expr1 const &,Expr2 const &)
```

AST · строки 1795–1800

```
1797 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1798 Операция — typedef typename boost::result_of<ActionGrammar(Expr2)>::type exit_action;
1799 Возвращает explicit_entry_func_state<StateNameTag,ZoneIndex,entry_action,exit_action>()
```

<a id="sym-1697999"></a>

## boost::msm::front::euml::build_explicit_entry_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1813 · function

```
boost::msm::front::euml::build_explicit_entry_state(Expr1 const &)
```

AST · строки 1813–1817

```
1815 Операция — typedef typename boost::result_of<ActionGrammar(Expr1)>::type entry_action;
1816 Возвращает explicit_entry_func_state<StateNameTag,ZoneIndex,entry_action,NoAction>()
```

<a id="sym-1698000"></a>

## boost::msm::front::euml::build_explicit_entry_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/state_grammar.hpp, строка 1827 · function

```
explicit_entry_func_state<StateNameTag,ZoneIndex,NoAction,NoAction> boost::msm::front::euml::build_explicit_entry_state()
```

AST · строки 1827–1830

```
1829 Возвращает explicit_entry_func_state<StateNameTag,ZoneIndex,NoAction,NoAction>()
```

