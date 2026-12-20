# Записи 1698001–1699000

[По модулям](README.md) · [Предыдущий том](symbols-1698.md) · [Следующий том](symbols-1700.md)

<a id="sym-1698001"></a>

## boost::msm::front::euml::build_stt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/stt_grammar.hpp, строка 242 · function

```
boost::msm::front::euml::build_stt(Expr const &)
```

AST с фрагментами · строки 242–245

```
244 Возвращает typename boost::result_of<BuildStt(Expr)>::type()
```

<a id="sym-1698002"></a>

## boost::msm::front::euml::build_internal_stt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/stt_grammar.hpp, строка 273 · function

```
boost::msm::front::euml::build_internal_stt(Expr const &)
```

AST с фрагментами · строки 273–276

```
275 Возвращает typename boost::result_of<BuildInternalStt(Expr)>::type()
```

<a id="sym-1698003"></a>

## boost::msm::front::euml::BackInserter_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 102 · function

```
boost::msm::front::euml::BackInserter_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 102–105

```
104 Возвращает std::back_inserter(T()(evt,fsm,src,tgt))
```

<a id="sym-1698004"></a>

## boost::msm::front::euml::BackInserter_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 111 · function

```
boost::msm::front::euml::BackInserter_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 111–114

```
113 Возвращает std::back_inserter(T()(evt,fsm,state))
```

<a id="sym-1698005"></a>

## boost::msm::front::euml::BackInserter_Helper::BackInserter_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 120 · function

```
boost::msm::front::euml::BackInserter_Helper::BackInserter_Helper()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1698006"></a>

## boost::msm::front::euml::FrontInserter_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 157 · function

```
boost::msm::front::euml::FrontInserter_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 157–160

```
159 Возвращает std::front_inserter(T()(evt,fsm,src,tgt))
```

<a id="sym-1698007"></a>

## boost::msm::front::euml::FrontInserter_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 166 · function

```
boost::msm::front::euml::FrontInserter_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 166–169

```
168 Возвращает std::front_inserter(T()(evt,fsm,state))
```

<a id="sym-1698008"></a>

## boost::msm::front::euml::FrontInserter_Helper::FrontInserter_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 175 · function

```
boost::msm::front::euml::FrontInserter_Helper::FrontInserter_Helper()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1698009"></a>

## boost::msm::front::euml::Inserter_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 212 · function

```
boost::msm::front::euml::Inserter_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 212–215

```
214 Возвращает std::inserter(T()(evt,fsm,src,tgt),Pos()(evt,fsm,src,tgt))
```

<a id="sym-1698010"></a>

## boost::msm::front::euml::Inserter_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 221 · function

```
boost::msm::front::euml::Inserter_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 221–224

```
223 Возвращает std::inserter(T()(evt,fsm,state),Pos()(evt,fsm,state))
```

<a id="sym-1698011"></a>

## boost::msm::front::euml::Inserter_Helper::Inserter_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 230 · function

```
boost::msm::front::euml::Inserter_Helper::Inserter_Helper()
```

AST · строки 230–230

```
230 Пустое тело функции.
```

<a id="sym-1698012"></a>

## boost::msm::front::euml::Transform_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 270 · function

```
boost::msm::front::euml::Transform_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 270–274

```
272 Возвращает std::transform(Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt),Param3()(evt,fsm,src,tgt), Param4()(evt,fsm,src,tgt))
```

<a id="sym-1698013"></a>

## boost::msm::front::euml::Transform_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 280 · function

```
boost::msm::front::euml::Transform_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 280–284

```
282 Возвращает std::transform(Param1()(evt,fsm,state),Param2()(evt,fsm,state),Param3()(evt,fsm,state), Param4()(evt,fsm,state))
```

<a id="sym-1698014"></a>

## boost::msm::front::euml::Transform_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 309 · function

```
boost::msm::front::euml::Transform_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt) const
```

AST · строки 309–313

```
311 Возвращает std::transform (Param1()(evt,fsm,src,tgt),Param2()(evt,fsm,src,tgt),Param3()(evt,fsm,src,tgt), Param4()(evt,fsm,src,tgt),Param5()(evt,fsm,src,tgt))
```

<a id="sym-1698015"></a>

## boost::msm::front::euml::Transform_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 319 · function

```
boost::msm::front::euml::Transform_::operator ()(Event const & evt,FSM & fsm,STATE & state) const
```

AST · строки 319–323

```
321 Возвращает std::transform (Param1()(evt,fsm,state),Param2()(evt,fsm,state),Param3()(evt,fsm,state), Param4()(evt,fsm,state),Param5()(evt,fsm,state))
```

<a id="sym-1698016"></a>

## boost::msm::front::euml::Transform_Helper::Transform_Helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/euml/transformation.hpp, строка 328 · function

```
boost::msm::front::euml::Transform_Helper::Transform_Helper()
```

AST · строки 328–328

```
328 Пустое тело функции.
```

<a id="sym-1698017"></a>

## boost::msm::front::Row::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 71 · function

```
::boost::msm::back::HandledEnum boost::msm::front::Row::action_call(FSM & fsm,EVT & evt,SourceState & src,TargetState & tgt,AllStates &)
```

AST · строки 71–76

```
74 Вызывает Action()(evt,fsm,src,tgt)
75 Возвращает get_functor_return_value<Action>::value
```

<a id="sym-1698018"></a>

## boost::msm::front::Row::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 78 · function

```
bool boost::msm::front::Row::guard_call(FSM & fsm,EVT & evt,SourceState & src,TargetState & tgt,AllStates &)
```

AST · строки 78–82

```
81 Возвращает Guard()(evt,fsm,src,tgt)
```

<a id="sym-1698019"></a>

## boost::msm::front::Row::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 107 · function

```
::boost::msm::back::HandledEnum boost::msm::front::Row::action_call(FSM & fsm,EVT & evt,SourceState & src,TargetState & tgt,AllStates &)
```

AST · строки 107–112

```
110 Вызывает Action()(evt,fsm,src,tgt)
111 Возвращает get_functor_return_value<Action>::value
```

<a id="sym-1698020"></a>

## boost::msm::front::Row::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 125 · function

```
bool boost::msm::front::Row::guard_call(FSM & fsm,EVT & evt,SourceState & src,TargetState & tgt,AllStates &)
```

AST · строки 125–129

```
128 Возвращает Guard()(evt,fsm,src,tgt)
```

<a id="sym-1698021"></a>

## boost::msm::front::Row::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 143 · function

```
::boost::msm::back::HandledEnum boost::msm::front::Row::action_call(FSM & fsm,EVT & evt,SourceState & src,TargetState & tgt,AllStates &)
```

AST · строки 143–148

```
146 Вызывает Action()(evt,fsm,src,tgt)
147 Возвращает get_functor_return_value<Action>::value
```

<a id="sym-1698022"></a>

## boost::msm::front::Row::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 161 · function

```
bool boost::msm::front::Row::guard_call(FSM & fsm,EVT & evt,SourceState & src,TargetState & tgt,AllStates &)
```

AST · строки 161–165

```
164 Возвращает Guard()(evt,fsm,src,tgt)
```

<a id="sym-1698023"></a>

## boost::msm::front::Row::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 178 · function

```
::boost::msm::back::HandledEnum boost::msm::front::Row::action_call(FSM & fsm,EVT & evt,SourceState & src,TargetState & tgt,AllStates &)
```

AST · строки 178–183

```
181 Вызывает Action()(evt,fsm,src,tgt)
182 Возвращает get_functor_return_value<Action>::value
```

<a id="sym-1698024"></a>

## boost::msm::front::Row::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 185 · function

```
bool boost::msm::front::Row::guard_call(FSM & fsm,EVT & evt,SourceState & src,TargetState & tgt,AllStates &)
```

AST · строки 185–189

```
188 Возвращает Guard()(evt,fsm,src,tgt)
```

<a id="sym-1698025"></a>

## boost::msm::front::Internal::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 217 · function

```
::boost::msm::back::HandledEnum boost::msm::front::Internal::action_call(FSM & fsm,EVT & evt,SourceState & src,TargetState & tgt,AllStates &)
```

AST · строки 217–222

```
220 Вызывает Action()(evt,fsm,src,tgt)
221 Возвращает get_functor_return_value<Action>::value
```

<a id="sym-1698026"></a>

## boost::msm::front::Internal::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 224 · function

```
bool boost::msm::front::Internal::guard_call(FSM & fsm,EVT & evt,SourceState & src,TargetState & tgt,AllStates &)
```

AST · строки 224–228

```
227 Возвращает Guard()(evt,fsm,src,tgt)
```

<a id="sym-1698027"></a>

## boost::msm::front::Internal::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 240 · function

```
::boost::msm::back::HandledEnum boost::msm::front::Internal::action_call(FSM & fsm,EVT & evt,SourceState & src,TargetState & tgt,AllStates &)
```

AST · строки 240–245

```
243 Вызывает Action()(evt,fsm,src,tgt)
244 Возвращает get_functor_return_value<Action>::value
```

<a id="sym-1698028"></a>

## boost::msm::front::Internal::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 256 · function

```
bool boost::msm::front::Internal::guard_call(FSM & fsm,EVT & evt,SourceState & src,TargetState & tgt,AllStates &)
```

AST · строки 256–260

```
259 Возвращает Guard()(evt,fsm,src,tgt)
```

<a id="sym-1698029"></a>

## boost::msm::front::ActionSequence_::Call::Call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 296 · function

```
boost::msm::front::ActionSequence_::Call::Call(EVT & evt,FSM & fsm,STATE & state)
```

AST · строки 296–297

```
296 Инициализирует — : evt_(evt),fsm_(fsm),state_(state)
297 Пустое тело функции.
```

<a id="sym-1698030"></a>

## boost::msm::front::ActionSequence_::Call::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 299 · function

```
void boost::msm::front::ActionSequence_::Call::operator ()(::boost::msm::wrap<FCT> const &)
```

AST · строки 299–302

```
301 Вызывает FCT()(evt_,fsm_,state_)
```

<a id="sym-1698031"></a>

## boost::msm::front::ActionSequence_::Call2::Call2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 316 · function

```
boost::msm::front::ActionSequence_::Call2::Call2(EVT & evt,FSM & fsm,SourceState & src,TargetState & tgt)
```

AST · строки 316–317

```
316 Инициализирует — : evt_(evt),fsm_(fsm),src_(src),tgt_(tgt)
317 Пустое тело функции.
```

<a id="sym-1698032"></a>

## boost::msm::front::ActionSequence_::Call2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 319 · function

```
void boost::msm::front::ActionSequence_::Call2::operator ()(::boost::msm::wrap<FCT> const &)
```

AST · строки 319–322

```
321 Вызывает FCT()(evt_,fsm_,src_,tgt_)
```

<a id="sym-1698033"></a>

## boost::msm::front::ActionSequence_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 333 · function

```
void boost::msm::front::ActionSequence_::operator ()(EVT & evt,FSM & fsm,STATE & state)
```

AST · строки 333–337

```
335 Вызывает mpl::for_each<Sequence,boost::msm::wrap< ::boost::mpl::placeholders::_1> > (Call<EVT,FSM,STATE>(evt,fsm,state))
```

<a id="sym-1698034"></a>

## boost::msm::front::ActionSequence_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 339 · function

```
void boost::msm::front::ActionSequence_::operator ()(EVT & evt,FSM & fsm,SourceState & src,TargetState & tgt)
```

AST · строки 339–343

```
341 Вызывает mpl::for_each<Sequence,boost::msm::wrap< ::boost::mpl::placeholders::_1> > (Call2<EVT,FSM,SourceState,TargetState>(evt,fsm,src,tgt))
```

<a id="sym-1698035"></a>

## boost::msm::front::Defer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/functor_row.hpp, строка 352 · function

```
void boost::msm::front::Defer::operator ()(EVT & evt,FSM & fsm,SourceState &,TargetState &) const
```

Передаёт управление fsm.defer_event с аргументами evt. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает fsm.defer_event(evt)
```

<a id="sym-1698036"></a>

## boost::msm::front::a_internal::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/internal_row.hpp, строка 33 · function

```
::boost::msm::back::HandledEnum boost::msm::front::a_internal::action_call(FSM & fsm,Event const & evt,SourceState & src,TargetState & tgt,AllStates & all_states)
```

AST · строки 33–41

```
37 Вызывает ::boost::msm::front::detail::row2_action_helper<CalledForAction,Event,action>::call_helper (fsm,evt,src,tgt,all_states, ::boost::mpl::bool_< ::boost::is_base_of<CalledForAction,FSM>::type::value>())
40 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1698037"></a>

## boost::msm::front::internal::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/internal_row.hpp, строка 56 · function

```
::boost::msm::back::HandledEnum boost::msm::front::internal::action_call(FSM & fsm,Event const & evt,SourceState & src,TargetState & tgt,AllStates & all_states)
```

AST · строки 56–64

```
60 Вызывает ::boost::msm::front::detail::row2_action_helper<CalledForAction,Event,action>::call_helper (fsm,evt,src,tgt,all_states, ::boost::mpl::bool_< ::boost::is_base_of<CalledForAction,FSM>::type::value>())
63 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1698038"></a>

## boost::msm::front::internal::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/internal_row.hpp, строка 66 · function

```
bool boost::msm::front::internal::guard_call(FSM & fsm,Event const & evt,SourceState & src,TargetState & tgt,AllStates & all_states)
```

AST · строки 66–73

```
70 Возвращает ::boost::msm::front::detail::row2_guard_helper<CalledForGuard,Event,guard>::call_helper (fsm,evt,src,tgt,all_states, ::boost::mpl::bool_< ::boost::is_base_of<CalledForGuard,FSM>::type::value>())
```

<a id="sym-1698039"></a>

## boost::msm::front::g_internal::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/internal_row.hpp, строка 85 · function

```
bool boost::msm::front::g_internal::guard_call(FSM & fsm,Event const & evt,SourceState & src,TargetState & tgt,AllStates & all_states)
```

AST · строки 85–92

```
89 Возвращает ::boost::msm::front::detail::row2_guard_helper<CalledForGuard,Event,guard>::call_helper (fsm,evt,src,tgt,all_states, ::boost::mpl::bool_< ::boost::is_base_of<CalledForGuard,FSM>::type::value>())
```

<a id="sym-1698040"></a>

## boost::msm::front::Or_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/operator.hpp, строка 23 · function

```
bool boost::msm::front::Or_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt)
```

AST · строки 23–26

```
25 Возвращает (T1()(evt,fsm,src,tgt) || T2()(evt,fsm,src,tgt))
```

<a id="sym-1698041"></a>

## boost::msm::front::Or_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/operator.hpp, строка 28 · function

```
bool boost::msm::front::Or_::operator ()(Event const & evt,FSM & fsm,STATE & state)
```

AST · строки 28–31

```
30 Возвращает (T1()(evt,fsm,state) || T2()(evt,fsm,state))
```

<a id="sym-1698042"></a>

## boost::msm::front::And_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/operator.hpp, строка 37 · function

```
bool boost::msm::front::And_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt)
```

AST · строки 37–40

```
39 Возвращает (T1()(evt,fsm,src,tgt) && T2()(evt,fsm,src,tgt))
```

<a id="sym-1698043"></a>

## boost::msm::front::And_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/operator.hpp, строка 42 · function

```
bool boost::msm::front::And_::operator ()(Event const & evt,FSM & fsm,STATE & state)
```

AST · строки 42–45

```
44 Возвращает (T1()(evt,fsm,state) && T2()(evt,fsm,state))
```

<a id="sym-1698044"></a>

## boost::msm::front::Not_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/operator.hpp, строка 51 · function

```
bool boost::msm::front::Not_::operator ()(EVT const & evt,FSM & fsm,SourceState & src,TargetState & tgt)
```

AST · строки 51–54

```
53 Возвращает !(T1()(evt,fsm,src,tgt))
```

<a id="sym-1698045"></a>

## boost::msm::front::Not_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/operator.hpp, строка 56 · function

```
bool boost::msm::front::Not_::operator ()(Event const & evt,FSM & fsm,STATE & state)
```

AST · строки 56–59

```
58 Возвращает !(T1()(evt,fsm,state))
```

<a id="sym-1698046"></a>

## boost::msm::front::puml::State::on_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 65 · function

```
void boost::msm::front::puml::State::on_entry(Event & evt,FSM & fsm)
```

AST с фрагментами · строки 65–83

```
67 Вызывает boost::fusion::for_each(Entries{}, [&](auto action_guard_pair) { if constexpr ( std::is_same_v<typename decltype(action_guard_pair)::second,boost::msm::front::none>) { typename decltype(action_guard_pair)::first{}(evt, fsm, *this, *this); } else { if (typename decltype(action_guard_pair)::second{}(evt, fsm, *this, *this)) { typename decltype(action_guard_pair)::first{}(evt, fsm, *this, *this); } } })
```

<a id="sym-1698047"></a>

## boost::msm::front::puml::State::on_entry::__anon4a22a0df0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 69 · function

```
boost::msm::front::puml::State::on_entry::__anon4a22a0df0102(auto action_guard_pair)
```

Лямбда AST с фрагментами · строки 69–82

```
68 Захват лямбды — [&]
70 Если ( std::is_same_v<typename decltype(action_guard_pair)::second,boost::msm::front::none>)
73   Операция — typename decltype(action_guard_pair)::first
73   Операция — (evt, fsm, *this, *this)
75 Иначе
77   Фрагмент с неоднозначным синтаксисом — if (typename decltype(action_guard_pair)::second
77   Фрагмент с неоднозначным синтаксисом — (evt, fsm, *this, *this))
79   Операция — typename decltype(action_guard_pair)::first
79   Операция — (evt, fsm, *this, *this)
```

<a id="sym-1698048"></a>

## boost::msm::front::puml::State::on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 85 · function

```
void boost::msm::front::puml::State::on_exit(Event & evt,FSM & fsm)
```

AST с фрагментами · строки 85–103

```
87 Вызывает boost::fusion::for_each(Exits{}, [&](auto action_guard_pair) { if constexpr ( std::is_same_v<typename decltype(action_guard_pair)::second, boost::msm::front::none>) { typename decltype(action_guard_pair)::first{}(evt, fsm, *this, *this); } else { if (typename decltype(action_guard_pair)::second{}(evt, fsm, *this, *this)) { typename decltype(action_guard_pair)::first{}(evt, fsm, *this, *this); } } })
```

<a id="sym-1698049"></a>

## boost::msm::front::puml::State::on_exit::__anon4a22a0df0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 89 · function

```
boost::msm::front::puml::State::on_exit::__anon4a22a0df0202(auto action_guard_pair)
```

Лямбда AST с фрагментами · строки 89–102

```
88 Захват лямбды — [&]
90 Если ( std::is_same_v<typename decltype(action_guard_pair)::second, boost::msm::front::none>)
93   Операция — typename decltype(action_guard_pair)::first
93   Операция — (evt, fsm, *this, *this)
95 Иначе
97   Фрагмент с неоднозначным синтаксисом — if (typename decltype(action_guard_pair)::second
97   Фрагмент с неоднозначным синтаксисом — (evt, fsm, *this, *this))
99   Операция — typename decltype(action_guard_pair)::first
99   Операция — (evt, fsm, *this, *this)
```

<a id="sym-1698050"></a>

## boost::msm::front::puml::detail::crc32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 190 · function

```
std::uint32_t boost::msm::front::puml::detail::crc32(std::string_view str)
```

AST · строки 190–196

```
192 Объявляет — std::uint32_t crc = 0xffffffff;
193 Перебор — for (auto c : str)
194   Записывает в crc значение (crc >> 8) ^ boost::msm::front::puml::detail::crc_table[(crc ^ c) & 0xff]
195 Возвращает crc ^ 0xffffffff
```

<a id="sym-1698051"></a>

## boost::msm::front::puml::detail::cleanup_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 199 · function

```
std::string_view boost::msm::front::puml::detail::cleanup_token(const std::string_view & str)
```

AST · строки 199–212

```
201 Объявляет — auto first_not_whitespace = str.find_first_not_of("- \t");
202 Объявляет — auto last_not_whitespace = str.find_last_not_of("- \t");
203 Если (first_not_whitespace != std::string::npos && last_not_whitespace != std::string::npos)
206   Возвращает str.substr(first_not_whitespace, last_not_whitespace - first_not_whitespace + 1)
208 Иначе
210   Возвращает std::string_view{}
```

<a id="sym-1698052"></a>

## boost::msm::front::puml::detail::parse_guards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 226 · function

```
boost::msm::front::puml::detail::Transition boost::msm::front::puml::detail::parse_guards(std::string_view part)
```

AST · строки 226–238

```
228 Объявляет — boost::msm::front::puml::detail::Transition res;
229 Объявляет — auto start_pos = part.find("[");
230 Объявляет — auto end_pos = part.find("]");
232 Если (start_pos != std::string::npos && end_pos != std::string::npos)
234   Операция — ++start_pos
235   Записывает в res.guard значение boost::msm::front::puml::detail::cleanup_token(part.substr(start_pos, end_pos - start_pos))
237 Возвращает res
```

<a id="sym-1698053"></a>

## boost::msm::front::puml::detail::parse_row_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 242 · function

```
boost::msm::front::puml::detail::Transition boost::msm::front::puml::detail::parse_row_right(std::string_view part)
```

AST · строки 242–290

```
244 Объявляет — auto action_pos = part.find("/");
245 Объявляет — auto guard_pos = part.find("[");
246 Объявляет — auto evt_pos = part.find(":");
247 Объявляет — auto internal_pos = part.find("-");
248 Объявляет — bool is_internal_transition = internal_pos != std::string::npos && internal_pos > evt_pos && internal_pos <= action_pos && internal_pos <= guard_pos;
250 Объявляет — auto start_event_name_pos = (internal_pos == std::string::npos) ? evt_pos : internal_pos;
252 Объявляет — boost::msm::front::puml::detail::Transition res;
255 Если (evt_pos != std::string::npos && !is_internal_transition)
257   Записывает в res.target значение boost::msm::front::puml::detail::cleanup_token(part.substr(0, evt_pos))
259 Иначе
259   Если (!is_internal_transition)
261     Записывает в res.target значение boost::msm::front::puml::detail::cleanup_token(part)
264 Если (action_pos == std::string::npos && guard_pos == std::string::npos)
266   Записывает в res.event значение boost::msm::front::puml::detail::cleanup_token(part.substr(start_event_name_pos + 1))
268 Иначе
270   Объявляет — auto length = std::min(action_pos, guard_pos) > 1 + start_event_name_pos ? std::min(action_pos, guard_pos) - 1 - start_event_name_pos : 0;
273   Записывает в res.event значение boost::msm::front::puml::detail::cleanup_token(part.substr(start_event_name_pos + 1, length))
277 Если (action_pos != std::string::npos && guard_pos != std::string::npos)
279   Записывает в res.action значение boost::msm::front::puml::detail::cleanup_token(part.substr(action_pos + 1, guard_pos - 1 - action_pos))
281 Иначе
281   Если (action_pos != std::string::npos)
284     Записывает в res.action значение boost::msm::front::puml::detail::cleanup_token(part.substr(action_pos + 1))
287 Записывает в res.guard значение boost::msm::front::puml::detail::parse_guards( boost::msm::front::puml::detail::cleanup_token(part)).guard
289 Возвращает res
```

<a id="sym-1698054"></a>

## boost::msm::front::puml::detail::parse_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 292 · function

```
boost::msm::front::puml::detail::Transition boost::msm::front::puml::detail::parse_row(std::string_view row)
```

AST · строки 292–320

```
294 Объявляет — auto arrow_pos = row.find("->");
295 Объявляет — auto puml_event_pos = row.find(":");
296 Объявляет — auto left = row.substr(0, arrow_pos);
297 Объявляет — auto right = row.substr(arrow_pos + 2);
299 Если (puml_event_pos != std::string::npos)
301   Возвращает boost::msm::front::puml::detail::Transition{ boost::msm::front::puml::detail::cleanup_token(left), boost::msm::front::puml::detail::parse_row_right(right).target, boost::msm::front::puml::detail::parse_row_right(right).event, boost::msm::front::puml::detail::parse_row_right(right).guard, boost::msm::front::puml::detail::parse_row_right(right).action }
308 Иначе
308   Если (arrow_pos != std::string::npos)
311     Возвращает boost::msm::front::puml::detail::Transition{ boost::msm::front::puml::detail::cleanup_token(left), boost::msm::front::puml::detail::cleanup_token(right), std::string_view{}, std::string_view{}, std::string_view{} }
319 Возвращает boost::msm::front::puml::detail::Transition{}
```

<a id="sym-1698055"></a>

## boost::msm::front::puml::detail::count_transitions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 323 · function

```
int boost::msm::front::puml::detail::count_transitions(std::string_view s)
```

AST · строки 323–335

```
326 Объявляет — int occurrences = 0;
327 Объявляет — std::string::size_type pos = 0;
328 Объявляет — auto target = "->";
329 Цикл с условием — while ((pos = s.find(target, pos)) != std::string::npos)
331   Операция — ++occurrences
332   Обновляет pos операцией += с 2
334 Возвращает occurrences
```

<a id="sym-1698056"></a>

## boost::msm::front::puml::detail::count_inits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 336 · function

```
int boost::msm::front::puml::detail::count_inits(std::string_view s,std::size_t occurrences=0)
```

AST · строки 336–349

```
338 Объявляет — auto target = "[*]";
339 Объявляет — auto star_pos = s.find(target);
340 Объявляет — auto endl_after_pos = s.find("\n", star_pos);
341 Объявляет — auto arrow_after_pos = s.find("->", star_pos);
342 Если (star_pos != std::string::npos && star_pos < arrow_after_pos && arrow_after_pos < endl_after_pos)
346   Возвращает count_inits(s.substr(endl_after_pos), occurrences + 1)
348 Возвращает occurrences
```

<a id="sym-1698057"></a>

## boost::msm::front::puml::detail::count_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 350 · function

```
int boost::msm::front::puml::detail::count_actions(std::string_view s)
```

AST · строки 350–365

```
352 Объявляет — int occurrences = 0;
353 Если (!s.empty())
355   Записывает в occurrences значение 1
357 Объявляет — std::string::size_type pos = 0;
358 Объявляет — auto target = ",";
359 Цикл с условием — while ((pos = s.find(target, pos)) != std::string::npos)
361   Операция — ++occurrences
362   Обновляет pos операцией += с 1
364 Возвращает occurrences
```

<a id="sym-1698058"></a>

## boost::msm::front::puml::detail::parse_stt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 369 · function

```
auto boost::msm::front::puml::detail::parse_stt(std::string_view stt)
```

AST · строки 369–395

```
371 Объявляет — auto prev_pos = std::string::size_type(0);
372 Объявляет — auto pos = std::string::size_type(0);
373 Объявляет — auto trans_cpt = 0;
374 Тело цикла — do
376   Записывает в pos значение stt.find("\n", prev_pos)
377   Объявляет — auto transition_symbol = stt.find("->", prev_pos);
378   Объявляет — auto init_symbol = stt.find("[*]", prev_pos);
379   Если (init_symbol < pos || transition_symbol >= pos)
381     Записывает в prev_pos значение pos + 1
383   Иначе
385     Если (trans_cpt == t)
387       Возвращает boost::msm::front::puml::detail::parse_row(stt.substr(prev_pos, pos - prev_pos))
389     Записывает в prev_pos значение pos + 1
390     Операция — ++trans_cpt
374 Условие продолжения — (pos != std::string::npos)
394 Возвращает boost::msm::front::puml::detail::Transition{}
```

<a id="sym-1698059"></a>

## boost::msm::front::puml::detail::parse_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 398 · function

```
auto boost::msm::front::puml::detail::parse_action(std::string_view actions)
```

AST · строки 398–416

```
401 Объявляет — auto prev_pos = std::string::size_type(0);
402 Объявляет — auto pos = std::string::size_type(0);
403 Объявляет — auto action_cpt = 0;
404 Тело цикла — do
406   Записывает в pos значение actions.find(",", prev_pos)
407   Если (action_cpt == a)
409     Возвращает boost::msm::front::puml::detail::cleanup_token(actions.substr(prev_pos, pos - prev_pos))
411   Операция — ++action_cpt
412   Записывает в prev_pos значение pos + 1
404 Условие продолжения — (pos != std::string::npos)
415 Возвращает std::string_view{}
```

<a id="sym-1698060"></a>

## boost::msm::front::puml::detail::parse_inits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 421 · function

```
auto boost::msm::front::puml::detail::parse_inits(std::string_view stt)
```

AST · строки 421–448

```
425 Объявляет — auto prev_pos = std::string::size_type(0);
426 Объявляет — auto pos = std::string::size_type(0);
427 Объявляет — auto trans_cpt = 0;
428 Тело цикла — do
430   Записывает в pos значение stt.find("\n", prev_pos)
431   Объявляет — auto init_symbol = stt.find("[*]", prev_pos);
432   Если (pos > init_symbol)
434     Объявляет — auto init_symbol2 = stt.find("->", init_symbol);
435     Если (pos > init_symbol2)
437       Если (trans_cpt == t)
439         Возвращает cleanup_token(stt.substr(init_symbol2 + 2, pos - init_symbol2 - 2))
441       Операция — ++trans_cpt
444   Записывает в prev_pos значение pos + 1
428 Условие продолжения — (pos != std::string::npos)
447 Возвращает std::string_view{}
```

<a id="sym-1698061"></a>

## boost::msm::front::puml::by_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 451 · function

```
std::uint32_t boost::msm::front::puml::by_name(std::string_view str)
```

AST · строки 451–454

```
453 Возвращает boost::msm::front::puml::detail::crc32(str) ^ 0xFFFFFFFF
```

<a id="sym-1698062"></a>

## boost::msm::front::puml::detail::parse_guard_simple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 491 · function

```
auto boost::msm::front::puml::detail::parse_guard_simple(Func guard_func)
```

AST с фрагментами · строки 491–575

```
493 Объявляет — constexpr auto and_pos = guard_func().find("&&");
494 Объявляет — constexpr auto or_pos = guard_func().find("||");
495 Объявляет — constexpr auto not_pos = guard_func().find("!");
496 Объявляет — constexpr auto parens_begin_pos = guard_func().find("(");
497 Объявляет — constexpr auto parens_end_pos = guard_func().find(")");
498 Объявляет — constexpr auto last_and_pos = guard_func().find("&&", parens_end_pos);
499 Объявляет — constexpr auto last_or_pos = guard_func().find("||", parens_end_pos);
502 Если (parens_begin_pos != std::string::npos && parens_end_pos != std::string::npos && last_or_pos != std::string::npos && parens_end_pos < last_or_pos)
505   Возвращает boost::msm::front::Or_< decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(0, last_or_pos)); })), decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(last_or_pos + 2)); })) > {}
511 Иначе
511   Если (parens_begin_pos != std::string::npos && parens_end_pos != std::string::npos && last_and_pos != std::string::npos && parens_end_pos < last_and_pos)
514     Возвращает boost::msm::front::And_< decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(0, last_and_pos)); })), decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(last_and_pos + 2)); })) > {}
520   Иначе
520     Если (parens_begin_pos != std::string::npos && parens_end_pos != std::string::npos && or_pos != std::string::npos && or_pos < and_pos && or_pos < parens_begin_pos)
523       Возвращает boost::msm::front::Or_< decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(0, or_pos)); })), decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(or_pos + 2)); })) > {}
529     Иначе
529       Если (parens_begin_pos != std::string::npos && parens_end_pos != std::string::npos && and_pos != std::string::npos && and_pos < or_pos && and_pos < parens_begin_pos)
532         Возвращает boost::msm::front::And_< decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(0, and_pos)); })), decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(and_pos + 2)); })) > {}
538       Иначе
538         Если (parens_begin_pos != std::string::npos && parens_end_pos != std::string::npos && not_pos != std::string::npos && not_pos < parens_begin_pos)
541           Возвращает boost::msm::front::Not_<decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(not_pos + 1)); })) > {}
544         Иначе
544           Если (parens_begin_pos != std::string::npos && parens_end_pos != std::string::npos)
546             Возвращает boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(parens_begin_pos + 1, parens_end_pos - (parens_begin_pos + 1))); })
549           Иначе
549             Если (and_pos == std::string::npos && or_pos == std::string::npos && not_pos == std::string::npos)
551               Возвращает typename boost::msm::front::puml::convert_to_msm_names < Guard <by_name(guard_func())> >::type{}
554             Иначе
554               Если (or_pos != std::string::npos)
556                 Возвращает boost::msm::front::Or_< decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(0, or_pos)); })), decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(or_pos + 2)); })) > {}
562               Иначе
562                 Если (and_pos != std::string::npos)
564                   Возвращает boost::msm::front::And_< decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(0, and_pos)); })), decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(and_pos + 2)); })) > {}
570                 Иначе
572                   Возвращает boost::msm::front::Not_<decltype(boost::msm::front::puml::detail::parse_guard_simple( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(not_pos + 1)); })) > {}
```

<a id="sym-1698063"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 507 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0302()
```

Лямбда AST · строки 507–507

```
507 Захват лямбды — [=]
507 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(0, last_or_pos))
```

<a id="sym-1698064"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 509 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0402()
```

Лямбда AST · строки 509–509

```
509 Захват лямбды — [=]
509 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(last_or_pos + 2))
```

<a id="sym-1698065"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 516 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0502()
```

Лямбда AST · строки 516–516

```
516 Захват лямбды — [=]
516 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(0, last_and_pos))
```

<a id="sym-1698066"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 518 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0602()
```

Лямбда AST · строки 518–518

```
518 Захват лямбды — [=]
518 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(last_and_pos + 2))
```

<a id="sym-1698067"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 525 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0702()
```

Лямбда AST · строки 525–525

```
525 Захват лямбды — [=]
525 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(0, or_pos))
```

<a id="sym-1698068"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 527 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0802()
```

Лямбда AST · строки 527–527

```
527 Захват лямбды — [=]
527 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(or_pos + 2))
```

<a id="sym-1698069"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 534 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0902()
```

Лямбда AST · строки 534–534

```
534 Захват лямбды — [=]
534 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(0, and_pos))
```

<a id="sym-1698070"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 536 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0a02()
```

Лямбда AST · строки 536–536

```
536 Захват лямбды — [=]
536 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(and_pos + 2))
```

<a id="sym-1698071"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 542 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0b02()
```

Лямбда AST · строки 542–542

```
542 Захват лямбды — [=]
542 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(not_pos + 1))
```

<a id="sym-1698072"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 547 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0c02()
```

Лямбда AST · строки 547–547

```
547 Захват лямбды — [=]
547 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(parens_begin_pos + 1, parens_end_pos - (parens_begin_pos + 1)))
```

<a id="sym-1698073"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 558 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0d02()
```

Лямбда AST · строки 558–558

```
558 Захват лямбды — [=]
558 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(0, or_pos))
```

<a id="sym-1698074"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 560 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0e02()
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — [=]
560 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(or_pos + 2))
```

<a id="sym-1698075"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0f02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 566 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df0f02()
```

Лямбда AST · строки 566–566

```
566 Захват лямбды — [=]
566 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(0, and_pos))
```

<a id="sym-1698076"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df1002

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 568 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df1002()
```

Лямбда AST · строки 568–568

```
568 Захват лямбды — [=]
568 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(and_pos + 2))
```

<a id="sym-1698077"></a>

## boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df1102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 573 · function

```
boost::msm::front::puml::detail::parse_guard_simple::__anon4a22a0df1102()
```

Лямбда AST · строки 573–573

```
573 Захват лямбды — [=]
573 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(not_pos + 1))
```

<a id="sym-1698078"></a>

## boost::msm::front::puml::detail::parse_guard_advanced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 577 · function

```
auto boost::msm::front::puml::detail::parse_guard_advanced(Func guard_func)
```

AST с фрагментами · строки 577–618

```
579 Объявляет — constexpr auto and_pos = guard_func().find("And(");
580 Объявляет — constexpr auto or_pos = guard_func().find("Or(");
581 Объявляет — constexpr auto not_pos = guard_func().find("Not(");
583 Если (and_pos == std::string::npos && or_pos == std::string::npos && not_pos == std::string::npos)
585   Возвращает typename boost::msm::front::puml::convert_to_msm_names < Guard <by_name(guard_func())> >::type{}
588 Иначе
588   Если (or_pos != std::string::npos)
590     Объявляет — constexpr auto comma_pos = guard_func().find(",", or_pos);
591     Объявляет — constexpr auto endparens_pos = guard_func().find(")", or_pos);
592     Возвращает boost::msm::front::Or_< decltype(boost::msm::front::puml::detail::parse_guard_advanced( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(or_pos + 3, comma_pos - (or_pos + 3))); })), decltype(boost::msm::front::puml::detail::parse_guard_advanced( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(comma_pos + 1, endparens_pos - (comma_pos + 1))); })) > {}
599   Иначе
599     Если (and_pos != std::string::npos)
601       Объявляет — constexpr auto comma_pos = guard_func().find(",", and_pos);
602       Объявляет — constexpr auto endparens_pos = guard_func().find(")", and_pos);
603       Возвращает boost::msm::front::And_< decltype(boost::msm::front::puml::detail::parse_guard_advanced( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(and_pos + 4, comma_pos - (and_pos + 4))); })), decltype(boost::msm::front::puml::detail::parse_guard_advanced( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(comma_pos + 1, endparens_pos - (comma_pos + 1))); })) > {}
610     Иначе
612       Объявляет — constexpr auto endparens_pos = guard_func().find(")", not_pos);
613       Возвращает boost::msm::front::Not_< decltype(boost::msm::front::puml::detail::parse_guard_advanced( [=]() {return boost::msm::front::puml::detail::cleanup_token(guard_func().substr(not_pos + 4, endparens_pos - (not_pos + 4))); })) > {}
```

<a id="sym-1698079"></a>

## boost::msm::front::puml::detail::parse_guard_advanced::__anon4a22a0df1202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 594 · function

```
boost::msm::front::puml::detail::parse_guard_advanced::__anon4a22a0df1202()
```

Лямбда AST · строки 594–594

```
594 Захват лямбды — [=]
594 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(or_pos + 3, comma_pos - (or_pos + 3)))
```

<a id="sym-1698080"></a>

## boost::msm::front::puml::detail::parse_guard_advanced::__anon4a22a0df1302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 596 · function

```
boost::msm::front::puml::detail::parse_guard_advanced::__anon4a22a0df1302()
```

Лямбда AST · строки 596–596

```
596 Захват лямбды — [=]
596 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(comma_pos + 1, endparens_pos - (comma_pos + 1)))
```

<a id="sym-1698081"></a>

## boost::msm::front::puml::detail::parse_guard_advanced::__anon4a22a0df1402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 605 · function

```
boost::msm::front::puml::detail::parse_guard_advanced::__anon4a22a0df1402()
```

Лямбда AST · строки 605–605

```
605 Захват лямбды — [=]
605 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(and_pos + 4, comma_pos - (and_pos + 4)))
```

<a id="sym-1698082"></a>

## boost::msm::front::puml::detail::parse_guard_advanced::__anon4a22a0df1502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 607 · function

```
boost::msm::front::puml::detail::parse_guard_advanced::__anon4a22a0df1502()
```

Лямбда AST · строки 607–607

```
607 Захват лямбды — [=]
607 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(comma_pos + 1, endparens_pos - (comma_pos + 1)))
```

<a id="sym-1698083"></a>

## boost::msm::front::puml::detail::parse_guard_advanced::__anon4a22a0df1602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 615 · function

```
boost::msm::front::puml::detail::parse_guard_advanced::__anon4a22a0df1602()
```

Лямбда AST · строки 615–615

```
615 Захват лямбды — [=]
615 Возвращает boost::msm::front::puml::detail::cleanup_token(guard_func().substr(not_pos + 4, endparens_pos - (not_pos + 4)))
```

<a id="sym-1698084"></a>

## boost::msm::front::puml::detail::parse_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 621 · function

```
auto boost::msm::front::puml::detail::parse_guard(Func guard_func)
```

AST · строки 621–633

```
623 Если (guard_func().find("And(") != std::string::npos || guard_func().find("Or(") != std::string::npos || guard_func().find("Not(") != std::string::npos)
627   Возвращает boost::msm::front::puml::detail::parse_guard_advanced(guard_func)
629 Иначе
631   Возвращает boost::msm::front::puml::detail::parse_guard_simple(guard_func)
```

<a id="sym-1698085"></a>

## boost::msm::front::puml::detail::count_terminates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 635 · function

```
int boost::msm::front::puml::detail::count_terminates(std::string_view s,std::size_t occurrences=0)
```

AST · строки 635–653

```
637 Если (s.empty())
638   Возвращает occurrences
639 Объявляет — auto star_pos = s.find("[*]");
640 Объявляет — auto arrow_pos = s.rfind("->", star_pos);
641 Объявляет — auto endl_before_pos = s.rfind("\n", star_pos);
642 Если (star_pos != std::string::npos && arrow_pos != std::string::npos && arrow_pos > endl_before_pos )
646   Возвращает count_terminates(s.substr(star_pos + 3), occurrences + 1)
648 Иначе
648   Если (star_pos != std::string::npos)
650     Возвращает count_terminates(s.substr(star_pos + 3), occurrences)
652 Возвращает occurrences
```

<a id="sym-1698086"></a>

## boost::msm::front::puml::detail::parse_terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 656 · function

```
auto boost::msm::front::puml::detail::parse_terminate(Func stt,auto state_name,T vec=T{})
```

AST · строки 656–696

```
658 Если (stt().empty())
660   Возвращает vec
662 Иначе
664   Объявляет — constexpr auto star_pos = stt().find("[*]");
665   Объявляет — constexpr auto arrow_pos = stt().rfind("->", star_pos);
666   Объявляет — constexpr auto endl_before_pos = stt().rfind("\n", star_pos);
667   Объявляет — constexpr auto state_pos = stt().rfind(state_name(), arrow_pos);
669   Если ( star_pos != std::string::npos && arrow_pos != std::string::npos && arrow_pos > endl_before_pos && state_pos != std::string::npos && state_pos > endl_before_pos && cleanup_token(stt().substr(state_pos, arrow_pos - state_pos)) == state_name())
677     Возвращает typename ::boost::mpl::push_back< T, boost::msm::TerminateFlag >::type{}
683   Иначе
683     Если (star_pos != std::string::npos)
685       Возвращает parse_terminate( [=]() {return stt().substr(star_pos + 3); }, state_name, vec)
690     Иначе
692       Возвращает vec
```

<a id="sym-1698087"></a>

## boost::msm::front::puml::detail::parse_terminate::__anon4a22a0df1702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 686 · function

```
boost::msm::front::puml::detail::parse_terminate::__anon4a22a0df1702()
```

Лямбда AST · строки 686–686

```
686 Захват лямбды — [=]
686 Возвращает stt().substr(star_pos + 3)
```

<a id="sym-1698088"></a>

## boost::msm::front::puml::detail::parse_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 699 · function

```
auto boost::msm::front::puml::detail::parse_flags(Func stt,auto state_name,T vec=T{})
```

AST · строки 699–756

```
701 Объявляет — constexpr auto flag_pos = stt().find("flag");
703 Если (flag_pos != std::string::npos)
706   Объявляет — constexpr auto endl_after_flag_pos = stt().find("\n", flag_pos);
707   Объявляет — constexpr auto col_pos = stt().rfind(":",flag_pos);
708   Объявляет — constexpr auto endl_before_flag_pos = stt().rfind("\n", flag_pos);
710   Если (endl_after_flag_pos != std::string::npos)
713     Если (cleanup_token(stt().substr(endl_before_flag_pos+1,col_pos- (endl_before_flag_pos+1))) == state_name())
716       Возвращает parse_flags( [=]() {return stt().substr(endl_after_flag_pos + 1); }, state_name, typename ::boost::mpl::push_back< T, typename boost::msm::front::puml::convert_to_msm_names< boost::msm::front::puml::Flag< by_name(cleanup_token(stt().substr(flag_pos + 4, endl_after_flag_pos - (flag_pos + 4))))>>::type >::type{})
725     Иначе
728       Возвращает parse_flags( [=]() {return stt().substr(endl_after_flag_pos + 1); }, state_name, vec)
734   Иначе
737     Если (cleanup_token(stt().substr(endl_before_flag_pos + 1, col_pos - (endl_before_flag_pos + 1))) == state_name())
739       Возвращает typename ::boost::mpl::push_back< T, typename boost::msm::front::puml::convert_to_msm_names< boost::msm::front::puml::Flag< by_name(cleanup_token(stt().substr(flag_pos + 4, endl_after_flag_pos - (flag_pos + 4))))>>::type >::type{}
745     Иначе
747       Возвращает vec
751 Иначе
754   Возвращает vec
```

<a id="sym-1698089"></a>

## boost::msm::front::puml::detail::parse_flags::__anon4a22a0df1802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 717 · function

```
boost::msm::front::puml::detail::parse_flags::__anon4a22a0df1802()
```

Лямбда AST · строки 717–717

```
717 Захват лямбды — [=]
717 Возвращает stt().substr(endl_after_flag_pos + 1)
```

<a id="sym-1698090"></a>

## boost::msm::front::puml::detail::parse_flags::__anon4a22a0df1902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 723 · function

```
boost::msm::front::puml::detail::parse_flags::__anon4a22a0df1902()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1698090)

<a id="sym-1698091"></a>

## boost::msm::front::puml::detail::parse_flags::__anon4a22a0df1a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 729 · function

```
boost::msm::front::puml::detail::parse_flags::__anon4a22a0df1a02()
```

Лямбда AST · строки 729–729

```
729 Захват лямбды — [=]
729 Возвращает stt().substr(endl_after_flag_pos + 1)
```

<a id="sym-1698092"></a>

## boost::msm::front::puml::detail::create_action_sequence_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 759 · function

```
auto boost::msm::front::puml::detail::create_action_sequence_helper(Func action_func,T vec=T{})
```

AST · строки 759–775

```
762 Если (anum >= actions_count)
764   Возвращает vec
766 Иначе
768   Возвращает boost::msm::front::puml::detail::create_action_sequence_helper<Func, actions_count, anum + 1>( action_func, typename ::boost::mpl::push_back< T, typename boost::msm::front::puml::convert_to_msm_names< Action<by_name(boost::msm::front::puml::detail::parse_action<anum>(action_func()))>>::type >::type{})
```

<a id="sym-1698093"></a>

## boost::msm::front::puml::detail::create_action_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 777 · function

```
auto boost::msm::front::puml::detail::create_action_sequence(Func action_func)
```

AST · строки 777–781

```
779 Возвращает boost::msm::front::puml::detail::create_action_sequence_helper< Func, boost::msm::front::puml::detail::count_actions(action_func()), 0>(action_func)
```

<a id="sym-1698094"></a>

## boost::msm::front::puml::detail::parse_state_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 785 · function

```
auto boost::msm::front::puml::detail::parse_state_actions(Func stt,auto state_name,auto tag_text,T vec=T{})
```

AST · строки 785–913

```
787 Объявляет — constexpr auto entry_pos = stt().find(std::string_view(tag_text()));
788 Объявляет — constexpr auto tag_size = std::string_view(tag_text()).length();
790 Если (entry_pos != std::string::npos)
793   Объявляет — constexpr auto endl_after_entry_pos = stt().find("\n", entry_pos);
794   Объявляет — constexpr auto bracket_beg_after_entry_pos = stt().find("[", entry_pos);
796   Объявляет — constexpr auto col_pos = stt().rfind(":", entry_pos);
797   Объявляет — constexpr auto endl_before_entry_pos = stt().rfind("\n", entry_pos);
798   Объявляет — auto make_action_sequence = [](auto actions) { if constexpr (boost::mpl::size<decltype(actions)>::value == 1) return boost::fusion::at_c<0>(actions); else if constexpr (boost::mpl::size<decltype(actions)>::value == 0) return boost::msm::front::none{}; else return boost::msm::front::ActionSequence_<decltype(actions)>{}; };
808   Если (endl_after_entry_pos != std::string::npos)
811     Если (by_name(cleanup_token(stt().substr(endl_before_entry_pos + 1, col_pos - (endl_before_entry_pos + 1)))) == by_name(state_name()))
813       Если (bracket_beg_after_entry_pos != std::string::npos && bracket_beg_after_entry_pos < endl_after_entry_pos)
815         Объявляет — constexpr auto bracket_end_after_entry_pos = stt().find("]", entry_pos);
816         Объявляет — auto guard_l = [=]() {return stt().substr(bracket_beg_after_entry_pos +1, bracket_end_after_entry_pos - (bracket_beg_after_entry_pos +1)) ; };
817         Объявляет — auto action_l = [=]() {return stt().substr(entry_pos + tag_size, bracket_beg_after_entry_pos - (entry_pos + tag_size)); };
820         Возвращает parse_state_actions( [=]() {return stt().substr(endl_after_entry_pos + 1); }, state_name, tag_text, typename ::boost::mpl::push_back< T, boost::msm::front::puml::detail::pair_type< decltype(make_action_sequence(boost::msm::front::puml::detail::create_action_sequence(action_l))), typename boost::msm::front::puml::convert_to_msm_names< decltype(boost::msm::front::puml::detail::parse_guard(guard_l))>::type > >::type{})
833       Иначе
836         Объявляет — auto action_l = [=]() {return stt().substr(entry_pos + tag_size, endl_after_entry_pos - (entry_pos + tag_size)); };
838         Возвращает parse_state_actions( [=]() {return stt().substr(endl_after_entry_pos + 1); }, state_name, tag_text, typename ::boost::mpl::push_back< T, boost::msm::front::puml::detail::pair_type< decltype(make_action_sequence(boost::msm::front::puml::detail::create_action_sequence(action_l))), typename boost::msm::front::puml::convert_to_msm_names< boost::msm::front::puml::Guard<by_name("")>>::type > >::type{})
853     Иначе
856       Возвращает parse_state_actions( [=]() {return stt().substr(endl_after_entry_pos + 1); }, state_name, tag_text, vec)
864   Иначе
867     Если (by_name(cleanup_token(stt().substr(endl_before_entry_pos + 1, col_pos - (endl_before_entry_pos + 1)))) == by_name(state_name()))
869       Если (bracket_beg_after_entry_pos != std::string::npos && bracket_beg_after_entry_pos < endl_after_entry_pos)
871         Объявляет — constexpr auto bracket_end_after_entry_pos = stt().find("]", entry_pos);
872         Объявляет — auto guard_l = [stt]() {return stt().substr(bracket_beg_after_entry_pos +1, bracket_end_after_entry_pos - (bracket_beg_after_entry_pos +1)) ; };
876         Объявляет — auto action_l = [stt]() {return stt().substr(entry_pos + tag_size, bracket_beg_after_entry_pos - (entry_pos + tag_size)); };
878         Возвращает typename ::boost::mpl::push_back< T, boost::msm::front::puml::detail::pair_type< decltype(make_action_sequence(boost::msm::front::puml::detail::create_action_sequence(action_l))), decltype(boost::msm::front::puml::detail::parse_guard(guard_l)) > >::type{}
887       Иначе
889         Объявляет — auto action_l = [stt]() {return stt().substr(entry_pos + tag_size, endl_after_entry_pos - (entry_pos + tag_size)); };
891         Возвращает typename ::boost::mpl::push_back< T, boost::msm::front::puml::detail::pair_type < decltype(make_action_sequence(boost::msm::front::puml::detail::create_action_sequence(action_l))), boost::msm::front::puml::Guard<by_name("")> > >::type{}
902     Иначе
904       Возвращает vec
908 Иначе
911   Возвращает vec
```

<a id="sym-1698095"></a>

## boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df1b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 799 · function

```
boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df1b02(auto actions)
```

Лямбда AST · строки 799–806

```
798 Захват лямбды — []
800 Если (boost::mpl::size<decltype(actions)>::value == 1)
801   Возвращает boost::fusion::at_c<0>(actions)
802 Иначе
802   Если (boost::mpl::size<decltype(actions)>::value == 0)
803     Возвращает boost::msm::front::none{}
804   Иначе
805     Возвращает boost::msm::front::ActionSequence_<decltype(actions)>{}
```

<a id="sym-1698096"></a>

## boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df1c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 816 · function

```
boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df1c02()
```

Лямбда AST · строки 816–816

```
816 Захват лямбды — [=]
816 Возвращает stt().substr(bracket_beg_after_entry_pos +1, bracket_end_after_entry_pos - (bracket_beg_after_entry_pos +1))
```

<a id="sym-1698097"></a>

## boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df1d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 817 · function

```
boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df1d02()
```

Лямбда AST · строки 817–817

```
817 Захват лямбды — [=]
817 Возвращает stt().substr(entry_pos + tag_size, bracket_beg_after_entry_pos - (entry_pos + tag_size))
```

<a id="sym-1698098"></a>

## boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df1e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 821 · function

```
boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df1e02()
```

Лямбда AST · строки 821–821

```
821 Захват лямбды — [=]
821 Возвращает stt().substr(endl_after_entry_pos + 1)
```

<a id="sym-1698099"></a>

## boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df1f02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 831 · function

```
boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df1f02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1698099)

<a id="sym-1698100"></a>

## boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2002

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 836 · function

```
boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2002()
```

Лямбда AST · строки 836–836

```
836 Захват лямбды — [=]
836 Возвращает stt().substr(entry_pos + tag_size, endl_after_entry_pos - (entry_pos + tag_size))
```

<a id="sym-1698101"></a>

## boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 839 · function

```
boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2102()
```

Лямбда AST · строки 839–839

```
839 Захват лямбды — [=]
839 Возвращает stt().substr(endl_after_entry_pos + 1)
```

<a id="sym-1698102"></a>

## boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 849 · function

```
boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1698102)

<a id="sym-1698103"></a>

## boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 857 · function

```
boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2302()
```

Лямбда AST · строки 857–857

```
857 Захват лямбды — [=]
857 Возвращает stt().substr(endl_after_entry_pos + 1)
```

<a id="sym-1698104"></a>

## boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 872 · function

```
boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2402()
```

Лямбда AST · строки 872–872

```
872 Захват лямбды — [stt]
872 Возвращает stt().substr(bracket_beg_after_entry_pos +1, bracket_end_after_entry_pos - (bracket_beg_after_entry_pos +1))
```

<a id="sym-1698105"></a>

## boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 876 · function

```
boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2502()
```

Лямбда AST · строки 876–876

```
876 Захват лямбды — [stt]
876 Возвращает stt().substr(entry_pos + tag_size, bracket_beg_after_entry_pos - (entry_pos + tag_size))
```

<a id="sym-1698106"></a>

## boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 889 · function

```
boost::msm::front::puml::detail::parse_state_actions::__anon4a22a0df2602()
```

Лямбда AST · строки 889–889

```
889 Захват лямбды — [stt]
889 Возвращает stt().substr(entry_pos + tag_size, endl_after_entry_pos - (entry_pos + tag_size))
```

<a id="sym-1698107"></a>

## boost::msm::front::puml::detail::create_transition_table_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 917 · function

```
auto boost::msm::front::puml::detail::create_transition_table_helper(Func stt,T vec=T{})
```

AST · строки 917–969

```
920 Если (tnum >= transitions)
922   Возвращает vec
924 Иначе
926   Объявляет — auto guard_l = [stt]() {return boost::msm::front::puml::detail::parse_stt<tnum>(stt()).guard; };
927   Объявляет — auto action_l = [stt]() {return boost::msm::front::puml::detail::parse_stt<tnum>(stt()).action; };
928   Объявляет — auto source_l = [stt]() {return boost::msm::front::puml::detail::parse_stt<tnum>(stt()).source; };
929   Объявляет — auto target_l = [stt]() {return boost::msm::front::puml::detail::parse_stt<tnum>(stt()).target; };
930   Объявляет — auto stt_l = [stt]() {return std::string_view(stt()); };
931   Объявляет — auto entry_l = []() {return "entry"; };
932   Объявляет — auto exit_l = []() {return "exit"; };
934   Объявляет — auto make_action_sequence = [](auto actions) { if constexpr (boost::mpl::size<decltype(actions)>::value == 1) return boost::fusion::at_c<0>(actions); else if constexpr (boost::mpl::size<decltype(actions)>::value == 0) return boost::msm::front::none{}; else return boost::msm::front::ActionSequence_<decltype(actions)>{}; };
945   Операция — using one_row = boost::msm::front::Row < State < by_name(boost::msm::front::puml::detail::parse_stt<tnum>(stt()).source), decltype(boost::msm::front::puml::detail::parse_terminate( stt_l, source_l, boost::msm::front::puml::detail::parse_flags(stt_l,source_l))), decltype(parse_state_actions(stt_l,source_l, entry_l)), decltype(parse_state_actions(stt_l,source_l, exit_l)) >, typename boost::msm::front::puml::convert_to_msm_names< Event< by_name(boost::msm::front::puml::detail::parse_stt<tnum>(stt()).event)>>::type, typename boost::msm::front::puml::convert_to_msm_names< State< by_name(boost::msm::front::puml::detail::parse_stt<tnum>(stt()).target), decltype(boost::msm::front::puml::detail::parse_terminate( stt_l, target_l, boost::msm::front::puml::detail::parse_flags(stt_l,target_l))), decltype(parse_state_actions(stt_l, target_l, entry_l)), decltype(parse_state_actions(stt_l, target_l, exit_l)) >>::type, decltype(make_action_sequence(boost::msm::front::puml::detail::create_action_sequence(action_l))), decltype(boost::msm::front::puml::detail::parse_guard(guard_l)) >;
966   Возвращает boost::msm::front::puml::detail::create_transition_table_helper<Func, transitions, tnum + 1>( stt, typename ::boost::mpl::push_back< T, one_row>::type{})
```

<a id="sym-1698108"></a>

## boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 926 · function

```
boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2702()
```

Лямбда AST · строки 926–926

```
926 Захват лямбды — [stt]
926 Возвращает boost::msm::front::puml::detail::parse_stt<tnum>(stt()).guard
```

<a id="sym-1698109"></a>

## boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 927 · function

```
boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2802()
```

Лямбда AST · строки 927–927

```
927 Захват лямбды — [stt]
927 Возвращает boost::msm::front::puml::detail::parse_stt<tnum>(stt()).action
```

<a id="sym-1698110"></a>

## boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 928 · function

```
boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2902()
```

Лямбда AST · строки 928–928

```
928 Захват лямбды — [stt]
928 Возвращает boost::msm::front::puml::detail::parse_stt<tnum>(stt()).source
```

<a id="sym-1698111"></a>

## boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 929 · function

```
boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2a02()
```

Лямбда AST · строки 929–929

```
929 Захват лямбды — [stt]
929 Возвращает boost::msm::front::puml::detail::parse_stt<tnum>(stt()).target
```

<a id="sym-1698112"></a>

## boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 930 · function

```
boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2b02()
```

Лямбда AST · строки 930–930

```
930 Захват лямбды — [stt]
930 Возвращает std::string_view(stt())
```

<a id="sym-1698113"></a>

## boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 931 · function

```
boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2c02()
```

Лямбда AST · строки 931–931

```
931 Захват лямбды — []
931 Возвращает "entry"
```

<a id="sym-1698114"></a>

## boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 932 · function

```
boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2d02()
```

Лямбда AST · строки 932–932

```
932 Захват лямбды — []
932 Возвращает "exit"
```

<a id="sym-1698115"></a>

## boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 935 · function

```
boost::msm::front::puml::detail::create_transition_table_helper::__anon4a22a0df2e02(auto actions)
```

Лямбда AST · строки 935–942

```
934 Захват лямбды — []
936 Если (boost::mpl::size<decltype(actions)>::value == 1)
937   Возвращает boost::fusion::at_c<0>(actions)
938 Иначе
938   Если (boost::mpl::size<decltype(actions)>::value == 0)
939     Возвращает boost::msm::front::none{}
940   Иначе
941     Возвращает boost::msm::front::ActionSequence_<decltype(actions)>{}
```

<a id="sym-1698116"></a>

## boost::msm::front::puml::detail::create_inits_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 973 · function

```
auto boost::msm::front::puml::detail::create_inits_helper(Func stt,T vec=T{})
```

AST · строки 973–985

```
976 Если (rnum >= regions)
978   Возвращает vec
980 Иначе
982   Возвращает boost::msm::front::puml::detail::create_inits_helper<Func, regions, rnum + 1>( stt, typename ::boost::mpl::push_back< T, State<by_name(boost::msm::front::puml::detail::parse_inits<rnum>(stt()))> >::type{})
```

<a id="sym-1698117"></a>

## boost::msm::front::puml::create_transition_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 993 · function

```
auto boost::msm::front::puml::create_transition_table(Func stt_func)
```

AST · строки 993–1002

```
995 Возвращает boost::msm::front::puml::detail::create_transition_table_helper< Func, boost::msm::front::puml::detail::count_transitions( stt_func()) - boost::msm::front::puml::detail::count_inits(stt_func()) - boost::msm::front::puml::detail::count_terminates(stt_func()) , 0>(stt_func)
```

<a id="sym-1698118"></a>

## boost::msm::front::puml::create_initial_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 1005 · function

```
auto boost::msm::front::puml::create_initial_states(Func stt_func)
```

AST · строки 1005–1010

```
1007 Возвращает boost::msm::front::puml::detail::create_inits_helper< Func, boost::msm::front::puml::detail::count_inits(stt_func()), 0>(stt_func)
```

<a id="sym-1698119"></a>

## boost::msm::front::puml::create_fsm_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/puml/puml.hpp, строка 1013 · function

```
auto boost::msm::front::puml::create_fsm_table(Func stt_func)
```

AST · строки 1013–1028

```
1015 Возвращает boost::msm::front::puml::detail::pair_type < decltype( boost::msm::front::puml::detail::create_transition_table_helper< Func, boost::msm::front::puml::detail::count_transitions( stt_func()) - boost::msm::front::puml::detail::count_inits(stt_func()) - boost::msm::front::puml::detail::count_terminates(stt_func()) , 0>(stt_func)), decltype( boost::msm::front::puml::detail::create_inits_helper< Func, boost::msm::front::puml::detail::count_inits(stt_func()), 0>(stt_func))>{}
```

<a id="sym-1698120"></a>

## boost::msm::front::a_row2::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/row2.hpp, строка 50 · function

```
::boost::msm::back::HandledEnum boost::msm::front::a_row2::action_call(FSM & fsm,Event const & evt,SourceState & src,TargetState & tgt,AllStates & all_states)
```

AST · строки 50–58

```
54 Вызывает ::boost::msm::front::detail::row2_action_helper<CalledForAction,Event,action>::template call_helper (fsm,evt,src,tgt,all_states, ::boost::mpl::bool_< ::boost::is_base_of<CalledForAction,FSM>::type::value>())
57 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1698121"></a>

## boost::msm::front::row2::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/row2.hpp, строка 77 · function

```
::boost::msm::back::HandledEnum boost::msm::front::row2::action_call(FSM & fsm,Event const & evt,SourceState & src,TargetState & tgt,AllStates & all_states)
```

AST · строки 77–85

```
81 Вызывает ::boost::msm::front::detail::row2_action_helper<CalledForAction,Event,action>::call_helper (fsm,evt,src,tgt,all_states, ::boost::mpl::bool_< ::boost::is_base_of<CalledForAction,FSM>::type::value>())
84 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1698122"></a>

## boost::msm::front::row2::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/row2.hpp, строка 87 · function

```
bool boost::msm::front::row2::guard_call(FSM & fsm,Event const & evt,SourceState & src,TargetState & tgt,AllStates & all_states)
```

AST · строки 87–94

```
91 Возвращает ::boost::msm::front::detail::row2_guard_helper<CalledForGuard,Event,guard>::call_helper (fsm,evt,src,tgt,all_states, ::boost::mpl::bool_< ::boost::is_base_of<CalledForGuard,FSM>::type::value>())
```

<a id="sym-1698123"></a>

## boost::msm::front::g_row2::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/row2.hpp, строка 110 · function

```
bool boost::msm::front::g_row2::guard_call(FSM & fsm,Event const & evt,SourceState & src,TargetState & tgt,AllStates & all_states)
```

AST · строки 110–117

```
114 Возвращает ::boost::msm::front::detail::row2_guard_helper<CalledForGuard,Event,guard>::call_helper (fsm,evt,src,tgt,all_states, ::boost::mpl::bool_< ::boost::is_base_of<CalledForGuard,FSM>::type::value>())
```

<a id="sym-1698124"></a>

## boost::msm::front::a_irow2::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/row2.hpp, строка 133 · function

```
::boost::msm::back::HandledEnum boost::msm::front::a_irow2::action_call(FSM & fsm,Event const & evt,SourceState & src,TargetState & tgt,AllStates & all_states)
```

AST · строки 133–141

```
137 Вызывает ::boost::msm::front::detail::row2_action_helper<CalledForAction,Event,action>::call_helper (fsm,evt,src,tgt,all_states, ::boost::mpl::bool_< ::boost::is_base_of<CalledForAction,FSM>::type::value>())
140 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1698125"></a>

## boost::msm::front::irow2::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/row2.hpp, строка 159 · function

```
::boost::msm::back::HandledEnum boost::msm::front::irow2::action_call(FSM & fsm,Event const & evt,SourceState & src,TargetState & tgt,AllStates & all_states)
```

AST · строки 159–167

```
163 Вызывает ::boost::msm::front::detail::row2_action_helper<CalledForAction,Event,action>::call_helper (fsm,evt,src,tgt,all_states, ::boost::mpl::bool_< ::boost::is_base_of<CalledForAction,FSM>::type::value>())
166 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1698126"></a>

## boost::msm::front::irow2::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/row2.hpp, строка 169 · function

```
bool boost::msm::front::irow2::guard_call(FSM & fsm,Event const & evt,SourceState & src,TargetState & tgt,AllStates & all_states)
```

AST · строки 169–176

```
173 Возвращает ::boost::msm::front::detail::row2_guard_helper<CalledForGuard,Event,guard>::call_helper (fsm,evt,src,tgt,all_states, ::boost::mpl::bool_< ::boost::is_base_of<CalledForGuard,FSM>::type::value>())
```

<a id="sym-1698127"></a>

## boost::msm::front::g_irow2::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/row2.hpp, строка 191 · function

```
bool boost::msm::front::g_irow2::guard_call(FSM & fsm,Event const & evt,SourceState & src,TargetState & tgt,AllStates & all_states)
```

AST · строки 191–198

```
195 Возвращает ::boost::msm::front::detail::row2_guard_helper<CalledForGuard,Event,guard>::call_helper (fsm,evt,src,tgt,all_states, ::boost::mpl::bool_< ::boost::is_base_of<CalledForGuard,FSM>::type::value>())
```

<a id="sym-1698128"></a>

## boost::msm::front::state_machine_def::a_row::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/state_machine_def.hpp, строка 54 · function

```
::boost::msm::back::HandledEnum boost::msm::front::state_machine_def::a_row::action_call(FSM & fsm,Event const & evt,SourceState &,TargetState &,AllStates &)
```

AST · строки 54–59

```
57 Вызывает (fsm.*action)(evt)
58 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1698129"></a>

## boost::msm::front::state_machine_def::row::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/state_machine_def.hpp, строка 89 · function

```
::boost::msm::back::HandledEnum boost::msm::front::state_machine_def::row::action_call(FSM & fsm,Event const & evt,SourceState &,TargetState &,AllStates &)
```

AST · строки 89–94

```
92 Вызывает (fsm.*action)(evt)
93 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1698130"></a>

## boost::msm::front::state_machine_def::row::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/state_machine_def.hpp, строка 96 · function

```
bool boost::msm::front::state_machine_def::row::guard_call(FSM & fsm,Event const & evt,SourceState &,TargetState &,AllStates &)
```

AST · строки 96–100

```
99 Возвращает (fsm.*guard)(evt)
```

<a id="sym-1698131"></a>

## boost::msm::front::state_machine_def::g_row::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/state_machine_def.hpp, строка 115 · function

```
bool boost::msm::front::state_machine_def::g_row::guard_call(FSM & fsm,Event const & evt,SourceState &,TargetState &,AllStates &)
```

AST · строки 115–119

```
118 Возвращает (fsm.*guard)(evt)
```

<a id="sym-1698132"></a>

## boost::msm::front::state_machine_def::a_irow::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/state_machine_def.hpp, строка 134 · function

```
::boost::msm::back::HandledEnum boost::msm::front::state_machine_def::a_irow::action_call(FSM & fsm,Event const & evt,SourceState &,TargetState &,AllStates &)
```

AST · строки 134–139

```
137 Вызывает (fsm.*action)(evt)
138 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1698133"></a>

## boost::msm::front::state_machine_def::irow::action_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/state_machine_def.hpp, строка 155 · function

```
::boost::msm::back::HandledEnum boost::msm::front::state_machine_def::irow::action_call(FSM & fsm,Event const & evt,SourceState &,TargetState &,AllStates &)
```

AST · строки 155–160

```
158 Вызывает (fsm.*action)(evt)
159 Возвращает ::boost::msm::back::HANDLED_TRUE
```

<a id="sym-1698134"></a>

## boost::msm::front::state_machine_def::irow::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/state_machine_def.hpp, строка 162 · function

```
bool boost::msm::front::state_machine_def::irow::guard_call(FSM & fsm,Event const & evt,SourceState &,TargetState &,AllStates &)
```

AST · строки 162–166

```
165 Возвращает (fsm.*guard)(evt)
```

<a id="sym-1698135"></a>

## boost::msm::front::state_machine_def::g_irow::guard_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/state_machine_def.hpp, строка 180 · function

```
bool boost::msm::front::state_machine_def::g_irow::guard_call(FSM & fsm,Event const & evt,SourceState &,TargetState &,AllStates &)
```

AST · строки 180–184

```
183 Возвращает (fsm.*guard)(evt)
```

<a id="sym-1698136"></a>

## boost::msm::front::state_machine_def::no_transition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/state_machine_def.hpp, строка 201 · function

```
void boost::msm::front::state_machine_def::no_transition(Event const &,FSM &,int)
```

Передаёт управление BOOST_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1698137"></a>

## boost::msm::front::state_machine_def::exception_caught

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/front/state_machine_def.hpp, строка 207 · function

```
void boost::msm::front::state_machine_def::exception_caught(Event const &,FSM &,std::exception &)
```

Передаёт управление BOOST_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1698138"></a>

## boost::msm::msm_terminal::msm_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/msm_grammar.hpp, строка 40 · function

```
boost::msm::msm_terminal::msm_terminal(Expr const & e=Expr ())
```

AST · строки 40–42

```
41 Инициализирует — : base_type(e)
42 Пустое тело функции.
```

<a id="sym-1698139"></a>

## boost::msm::euml_terminal::euml_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/msm/msm_grammar.hpp, строка 77 · function

```
boost::msm::euml_terminal::euml_terminal(Expr const & e=Expr ())
```

AST · строки 77–79

```
78 Инициализирует — : base_type(e)
79 Пустое тело функции.
```

<a id="sym-1698140"></a>

## boost::detail::multi_array::populate_index_ranges::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 56 · function

```
multi_array_types::index_range boost::detail::multi_array::populate_index_ranges::operator ()(multi_array_types::index base,multi_array_types::size_type extent_)
```

Возвращает результат multi_array_types::index_range с аргументами base,base+extent_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает multi_array_types::index_range(base,base+extent_)
```

<a id="sym-1698141"></a>

## boost::detail::multi_array::is_multi_array_impl_help

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 70 · prototype

```
char boost::detail::multi_array::is_multi_array_impl_help(const_multi_array_view<T,NumDims,TPtr> &)
```

Комментарий исходника

```

Compilers that don't support partial ordering may need help to
disambiguate multi_array's templated constructors.  Even vc6/7 are
capable of some limited SFINAE, so we take the most-general version
out of the overload set with disable_multi_array_impl.
```

<a id="sym-1698142"></a>

## boost::detail::multi_array::is_multi_array_impl_help

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 72 · prototype

```
char boost::detail::multi_array::is_multi_array_impl_help(const_sub_array<T,NumDims,TPtr> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1698143"></a>

## boost::detail::multi_array::is_multi_array_impl_help

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 74 · prototype

```
char boost::detail::multi_array::is_multi_array_impl_help(const_multi_array_ref<T,NumDims,TPtr> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1698144"></a>

## boost::detail::multi_array::is_multi_array_impl_help

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 76 · prototype

```
char (&)[2] boost::detail::multi_array::is_multi_array_impl_help(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1698145"></a>

## boost::detail::multi_array::is_multi_array_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 82 · prototype

```
boost::detail::multi_array::is_multi_array_impl::BOOST_STATIC_CONSTANT(bool,value=sizeof ((is_multi_array_impl_help)(x))==1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1698146"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 152 · function

```
boost::multi_array::multi_array(const Allocator & alloc=Allocator ())
```

AST · строки 152–157

```
152 Инициализирует — : super_type((T*)initial_base_,c_storage_order(), /*index_bases=*/0, /*extents=*/0), alloc_base(boost::empty_init_t(),alloc)
156 Вызывает allocate_space()
```

<a id="sym-1698147"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 160 · function

```
boost::multi_array::multi_array(ExtentList const & extents,const Allocator & alloc=Allocator (),typename mpl::if_<detail::multi_array::is_multi_array_impl<ExtentList>,int &,int>::type * =0)
```

AST · строки 160–174

```
168 Инициализирует — : super_type((T*)initial_base_,extents), alloc_base(boost::empty_init_t(),alloc)
171 Вызывает boost::function_requires< detail::multi_array::CollectionConcept<ExtentList> >()
173 Вызывает allocate_space()
```

<a id="sym-1698148"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 178 · function

```
boost::multi_array::multi_array(ExtentList const & extents,const general_storage_order<NumDims> & so)
```

AST · строки 178–185

```
179 Инициализирует — : super_type((T*)initial_base_,extents,so), alloc_base(boost::empty_init_t())
182 Вызывает boost::function_requires< detail::multi_array::CollectionConcept<ExtentList> >()
184 Вызывает allocate_space()
```

<a id="sym-1698149"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 188 · function

```
boost::multi_array::multi_array(ExtentList const & extents,const general_storage_order<NumDims> & so,Allocator const & alloc)
```

AST · строки 188–196

```
190 Инициализирует — : super_type((T*)initial_base_,extents,so), alloc_base(boost::empty_init_t(),alloc)
193 Вызывает boost::function_requires< detail::multi_array::CollectionConcept<ExtentList> >()
195 Вызывает allocate_space()
```

<a id="sym-1698150"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 199 · function

```
boost::multi_array::multi_array(const detail::multi_array::extent_gen<NumDims> & ranges,const Allocator & alloc=Allocator ())
```

AST · строки 199–206

```
201 Инициализирует — : super_type((T*)initial_base_,ranges), alloc_base(boost::empty_init_t(),alloc)
205 Вызывает allocate_space()
```

<a id="sym-1698151"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 209 · function

```
boost::multi_array::multi_array(const detail::multi_array::extent_gen<NumDims> & ranges,const general_storage_order<NumDims> & so)
```

AST · строки 209–216

```
211 Инициализирует — : super_type((T*)initial_base_,ranges,so), alloc_base(boost::empty_init_t())
215 Вызывает allocate_space()
```

<a id="sym-1698152"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 219 · function

```
boost::multi_array::multi_array(const detail::multi_array::extent_gen<NumDims> & ranges,const general_storage_order<NumDims> & so,Allocator const & alloc)
```

AST · строки 219–227

```
222 Инициализирует — : super_type((T*)initial_base_,ranges,so), alloc_base(boost::empty_init_t(),alloc)
226 Вызывает allocate_space()
```

<a id="sym-1698153"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 229 · function

```
boost::multi_array::multi_array(const multi_array & rhs)
```

AST · строки 229–234

```
229 Инициализирует — : super_type(rhs), alloc_base(static_cast<const alloc_base&>(rhs))
232 Вызывает allocate_space()
233 Вызывает boost::detail::multi_array::copy_n(rhs.base_,rhs.num_elements(),base_)
```

<a id="sym-1698154"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 247 · function

```
boost::multi_array::multi_array(const const_multi_array_ref<T,NumDims,OPtr> & rhs,const general_storage_order<NumDims> & so=c_storage_order (),const Allocator & alloc=Allocator ())
```

AST · строки 247–256

```
250 Инициализирует — : super_type(0,so,rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
253 Вызывает allocate_space()
255 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698155"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 259 · function

```
boost::multi_array::multi_array(const detail::multi_array::const_sub_array<T,NumDims,OPtr> & rhs,const general_storage_order<NumDims> & so=c_storage_order (),const Allocator & alloc=Allocator ())
```

AST · строки 259–268

```
263 Инициализирует — : super_type(0,so,rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
266 Вызывает allocate_space()
267 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698156"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 272 · function

```
boost::multi_array::multi_array(const detail::multi_array::const_multi_array_view<T,NumDims,OPtr> & rhs,const general_storage_order<NumDims> & so=c_storage_order (),const Allocator & alloc=Allocator ())
```

AST · строки 272–281

```
276 Инициализирует — : super_type(0,so,rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
279 Вызывает allocate_space()
280 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698157"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 287 · function

```
boost::multi_array::multi_array(const const_multi_array_ref<T,NumDims> & rhs,const Allocator & alloc=Allocator ())
```

AST · строки 287–295

```
289 Инициализирует — : super_type(0,c_storage_order(),rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
292 Вызывает allocate_space()
294 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698158"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 297 · function

```
boost::multi_array::multi_array(const const_multi_array_ref<T,NumDims> & rhs,const general_storage_order<NumDims> & so,const Allocator & alloc=Allocator ())
```

AST · строки 297–306

```
300 Инициализирует — : super_type(0,so,rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
303 Вызывает allocate_space()
305 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698159"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 308 · function

```
boost::multi_array::multi_array(const detail::multi_array::const_sub_array<T,NumDims> & rhs,const Allocator & alloc=Allocator ())
```

AST · строки 308–316

```
311 Инициализирует — : super_type(0,c_storage_order(),rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
314 Вызывает allocate_space()
315 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698160"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 318 · function

```
boost::multi_array::multi_array(const detail::multi_array::const_sub_array<T,NumDims> & rhs,const general_storage_order<NumDims> & so,const Allocator & alloc=Allocator ())
```

AST · строки 318–327

```
322 Инициализирует — : super_type(0,so,rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
325 Вызывает allocate_space()
326 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698161"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 330 · function

```
boost::multi_array::multi_array(const detail::multi_array::const_multi_array_view<T,NumDims> & rhs,const Allocator & alloc=Allocator ())
```

AST · строки 330–338

```
333 Инициализирует — : super_type(0,c_storage_order(),rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
336 Вызывает allocate_space()
337 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698162"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 340 · function

```
boost::multi_array::multi_array(const detail::multi_array::const_multi_array_view<T,NumDims> & rhs,const general_storage_order<NumDims> & so,const Allocator & alloc=Allocator ())
```

AST · строки 340–349

```
344 Инициализирует — : super_type(0,so,rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
347 Вызывает allocate_space()
348 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698163"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 354 · function

```
boost::multi_array::multi_array(const multi_array_ref<T,NumDims> & rhs,const Allocator & alloc=Allocator ())
```

AST · строки 354–362

```
356 Инициализирует — : super_type(0,c_storage_order(),rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
359 Вызывает allocate_space()
361 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698164"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 364 · function

```
boost::multi_array::multi_array(const multi_array_ref<T,NumDims> & rhs,const general_storage_order<NumDims> & so,const Allocator & alloc=Allocator ())
```

AST · строки 364–373

```
367 Инициализирует — : super_type(0,so,rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
370 Вызывает allocate_space()
372 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698165"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 376 · function

```
boost::multi_array::multi_array(const detail::multi_array::sub_array<T,NumDims> & rhs,const Allocator & alloc=Allocator ())
```

AST · строки 376–384

```
379 Инициализирует — : super_type(0,c_storage_order(),rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
382 Вызывает allocate_space()
383 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698166"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 386 · function

```
boost::multi_array::multi_array(const detail::multi_array::sub_array<T,NumDims> & rhs,const general_storage_order<NumDims> & so,const Allocator & alloc=Allocator ())
```

AST · строки 386–395

```
390 Инициализирует — : super_type(0,so,rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
393 Вызывает allocate_space()
394 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698167"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 398 · function

```
boost::multi_array::multi_array(const detail::multi_array::multi_array_view<T,NumDims> & rhs,const Allocator & alloc=Allocator ())
```

AST · строки 398–406

```
401 Инициализирует — : super_type(0,c_storage_order(),rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
404 Вызывает allocate_space()
405 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698168"></a>

## boost::multi_array::multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 408 · function

```
boost::multi_array::multi_array(const detail::multi_array::multi_array_view<T,NumDims> & rhs,const general_storage_order<NumDims> & so,const Allocator & alloc=Allocator ())
```

AST · строки 408–417

```
412 Инициализирует — : super_type(0,so,rhs.index_bases(),rhs.shape()), alloc_base(boost::empty_init_t(),alloc)
415 Вызывает allocate_space()
416 Вызывает std::copy(rhs.begin(),rhs.end(),this->begin())
```

<a id="sym-1698169"></a>

## boost::multi_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 422 · function

```
multi_array & boost::multi_array::operator =(const ConstMultiArray & other)
```

Границы Ctags · строки 422–425

```
423 Вызывает super_type::operator=(other)
424 Возвращает *this
```

<a id="sym-1698170"></a>

## boost::multi_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 427 · function

```
multi_array & boost::multi_array::operator =(const multi_array & other)
```

Границы Ctags · строки 427–432

```
428 Если (&other != this)
429   Вызывает super_type::operator=(other)
431 Возвращает *this
```

<a id="sym-1698171"></a>

## boost::multi_array::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 436 · function

```
multi_array & boost::multi_array::resize(const ExtentList & extents)
```

Границы Ctags · строки 436–449

```
437 Вызывает boost::function_requires< detail::multi_array::CollectionConcept<ExtentList> >()
440 Операция — typedef detail::multi_array::extent_gen<NumDims> gen_type;
441 Объявляет — gen_type ranges;
443 Цикл — for (int i=0; i != NumDims; ++i)
444   Операция — typedef typename gen_type::range range_type;
445   Записывает в ranges.ranges_[i] значение range_type(0,extents[i])
448 Возвращает this->resize(ranges)
```

<a id="sym-1698172"></a>

## boost::multi_array::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 453 · function

```
multi_array & boost::multi_array::resize(const detail::multi_array::extent_gen<NumDims> & ranges)
```

Границы Ctags с фрагментами · строки 453–516

```
458 Объявляет — multi_array new_array(ranges,this->storage_order(),allocator());
464 Объявляет — boost::array<size_type,NumDims> min_extents;
466 Объявляет — const size_type& (*min)(const size_type&, const size_type&) = std::min;
468 Вызывает std::transform(new_array.extent_list_.begin(),new_array.extent_list_.end(), this->extent_list_.begin(), min_extents.begin(), min)
478 Операция — typedef detail::multi_array::index_gen<NumDims,NumDims> index_gen;
479 Объявляет — index_gen old_idxes;
480 Объявляет — index_gen new_idxes;
482 Вызывает std::transform(new_array.index_base_list_.begin(), new_array.index_base_list_.end(), min_extents.begin(),new_idxes.ranges_.begin(), detail::multi_array::populate_index_ranges())
487 Вызывает std::transform(this->index_base_list_.begin(), this->index_base_list_.end(), min_extents.begin(),old_idxes.ranges_.begin(), detail::multi_array::populate_index_ranges())
493 Объявляет — typename multi_array::BOOST_NESTED_TEMPLATE array_view<NumDims>::type view_old = (*this)[old_idxes];
495 Объявляет — typename multi_array::BOOST_NESTED_TEMPLATE array_view<NumDims>::type view_new = new_array[new_idxes];
499 Записывает в view_new значение view_old
501 Объявляет — using std::swap;
503 Вызывает swap(this->super_type::base_,new_array.super_type::base_)
504 Вызывает swap(this->allocator(),new_array.allocator())
505 Вызывает swap(this->storage_,new_array.storage_)
506 Вызывает swap(this->extent_list_,new_array.extent_list_)
507 Вызывает swap(this->stride_list_,new_array.stride_list_)
508 Вызывает swap(this->index_base_list_,new_array.index_base_list_)
509 Вызывает swap(this->origin_offset_,new_array.origin_offset_)
510 Вызывает swap(this->directional_offset_,new_array.directional_offset_)
511 Вызывает swap(this->num_elements_,new_array.num_elements_)
512 Вызывает swap(this->base_,new_array.base_)
513 Вызывает swap(this->allocated_elements_,new_array.allocated_elements_)
515 Возвращает *this
```

<a id="sym-1698173"></a>

## boost::multi_array::~multi_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 519 · function

```
boost::multi_array::~multi_array()
```

Передаёт управление deallocate_space без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 519–521

```
520 Вызывает deallocate_space()
```

<a id="sym-1698174"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 524 · function

```
bool boost::operator ==(const multi_array & a,const multi_array & b)
```

AST · строки 524–526

```
525 Возвращает a.base() == b.base()
```

<a id="sym-1698175"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 528 · function

```
bool boost::operator !=(const multi_array & a,const multi_array & b)
```

AST · строки 528–530

```
529 Возвращает !(a == b)
```

<a id="sym-1698176"></a>

## boost::multi_array::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 532 · function

```
const super_type & boost::multi_array::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 532–534

```
533 Возвращает *this
```

<a id="sym-1698177"></a>

## boost::multi_array::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 536 · function

```
const Allocator & boost::multi_array::allocator() const
```

Возвращает результат alloc_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 536–538

```
537 Возвращает alloc_base::get()
```

<a id="sym-1698178"></a>

## boost::multi_array::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 540 · function

```
Allocator & boost::multi_array::allocator()
```

Возвращает результат alloc_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 540–542

```
541 Возвращает alloc_base::get()
```

<a id="sym-1698179"></a>

## boost::multi_array::allocate_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 544 · function

```
void boost::multi_array::allocate_space()
```

AST · строки 544–549

```
545 Записывает в base_ значение allocator().allocate(this->num_elements())
546 Вызывает this->set_base_ptr(base_)
547 Записывает в allocated_elements_ значение this->num_elements()
548 Вызывает boost::alloc_construct_n(allocator(),base_,allocated_elements_)
```

<a id="sym-1698180"></a>

## boost::multi_array::deallocate_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array.hpp, строка 551 · function

```
void boost::multi_array::deallocate_space()
```

AST · строки 551–556

```
552 Если (base_)
553   Вызывает boost::alloc_destroy_n(allocator(),base_,allocated_elements_)
554   Вызывает allocator().deallocate(base_,allocated_elements_)
```

<a id="sym-1698181"></a>

## boost::detail::multi_array::copy_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/algorithm.hpp, строка 53 · function

```
OutputIter boost::detail::multi_array::copy_n(InputIter first,Size count,OutputIter result)
```

AST · строки 53–61

```
55 Цикл — for ( ; count > 0; --count)
56   Записывает в *result значение *first
57   Операция — ++first
58   Операция — ++result
60 Возвращает result
```

<a id="sym-1698182"></a>

## boost::detail::multi_array::value_accessor_n::access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 130 · function

```
Reference boost::detail::multi_array::value_accessor_n::access(boost::type<Reference>,index idx,TPtr base,const size_type * extents,const index * strides,const index * index_bases) const
```

AST · строки 130–141

```
135 Вызывает BOOST_ASSERT(idx - index_bases[0] >= 0)
136 Вызывает BOOST_ASSERT(size_type(idx - index_bases[0]) < extents[0])
138 Объявляет — TPtr newbase = base + idx * strides[0];
139 Возвращает Reference(newbase,extents+1,strides+1,index_bases+1)
```

<a id="sym-1698183"></a>

## boost::detail::multi_array::value_accessor_n::value_accessor_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 143 · function

```
boost::detail::multi_array::value_accessor_n::value_accessor_n()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1698184"></a>

## boost::detail::multi_array::value_accessor_n::~value_accessor_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 144 · function

```
boost::detail::multi_array::value_accessor_n::~value_accessor_n()
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1698185"></a>

## boost::detail::multi_array::value_accessor_one::access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 170 · function

```
Reference boost::detail::multi_array::value_accessor_one::access(boost::type<Reference>,index idx,TPtr base,const size_type * extents,const index * strides,const index * index_bases) const
```

AST · строки 170–180

```
175 Вызывает ignore_unused_variable_warning(index_bases)
176 Вызывает ignore_unused_variable_warning(extents)
177 Вызывает BOOST_ASSERT(idx - index_bases[0] >= 0)
178 Вызывает BOOST_ASSERT(size_type(idx - index_bases[0]) < extents[0])
179 Возвращает *(base + idx * strides[0])
```

<a id="sym-1698186"></a>

## boost::detail::multi_array::value_accessor_one::value_accessor_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 182 · function

```
boost::detail::multi_array::value_accessor_one::value_accessor_one()
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1698187"></a>

## boost::detail::multi_array::value_accessor_one::~value_accessor_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 183 · function

```
boost::detail::multi_array::value_accessor_one::~value_accessor_one()
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-1698188"></a>

## boost::detail::multi_array::value_accessor_generator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 203 · prototype

```
boost::detail::multi_array::value_accessor_generator::BOOST_STATIC_CONSTANT(std::size_t,dimensionality=NumDims::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1698189"></a>

## boost::detail::multi_array::mutable_iterator_tag::operator std::output_iterator_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 229 · function

```
boost::detail::multi_array::mutable_iterator_tag::operator std::output_iterator_tag() const
```

Возвращает результат std::output_iterator_tag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 229–231

```
230 Возвращает std::output_iterator_tag()
```

<a id="sym-1698190"></a>

## boost::detail::multi_array::multi_array_impl_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 291 · prototype

```
boost::detail::multi_array::multi_array_impl_base::BOOST_STATIC_CONSTANT(std::size_t,dimensionality=NumDims)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1698191"></a>

## boost::detail::multi_array::multi_array_impl_base::multi_array_impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 294 · function

```
boost::detail::multi_array::multi_array_impl_base::multi_array_impl_base()
```

AST · строки 294–294

```
294 Пустое тело функции.
```

<a id="sym-1698192"></a>

## boost::detail::multi_array::multi_array_impl_base::~multi_array_impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 295 · function

```
boost::detail::multi_array::multi_array_impl_base::~multi_array_impl_base()
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-1698193"></a>

## boost::detail::multi_array::multi_array_impl_base::access_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 299 · function

```
Reference boost::detail::multi_array::multi_array_impl_base::access_element(boost::type<Reference>,const IndexList & indices,TPtr base,const size_type * extents,const index * strides,const index * index_bases) const
```

AST · строки 299–327

```
305 Вызывает boost::function_requires< CollectionConcept<IndexList> >()
307 Вызывает ignore_unused_variable_warning(index_bases)
308 Вызывает ignore_unused_variable_warning(extents)
309 Ветка препроцессора — #if !defined(NDEBUG) && !defined(BOOST_DISABLE_ASSERTS)
310   Цикл — for (size_type i = 0; i != NumDims; ++i)
311     Вызывает BOOST_ASSERT(indices[i] - index_bases[i] >= 0)
312     Вызывает BOOST_ASSERT(size_type(indices[i] - index_bases[i]) < extents[i])
316 Объявляет — index offset = 0;
318 Объявляет — typename IndexList::const_iterator i = indices.begin();
319 Объявляет — size_type n = 0;
320 Цикл с условием — while (n != NumDims)
321   Обновляет offset операцией += с (*i) * strides[n]
322   Операция — ++n
323   Операция — ++i
326 Возвращает base[offset]
```

<a id="sym-1698194"></a>

## boost::detail::multi_array::multi_array_impl_base::compute_strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 330 · function

```
void boost::detail::multi_array::multi_array_impl_base::compute_strides(StrideList & stride_list,ExtentList & extent_list,const general_storage_order<NumDims> & storage)
```

AST · строки 330–347

```
334 Объявляет — index stride = 1;
335 Цикл — for (size_type n = 0; n != NumDims; ++n)
336   Объявляет — index stride_sign = +1;
338   Если (!storage.ascending(storage.ordering(n)))
339     Записывает в stride_sign значение -1
343   Записывает в stride_list[storage.ordering(n)] значение stride * stride_sign
345   Обновляет stride операцией *= с extent_list[storage.ordering(n)]
```

<a id="sym-1698195"></a>

## boost::detail::multi_array::multi_array_impl_base::calculate_origin_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 354 · function

```
index boost::detail::multi_array::multi_array_impl_base::calculate_origin_offset(const StrideList & stride_list,const ExtentList & extent_list,const general_storage_order<NumDims> & storage,const BaseList & index_base_list)
```

AST · строки 354–363

```
359 Возвращает calculate_descending_dimension_offset(stride_list,extent_list, storage) + calculate_indexing_offset(stride_list,index_base_list)
```

<a id="sym-1698196"></a>

## boost::detail::multi_array::multi_array_impl_base::calculate_descending_dimension_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 369 · function

```
index boost::detail::multi_array::multi_array_impl_base::calculate_descending_dimension_offset(const StrideList & stride_list,const ExtentList & extent_list,const general_storage_order<NumDims> & storage)
```

AST · строки 369–380

```
373 Объявляет — index offset = 0;
374 Если (!storage.all_dims_ascending())
375   Цикл — for (size_type n = 0; n != NumDims; ++n)
376     Если (!storage.ascending(n))
377       Обновляет offset операцией -= с (extent_list[n] - 1) * stride_list[n]
379 Возвращает offset
```

<a id="sym-1698197"></a>

## boost::detail::multi_array::multi_array_impl_base::calculate_indexing_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 388 · function

```
index boost::detail::multi_array::multi_array_impl_base::calculate_indexing_offset(const StrideList & stride_list,const BaseList & index_base_list)
```

AST · строки 388–395

```
391 Объявляет — index offset = 0;
392 Цикл — for (size_type n = 0; n != NumDims; ++n)
393   Обновляет offset операцией -= с stride_list[n] * index_base_list[n]
394 Возвращает offset
```

<a id="sym-1698198"></a>

## boost::detail::multi_array::multi_array_impl_base::generate_array_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/base.hpp, строка 408 · function

```
ArrayRef boost::detail::multi_array::multi_array_impl_base::generate_array_view(boost::type<ArrayRef>,const boost::detail::multi_array::index_gen<NumDims,NDims> & indices,const size_type * extents,const index * strides,const index * index_bases,TPtr base) const
```

AST · строки 408–491

```
416 Объявляет — boost::array<index,NDims> new_strides;
417 Объявляет — boost::array<index,NDims> new_extents;
419 Объявляет — index offset = 0;
420 Объявляет — size_type dim = 0;
421 Цикл — for (size_type n = 0; n != NumDims; ++n)
424   Объявляет — const index default_start = index_bases[n];
425   Объявляет — const index default_finish = default_start+extents[n];
426   Объявляет — const index_range& current_range = indices.ranges_[n];
427   Объявляет — index start = current_range.get_start(default_start);
428   Объявляет — index finish = current_range.get_finish(default_finish);
429   Объявляет — index stride = current_range.stride();
430   Вызывает BOOST_ASSERT(stride != 0)
440   Объявляет — index len;
441   Если ((finish - start) / stride < 0)
444     Записывает в len значение 0
445   Иначе
448     Объявляет — index shrinkage = stride > 0 ? 1 : -1;
449     Записывает в len значение (finish - start + (stride - shrinkage)) / stride
455   Вызывает BOOST_ASSERT(index_bases[n] <= start && ((start <= index_bases[n]+index(extents[n])) || (start == index_bases[n] && extents[n] == 0)))
459   Ветка препроцессора — #ifndef BOOST_DISABLE_ASSERTS
463     Объявляет — index bound_adjustment = stride < 0 ? 1 : 0;
464     Вызывает BOOST_ASSERT(((index_bases[n] - bound_adjustment) <= finish) && (finish <= (index_bases[n] + index(extents[n]) - bound_adjustment)))
466     Вызывает ignore_unused_variable_warning(bound_adjustment)
472   Обновляет offset операцией += с start * strides[n]
474   Если (!current_range.is_degenerate())
478     Записывает в new_strides[dim] значение stride * strides[n]
481     Записывает в new_extents[dim] значение len
482     Операция — ++dim
485 Вызывает BOOST_ASSERT(dim == NDims)
487 Возвращает ArrayRef(base+offset, new_extents, new_strides)
```

<a id="sym-1698199"></a>

## boost::multi_array_concepts::detail::idgen_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/concept_checks.hpp, строка 41 · function

```
void boost::multi_array_concepts::detail::idgen_helper::call(Array & a,const IdxGen & idgen,Call_Type c)
```

AST · строки 41–43

```
42 Вызывает idgen_helper<N-1>::call(a,idgen[c],c)
```

<a id="sym-1698200"></a>

## boost::multi_array_concepts::detail::idgen_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/concept_checks.hpp, строка 50 · function

```
void boost::multi_array_concepts::detail::idgen_helper::call(Array & a,const IdxGen & idgen,Call_Type)
```

AST · строки 50–52

```
51 Операция — a[ idgen ]
```

<a id="sym-1698201"></a>

## boost::multi_array_concepts::ConstMultiArrayConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/concept_checks.hpp, строка 61 · function

```
void boost::multi_array_concepts::ConstMultiArrayConcept::constraints()
```

AST · строки 61–88

```
63 Вызывает function_requires< boost_concepts::ForwardTraversalConcept<iterator> >()
64 Вызывает function_requires< boost_concepts::ReadableIteratorConcept<iterator> >()
65 Вызывает function_requires< boost_concepts::ForwardTraversalConcept<const_iterator> >()
66 Вызывает function_requires< boost_concepts::ReadableIteratorConcept<const_iterator> >()
69 Операция — a[ id ]
71 Вызывает detail::idgen_helper<NumDims-1>::call(a,idgen[range],id)
74 Вызывает detail::idgen_helper<NumDims-1>::call(a,idgen[range],range)
76 Записывает в st значение a.size()
77 Записывает в st значение a.num_dimensions()
78 Записывает в st значение Array::dimensionality
79 Записывает в st значение a.num_elements()
80 Записывает в stp значение a.shape()
81 Записывает в idp значение a.strides()
82 Записывает в idp значение a.index_bases()
83 Записывает в cit значение a.begin()
84 Записывает в cit значение a.end()
85 Записывает в crit значение a.rbegin()
86 Записывает в crit значение a.rend()
87 Записывает в eltp значение a.origin()
```

<a id="sym-1698202"></a>

## boost::multi_array_concepts::MutableMultiArrayConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/concept_checks.hpp, строка 122 · function

```
void boost::multi_array_concepts::MutableMultiArrayConcept::constraints()
```

AST · строки 122–153

```
125 Вызывает function_requires< boost_concepts::ForwardTraversalConcept<iterator> >()
126 Вызывает function_requires< boost_concepts::ReadableIteratorConcept<iterator> >()
127 Вызывает function_requires< boost_concepts::WritableIteratorConcept<iterator> >()
128 Вызывает function_requires< boost_concepts::ForwardTraversalConcept<const_iterator> >()
129 Вызывает function_requires< boost_concepts::ReadableIteratorConcept<const_iterator> >()
130 Вызывает function_requires< boost::OutputIterator<iterator,value_type> >()
133 Объявляет — value_type vt = a[ id ];
136 Вызывает detail::idgen_helper<NumDims-1>::call(a,idgen[range],id)
139 Вызывает detail::idgen_helper<NumDims-1>::call(a,idgen[range],range)
141 Записывает в st значение a.size()
142 Записывает в st значение a.num_dimensions()
143 Записывает в st значение a.num_elements()
144 Записывает в stp значение a.shape()
145 Записывает в idp значение a.strides()
146 Записывает в idp значение a.index_bases()
147 Записывает в it значение a.begin()
148 Записывает в it значение a.end()
149 Записывает в rit значение a.rbegin()
150 Записывает в rit значение a.rend()
151 Записывает в eltp значение a.origin()
152 Вызывает const_constraints(a)
```

<a id="sym-1698203"></a>

## boost::multi_array_concepts::MutableMultiArrayConcept::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/concept_checks.hpp, строка 155 · function

```
void boost::multi_array_concepts::MutableMultiArrayConcept::const_constraints(const Array & a)
```

AST · строки 155–176

```
160 Вызывает detail::idgen_helper<NumDims-1>::call(a,idgen[range],id)
163 Вызывает detail::idgen_helper<NumDims-1>::call(a,idgen[range],range)
165 Записывает в st значение a.size()
166 Записывает в st значение a.num_dimensions()
167 Записывает в st значение a.num_elements()
168 Записывает в stp значение a.shape()
169 Записывает в idp значение a.strides()
170 Записывает в idp значение a.index_bases()
171 Записывает в cit значение a.begin()
172 Записывает в cit значение a.end()
173 Записывает в crit значение a.rbegin()
174 Записывает в crit значение a.rend()
175 Записывает в eltp значение a.origin()
```

<a id="sym-1698204"></a>

## boost::detail::multi_array::copy_dispatch::copy_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/copy_array.hpp, строка 32 · function

```
void boost::detail::multi_array::copy_dispatch::copy_array(SourceIterator first,SourceIterator last,DestIterator result)
```

AST · строки 32–37

```
34 Цикл с условием — while (first != last)
35   Вызывает copy_array(*first++,*result++)
```

<a id="sym-1698205"></a>

## boost::detail::multi_array::copy_dispatch::copy_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/copy_array.hpp, строка 42 · function

```
void boost::detail::multi_array::copy_dispatch::copy_array(const Array1 & source,Array2 dest)
```

AST · строки 42–44

```
43 Вызывает copy_array(source.begin(),source.end(),dest.begin())
```

<a id="sym-1698206"></a>

## boost::detail::multi_array::copy_dispatch::copy_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/copy_array.hpp, строка 46 · function

```
void boost::detail::multi_array::copy_dispatch::copy_array(const Element & source,Element & dest)
```

Выполняет присваивание dest из source. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–48

```
47 Записывает в dest значение source
```

<a id="sym-1698207"></a>

## boost::detail::multi_array::copy_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/copy_array.hpp, строка 54 · function

```
void boost::detail::multi_array::copy_array(Array1 & source,Array2 & dest)
```

AST · строки 54–61

```
55 Вызывает BOOST_ASSERT(std::equal(source.shape(),source.shape()+source.num_dimensions(), dest.shape()))
58 Операция — typedef typename Array1::element element_type;
59 Вызывает copy_dispatch<element_type>:: copy_array(source.begin(),source.end(),dest.begin())
```

<a id="sym-1698208"></a>

## boost::detail::multi_array::extent_gen::extent_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/extent_gen.hpp, строка 43 · function

```
boost::detail::multi_array::extent_gen::extent_gen()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1698209"></a>

## boost::detail::multi_array::extent_gen::extent_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/extent_gen.hpp, строка 46 · function

```
boost::detail::multi_array::extent_gen::extent_gen(const extent_gen<NumRanges-1> & rhs,const range & a_range)
```

AST · строки 46–51

```
49 Вызывает std::copy(rhs.ranges_.begin(),rhs.ranges_.end(),ranges_.begin())
50 Записывает в *ranges_.rbegin() значение a_range
```

<a id="sym-1698210"></a>

## boost::detail::multi_array::extent_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/extent_gen.hpp, строка 54 · function

```
extent_gen<NumRanges+1> boost::detail::multi_array::extent_gen::operator [](const range & a_range)
```

AST · строки 54–57

```
56 Возвращает extent_gen<NumRanges+1>(*this,a_range)
```

<a id="sym-1698211"></a>

## boost::detail::multi_array::extent_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/extent_gen.hpp, строка 60 · function

```
extent_gen<NumRanges+1> boost::detail::multi_array::extent_gen::operator [](index idx)
```

AST · строки 60–63

```
62 Возвращает extent_gen<NumRanges+1>(*this,range(0,idx))
```

<a id="sym-1698212"></a>

## boost::detail::multi_array::extent_gen::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/extent_gen.hpp, строка 65 · function

```
extent_gen<0> boost::detail::multi_array::extent_gen::extents()
```

AST · строки 65–67

```
66 Возвращает extent_gen<0>()
```

<a id="sym-1698213"></a>

## boost::detail::multi_array::extent_range::extent_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/extent_range.hpp, строка 29 · function

```
boost::detail::multi_array::extent_range::extent_range(index start,index finish)
```

AST · строки 29–30

```
29 Инициализирует — : super_type(start,finish)
30 Пустое тело функции.
```

<a id="sym-1698214"></a>

## boost::detail::multi_array::extent_range::extent_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/extent_range.hpp, строка 32 · function

```
boost::detail::multi_array::extent_range::extent_range(index finish)
```

AST · строки 32–33

```
32 Инициализирует — : super_type(0,finish)
33 Пустое тело функции.
```

<a id="sym-1698215"></a>

## boost::detail::multi_array::extent_range::extent_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/extent_range.hpp, строка 35 · function

```
boost::detail::multi_array::extent_range::extent_range()
```

AST · строки 35–35

```
35 Инициализирует — : super_type(0,0)
35 Пустое тело функции.
```

<a id="sym-1698216"></a>

## boost::detail::multi_array::extent_range::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/extent_range.hpp, строка 37 · function

```
index boost::detail::multi_array::extent_range::start() const
```

AST · строки 37–37

```
37 Возвращает super_type::first
```

<a id="sym-1698217"></a>

## boost::detail::multi_array::extent_range::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/extent_range.hpp, строка 39 · function

```
index boost::detail::multi_array::extent_range::finish() const
```

AST · строки 39–39

```
39 Возвращает super_type::second
```

<a id="sym-1698218"></a>

## boost::detail::multi_array::extent_range::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/extent_range.hpp, строка 41 · function

```
size_type boost::detail::multi_array::extent_range::size() const
```

AST · строки 41–41

```
41 Возвращает super_type::second - super_type::first
```

<a id="sym-1698219"></a>

## boost::detail::multi_array::index_gen::index_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_gen.hpp, строка 43 · function

```
boost::detail::multi_array::index_gen::index_gen()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1698220"></a>

## boost::detail::multi_array::index_gen::index_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_gen.hpp, строка 46 · function

```
boost::detail::multi_array::index_gen::index_gen(const index_gen<NumRanges-1,ND> & rhs,const range & r)
```

AST · строки 46–51

```
49 Вызывает std::copy(rhs.ranges_.begin(),rhs.ranges_.end(),ranges_.begin())
50 Записывает в *ranges_.rbegin() значение r
```

<a id="sym-1698221"></a>

## boost::detail::multi_array::index_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_gen.hpp, строка 54 · function

```
index_gen<NumRanges+1,NumDims+1> boost::detail::multi_array::index_gen::operator [](const range & r) const
```

AST · строки 54–60

```
56 Объявляет — index_gen<NumRanges+1,NumDims+1> tmp;
57 Вызывает std::copy(ranges_.begin(),ranges_.end(),tmp.ranges_.begin())
58 Записывает в *tmp.ranges_.rbegin() значение r
59 Возвращает tmp
```

<a id="sym-1698222"></a>

## boost::detail::multi_array::index_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_gen.hpp, строка 63 · function

```
index_gen<NumRanges+1,NumDims> boost::detail::multi_array::index_gen::operator [](index idx) const
```

AST · строки 63–69

```
65 Объявляет — index_gen<NumRanges+1,NumDims> tmp;
66 Вызывает std::copy(ranges_.begin(),ranges_.end(),tmp.ranges_.begin())
67 Записывает в *tmp.ranges_.rbegin() значение range(idx)
68 Возвращает tmp
```

<a id="sym-1698223"></a>

## boost::detail::multi_array::index_gen::indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_gen.hpp, строка 71 · function

```
index_gen<0,0> boost::detail::multi_array::index_gen::indices()
```

AST · строки 71–73

```
72 Возвращает index_gen<0,0>()
```

<a id="sym-1698224"></a>

## boost::detail::multi_array::index_range::from_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 39 · function

```
index boost::detail::multi_array::index_range::from_start()
```

AST · строки 39–40

```
40 Возвращает (std::numeric_limits<index>::min)()
```

<a id="sym-1698225"></a>

## boost::detail::multi_array::index_range::to_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 42 · function

```
index boost::detail::multi_array::index_range::to_end()
```

AST · строки 42–43

```
43 Возвращает (std::numeric_limits<index>::max)()
```

<a id="sym-1698226"></a>

## boost::detail::multi_array::index_range::index_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 47 · function

```
boost::detail::multi_array::index_range::index_range()
```

AST · строки 47–53

```
49 Записывает в start_ значение from_start()
50 Записывает в finish_ значение to_end()
51 Записывает в stride_ значение 1
52 Записывает в degenerate_ значение false
```

<a id="sym-1698227"></a>

## boost::detail::multi_array::index_range::index_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 55 · function

```
boost::detail::multi_array::index_range::index_range(index pos)
```

AST · строки 55–61

```
57 Записывает в start_ значение pos
58 Записывает в finish_ значение pos+1
59 Записывает в stride_ значение 1
60 Записывает в degenerate_ значение true
```

<a id="sym-1698228"></a>

## boost::detail::multi_array::index_range::index_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 63 · function

```
boost::detail::multi_array::index_range::index_range(index start,index finish,index stride=1)
```

AST · строки 63–66

```
64 Инициализирует — : start_(start), finish_(finish), stride_(stride), degenerate_(false)
66 Пустое тело функции.
```

<a id="sym-1698229"></a>

## boost::detail::multi_array::index_range::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 70 · function

```
index_range & boost::detail::multi_array::index_range::start(index s)
```

Границы Ctags · строки 70–74

```
71 Записывает в start_ значение s
72 Записывает в degenerate_ значение false
73 Возвращает *this
```

<a id="sym-1698230"></a>

## boost::detail::multi_array::index_range::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 76 · function

```
index_range & boost::detail::multi_array::index_range::finish(index f)
```

Границы Ctags · строки 76–80

```
77 Записывает в finish_ значение f
78 Записывает в degenerate_ значение false
79 Возвращает *this
```

<a id="sym-1698231"></a>

## boost::detail::multi_array::index_range::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 82 · function

```
index_range & boost::detail::multi_array::index_range::stride(index s)
```

Границы Ctags · строки 82–82

```
82 Записывает в stride_ значение s
82 Возвращает *this
```

<a id="sym-1698232"></a>

## boost::detail::multi_array::index_range::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 84 · function

```
index boost::detail::multi_array::index_range::start() const
```

AST · строки 84–87

```
86 Возвращает start_
```

<a id="sym-1698233"></a>

## boost::detail::multi_array::index_range::get_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 89 · function

```
index boost::detail::multi_array::index_range::get_start(index low_index_range=index_range::from_start ()) const
```

AST · строки 89–94

```
91 Если (start_ == from_start())
92   Возвращает low_index_range
93 Возвращает start_
```

<a id="sym-1698234"></a>

## boost::detail::multi_array::index_range::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 96 · function

```
index boost::detail::multi_array::index_range::finish() const
```

AST · строки 96–99

```
98 Возвращает finish_
```

<a id="sym-1698235"></a>

## boost::detail::multi_array::index_range::get_finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 101 · function

```
index boost::detail::multi_array::index_range::get_finish(index high_index_range=index_range::to_end ()) const
```

AST · строки 101–106

```
103 Если (finish_ == to_end())
104   Возвращает high_index_range
105 Возвращает finish_
```

<a id="sym-1698236"></a>

## boost::detail::multi_array::index_range::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 108 · function

```
index boost::detail::multi_array::index_range::stride() const
```

AST · строки 108–108

```
108 Возвращает stride_
```

<a id="sym-1698237"></a>

## boost::detail::multi_array::index_range::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 110 · function

```
size_type boost::detail::multi_array::index_range::size(index idx) const
```

AST · строки 110–114

```
112 Возвращает (start_ == from_start() || finish_ == to_end()) ? idx : ((finish_ - start_) / stride_)
```

<a id="sym-1698238"></a>

## boost::detail::multi_array::index_range::set_index_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 116 · function

```
void boost::detail::multi_array::index_range::set_index_range(index start,index finish,index stride=1)
```

AST · строки 116–121

```
118 Записывает в start_ значение start
119 Записывает в finish_ значение finish
120 Записывает в stride_ значение stride
```

<a id="sym-1698239"></a>

## boost::detail::multi_array::index_range::all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 123 · function

```
index_range boost::detail::multi_array::index_range::all()
```

AST · строки 123–124

```
124 Возвращает index_range(from_start(), to_end(), 1)
```

<a id="sym-1698240"></a>

## boost::detail::multi_array::index_range::is_degenerate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 126 · function

```
bool boost::detail::multi_array::index_range::is_degenerate() const
```

AST · строки 126–126

```
126 Возвращает degenerate_
```

<a id="sym-1698241"></a>

## boost::detail::multi_array::index_range::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 128 · function

```
index_range boost::detail::multi_array::index_range::operator -(index shift) const
```

Возвращает результат index_range с аргументами start_ - shift, finish_ - shift, stride_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает index_range(start_ - shift, finish_ - shift, stride_)
```

<a id="sym-1698242"></a>

## boost::detail::multi_array::index_range::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 133 · function

```
index_range boost::detail::multi_array::index_range::operator +(index shift) const
```

Возвращает результат index_range с аргументами start_ + shift, finish_ + shift, stride_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает index_range(start_ + shift, finish_ + shift, stride_)
```

<a id="sym-1698243"></a>

## boost::detail::multi_array::index_range::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 138 · function

```
index boost::detail::multi_array::index_range::operator [](unsigned i) const
```

AST · строки 138–141

```
140 Возвращает start_ + i * stride_
```

<a id="sym-1698244"></a>

## boost::detail::multi_array::index_range::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 143 · function

```
index boost::detail::multi_array::index_range::operator ()(unsigned i) const
```

AST · строки 143–146

```
145 Возвращает start_ + i * stride_
```

<a id="sym-1698245"></a>

## boost::detail::multi_array::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 161 · function

```
index_range<Index,SizeType> boost::detail::multi_array::operator <=(Index s,const index_range<Index,SizeType> & r)
```

AST · строки 161–164

```
163 Возвращает index_range<Index,SizeType>(s, r.finish(), r.stride())
```

<a id="sym-1698246"></a>

## boost::detail::multi_array::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 169 · function

```
index_range<Index,SizeType> boost::detail::multi_array::operator <(Index s,const index_range<Index,SizeType> & r)
```

AST · строки 169–172

```
171 Возвращает index_range<Index,SizeType>(s + 1, r.finish(), r.stride())
```

<a id="sym-1698247"></a>

## boost::detail::multi_array::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 177 · function

```
index_range<Index,SizeType> boost::detail::multi_array::operator <(const index_range<Index,SizeType> & r,Index f)
```

AST · строки 177–180

```
179 Возвращает index_range<Index,SizeType>(r.start(), f, r.stride())
```

<a id="sym-1698248"></a>

## boost::detail::multi_array::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/index_range.hpp, строка 185 · function

```
index_range<Index,SizeType> boost::detail::multi_array::operator <=(const index_range<Index,SizeType> & r,Index f)
```

AST · строки 185–188

```
187 Возвращает index_range<Index,SizeType>(r.start(), f + 1, r.stride())
```

<a id="sym-1698249"></a>

## boost::detail::multi_array::operator_arrow_proxy::operator_arrow_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/iterator.hpp, строка 38 · function

```
boost::detail::multi_array::operator_arrow_proxy::operator_arrow_proxy(T const & px)
```

AST · строки 38–38

```
38 Инициализирует — : value_(px)
38 Пустое тело функции.
```

<a id="sym-1698250"></a>

## boost::detail::multi_array::operator_arrow_proxy::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/iterator.hpp, строка 39 · function

```
T * boost::detail::multi_array::operator_arrow_proxy::operator ->() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 39–39

```
39 Возвращает &value_
```

<a id="sym-1698251"></a>

## boost::detail::multi_array::operator_arrow_proxy::operator T*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/iterator.hpp, строка 42 · function

```
boost::detail::multi_array::operator_arrow_proxy::operator T*() const
```

Применяет унарный оператор & к value_ и возвращает результат.

Границы Ctags · строки 42–42

```
42 Возвращает &value_
```

<a id="sym-1698252"></a>

## boost::detail::multi_array::array_iterator::array_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/iterator.hpp, строка 95 · function

```
boost::detail::multi_array::array_iterator::array_iterator()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1698253"></a>

## boost::detail::multi_array::array_iterator::array_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/iterator.hpp, строка 97 · function

```
boost::detail::multi_array::array_iterator::array_iterator(index idx,TPtr base,const size_type * extents,const index * strides,const index * index_base)
```

AST · строки 97–101

```
99 Инициализирует — : idx_(idx), base_(base), extents_(extents), strides_(strides), index_base_(index_base)
101 Пустое тело функции.
```

<a id="sym-1698254"></a>

## boost::detail::multi_array::array_iterator::array_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/iterator.hpp, строка 104 · function

```
boost::detail::multi_array::array_iterator::array_iterator(const array_iterator<T,OPtr,NumDims,ORef,Cat> & rhs,typename boost::enable_if_convertible<OPtr,TPtr>::type * =0)
```

AST · строки 104–109

```
108 Инициализирует — : idx_(rhs.idx_), base_(rhs.base_), extents_(rhs.extents_), strides_(rhs.strides_), index_base_(rhs.index_base_)
109 Пустое тело функции.
```

<a id="sym-1698255"></a>

## boost::detail::multi_array::array_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/iterator.hpp, строка 114 · function

```
operator_arrow_proxy<reference> boost::detail::multi_array::array_iterator::operator ->() const
```

AST · строки 114–117

```
116 Возвращает operator_arrow_proxy<reference>(this->dereference())
```

<a id="sym-1698256"></a>

## boost::detail::multi_array::array_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/iterator.hpp, строка 120 · function

```
reference boost::detail::multi_array::array_iterator::dereference() const
```

AST · строки 120–129

```
122 Операция — typedef typename value_accessor_generator<T,NumDims>::type accessor;
123 Возвращает accessor::access(boost::type<reference>(), idx_, base_, extents_, strides_, index_base_)
```

<a id="sym-1698257"></a>

## boost::detail::multi_array::array_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/iterator.hpp, строка 131 · function

```
void boost::detail::multi_array::array_iterator::increment()
```

AST · строки 131–131

```
131 Операция — ++idx_
```

<a id="sym-1698258"></a>

## boost::detail::multi_array::array_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/iterator.hpp, строка 132 · function

```
void boost::detail::multi_array::array_iterator::decrement()
```

AST · строки 132–132

```
132 Операция — --idx_
```

<a id="sym-1698259"></a>

## boost::detail::multi_array::array_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/iterator.hpp, строка 135 · function

```
bool boost::detail::multi_array::array_iterator::equal(IteratorAdaptor & rhs) const
```

AST · строки 135–145

```
136 Объявляет — const std::size_t N = NumDims::value;
137 Возвращает (idx_ == rhs.idx_) && (base_ == rhs.base_) && ( (extents_ == rhs.extents_) || std::equal(extents_,extents_+N,rhs.extents_) ) && ( (strides_ == rhs.strides_) || std::equal(strides_,strides_+N,rhs.strides_) ) && ( (index_base_ == rhs.index_base_) || std::equal(index_base_,index_base_+N,rhs.index_base_) )
```

<a id="sym-1698260"></a>

## boost::detail::multi_array::array_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/iterator.hpp, строка 148 · function

```
void boost::detail::multi_array::array_iterator::advance(DifferenceType n)
```

AST · строки 148–150

```
149 Обновляет idx_ операцией += с n
```

<a id="sym-1698261"></a>

## boost::detail::multi_array::array_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/iterator.hpp, строка 154 · function

```
facade_type::difference_type boost::detail::multi_array::array_iterator::distance_to(IteratorAdaptor & rhs) const
```

AST · строки 154–156

```
155 Возвращает rhs.idx_ - idx_
```

<a id="sym-1698262"></a>

## boost::const_multi_array_ref::const_multi_array_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 80 · function

```
boost::const_multi_array_ref::const_multi_array_ref(const const_multi_array_ref<T,NumDims,OPtr> & other)
```

AST · строки 80–87

```
81 Инициализирует — : base_(other.base_), storage_(other.storage_), extent_list_(other.extent_list_), stride_list_(other.stride_list_), index_base_list_(other.index_base_list_), origin_offset_(other.origin_offset_), directional_offset_(other.directional_offset_), num_elements_(other.num_elements_)
87 Пустое тело функции.
```

<a id="sym-1698263"></a>

## boost::const_multi_array_ref::const_multi_array_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 90 · function

```
boost::const_multi_array_ref::const_multi_array_ref(TPtr base,const ExtentList & extents)
```

AST · строки 90–97

```
90 Инициализирует — : base_(base), storage_(c_storage_order())
92 Вызывает boost::function_requires< CollectionConcept<ExtentList> >()
95 Вызывает index_base_list_.assign(0)
96 Вызывает init_multi_array_ref(extents.begin())
```

<a id="sym-1698264"></a>

## boost::const_multi_array_ref::const_multi_array_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 100 · function

```
boost::const_multi_array_ref::const_multi_array_ref(TPtr base,const ExtentList & extents,const general_storage_order<NumDims> & so)
```

AST · строки 100–108

```
101 Инициализирует — : base_(base), storage_(so)
103 Вызывает boost::function_requires< CollectionConcept<ExtentList> >()
106 Вызывает index_base_list_.assign(0)
107 Вызывает init_multi_array_ref(extents.begin())
```

<a id="sym-1698265"></a>

## boost::const_multi_array_ref::const_multi_array_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 110 · function

```
boost::const_multi_array_ref::const_multi_array_ref(TPtr base,const detail::multi_array::extent_gen<NumDims> & ranges)
```

AST · строки 110–116

```
112 Инициализирует — : base_(base), storage_(c_storage_order())
115 Вызывает init_from_extent_gen(ranges)
```

<a id="sym-1698266"></a>

## boost::const_multi_array_ref::const_multi_array_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 118 · function

```
boost::const_multi_array_ref::const_multi_array_ref(TPtr base,const detail::multi_array::extent_gen<NumDims> & ranges,const general_storage_order<NumDims> & so)
```

AST · строки 118–125

```
121 Инициализирует — : base_(base), storage_(so)
124 Вызывает init_from_extent_gen(ranges)
```

<a id="sym-1698267"></a>

## boost::const_multi_array_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 128 · function

```
void boost::const_multi_array_ref::assign(InputIterator begin,InputIterator end)
```

AST · строки 128–138

```
129 Вызывает boost::function_requires<InputIteratorConcept<InputIterator> >()
131 Объявляет — InputIterator in_iter = begin;
132 Объявляет — T* out_iter = base_;
133 Объявляет — std::size_t copy_count=0;
134 Цикл с условием — while (in_iter != end && copy_count < num_elements_)
135   Записывает в *out_iter++ значение *in_iter++
136   Операция — copy_count++
```

<a id="sym-1698268"></a>

## boost::const_multi_array_ref::reindex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 147 · function

```
void boost::const_multi_array_ref::reindex(const BaseList & values)
```

AST · строки 147–155

```
148 Вызывает boost::function_requires< CollectionConcept<BaseList> >()
150 Вызывает boost::detail::multi_array:: copy_n(values.begin(),num_dimensions(),index_base_list_.begin())
152 Записывает в origin_offset_ значение this->calculate_origin_offset(stride_list_,extent_list_, storage_,index_base_list_)
```

<a id="sym-1698269"></a>

## boost::const_multi_array_ref::reindex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 157 · function

```
void boost::const_multi_array_ref::reindex(index value)
```

AST · строки 157–162

```
158 Вызывает index_base_list_.assign(value)
159 Записывает в origin_offset_ значение this->calculate_origin_offset(stride_list_,extent_list_, storage_,index_base_list_)
```

<a id="sym-1698270"></a>

## boost::const_multi_array_ref::reshape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 165 · function

```
void boost::const_multi_array_ref::reshape(const SizeList & extents)
```

AST · строки 165–178

```
166 Вызывает boost::function_requires< CollectionConcept<SizeList> >()
168 Вызывает BOOST_ASSERT(num_elements_ == std::accumulate(extents.begin(),extents.end(), size_type(1),std::multiplies<size_type>()))
172 Вызывает std::copy(extents.begin(),extents.end(),extent_list_.begin())
173 Вызывает this->compute_strides(stride_list_,extent_list_,storage_)
175 Записывает в origin_offset_ значение this->calculate_origin_offset(stride_list_,extent_list_, storage_,index_base_list_)
```

<a id="sym-1698271"></a>

## boost::const_multi_array_ref::num_dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 180 · function

```
size_type boost::const_multi_array_ref::num_dimensions() const
```

AST · строки 180–180

```
180 Возвращает NumDims
```

<a id="sym-1698272"></a>

## boost::const_multi_array_ref::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 182 · function

```
size_type boost::const_multi_array_ref::size() const
```

Возвращает результат extent_list_.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает extent_list_.front()
```

<a id="sym-1698273"></a>

## boost::const_multi_array_ref::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 185 · function

```
size_type boost::const_multi_array_ref::max_size() const
```

Возвращает результат num_elements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает num_elements()
```

<a id="sym-1698274"></a>

## boost::const_multi_array_ref::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 187 · function

```
bool boost::const_multi_array_ref::empty() const
```

AST · строки 187–187

```
187 Возвращает size() == 0
```

<a id="sym-1698275"></a>

## boost::const_multi_array_ref::shape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 189 · function

```
const size_type * boost::const_multi_array_ref::shape() const
```

Возвращает результат extent_list_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–191

```
190 Возвращает extent_list_.data()
```

<a id="sym-1698276"></a>

## boost::const_multi_array_ref::strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 193 · function

```
const index * boost::const_multi_array_ref::strides() const
```

Возвращает результат stride_list_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–195

```
194 Возвращает stride_list_.data()
```

<a id="sym-1698277"></a>

## boost::const_multi_array_ref::origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 197 · function

```
const element * boost::const_multi_array_ref::origin() const
```

AST · строки 197–197

```
197 Возвращает base_+origin_offset_
```

<a id="sym-1698278"></a>

## boost::const_multi_array_ref::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 198 · function

```
const element * boost::const_multi_array_ref::data() const
```

AST · строки 198–198

```
198 Возвращает base_
```

<a id="sym-1698279"></a>

## boost::const_multi_array_ref::num_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 200 · function

```
size_type boost::const_multi_array_ref::num_elements() const
```

AST · строки 200–200

```
200 Возвращает num_elements_
```

<a id="sym-1698280"></a>

## boost::const_multi_array_ref::index_bases

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 202 · function

```
const index * boost::const_multi_array_ref::index_bases() const
```

Возвращает результат index_base_list_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–204

```
203 Возвращает index_base_list_.data()
```

<a id="sym-1698281"></a>

## boost::const_multi_array_ref::storage_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 207 · function

```
const storage_order_type & boost::const_multi_array_ref::storage_order() const
```

Границы Ctags · строки 207–209

```
208 Возвращает storage_
```

<a id="sym-1698282"></a>

## boost::const_multi_array_ref::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 212 · function

```
const element & boost::const_multi_array_ref::operator ()(IndexList indices) const
```

Границы Ctags · строки 212–218

```
213 Вызывает boost::function_requires< CollectionConcept<IndexList> >()
215 Возвращает super_type::access_element(boost::type<const element&>(), indices,origin(), shape(),strides(),index_bases())
```

<a id="sym-1698283"></a>

## boost::const_multi_array_ref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 221 · function

```
const_reference boost::const_multi_array_ref::operator [](index idx) const
```

AST · строки 221–225

```
222 Возвращает super_type::access(boost::type<const_reference>(), idx,origin(), shape(),strides(),index_bases())
```

<a id="sym-1698284"></a>

## boost::const_multi_array_ref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 230 · function

```
const_array_view<NDims>::type boost::const_multi_array_ref::operator [](const detail::multi_array::index_gen<NumDims,NDims> & indices) const
```

AST · строки 230–241

```
233 Операция — typedef typename const_array_view<NDims>::type return_type;
234 Возвращает super_type::generate_array_view(boost::type<return_type>(), indices, shape(), strides(), index_bases(), origin())
```

<a id="sym-1698285"></a>

## boost::const_multi_array_ref::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 243 · function

```
const_iterator boost::const_multi_array_ref::begin() const
```

AST · строки 243–246

```
244 Возвращает const_iterator(*index_bases(),origin(), shape(),strides(),index_bases())
```

<a id="sym-1698286"></a>

## boost::const_multi_array_ref::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 248 · function

```
const_iterator boost::const_multi_array_ref::end() const
```

AST · строки 248–251

```
249 Возвращает const_iterator(*index_bases()+(index)*shape(),origin(), shape(),strides(),index_bases())
```

<a id="sym-1698287"></a>

## boost::const_multi_array_ref::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 253 · function

```
const_reverse_iterator boost::const_multi_array_ref::rbegin() const
```

AST · строки 253–255

```
254 Возвращает const_reverse_iterator(end())
```

<a id="sym-1698288"></a>

## boost::const_multi_array_ref::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 257 · function

```
const_reverse_iterator boost::const_multi_array_ref::rend() const
```

AST · строки 257–259

```
258 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1698289"></a>

## boost::const_multi_array_ref::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 263 · function

```
bool boost::const_multi_array_ref::operator ==(const const_multi_array_ref<T,NumDims,OPtr> & rhs) const
```

AST · строки 263–271

```
266 Если (std::equal(extent_list_.begin(), extent_list_.end(), rhs.extent_list_.begin()))
269   Возвращает std::equal(begin(),end(),rhs.begin())
270 Иначе
270   Возвращает false
```

<a id="sym-1698290"></a>

## boost::const_multi_array_ref::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 274 · function

```
bool boost::const_multi_array_ref::operator <(const const_multi_array_ref<T,NumDims,OPtr> & rhs) const
```

AST · строки 274–278

```
277 Возвращает std::lexicographical_compare(begin(),end(),rhs.begin(),rhs.end())
```

<a id="sym-1698291"></a>

## boost::const_multi_array_ref::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 281 · function

```
bool boost::const_multi_array_ref::operator !=(const const_multi_array_ref<T,NumDims,OPtr> & rhs) const
```

AST · строки 281–285

```
284 Возвращает !(*this == rhs)
```

<a id="sym-1698292"></a>

## boost::const_multi_array_ref::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 288 · function

```
bool boost::const_multi_array_ref::operator >(const const_multi_array_ref<T,NumDims,OPtr> & rhs) const
```

AST · строки 288–292

```
291 Возвращает rhs < *this
```

<a id="sym-1698293"></a>

## boost::const_multi_array_ref::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 295 · function

```
bool boost::const_multi_array_ref::operator <=(const const_multi_array_ref<T,NumDims,OPtr> & rhs) const
```

AST · строки 295–299

```
298 Возвращает !(*this > rhs)
```

<a id="sym-1698294"></a>

## boost::const_multi_array_ref::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 302 · function

```
bool boost::const_multi_array_ref::operator >=(const const_multi_array_ref<T,NumDims,OPtr> & rhs) const
```

AST · строки 302–306

```
305 Возвращает !(*this < rhs)
```

<a id="sym-1698295"></a>

## boost::const_multi_array_ref::set_base_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 319 · function

```
void boost::const_multi_array_ref::set_base_ptr(TPtr new_base)
```

Выполняет присваивание base_ из new_base. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 319–319

```
319 Записывает в base_ значение new_base
```

<a id="sym-1698296"></a>

## boost::const_multi_array_ref::const_multi_array_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 325 · function

```
boost::const_multi_array_ref::const_multi_array_ref(TPtr base,const storage_order_type & so,const index * index_bases,const size_type * extents)
```

AST · строки 325–346

```
328 Инициализирует — : base_(base), storage_(so), origin_offset_(0), directional_offset_(0)
333 Если (index_bases)
334   Вызывает boost::detail::multi_array:: copy_n(index_bases,NumDims,index_base_list_.begin())
336 Иначе
337   Вызывает std::fill_n(index_base_list_.begin(),NumDims,0)
339 Если (extents)
340   Вызывает init_multi_array_ref(extents)
341 Иначе
342   Объявляет — boost::array<index,NumDims> extent_list;
343   Вызывает extent_list.assign(0)
344   Вызывает init_multi_array_ref(extent_list.begin())
```

<a id="sym-1698297"></a>

## boost::const_multi_array_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 360 · prototype

```
const_multi_array_ref & boost::const_multi_array_ref::operator =(const const_multi_array_ref & other)
```

Комментарий исходника

```
const_multi_array_ref cannot be assigned to (no deep copies!)
```

<a id="sym-1698298"></a>

## boost::const_multi_array_ref::init_from_extent_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 362 · function

```
void boost::const_multi_array_ref::init_from_extent_gen(const detail::multi_array::extent_gen<NumDims> & ranges)
```

AST · строки 362–380

```
366 Операция — typedef boost::array<index,NumDims> extent_list;
369 Вызывает std::transform(ranges.ranges_.begin(),ranges.ranges_.end(), index_base_list_.begin(), boost::mem_fun_ref(&extent_range::start))
374 Объявляет — extent_list extents;
375 Вызывает std::transform(ranges.ranges_.begin(),ranges.ranges_.end(), extents.begin(), boost::mem_fun_ref(&extent_range::size))
379 Вызывает init_multi_array_ref(extents.begin())
```

<a id="sym-1698299"></a>

## boost::const_multi_array_ref::init_multi_array_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 390 · function

```
void boost::const_multi_array_ref::init_multi_array_ref(InputIterator extents_iter)
```

AST · строки 390–408

```
391 Вызывает boost::function_requires<InputIteratorConcept<InputIterator> >()
393 Вызывает boost::detail::multi_array:: copy_n(extents_iter,num_dimensions(),extent_list_.begin())
397 Записывает в num_elements_ значение std::accumulate(extent_list_.begin(),extent_list_.end(), size_type(1),std::multiplies<size_type>())
400 Вызывает this->compute_strides(stride_list_,extent_list_,storage_)
402 Записывает в origin_offset_ значение this->calculate_origin_offset(stride_list_,extent_list_, storage_,index_base_list_)
405 Записывает в directional_offset_ значение this->calculate_descending_dimension_offset(stride_list_,extent_list_, storage_)
```

<a id="sym-1698300"></a>

## boost::multi_array_ref::multi_array_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 445 · function

```
boost::multi_array_ref::multi_array_ref(T * base,const ExtentList & extents)
```

AST · строки 445–449

```
445 Инициализирует — : super_type(base,extents)
447 Вызывает boost::function_requires< CollectionConcept<ExtentList> >()
```

<a id="sym-1698301"></a>

## boost::multi_array_ref::multi_array_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 452 · function

```
boost::multi_array_ref::multi_array_ref(T * base,const ExtentList & extents,const general_storage_order<NumDims> & so)
```

AST · строки 452–457

```
453 Инициализирует — : super_type(base,extents,so)
455 Вызывает boost::function_requires< CollectionConcept<ExtentList> >()
```

<a id="sym-1698302"></a>

## boost::multi_array_ref::multi_array_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 460 · function

```
boost::multi_array_ref::multi_array_ref(T * base,const detail::multi_array::extent_gen<NumDims> & ranges)
```

AST · строки 460–463

```
462 Инициализирует — : super_type(base,ranges)
463 Пустое тело функции.
```

<a id="sym-1698303"></a>

## boost::multi_array_ref::multi_array_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 466 · function

```
boost::multi_array_ref::multi_array_ref(T * base,const detail::multi_array::extent_gen<NumDims> & ranges,const general_storage_order<NumDims> & so)
```

AST · строки 466–471

```
470 Инициализирует — : super_type(base,ranges,so)
471 Пустое тело функции.
```

<a id="sym-1698304"></a>

## boost::multi_array_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 476 · function

```
multi_array_ref & boost::multi_array_ref::operator =(const ConstMultiArray & other)
```

Границы Ctags · строки 476–488

```
477 Вызывает function_requires< multi_array_concepts:: ConstMultiArrayConcept<ConstMultiArray,NumDims> >()
482 Вызывает BOOST_ASSERT(other.num_dimensions() == this->num_dimensions())
483 Вызывает BOOST_ASSERT(std::equal(other.shape(),other.shape()+this->num_dimensions(), this->shape()))
486 Вызывает std::copy(other.begin(),other.end(),this->begin())
487 Возвращает *this
```

<a id="sym-1698305"></a>

## boost::multi_array_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 490 · function

```
multi_array_ref & boost::multi_array_ref::operator =(const multi_array_ref & other)
```

Границы Ctags · строки 490–502

```
491 Если (&other != this)
494   Вызывает BOOST_ASSERT(other.num_dimensions() == this->num_dimensions())
495   Вызывает BOOST_ASSERT(std::equal(other.shape(), other.shape()+this->num_dimensions(), this->shape()))
499   Вызывает std::copy(other.begin(),other.end(),this->begin())
501 Возвращает *this
```

<a id="sym-1698306"></a>

## boost::multi_array_ref::origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 504 · function

```
element * boost::multi_array_ref::origin()
```

AST · строки 504–504

```
504 Возвращает super_type::base_+super_type::origin_offset_
```

<a id="sym-1698307"></a>

## boost::multi_array_ref::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 506 · function

```
element * boost::multi_array_ref::data()
```

AST · строки 506–506

```
506 Возвращает super_type::base_
```

<a id="sym-1698308"></a>

## boost::multi_array_ref::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 509 · function

```
element & boost::multi_array_ref::operator ()(const IndexList & indices)
```

Границы Ctags · строки 509–516

```
510 Вызывает boost::function_requires< CollectionConcept<IndexList> >()
512 Возвращает super_type::access_element(boost::type<element&>(), indices,origin(), this->shape(),this->strides(), this->index_bases())
```

<a id="sym-1698309"></a>

## boost::multi_array_ref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 519 · function

```
reference boost::multi_array_ref::operator [](index idx)
```

AST · строки 519–524

```
520 Возвращает super_type::access(boost::type<reference>(), idx,origin(), this->shape(),this->strides(), this->index_bases())
```

<a id="sym-1698310"></a>

## boost::multi_array_ref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 530 · function

```
array_view<NDims>::type boost::multi_array_ref::operator [](const detail::multi_array::index_gen<NumDims,NDims> & indices)
```

AST · строки 530–540

```
532 Операция — typedef typename array_view<NDims>::type return_type;
533 Возвращает super_type::generate_array_view(boost::type<return_type>(), indices, this->shape(), this->strides(), this->index_bases(), origin())
```

<a id="sym-1698311"></a>

## boost::multi_array_ref::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 543 · function

```
iterator boost::multi_array_ref::begin()
```

AST · строки 543–546

```
544 Возвращает iterator(*this->index_bases(),origin(),this->shape(), this->strides(),this->index_bases())
```

<a id="sym-1698312"></a>

## boost::multi_array_ref::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 548 · function

```
iterator boost::multi_array_ref::end()
```

AST · строки 548–552

```
549 Возвращает iterator(*this->index_bases()+(index)*this->shape(),origin(), this->shape(),this->strides(), this->index_bases())
```

<a id="sym-1698313"></a>

## boost::multi_array_ref::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 555 · function

```
reverse_iterator boost::multi_array_ref::rbegin()
```

AST · строки 555–558

```
556 Объявляет — reverse_iterator ri(end());
557 Возвращает ri
```

<a id="sym-1698314"></a>

## boost::multi_array_ref::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 560 · function

```
reverse_iterator boost::multi_array_ref::rend()
```

AST · строки 560–563

```
561 Объявляет — reverse_iterator ri(begin());
562 Возвращает ri
```

<a id="sym-1698315"></a>

## boost::multi_array_ref::origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 568 · function

```
const element * boost::multi_array_ref::origin() const
```

Возвращает результат super_type::origin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–568

```
568 Возвращает super_type::origin()
```

<a id="sym-1698316"></a>

## boost::multi_array_ref::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 569 · function

```
const element * boost::multi_array_ref::data() const
```

Возвращает результат super_type::data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–569

```
569 Возвращает super_type::data()
```

<a id="sym-1698317"></a>

## boost::multi_array_ref::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 572 · function

```
const element & boost::multi_array_ref::operator ()(const IndexList & indices) const
```

Границы Ctags · строки 572–576

```
573 Вызывает boost::function_requires< CollectionConcept<IndexList> >()
575 Возвращает super_type::operator()(indices)
```

<a id="sym-1698318"></a>

## boost::multi_array_ref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 578 · function

```
const_reference boost::multi_array_ref::operator [](index idx) const
```

AST · строки 578–583

```
579 Возвращает super_type::access(boost::type<const_reference>(), idx,origin(), this->shape(),this->strides(), this->index_bases())
```

<a id="sym-1698319"></a>

## boost::multi_array_ref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 588 · function

```
const_array_view<NDims>::type boost::multi_array_ref::operator [](const detail::multi_array::index_gen<NumDims,NDims> & indices) const
```

AST · строки 588–592

```
591 Возвращает super_type::operator[](indices)
```

<a id="sym-1698320"></a>

## boost::multi_array_ref::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 594 · function

```
const_iterator boost::multi_array_ref::begin() const
```

Возвращает результат super_type::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–596

```
595 Возвращает super_type::begin()
```

<a id="sym-1698321"></a>

## boost::multi_array_ref::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 598 · function

```
const_iterator boost::multi_array_ref::end() const
```

Возвращает результат super_type::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–600

```
599 Возвращает super_type::end()
```

<a id="sym-1698322"></a>

## boost::multi_array_ref::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 602 · function

```
const_reverse_iterator boost::multi_array_ref::rbegin() const
```

Возвращает результат super_type::rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–604

```
603 Возвращает super_type::rbegin()
```

<a id="sym-1698323"></a>

## boost::multi_array_ref::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 606 · function

```
const_reverse_iterator boost::multi_array_ref::rend() const
```

Возвращает результат super_type::rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–608

```
607 Возвращает super_type::rend()
```

<a id="sym-1698324"></a>

## boost::multi_array_ref::multi_array_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/multi_array_ref.hpp, строка 612 · function

```
boost::multi_array_ref::multi_array_ref(T * base,const storage_order_type & so,const index * index_bases,const size_type * extents)
```

AST · строки 612–616

```
615 Инициализирует — : super_type(base,so,index_bases,extents)
616 Пустое тело функции.
```

<a id="sym-1698325"></a>

## boost::general_storage_order::general_storage_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/storage_order.hpp, строка 37 · function

```
boost::general_storage_order::general_storage_order(OrderingIter ordering,AscendingIter ascending)
```

AST · строки 37–41

```
39 Вызывает boost::detail::multi_array::copy_n(ordering,NumDims,ordering_.begin())
40 Вызывает boost::detail::multi_array::copy_n(ascending,NumDims,ascending_.begin())
```

<a id="sym-1698326"></a>

## boost::general_storage_order::general_storage_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/storage_order.hpp, строка 47 · function

```
boost::general_storage_order::general_storage_order(const c_storage_order &)
```

AST · строки 47–52

```
48 Цикл — for (size_type i=0; i != NumDims; ++i)
49   Записывает в ordering_[i] значение NumDims - 1 - i
51 Вызывает ascending_.assign(true)
```

<a id="sym-1698327"></a>

## boost::general_storage_order::general_storage_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/storage_order.hpp, строка 54 · function

```
boost::general_storage_order::general_storage_order(const fortran_storage_order &)
```

AST · строки 54–59

```
55 Цикл — for (size_type i=0; i != NumDims; ++i)
56   Записывает в ordering_[i] значение i
58 Вызывает ascending_.assign(true)
```

<a id="sym-1698328"></a>

## boost::general_storage_order::ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/storage_order.hpp, строка 61 · function

```
size_type boost::general_storage_order::ordering(size_type dim) const
```

Возвращает результат индексирования ordering_ значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа ordering_.

AST · строки 61–61

```
61 Возвращает ordering_[dim]
```

<a id="sym-1698329"></a>

## boost::general_storage_order::ascending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/storage_order.hpp, строка 62 · function

```
bool boost::general_storage_order::ascending(size_type dim) const
```

Возвращает результат индексирования ascending_ значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа ascending_.

AST · строки 62–62

```
62 Возвращает ascending_[dim]
```

<a id="sym-1698330"></a>

## boost::general_storage_order::all_dims_ascending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/storage_order.hpp, строка 64 · function

```
bool boost::general_storage_order::all_dims_ascending() const
```

AST · строки 64–67

```
65 Возвращает std::accumulate(ascending_.begin(),ascending_.end(),true, std::logical_and<bool>())
```

<a id="sym-1698331"></a>

## boost::general_storage_order::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/storage_order.hpp, строка 69 · function

```
bool boost::general_storage_order::operator ==(general_storage_order const & rhs) const
```

AST · строки 69–72

```
70 Возвращает (ordering_ == rhs.ordering_) && (ascending_ == rhs.ascending_)
```

<a id="sym-1698332"></a>

## boost::c_storage_order::operator general_storage_order<NumDims>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/storage_order.hpp, строка 87 · function

```
boost::c_storage_order::operator general_storage_order<NumDims>() const
```

Границы Ctags · строки 87–97

```
88 Объявляет — boost::array<size_type,NumDims> ordering;
89 Объявляет — boost::array<bool,NumDims> ascending;
91 Цикл — for (size_type i=0; i != NumDims; ++i)
92   Записывает в ordering[i] значение NumDims - 1 - i
93   Записывает в ascending[i] значение true
95 Возвращает general_storage_order<NumDims>(ordering.begin(), ascending.begin())
```

<a id="sym-1698333"></a>

## boost::fortran_storage_order::operator general_storage_order<NumDims>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/storage_order.hpp, строка 109 · function

```
boost::fortran_storage_order::operator general_storage_order<NumDims>() const
```

Границы Ctags · строки 109–119

```
110 Объявляет — boost::array<size_type,NumDims> ordering;
111 Объявляет — boost::array<bool,NumDims> ascending;
113 Цикл — for (size_type i=0; i != NumDims; ++i)
114   Записывает в ordering[i] значение i
115   Записывает в ascending[i] значение true
117 Возвращает general_storage_order<NumDims>(ordering.begin(), ascending.begin())
```

<a id="sym-1698334"></a>

## boost::detail::multi_array::const_sub_array::const_sub_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 68 · function

```
boost::detail::multi_array::const_sub_array::const_sub_array(const const_sub_array<T,NumDims,OPtr> & rhs)
```

AST · строки 68–71

```
68 Инициализирует — : base_(rhs.base_), extents_(rhs.extents_), strides_(rhs.strides_), index_base_(rhs.index_base_)
70 Пустое тело функции.
```

<a id="sym-1698335"></a>

## boost::detail::multi_array::const_sub_array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 75 · function

```
const_reference boost::detail::multi_array::const_sub_array::operator [](index idx) const
```

AST · строки 75–78

```
76 Возвращает super_type::access(boost::type<const_reference>(), idx,base_,shape(),strides(),index_bases())
```

<a id="sym-1698336"></a>

## boost::detail::multi_array::const_sub_array::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 81 · function

```
const element & boost::detail::multi_array::const_sub_array::operator ()(const IndexList & indices) const
```

Границы Ctags · строки 81–87

```
82 Вызывает boost::function_requires< CollectionConcept<IndexList> >()
84 Возвращает super_type::access_element(boost::type<const element&>(), indices,origin(), shape(),strides(),index_bases())
```

<a id="sym-1698337"></a>

## boost::detail::multi_array::const_sub_array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 92 · function

```
const_array_view<NDims>::type boost::detail::multi_array::const_sub_array::operator [](const boost::detail::multi_array::index_gen<NumDims,NDims> & indices) const
```

AST · строки 92–103

```
95 Операция — typedef typename const_array_view<NDims>::type return_type;
96 Возвращает super_type::generate_array_view(boost::type<return_type>(), indices, shape(), strides(), index_bases(), base_)
```

<a id="sym-1698338"></a>

## boost::detail::multi_array::const_sub_array::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 106 · function

```
bool boost::detail::multi_array::const_sub_array::operator <(const const_sub_array<T,NumDims,OPtr> & rhs) const
```

AST · строки 106–108

```
107 Возвращает std::lexicographical_compare(begin(),end(),rhs.begin(),rhs.end())
```

<a id="sym-1698339"></a>

## boost::detail::multi_array::const_sub_array::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 111 · function

```
bool boost::detail::multi_array::const_sub_array::operator ==(const const_sub_array<T,NumDims,OPtr> & rhs) const
```

AST · строки 111–115

```
112 Если (std::equal(shape(),shape()+num_dimensions(),rhs.shape()))
113   Возвращает std::equal(begin(),end(),rhs.begin())
114 Иначе
114   Возвращает false
```

<a id="sym-1698340"></a>

## boost::detail::multi_array::const_sub_array::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 118 · function

```
bool boost::detail::multi_array::const_sub_array::operator !=(const const_sub_array<T,NumDims,OPtr> & rhs) const
```

AST · строки 118–120

```
119 Возвращает !(*this == rhs)
```

<a id="sym-1698341"></a>

## boost::detail::multi_array::const_sub_array::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 123 · function

```
bool boost::detail::multi_array::const_sub_array::operator >(const const_sub_array<T,NumDims,OPtr> & rhs) const
```

AST · строки 123–125

```
124 Возвращает rhs < *this
```

<a id="sym-1698342"></a>

## boost::detail::multi_array::const_sub_array::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 128 · function

```
bool boost::detail::multi_array::const_sub_array::operator <=(const const_sub_array<T,NumDims,OPtr> & rhs) const
```

AST · строки 128–130

```
129 Возвращает !(*this > rhs)
```

<a id="sym-1698343"></a>

## boost::detail::multi_array::const_sub_array::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 133 · function

```
bool boost::detail::multi_array::const_sub_array::operator >=(const const_sub_array<T,NumDims,OPtr> & rhs) const
```

AST · строки 133–135

```
134 Возвращает !(*this < rhs)
```

<a id="sym-1698344"></a>

## boost::detail::multi_array::const_sub_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 137 · function

```
const_iterator boost::detail::multi_array::const_sub_array::begin() const
```

AST · строки 137–140

```
138 Возвращает const_iterator(*index_bases(),origin(), shape(),strides(),index_bases())
```

<a id="sym-1698345"></a>

## boost::detail::multi_array::const_sub_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 142 · function

```
const_iterator boost::detail::multi_array::const_sub_array::end() const
```

AST · строки 142–145

```
143 Возвращает const_iterator(*index_bases()+(index)*shape(),origin(), shape(),strides(),index_bases())
```

<a id="sym-1698346"></a>

## boost::detail::multi_array::const_sub_array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 147 · function

```
const_reverse_iterator boost::detail::multi_array::const_sub_array::rbegin() const
```

AST · строки 147–149

```
148 Возвращает const_reverse_iterator(end())
```

<a id="sym-1698347"></a>

## boost::detail::multi_array::const_sub_array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 151 · function

```
const_reverse_iterator boost::detail::multi_array::const_sub_array::rend() const
```

AST · строки 151–153

```
152 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1698348"></a>

## boost::detail::multi_array::const_sub_array::origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 155 · function

```
TPtr boost::detail::multi_array::const_sub_array::origin() const
```

AST · строки 155–155

```
155 Возвращает base_
```

<a id="sym-1698349"></a>

## boost::detail::multi_array::const_sub_array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 156 · function

```
size_type boost::detail::multi_array::const_sub_array::size() const
```

Возвращает результат индексирования extents_ значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа extents_.

AST · строки 156–156

```
156 Возвращает extents_[0]
```

<a id="sym-1698350"></a>

## boost::detail::multi_array::const_sub_array::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 157 · function

```
size_type boost::detail::multi_array::const_sub_array::max_size() const
```

Возвращает результат num_elements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает num_elements()
```

<a id="sym-1698351"></a>

## boost::detail::multi_array::const_sub_array::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 158 · function

```
bool boost::detail::multi_array::const_sub_array::empty() const
```

AST · строки 158–158

```
158 Возвращает size() == 0
```

<a id="sym-1698352"></a>

## boost::detail::multi_array::const_sub_array::num_dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 159 · function

```
size_type boost::detail::multi_array::const_sub_array::num_dimensions() const
```

AST · строки 159–159

```
159 Возвращает NumDims
```

<a id="sym-1698353"></a>

## boost::detail::multi_array::const_sub_array::shape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 160 · function

```
const size_type * boost::detail::multi_array::const_sub_array::shape() const
```

AST · строки 160–160

```
160 Возвращает extents_
```

<a id="sym-1698354"></a>

## boost::detail::multi_array::const_sub_array::strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 161 · function

```
const index * boost::detail::multi_array::const_sub_array::strides() const
```

AST · строки 161–161

```
161 Возвращает strides_
```

<a id="sym-1698355"></a>

## boost::detail::multi_array::const_sub_array::index_bases

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 162 · function

```
const index * boost::detail::multi_array::const_sub_array::index_bases() const
```

AST · строки 162–162

```
162 Возвращает index_base_
```

<a id="sym-1698356"></a>

## boost::detail::multi_array::const_sub_array::num_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 164 · function

```
size_type boost::detail::multi_array::const_sub_array::num_elements() const
```

AST · строки 164–167

```
165 Возвращает std::accumulate(shape(),shape() + num_dimensions(), size_type(1), std::multiplies<size_type>())
```

<a id="sym-1698357"></a>

## boost::detail::multi_array::const_sub_array::const_sub_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 178 · function

```
boost::detail::multi_array::const_sub_array::const_sub_array(TPtr base,const size_type * extents,const index * strides,const index * index_base)
```

AST · строки 178–184

```
181 Инициализирует — : base_(base), extents_(extents), strides_(strides), index_base_(index_base)
183 Пустое тело функции.
```

<a id="sym-1698358"></a>

## boost::detail::multi_array::const_sub_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 192 · prototype

```
const_sub_array & boost::detail::multi_array::const_sub_array::operator =(const const_sub_array &)
```

Комментарий исходника

```
const_sub_array cannot be assigned to (no deep copies!)
```

<a id="sym-1698359"></a>

## boost::detail::multi_array::sub_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 229 · function

```
sub_array & boost::detail::multi_array::sub_array::operator =(const ConstMultiArray & other)
```

Границы Ctags · строки 229–240

```
230 Вызывает function_requires< boost::multi_array_concepts::ConstMultiArrayConcept< ConstMultiArray, NumDims> >()
234 Вызывает BOOST_ASSERT(other.num_dimensions() == this->num_dimensions())
235 Вызывает BOOST_ASSERT(std::equal(other.shape(),other.shape()+this->num_dimensions(), this->shape()))
238 Вызывает std::copy(other.begin(),other.end(),begin())
239 Возвращает *this
```

<a id="sym-1698360"></a>

## boost::detail::multi_array::sub_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 243 · function

```
sub_array & boost::detail::multi_array::sub_array::operator =(const sub_array & other)
```

Границы Ctags · строки 243–254

```
244 Если (&other != this)
246   Вызывает BOOST_ASSERT(other.num_dimensions() == this->num_dimensions())
247   Вызывает BOOST_ASSERT(std::equal(other.shape(), other.shape()+this->num_dimensions(), this->shape()))
251   Вызывает std::copy(other.begin(),other.end(),begin())
253 Возвращает *this
```

<a id="sym-1698361"></a>

## boost::detail::multi_array::sub_array::origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 256 · function

```
T * boost::detail::multi_array::sub_array::origin()
```

AST · строки 256–256

```
256 Возвращает this->base_
```

<a id="sym-1698362"></a>

## boost::detail::multi_array::sub_array::origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 257 · function

```
const T * boost::detail::multi_array::sub_array::origin() const
```

AST · строки 257–257

```
257 Возвращает this->base_
```

<a id="sym-1698363"></a>

## boost::detail::multi_array::sub_array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 259 · function

```
reference boost::detail::multi_array::sub_array::operator [](index idx)
```

AST · строки 259–263

```
260 Возвращает super_type::access(boost::type<reference>(), idx,this->base_,this->shape(),this->strides(), this->index_bases())
```

<a id="sym-1698364"></a>

## boost::detail::multi_array::sub_array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 268 · function

```
array_view<NDims>::type boost::detail::multi_array::sub_array::operator [](const boost::detail::multi_array::index_gen<NumDims,NDims> & indices)
```

AST · строки 268–278

```
270 Операция — typedef typename array_view<NDims>::type return_type;
271 Возвращает super_type::generate_array_view(boost::type<return_type>(), indices, this->shape(), this->strides(), this->index_bases(), origin())
```

<a id="sym-1698365"></a>

## boost::detail::multi_array::sub_array::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 281 · function

```
element & boost::detail::multi_array::sub_array::operator ()(const IndexList & indices)
```

Границы Ctags · строки 281–288

```
282 Вызывает boost::function_requires< CollectionConcept<IndexList> >()
284 Возвращает super_type::access_element(boost::type<element&>(), indices,origin(), this->shape(),this->strides(), this->index_bases())
```

<a id="sym-1698366"></a>

## boost::detail::multi_array::sub_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 290 · function

```
iterator boost::detail::multi_array::sub_array::begin()
```

AST · строки 290–293

```
291 Возвращает iterator(*this->index_bases(),origin(), this->shape(),this->strides(),this->index_bases())
```

<a id="sym-1698367"></a>

## boost::detail::multi_array::sub_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 295 · function

```
iterator boost::detail::multi_array::sub_array::end()
```

AST · строки 295–298

```
296 Возвращает iterator(*this->index_bases()+(index)*this->shape(),origin(), this->shape(),this->strides(),this->index_bases())
```

<a id="sym-1698368"></a>

## boost::detail::multi_array::sub_array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 301 · function

```
reverse_iterator boost::detail::multi_array::sub_array::rbegin()
```

AST · строки 301–304

```
302 Объявляет — reverse_iterator ri(end());
303 Возвращает ri
```

<a id="sym-1698369"></a>

## boost::detail::multi_array::sub_array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 306 · function

```
reverse_iterator boost::detail::multi_array::sub_array::rend()
```

AST · строки 306–309

```
307 Объявляет — reverse_iterator ri(begin());
308 Возвращает ri
```

<a id="sym-1698370"></a>

## boost::detail::multi_array::sub_array::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 316 · function

```
const element & boost::detail::multi_array::sub_array::operator ()(const IndexList & indices) const
```

Границы Ctags · строки 316–320

```
317 Вызывает boost::function_requires< CollectionConcept<IndexList> >()
319 Возвращает super_type::operator()(indices)
```

<a id="sym-1698371"></a>

## boost::detail::multi_array::sub_array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 322 · function

```
const_reference boost::detail::multi_array::sub_array::operator [](index idx) const
```

AST · строки 322–324

```
323 Возвращает super_type::operator[](idx)
```

<a id="sym-1698372"></a>

## boost::detail::multi_array::sub_array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 329 · function

```
const_array_view<NDims>::type boost::detail::multi_array::sub_array::operator [](const boost::detail::multi_array::index_gen<NumDims,NDims> & indices) const
```

AST · строки 329–333

```
332 Возвращает super_type::operator[](indices)
```

<a id="sym-1698373"></a>

## boost::detail::multi_array::sub_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 335 · function

```
const_iterator boost::detail::multi_array::sub_array::begin() const
```

Возвращает результат super_type::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–337

```
336 Возвращает super_type::begin()
```

<a id="sym-1698374"></a>

## boost::detail::multi_array::sub_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 339 · function

```
const_iterator boost::detail::multi_array::sub_array::end() const
```

Возвращает результат super_type::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–341

```
340 Возвращает super_type::end()
```

<a id="sym-1698375"></a>

## boost::detail::multi_array::sub_array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 343 · function

```
const_reverse_iterator boost::detail::multi_array::sub_array::rbegin() const
```

Возвращает результат super_type::rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–345

```
344 Возвращает super_type::rbegin()
```

<a id="sym-1698376"></a>

## boost::detail::multi_array::sub_array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 347 · function

```
const_reverse_iterator boost::detail::multi_array::sub_array::rend() const
```

Возвращает результат super_type::rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–349

```
348 Возвращает super_type::rend()
```

<a id="sym-1698377"></a>

## boost::detail::multi_array::sub_array::sub_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/subarray.hpp, строка 358 · function

```
boost::detail::multi_array::sub_array::sub_array(T * base,const size_type * extents,const index * strides,const index * index_base)
```

AST · строки 358–363

```
361 Инициализирует — : super_type(base,extents,strides,index_base)
362 Пустое тело функции.
```

<a id="sym-1698378"></a>

## boost::detail::multi_array::const_multi_array_view::const_multi_array_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 68 · function

```
boost::detail::multi_array::const_multi_array_view::const_multi_array_view(const const_multi_array_view<T,NumDims,OPtr> & other)
```

AST · строки 68–73

```
69 Инициализирует — : base_(other.base_), origin_offset_(other.origin_offset_), num_elements_(other.num_elements_), extent_list_(other.extent_list_), stride_list_(other.stride_list_), index_base_list_(other.index_base_list_)
73 Пустое тело функции.
```

<a id="sym-1698379"></a>

## boost::detail::multi_array::const_multi_array_view::reindex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 83 · function

```
void boost::detail::multi_array::const_multi_array_view::reindex(const BaseList & values)
```

AST · строки 83–90

```
84 Вызывает boost::function_requires< CollectionConcept<BaseList> >()
86 Вызывает boost::detail::multi_array:: copy_n(values.begin(),num_dimensions(),index_base_list_.begin())
88 Записывает в origin_offset_ значение this->calculate_indexing_offset(stride_list_,index_base_list_)
```

<a id="sym-1698380"></a>

## boost::detail::multi_array::const_multi_array_view::reindex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 92 · function

```
void boost::detail::multi_array::const_multi_array_view::reindex(index value)
```

AST · строки 92–96

```
93 Вызывает index_base_list_.assign(value)
94 Записывает в origin_offset_ значение this->calculate_indexing_offset(stride_list_,index_base_list_)
```

<a id="sym-1698381"></a>

## boost::detail::multi_array::const_multi_array_view::num_dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 98 · function

```
size_type boost::detail::multi_array::const_multi_array_view::num_dimensions() const
```

AST · строки 98–98

```
98 Возвращает NumDims
```

<a id="sym-1698382"></a>

## boost::detail::multi_array::const_multi_array_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 100 · function

```
size_type boost::detail::multi_array::const_multi_array_view::size() const
```

Возвращает результат extent_list_.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает extent_list_.front()
```

<a id="sym-1698383"></a>

## boost::detail::multi_array::const_multi_array_view::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 101 · function

```
size_type boost::detail::multi_array::const_multi_array_view::max_size() const
```

Возвращает результат num_elements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает num_elements()
```

<a id="sym-1698384"></a>

## boost::detail::multi_array::const_multi_array_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 102 · function

```
bool boost::detail::multi_array::const_multi_array_view::empty() const
```

AST · строки 102–102

```
102 Возвращает size() == 0
```

<a id="sym-1698385"></a>

## boost::detail::multi_array::const_multi_array_view::shape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 104 · function

```
const size_type * boost::detail::multi_array::const_multi_array_view::shape() const
```

Возвращает результат extent_list_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–106

```
105 Возвращает extent_list_.data()
```

<a id="sym-1698386"></a>

## boost::detail::multi_array::const_multi_array_view::strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 108 · function

```
const index * boost::detail::multi_array::const_multi_array_view::strides() const
```

Возвращает результат stride_list_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–110

```
109 Возвращает stride_list_.data()
```

<a id="sym-1698387"></a>

## boost::detail::multi_array::const_multi_array_view::origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 112 · function

```
const T * boost::detail::multi_array::const_multi_array_view::origin() const
```

AST · строки 112–112

```
112 Возвращает base_+origin_offset_
```

<a id="sym-1698388"></a>

## boost::detail::multi_array::const_multi_array_view::num_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 114 · function

```
size_type boost::detail::multi_array::const_multi_array_view::num_elements() const
```

AST · строки 114–114

```
114 Возвращает num_elements_
```

<a id="sym-1698389"></a>

## boost::detail::multi_array::const_multi_array_view::index_bases

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 116 · function

```
const index * boost::detail::multi_array::const_multi_array_view::index_bases() const
```

Возвращает результат index_base_list_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–118

```
117 Возвращает index_base_list_.data()
```

<a id="sym-1698390"></a>

## boost::detail::multi_array::const_multi_array_view::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 121 · function

```
const element & boost::detail::multi_array::const_multi_array_view::operator ()(IndexList indices) const
```

Границы Ctags · строки 121–127

```
122 Вызывает boost::function_requires< CollectionConcept<IndexList> >()
124 Возвращает super_type::access_element(boost::type<const element&>(), indices,origin(), shape(),strides(),index_bases())
```

<a id="sym-1698391"></a>

## boost::detail::multi_array::const_multi_array_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 130 · function

```
const_reference boost::detail::multi_array::const_multi_array_view::operator [](index idx) const
```

AST · строки 130–135

```
131 Возвращает super_type::access(boost::type<const_reference>(), idx,origin(), shape(),strides(), index_bases())
```

<a id="sym-1698392"></a>

## boost::detail::multi_array::const_multi_array_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 140 · function

```
const_array_view<NDims>::type boost::detail::multi_array::const_multi_array_view::operator [](const boost::detail::multi_array::index_gen<NumDims,NDims> & indices) const
```

AST · строки 140–151

```
143 Операция — typedef typename const_array_view<NDims>::type return_type;
144 Возвращает super_type::generate_array_view(boost::type<return_type>(), indices, shape(), strides(), index_bases(), origin())
```

<a id="sym-1698393"></a>

## boost::detail::multi_array::const_multi_array_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 152 · function

```
const_iterator boost::detail::multi_array::const_multi_array_view::begin() const
```

AST · строки 152–155

```
153 Возвращает const_iterator(*index_bases(),origin(), shape(),strides(),index_bases())
```

<a id="sym-1698394"></a>

## boost::detail::multi_array::const_multi_array_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 157 · function

```
const_iterator boost::detail::multi_array::const_multi_array_view::end() const
```

AST · строки 157–160

```
158 Возвращает const_iterator(*index_bases()+(index)*shape(),origin(), shape(),strides(),index_bases())
```

<a id="sym-1698395"></a>

## boost::detail::multi_array::const_multi_array_view::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 162 · function

```
const_reverse_iterator boost::detail::multi_array::const_multi_array_view::rbegin() const
```

AST · строки 162–164

```
163 Возвращает const_reverse_iterator(end())
```

<a id="sym-1698396"></a>

## boost::detail::multi_array::const_multi_array_view::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 166 · function

```
const_reverse_iterator boost::detail::multi_array::const_multi_array_view::rend() const
```

AST · строки 166–168

```
167 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1698397"></a>

## boost::detail::multi_array::const_multi_array_view::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 172 · function

```
bool boost::detail::multi_array::const_multi_array_view::operator ==(const const_multi_array_view<T,NumDims,OPtr> & rhs) const
```

AST · строки 172–180

```
175 Если (std::equal(extent_list_.begin(), extent_list_.end(), rhs.extent_list_.begin()))
178   Возвращает std::equal(begin(),end(),rhs.begin())
179 Иначе
179   Возвращает false
```

<a id="sym-1698398"></a>

## boost::detail::multi_array::const_multi_array_view::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 183 · function

```
bool boost::detail::multi_array::const_multi_array_view::operator <(const const_multi_array_view<T,NumDims,OPtr> & rhs) const
```

AST · строки 183–187

```
186 Возвращает std::lexicographical_compare(begin(),end(),rhs.begin(),rhs.end())
```

<a id="sym-1698399"></a>

## boost::detail::multi_array::const_multi_array_view::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 190 · function

```
bool boost::detail::multi_array::const_multi_array_view::operator !=(const const_multi_array_view<T,NumDims,OPtr> & rhs) const
```

AST · строки 190–194

```
193 Возвращает !(*this == rhs)
```

<a id="sym-1698400"></a>

## boost::detail::multi_array::const_multi_array_view::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 197 · function

```
bool boost::detail::multi_array::const_multi_array_view::operator >(const const_multi_array_view<T,NumDims,OPtr> & rhs) const
```

AST · строки 197–201

```
200 Возвращает rhs < *this
```

<a id="sym-1698401"></a>

## boost::detail::multi_array::const_multi_array_view::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 204 · function

```
bool boost::detail::multi_array::const_multi_array_view::operator <=(const const_multi_array_view<T,NumDims,OPtr> & rhs) const
```

AST · строки 204–208

```
207 Возвращает !(*this > rhs)
```

<a id="sym-1698402"></a>

## boost::detail::multi_array::const_multi_array_view::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 211 · function

```
bool boost::detail::multi_array::const_multi_array_view::operator >=(const const_multi_array_view<T,NumDims,OPtr> & rhs) const
```

AST · строки 211–215

```
214 Возвращает !(*this < rhs)
```

<a id="sym-1698403"></a>

## boost::detail::multi_array::const_multi_array_view::const_multi_array_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 229 · function

```
boost::detail::multi_array::const_multi_array_view::const_multi_array_view(TPtr base,const ExtentList & extents,const boost::array<Index,NumDims> & strides)
```

AST · строки 229–245

```
231 Инициализирует — : base_(base), origin_offset_(0)
234 Вызывает index_base_list_.assign(0)
237 Вызывает boost::detail::multi_array:: copy_n(extents.begin(),NumDims,extent_list_.begin())
239 Вызывает boost::detail::multi_array:: copy_n(strides.begin(),NumDims,stride_list_.begin())
243 Записывает в num_elements_ значение std::accumulate(extent_list_.begin(),extent_list_.end(), size_type(1),std::multiplies<size_type>())
```

<a id="sym-1698404"></a>

## boost::detail::multi_array::const_multi_array_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 259 · prototype

```
const_multi_array_view & boost::detail::multi_array::const_multi_array_view::operator =(const const_multi_array_view & other)
```

Комментарий исходника

```
const_multi_array_view cannot be assigned to (no deep copies!)
```

<a id="sym-1698405"></a>

## boost::detail::multi_array::multi_array_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 295 · function

```
multi_array_view & boost::detail::multi_array::multi_array_view::operator =(const ConstMultiArray & other)
```

Границы Ctags · строки 295–307

```
296 Вызывает function_requires< boost::multi_array_concepts:: ConstMultiArrayConcept<ConstMultiArray,NumDims> >()
301 Вызывает BOOST_ASSERT(other.num_dimensions() == this->num_dimensions())
302 Вызывает BOOST_ASSERT(std::equal(other.shape(),other.shape()+this->num_dimensions(), this->shape()))
305 Вызывает std::copy(other.begin(),other.end(),begin())
306 Возвращает *this
```

<a id="sym-1698406"></a>

## boost::detail::multi_array::multi_array_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 310 · function

```
multi_array_view & boost::detail::multi_array::multi_array_view::operator =(const multi_array_view & other)
```

Границы Ctags · строки 310–321

```
311 Если (&other != this)
313   Вызывает BOOST_ASSERT(other.num_dimensions() == this->num_dimensions())
314   Вызывает BOOST_ASSERT(std::equal(other.shape(), other.shape()+this->num_dimensions(), this->shape()))
318   Вызывает std::copy(other.begin(),other.end(),begin())
320 Возвращает *this
```

<a id="sym-1698407"></a>

## boost::detail::multi_array::multi_array_view::origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 323 · function

```
element * boost::detail::multi_array::multi_array_view::origin()
```

AST · строки 323–323

```
323 Возвращает this->base_+this->origin_offset_
```

<a id="sym-1698408"></a>

## boost::detail::multi_array::multi_array_view::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 326 · function

```
element & boost::detail::multi_array::multi_array_view::operator ()(const IndexList & indices)
```

Границы Ctags · строки 326–333

```
327 Вызывает boost::function_requires< CollectionConcept<IndexList> >()
329 Возвращает super_type::access_element(boost::type<element&>(), indices,origin(), this->shape(),this->strides(), this->index_bases())
```

<a id="sym-1698409"></a>

## boost::detail::multi_array::multi_array_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 336 · function

```
reference boost::detail::multi_array::multi_array_view::operator [](index idx)
```

AST · строки 336–341

```
337 Возвращает super_type::access(boost::type<reference>(), idx,origin(), this->shape(),this->strides(), this->index_bases())
```

<a id="sym-1698410"></a>

## boost::detail::multi_array::multi_array_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 347 · function

```
array_view<NDims>::type boost::detail::multi_array::multi_array_view::operator [](const boost::detail::multi_array::index_gen<NumDims,NDims> & indices)
```

AST · строки 347–357

```
349 Операция — typedef typename array_view<NDims>::type return_type;
350 Возвращает super_type::generate_array_view(boost::type<return_type>(), indices, this->shape(), this->strides(), this->index_bases(), origin())
```

<a id="sym-1698411"></a>

## boost::detail::multi_array::multi_array_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 360 · function

```
iterator boost::detail::multi_array::multi_array_view::begin()
```

AST · строки 360–364

```
361 Возвращает iterator(*this->index_bases(),origin(), this->shape(),this->strides(), this->index_bases())
```

<a id="sym-1698412"></a>

## boost::detail::multi_array::multi_array_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 366 · function

```
iterator boost::detail::multi_array::multi_array_view::end()
```

AST · строки 366–370

```
367 Возвращает iterator(*this->index_bases()+(index)*this->shape(),origin(), this->shape(),this->strides(), this->index_bases())
```

<a id="sym-1698413"></a>

## boost::detail::multi_array::multi_array_view::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 372 · function

```
reverse_iterator boost::detail::multi_array::multi_array_view::rbegin()
```

AST · строки 372–374

```
373 Возвращает reverse_iterator(end())
```

<a id="sym-1698414"></a>

## boost::detail::multi_array::multi_array_view::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 376 · function

```
reverse_iterator boost::detail::multi_array::multi_array_view::rend()
```

AST · строки 376–378

```
377 Возвращает reverse_iterator(begin())
```

<a id="sym-1698415"></a>

## boost::detail::multi_array::multi_array_view::origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 383 · function

```
const element * boost::detail::multi_array::multi_array_view::origin() const
```

Возвращает результат super_type::origin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает super_type::origin()
```

<a id="sym-1698416"></a>

## boost::detail::multi_array::multi_array_view::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 386 · function

```
const element & boost::detail::multi_array::multi_array_view::operator ()(const IndexList & indices) const
```

Границы Ctags · строки 386–390

```
387 Вызывает boost::function_requires< CollectionConcept<IndexList> >()
389 Возвращает super_type::operator()(indices)
```

<a id="sym-1698417"></a>

## boost::detail::multi_array::multi_array_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 392 · function

```
const_reference boost::detail::multi_array::multi_array_view::operator [](index idx) const
```

AST · строки 392–394

```
393 Возвращает super_type::operator[](idx)
```

<a id="sym-1698418"></a>

## boost::detail::multi_array::multi_array_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 399 · function

```
const_array_view<NDims>::type boost::detail::multi_array::multi_array_view::operator [](const boost::detail::multi_array::index_gen<NumDims,NDims> & indices) const
```

AST · строки 399–403

```
402 Возвращает super_type::operator[](indices)
```

<a id="sym-1698419"></a>

## boost::detail::multi_array::multi_array_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 405 · function

```
const_iterator boost::detail::multi_array::multi_array_view::begin() const
```

Возвращает результат super_type::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–407

```
406 Возвращает super_type::begin()
```

<a id="sym-1698420"></a>

## boost::detail::multi_array::multi_array_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 409 · function

```
const_iterator boost::detail::multi_array::multi_array_view::end() const
```

Возвращает результат super_type::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–411

```
410 Возвращает super_type::end()
```

<a id="sym-1698421"></a>

## boost::detail::multi_array::multi_array_view::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 413 · function

```
const_reverse_iterator boost::detail::multi_array::multi_array_view::rbegin() const
```

Возвращает результат super_type::rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–415

```
414 Возвращает super_type::rbegin()
```

<a id="sym-1698422"></a>

## boost::detail::multi_array::multi_array_view::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 417 · function

```
const_reverse_iterator boost::detail::multi_array::multi_array_view::rend() const
```

Возвращает результат super_type::rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–419

```
418 Возвращает super_type::rend()
```

<a id="sym-1698423"></a>

## boost::detail::multi_array::multi_array_view::multi_array_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_array/view.hpp, строка 431 · function

```
boost::detail::multi_array::multi_array_view::multi_array_view(T * base,const ExtentList & extents,const boost::array<Index,NumDims> & strides)
```

AST · строки 431–434

```
433 Инициализирует — : super_type(base,extents,strides)
434 Пустое тело функции.
```

<a id="sym-1698424"></a>

## boost::multi_index::detail::generic_operator_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 170 · function

```
bool boost::multi_index::detail::generic_operator_equal::operator ()(const T & x,const Q & y) const
```

Результат определяет оператор == для левого операнда x и правого операнда y.

AST · строки 170–170

```
170 Возвращает x==y
```

<a id="sym-1698425"></a>

## boost::multi_index::detail::generic_operator_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 181 · function

```
bool boost::multi_index::detail::generic_operator_less::operator ()(const T & x,const Q & y) const
```

Результат определяет оператор < для левого операнда x и правого операнда y.

AST · строки 181–181

```
181 Возвращает x<y
```

<a id="sym-1698426"></a>

## boost::multi_index::detail::equal_ckey_ckey_terminal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 214 · function

```
bool boost::multi_index::detail::equal_ckey_ckey_terminal::compare(const KeyCons1 &,const Value1 &,const KeyCons2 &,const Value2 &,const EqualCons &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 214–220

```
219 Возвращает true
```

<a id="sym-1698427"></a>

## boost::multi_index::detail::equal_ckey_ckey_normal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 231 · function

```
bool boost::multi_index::detail::equal_ckey_ckey_normal::compare(const KeyCons1 & c0,const Value1 & v0,const KeyCons2 & c1,const Value2 & v1,const EqualCons & eq)
```

AST с фрагментами · строки 231–242

```
236 Если (!eq.get_head()(c0.get_head()(v0),c1.get_head()(v1)))
236   Возвращает false
237 Возвращает equal_ckey_ckey< BOOST_DEDUCED_TYPENAME KeyCons1::tail_type,Value1, BOOST_DEDUCED_TYPENAME KeyCons2::tail_type,Value2, BOOST_DEDUCED_TYPENAME EqualCons::tail_type >::compare(c0.get_tail(),v0,c1.get_tail(),v1,eq.get_tail())
```

<a id="sym-1698428"></a>

## boost::multi_index::detail::equal_ckey_cval_terminal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 277 · function

```
bool boost::multi_index::detail::equal_ckey_cval_terminal::compare(const KeyCons &,const Value &,const ValCons &,const EqualCons &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 277–281

```
280 Возвращает true
```

<a id="sym-1698429"></a>

## boost::multi_index::detail::equal_ckey_cval_terminal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 283 · function

```
bool boost::multi_index::detail::equal_ckey_cval_terminal::compare(const ValCons &,const KeyCons &,const Value &,const EqualCons &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 283–287

```
286 Возвращает true
```

<a id="sym-1698430"></a>

## boost::multi_index::detail::equal_ckey_cval_normal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 297 · function

```
bool boost::multi_index::detail::equal_ckey_cval_normal::compare(const KeyCons & c,const Value & v,const ValCons & vc,const EqualCons & eq)
```

AST с фрагментами · строки 297–307

```
301 Если (!eq.get_head()(c.get_head()(v),vc.get_head()))
301   Возвращает false
302 Возвращает equal_ckey_cval< BOOST_DEDUCED_TYPENAME KeyCons::tail_type,Value, BOOST_DEDUCED_TYPENAME ValCons::tail_type, BOOST_DEDUCED_TYPENAME EqualCons::tail_type >::compare(c.get_tail(),v,vc.get_tail(),eq.get_tail())
```

<a id="sym-1698431"></a>

## boost::multi_index::detail::equal_ckey_cval_normal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 309 · function

```
bool boost::multi_index::detail::equal_ckey_cval_normal::compare(const ValCons & vc,const KeyCons & c,const Value & v,const EqualCons & eq)
```

AST с фрагментами · строки 309–319

```
313 Если (!eq.get_head()(vc.get_head(),c.get_head()(v)))
313   Возвращает false
314 Возвращает equal_ckey_cval< BOOST_DEDUCED_TYPENAME KeyCons::tail_type,Value, BOOST_DEDUCED_TYPENAME ValCons::tail_type, BOOST_DEDUCED_TYPENAME EqualCons::tail_type >::compare(vc.get_tail(),c.get_tail(),v,eq.get_tail())
```

<a id="sym-1698432"></a>

## boost::multi_index::detail::compare_ckey_ckey_terminal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 355 · function

```
bool boost::multi_index::detail::compare_ckey_ckey_terminal::compare(const KeyCons1 &,const Value1 &,const KeyCons2 &,const Value2 &,const CompareCons &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 355–361

```
360 Возвращает false
```

<a id="sym-1698433"></a>

## boost::multi_index::detail::compare_ckey_ckey_normal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 372 · function

```
bool boost::multi_index::detail::compare_ckey_ckey_normal::compare(const KeyCons1 & c0,const Value1 & v0,const KeyCons2 & c1,const Value2 & v1,const CompareCons & comp)
```

AST с фрагментами · строки 372–384

```
377 Если (comp.get_head()(c0.get_head()(v0),c1.get_head()(v1)))
377   Возвращает true
378 Если (comp.get_head()(c1.get_head()(v1),c0.get_head()(v0)))
378   Возвращает false
379 Возвращает compare_ckey_ckey< BOOST_DEDUCED_TYPENAME KeyCons1::tail_type,Value1, BOOST_DEDUCED_TYPENAME KeyCons2::tail_type,Value2, BOOST_DEDUCED_TYPENAME CompareCons::tail_type >::compare(c0.get_tail(),v0,c1.get_tail(),v1,comp.get_tail())
```

<a id="sym-1698434"></a>

## boost::multi_index::detail::compare_ckey_cval_terminal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 419 · function

```
bool boost::multi_index::detail::compare_ckey_cval_terminal::compare(const KeyCons &,const Value &,const ValCons &,const CompareCons &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 419–423

```
422 Возвращает false
```

<a id="sym-1698435"></a>

## boost::multi_index::detail::compare_ckey_cval_terminal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 425 · function

```
bool boost::multi_index::detail::compare_ckey_cval_terminal::compare(const ValCons &,const KeyCons &,const Value &,const CompareCons &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 425–429

```
428 Возвращает false
```

<a id="sym-1698436"></a>

## boost::multi_index::detail::compare_ckey_cval_normal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 439 · function

```
bool boost::multi_index::detail::compare_ckey_cval_normal::compare(const KeyCons & c,const Value & v,const ValCons & vc,const CompareCons & comp)
```

AST с фрагментами · строки 439–450

```
443 Если (comp.get_head()(c.get_head()(v),vc.get_head()))
443   Возвращает true
444 Если (comp.get_head()(vc.get_head(),c.get_head()(v)))
444   Возвращает false
445 Возвращает compare_ckey_cval< BOOST_DEDUCED_TYPENAME KeyCons::tail_type,Value, BOOST_DEDUCED_TYPENAME ValCons::tail_type, BOOST_DEDUCED_TYPENAME CompareCons::tail_type >::compare(c.get_tail(),v,vc.get_tail(),comp.get_tail())
```

<a id="sym-1698437"></a>

## boost::multi_index::detail::compare_ckey_cval_normal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 452 · function

```
bool boost::multi_index::detail::compare_ckey_cval_normal::compare(const ValCons & vc,const KeyCons & c,const Value & v,const CompareCons & comp)
```

AST с фрагментами · строки 452–463

```
456 Если (comp.get_head()(vc.get_head(),c.get_head()(v)))
456   Возвращает true
457 Если (comp.get_head()(c.get_head()(v),vc.get_head()))
457   Возвращает false
458 Возвращает compare_ckey_cval< BOOST_DEDUCED_TYPENAME KeyCons::tail_type,Value, BOOST_DEDUCED_TYPENAME ValCons::tail_type, BOOST_DEDUCED_TYPENAME CompareCons::tail_type >::compare(vc.get_tail(),c.get_tail(),v,comp.get_tail())
```

<a id="sym-1698438"></a>

## boost::multi_index::detail::hash_ckey_terminal::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 489 · function

```
std::size_t boost::multi_index::detail::hash_ckey_terminal::hash(const KeyCons &,const Value &,const HashCons &,std::size_t carry)
```

AST · строки 489–493

```
492 Возвращает carry
```

<a id="sym-1698439"></a>

## boost::multi_index::detail::hash_ckey_normal::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 499 · function

```
std::size_t boost::multi_index::detail::hash_ckey_normal::hash(const KeyCons & c,const Value & v,const HashCons & h,std::size_t carry=0)
```

AST с фрагментами · строки 499–509

```
504 Обновляет carry операцией ^= с h.get_head()(c.get_head()(v))+0x9e3779b9+(carry<<6)+(carry>>2)
505 Возвращает hash_ckey< BOOST_DEDUCED_TYPENAME KeyCons::tail_type,Value, BOOST_DEDUCED_TYPENAME HashCons::tail_type >::hash(c.get_tail(),v,h.get_tail(),carry)
```

<a id="sym-1698440"></a>

## boost::multi_index::detail::hash_cval_terminal::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 528 · function

```
std::size_t boost::multi_index::detail::hash_cval_terminal::hash(const ValCons &,const HashCons &,std::size_t carry)
```

AST · строки 528–531

```
530 Возвращает carry
```

<a id="sym-1698441"></a>

## boost::multi_index::detail::hash_cval_normal::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 537 · function

```
std::size_t boost::multi_index::detail::hash_cval_normal::hash(const ValCons & vc,const HashCons & h,std::size_t carry=0)
```

AST с фрагментами · строки 537–545

```
540 Обновляет carry операцией ^= с h.get_head()(vc.get_head())+0x9e3779b9+(carry<<6)+(carry>>2)
541 Возвращает hash_cval< BOOST_DEDUCED_TYPENAME ValCons::tail_type, BOOST_DEDUCED_TYPENAME HashCons::tail_type >::hash(vc.get_tail(),h.get_tail(),carry)
```

<a id="sym-1698442"></a>

## boost::multi_index::composite_key_result::composite_key_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 573 · function

```
boost::multi_index::composite_key_result::composite_key_result(const composite_key_type & composite_key_,const value_type & value_)
```

AST · строки 573–576

```
574 Инициализирует — : composite_key(composite_key_),value(value_)
576 Пустое тело функции.
```

<a id="sym-1698443"></a>

## boost::multi_index::composite_key::composite_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 603 · function

```
boost::multi_index::composite_key::composite_key(BOOST_MULTI_INDEX_CK_ENUM (BOOST_MULTI_INDEX_CK_CTOR_ARG,KeyFromValue))
```

AST · строки 603–606

```
604 Инициализирует — : super(BOOST_MULTI_INDEX_CK_ENUM_PARAMS(k))
606 Пустое тело функции.
```

<a id="sym-1698444"></a>

## boost::multi_index::composite_key::composite_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 608 · function

```
boost::multi_index::composite_key::composite_key(const key_extractor_tuple & x)
```

AST · строки 608–608

```
608 Инициализирует — :super(x)
608 Пустое тело функции.
```

<a id="sym-1698445"></a>

## boost::multi_index::composite_key::key_extractors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 610 · function

```
const key_extractor_tuple & boost::multi_index::composite_key::key_extractors() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 610–610

```
610 Возвращает *this
```

<a id="sym-1698446"></a>

## boost::multi_index::composite_key::key_extractors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 611 · function

```
key_extractor_tuple & boost::multi_index::composite_key::key_extractors()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 611–611

```
611 Возвращает *this
```

<a id="sym-1698447"></a>

## boost::multi_index::composite_key::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 622 · function

```
disable_if<is_convertible<const ChainedPtr &,const value_type &>,result_type>::type boost::multi_index::composite_key::operator ()(const ChainedPtr & x) const
```

AST · строки 622–625

```
624 Возвращает operator()(*x)
```

<a id="sym-1698448"></a>

## boost::multi_index::composite_key::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 627 · function

```
result_type boost::multi_index::composite_key::operator ()(const value_type & x) const
```

Возвращает результат result_type с аргументами *this,x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–630

```
629 Возвращает result_type(*this,x)
```

<a id="sym-1698449"></a>

## boost::multi_index::composite_key::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 632 · function

```
result_type boost::multi_index::composite_key::operator ()(const reference_wrapper<const value_type> & x) const
```

AST · строки 632–635

```
634 Возвращает result_type(*this,x.get())
```

<a id="sym-1698450"></a>

## boost::multi_index::composite_key::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 637 · function

```
result_type boost::multi_index::composite_key::operator ()(const reference_wrapper<value_type> & x) const
```

AST · строки 637–640

```
639 Возвращает result_type(*this,x.get())
```

<a id="sym-1698451"></a>

## boost::multi_index::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 648 · function

```
bool boost::multi_index::operator ==(const composite_key_result<CompositeKey1> & x,const composite_key_result<CompositeKey2> & y)
```

AST · строки 648–669

```
652 Операция — typedef typename CompositeKey1::key_extractor_tuple key_extractor_tuple1;
653 Операция — typedef typename CompositeKey1::value_type value_type1;
654 Операция — typedef typename CompositeKey2::key_extractor_tuple key_extractor_tuple2;
655 Операция — typedef typename CompositeKey2::value_type value_type2;
657 Вызывает BOOST_STATIC_ASSERT( tuples::length<key_extractor_tuple1>::value== tuples::length<key_extractor_tuple2>::value)
661 Возвращает detail::equal_ckey_ckey< key_extractor_tuple1,value_type1, key_extractor_tuple2,value_type2, detail::generic_operator_equal_tuple >::compare( x.composite_key.key_extractors(),x.value, y.composite_key.key_extractors(),y.value, detail::generic_operator_equal_tuple())
```

<a id="sym-1698452"></a>

## boost::multi_index::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 675 · function

```
bool boost::multi_index::operator ==(const composite_key_result<CompositeKey> & x,const tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS (Value)> & y)
```

AST · строки 675–693

```
679 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
680 Операция — typedef typename CompositeKey::value_type value_type;
681 Операция — typedef tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS(Value)> key_tuple;
683 Вызывает BOOST_STATIC_ASSERT( tuples::length<key_extractor_tuple>::value== tuples::length<key_tuple>::value)
687 Возвращает detail::equal_ckey_cval< key_extractor_tuple,value_type, key_tuple,detail::generic_operator_equal_tuple >::compare( x.composite_key.key_extractors(),x.value, y,detail::generic_operator_equal_tuple())
```

<a id="sym-1698453"></a>

## boost::multi_index::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 700 · function

```
bool boost::multi_index::operator ==(const tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS (Value)> & x,const composite_key_result<CompositeKey> & y)
```

AST · строки 700–718

```
704 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
705 Операция — typedef typename CompositeKey::value_type value_type;
706 Операция — typedef tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS(Value)> key_tuple;
708 Вызывает BOOST_STATIC_ASSERT( tuples::length<key_extractor_tuple>::value== tuples::length<key_tuple>::value)
712 Возвращает detail::equal_ckey_cval< key_extractor_tuple,value_type, key_tuple,detail::generic_operator_equal_tuple >::compare( x,y.composite_key.key_extractors(), y.value,detail::generic_operator_equal_tuple())
```

<a id="sym-1698454"></a>

## boost::multi_index::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 723 · function

```
bool boost::multi_index::operator ==(const composite_key_result<CompositeKey> & x,const std::tuple<Values...> & y)
```

AST · строки 723–743

```
727 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
728 Операция — typedef typename CompositeKey::value_type value_type;
729 Операция — typedef std::tuple<Values...> key_tuple;
730 Операция — typedef typename detail::cons_stdtuple_ctor< key_tuple>::result_type cons_key_tuple;
733 Вызывает BOOST_STATIC_ASSERT( static_cast<std::size_t>(tuples::length<key_extractor_tuple>::value)== std::tuple_size<key_tuple>::value)
737 Возвращает detail::equal_ckey_cval< key_extractor_tuple,value_type, cons_key_tuple,detail::generic_operator_equal_tuple >::compare( x.composite_key.key_extractors(),x.value, detail::make_cons_stdtuple(y),detail::generic_operator_equal_tuple())
```

<a id="sym-1698455"></a>

## boost::multi_index::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 746 · function

```
bool boost::multi_index::operator ==(const std::tuple<Values...> & x,const composite_key_result<CompositeKey> & y)
```

AST · строки 746–766

```
750 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
751 Операция — typedef typename CompositeKey::value_type value_type;
752 Операция — typedef std::tuple<Values...> key_tuple;
753 Операция — typedef typename detail::cons_stdtuple_ctor< key_tuple>::result_type cons_key_tuple;
756 Вызывает BOOST_STATIC_ASSERT( static_cast<std::size_t>(tuples::length<key_extractor_tuple>::value)== std::tuple_size<key_tuple>::value)
760 Возвращает detail::equal_ckey_cval< key_extractor_tuple,value_type, cons_key_tuple,detail::generic_operator_equal_tuple >::compare( detail::make_cons_stdtuple(x),y.composite_key.key_extractors(), y.value,detail::generic_operator_equal_tuple())
```

<a id="sym-1698456"></a>

## boost::multi_index::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 772 · function

```
bool boost::multi_index::operator <(const composite_key_result<CompositeKey1> & x,const composite_key_result<CompositeKey2> & y)
```

AST · строки 772–789

```
776 Операция — typedef typename CompositeKey1::key_extractor_tuple key_extractor_tuple1;
777 Операция — typedef typename CompositeKey1::value_type value_type1;
778 Операция — typedef typename CompositeKey2::key_extractor_tuple key_extractor_tuple2;
779 Операция — typedef typename CompositeKey2::value_type value_type2;
781 Возвращает detail::compare_ckey_ckey< key_extractor_tuple1,value_type1, key_extractor_tuple2,value_type2, detail::generic_operator_less_tuple >::compare( x.composite_key.key_extractors(),x.value, y.composite_key.key_extractors(),y.value, detail::generic_operator_less_tuple())
```

<a id="sym-1698457"></a>

## boost::multi_index::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 796 · function

```
bool boost::multi_index::operator <(const composite_key_result<CompositeKey> & x,const tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS (Value)> & y)
```

AST · строки 796–810

```
800 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
801 Операция — typedef typename CompositeKey::value_type value_type;
802 Операция — typedef tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS(Value)> key_tuple;
804 Возвращает detail::compare_ckey_cval< key_extractor_tuple,value_type, key_tuple,detail::generic_operator_less_tuple >::compare( x.composite_key.key_extractors(),x.value, y,detail::generic_operator_less_tuple())
```

<a id="sym-1698458"></a>

## boost::multi_index::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 817 · function

```
bool boost::multi_index::operator <(const tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS (Value)> & x,const composite_key_result<CompositeKey> & y)
```

AST · строки 817–831

```
821 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
822 Операция — typedef typename CompositeKey::value_type value_type;
823 Операция — typedef tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS(Value)> key_tuple;
825 Возвращает detail::compare_ckey_cval< key_extractor_tuple,value_type, key_tuple,detail::generic_operator_less_tuple >::compare( x,y.composite_key.key_extractors(), y.value,detail::generic_operator_less_tuple())
```

<a id="sym-1698459"></a>

## boost::multi_index::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 836 · function

```
bool boost::multi_index::operator <(const composite_key_result<CompositeKey> & x,const std::tuple<Values...> & y)
```

AST · строки 836–852

```
840 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
841 Операция — typedef typename CompositeKey::value_type value_type;
842 Операция — typedef std::tuple<Values...> key_tuple;
843 Операция — typedef typename detail::cons_stdtuple_ctor< key_tuple>::result_type cons_key_tuple;
846 Возвращает detail::compare_ckey_cval< key_extractor_tuple,value_type, cons_key_tuple,detail::generic_operator_less_tuple >::compare( x.composite_key.key_extractors(),x.value, detail::make_cons_stdtuple(y),detail::generic_operator_less_tuple())
```

<a id="sym-1698460"></a>

## boost::multi_index::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 855 · function

```
bool boost::multi_index::operator <(const std::tuple<Values...> & x,const composite_key_result<CompositeKey> & y)
```

AST · строки 855–871

```
859 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
860 Операция — typedef typename CompositeKey::value_type value_type;
861 Операция — typedef std::tuple<Values...> key_tuple;
862 Операция — typedef typename detail::cons_stdtuple_ctor< key_tuple>::result_type cons_key_tuple;
865 Возвращает detail::compare_ckey_cval< key_extractor_tuple,value_type, cons_key_tuple,detail::generic_operator_less_tuple >::compare( detail::make_cons_stdtuple(x),y.composite_key.key_extractors(), y.value,detail::generic_operator_less_tuple())
```

<a id="sym-1698461"></a>

## boost::multi_index::composite_key_equal_to::composite_key_equal_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 950 · function

```
boost::multi_index::composite_key_equal_to::composite_key_equal_to(BOOST_MULTI_INDEX_CK_ENUM (BOOST_MULTI_INDEX_CK_CTOR_ARG,Pred))
```

AST · строки 950–953

```
951 Инициализирует — : super(BOOST_MULTI_INDEX_CK_ENUM_PARAMS(k))
953 Пустое тело функции.
```

<a id="sym-1698462"></a>

## boost::multi_index::composite_key_equal_to::composite_key_equal_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 955 · function

```
boost::multi_index::composite_key_equal_to::composite_key_equal_to(const key_eq_tuple & x)
```

AST · строки 955–955

```
955 Инициализирует — :super(x)
955 Пустое тело функции.
```

<a id="sym-1698463"></a>

## boost::multi_index::composite_key_equal_to::key_eqs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 957 · function

```
const key_eq_tuple & boost::multi_index::composite_key_equal_to::key_eqs() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 957–957

```
957 Возвращает *this
```

<a id="sym-1698464"></a>

## boost::multi_index::composite_key_equal_to::key_eqs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 958 · function

```
key_eq_tuple & boost::multi_index::composite_key_equal_to::key_eqs()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 958–958

```
958 Возвращает *this
```

<a id="sym-1698465"></a>

## boost::multi_index::composite_key_equal_to::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 961 · function

```
bool boost::multi_index::composite_key_equal_to::operator ()(const composite_key_result<CompositeKey1> & x,const composite_key_result<CompositeKey2> & y) const
```

AST · строки 961–984

```
965 Операция — typedef typename CompositeKey1::key_extractor_tuple key_extractor_tuple1;
966 Операция — typedef typename CompositeKey1::value_type value_type1;
967 Операция — typedef typename CompositeKey2::key_extractor_tuple key_extractor_tuple2;
968 Операция — typedef typename CompositeKey2::value_type value_type2;
970 Вызывает BOOST_STATIC_ASSERT( tuples::length<key_extractor_tuple1>::value<= tuples::length<key_eq_tuple>::value&& tuples::length<key_extractor_tuple1>::value== tuples::length<key_extractor_tuple2>::value)
976 Возвращает detail::equal_ckey_ckey< key_extractor_tuple1,value_type1, key_extractor_tuple2,value_type2, key_eq_tuple >::compare( x.composite_key.key_extractors(),x.value, y.composite_key.key_extractors(),y.value, key_eqs())
```

<a id="sym-1698466"></a>

## boost::multi_index::composite_key_equal_to::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 991 · function

```
bool boost::multi_index::composite_key_equal_to::operator ()(const composite_key_result<CompositeKey> & x,const tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS (Value)> & y) const
```

AST · строки 991–1009

```
995 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
996 Операция — typedef typename CompositeKey::value_type value_type;
997 Операция — typedef tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS(Value)> key_tuple;
999 Вызывает BOOST_STATIC_ASSERT( tuples::length<key_extractor_tuple>::value<= tuples::length<key_eq_tuple>::value&& tuples::length<key_extractor_tuple>::value== tuples::length<key_tuple>::value)
1005 Возвращает detail::equal_ckey_cval< key_extractor_tuple,value_type, key_tuple,key_eq_tuple >::compare(x.composite_key.key_extractors(),x.value,y,key_eqs())
```

<a id="sym-1698467"></a>

## boost::multi_index::composite_key_equal_to::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1016 · function

```
bool boost::multi_index::composite_key_equal_to::operator ()(const tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS (Value)> & x,const composite_key_result<CompositeKey> & y) const
```

AST · строки 1016–1034

```
1020 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
1021 Операция — typedef typename CompositeKey::value_type value_type;
1022 Операция — typedef tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS(Value)> key_tuple;
1024 Вызывает BOOST_STATIC_ASSERT( tuples::length<key_tuple>::value<= tuples::length<key_eq_tuple>::value&& tuples::length<key_tuple>::value== tuples::length<key_extractor_tuple>::value)
1030 Возвращает detail::equal_ckey_cval< key_extractor_tuple,value_type, key_tuple,key_eq_tuple >::compare(x,y.composite_key.key_extractors(),y.value,key_eqs())
```

<a id="sym-1698468"></a>

## boost::multi_index::composite_key_equal_to::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1039 · function

```
bool boost::multi_index::composite_key_equal_to::operator ()(const composite_key_result<CompositeKey> & x,const std::tuple<Values...> & y) const
```

AST · строки 1039–1061

```
1043 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
1044 Операция — typedef typename CompositeKey::value_type value_type;
1045 Операция — typedef std::tuple<Values...> key_tuple;
1046 Операция — typedef typename detail::cons_stdtuple_ctor< key_tuple>::result_type cons_key_tuple;
1049 Вызывает BOOST_STATIC_ASSERT( tuples::length<key_extractor_tuple>::value<= tuples::length<key_eq_tuple>::value&& static_cast<std::size_t>(tuples::length<key_extractor_tuple>::value)== std::tuple_size<key_tuple>::value)
1055 Возвращает detail::equal_ckey_cval< key_extractor_tuple,value_type, cons_key_tuple,key_eq_tuple >::compare( x.composite_key.key_extractors(),x.value, detail::make_cons_stdtuple(y),key_eqs())
```

<a id="sym-1698469"></a>

## boost::multi_index::composite_key_equal_to::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1064 · function

```
bool boost::multi_index::composite_key_equal_to::operator ()(const std::tuple<Values...> & x,const composite_key_result<CompositeKey> & y) const
```

AST · строки 1064–1086

```
1068 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
1069 Операция — typedef typename CompositeKey::value_type value_type;
1070 Операция — typedef std::tuple<Values...> key_tuple;
1071 Операция — typedef typename detail::cons_stdtuple_ctor< key_tuple>::result_type cons_key_tuple;
1074 Вызывает BOOST_STATIC_ASSERT( std::tuple_size<key_tuple>::value<= static_cast<std::size_t>(tuples::length<key_eq_tuple>::value)&& std::tuple_size<key_tuple>::value== static_cast<std::size_t>(tuples::length<key_extractor_tuple>::value))
1080 Возвращает detail::equal_ckey_cval< key_extractor_tuple,value_type, cons_key_tuple,key_eq_tuple >::compare( detail::make_cons_stdtuple(x),y.composite_key.key_extractors(), y.value,key_eqs())
```

<a id="sym-1698470"></a>

## boost::multi_index::composite_key_compare::composite_key_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1105 · function

```
boost::multi_index::composite_key_compare::composite_key_compare(BOOST_MULTI_INDEX_CK_ENUM (BOOST_MULTI_INDEX_CK_CTOR_ARG,Compare))
```

AST · строки 1105–1108

```
1106 Инициализирует — : super(BOOST_MULTI_INDEX_CK_ENUM_PARAMS(k))
1108 Пустое тело функции.
```

<a id="sym-1698471"></a>

## boost::multi_index::composite_key_compare::composite_key_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1110 · function

```
boost::multi_index::composite_key_compare::composite_key_compare(const key_comp_tuple & x)
```

AST · строки 1110–1110

```
1110 Инициализирует — :super(x)
1110 Пустое тело функции.
```

<a id="sym-1698472"></a>

## boost::multi_index::composite_key_compare::key_comps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1112 · function

```
const key_comp_tuple & boost::multi_index::composite_key_compare::key_comps() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1112–1112

```
1112 Возвращает *this
```

<a id="sym-1698473"></a>

## boost::multi_index::composite_key_compare::key_comps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1113 · function

```
key_comp_tuple & boost::multi_index::composite_key_compare::key_comps()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1113–1113

```
1113 Возвращает *this
```

<a id="sym-1698474"></a>

## boost::multi_index::composite_key_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1116 · function

```
bool boost::multi_index::composite_key_compare::operator ()(const composite_key_result<CompositeKey1> & x,const composite_key_result<CompositeKey2> & y) const
```

AST · строки 1116–1139

```
1120 Операция — typedef typename CompositeKey1::key_extractor_tuple key_extractor_tuple1;
1121 Операция — typedef typename CompositeKey1::value_type value_type1;
1122 Операция — typedef typename CompositeKey2::key_extractor_tuple key_extractor_tuple2;
1123 Операция — typedef typename CompositeKey2::value_type value_type2;
1125 Вызывает BOOST_STATIC_ASSERT( tuples::length<key_extractor_tuple1>::value<= tuples::length<key_comp_tuple>::value|| tuples::length<key_extractor_tuple2>::value<= tuples::length<key_comp_tuple>::value)
1131 Возвращает detail::compare_ckey_ckey< key_extractor_tuple1,value_type1, key_extractor_tuple2,value_type2, key_comp_tuple >::compare( x.composite_key.key_extractors(),x.value, y.composite_key.key_extractors(),y.value, key_comps())
```

<a id="sym-1698475"></a>

## boost::multi_index::composite_key_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1143 · function

```
bool boost::multi_index::composite_key_compare::operator ()(const composite_key_result<CompositeKey> & x,const Value & y) const
```

AST · строки 1143–1148

```
1147 Возвращает operator()(x,boost::make_tuple(boost::cref(y)))
```

<a id="sym-1698476"></a>

## boost::multi_index::composite_key_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1156 · function

```
bool boost::multi_index::composite_key_compare::operator ()(const composite_key_result<CompositeKey> & x,const tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS (Value)> & y) const
```

AST · строки 1156–1174

```
1160 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
1161 Операция — typedef typename CompositeKey::value_type value_type;
1162 Операция — typedef tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS(Value)> key_tuple;
1164 Вызывает BOOST_STATIC_ASSERT( tuples::length<key_extractor_tuple>::value<= tuples::length<key_comp_tuple>::value|| tuples::length<key_tuple>::value<= tuples::length<key_comp_tuple>::value)
1170 Возвращает detail::compare_ckey_cval< key_extractor_tuple,value_type, key_tuple,key_comp_tuple >::compare(x.composite_key.key_extractors(),x.value,y,key_comps())
```

<a id="sym-1698477"></a>

## boost::multi_index::composite_key_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1178 · function

```
bool boost::multi_index::composite_key_compare::operator ()(const Value & x,const composite_key_result<CompositeKey> & y) const
```

AST · строки 1178–1183

```
1182 Возвращает operator()(boost::make_tuple(boost::cref(x)),y)
```

<a id="sym-1698478"></a>

## boost::multi_index::composite_key_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1191 · function

```
bool boost::multi_index::composite_key_compare::operator ()(const tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS (Value)> & x,const composite_key_result<CompositeKey> & y) const
```

AST · строки 1191–1209

```
1195 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
1196 Операция — typedef typename CompositeKey::value_type value_type;
1197 Операция — typedef tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS(Value)> key_tuple;
1199 Вызывает BOOST_STATIC_ASSERT( tuples::length<key_tuple>::value<= tuples::length<key_comp_tuple>::value|| tuples::length<key_extractor_tuple>::value<= tuples::length<key_comp_tuple>::value)
1205 Возвращает detail::compare_ckey_cval< key_extractor_tuple,value_type, key_tuple,key_comp_tuple >::compare(x,y.composite_key.key_extractors(),y.value,key_comps())
```

<a id="sym-1698479"></a>

## boost::multi_index::composite_key_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1214 · function

```
bool boost::multi_index::composite_key_compare::operator ()(const composite_key_result<CompositeKey> & x,const std::tuple<Values...> & y) const
```

AST · строки 1214–1236

```
1218 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
1219 Операция — typedef typename CompositeKey::value_type value_type;
1220 Операция — typedef std::tuple<Values...> key_tuple;
1221 Операция — typedef typename detail::cons_stdtuple_ctor< key_tuple>::result_type cons_key_tuple;
1224 Вызывает BOOST_STATIC_ASSERT( tuples::length<key_extractor_tuple>::value<= tuples::length<key_comp_tuple>::value|| std::tuple_size<key_tuple>::value<= static_cast<std::size_t>(tuples::length<key_comp_tuple>::value))
1230 Возвращает detail::compare_ckey_cval< key_extractor_tuple,value_type, cons_key_tuple,key_comp_tuple >::compare( x.composite_key.key_extractors(),x.value, detail::make_cons_stdtuple(y),key_comps())
```

<a id="sym-1698480"></a>

## boost::multi_index::composite_key_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1239 · function

```
bool boost::multi_index::composite_key_compare::operator ()(const std::tuple<Values...> & x,const composite_key_result<CompositeKey> & y) const
```

AST · строки 1239–1261

```
1243 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
1244 Операция — typedef typename CompositeKey::value_type value_type;
1245 Операция — typedef std::tuple<Values...> key_tuple;
1246 Операция — typedef typename detail::cons_stdtuple_ctor< key_tuple>::result_type cons_key_tuple;
1249 Вызывает BOOST_STATIC_ASSERT( std::tuple_size<key_tuple>::value<= static_cast<std::size_t>(tuples::length<key_comp_tuple>::value)|| tuples::length<key_extractor_tuple>::value<= tuples::length<key_comp_tuple>::value)
1255 Возвращает detail::compare_ckey_cval< key_extractor_tuple,value_type, cons_key_tuple,key_comp_tuple >::compare( detail::make_cons_stdtuple(x),y.composite_key.key_extractors(), y.value,key_comps())
```

<a id="sym-1698481"></a>

## boost::multi_index::composite_key_hash::composite_key_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1280 · function

```
boost::multi_index::composite_key_hash::composite_key_hash(BOOST_MULTI_INDEX_CK_ENUM (BOOST_MULTI_INDEX_CK_CTOR_ARG,Hash))
```

AST · строки 1280–1283

```
1281 Инициализирует — : super(BOOST_MULTI_INDEX_CK_ENUM_PARAMS(k))
1283 Пустое тело функции.
```

<a id="sym-1698482"></a>

## boost::multi_index::composite_key_hash::composite_key_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1285 · function

```
boost::multi_index::composite_key_hash::composite_key_hash(const key_hasher_tuple & x)
```

AST · строки 1285–1285

```
1285 Инициализирует — :super(x)
1285 Пустое тело функции.
```

<a id="sym-1698483"></a>

## boost::multi_index::composite_key_hash::key_hash_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1287 · function

```
const key_hasher_tuple & boost::multi_index::composite_key_hash::key_hash_functions() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1287–1287

```
1287 Возвращает *this
```

<a id="sym-1698484"></a>

## boost::multi_index::composite_key_hash::key_hash_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1288 · function

```
key_hasher_tuple & boost::multi_index::composite_key_hash::key_hash_functions()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1288–1288

```
1288 Возвращает *this
```

<a id="sym-1698485"></a>

## boost::multi_index::composite_key_hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1291 · function

```
std::size_t boost::multi_index::composite_key_hash::operator ()(const composite_key_result<CompositeKey> & x) const
```

AST · строки 1291–1304

```
1293 Операция — typedef typename CompositeKey::key_extractor_tuple key_extractor_tuple;
1294 Операция — typedef typename CompositeKey::value_type value_type;
1296 Вызывает BOOST_STATIC_ASSERT( tuples::length<key_extractor_tuple>::value== tuples::length<key_hasher_tuple>::value)
1300 Возвращает detail::hash_ckey< key_extractor_tuple,value_type, key_hasher_tuple >::hash(x.composite_key.key_extractors(),x.value,key_hash_functions())
```

<a id="sym-1698486"></a>

## boost::multi_index::composite_key_hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1307 · function

```
std::size_t boost::multi_index::composite_key_hash::operator ()(const tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS (Value)> & x) const
```

AST · строки 1307–1319

```
1310 Операция — typedef tuple<BOOST_MULTI_INDEX_CK_ENUM_PARAMS(Value)> key_tuple;
1312 Вызывает BOOST_STATIC_ASSERT( tuples::length<key_tuple>::value== tuples::length<key_hasher_tuple>::value)
1316 Возвращает detail::hash_cval< key_tuple,key_hasher_tuple >::hash(x,key_hash_functions())
```

<a id="sym-1698487"></a>

## boost::multi_index::composite_key_hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/composite_key.hpp, строка 1324 · function

```
std::size_t boost::multi_index::composite_key_hash::operator ()(const std::tuple<Values...> & x) const
```

AST · строки 1324–1337

```
1326 Операция — typedef std::tuple<Values...> key_tuple;
1327 Операция — typedef typename detail::cons_stdtuple_ctor< key_tuple>::result_type cons_key_tuple;
1330 Вызывает BOOST_STATIC_ASSERT( std::tuple_size<key_tuple>::value== static_cast<std::size_t>(tuples::length<key_hasher_tuple>::value))
1334 Возвращает detail::hash_cval< cons_key_tuple,key_hasher_tuple >::hash(detail::make_cons_stdtuple(x),key_hash_functions())
```

<a id="sym-1698488"></a>

## boost::multi_index::detail::adl_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/adl_swap.hpp, строка 26 · function

```
void boost::multi_index::detail::adl_swap(T & x,T & y)
```

AST · строки 26–36

```
29 Ветка препроцессора — #if !defined(BOOST_FUNCTION_SCOPE_USING_DECLARATION_BREAKS_ADL)
30   Объявляет — using std::swap;
31   Вызывает swap(x,y)
32   Ветка препроцессора — #else
33     Вызывает std::swap(x,y)
```

<a id="sym-1698489"></a>

## boost::multi_index::detail::any_container_view::any_container_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/any_container_view.hpp, строка 29 · function

```
boost::multi_index::detail::any_container_view::any_container_view(const Container & x)
```

AST · строки 29–29

```
29 Инициализирует — :px(&x),pt(vtable_for<Container>())
29 Пустое тело функции.
```

<a id="sym-1698490"></a>

## boost::multi_index::detail::any_container_view::container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/any_container_view.hpp, строка 31 · function

```
const void * boost::multi_index::detail::any_container_view::container() const
```

AST · строки 31–31

```
31 Возвращает px
```

<a id="sym-1698491"></a>

## boost::multi_index::detail::any_container_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/any_container_view.hpp, строка 32 · function

```
ConstIterator boost::multi_index::detail::any_container_view::begin() const
```

Возвращает результат pt->begin с аргументами px. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает pt->begin(px)
```

<a id="sym-1698492"></a>

## boost::multi_index::detail::any_container_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/any_container_view.hpp, строка 33 · function

```
ConstIterator boost::multi_index::detail::any_container_view::end() const
```

Возвращает результат pt->end с аргументами px. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает pt->end(px)
```

<a id="sym-1698493"></a>

## boost::multi_index::detail::any_container_view::begin_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/any_container_view.hpp, строка 43 · function

```
ConstIterator boost::multi_index::detail::any_container_view::begin_for(const void * px)
```

AST · строки 43–46

```
45 Возвращает static_cast<const Container*>(px)->begin()
```

<a id="sym-1698494"></a>

## boost::multi_index::detail::any_container_view::end_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/any_container_view.hpp, строка 49 · function

```
ConstIterator boost::multi_index::detail::any_container_view::end_for(const void * px)
```

AST · строки 49–52

```
51 Возвращает static_cast<const Container*>(px)->end()
```

<a id="sym-1698495"></a>

## boost::multi_index::detail::any_container_view::vtable_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/any_container_view.hpp, строка 55 · function

```
vtable * boost::multi_index::detail::any_container_view::vtable_for()
```

AST · строки 55–64

```
57 Объявляет — static vtable v= { &begin_for<Container>, &end_for<Container> };
63 Возвращает &v
```

<a id="sym-1698496"></a>

## boost::multi_index::detail::archive_constructed::archive_constructed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/archive_constructed.hpp, строка 35 · function

```
boost::multi_index::detail::archive_constructed::archive_constructed(Archive & ar,const unsigned int version)
```

AST с фрагментами · строки 35–46

```
37 Вызывает core::load_construct_data_adl(ar,&get(),version)
38 Операция — BOOST_TRY{ ar>>get()
```

<a id="sym-1698497"></a>

## boost::multi_index::detail::archive_constructed::archive_constructed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/archive_constructed.hpp, строка 49 · function

```
boost::multi_index::detail::archive_constructed::archive_constructed(const char * name,Archive & ar,const unsigned int version)
```

AST с фрагментами · строки 49–60

```
51 Вызывает core::load_construct_data_adl(ar,&get(),version)
52 Операция — BOOST_TRY{ ar>>core::make_nvp(name,get())
```

<a id="sym-1698498"></a>

## boost::multi_index::detail::archive_constructed::~archive_constructed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/archive_constructed.hpp, строка 62 · function

```
boost::multi_index::detail::archive_constructed::~archive_constructed()
```

AST · строки 62–65

```
64 Вызывает (&get())->~T()
```

<a id="sym-1698499"></a>

## boost::multi_index::detail::archive_constructed::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/archive_constructed.hpp, строка 69 · function

```
T & boost::multi_index::detail::archive_constructed::get()
```

Границы Ctags · строки 69–69

```
69 Возвращает *reinterpret_cast<T*>(&space)
```

<a id="sym-1698500"></a>

## boost::multi_index::detail::auto_space::auto_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/auto_space.hpp, строка 56 · function

```
boost::multi_index::detail::auto_space::auto_space(const Allocator & al=Allocator (),size_type n=1)
```

AST · строки 56–58

```
56 Инициализирует — : al_(al),n_(n),data_(n_?alloc_traits::allocate(al_,n_):pointer(0))
58 Пустое тело функции.
```

<a id="sym-1698501"></a>

## boost::multi_index::detail::auto_space::~auto_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/auto_space.hpp, строка 60 · function

```
boost::multi_index::detail::auto_space::~auto_space()
```

AST · строки 60–60

```
60 Если (n_)
60   Вызывает alloc_traits::deallocate(al_,data_,n_)
```

<a id="sym-1698502"></a>

## boost::multi_index::detail::auto_space::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/auto_space.hpp, строка 62 · function

```
Allocator boost::multi_index::detail::auto_space::get_allocator() const
```

AST · строки 62–62

```
62 Возвращает al_
```

<a id="sym-1698503"></a>

## boost::multi_index::detail::auto_space::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/auto_space.hpp, строка 64 · function

```
pointer boost::multi_index::detail::auto_space::data() const
```

AST · строки 64–64

```
64 Возвращает data_
```

<a id="sym-1698504"></a>

## boost::multi_index::detail::auto_space::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/auto_space.hpp, строка 66 · function

```
void boost::multi_index::detail::auto_space::swap(auto_space & x)
```

AST · строки 66–72

```
68 Вызывает swap( x, boost::integral_constant< bool,alloc_traits::propagate_on_container_swap::value>())
```

<a id="sym-1698505"></a>

## boost::multi_index::detail::auto_space::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/auto_space.hpp, строка 74 · function

```
void boost::multi_index::detail::auto_space::swap(auto_space & x,boost::true_type)
```

AST · строки 74–79

```
76 Вызывает adl_swap(al_,x.al_)
77 Вызывает std::swap(n_,x.n_)
78 Вызывает std::swap(data_,x.data_)
```

<a id="sym-1698506"></a>

## boost::multi_index::detail::auto_space::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/auto_space.hpp, строка 81 · function

```
void boost::multi_index::detail::auto_space::swap(auto_space & x,boost::false_type)
```

AST · строки 81–85

```
83 Вызывает std::swap(n_,x.n_)
84 Вызывает std::swap(data_,x.data_)
```

<a id="sym-1698507"></a>

## boost::multi_index::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/auto_space.hpp, строка 94 · function

```
void boost::multi_index::detail::swap(auto_space<T,Allocator> & x,auto_space<T,Allocator> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает x.swap(y)
```

<a id="sym-1698508"></a>

## boost::multi_index::detail::bad_archive_exception::bad_archive_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bad_archive_exception.hpp, строка 27 · function

```
boost::multi_index::detail::bad_archive_exception::bad_archive_exception()
```

AST · строки 27–27

```
27 Инициализирует — :std::runtime_error("Invalid or corrupted archive")
27 Пустое тело функции.
```

<a id="sym-1698509"></a>

## boost::multi_index::detail::nth_layer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/base_type.hpp, строка 49 · prototype

```
boost::multi_index::detail::nth_layer::BOOST_STATIC_CONSTANT(int,length=mpl::size<IndexSpecifierList>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1698510"></a>

## boost::multi_index::detail::multi_index_base_type::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/base_type.hpp, строка 65 · prototype

```
boost::multi_index::detail::multi_index_base_type::BOOST_STATIC_ASSERT(detail::is_index_list<IndexSpecifierList>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1698511"></a>

## boost::multi_index::detail::bidir_node_iterator::bidir_node_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bidir_node_iterator.hpp, строка 44 · function

```
boost::multi_index::detail::bidir_node_iterator::bidir_node_iterator()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1698512"></a>

## boost::multi_index::detail::bidir_node_iterator::bidir_node_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bidir_node_iterator.hpp, строка 45 · function

```
boost::multi_index::detail::bidir_node_iterator::bidir_node_iterator(Node * node_)
```

AST · строки 45–45

```
45 Инициализирует — :node(node_)
45 Пустое тело функции.
```

<a id="sym-1698513"></a>

## boost::multi_index::detail::bidir_node_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bidir_node_iterator.hpp, строка 47 · function

```
const typename Node::value_type & boost::multi_index::detail::bidir_node_iterator::operator *() const
```

Возвращает результат node->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–50

```
49 Возвращает node->value()
```

<a id="sym-1698514"></a>

## boost::multi_index::detail::bidir_node_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bidir_node_iterator.hpp, строка 52 · function

```
bidir_node_iterator & boost::multi_index::detail::bidir_node_iterator::operator ++()
```

Границы Ctags · строки 52–56

```
54 Вызывает Node::increment(node)
55 Возвращает *this
```

<a id="sym-1698515"></a>

## boost::multi_index::detail::bidir_node_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bidir_node_iterator.hpp, строка 58 · function

```
bidir_node_iterator & boost::multi_index::detail::bidir_node_iterator::operator --()
```

Границы Ctags · строки 58–62

```
60 Вызывает Node::decrement(node)
61 Возвращает *this
```

<a id="sym-1698516"></a>

## boost::multi_index::detail::bidir_node_iterator::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bidir_node_iterator.hpp, строка 70 · function

```
void boost::multi_index::detail::bidir_node_iterator::serialize(Archive & ar,const unsigned int version)
```

Передаёт управление core::split_member с аргументами ar,*this,version. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает core::split_member(ar,*this,version)
```

<a id="sym-1698517"></a>

## boost::multi_index::detail::bidir_node_iterator::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bidir_node_iterator.hpp, строка 78 · function

```
void boost::multi_index::detail::bidir_node_iterator::save(Archive & ar,const unsigned int) const
```

AST · строки 78–82

```
80 Объявляет — node_base_type* bnode=node;
81 Операция — ar<<core::make_nvp("pointer",bnode)
```

<a id="sym-1698518"></a>

## boost::multi_index::detail::bidir_node_iterator::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bidir_node_iterator.hpp, строка 85 · function

```
void boost::multi_index::detail::bidir_node_iterator::load(Archive & ar,const unsigned int)
```

AST · строки 85–90

```
87 Объявляет — node_base_type* bnode;
88 Операция — ar>>core::make_nvp("pointer",bnode)
89 Записывает в node значение static_cast<Node*>(bnode)
```

<a id="sym-1698519"></a>

## boost::multi_index::detail::bidir_node_iterator::get_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bidir_node_iterator.hpp, строка 97 · function

```
Node * boost::multi_index::detail::bidir_node_iterator::get_node() const
```

AST · строки 97–97

```
97 Возвращает node
```

<a id="sym-1698520"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bidir_node_iterator.hpp, строка 104 · function

```
bool boost::multi_index::detail::operator ==(const bidir_node_iterator<Node> & x,const bidir_node_iterator<Node> & y)
```

AST · строки 104–109

```
108 Возвращает x.get_node()==y.get_node()
```

<a id="sym-1698521"></a>

## boost::multi_index::detail::bucket_array_base::size_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 84 · function

```
std::size_t boost::multi_index::detail::bucket_array_base::size_index(std::size_t n)
```

AST · строки 84–89

```
86 Объявляет — const std::size_t *bound=std::lower_bound(sizes,sizes+sizes_length,n);
87 Если (bound==sizes+sizes_length)
87   Операция — --bound
88 Возвращает bound-sizes
```

<a id="sym-1698522"></a>

## boost::multi_index::detail::bucket_array_base::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 94 · function

```
std::size_t boost::multi_index::detail::bucket_array_base::position(std::size_t hash,std::size_t size_index_)
```

AST с фрагментами · строки 94–107

```
101 Выбор ветви — switch(size_index_)
102   Ветка default
103   Фрагмент с неоднозначным синтаксисом — BOOST_PP_REPEAT( BOOST_PP_SEQ_SIZE(BOOST_MULTI_INDEX_BA_SIZES), BOOST_MULTI_INDEX_BA_POSITION_CASE,~)
```

<a id="sym-1698523"></a>

## boost::multi_index::detail::bucket_array::bucket_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 142 · function

```
boost::multi_index::detail::bucket_array::bucket_array(const Allocator & al,pointer end_,std::size_t size_)
```

AST · строки 142–147

```
142 Инициализирует — : size_index_(super::size_index(size_)), spc(al,static_cast<auto_space_size_type>(super::sizes[size_index_]+1))
146 Вызывает clear(end_)
```

<a id="sym-1698524"></a>

## boost::multi_index::detail::bucket_array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 149 · function

```
std::size_t boost::multi_index::detail::bucket_array::size() const
```

Возвращает результат индексирования super::sizes значением size_index_. Проверка допустимости индекса внутри оператора [] зависит от типа super::sizes.

AST · строки 149–152

```
151 Возвращает super::sizes[size_index_]
```

<a id="sym-1698525"></a>

## boost::multi_index::detail::bucket_array::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 154 · function

```
std::size_t boost::multi_index::detail::bucket_array::position(std::size_t hash) const
```

Возвращает результат super::position с аргументами hash,size_index_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает super::position(hash,size_index_)
```

<a id="sym-1698526"></a>

## boost::multi_index::detail::bucket_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 159 · function

```
base_pointer boost::multi_index::detail::bucket_array::begin() const
```

Возвращает результат buckets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает buckets()
```

<a id="sym-1698527"></a>

## boost::multi_index::detail::bucket_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 160 · function

```
base_pointer boost::multi_index::detail::bucket_array::end() const
```

AST · строки 160–160

```
160 Возвращает buckets()+size()
```

<a id="sym-1698528"></a>

## boost::multi_index::detail::bucket_array::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 161 · function

```
base_pointer boost::multi_index::detail::bucket_array::at(std::size_t n) const
```

AST · строки 161–161

```
161 Возвращает buckets()+n
```

<a id="sym-1698529"></a>

## boost::multi_index::detail::bucket_array::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 163 · function

```
void boost::multi_index::detail::bucket_array::clear(pointer end_)
```

AST · строки 163–168

```
165 Цикл — for(base_pointer x=begin(),y=end();x!=y;++x)
165   Записывает в x->prior() значение pointer(0)
166 Записывает в end()->prior() значение end_->prior()=end_
167 Записывает в end_->next() значение end()
```

<a id="sym-1698530"></a>

## boost::multi_index::detail::bucket_array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 170 · function

```
void boost::multi_index::detail::bucket_array::swap(bucket_array & x)
```

AST · строки 170–174

```
172 Вызывает std::swap(size_index_,x.size_index_)
173 Вызывает spc.swap(x.spc)
```

<a id="sym-1698531"></a>

## boost::multi_index::detail::bucket_array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 177 · function

```
void boost::multi_index::detail::bucket_array::swap(bucket_array & x,BoolConstant swap_allocators)
```

AST · строки 177–181

```
179 Вызывает std::swap(size_index_,x.size_index_)
180 Вызывает spc.swap(x.spc,swap_allocators)
```

<a id="sym-1698532"></a>

## boost::multi_index::detail::bucket_array::buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 190 · function

```
base_pointer boost::multi_index::detail::bucket_array::buckets() const
```

Возвращает результат spc.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает spc.data()
```

<a id="sym-1698533"></a>

## boost::multi_index::detail::bucket_array::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 204 · function

```
void boost::multi_index::detail::bucket_array::serialize(Archive &,const unsigned int)
```

AST · строки 204–206

```
205 Пустое тело функции.
```

<a id="sym-1698534"></a>

## boost::multi_index::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 211 · function

```
void boost::multi_index::detail::swap(bucket_array<Allocator> & x,bucket_array<Allocator> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает x.swap(y)
```

<a id="sym-1698535"></a>

## boost::serialization::load_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/bucket_array.hpp, строка 235 · function

```
void boost::serialization::load_construct_data(Archive &,boost::multi_index::detail::bucket_array<Allocator> *,const unsigned int)
```

AST · строки 235–240

```
239 Вызывает throw_exception(boost::multi_index::detail::bad_archive_exception())
```

<a id="sym-1698536"></a>

## boost::multi_index::detail::cons_stdtuple_ctor_terminal::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/cons_stdtuple.hpp, строка 39 · function

```
result_type boost::multi_index::detail::cons_stdtuple_ctor_terminal::create(const StdTuple &)
```

Возвращает результат boost::tuples::null_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает boost::tuples::null_type()
```

<a id="sym-1698537"></a>

## boost::multi_index::detail::cons_stdtuple_ctor_normal::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/cons_stdtuple.hpp, строка 50 · function

```
result_type boost::multi_index::detail::cons_stdtuple_ctor_normal::create(const StdTuple & t)
```

Возвращает результат result_type с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает result_type(t)
```

<a id="sym-1698538"></a>

## boost::multi_index::detail::cons_stdtuple::cons_stdtuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/cons_stdtuple.hpp, строка 72 · function

```
boost::multi_index::detail::cons_stdtuple::cons_stdtuple(const StdTuple & t_)
```

AST · строки 72–72

```
72 Инициализирует — :t(t_)
72 Пустое тело функции.
```

<a id="sym-1698539"></a>

## boost::multi_index::detail::cons_stdtuple::get_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/cons_stdtuple.hpp, строка 74 · function

```
const head_type & boost::multi_index::detail::cons_stdtuple::get_head() const
```

Границы Ctags · строки 74–74

```
74 Возвращает std::get<N>(t)
```

<a id="sym-1698540"></a>

## boost::multi_index::detail::cons_stdtuple::get_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/cons_stdtuple.hpp, строка 75 · function

```
tail_type boost::multi_index::detail::cons_stdtuple::get_tail() const
```

Возвращает результат tail_ctor::create с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает tail_ctor::create(t)
```

<a id="sym-1698541"></a>

## boost::multi_index::detail::make_cons_stdtuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/cons_stdtuple.hpp, строка 82 · function

```
cons_stdtuple_ctor<StdTuple>::result_type boost::multi_index::detail::make_cons_stdtuple(const StdTuple & t)
```

AST · строки 82–85

```
84 Возвращает cons_stdtuple_ctor<StdTuple>::create(t)
```

<a id="sym-1698542"></a>

## boost::multi_index::detail::converter::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/converter.hpp, строка 30 · function

```
const Index & boost::multi_index::detail::converter::index(const MultiIndexContainer & x)
```

Границы Ctags · строки 30–30

```
30 Возвращает x
```

<a id="sym-1698543"></a>

## boost::multi_index::detail::converter::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/converter.hpp, строка 31 · function

```
Index & boost::multi_index::detail::converter::index(MultiIndexContainer & x)
```

Границы Ctags · строки 31–31

```
31 Возвращает x
```

<a id="sym-1698544"></a>

## boost::multi_index::detail::converter::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/converter.hpp, строка 33 · function

```
Index::const_iterator boost::multi_index::detail::converter::const_iterator(const MultiIndexContainer & x,typename MultiIndexContainer::final_node_type * node)
```

Возвращает результат x.Index::make_iterator с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–38

```
37 Возвращает x.Index::make_iterator(node)
```

<a id="sym-1698545"></a>

## boost::multi_index::detail::converter::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/converter.hpp, строка 40 · function

```
Index::iterator boost::multi_index::detail::converter::iterator(MultiIndexContainer & x,typename MultiIndexContainer::final_node_type * node)
```

Возвращает результат x.Index::make_iterator с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–45

```
44 Возвращает x.Index::make_iterator(node)
```

<a id="sym-1698546"></a>

## boost::multi_index::detail::copy_map_entry::copy_map_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 49 · function

```
boost::multi_index::detail::copy_map_entry::copy_map_entry(Node * f,Node * s)
```

AST · строки 49–49

```
49 Инициализирует — :first(f),second(s)
49 Пустое тело функции.
```

<a id="sym-1698547"></a>

## boost::multi_index::detail::copy_map_entry::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 54 · function

```
bool boost::multi_index::detail::copy_map_entry::operator <(const copy_map_entry<Node> & x) const
```

AST · строки 54–57

```
56 Возвращает std::less<Node*>()(first,x.first)
```

<a id="sym-1698548"></a>

## boost::multi_index::detail::copy_map_value_copier::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 63 · function

```
const Value & boost::multi_index::detail::copy_map_value_copier::operator ()(Value & x) const
```

Границы Ctags · строки 63–63

```
63 Возвращает x
```

<a id="sym-1698549"></a>

## boost::multi_index::detail::copy_map_value_mover::BOOST_RV_REF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 69 · function

```
boost::multi_index::detail::copy_map_value_mover::BOOST_RV_REF(Value)
```

Возвращает результат boost::move с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 69–69

```
69 Возвращает boost::move(x)
```

<a id="sym-1698550"></a>

## boost::multi_index::detail::copy_map::copy_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 85 · function

```
boost::multi_index::detail::copy_map::copy_map(const Allocator & al,size_type size,Node * header_org,Node * header_cpy)
```

AST · строки 85–89

```
86 Инициализирует — : al_(al),size_(size),spc(al_,size_),n(0), header_org_(header_org),header_cpy_(header_cpy),released(false)
89 Пустое тело функции.
```

<a id="sym-1698551"></a>

## boost::multi_index::detail::copy_map::~copy_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 91 · function

```
boost::multi_index::detail::copy_map::~copy_map()
```

AST · строки 91–100

```
93 Если (!released)
94   Цикл — for(size_type i=0;i<n;++i)
95     Вызывает alloc_traits::destroy( al_,boost::addressof((spc.data()+i)->second->value()))
97     Вызывает deallocate((spc.data()+i)->second)
```

<a id="sym-1698552"></a>

## boost::multi_index::detail::copy_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 102 · function

```
const_iterator boost::multi_index::detail::copy_map::begin() const
```

AST · строки 102–102

```
102 Возвращает raw_ptr<const_iterator>(spc.data())
```

<a id="sym-1698553"></a>

## boost::multi_index::detail::copy_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 103 · function

```
const_iterator boost::multi_index::detail::copy_map::end() const
```

AST · строки 103–103

```
103 Возвращает raw_ptr<const_iterator>(spc.data()+n)
```

<a id="sym-1698554"></a>

## boost::multi_index::detail::copy_map::copy_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 105 · function

```
void boost::multi_index::detail::copy_map::copy_clone(Node * node)
```

AST · строки 105–105

```
105 Вызывает clone(node,copy_map_value_copier())
```

<a id="sym-1698555"></a>

## boost::multi_index::detail::copy_map::move_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 106 · function

```
void boost::multi_index::detail::copy_map::move_clone(Node * node)
```

AST · строки 106–106

```
106 Вызывает clone(node,copy_map_value_mover())
```

<a id="sym-1698556"></a>

## boost::multi_index::detail::copy_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 108 · function

```
Node * boost::multi_index::detail::copy_map::find(Node * node) const
```

AST · строки 108–113

```
110 Если (node==header_org_)
110   Возвращает header_cpy_
111 Возвращает std::lower_bound( begin(),end(),copy_map_entry<Node>(node,0))->second
```

<a id="sym-1698557"></a>

## boost::multi_index::detail::copy_map::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 115 · function

```
void boost::multi_index::detail::copy_map::release()
```

Выполняет присваивание released из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в released значение true
```

<a id="sym-1698558"></a>

## boost::multi_index::detail::copy_map::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 129 · function

```
pointer boost::multi_index::detail::copy_map::allocate()
```

Возвращает результат alloc_traits::allocate с аргументами al_,1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает alloc_traits::allocate(al_,1)
```

<a id="sym-1698559"></a>

## boost::multi_index::detail::copy_map::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 134 · function

```
void boost::multi_index::detail::copy_map::deallocate(Node * node)
```

AST · строки 134–137

```
136 Вызывает alloc_traits::deallocate(al_,static_cast<pointer>(node),1)
```

<a id="sym-1698560"></a>

## boost::multi_index::detail::copy_map::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/copy_map.hpp, строка 140 · function

```
void boost::multi_index::detail::copy_map::clone(Node * node,ValueAccess access)
```

AST с фрагментами · строки 140–161

```
142 Записывает в (spc.data()+n)->first значение node
143 Записывает в (spc.data()+n)->second значение raw_ptr<Node*>(allocate())
144 Операция — BOOST_TRY{ alloc_traits::construct( al_,boost::addressof((spc.data()+n)->second->value()), access(node->value()))
```

<a id="sym-1698561"></a>

## boost::multi_index::detail::duplicates_iterator::duplicates_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/duplicates_iterator.hpp, строка 39 · function

```
boost::multi_index::detail::duplicates_iterator::duplicates_iterator(Node * node_,Node * end_,Predicate pred_)
```

AST · строки 39–43

```
39 Инициализирует — : node(node_),begin_chunk(0),end(end_),pred(pred_)
42 Вызывает advance()
```

<a id="sym-1698562"></a>

## boost::multi_index::detail::duplicates_iterator::duplicates_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/duplicates_iterator.hpp, строка 45 · function

```
boost::multi_index::detail::duplicates_iterator::duplicates_iterator(Node * end_,Predicate pred_)
```

AST · строки 45–48

```
45 Инициализирует — : node(end_),begin_chunk(end_),end(end_),pred(pred_)
47 Пустое тело функции.
```

<a id="sym-1698563"></a>

## boost::multi_index::detail::duplicates_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/duplicates_iterator.hpp, строка 50 · function

```
reference boost::multi_index::detail::duplicates_iterator::operator *() const
```

Возвращает результат node->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает node->value()
```

<a id="sym-1698564"></a>

## boost::multi_index::detail::duplicates_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/duplicates_iterator.hpp, строка 55 · function

```
pointer boost::multi_index::detail::duplicates_iterator::operator ->() const
```

AST · строки 55–58

```
57 Возвращает &node->value()
```

<a id="sym-1698565"></a>

## boost::multi_index::detail::duplicates_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/duplicates_iterator.hpp, строка 60 · function

```
duplicates_iterator & boost::multi_index::detail::duplicates_iterator::operator ++()
```

Границы Ctags · строки 60–65

```
62 Вызывает Node::increment(node)
63 Вызывает sync()
64 Возвращает *this
```

<a id="sym-1698566"></a>

## boost::multi_index::detail::duplicates_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/duplicates_iterator.hpp, строка 67 · function

```
duplicates_iterator boost::multi_index::detail::duplicates_iterator::operator ++(int)
```

AST · строки 67–72

```
69 Объявляет — duplicates_iterator tmp(*this);
70 Операция — ++(*this)
71 Возвращает tmp
```

<a id="sym-1698567"></a>

## boost::multi_index::detail::duplicates_iterator::get_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/duplicates_iterator.hpp, строка 74 · function

```
Node * boost::multi_index::detail::duplicates_iterator::get_node() const
```

AST · строки 74–74

```
74 Возвращает node
```

<a id="sym-1698568"></a>

## boost::multi_index::detail::duplicates_iterator::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/duplicates_iterator.hpp, строка 77 · function

```
void boost::multi_index::detail::duplicates_iterator::sync()
```

AST · строки 77–80

```
79 Если (node!=end&&pred(begin_chunk->value(),node->value()))
79   Вызывает advance()
```

<a id="sym-1698569"></a>

## boost::multi_index::detail::duplicates_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/duplicates_iterator.hpp, строка 82 · function

```
void boost::multi_index::detail::duplicates_iterator::advance()
```

AST · строки 82–89

```
84 Цикл — for(Node* node2=node;node!=end;node=node2)
85   Вызывает Node::increment(node2)
86   Если (node2!=end&&!pred(node->value(),node2->value()))
86     Выходит из ближайшего цикла или switch — break;
88 Записывает в begin_chunk значение node
```

<a id="sym-1698570"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/duplicates_iterator.hpp, строка 98 · function

```
bool boost::multi_index::detail::operator ==(const duplicates_iterator<Node,Predicate> & x,const duplicates_iterator<Node,Predicate> & y)
```

AST · строки 98–103

```
102 Возвращает x.get_node()==y.get_node()
```

<a id="sym-1698571"></a>

## boost::multi_index::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/duplicates_iterator.hpp, строка 106 · function

```
bool boost::multi_index::detail::operator !=(const duplicates_iterator<Node,Predicate> & x,const duplicates_iterator<Node,Predicate> & y)
```

AST · строки 106–111

```
110 Возвращает !(x==y)
```

<a id="sym-1698572"></a>

## boost::multi_index::detail::hashed_index_args::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_args.hpp, строка 93 · prototype

```
boost::multi_index::detail::hashed_index_args::BOOST_STATIC_ASSERT(is_tag<tag_list_type>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1698573"></a>

## boost::multi_index::detail::hashed_index_iterator::hashed_index_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 49 · function

```
boost::multi_index::detail::hashed_index_iterator::hashed_index_iterator()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1698574"></a>

## boost::multi_index::detail::hashed_index_iterator::hashed_index_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 50 · function

```
boost::multi_index::detail::hashed_index_iterator::hashed_index_iterator(Node * node_)
```

AST · строки 50–50

```
50 Инициализирует — :node(node_)
50 Пустое тело функции.
```

<a id="sym-1698575"></a>

## boost::multi_index::detail::hashed_index_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 52 · function

```
const typename Node::value_type & boost::multi_index::detail::hashed_index_iterator::operator *() const
```

Возвращает результат node->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–55

```
54 Возвращает node->value()
```

<a id="sym-1698576"></a>

## boost::multi_index::detail::hashed_index_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 57 · function

```
hashed_index_iterator & boost::multi_index::detail::hashed_index_iterator::operator ++()
```

Границы Ctags · строки 57–61

```
59 Вызывает this->increment(IteratorCategory())
60 Возвращает *this
```

<a id="sym-1698577"></a>

## boost::multi_index::detail::hashed_index_iterator::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 69 · function

```
void boost::multi_index::detail::hashed_index_iterator::serialize(Archive & ar,const unsigned int version)
```

Передаёт управление core::split_member с аргументами ar,*this,version. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает core::split_member(ar,*this,version)
```

<a id="sym-1698578"></a>

## boost::multi_index::detail::hashed_index_iterator::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 77 · function

```
void boost::multi_index::detail::hashed_index_iterator::save(Archive & ar,const unsigned int) const
```

AST · строки 77–81

```
79 Объявляет — node_base_type* bnode=node;
80 Операция — ar<<core::make_nvp("pointer",bnode)
```

<a id="sym-1698579"></a>

## boost::multi_index::detail::hashed_index_iterator::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 84 · function

```
void boost::multi_index::detail::hashed_index_iterator::load(Archive & ar,const unsigned int version)
```

AST · строки 84–87

```
86 Вызывает load(ar,version,IteratorCategory())
```

<a id="sym-1698580"></a>

## boost::multi_index::detail::hashed_index_iterator::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 90 · function

```
void boost::multi_index::detail::hashed_index_iterator::load(Archive & ar,const unsigned int version,hashed_index_global_iterator_tag)
```

AST · строки 90–100

```
93 Объявляет — node_base_type* bnode;
94 Операция — ar>>core::make_nvp("pointer",bnode)
95 Записывает в node значение static_cast<Node*>(bnode)
96 Если (version<1)
97   Объявляет — BucketArray* throw_away;
98   Операция — ar>>core::make_nvp("pointer",throw_away)
```

<a id="sym-1698581"></a>

## boost::multi_index::detail::hashed_index_iterator::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 103 · function

```
void boost::multi_index::detail::hashed_index_iterator::load(Archive & ar,const unsigned int version,hashed_index_local_iterator_tag)
```

AST · строки 103–117

```
106 Объявляет — node_base_type* bnode;
107 Операция — ar>>core::make_nvp("pointer",bnode)
108 Записывает в node значение static_cast<Node*>(bnode)
109 Если (version<1)
110   Объявляет — BucketArray* buckets;
111   Операция — ar>>core::make_nvp("pointer",buckets)
112   Если (buckets&&node&&node->impl()==buckets->end()->prior())
114     Записывает в node значение 0
```

<a id="sym-1698582"></a>

## boost::multi_index::detail::hashed_index_iterator::get_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 124 · function

```
Node * boost::multi_index::detail::hashed_index_iterator::get_node() const
```

AST · строки 124–124

```
124 Возвращает node
```

<a id="sym-1698583"></a>

## boost::multi_index::detail::hashed_index_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 128 · function

```
void boost::multi_index::detail::hashed_index_iterator::increment(hashed_index_global_iterator_tag)
```

AST · строки 128–131

```
130 Вызывает Node::template increment<IndexCategory>(node)
```

<a id="sym-1698584"></a>

## boost::multi_index::detail::hashed_index_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 133 · function

```
void boost::multi_index::detail::hashed_index_iterator::increment(hashed_index_local_iterator_tag)
```

AST · строки 133–136

```
135 Вызывает Node::template increment_local<IndexCategory>(node)
```

<a id="sym-1698585"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 145 · function

```
bool boost::multi_index::detail::operator ==(const hashed_index_iterator<Node,BucketArray,IndexCategory,IteratorCategory> & x,const hashed_index_iterator<Node,BucketArray,IndexCategory,IteratorCategory> & y)
```

AST · строки 145–152

```
151 Возвращает x.get_node()==y.get_node()
```

<a id="sym-1698586"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_iterator.hpp, строка 174 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1698587"></a>

## boost::multi_index::detail::hashed_index_base_node_impl::prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 116 · function

```
pointer & boost::multi_index::detail::hashed_index_base_node_impl::prior()
```

Границы Ctags · строки 116–116

```
116 Возвращает prior_
```

<a id="sym-1698588"></a>

## boost::multi_index::detail::hashed_index_base_node_impl::prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 117 · function

```
pointer boost::multi_index::detail::hashed_index_base_node_impl::prior() const
```

AST · строки 117–117

```
117 Возвращает prior_
```

<a id="sym-1698589"></a>

## boost::multi_index::detail::hashed_index_node_impl::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 137 · function

```
base_pointer & boost::multi_index::detail::hashed_index_node_impl::next()
```

Границы Ctags · строки 137–137

```
137 Возвращает next_
```

<a id="sym-1698590"></a>

## boost::multi_index::detail::hashed_index_node_impl::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 138 · function

```
base_pointer boost::multi_index::detail::hashed_index_node_impl::next() const
```

AST · строки 138–138

```
138 Возвращает next_
```

<a id="sym-1698591"></a>

## boost::multi_index::detail::hashed_index_node_impl::pointer_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 140 · function

```
pointer boost::multi_index::detail::hashed_index_node_impl::pointer_from(base_pointer x)
```

AST · строки 140–145

```
142 Возвращает static_cast<pointer>( static_cast<hashed_index_node_impl*>( raw_ptr<super*>(x)))
```

<a id="sym-1698592"></a>

## boost::multi_index::detail::hashed_index_node_impl::base_pointer_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 147 · function

```
base_pointer boost::multi_index::detail::hashed_index_node_impl::base_pointer_from(pointer x)
```

AST · строки 147–151

```
149 Возвращает static_cast<base_pointer>( raw_ptr<hashed_index_node_impl*>(x))
```

<a id="sym-1698593"></a>

## boost::multi_index::detail::default_assigner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 166 · function

```
void boost::multi_index::detail::default_assigner::operator ()(T & x,const T & val)
```

Выполняет присваивание x из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–166

```
166 Записывает в x значение val
```

<a id="sym-1698594"></a>

## boost::multi_index::detail::unlink_undo_assigner::unlink_undo_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 175 · function

```
boost::multi_index::detail::unlink_undo_assigner::unlink_undo_assigner()
```

AST · строки 175–175

```
175 Инициализирует — :pointer_track_count(0),base_pointer_track_count(0)
175 Пустое тело функции.
```

<a id="sym-1698595"></a>

## boost::multi_index::detail::unlink_undo_assigner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 177 · function

```
void boost::multi_index::detail::unlink_undo_assigner::operator ()(pointer & x,pointer val)
```

AST · строки 177–182

```
179 Записывает в pointer_tracks[pointer_track_count].x значение &x
180 Записывает в pointer_tracks[pointer_track_count++].val значение x
181 Записывает в x значение val
```

<a id="sym-1698596"></a>

## boost::multi_index::detail::unlink_undo_assigner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 184 · function

```
void boost::multi_index::detail::unlink_undo_assigner::operator ()(base_pointer & x,base_pointer val)
```

AST · строки 184–189

```
186 Записывает в base_pointer_tracks[base_pointer_track_count].x значение &x
187 Записывает в base_pointer_tracks[base_pointer_track_count++].val значение x
188 Записывает в x значение val
```

<a id="sym-1698597"></a>

## boost::multi_index::detail::unlink_undo_assigner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 191 · function

```
void boost::multi_index::detail::unlink_undo_assigner::operator ()()
```

AST · строки 191–203

```
195 Цикл с условием — while(pointer_track_count--)
196   Записывает в *(pointer_tracks[pointer_track_count].x) значение pointer_tracks[pointer_track_count].val
199 Цикл с условием — while(base_pointer_track_count--)
200   Записывает в *(base_pointer_tracks[base_pointer_track_count].x) значение base_pointer_tracks[base_pointer_track_count].val
```

<a id="sym-1698598"></a>

## boost::multi_index::detail::hashed_index_node_alg::is_first_of_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 235 · function

```
bool boost::multi_index::detail::hashed_index_node_alg::is_first_of_bucket(pointer x)
```

AST · строки 235–238

```
237 Возвращает x->prior()->next()!=base_pointer_from(x)
```

<a id="sym-1698599"></a>

## boost::multi_index::detail::hashed_index_node_alg::after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 240 · function

```
pointer boost::multi_index::detail::hashed_index_node_alg::after(pointer x)
```

AST · строки 240–243

```
242 Возвращает is_last_of_bucket(x)?x->next()->prior():pointer_from(x->next())
```

<a id="sym-1698600"></a>

## boost::multi_index::detail::hashed_index_node_alg::after_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 245 · function

```
pointer boost::multi_index::detail::hashed_index_node_alg::after_local(pointer x)
```

AST · строки 245–248

```
247 Возвращает is_last_of_bucket(x)?pointer(0):pointer_from(x->next())
```

<a id="sym-1698601"></a>

## boost::multi_index::detail::hashed_index_node_alg::next_to_inspect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 250 · function

```
pointer boost::multi_index::detail::hashed_index_node_alg::next_to_inspect(pointer x)
```

AST · строки 250–253

```
252 Возвращает is_last_of_bucket(x)?pointer(0):pointer_from(x->next())
```

<a id="sym-1698602"></a>

## boost::multi_index::detail::hashed_index_node_alg::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 255 · function

```
void boost::multi_index::detail::hashed_index_node_alg::link(pointer x,base_pointer buc,pointer end)
```

AST · строки 255–270

```
257 Если (buc->prior()==pointer(0))
258   Записывает в x->prior() значение end->prior()
259   Записывает в x->next() значение end->prior()->next()
260   Записывает в x->prior()->next() значение buc
261   Записывает в buc->prior() значение x
262   Записывает в end->prior() значение x
264 Иначе
265   Записывает в x->prior() значение buc->prior()->prior()
266   Записывает в x->next() значение base_pointer_from(buc->prior())
267   Записывает в buc->prior() значение x
268   Записывает в x->next()->prior() значение x
```

<a id="sym-1698603"></a>

## boost::multi_index::detail::hashed_index_node_alg::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 272 · function

```
void boost::multi_index::detail::hashed_index_node_alg::unlink(pointer x)
```

AST · строки 272–276

```
274 Объявляет — default_assigner assign;
275 Вызывает unlink(x,assign)
```

<a id="sym-1698604"></a>

## boost::multi_index::detail::hashed_index_node_alg::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 281 · function

```
void boost::multi_index::detail::hashed_index_node_alg::unlink(pointer x,Assigner & assign)
```

AST · строки 281–302

```
283 Если (is_first_of_bucket(x))
284   Если (is_last_of_bucket(x))
285     Вызывает assign(x->prior()->next()->prior(),pointer(0))
286     Вызывает assign(x->prior()->next(),x->next())
287     Вызывает assign(x->next()->prior()->prior(),x->prior())
289   Иначе
290     Вызывает assign(x->prior()->next()->prior(),pointer_from(x->next()))
291     Вызывает assign(x->next()->prior(),x->prior())
294 Иначе
294   Если (is_last_of_bucket(x))
295     Вызывает assign(x->prior()->next(),x->next())
296     Вызывает assign(x->next()->prior()->prior(),x->prior())
298   Иначе
299     Вызывает assign(x->prior()->next(),x->next())
300     Вызывает assign(x->next()->prior(),x->prior())
```

<a id="sym-1698605"></a>

## boost::multi_index::detail::hashed_index_node_alg::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 306 · function

```
void boost::multi_index::detail::hashed_index_node_alg::append(pointer x,pointer end)
```

AST · строки 306–312

```
308 Записывает в x->prior() значение end->prior()
309 Записывает в x->next() значение end->prior()->next()
310 Записывает в x->prior()->next() значение base_pointer_from(x)
311 Записывает в end->prior() значение x
```

<a id="sym-1698606"></a>

## boost::multi_index::detail::hashed_index_node_alg::unlink_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 314 · function

```
bool boost::multi_index::detail::hashed_index_node_alg::unlink_last(pointer end)
```

AST · строки 314–330

```
318 Объявляет — pointer x=end->prior();
319 Если (x->prior()->next()==base_pointer_from(x))
320   Записывает в x->prior()->next() значение x->next()
321   Записывает в end->prior() значение x->prior()
322   Возвращает false
324 Иначе
325   Записывает в x->prior()->next()->prior() значение pointer(0)
326   Записывает в x->prior()->next() значение x->next()
327   Записывает в end->prior() значение x->prior()
328   Возвращает true
```

<a id="sym-1698607"></a>

## boost::multi_index::detail::hashed_index_node_alg::pointer_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 333 · function

```
pointer boost::multi_index::detail::hashed_index_node_alg::pointer_from(base_pointer x)
```

Возвращает результат Node::pointer_from с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает Node::pointer_from(x)
```

<a id="sym-1698608"></a>

## boost::multi_index::detail::hashed_index_node_alg::base_pointer_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 338 · function

```
base_pointer boost::multi_index::detail::hashed_index_node_alg::base_pointer_from(pointer x)
```

Возвращает результат Node::base_pointer_from с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает Node::base_pointer_from(x)
```

<a id="sym-1698609"></a>

## boost::multi_index::detail::hashed_index_node_alg::is_last_of_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 343 · function

```
bool boost::multi_index::detail::hashed_index_node_alg::is_last_of_bucket(pointer x)
```

AST · строки 343–346

```
345 Возвращает x->next()->prior()!=x
```

<a id="sym-1698610"></a>

## boost::multi_index::detail::hashed_index_node_alg::is_first_of_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 357 · function

```
bool boost::multi_index::detail::hashed_index_node_alg::is_first_of_bucket(pointer x)
```

AST · строки 357–360

```
359 Возвращает x->prior()->next()->prior()==x
```

<a id="sym-1698611"></a>

## boost::multi_index::detail::hashed_index_node_alg::is_first_of_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 362 · function

```
bool boost::multi_index::detail::hashed_index_node_alg::is_first_of_group(pointer x)
```

AST · строки 362–367

```
364 Возвращает x->next()->prior()!=x&& x->next()->prior()->prior()->next()==base_pointer_from(x)
```

<a id="sym-1698612"></a>

## boost::multi_index::detail::hashed_index_node_alg::after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 369 · function

```
pointer boost::multi_index::detail::hashed_index_node_alg::after(pointer x)
```

AST · строки 369–376

```
371 Если (x->next()->prior()==x)
371   Возвращает pointer_from(x->next())
372 Если (x->next()->prior()->prior()==x)
372   Возвращает x->next()->prior()
373 Если (x->next()->prior()->prior()->next()==base_pointer_from(x))
374   Возвращает pointer_from(x->next())
375 Возвращает pointer_from(x->next())->next()->prior()
```

<a id="sym-1698613"></a>

## boost::multi_index::detail::hashed_index_node_alg::after_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 378 · function

```
pointer boost::multi_index::detail::hashed_index_node_alg::after_local(pointer x)
```

AST · строки 378–385

```
380 Если (x->next()->prior()==x)
380   Возвращает pointer_from(x->next())
381 Если (x->next()->prior()->prior()==x)
381   Возвращает pointer(0)
382 Если (x->next()->prior()->prior()->next()==base_pointer_from(x))
383   Возвращает pointer_from(x->next())
384 Возвращает pointer_from(x->next())->next()->prior()
```

<a id="sym-1698614"></a>

## boost::multi_index::detail::hashed_index_node_alg::next_to_inspect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 387 · function

```
pointer boost::multi_index::detail::hashed_index_node_alg::next_to_inspect(pointer x)
```

AST · строки 387–394

```
389 Если (x->next()->prior()==x)
389   Возвращает pointer_from(x->next())
390 Если (x->next()->prior()->prior()==x)
390   Возвращает pointer(0)
391 Если (x->next()->prior()->next()->prior()!=x->next()->prior())
392   Возвращает pointer(0)
393 Возвращает pointer_from(x->next()->prior()->next())
```

<a id="sym-1698615"></a>

## boost::multi_index::detail::hashed_index_node_alg::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 396 · function

```
void boost::multi_index::detail::hashed_index_node_alg::link(pointer x,base_pointer buc,pointer end)
```

AST · строки 396–411

```
398 Если (buc->prior()==pointer(0))
399   Записывает в x->prior() значение end->prior()
400   Записывает в x->next() значение end->prior()->next()
401   Записывает в x->prior()->next() значение buc
402   Записывает в buc->prior() значение x
403   Записывает в end->prior() значение x
405 Иначе
406   Записывает в x->prior() значение buc->prior()->prior()
407   Записывает в x->next() значение base_pointer_from(buc->prior())
408   Записывает в buc->prior() значение x
409   Записывает в x->next()->prior() значение x
```

<a id="sym-1698616"></a>

## boost::multi_index::detail::hashed_index_node_alg::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 413 · function

```
void boost::multi_index::detail::hashed_index_node_alg::link(pointer x,pointer first,pointer last)
```

AST · строки 413–438

```
415 Записывает в x->prior() значение first->prior()
416 Записывает в x->next() значение base_pointer_from(first)
417 Если (is_first_of_bucket(first))
418   Записывает в x->prior()->next()->prior() значение x
420 Иначе
421   Записывает в x->prior()->next() значение base_pointer_from(x)
424 Если (first==last)
425   Записывает в last->prior() значение x
427 Иначе
427   Если (first->next()==base_pointer_from(last))
428     Записывает в first->prior() значение last
429     Записывает в first->next() значение base_pointer_from(x)
431   Иначе
432     Объявляет — pointer second=pointer_from(first->next()), lastbutone=last->prior();
434     Записывает в second->prior() значение first
435     Записывает в first->prior() значение last
436     Записывает в lastbutone->next() значение base_pointer_from(x)
```

<a id="sym-1698617"></a>

## boost::multi_index::detail::hashed_index_node_alg::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 440 · function

```
void boost::multi_index::detail::hashed_index_node_alg::unlink(pointer x)
```

AST · строки 440–444

```
442 Объявляет — default_assigner assign;
443 Вызывает unlink(x,assign)
```

<a id="sym-1698618"></a>

## boost::multi_index::detail::hashed_index_node_alg::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 449 · function

```
void boost::multi_index::detail::hashed_index_node_alg::unlink(pointer x,Assigner & assign)
```

AST · строки 449–496

```
451 Если (x->prior()->next()==base_pointer_from(x))
452   Если (x->next()->prior()==x)
453     Вызывает left_unlink(x,assign)
454     Вызывает right_unlink(x,assign)
456   Иначе
456     Если (x->next()->prior()->prior()==x)
457       Вызывает left_unlink(x,assign)
458       Вызывает right_unlink_last_of_bucket(x,assign)
460     Иначе
460       Если (x->next()->prior()->prior()->next()== base_pointer_from(x))
462         Вызывает left_unlink(x,assign)
463         Вызывает right_unlink_first_of_group(x,assign)
465       Иначе
466         Вызывает unlink_last_but_one_of_group(x,assign)
469 Иначе
469   Если (x->prior()->next()->prior()==x)
470     Если (x->next()->prior()==x)
471       Вызывает left_unlink_first_of_bucket(x,assign)
472       Вызывает right_unlink(x,assign)
474     Иначе
474       Если (x->next()->prior()->prior()==x)
475         Вызывает assign(x->prior()->next()->prior(),pointer(0))
476         Вызывает assign(x->prior()->next(),x->next())
477         Вызывает assign(x->next()->prior()->prior(),x->prior())
479       Иначе
480         Вызывает left_unlink_first_of_bucket(x,assign)
481         Вызывает right_unlink_first_of_group(x,assign)
484   Иначе
484     Если (x->next()->prior()->prior()==x)
485       Вызывает left_unlink_last_of_group(x,assign)
486       Вызывает right_unlink_last_of_bucket(x,assign)
488     Иначе
488       Если (pointer_from(x->prior()->prior()->next()) ->next()==base_pointer_from(x))
490         Вызывает unlink_second_of_group(x,assign)
492       Иначе
493         Вызывает left_unlink_last_of_group(x,assign)
494         Вызывает right_unlink(x,assign)
```

<a id="sym-1698619"></a>

## boost::multi_index::detail::hashed_index_node_alg::link_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 500 · function

```
void boost::multi_index::detail::hashed_index_node_alg::link_range(pointer first,pointer last,base_pointer buc,pointer cend)
```

AST · строки 500–516

```
503 Если (buc->prior()==pointer(0))
504   Записывает в first->prior() значение cend->prior()
505   Записывает в last->next() значение cend->prior()->next()
506   Записывает в first->prior()->next() значение buc
507   Записывает в buc->prior() значение first
508   Записывает в cend->prior() значение last
510 Иначе
511   Записывает в first->prior() значение buc->prior()->prior()
512   Записывает в last->next() значение base_pointer_from(buc->prior())
513   Записывает в buc->prior() значение first
514   Записывает в last->next()->prior() значение last
```

<a id="sym-1698620"></a>

## boost::multi_index::detail::hashed_index_node_alg::append_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 518 · function

```
void boost::multi_index::detail::hashed_index_node_alg::append_range(pointer first,pointer last,pointer cend)
```

AST · строки 518–524

```
520 Записывает в first->prior() значение cend->prior()
521 Записывает в last->next() значение cend->prior()->next()
522 Записывает в first->prior()->next() значение base_pointer_from(first)
523 Записывает в cend->prior() значение last
```

<a id="sym-1698621"></a>

## boost::multi_index::detail::hashed_index_node_alg::unlink_last_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 526 · function

```
std::pair<pointer,bool> boost::multi_index::detail::hashed_index_node_alg::unlink_last_group(pointer end)
```

AST · строки 526–557

```
530 Объявляет — pointer x=end->prior();
531 Если (x->prior()->next()==base_pointer_from(x))
532   Записывает в x->prior()->next() значение x->next()
533   Записывает в end->prior() значение x->prior()
534   Возвращает std::make_pair(x,false)
536 Иначе
536   Если (x->prior()->next()->prior()==x)
537     Записывает в x->prior()->next()->prior() значение pointer(0)
538     Записывает в x->prior()->next() значение x->next()
539     Записывает в end->prior() значение x->prior()
540     Возвращает std::make_pair(x,true)
542   Иначе
543     Объявляет — pointer y=pointer_from(x->prior()->next());
545     Если (y->prior()->next()==base_pointer_from(y))
546       Записывает в y->prior()->next() значение x->next()
547       Записывает в end->prior() значение y->prior()
548       Возвращает std::make_pair(y,false)
550     Иначе
551       Записывает в y->prior()->next()->prior() значение pointer(0)
552       Записывает в y->prior()->next() значение x->next()
553       Записывает в end->prior() значение y->prior()
554       Возвращает std::make_pair(y,true)
```

<a id="sym-1698622"></a>

## boost::multi_index::detail::hashed_index_node_alg::unlink_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 559 · function

```
void boost::multi_index::detail::hashed_index_node_alg::unlink_range(pointer first,pointer last)
```

AST · строки 559–580

```
561 Если (is_first_of_bucket(first))
562   Если (is_last_of_bucket(last))
563     Записывает в first->prior()->next()->prior() значение pointer(0)
564     Записывает в first->prior()->next() значение last->next()
565     Записывает в last->next()->prior()->prior() значение first->prior()
567   Иначе
568     Записывает в first->prior()->next()->prior() значение pointer_from(last->next())
569     Записывает в last->next()->prior() значение first->prior()
572 Иначе
572   Если (is_last_of_bucket(last))
573     Записывает в first->prior()->next() значение last->next()
574     Записывает в last->next()->prior()->prior() значение first->prior()
576   Иначе
577     Записывает в first->prior()->next() значение last->next()
578     Записывает в last->next()->prior() значение first->prior()
```

<a id="sym-1698623"></a>

## boost::multi_index::detail::hashed_index_node_alg::pointer_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 583 · function

```
pointer boost::multi_index::detail::hashed_index_node_alg::pointer_from(base_pointer x)
```

Возвращает результат Node::pointer_from с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–586

```
585 Возвращает Node::pointer_from(x)
```

<a id="sym-1698624"></a>

## boost::multi_index::detail::hashed_index_node_alg::base_pointer_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 588 · function

```
base_pointer boost::multi_index::detail::hashed_index_node_alg::base_pointer_from(pointer x)
```

Возвращает результат Node::base_pointer_from с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает Node::base_pointer_from(x)
```

<a id="sym-1698625"></a>

## boost::multi_index::detail::hashed_index_node_alg::is_last_of_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 593 · function

```
bool boost::multi_index::detail::hashed_index_node_alg::is_last_of_bucket(pointer x)
```

AST · строки 593–596

```
595 Возвращает x->next()->prior()->prior()==x
```

<a id="sym-1698626"></a>

## boost::multi_index::detail::hashed_index_node_alg::left_unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 599 · function

```
void boost::multi_index::detail::hashed_index_node_alg::left_unlink(pointer x,Assigner & assign)
```

AST · строки 599–602

```
601 Вызывает assign(x->prior()->next(),x->next())
```

<a id="sym-1698627"></a>

## boost::multi_index::detail::hashed_index_node_alg::right_unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 605 · function

```
void boost::multi_index::detail::hashed_index_node_alg::right_unlink(pointer x,Assigner & assign)
```

AST · строки 605–608

```
607 Вызывает assign(x->next()->prior(),x->prior())
```

<a id="sym-1698628"></a>

## boost::multi_index::detail::hashed_index_node_alg::left_unlink_first_of_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 611 · function

```
void boost::multi_index::detail::hashed_index_node_alg::left_unlink_first_of_bucket(pointer x,Assigner & assign)
```

AST · строки 611–614

```
613 Вызывает assign(x->prior()->next()->prior(),pointer_from(x->next()))
```

<a id="sym-1698629"></a>

## boost::multi_index::detail::hashed_index_node_alg::right_unlink_last_of_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 617 · function

```
void boost::multi_index::detail::hashed_index_node_alg::right_unlink_last_of_bucket(pointer x,Assigner & assign)
```

AST · строки 617–620

```
619 Вызывает assign(x->next()->prior()->prior(),x->prior())
```

<a id="sym-1698630"></a>

## boost::multi_index::detail::hashed_index_node_alg::right_unlink_first_of_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 623 · function

```
void boost::multi_index::detail::hashed_index_node_alg::right_unlink_first_of_group(pointer x,Assigner & assign)
```

AST · строки 623–637

```
625 Объявляет — pointer second=pointer_from(x->next()), last=second->prior(), lastbutone=last->prior();
628 Если (second==lastbutone)
629   Вызывает assign(second->next(),base_pointer_from(last))
630   Вызывает assign(second->prior(),x->prior())
632 Иначе
633   Вызывает assign(lastbutone->next(),base_pointer_from(second))
634   Вызывает assign(second->next()->prior(),last)
635   Вызывает assign(second->prior(),x->prior())
```

<a id="sym-1698631"></a>

## boost::multi_index::detail::hashed_index_node_alg::left_unlink_last_of_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 640 · function

```
void boost::multi_index::detail::hashed_index_node_alg::left_unlink_last_of_group(pointer x,Assigner & assign)
```

AST · строки 640–654

```
642 Объявляет — pointer lastbutone=x->prior(), first=pointer_from(lastbutone->next()), second=pointer_from(first->next());
645 Если (lastbutone==second)
646   Вызывает assign(lastbutone->prior(),first)
647   Вызывает assign(lastbutone->next(),x->next())
649 Иначе
650   Вызывает assign(second->prior(),lastbutone)
651   Вызывает assign(lastbutone->prior()->next(),base_pointer_from(first))
652   Вызывает assign(lastbutone->next(),x->next())
```

<a id="sym-1698632"></a>

## boost::multi_index::detail::hashed_index_node_alg::unlink_last_but_one_of_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 657 · function

```
void boost::multi_index::detail::hashed_index_node_alg::unlink_last_but_one_of_group(pointer x,Assigner & assign)
```

AST · строки 657–670

```
659 Объявляет — pointer first=pointer_from(x->next()), second=pointer_from(first->next()), last=second->prior();
662 Если (second==x)
663   Вызывает assign(last->prior(),first)
664   Вызывает assign(first->next(),base_pointer_from(last))
666 Иначе
667   Вызывает assign(last->prior(),x->prior())
668   Вызывает assign(x->prior()->next(),base_pointer_from(first))
```

<a id="sym-1698633"></a>

## boost::multi_index::detail::hashed_index_node_alg::unlink_second_of_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 673 · function

```
void boost::multi_index::detail::hashed_index_node_alg::unlink_second_of_group(pointer x,Assigner & assign)
```

AST · строки 673–686

```
675 Объявляет — pointer last=x->prior(), lastbutone=last->prior(), first=pointer_from(lastbutone->next());
678 Если (lastbutone==x)
679   Вызывает assign(first->next(),base_pointer_from(last))
680   Вызывает assign(last->prior(),first)
682 Иначе
683   Вызывает assign(first->next(),x->next())
684   Вызывает assign(x->next()->prior(),last)
```

<a id="sym-1698634"></a>

## boost::multi_index::detail::hashed_index_node::prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 723 · function

```
impl_pointer & boost::multi_index::detail::hashed_index_node::prior()
```

Возвращает результат trampoline::prior без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 723–723

```
723 Возвращает trampoline::prior()
```

<a id="sym-1698635"></a>

## boost::multi_index::detail::hashed_index_node::prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 724 · function

```
impl_pointer boost::multi_index::detail::hashed_index_node::prior() const
```

Возвращает результат trampoline::prior без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–724

```
724 Возвращает trampoline::prior()
```

<a id="sym-1698636"></a>

## boost::multi_index::detail::hashed_index_node::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 725 · function

```
impl_base_pointer & boost::multi_index::detail::hashed_index_node::next()
```

Возвращает результат trampoline::next без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 725–725

```
725 Возвращает trampoline::next()
```

<a id="sym-1698637"></a>

## boost::multi_index::detail::hashed_index_node::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 726 · function

```
impl_base_pointer boost::multi_index::detail::hashed_index_node::next() const
```

Возвращает результат trampoline::next без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 726–726

```
726 Возвращает trampoline::next()
```

<a id="sym-1698638"></a>

## boost::multi_index::detail::hashed_index_node::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 728 · function

```
impl_pointer boost::multi_index::detail::hashed_index_node::impl()
```

AST · строки 728–732

```
730 Возвращает static_cast<impl_pointer>( static_cast<impl_type*>(static_cast<trampoline*>(this)))
```

<a id="sym-1698639"></a>

## boost::multi_index::detail::hashed_index_node::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 734 · function

```
const_impl_pointer boost::multi_index::detail::hashed_index_node::impl() const
```

AST · строки 734–738

```
736 Возвращает static_cast<const_impl_pointer>( static_cast<const impl_type*>(static_cast<const trampoline*>(this)))
```

<a id="sym-1698640"></a>

## boost::multi_index::detail::hashed_index_node::from_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 740 · function

```
hashed_index_node * boost::multi_index::detail::hashed_index_node::from_impl(impl_pointer x)
```

AST · строки 740–746

```
742 Возвращает static_cast<hashed_index_node*>( static_cast<trampoline*>( raw_ptr<impl_type*>(x)))
```

<a id="sym-1698641"></a>

## boost::multi_index::detail::hashed_index_node::from_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 748 · function

```
const hashed_index_node * boost::multi_index::detail::hashed_index_node::from_impl(const_impl_pointer x)
```

AST · строки 748–754

```
750 Возвращает static_cast<const hashed_index_node*>( static_cast<const trampoline*>( raw_ptr<const impl_type*>(x)))
```

<a id="sym-1698642"></a>

## boost::multi_index::detail::hashed_index_node::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 759 · function

```
void boost::multi_index::detail::hashed_index_node::increment(hashed_index_node * & x)
```

AST · строки 759–762

```
761 Записывает в x значение from_impl(node_alg<Category>::type::after(x->impl()))
```

<a id="sym-1698643"></a>

## boost::multi_index::detail::hashed_index_node::increment_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/hash_index_node.hpp, строка 765 · function

```
void boost::multi_index::detail::hashed_index_node::increment_local(hashed_index_node * & x)
```

AST · строки 765–768

```
767 Записывает в x значение from_impl(node_alg<Category>::type::after_local(x->impl()))
```

<a id="sym-1698644"></a>

## boost::multi_index::detail::header_holder::header_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/header_holder.hpp, строка 35 · function

```
boost::multi_index::detail::header_holder::header_holder()
```

AST · строки 35–35

```
35 Инициализирует — :member(final().allocate_node())
35 Пустое тело функции.
```

<a id="sym-1698645"></a>

## boost::multi_index::detail::header_holder::~header_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/header_holder.hpp, строка 36 · function

```
boost::multi_index::detail::header_holder::~header_holder()
```

AST · строки 36–36

```
36 Вызывает final().deallocate_node(&*member)
```

<a id="sym-1698646"></a>

## boost::multi_index::detail::header_holder::final

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/header_holder.hpp, строка 41 · function

```
Final & boost::multi_index::detail::header_holder::final()
```

Границы Ctags · строки 41–41

```
41 Возвращает *static_cast<Final*>(this)
```

<a id="sym-1698647"></a>

## boost::multi_index::detail::index_access_sequence_terminal::index_access_sequence_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_access_sequence.hpp, строка 38 · function

```
boost::multi_index::detail::index_access_sequence_terminal::index_access_sequence_terminal(void *)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1698648"></a>

## boost::multi_index::detail::index_access_sequence_normal::index_access_sequence_normal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_access_sequence.hpp, строка 46 · function

```
boost::multi_index::detail::index_access_sequence_normal::index_access_sequence_normal(MultiIndexContainer * p_)
```

AST · строки 46–46

```
46 Инициализирует — :p(p_)
46 Пустое тело функции.
```

<a id="sym-1698649"></a>

## boost::multi_index::detail::index_access_sequence_normal::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_access_sequence.hpp, строка 49 · function

```
nth_index<MultiIndexContainer,N>::type & boost::multi_index::detail::index_access_sequence_normal::get()
```

AST · строки 49–49

```
49 Возвращает p->template get<N>()
```

<a id="sym-1698650"></a>

## boost::multi_index::detail::index_access_sequence_normal::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_access_sequence.hpp, строка 52 · function

```
index_access_sequence<MultiIndexContainer,N+1> boost::multi_index::detail::index_access_sequence_normal::next()
```

AST · строки 52–52

```
52 Возвращает index_access_sequence<MultiIndexContainer,N+1>(p)
```

<a id="sym-1698651"></a>

## boost::multi_index::detail::index_access_sequence::index_access_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_access_sequence.hpp, строка 71 · function

```
boost::multi_index::detail::index_access_sequence::index_access_sequence(MultiIndexContainer * p)
```

AST · строки 71–71

```
71 Инициализирует — :super(p)
71 Пустое тело функции.
```

<a id="sym-1698652"></a>

## boost::multi_index::detail::index_base::index_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 94 · function

```
boost::multi_index::detail::index_base::index_base(const ctor_args_list &,const Allocator &)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1698653"></a>

## boost::multi_index::detail::index_base::index_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 96 · function

```
boost::multi_index::detail::index_base::index_base(const index_base<Value,IndexSpecifierList,Allocator> &,do_not_copy_elements_tag)
```

AST · строки 96–99

```
99 Пустое тело функции.
```

<a id="sym-1698654"></a>

## boost::multi_index::detail::index_base::copy_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 101 · function

```
void boost::multi_index::detail::index_base::copy_(const index_base<Value,IndexSpecifierList,Allocator> &,const copy_map_type &)
```

AST · строки 101–103

```
103 Пустое тело функции.
```

<a id="sym-1698655"></a>

## boost::multi_index::detail::index_base::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 105 · function

```
final_node_type * boost::multi_index::detail::index_base::insert_(const value_type & v,final_node_type * & x,lvalue_tag)
```

AST с фрагментами · строки 105–117

```
107 Записывает в x значение final().allocate_node()
108 Операция — BOOST_TRY{ final().construct_value(x,v)
```

<a id="sym-1698656"></a>

## boost::multi_index::detail::index_base::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 119 · function

```
final_node_type * boost::multi_index::detail::index_base::insert_(const value_type & v,final_node_type * & x,rvalue_tag)
```

AST с фрагментами · строки 119–131

```
121 Записывает в x значение final().allocate_node()
122 Операция — BOOST_TRY{ final().construct_value(x,boost::move(const_cast<value_type&>(v)))
```

<a id="sym-1698657"></a>

## boost::multi_index::detail::index_base::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 133 · function

```
final_node_type * boost::multi_index::detail::index_base::insert_(const value_type &,final_node_type * & x,emplaced_tag)
```

AST · строки 133–136

```
135 Возвращает x
```

<a id="sym-1698658"></a>

## boost::multi_index::detail::index_base::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 139 · function

```
final_node_type * boost::multi_index::detail::index_base::insert_(const value_type &,final_node_type * & x,MultiIndexContainer * p)
```

AST · строки 139–145

```
142 Вызывает p->final_extract_for_transfer_( x,index_access_sequence<final_type>(&final()))
144 Возвращает x
```

<a id="sym-1698659"></a>

## boost::multi_index::detail::index_base::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 147 · function

```
final_node_type * boost::multi_index::detail::index_base::insert_(const value_type & v,index_node_type *,final_node_type * & x,lvalue_tag)
```

AST · строки 147–151

```
150 Возвращает insert_(v,x,lvalue_tag())
```

<a id="sym-1698660"></a>

## boost::multi_index::detail::index_base::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 153 · function

```
final_node_type * boost::multi_index::detail::index_base::insert_(const value_type & v,index_node_type *,final_node_type * & x,rvalue_tag)
```

AST · строки 153–157

```
156 Возвращает insert_(v,x,rvalue_tag())
```

<a id="sym-1698661"></a>

## boost::multi_index::detail::index_base::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 159 · function

```
final_node_type * boost::multi_index::detail::index_base::insert_(const value_type &,index_node_type *,final_node_type * & x,emplaced_tag)
```

AST · строки 159–163

```
162 Возвращает x
```

<a id="sym-1698662"></a>

## boost::multi_index::detail::index_base::extract_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 166 · function

```
void boost::multi_index::detail::index_base::extract_(index_node_type *,Dst)
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-1698663"></a>

## boost::multi_index::detail::index_base::clear_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 168 · function

```
void boost::multi_index::detail::index_base::clear_()
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1698664"></a>

## boost::multi_index::detail::index_base::swap_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 171 · function

```
void boost::multi_index::detail::index_base::swap_(index_base<Value,IndexSpecifierList,Allocator> &,BoolConstant)
```

AST · строки 171–174

```
174 Пустое тело функции.
```

<a id="sym-1698665"></a>

## boost::multi_index::detail::index_base::swap_elements_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 176 · function

```
void boost::multi_index::detail::index_base::swap_elements_(index_base<Value,IndexSpecifierList,Allocator> &)
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1698666"></a>

## boost::multi_index::detail::index_base::replace_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 178 · function

```
bool boost::multi_index::detail::index_base::replace_(const value_type & v,index_node_type * x,lvalue_tag)
```

AST · строки 178–182

```
180 Записывает в x->value() значение v
181 Возвращает true
```

<a id="sym-1698667"></a>

## boost::multi_index::detail::index_base::replace_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 184 · function

```
bool boost::multi_index::detail::index_base::replace_(const value_type & v,index_node_type * x,rvalue_tag)
```

AST · строки 184–188

```
186 Записывает в x->value() значение boost::move(const_cast<value_type&>(v))
187 Возвращает true
```

<a id="sym-1698668"></a>

## boost::multi_index::detail::index_base::modify_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 190 · function

```
bool boost::multi_index::detail::index_base::modify_(index_node_type *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 190–190

```
190 Возвращает true
```

<a id="sym-1698669"></a>

## boost::multi_index::detail::index_base::modify_rollback_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 192 · function

```
bool boost::multi_index::detail::index_base::modify_rollback_(index_node_type *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 192–192

```
192 Возвращает true
```

<a id="sym-1698670"></a>

## boost::multi_index::detail::index_base::check_rollback_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 194 · function

```
bool boost::multi_index::detail::index_base::check_rollback_(index_node_type *) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 194–194

```
194 Возвращает true
```

<a id="sym-1698671"></a>

## boost::multi_index::detail::index_base::save_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 200 · function

```
void boost::multi_index::detail::index_base::save_(Archive &,const unsigned int,const index_saver_type &) const
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1698672"></a>

## boost::multi_index::detail::index_base::load_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 203 · function

```
void boost::multi_index::detail::index_base::load_(Archive &,const unsigned int,const index_loader_type &)
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-1698673"></a>

## boost::multi_index::detail::index_base::invariant_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 209 · function

```
bool boost::multi_index::detail::index_base::invariant_() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 209–209

```
209 Возвращает true
```

<a id="sym-1698674"></a>

## boost::multi_index::detail::index_base::final

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 214 · function

```
final_type & boost::multi_index::detail::index_base::final()
```

Границы Ctags · строки 214–214

```
214 Возвращает *static_cast<final_type*>(this)
```

<a id="sym-1698675"></a>

## boost::multi_index::detail::index_base::final

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 215 · function

```
const final_type & boost::multi_index::detail::index_base::final() const
```

Границы Ctags · строки 215–215

```
215 Возвращает *static_cast<const final_type*>(this)
```

<a id="sym-1698676"></a>

## boost::multi_index::detail::index_base::final

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 218 · function

```
Index::final_type & boost::multi_index::detail::index_base::final(Index & x)
```

Границы Ctags · строки 218–219

```
219 Возвращает static_cast<typename Index::final_type&>(x)
```

<a id="sym-1698677"></a>

## boost::multi_index::detail::index_base::final_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 221 · function

```
final_node_type * boost::multi_index::detail::index_base::final_header() const
```

AST · строки 221–221

```
221 Возвращает final().header()
```

<a id="sym-1698678"></a>

## boost::multi_index::detail::index_base::final_empty_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 223 · function

```
bool boost::multi_index::detail::index_base::final_empty_() const
```

AST · строки 223–223

```
223 Возвращает final().empty_()
```

<a id="sym-1698679"></a>

## boost::multi_index::detail::index_base::final_size_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 224 · function

```
size_type boost::multi_index::detail::index_base::final_size_() const
```

AST · строки 224–224

```
224 Возвращает final().size_()
```

<a id="sym-1698680"></a>

## boost::multi_index::detail::index_base::final_max_size_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 225 · function

```
size_type boost::multi_index::detail::index_base::final_max_size_() const
```

AST · строки 225–225

```
225 Возвращает final().max_size_()
```

<a id="sym-1698681"></a>

## boost::multi_index::detail::index_base::final_insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 227 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::index_base::final_insert_(const value_type & x)
```

AST · строки 227–228

```
228 Возвращает final().insert_(x)
```

<a id="sym-1698682"></a>

## boost::multi_index::detail::index_base::final_insert_rv_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 229 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::index_base::final_insert_rv_(const value_type & x)
```

AST · строки 229–230

```
230 Возвращает final().insert_rv_(x)
```

<a id="sym-1698683"></a>

## boost::multi_index::detail::index_base::final_insert_ref_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 232 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::index_base::final_insert_ref_(const T & t)
```

AST · строки 232–233

```
233 Возвращает final().insert_ref_(t)
```

<a id="sym-1698684"></a>

## boost::multi_index::detail::index_base::final_insert_ref_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 235 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::index_base::final_insert_ref_(T & t)
```

AST · строки 235–236

```
236 Возвращает final().insert_ref_(t)
```

<a id="sym-1698685"></a>

## boost::multi_index::detail::index_base::final_insert_nh_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 237 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::index_base::final_insert_nh_(final_node_handle_type & nh)
```

AST · строки 237–238

```
238 Возвращает final().insert_nh_(nh)
```

<a id="sym-1698686"></a>

## boost::multi_index::detail::index_base::final_transfer_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 241 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::index_base::final_transfer_(Index & x,final_node_type * n)
```

AST · строки 241–242

```
242 Возвращает final().transfer_(x,n)
```

<a id="sym-1698687"></a>

## boost::multi_index::detail::index_base::final_emplace_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 245 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::index_base::final_emplace_(BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST · строки 245–249

```
248 Возвращает final().emplace_(BOOST_MULTI_INDEX_FORWARD_PARAM_PACK)
```

<a id="sym-1698688"></a>

## boost::multi_index::detail::index_base::final_insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 251 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::index_base::final_insert_(const value_type & x,final_node_type * position)
```

AST · строки 251–253

```
253 Возвращает final().insert_(x,position)
```

<a id="sym-1698689"></a>

## boost::multi_index::detail::index_base::final_insert_rv_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 254 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::index_base::final_insert_rv_(const value_type & x,final_node_type * position)
```

AST · строки 254–256

```
256 Возвращает final().insert_rv_(x,position)
```

<a id="sym-1698690"></a>

## boost::multi_index::detail::index_base::final_insert_ref_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 258 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::index_base::final_insert_ref_(const T & t,final_node_type * position)
```

AST · строки 258–260

```
260 Возвращает final().insert_ref_(t,position)
```

<a id="sym-1698691"></a>

## boost::multi_index::detail::index_base::final_insert_ref_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 262 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::index_base::final_insert_ref_(T & t,final_node_type * position)
```

AST · строки 262–264

```
264 Возвращает final().insert_ref_(t,position)
```

<a id="sym-1698692"></a>

## boost::multi_index::detail::index_base::final_insert_nh_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 265 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::index_base::final_insert_nh_(final_node_handle_type & nh,final_node_type * position)
```

AST · строки 265–267

```
267 Возвращает final().insert_nh_(nh,position)
```

<a id="sym-1698693"></a>

## boost::multi_index::detail::index_base::final_emplace_hint_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 270 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::index_base::final_emplace_hint_(final_node_type * position,BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST · строки 270–275

```
273 Возвращает final().emplace_hint_( position,BOOST_MULTI_INDEX_FORWARD_PARAM_PACK)
```

<a id="sym-1698694"></a>

## boost::multi_index::detail::index_base::final_extract_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 277 · function

```
final_node_handle_type boost::multi_index::detail::index_base::final_extract_(final_node_type * x)
```

AST · строки 277–280

```
279 Возвращает final().extract_(x)
```

<a id="sym-1698695"></a>

## boost::multi_index::detail::index_base::final_extract_for_transfer_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 283 · function

```
void boost::multi_index::detail::index_base::final_extract_for_transfer_(final_node_type * x,Dst dst)
```

AST · строки 283–286

```
285 Вызывает final().extract_for_transfer_(x,dst)
```

<a id="sym-1698696"></a>

## boost::multi_index::detail::index_base::final_erase_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 288 · function

```
void boost::multi_index::detail::index_base::final_erase_(final_node_type * x)
```

AST · строки 288–288

```
288 Вызывает final().erase_(x)
```

<a id="sym-1698697"></a>

## boost::multi_index::detail::index_base::final_delete_node_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 290 · function

```
void boost::multi_index::detail::index_base::final_delete_node_(final_node_type * x)
```

AST · строки 290–290

```
290 Вызывает final().delete_node_(x)
```

<a id="sym-1698698"></a>

## boost::multi_index::detail::index_base::final_delete_all_nodes_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 291 · function

```
void boost::multi_index::detail::index_base::final_delete_all_nodes_()
```

AST · строки 291–291

```
291 Вызывает final().delete_all_nodes_()
```

<a id="sym-1698699"></a>

## boost::multi_index::detail::index_base::final_clear_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 292 · function

```
void boost::multi_index::detail::index_base::final_clear_()
```

AST · строки 292–292

```
292 Вызывает final().clear_()
```

<a id="sym-1698700"></a>

## boost::multi_index::detail::index_base::final_transfer_range_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 295 · function

```
void boost::multi_index::detail::index_base::final_transfer_range_(Index & x,BOOST_DEDUCED_TYPENAME Index::iterator first,BOOST_DEDUCED_TYPENAME Index::iterator last)
```

AST · строки 295–299

```
299 Вызывает final().transfer_range_(x,first,last)
```

<a id="sym-1698701"></a>

## boost::multi_index::detail::index_base::final_swap_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 301 · function

```
void boost::multi_index::detail::index_base::final_swap_(final_type & x)
```

AST · строки 301–301

```
301 Вызывает final().swap_(x)
```

<a id="sym-1698702"></a>

## boost::multi_index::detail::index_base::final_replace_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 303 · function

```
bool boost::multi_index::detail::index_base::final_replace_(const value_type & k,final_node_type * x)
```

AST · строки 303–305

```
305 Возвращает final().replace_(k,x)
```

<a id="sym-1698703"></a>

## boost::multi_index::detail::index_base::final_replace_rv_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 306 · function

```
bool boost::multi_index::detail::index_base::final_replace_rv_(const value_type & k,final_node_type * x)
```

AST · строки 306–308

```
308 Возвращает final().replace_rv_(k,x)
```

<a id="sym-1698704"></a>

## boost::multi_index::detail::index_base::final_modify_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 311 · function

```
bool boost::multi_index::detail::index_base::final_modify_(Modifier & mod,final_node_type * x)
```

AST · строки 311–312

```
312 Возвращает final().modify_(mod,x)
```

<a id="sym-1698705"></a>

## boost::multi_index::detail::index_base::final_modify_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 315 · function

```
bool boost::multi_index::detail::index_base::final_modify_(Modifier & mod,Rollback & back,final_node_type * x)
```

AST · строки 315–316

```
316 Возвращает final().modify_(mod,back,x)
```

<a id="sym-1698706"></a>

## boost::multi_index::detail::index_base::final_check_invariant_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_base.hpp, строка 319 · function

```
void boost::multi_index::detail::index_base::final_check_invariant_() const
```

AST · строки 319–319

```
319 Вызывает final().check_invariant_()
```

<a id="sym-1698707"></a>

## boost::multi_index::detail::index_loader::index_loader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_loader.hpp, строка 43 · function

```
boost::multi_index::detail::index_loader::index_loader(const Allocator & al,std::size_t size)
```

AST · строки 43–46

```
43 Инициализирует — : spc(al,size),size_(size),n(0),sorted(false)
45 Пустое тело функции.
```

<a id="sym-1698708"></a>

## boost::multi_index::detail::index_loader::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_loader.hpp, строка 49 · function

```
void boost::multi_index::detail::index_loader::add(Node * node,Archive & ar,const unsigned int)
```

AST · строки 49–53

```
51 Операция — ar>>core::make_nvp("position",*node)
52 Записывает в entries()[n++] значение node
```

<a id="sym-1698709"></a>

## boost::multi_index::detail::index_loader::add_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_loader.hpp, строка 56 · function

```
void boost::multi_index::detail::index_loader::add_track(Node * node,Archive & ar,const unsigned int)
```

AST · строки 56–59

```
58 Операция — ar>>core::make_nvp("position",*node)
```

<a id="sym-1698710"></a>

## boost::multi_index::detail::index_loader::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_loader.hpp, строка 68 · function

```
void boost::multi_index::detail::index_loader::load(Rearranger r,Archive & ar,const unsigned int) const
```

AST · строки 68–93

```
70 Объявляет — FinalNode* prev=unchecked_load_node(ar);
71 Если (!prev)
71   Завершает вызов без значения
73 Если (!sorted)
74   Вызывает std::sort(entries(),entries()+size_)
75   Записывает в sorted значение true
78 Вызывает check_node(prev)
80 Цикл — for(;;)
81   Цикл — for(;;)
82     Объявляет — FinalNode* node=load_node(ar);
83     Если (!node)
83       Выходит из ближайшего цикла или switch — break;
85     Если (node==prev)
85       Записывает в prev значение 0
86     Вызывает r(prev,node)
88     Записывает в prev значение node
90   Записывает в prev значение load_node(ar)
91   Если (!prev)
91     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1698711"></a>

## boost::multi_index::detail::index_loader::entries

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_loader.hpp, строка 96 · function

```
Node ** boost::multi_index::detail::index_loader::entries() const
```

AST · строки 96–96

```
96 Возвращает raw_ptr<Node**>(spc.data())
```

<a id="sym-1698712"></a>

## boost::multi_index::detail::index_loader::unchecked_load_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_loader.hpp, строка 103 · function

```
FinalNode * boost::multi_index::detail::index_loader::unchecked_load_node(Archive & ar) const
```

AST · строки 103–108

```
105 Объявляет — Node* node=0;
106 Операция — ar>>core::make_nvp("pointer",node)
107 Возвращает static_cast<FinalNode*>(node)
```

<a id="sym-1698713"></a>

## boost::multi_index::detail::index_loader::load_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_loader.hpp, строка 111 · function

```
FinalNode * boost::multi_index::detail::index_loader::load_node(Archive & ar) const
```

AST · строки 111–117

```
113 Объявляет — Node* node=0;
114 Операция — ar>>core::make_nvp("pointer",node)
115 Вызывает check_node(node)
116 Возвращает static_cast<FinalNode*>(node)
```

<a id="sym-1698714"></a>

## boost::multi_index::detail::index_loader::check_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_loader.hpp, строка 119 · function

```
void boost::multi_index::detail::index_loader::check_node(Node * node) const
```

AST · строки 119–124

```
121 Если (node!=0&&!std::binary_search(entries(),entries()+size_,node))
122   Вызывает throw_exception(bad_archive_exception())
```

<a id="sym-1698715"></a>

## boost::multi_index::detail::index_matcher::entry::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 70 · function

```
boost::multi_index::detail::index_matcher::entry::entry(void * node_,std::size_t pos_=0)
```

AST · строки 70–70

```
70 Инициализирует — :node(node_),pos(pos_)
70 Пустое тело функции.
```

<a id="sym-1698716"></a>

## boost::multi_index::detail::index_matcher::entry::less_by_node::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 81 · function

```
bool boost::multi_index::detail::index_matcher::entry::less_by_node::operator ()(const entry & x,const entry & y) const
```

AST · строки 81–85

```
84 Возвращает std::less<void*>()(x.node,y.node)
```

<a id="sym-1698717"></a>

## boost::multi_index::detail::index_matcher::entry::less_by_pile_top::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 95 · function

```
bool boost::multi_index::detail::index_matcher::entry::less_by_pile_top::operator ()(const entry & x,const entry & y) const
```

Результат определяет оператор < для левого операнда x.pile_top и правого операнда y.pile_top.

AST · строки 95–99

```
98 Возвращает x.pile_top<y.pile_top
```

<a id="sym-1698718"></a>

## boost::multi_index::detail::index_matcher::algorithm_base::algorithm_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 109 · function

```
boost::multi_index::detail::index_matcher::algorithm_base::algorithm_base(const Allocator & al,std::size_t size)
```

AST · строки 109–112

```
109 Инициализирует — : spc(al,size),size_(size),n_(0),sorted(false)
111 Пустое тело функции.
```

<a id="sym-1698719"></a>

## boost::multi_index::detail::index_matcher::algorithm_base::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 114 · function

```
void boost::multi_index::detail::index_matcher::algorithm_base::add(void * node)
```

AST · строки 114–118

```
116 Записывает в entries()[n_] значение entry(node,n_)
117 Операция — ++n_
```

<a id="sym-1698720"></a>

## boost::multi_index::detail::index_matcher::algorithm_base::begin_algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 120 · function

```
void boost::multi_index::detail::index_matcher::algorithm_base::begin_algorithm() const
```

AST · строки 120–127

```
122 Если (!sorted)
123   Вызывает std::sort(entries(),entries()+size_,entry::less_by_node())
124   Записывает в sorted значение true
126 Записывает в num_piles значение 0
```

<a id="sym-1698721"></a>

## boost::multi_index::detail::index_matcher::algorithm_base::add_node_to_algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 129 · function

```
void boost::multi_index::detail::index_matcher::algorithm_base::add_node_to_algorithm(void * node) const
```

AST · строки 129–157

```
131 Объявляет — entry* ent= std::lower_bound( entries(),entries()+size_, entry(node),entry::less_by_node());
135 Записывает в ent->ordered значение false
136 Объявляет — std::size_t n=ent->pos;
138 Объявляет — entry dummy(0);
139 Записывает в dummy.pile_top значение n
141 Объявляет — entry* pile_ent= /* find the first available pile */ std::lower_bound( /* to stack the entry */ entries(),entries()+num_piles, dummy,entry::less_by_pile_top());
146 Записывает в pile_ent->pile_top значение n
147 Записывает в pile_ent->pile_top_entry значение ent
150 Если (pile_ent>&entries()[0])
151   Записывает в ent->previous значение (pile_ent-1)->pile_top_entry
154 Если (pile_ent==&entries()[num_piles])
155   Операция — ++num_piles
```

<a id="sym-1698722"></a>

## boost::multi_index::detail::index_matcher::algorithm_base::finish_algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 159 · function

```
void boost::multi_index::detail::index_matcher::algorithm_base::finish_algorithm() const
```

AST · строки 159–173

```
161 Если (num_piles>0)
167   Объявляет — entry* ent=entries()[num_piles-1].pile_top_entry;
168   Цикл — for(std::size_t n=num_piles;n--;)
169     Записывает в ent->ordered значение true
170     Записывает в ent значение ent->previous
```

<a id="sym-1698723"></a>

## boost::multi_index::detail::index_matcher::algorithm_base::is_ordered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 175 · function

```
bool boost::multi_index::detail::index_matcher::algorithm_base::is_ordered(void * node) const
```

AST · строки 175–180

```
177 Возвращает std::lower_bound( entries(),entries()+size_, entry(node),entry::less_by_node())->ordered
```

<a id="sym-1698724"></a>

## boost::multi_index::detail::index_matcher::algorithm_base::entries

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 183 · function

```
entry * boost::multi_index::detail::index_matcher::algorithm_base::entries() const
```

AST · строки 183–183

```
183 Возвращает raw_ptr<entry*>(spc.data())
```

<a id="sym-1698725"></a>

## boost::multi_index::detail::index_matcher::algorithm::algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 204 · function

```
boost::multi_index::detail::index_matcher::algorithm::algorithm(const Allocator & al,std::size_t size)
```

AST · строки 204–204

```
204 Инициализирует — :super(al,size)
204 Пустое тело функции.
```

<a id="sym-1698726"></a>

## boost::multi_index::detail::index_matcher::algorithm::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 206 · function

```
void boost::multi_index::detail::index_matcher::algorithm::add(Node * node)
```

Передаёт управление super::add с аргументами node. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает super::add(node)
```

<a id="sym-1698727"></a>

## boost::multi_index::detail::index_matcher::algorithm::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 212 · function

```
void boost::multi_index::detail::index_matcher::algorithm::execute(IndexIterator first,IndexIterator last) const
```

AST · строки 212–221

```
214 Вызывает super::begin_algorithm()
216 Цикл — for(IndexIterator it=first;it!=last;++it)
217   Вызывает add_node_to_algorithm(get_node(it))
220 Вызывает super::finish_algorithm()
```

<a id="sym-1698728"></a>

## boost::multi_index::detail::index_matcher::algorithm::is_ordered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 223 · function

```
bool boost::multi_index::detail::index_matcher::algorithm::is_ordered(Node * node) const
```

Возвращает результат super::is_ordered с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает super::is_ordered(node)
```

<a id="sym-1698729"></a>

## boost::multi_index::detail::index_matcher::algorithm::add_node_to_algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 229 · function

```
void boost::multi_index::detail::index_matcher::algorithm::add_node_to_algorithm(Node * node) const
```

Передаёт управление super::add_node_to_algorithm с аргументами node. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает super::add_node_to_algorithm(node)
```

<a id="sym-1698730"></a>

## boost::multi_index::detail::index_matcher::algorithm::get_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_matcher.hpp, строка 235 · function

```
Node * boost::multi_index::detail::index_matcher::algorithm::get_node(IndexIterator it)
```

AST · строки 235–238

```
237 Возвращает static_cast<Node*>(it.get_node())
```

<a id="sym-1698731"></a>

## boost::multi_index::detail::index_node_base::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_node_base.hpp, строка 54 · function

```
value_type & boost::multi_index::detail::index_node_base::value()
```

Границы Ctags · строки 54–57

```
56 Возвращает *reinterpret_cast<value_type*>(&this->space)
```

<a id="sym-1698732"></a>

## boost::multi_index::detail::index_node_base::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_node_base.hpp, строка 59 · function

```
const value_type & boost::multi_index::detail::index_node_base::value() const
```

Границы Ctags · строки 59–62

```
61 Возвращает *reinterpret_cast<const value_type*>(&this->space)
```

<a id="sym-1698733"></a>

## boost::multi_index::detail::index_node_base::from_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_node_base.hpp, строка 66 · function

```
index_node_base * boost::multi_index::detail::index_node_base::from_value(const value_type * p)
```

AST · строки 66–71

```
68 Возвращает static_cast<index_node_base *>( reinterpret_cast<pod_value_holder<Value>*>( /* std 9.2.17 */ const_cast<value_type*>(p)))
```

<a id="sym-1698734"></a>

## boost::multi_index::detail::index_node_base::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_node_base.hpp, строка 83 · function

```
void boost::multi_index::detail::index_node_base::serialize(Archive &,const unsigned int)
```

AST · строки 83–85

```
84 Пустое тело функции.
```

<a id="sym-1698735"></a>

## boost::multi_index::detail::node_from_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_node_base.hpp, строка 90 · function

```
Node * boost::multi_index::detail::node_from_value(const Value * p)
```

AST · строки 90–95

```
92 Операция — typedef typename Node::allocator_type allocator_type;
93 Возвращает static_cast<Node*>( index_node_base<Value,allocator_type>::from_value(p))
```

<a id="sym-1698736"></a>

## boost::serialization::load_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_node_base.hpp, строка 116 · function

```
void boost::serialization::load_construct_data(Archive &,boost::multi_index::detail::index_node_base<Value,Allocator> *,const unsigned int)
```

AST · строки 116–121

```
120 Вызывает throw_exception(boost::multi_index::detail::bad_archive_exception())
```

<a id="sym-1698737"></a>

## boost::multi_index::detail::index_saver::index_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_saver.hpp, строка 41 · function

```
boost::multi_index::detail::index_saver::index_saver(const Allocator & al,std::size_t size)
```

AST · строки 41–41

```
41 Инициализирует — :alg(al,size)
41 Пустое тело функции.
```

<a id="sym-1698738"></a>

## boost::multi_index::detail::index_saver::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_saver.hpp, строка 44 · function

```
void boost::multi_index::detail::index_saver::add(Node * node,Archive & ar,const unsigned int)
```

AST · строки 44–48

```
46 Операция — ar<<core::make_nvp("position",*node)
47 Вызывает alg.add(node)
```

<a id="sym-1698739"></a>

## boost::multi_index::detail::index_saver::add_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_saver.hpp, строка 51 · function

```
void boost::multi_index::detail::index_saver::add_track(Node * node,Archive & ar,const unsigned int)
```

AST · строки 51–54

```
53 Операция — ar<<core::make_nvp("position",*node)
```

<a id="sym-1698740"></a>

## boost::multi_index::detail::index_saver::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_saver.hpp, строка 57 · function

```
void boost::multi_index::detail::index_saver::save(IndexIterator first,IndexIterator last,Archive & ar,const unsigned int) const
```

AST · строки 57–109

```
63 Вызывает alg.execute(first,last)
95 Объявляет — std::size_t last_saved=3;
96 Цикл — for(IndexIterator it=first,prev=first;it!=last;prev=it++,++last_saved)
97   Если (!alg.is_ordered(get_node(it)))
98     Если (last_saved>1)
98       Вызывает save_node(get_node(prev),ar)
99     Вызывает save_node(get_node(it),ar)
100     Записывает в last_saved значение 0
102   Иначе
102     Если (last_saved==2)
102       Вызывает save_node(null_node(),ar)
104 Если (last_saved<=2)
104   Вызывает save_node(null_node(),ar)
108 Вызывает save_node(null_node(),ar)
```

<a id="sym-1698741"></a>

## boost::multi_index::detail::index_saver::get_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_saver.hpp, строка 113 · function

```
Node * boost::multi_index::detail::index_saver::get_node(IndexIterator it)
```

Возвращает результат it.get_node без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает it.get_node()
```

<a id="sym-1698742"></a>

## boost::multi_index::detail::index_saver::null_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_saver.hpp, строка 118 · function

```
Node * boost::multi_index::detail::index_saver::null_node()
```

AST · строки 118–118

```
118 Возвращает 0
```

<a id="sym-1698743"></a>

## boost::multi_index::detail::index_saver::save_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/index_saver.hpp, строка 121 · function

```
void boost::multi_index::detail::index_saver::save_node(Node * node,Archive & ar)
```

AST · строки 121–124

```
123 Операция — ar<<core::make_nvp("pointer",node)
```

<a id="sym-1698744"></a>

## boost::multi_index::detail::invalidate_iterators::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/invalidate_iterators.hpp, строка 34 · function

```
invalidate_iterators & boost::multi_index::detail::invalidate_iterators::get()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 34–34

```
34 Возвращает *this
```

<a id="sym-1698745"></a>

## boost::multi_index::detail::invalidate_iterators::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/invalidate_iterators.hpp, строка 35 · function

```
invalidate_iterators & boost::multi_index::detail::invalidate_iterators::next()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 35–35

```
35 Возвращает *this
```

<a id="sym-1698746"></a>

## boost::multi_index::detail::is_index_list::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/is_index_list.hpp, строка 29 · prototype

```
boost::multi_index::detail::is_index_list::BOOST_STATIC_CONSTANT(bool,mpl_sequence=mpl::is_sequence<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1698747"></a>

## boost::multi_index::detail::is_index_list::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/is_index_list.hpp, строка 30 · prototype

```
boost::multi_index::detail::is_index_list::BOOST_STATIC_CONSTANT(bool,non_empty=!mpl::empty<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1698748"></a>

## boost::multi_index::detail::is_index_list::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/is_index_list.hpp, строка 31 · prototype

```
boost::multi_index::detail::is_index_list::BOOST_STATIC_CONSTANT(bool,value=mpl_sequence && non_empty)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1698749"></a>

## boost::multi_index::detail::is_transparent_class_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/is_transparent.hpp, строка 69 · prototype

```
not_is_transparent_result_type boost::multi_index::detail::is_transparent_class_helper::operator ()(const T &,const Q &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1698750"></a>

## boost::multi_index::detail::iter_adaptor_access::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 42 · function

```
Class::reference boost::multi_index::detail::iter_adaptor_access::dereference(const Class & x)
```

Возвращает результат x.dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает x.dereference()
```

<a id="sym-1698751"></a>

## boost::multi_index::detail::iter_adaptor_access::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 48 · function

```
bool boost::multi_index::detail::iter_adaptor_access::equal(const Class & x,const Class & y)
```

Возвращает результат x.equal с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает x.equal(y)
```

<a id="sym-1698752"></a>

## boost::multi_index::detail::iter_adaptor_access::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 54 · function

```
void boost::multi_index::detail::iter_adaptor_access::increment(Class & x)
```

Передаёт управление x.increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает x.increment()
```

<a id="sym-1698753"></a>

## boost::multi_index::detail::iter_adaptor_access::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 60 · function

```
void boost::multi_index::detail::iter_adaptor_access::decrement(Class & x)
```

Передаёт управление x.decrement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает x.decrement()
```

<a id="sym-1698754"></a>

## boost::multi_index::detail::iter_adaptor_access::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 66 · function

```
void boost::multi_index::detail::iter_adaptor_access::advance(Class & x,typename Class::difference_type n)
```

Передаёт управление x.advance с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает x.advance(n)
```

<a id="sym-1698755"></a>

## boost::multi_index::detail::iter_adaptor_access::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 72 · function

```
Class::difference_type boost::multi_index::detail::iter_adaptor_access::distance_to(const Class & x,const Class & y)
```

Возвращает результат x.distance_to с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–76

```
75 Возвращает x.distance_to(y)
```

<a id="sym-1698756"></a>

## boost::multi_index::detail::forward_iter_adaptor_base::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 94 · function

```
reference boost::multi_index::detail::forward_iter_adaptor_base::operator *() const
```

AST · строки 94–97

```
96 Возвращает iter_adaptor_access::dereference(final())
```

<a id="sym-1698757"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 99 · function

```
bool boost::multi_index::detail::operator ==(const Derived & x,const Derived & y)
```

Возвращает результат iter_adaptor_access::equal с аргументами x,y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает iter_adaptor_access::equal(x,y)
```

<a id="sym-1698758"></a>

## boost::multi_index::detail::forward_iter_adaptor_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 104 · function

```
Derived & boost::multi_index::detail::forward_iter_adaptor_base::operator ++()
```

Границы Ctags · строки 104–108

```
106 Вызывает iter_adaptor_access::increment(final())
107 Возвращает final()
```

<a id="sym-1698759"></a>

## boost::multi_index::detail::forward_iter_adaptor_base::final

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 111 · function

```
Derived & boost::multi_index::detail::forward_iter_adaptor_base::final()
```

Границы Ctags · строки 111–111

```
111 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1698760"></a>

## boost::multi_index::detail::forward_iter_adaptor_base::final

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 112 · function

```
const Derived & boost::multi_index::detail::forward_iter_adaptor_base::final() const
```

Границы Ctags · строки 112–112

```
112 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1698761"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 116 · function

```
bool boost::multi_index::detail::operator ==(const forward_iter_adaptor_base<Derived,Base> & x,const forward_iter_adaptor_base<Derived,Base> & y)
```

AST · строки 116–122

```
120 Возвращает iter_adaptor_access::equal( static_cast<const Derived&>(x),static_cast<const Derived&>(y))
```

<a id="sym-1698762"></a>

## boost::multi_index::detail::bidirectional_iter_adaptor_base::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 146 · function

```
reference boost::multi_index::detail::bidirectional_iter_adaptor_base::operator *() const
```

AST · строки 146–149

```
148 Возвращает iter_adaptor_access::dereference(final())
```

<a id="sym-1698763"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 151 · function

```
bool boost::multi_index::detail::operator ==(const Derived & x,const Derived & y)
```

Возвращает результат iter_adaptor_access::equal с аргументами x,y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает iter_adaptor_access::equal(x,y)
```

<a id="sym-1698764"></a>

## boost::multi_index::detail::bidirectional_iter_adaptor_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 156 · function

```
Derived & boost::multi_index::detail::bidirectional_iter_adaptor_base::operator ++()
```

Границы Ctags · строки 156–160

```
158 Вызывает iter_adaptor_access::increment(final())
159 Возвращает final()
```

<a id="sym-1698765"></a>

## boost::multi_index::detail::bidirectional_iter_adaptor_base::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 162 · function

```
Derived & boost::multi_index::detail::bidirectional_iter_adaptor_base::operator --()
```

Границы Ctags · строки 162–166

```
164 Вызывает iter_adaptor_access::decrement(final())
165 Возвращает final()
```

<a id="sym-1698766"></a>

## boost::multi_index::detail::bidirectional_iter_adaptor_base::final

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 169 · function

```
Derived & boost::multi_index::detail::bidirectional_iter_adaptor_base::final()
```

Границы Ctags · строки 169–169

```
169 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1698767"></a>

## boost::multi_index::detail::bidirectional_iter_adaptor_base::final

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 170 · function

```
const Derived & boost::multi_index::detail::bidirectional_iter_adaptor_base::final() const
```

Границы Ctags · строки 170–170

```
170 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1698768"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 174 · function

```
bool boost::multi_index::detail::operator ==(const bidirectional_iter_adaptor_base<Derived,Base> & x,const bidirectional_iter_adaptor_base<Derived,Base> & y)
```

AST · строки 174–180

```
178 Возвращает iter_adaptor_access::equal( static_cast<const Derived&>(x),static_cast<const Derived&>(y))
```

<a id="sym-1698769"></a>

## boost::multi_index::detail::random_access_iter_adaptor_base::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 205 · function

```
reference boost::multi_index::detail::random_access_iter_adaptor_base::operator *() const
```

AST · строки 205–208

```
207 Возвращает iter_adaptor_access::dereference(final())
```

<a id="sym-1698770"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 210 · function

```
bool boost::multi_index::detail::operator ==(const Derived & x,const Derived & y)
```

Возвращает результат iter_adaptor_access::equal с аргументами x,y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает iter_adaptor_access::equal(x,y)
```

<a id="sym-1698771"></a>

## boost::multi_index::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 215 · function

```
bool boost::multi_index::detail::operator <(const Derived & x,const Derived & y)
```

AST · строки 215–218

```
217 Возвращает iter_adaptor_access::distance_to(x,y)>0
```

<a id="sym-1698772"></a>

## boost::multi_index::detail::random_access_iter_adaptor_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 220 · function

```
Derived & boost::multi_index::detail::random_access_iter_adaptor_base::operator ++()
```

Границы Ctags · строки 220–224

```
222 Вызывает iter_adaptor_access::increment(final())
223 Возвращает final()
```

<a id="sym-1698773"></a>

## boost::multi_index::detail::random_access_iter_adaptor_base::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 226 · function

```
Derived & boost::multi_index::detail::random_access_iter_adaptor_base::operator --()
```

Границы Ctags · строки 226–230

```
228 Вызывает iter_adaptor_access::decrement(final())
229 Возвращает final()
```

<a id="sym-1698774"></a>

## boost::multi_index::detail::random_access_iter_adaptor_base::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 232 · function

```
Derived & boost::multi_index::detail::random_access_iter_adaptor_base::operator +=(difference_type n)
```

Границы Ctags · строки 232–236

```
234 Вызывает iter_adaptor_access::advance(final(),n)
235 Возвращает final()
```

<a id="sym-1698775"></a>

## boost::multi_index::detail::random_access_iter_adaptor_base::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 238 · function

```
Derived & boost::multi_index::detail::random_access_iter_adaptor_base::operator -=(difference_type n)
```

Границы Ctags · строки 238–242

```
240 Вызывает iter_adaptor_access::advance(final(),-n)
241 Возвращает final()
```

<a id="sym-1698776"></a>

## boost::multi_index::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 244 · function

```
difference_type boost::multi_index::detail::operator -(const Derived & x,const Derived & y)
```

Возвращает результат iter_adaptor_access::distance_to с аргументами y,x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает iter_adaptor_access::distance_to(y,x)
```

<a id="sym-1698777"></a>

## boost::multi_index::detail::random_access_iter_adaptor_base::final

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 250 · function

```
Derived & boost::multi_index::detail::random_access_iter_adaptor_base::final()
```

Границы Ctags · строки 250–250

```
250 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1698778"></a>

## boost::multi_index::detail::random_access_iter_adaptor_base::final

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 251 · function

```
const Derived & boost::multi_index::detail::random_access_iter_adaptor_base::final() const
```

Границы Ctags · строки 251–251

```
251 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1698779"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 255 · function

```
bool boost::multi_index::detail::operator ==(const random_access_iter_adaptor_base<Derived,Base> & x,const random_access_iter_adaptor_base<Derived,Base> & y)
```

AST · строки 255–261

```
259 Возвращает iter_adaptor_access::equal( static_cast<const Derived&>(x),static_cast<const Derived&>(y))
```

<a id="sym-1698780"></a>

## boost::multi_index::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 264 · function

```
bool boost::multi_index::detail::operator <(const random_access_iter_adaptor_base<Derived,Base> & x,const random_access_iter_adaptor_base<Derived,Base> & y)
```

AST · строки 264–270

```
268 Возвращает iter_adaptor_access::distance_to( static_cast<const Derived&>(x),static_cast<const Derived&>(y))>0
```

<a id="sym-1698781"></a>

## boost::multi_index::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 274 · function

```
random_access_iter_adaptor_base<Derived,Base>::difference_type boost::multi_index::detail::operator -(const random_access_iter_adaptor_base<Derived,Base> & x,const random_access_iter_adaptor_base<Derived,Base> & y)
```

AST · строки 274–280

```
278 Возвращает iter_adaptor_access::distance_to( static_cast<const Derived&>(y),static_cast<const Derived&>(x))
```

<a id="sym-1698782"></a>

## boost::multi_index::detail::iter_adaptor::iter_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 305 · function

```
boost::multi_index::detail::iter_adaptor::iter_adaptor()
```

AST · строки 305–305

```
305 Пустое тело функции.
```

<a id="sym-1698783"></a>

## boost::multi_index::detail::iter_adaptor::iter_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 306 · function

```
boost::multi_index::detail::iter_adaptor::iter_adaptor(const Base & b_)
```

AST · строки 306–306

```
306 Инициализирует — :b(b_)
306 Пустое тело функции.
```

<a id="sym-1698784"></a>

## boost::multi_index::detail::iter_adaptor::base_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 308 · function

```
const Base & boost::multi_index::detail::iter_adaptor::base_reference() const
```

Границы Ctags · строки 308–308

```
308 Возвращает b
```

<a id="sym-1698785"></a>

## boost::multi_index::detail::iter_adaptor::base_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/iter_adaptor.hpp, строка 309 · function

```
Base & boost::multi_index::detail::iter_adaptor::base_reference()
```

Границы Ctags · строки 309–309

```
309 Возвращает b
```

<a id="sym-1698786"></a>

## boost::multi_index::detail::modify_key_adaptor::modify_key_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/modify_key_adaptor.hpp, строка 31 · function

```
boost::multi_index::detail::modify_key_adaptor::modify_key_adaptor(Fun f_,KeyFromValue kfv_)
```

AST · строки 31–31

```
31 Инициализирует — :f(f_),kfv(kfv_)
31 Пустое тело функции.
```

<a id="sym-1698787"></a>

## boost::multi_index::detail::modify_key_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/modify_key_adaptor.hpp, строка 33 · function

```
void boost::multi_index::detail::modify_key_adaptor::operator ()(Value & x)
```

AST · строки 33–36

```
35 Вызывает f(kfv(x))
```

<a id="sym-1698788"></a>

## boost::multi_index::detail::no_duplicate_tags::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/no_duplicate_tags.hpp, строка 59 · prototype

```
boost::multi_index::detail::no_duplicate_tags::BOOST_STATIC_CONSTANT(bool,value=!(mpl::has_key<aux,duplicate_tag_mark>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1698789"></a>

## boost::multi_index::detail::no_duplicate_tags_in_index_list::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/no_duplicate_tags.hpp, строка 87 · prototype

```
boost::multi_index::detail::no_duplicate_tags_in_index_list::BOOST_STATIC_CONSTANT(bool,value=!(mpl::has_key<aux,duplicate_tag_mark>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1698790"></a>

## boost::multi_index::detail::node_handle::node_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 56 · function

```
boost::multi_index::detail::node_handle::node_handle()
```

Границы Ctags · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1698791"></a>

## boost::multi_index::detail::node_handle::node_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 58 · function

```
boost::multi_index::detail::node_handle::node_handle(BOOST_RV_REF (node_handle)x)
```

Границы Ctags · строки 58–65

```
60 Если (!x.empty())
61   Вызывает move_construct_allocator(boost::move(x))
62   Вызывает x.destroy_allocator()
63   Записывает в x.node значение 0
```

<a id="sym-1698792"></a>

## boost::multi_index::detail::node_handle::~node_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 67 · function

```
boost::multi_index::detail::node_handle::~node_handle()
```

AST · строки 67–73

```
69 Если (!empty())
70   Вызывает delete_node()
71   Вызывает destroy_allocator()
```

<a id="sym-1698793"></a>

## boost::multi_index::detail::node_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 75 · function

```
node_handle & boost::multi_index::detail::node_handle::operator =(BOOST_RV_REF (node_handle)x)
```

Границы Ctags · строки 75–99

```
77 Если (this!=&x)
78   Если (!empty())
79     Вызывает delete_node()
80     Если (!x.empty())
81       Вложенное определение — BOOST_MULTI_INDEX_IF_CONSTEXPR(
85       Вызывает x.destroy_allocator()
87     Иначе
88       Вызывает destroy_allocator()
91   Иначе
91     Если (!x.empty())
92       Вызывает move_construct_allocator(boost::move(x))
93       Вызывает x.destroy_allocator()
95   Записывает в node значение x.node
96   Записывает в x.node значение 0
98 Возвращает *this
```

<a id="sym-1698794"></a>

## boost::multi_index::detail::node_handle::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 101 · function

```
value_type & boost::multi_index::detail::node_handle::value() const
```

Возвращает результат node->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–101

```
101 Возвращает node->value()
```

<a id="sym-1698795"></a>

## boost::multi_index::detail::node_handle::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 102 · function

```
allocator_type boost::multi_index::detail::node_handle::get_allocator() const
```

AST · строки 102–102

```
102 Возвращает *allocator_ptr()
```

<a id="sym-1698796"></a>

## boost::multi_index::detail::node_handle::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 107 · function

```
boost::multi_index::detail::node_handle::operator bool() const
```

Границы Ctags · строки 107–107

```
107 Возвращает (node!=0)
```

<a id="sym-1698797"></a>

## boost::multi_index::detail::node_handle::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 114 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::multi_index::detail::node_handle::empty() const
```

Границы Ctags · строки 114–114

```
114 Возвращает (node==0)
```

<a id="sym-1698798"></a>

## boost::multi_index::detail::node_handle::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 116 · function

```
void boost::multi_index::detail::node_handle::swap(node_handle & x)
```

Границы Ctags · строки 116–139

```
121 Если (!empty())
122   Если (!x.empty())
123     Вложенное определение — BOOST_MULTI_INDEX_IF_CONSTEXPR(
129   Иначе
130     Вызывает x.move_construct_allocator(boost::move(*this))
131     Вызывает destroy_allocator()
134 Иначе
134   Если (!x.empty())
135     Вызывает move_construct_allocator(boost::move(x))
136     Вызывает x.destroy_allocator()
138 Вызывает std::swap(node,x.node)
```

<a id="sym-1698799"></a>

## boost::multi_index::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 141 · function

```
void boost::multi_index::detail::swap(node_handle & x,node_handle & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 141–145

```
144 Вызывает x.swap(y)
```

<a id="sym-1698800"></a>

## boost::multi_index::detail::node_handle::node_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 153 · function

```
boost::multi_index::detail::node_handle::node_handle(Node * node_,const allocator_type & al)
```

AST · строки 153–156

```
153 Инициализирует — :node(node_)
155 Операция — ::new (static_cast<void*>(allocator_ptr())) allocator_type(al)
```

<a id="sym-1698801"></a>

## boost::multi_index::detail::node_handle::release_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 158 · function

```
void boost::multi_index::detail::node_handle::release_node()
```

AST · строки 158–164

```
160 Если (!empty())
161   Записывает в node значение 0
162   Вызывает destroy_allocator()
```

<a id="sym-1698802"></a>

## boost::multi_index::detail::node_handle::allocator_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 168 · function

```
const allocator_type * boost::multi_index::detail::node_handle::allocator_ptr() const
```

AST · строки 168–171

```
170 Возвращает reinterpret_cast<const allocator_type*>(&space)
```

<a id="sym-1698803"></a>

## boost::multi_index::detail::node_handle::allocator_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 173 · function

```
allocator_type * boost::multi_index::detail::node_handle::allocator_ptr()
```

AST · строки 173–176

```
175 Возвращает reinterpret_cast<allocator_type*>(&space)
```

<a id="sym-1698804"></a>

## boost::multi_index::detail::node_handle::move_construct_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 180 · function

```
void boost::multi_index::detail::node_handle::move_construct_allocator(BOOST_RV_REF (node_handle)x)
```

AST · строки 180–184

```
182 Операция — ::new (static_cast<void*>(allocator_ptr())) allocator_type(boost::move(*x.allocator_ptr()))
```

<a id="sym-1698805"></a>

## boost::multi_index::detail::node_handle::move_assign_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 186 · function

```
void boost::multi_index::detail::node_handle::move_assign_allocator(BOOST_RV_REF (node_handle)x)
```

AST · строки 186–189

```
188 Записывает в *allocator_ptr() значение boost::move(*x.allocator_ptr())
```

<a id="sym-1698806"></a>

## boost::multi_index::detail::node_handle::destroy_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 191 · function

```
void boost::multi_index::detail::node_handle::destroy_allocator()
```

AST · строки 191–191

```
191 Вызывает allocator_ptr()->~allocator_type()
```

<a id="sym-1698807"></a>

## boost::multi_index::detail::node_handle::delete_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 193 · function

```
void boost::multi_index::detail::node_handle::delete_node()
```

AST · строки 193–204

```
195 Операция — typedef typename rebind_alloc_for< allocator_type,Node >::type node_allocator;
198 Операция — typedef detail::allocator_traits<node_allocator> node_alloc_traits;
199 Операция — typedef typename node_alloc_traits::pointer node_pointer;
201 Вызывает alloc_traits::destroy(*allocator_ptr(),boost::addressof(node->value()))
202 Объявляет — node_allocator nal(*allocator_ptr());
203 Вызывает node_alloc_traits::deallocate(nal,static_cast<node_pointer>(node),1)
```

<a id="sym-1698808"></a>

## boost::multi_index::detail::insert_return_type::insert_return_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 222 · function

```
boost::multi_index::detail::insert_return_type::insert_return_type(Iterator position_,bool inserted_,BOOST_RV_REF (NodeHandle)node_)
```

AST · строки 222–224

```
223 Инициализирует — : position(position_),inserted(inserted_),node(boost::move(node_))
224 Пустое тело функции.
```

<a id="sym-1698809"></a>

## boost::multi_index::detail::insert_return_type::insert_return_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 225 · function

```
boost::multi_index::detail::insert_return_type::insert_return_type(BOOST_RV_REF (insert_return_type)x)
```

Границы Ctags · строки 225–226

```
226 Пустое тело функции.
```

<a id="sym-1698810"></a>

## boost::multi_index::detail::insert_return_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_handle.hpp, строка 228 · function

```
insert_return_type & boost::multi_index::detail::insert_return_type::operator =(BOOST_RV_REF (insert_return_type)x)
```

Границы Ctags · строки 228–234

```
230 Записывает в position значение x.position
231 Записывает в inserted значение x.inserted
232 Записывает в node значение boost::move(x.node)
233 Возвращает *this
```

<a id="sym-1698811"></a>

## boost::multi_index::detail::multi_index_node_type::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/node_type.hpp, строка 51 · prototype

```
boost::multi_index::detail::multi_index_node_type::BOOST_STATIC_ASSERT(detail::is_index_list<IndexSpecifierList>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1698812"></a>

## boost::multi_index::detail::ordered_index_args::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_args.hpp, строка 72 · prototype

```
boost::multi_index::detail::ordered_index_args::BOOST_STATIC_ASSERT(is_tag<tag_list_type>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1698813"></a>

## boost::multi_index::detail::ordered_index_impl::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 248 · function

```
allocator_type boost::multi_index::detail::ordered_index_impl::get_allocator() const
```

AST · строки 248–251

```
250 Возвращает this->final().get_allocator()
```

<a id="sym-1698814"></a>

## boost::multi_index::detail::ordered_index_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 256 · function

```
iterator boost::multi_index::detail::ordered_index_impl::begin()
```

Границы Ctags · строки 256–256

```
256 Возвращает make_iterator(leftmost())
```

<a id="sym-1698815"></a>

## boost::multi_index::detail::ordered_index_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 258 · function

```
const_iterator boost::multi_index::detail::ordered_index_impl::begin() const
```

AST · строки 258–258

```
258 Возвращает make_iterator(leftmost())
```

<a id="sym-1698816"></a>

## boost::multi_index::detail::ordered_index_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 260 · function

```
iterator boost::multi_index::detail::ordered_index_impl::end()
```

Границы Ctags · строки 260–260

```
260 Возвращает make_iterator(header())
```

<a id="sym-1698817"></a>

## boost::multi_index::detail::ordered_index_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 262 · function

```
const_iterator boost::multi_index::detail::ordered_index_impl::end() const
```

AST · строки 262–262

```
262 Возвращает make_iterator(header())
```

<a id="sym-1698818"></a>

## boost::multi_index::detail::ordered_index_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 264 · function

```
reverse_iterator boost::multi_index::detail::ordered_index_impl::rbegin()
```

Границы Ctags · строки 264–264

```
264 Возвращает boost::make_reverse_iterator(end())
```

<a id="sym-1698819"></a>

## boost::multi_index::detail::ordered_index_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 266 · function

```
const_reverse_iterator boost::multi_index::detail::ordered_index_impl::rbegin() const
```

AST · строки 266–266

```
266 Возвращает boost::make_reverse_iterator(end())
```

<a id="sym-1698820"></a>

## boost::multi_index::detail::ordered_index_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 268 · function

```
reverse_iterator boost::multi_index::detail::ordered_index_impl::rend()
```

Границы Ctags · строки 268–268

```
268 Возвращает boost::make_reverse_iterator(begin())
```

<a id="sym-1698821"></a>

## boost::multi_index::detail::ordered_index_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 270 · function

```
const_reverse_iterator boost::multi_index::detail::ordered_index_impl::rend() const
```

AST · строки 270–270

```
270 Возвращает boost::make_reverse_iterator(begin())
```

<a id="sym-1698822"></a>

## boost::multi_index::detail::ordered_index_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 272 · function

```
const_iterator boost::multi_index::detail::ordered_index_impl::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает begin()
```

<a id="sym-1698823"></a>

## boost::multi_index::detail::ordered_index_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 274 · function

```
const_iterator boost::multi_index::detail::ordered_index_impl::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает end()
```

<a id="sym-1698824"></a>

## boost::multi_index::detail::ordered_index_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 276 · function

```
const_reverse_iterator boost::multi_index::detail::ordered_index_impl::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает rbegin()
```

<a id="sym-1698825"></a>

## boost::multi_index::detail::ordered_index_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 278 · function

```
const_reverse_iterator boost::multi_index::detail::ordered_index_impl::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает rend()
```

<a id="sym-1698826"></a>

## boost::multi_index::detail::ordered_index_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 280 · function

```
iterator boost::multi_index::detail::ordered_index_impl::iterator_to(const value_type & x)
```

AST · строки 280–284

```
282 Возвращает make_iterator( node_from_value<index_node_type>(boost::addressof(x)))
```

<a id="sym-1698827"></a>

## boost::multi_index::detail::ordered_index_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 286 · function

```
const_iterator boost::multi_index::detail::ordered_index_impl::iterator_to(const value_type & x) const
```

AST · строки 286–290

```
288 Возвращает make_iterator( node_from_value<index_node_type>(boost::addressof(x)))
```

<a id="sym-1698828"></a>

## boost::multi_index::detail::ordered_index_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 294 · function

```
bool boost::multi_index::detail::ordered_index_impl::empty() const
```

Возвращает результат this->final_empty_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 294–294

```
294 Возвращает this->final_empty_()
```

<a id="sym-1698829"></a>

## boost::multi_index::detail::ordered_index_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 295 · function

```
size_type boost::multi_index::detail::ordered_index_impl::size() const
```

Возвращает результат this->final_size_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 295–295

```
295 Возвращает this->final_size_()
```

<a id="sym-1698830"></a>

## boost::multi_index::detail::ordered_index_impl::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 296 · function

```
size_type boost::multi_index::detail::ordered_index_impl::max_size() const
```

Возвращает результат this->final_max_size_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–296

```
296 Возвращает this->final_max_size_()
```

<a id="sym-1698831"></a>

## boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 300 · function

```
boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL(pair_return_type,emplace,emplace_impl)
```

Границы Ctags · строки 300–311

```
308 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
309 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_(x);
310 Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1698832"></a>

## boost::multi_index::detail::ordered_index_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 313 · function

```
std::pair<iterator,bool> boost::multi_index::detail::ordered_index_impl::insert(BOOST_RV_REF (value_type)x)
```

AST · строки 313–318

```
315 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
316 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_rv_(x);
317 Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1698833"></a>

## boost::multi_index::detail::ordered_index_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 320 · function

```
iterator boost::multi_index::detail::ordered_index_impl::insert(iterator position,const value_type & x)
```

AST · строки 320–328

```
322 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
323 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
324 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
325 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_( x,static_cast<final_node_type*>(position.get_node()));
327 Возвращает make_iterator(p.first)
```

<a id="sym-1698834"></a>

## boost::multi_index::detail::ordered_index_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 330 · function

```
iterator boost::multi_index::detail::ordered_index_impl::insert(iterator position,BOOST_RV_REF (value_type)x)
```

AST · строки 330–338

```
332 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
333 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
334 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
335 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_rv_( x,static_cast<final_node_type*>(position.get_node()));
337 Возвращает make_iterator(p.first)
```

<a id="sym-1698835"></a>

## boost::multi_index::detail::ordered_index_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 341 · function

```
void boost::multi_index::detail::ordered_index_impl::insert(InputIterator first,InputIterator last)
```

AST · строки 341–345

```
343 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
344 Цикл — for(;first!=last;++first)
344   Вызывает this->final_insert_ref_(*first)
```

<a id="sym-1698836"></a>

## boost::multi_index::detail::ordered_index_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 348 · function

```
void boost::multi_index::detail::ordered_index_impl::insert(std::initializer_list<value_type> list)
```

AST · строки 348–351

```
350 Вызывает insert(list.begin(),list.end())
```

<a id="sym-1698837"></a>

## boost::multi_index::detail::ordered_index_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 354 · function

```
insert_return_type boost::multi_index::detail::ordered_index_impl::insert(BOOST_RV_REF (node_type)nh)
```

AST · строки 354–360

```
356 Если (nh)
356   Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,nh)
357 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
358 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_nh_(nh);
359 Возвращает insert_return_type(make_iterator(p.first),p.second,boost::move(nh))
```

<a id="sym-1698838"></a>

## boost::multi_index::detail::ordered_index_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 362 · function

```
iterator boost::multi_index::detail::ordered_index_impl::insert(const_iterator position,BOOST_RV_REF (node_type)nh)
```

AST · строки 362–371

```
364 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
365 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
366 Если (nh)
366   Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,nh)
367 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
368 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_nh_( nh,static_cast<final_node_type*>(position.get_node()));
370 Возвращает make_iterator(p.first)
```

<a id="sym-1698839"></a>

## boost::multi_index::detail::ordered_index_impl::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 373 · function

```
node_type boost::multi_index::detail::ordered_index_impl::extract(const_iterator position)
```

AST · строки 373–381

```
375 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
376 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
377 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
378 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
379 Возвращает this->final_extract_( static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1698840"></a>

## boost::multi_index::detail::ordered_index_impl::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 383 · function

```
node_type boost::multi_index::detail::ordered_index_impl::extract(key_param_type x)
```

AST · строки 383–388

```
385 Объявляет — iterator position=lower_bound(x);
386 Если (position==end()||comp_(x,key(*position)))
386   Возвращает node_type()
387 Иначе
387   Возвращает extract(position)
```

<a id="sym-1698841"></a>

## boost::multi_index::detail::ordered_index_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 390 · function

```
iterator boost::multi_index::detail::ordered_index_impl::erase(iterator position)
```

AST · строки 390–398

```
392 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
393 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
394 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
395 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
396 Вызывает this->final_erase_(static_cast<final_node_type*>(position++.get_node()))
397 Возвращает position
```

<a id="sym-1698842"></a>

## boost::multi_index::detail::ordered_index_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 400 · function

```
size_type boost::multi_index::detail::ordered_index_impl::erase(key_param_type x)
```

AST · строки 400–410

```
402 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
403 Объявляет — std::pair<iterator,iterator> p=equal_range(x);
404 Объявляет — size_type s=0;
405 Цикл с условием — while(p.first!=p.second)
406   Записывает в p.first значение erase(p.first)
407   Операция — ++s
409 Возвращает s
```

<a id="sym-1698843"></a>

## boost::multi_index::detail::ordered_index_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 412 · function

```
iterator boost::multi_index::detail::ordered_index_impl::erase(iterator first,iterator last)
```

AST · строки 412–424

```
414 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(first)
415 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(last)
416 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(first,*this)
417 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(last,*this)
418 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_RANGE(first,last)
419 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
420 Цикл с условием — while(first!=last)
421   Записывает в first значение erase(first)
423 Возвращает first
```

<a id="sym-1698844"></a>

## boost::multi_index::detail::ordered_index_impl::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 426 · function

```
bool boost::multi_index::detail::ordered_index_impl::replace(iterator position,const value_type & x)
```

AST · строки 426–434

```
428 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
429 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
430 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
431 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
432 Возвращает this->final_replace_( x,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1698845"></a>

## boost::multi_index::detail::ordered_index_impl::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 436 · function

```
bool boost::multi_index::detail::ordered_index_impl::replace(iterator position,BOOST_RV_REF (value_type)x)
```

AST · строки 436–444

```
438 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
439 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
440 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
441 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
442 Возвращает this->final_replace_rv_( x,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1698846"></a>

## boost::multi_index::detail::ordered_index_impl::modify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 447 · function

```
bool boost::multi_index::detail::ordered_index_impl::modify(iterator position,Modifier mod)
```

AST · строки 447–465

```
449 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
450 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
451 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
452 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
454 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
460   Вызывает position.detach()
463 Возвращает this->final_modify_( mod,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1698847"></a>

## boost::multi_index::detail::ordered_index_impl::modify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 468 · function

```
bool boost::multi_index::detail::ordered_index_impl::modify(iterator position,Modifier mod,Rollback back_)
```

AST · строки 468–486

```
470 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
471 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
472 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
473 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
475 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
481   Вызывает position.detach()
484 Возвращает this->final_modify_( mod,back_,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1698848"></a>

## boost::multi_index::detail::ordered_index_impl::modify_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 489 · function

```
bool boost::multi_index::detail::ordered_index_impl::modify_key(iterator position,Modifier mod)
```

AST · строки 489–497

```
491 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
492 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
493 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
494 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
495 Возвращает modify( position,modify_key_adaptor<Modifier,value_type,KeyFromValue>(mod,key))
```

<a id="sym-1698849"></a>

## boost::multi_index::detail::ordered_index_impl::modify_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 500 · function

```
bool boost::multi_index::detail::ordered_index_impl::modify_key(iterator position,Modifier mod,Rollback back_)
```

AST · строки 500–510

```
502 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
503 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
504 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
505 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
506 Возвращает modify( position, modify_key_adaptor<Modifier,value_type,KeyFromValue>(mod,key), modify_key_adaptor<Rollback,value_type,KeyFromValue>(back_,key))
```

<a id="sym-1698850"></a>

## boost::multi_index::detail::ordered_index_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 512 · function

```
void boost::multi_index::detail::ordered_index_impl::swap(ordered_index<KeyFromValue,Compare,SuperMeta,TagList,Category,AugmentPolicy> & x)
```

AST · строки 512–519

```
516 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
517 Вызывает BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT_OF(x)
518 Вызывает this->final_swap_(x.final())
```

<a id="sym-1698851"></a>

## boost::multi_index::detail::ordered_index_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 521 · function

```
void boost::multi_index::detail::ordered_index_impl::clear()
```

Границы Ctags · строки 521–525

```
523 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
524 Вызывает this->final_clear_()
```

<a id="sym-1698852"></a>

## boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 528 · function

```
boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(ordered_index_impl,Index,void)
```

Границы Ctags · строки 528–532

```
531 Вызывает merge(x,x.begin(),x.end())
```

<a id="sym-1698853"></a>

## boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 535 · function

```
boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(ordered_index_impl,Index,void)
```

Границы Ctags · строки 535–536

```
536 Вызывает merge(static_cast<Index&>(x))
```

<a id="sym-1698854"></a>

## boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 539 · function

```
boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(ordered_index_impl,Index,pair_return_type)
```

Границы Ctags · строки 539–557

```
543 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(i)
544 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(i)
545 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(i,x)
546 Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,x)
547 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
548 Если (x.end().get_node()==this->header())
549   Возвращает std::pair<iterator,bool>( make_iterator(static_cast<final_node_type*>(i.get_node())),true)
552 Иначе
553   Объявляет — std::pair<final_node_type*,bool> p=this->final_transfer_( x,static_cast<final_node_type*>(i.get_node()));
555   Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1698855"></a>

## boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 560 · function

```
boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(ordered_index_impl,Index,pair_return_type)
```

Границы Ctags · строки 560–565

```
564 Возвращает merge(static_cast<Index&>(x),i)
```

<a id="sym-1698856"></a>

## boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 568 · function

```
boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(ordered_index_impl,Index,void)
```

Границы Ctags · строки 568–584

```
574 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(first)
575 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(last)
576 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(first,x)
577 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(last,x)
578 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_RANGE(first,last)
579 Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,x)
580 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
581 Если (x.end().get_node()!=this->header())
582   Вызывает this->final_transfer_range_(x,first,last)
```

<a id="sym-1698857"></a>

## boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 587 · function

```
boost::multi_index::detail::ordered_index_impl::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(ordered_index_impl,Index,void)
```

Границы Ctags · строки 587–594

```
593 Вызывает merge(static_cast<Index&>(x),first,last)
```

<a id="sym-1698858"></a>

## boost::multi_index::detail::ordered_index_impl::key_extractor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 598 · function

```
key_from_value boost::multi_index::detail::ordered_index_impl::key_extractor() const
```

AST · строки 598–598

```
598 Возвращает key
```

<a id="sym-1698859"></a>

## boost::multi_index::detail::ordered_index_impl::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 599 · function

```
key_compare boost::multi_index::detail::ordered_index_impl::key_comp() const
```

AST · строки 599–599

```
599 Возвращает comp_
```

<a id="sym-1698860"></a>

## boost::multi_index::detail::ordered_index_impl::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 600 · function

```
value_compare boost::multi_index::detail::ordered_index_impl::value_comp() const
```

Возвращает результат value_compare с аргументами key,comp_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–600

```
600 Возвращает value_compare(key,comp_)
```

<a id="sym-1698861"></a>

## boost::multi_index::detail::ordered_index_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 609 · function

```
iterator boost::multi_index::detail::ordered_index_impl::find(const CompatibleKey & x) const
```

AST · строки 609–612

```
611 Возвращает make_iterator(ordered_index_find(root(),header(),key,x,comp_))
```

<a id="sym-1698862"></a>

## boost::multi_index::detail::ordered_index_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 615 · function

```
iterator boost::multi_index::detail::ordered_index_impl::find(const CompatibleKey & x,const CompatibleCompare & comp) const
```

AST · строки 615–619

```
618 Возвращает make_iterator(ordered_index_find(root(),header(),key,x,comp))
```

<a id="sym-1698863"></a>

## boost::multi_index::detail::ordered_index_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 622 · function

```
size_type boost::multi_index::detail::ordered_index_impl::count(const CompatibleKey & x) const
```

Возвращает результат count с аргументами x,comp_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–625

```
624 Возвращает count(x,comp_)
```

<a id="sym-1698864"></a>

## boost::multi_index::detail::ordered_index_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 628 · function

```
size_type boost::multi_index::detail::ordered_index_impl::count(const CompatibleKey & x,const CompatibleCompare & comp) const
```

AST · строки 628–633

```
630 Объявляет — std::pair<iterator,iterator> p=equal_range(x,comp);
631 Объявляет — size_type n=static_cast<size_type>(std::distance(p.first,p.second));
632 Возвращает n
```

<a id="sym-1698865"></a>

## boost::multi_index::detail::ordered_index_impl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 636 · function

```
bool boost::multi_index::detail::ordered_index_impl::contains(const CompatibleKey & x) const
```

Возвращает результат contains с аргументами x,comp_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–639

```
638 Возвращает contains(x,comp_)
```

<a id="sym-1698866"></a>

## boost::multi_index::detail::ordered_index_impl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 642 · function

```
bool boost::multi_index::detail::ordered_index_impl::contains(const CompatibleKey & x,const CompatibleCompare & comp) const
```

AST · строки 642–646

```
645 Возвращает find(x,comp)!=end()
```

<a id="sym-1698867"></a>

## boost::multi_index::detail::ordered_index_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 649 · function

```
iterator boost::multi_index::detail::ordered_index_impl::lower_bound(const CompatibleKey & x) const
```

AST · строки 649–653

```
651 Возвращает make_iterator( ordered_index_lower_bound(root(),header(),key,x,comp_))
```

<a id="sym-1698868"></a>

## boost::multi_index::detail::ordered_index_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 656 · function

```
iterator boost::multi_index::detail::ordered_index_impl::lower_bound(const CompatibleKey & x,const CompatibleCompare & comp) const
```

AST · строки 656–661

```
659 Возвращает make_iterator( ordered_index_lower_bound(root(),header(),key,x,comp))
```

<a id="sym-1698869"></a>

## boost::multi_index::detail::ordered_index_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 664 · function

```
iterator boost::multi_index::detail::ordered_index_impl::upper_bound(const CompatibleKey & x) const
```

AST · строки 664–668

```
666 Возвращает make_iterator( ordered_index_upper_bound(root(),header(),key,x,comp_))
```

<a id="sym-1698870"></a>

## boost::multi_index::detail::ordered_index_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 671 · function

```
iterator boost::multi_index::detail::ordered_index_impl::upper_bound(const CompatibleKey & x,const CompatibleCompare & comp) const
```

AST · строки 671–676

```
674 Возвращает make_iterator( ordered_index_upper_bound(root(),header(),key,x,comp))
```

<a id="sym-1698871"></a>

## boost::multi_index::detail::ordered_index_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 679 · function

```
std::pair<iterator,iterator> boost::multi_index::detail::ordered_index_impl::equal_range(const CompatibleKey & x) const
```

AST · строки 679–686

```
682 Объявляет — std::pair<index_node_type*,index_node_type*> p= ordered_index_equal_range(root(),header(),key,x,comp_);
684 Возвращает std::pair<iterator,iterator>( make_iterator(p.first),make_iterator(p.second))
```

<a id="sym-1698872"></a>

## boost::multi_index::detail::ordered_index_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 689 · function

```
std::pair<iterator,iterator> boost::multi_index::detail::ordered_index_impl::equal_range(const CompatibleKey & x,const CompatibleCompare & comp) const
```

AST · строки 689–696

```
692 Объявляет — std::pair<index_node_type*,index_node_type*> p= ordered_index_equal_range(root(),header(),key,x,comp);
694 Возвращает std::pair<iterator,iterator>( make_iterator(p.first),make_iterator(p.second))
```

<a id="sym-1698873"></a>

## boost::multi_index::detail::ordered_index_impl::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 702 · function

```
std::pair<iterator,iterator> boost::multi_index::detail::ordered_index_impl::range(LowerBounder lower,UpperBounder upper) const
```

AST с фрагментами · строки 702–719

```
704 Операция — typedef typename mpl::if_< is_same<LowerBounder,unbounded_type>, BOOST_DEDUCED_TYPENAME mpl::if_< is_same<UpperBounder,unbounded_type>, both_unbounded_tag, lower_unbounded_tag >::type, BOOST_DEDUCED_TYPENAME mpl::if_< is_same<UpperBounder,unbounded_type>, upper_unbounded_tag, none_unbounded_tag >::type >::type dispatch;
718 Возвращает range(lower,upper,dispatch())
```

<a id="sym-1698874"></a>

## boost::multi_index::detail::ordered_index_impl::empty_initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 732 · prototype

```
boost::multi_index::detail::ordered_index_impl::empty_initialize()
```

Вхождение вызова · строки 732–732

```
732 В теле другой функции вызывается empty_initialize(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1698875"></a>

## boost::multi_index::detail::ordered_index_impl::ordered_index_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 735 · function

```
boost::multi_index::detail::ordered_index_impl::ordered_index_impl(const ordered_index_impl<KeyFromValue,Compare,SuperMeta,TagList,Category,AugmentPolicy> & x)
```

Границы Ctags · строки 735–750

```
746 Пустое тело функции.
```

<a id="sym-1698876"></a>

## boost::multi_index::detail::ordered_index_impl::ordered_index_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 752 · function

```
boost::multi_index::detail::ordered_index_impl::ordered_index_impl(const ordered_index_impl<KeyFromValue,Compare,SuperMeta,TagList,Category,AugmentPolicy> & x,do_not_copy_elements_tag)
```

AST · строки 752–766

```
755 Инициализирует — : super(x,do_not_copy_elements_tag()), key(x.key), comp_(x.comp_) #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE) ,safe(*this)
765 Вызывает empty_initialize()
```

<a id="sym-1698877"></a>

## boost::multi_index::detail::ordered_index_impl::~ordered_index_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 768 · function

```
boost::multi_index::detail::ordered_index_impl::~ordered_index_impl()
```

AST · строки 768–771

```
769 Пустое тело функции.
```

<a id="sym-1698878"></a>

## boost::multi_index::detail::ordered_index_impl::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 774 · function

```
iterator boost::multi_index::detail::ordered_index_impl::make_iterator(index_node_type * node)
```

Возвращает результат iterator с аргументами node,&safe. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–775

```
775 Возвращает iterator(node,&safe)
```

<a id="sym-1698879"></a>

## boost::multi_index::detail::ordered_index_impl::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 776 · function

```
const_iterator boost::multi_index::detail::ordered_index_impl::make_iterator(index_node_type * node) const
```

AST · строки 776–777

```
777 Возвращает const_iterator(node,const_cast<safe_container*>(&safe))
```

<a id="sym-1698880"></a>

## boost::multi_index::detail::ordered_index_impl::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 779 · function

```
iterator boost::multi_index::detail::ordered_index_impl::make_iterator(index_node_type * node)
```

Возвращает результат iterator с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–779

```
779 Возвращает iterator(node)
```

<a id="sym-1698881"></a>

## boost::multi_index::detail::ordered_index_impl::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 780 · function

```
const_iterator boost::multi_index::detail::ordered_index_impl::make_iterator(index_node_type * node) const
```

Возвращает результат const_iterator с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–781

```
781 Возвращает const_iterator(node)
```

<a id="sym-1698882"></a>

## boost::multi_index::detail::ordered_index_impl::copy_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 784 · function

```
void boost::multi_index::detail::ordered_index_impl::copy_(const ordered_index_impl<KeyFromValue,Compare,SuperMeta,TagList,Category,AugmentPolicy> & x,const copy_map_type & map)
```

AST · строки 784–840

```
789 Если (!x.root())
790   Вызывает empty_initialize()
792 Иначе
793   Записывает в header()->color() значение x.header()->color()
794   Вызывает AugmentPolicy::copy(x.header()->impl(),header()->impl())
796   Объявляет — index_node_type* root_cpy=map.find( static_cast<final_node_type*>(x.root()));
798   Записывает в header()->parent() значение root_cpy->impl()
800   Объявляет — index_node_type* leftmost_cpy=map.find( static_cast<final_node_type*>(x.leftmost()));
802   Записывает в header()->left() значение leftmost_cpy->impl()
804   Объявляет — index_node_type* rightmost_cpy=map.find( static_cast<final_node_type*>(x.rightmost()));
806   Записывает в header()->right() значение rightmost_cpy->impl()
808   Операция — typedef typename copy_map_type::const_iterator copy_map_iterator;
809   Цикл — for(copy_map_iterator it=map.begin(),it_end=map.end();it!=it_end;++it)
810     Объявляет — index_node_type* org=it->first;
811     Объявляет — index_node_type* cpy=it->second;
813     Записывает в cpy->color() значение org->color()
814     Вызывает AugmentPolicy::copy(org->impl(),cpy->impl())
816     Объявляет — node_impl_pointer parent_org=org->parent();
817     Если (parent_org==node_impl_pointer(0))
817       Записывает в cpy->parent() значение node_impl_pointer(0)
818     Иначе
819       Объявляет — index_node_type* parent_cpy=map.find( static_cast<final_node_type*>( index_node_type::from_impl(parent_org)));
822       Записывает в cpy->parent() значение parent_cpy->impl()
823       Если (parent_org->left()==org->impl())
824         Записывает в parent_cpy->left() значение cpy->impl()
826       Иначе
826         Если (parent_org->right()==org->impl())
828           Записывает в parent_cpy->right() значение cpy->impl()
832     Если (org->left()==node_impl_pointer(0))
833       Записывает в cpy->left() значение node_impl_pointer(0)
834     Если (org->right()==node_impl_pointer(0))
835       Записывает в cpy->right() значение node_impl_pointer(0)
839 Вызывает super::copy_(x,map)
```

<a id="sym-1698883"></a>

## boost::multi_index::detail::ordered_index_impl::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 843 · function

```
final_node_type * boost::multi_index::detail::ordered_index_impl::insert_(value_param_type v,final_node_type * & x,Variant variant)
```

AST · строки 843–859

```
846 Объявляет — link_info inf;
847 Если (!link_point(key(v),inf,Category()))
848   Возвращает static_cast<final_node_type*>( index_node_type::from_impl(inf.pos))
852 Объявляет — final_node_type* res=super::insert_(v,x,variant);
853 Если (res==x)
854   Вызывает node_impl_type::link( static_cast<index_node_type*>(x)->impl(), inf.side,inf.pos,header()->impl())
858 Возвращает res
```

<a id="sym-1698884"></a>

## boost::multi_index::detail::ordered_index_impl::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 862 · function

```
final_node_type * boost::multi_index::detail::ordered_index_impl::insert_(value_param_type v,index_node_type * position,final_node_type * & x,Variant variant)
```

AST · строки 862–879

```
866 Объявляет — link_info inf;
867 Если (!hinted_link_point(key(v),position,inf,Category()))
868   Возвращает static_cast<final_node_type*>( index_node_type::from_impl(inf.pos))
872 Объявляет — final_node_type* res=super::insert_(v,position,x,variant);
873 Если (res==x)
874   Вызывает node_impl_type::link( static_cast<index_node_type*>(x)->impl(), inf.side,inf.pos,header()->impl())
878 Возвращает res
```

<a id="sym-1698885"></a>

## boost::multi_index::detail::ordered_index_impl::extract_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 882 · function

```
void boost::multi_index::detail::ordered_index_impl::extract_(index_node_type * x,Dst dst)
```

AST · строки 882–891

```
884 Вызывает node_impl_type::rebalance_for_extract( x->impl(),header()->parent(),header()->left(),header()->right())
886 Вызывает super::extract_(x,dst.next())
888 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
889   Вызывает transfer_iterators(dst.get(),x)
```

<a id="sym-1698886"></a>

## boost::multi_index::detail::ordered_index_impl::delete_all_nodes_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 893 · function

```
void boost::multi_index::detail::ordered_index_impl::delete_all_nodes_()
```

AST · строки 893–896

```
895 Вызывает delete_all_nodes(root())
```

<a id="sym-1698887"></a>

## boost::multi_index::detail::ordered_index_impl::clear_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 898 · function

```
void boost::multi_index::detail::ordered_index_impl::clear_()
```

AST · строки 898–906

```
900 Вызывает super::clear_()
901 Вызывает empty_initialize()
903 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
904   Вызывает safe.detach_dereferenceable_iterators()
```

<a id="sym-1698888"></a>

## boost::multi_index::detail::ordered_index_impl::swap_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 909 · function

```
void boost::multi_index::detail::ordered_index_impl::swap_(ordered_index_impl<KeyFromValue,Compare,SuperMeta,TagList,Category,AugmentPolicy> & x,BoolConstant swap_allocators)
```

AST · строки 909–922

```
914 Вызывает adl_swap(key,x.key)
915 Вызывает adl_swap(comp_,x.comp_)
917 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
918   Вызывает safe.swap(x.safe)
921 Вызывает super::swap_(x,swap_allocators)
```

<a id="sym-1698889"></a>

## boost::multi_index::detail::ordered_index_impl::swap_elements_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 924 · function

```
void boost::multi_index::detail::ordered_index_impl::swap_elements_(ordered_index_impl<KeyFromValue,Compare,SuperMeta,TagList,Category,AugmentPolicy> & x)
```

AST · строки 924–933

```
928 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
929   Вызывает safe.swap(x.safe)
932 Вызывает super::swap_elements_(x)
```

<a id="sym-1698890"></a>

## boost::multi_index::detail::ordered_index_impl::replace_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 936 · function

```
bool boost::multi_index::detail::ordered_index_impl::replace_(value_param_type v,index_node_type * x,Variant variant)
```

AST с фрагментами · строки 936–962

```
938 Если (in_place(v,x,Category()))
939   Возвращает super::replace_(v,x,variant)
942 Объявляет — index_node_type* next=x;
943 Вызывает index_node_type::increment(next)
945 Вызывает node_impl_type::rebalance_for_extract( x->impl(),header()->parent(),header()->left(),header()->right())
948 Фрагмент с неоднозначным синтаксисом — BOOST_TRY{ link_info inf;
950 Если (link_point(key(v),inf,Category())&&super::replace_(v,x,variant))
951   Вызывает node_impl_type::link(x->impl(),inf.side,inf.pos,header()->impl())
952   Возвращает true
954 Вызывает node_impl_type::restore(x->impl(),next->impl(),header()->impl())
955 Возвращает false
```

<a id="sym-1698891"></a>

## boost::multi_index::detail::ordered_index_impl::modify_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 964 · function

```
bool boost::multi_index::detail::ordered_index_impl::modify_(index_node_type * x)
```

AST с фрагментами · строки 964–1026

```
966 Объявляет — bool b;
967 Операция — BOOST_TRY{ b=in_place(x->value(),x,Category())
```

<a id="sym-1698892"></a>

## boost::multi_index::detail::ordered_index_impl::modify_rollback_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1028 · function

```
bool boost::multi_index::detail::ordered_index_impl::modify_rollback_(index_node_type * x)
```

AST с фрагментами · строки 1028–1055

```
1030 Если (in_place(x->value(),x,Category()))
1031   Возвращает super::modify_rollback_(x)
1034 Объявляет — index_node_type* next=x;
1035 Вызывает index_node_type::increment(next)
1037 Вызывает node_impl_type::rebalance_for_extract( x->impl(),header()->parent(),header()->left(),header()->right())
1040 Фрагмент с неоднозначным синтаксисом — BOOST_TRY{ link_info inf;
1042 Если (link_point(key(x->value()),inf,Category())&& super::modify_rollback_(x))
1044   Вызывает node_impl_type::link(x->impl(),inf.side,inf.pos,header()->impl())
1045   Возвращает true
1047 Вызывает node_impl_type::restore(x->impl(),next->impl(),header()->impl())
1048 Возвращает false
```

<a id="sym-1698893"></a>

## boost::multi_index::detail::ordered_index_impl::check_rollback_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1057 · function

```
bool boost::multi_index::detail::ordered_index_impl::check_rollback_(index_node_type * x) const
```

AST · строки 1057–1060

```
1059 Возвращает in_place(x->value(),x,Category())&&super::check_rollback_(x)
```

<a id="sym-1698894"></a>

## boost::multi_index::detail::ordered_index_impl::save_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1066 · function

```
void boost::multi_index::detail::ordered_index_impl::save_(Archive & ar,const unsigned int version,const index_saver_type & sm) const
```

AST · строки 1066–1070

```
1069 Вызывает save_(ar,version,sm,Category())
```

<a id="sym-1698895"></a>

## boost::multi_index::detail::ordered_index_impl::load_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1073 · function

```
void boost::multi_index::detail::ordered_index_impl::load_(Archive & ar,const unsigned int version,const index_loader_type & lm)
```

AST · строки 1073–1076

```
1075 Вызывает load_(ar,version,lm,Category())
```

<a id="sym-1698896"></a>

## boost::multi_index::detail::ordered_index_impl::invariant_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1082 · function

```
bool boost::multi_index::detail::ordered_index_impl::invariant_() const
```

AST · строки 1082–1118

```
1084 Если (size()==0||begin()==end())
1085   Если (size()!=0||begin()!=end()|| header()->left()!=header()->impl()|| header()->right()!=header()->impl())
1087     Возвращает false
1089 Иначе
1090   Если ((size_type)std::distance(begin(),end())!=size())
1090     Возвращает false
1092   Объявляет — std::size_t len=node_impl_type::black_count( leftmost()->impl(),root()->impl());
1094   Цикл — for(const_iterator it=begin(),it_end=end();it!=it_end;++it)
1095     Объявляет — index_node_type* x=it.get_node();
1096     Объявляет — index_node_type* left_x=index_node_type::from_impl(x->left());
1097     Объявляет — index_node_type* right_x=index_node_type::from_impl(x->right());
1099     Если (x->color()==red)
1100       Если ((left_x&&left_x->color()==red)|| (right_x&&right_x->color()==red))
1101         Возвращает false
1103     Если (left_x&&comp_(key(x->value()),key(left_x->value())))
1103       Возвращает false
1104     Если (right_x&&comp_(key(right_x->value()),key(x->value())))
1104       Возвращает false
1105     Если (!left_x&&!right_x&& node_impl_type::black_count(x->impl(),root()->impl())!=len)
1107       Возвращает false
1108     Если (!AugmentPolicy::invariant(x->impl()))
1108       Возвращает false
1111   Если (leftmost()->impl()!=node_impl_type::minimum(root()->impl()))
1112     Возвращает false
1113   Если (rightmost()->impl()!=node_impl_type::maximum(root()->impl()))
1114     Возвращает false
1117 Возвращает super::invariant_()
```

<a id="sym-1698897"></a>

## boost::multi_index::detail::ordered_index_impl::check_invariant_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1126 · function

```
void boost::multi_index::detail::ordered_index_impl::check_invariant_() const
```

Передаёт управление this->final_check_invariant_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1126–1126

```
1126 Вызывает this->final_check_invariant_()
```

<a id="sym-1698898"></a>

## boost::multi_index::detail::ordered_index_impl::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1130 · function

```
index_node_type * boost::multi_index::detail::ordered_index_impl::header() const
```

Возвращает результат this->final_header без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1130–1131

```
1131 Возвращает this->final_header()
```

<a id="sym-1698899"></a>

## boost::multi_index::detail::ordered_index_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1132 · function

```
index_node_type * boost::multi_index::detail::ordered_index_impl::root() const
```

AST · строки 1132–1133

```
1133 Возвращает index_node_type::from_impl(header()->parent())
```

<a id="sym-1698900"></a>

## boost::multi_index::detail::ordered_index_impl::leftmost

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1134 · function

```
index_node_type * boost::multi_index::detail::ordered_index_impl::leftmost() const
```

AST · строки 1134–1135

```
1135 Возвращает index_node_type::from_impl(header()->left())
```

<a id="sym-1698901"></a>

## boost::multi_index::detail::ordered_index_impl::rightmost

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1136 · function

```
index_node_type * boost::multi_index::detail::ordered_index_impl::rightmost() const
```

AST · строки 1136–1137

```
1137 Возвращает index_node_type::from_impl(header()->right())
```

<a id="sym-1698902"></a>

## boost::multi_index::detail::ordered_index_impl::empty_initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1140 · function

```
void boost::multi_index::detail::ordered_index_impl::empty_initialize()
```

AST · строки 1140–1148

```
1142 Записывает в header()->color() значение red
1145 Записывает в header()->parent() значение node_impl_pointer(0)
1146 Записывает в header()->left() значение header()->impl()
1147 Записывает в header()->right() значение header()->impl()
```

<a id="sym-1698903"></a>

## boost::multi_index::detail::ordered_index_impl::link_info::link_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1153 · function

```
boost::multi_index::detail::ordered_index_impl::link_info::link_info()
```

AST · строки 1153–1153

```
1153 Инициализирует — :side(to_left)
1153 Пустое тело функции.
```

<a id="sym-1698904"></a>

## boost::multi_index::detail::ordered_index_impl::link_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1159 · function

```
bool boost::multi_index::detail::ordered_index_impl::link_point(key_param_type k,link_info & inf,ordered_unique_tag)
```

AST · строки 1159–1188

```
1161 Объявляет — index_node_type* y=header();
1162 Объявляет — index_node_type* x=root();
1163 Объявляет — bool c=true;
1164 Цикл с условием — while(x)
1165   Записывает в y значение x
1166   Записывает в c значение comp_(k,key(x->value()))
1167   Записывает в x значение index_node_type::from_impl(c?x->left():x->right())
1169 Объявляет — index_node_type* yy=y;
1170 Если (c)
1171   Если (yy==leftmost())
1172     Записывает в inf.side значение to_left
1173     Записывает в inf.pos значение y->impl()
1174     Возвращает true
1176   Иначе
1176     Вызывает index_node_type::decrement(yy)
1179 Если (comp_(key(yy->value()),k))
1180   Записывает в inf.side значение c?to_left:to_right
1181   Записывает в inf.pos значение y->impl()
1182   Возвращает true
1184 Иначе
1185   Записывает в inf.pos значение yy->impl()
1186   Возвращает false
```

<a id="sym-1698905"></a>

## boost::multi_index::detail::ordered_index_impl::link_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1190 · function

```
bool boost::multi_index::detail::ordered_index_impl::link_point(key_param_type k,link_info & inf,ordered_non_unique_tag)
```

AST · строки 1190–1203

```
1192 Объявляет — index_node_type* y=header();
1193 Объявляет — index_node_type* x=root();
1194 Объявляет — bool c=true;
1195 Цикл с условием — while (x)
1196   Записывает в y значение x
1197   Записывает в c значение comp_(k,key(x->value()))
1198   Записывает в x значение index_node_type::from_impl(c?x->left():x->right())
1200 Записывает в inf.side значение c?to_left:to_right
1201 Записывает в inf.pos значение y->impl()
1202 Возвращает true
```

<a id="sym-1698906"></a>

## boost::multi_index::detail::ordered_index_impl::lower_link_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1205 · function

```
bool boost::multi_index::detail::ordered_index_impl::lower_link_point(key_param_type k,link_info & inf,ordered_non_unique_tag)
```

AST · строки 1205–1218

```
1207 Объявляет — index_node_type* y=header();
1208 Объявляет — index_node_type* x=root();
1209 Объявляет — bool c=false;
1210 Цикл с условием — while (x)
1211   Записывает в y значение x
1212   Записывает в c значение comp_(key(x->value()),k)
1213   Записывает в x значение index_node_type::from_impl(c?x->right():x->left())
1215 Записывает в inf.side значение c?to_right:to_left
1216 Записывает в inf.pos значение y->impl()
1217 Возвращает true
```

<a id="sym-1698907"></a>

## boost::multi_index::detail::ordered_index_impl::hinted_link_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1220 · function

```
bool boost::multi_index::detail::ordered_index_impl::hinted_link_point(key_param_type k,index_node_type * position,link_info & inf,ordered_unique_tag)
```

AST · строки 1220–1257

```
1224 Если (position->impl()==header()->left())
1225   Если (size()>0&&comp_(k,key(position->value())))
1226     Записывает в inf.side значение to_left
1227     Записывает в inf.pos значение position->impl()
1228     Возвращает true
1230   Иначе
1230     Возвращает link_point(k,inf,ordered_unique_tag())
1232 Иначе
1232   Если (position==header())
1233     Если (comp_(key(rightmost()->value()),k))
1234       Записывает в inf.side значение to_right
1235       Записывает в inf.pos значение rightmost()->impl()
1236       Возвращает true
1238     Иначе
1238       Возвращает link_point(k,inf,ordered_unique_tag())
1240   Иначе
1241     Объявляет — index_node_type* before=position;
1242     Вызывает index_node_type::decrement(before)
1243     Если (comp_(key(before->value()),k)&&comp_(k,key(position->value())))
1244       Если (before->right()==node_impl_pointer(0))
1245         Записывает в inf.side значение to_right
1246         Записывает в inf.pos значение before->impl()
1247         Возвращает true
1249       Иначе
1250         Записывает в inf.side значение to_left
1251         Записывает в inf.pos значение position->impl()
1252         Возвращает true
1255     Иначе
1255       Возвращает link_point(k,inf,ordered_unique_tag())
```

<a id="sym-1698908"></a>

## boost::multi_index::detail::ordered_index_impl::hinted_link_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1259 · function

```
bool boost::multi_index::detail::ordered_index_impl::hinted_link_point(key_param_type k,index_node_type * position,link_info & inf,ordered_non_unique_tag)
```

AST · строки 1259–1299

```
1263 Если (position->impl()==header()->left())
1264   Если (size()>0&&!comp_(key(position->value()),k))
1265     Записывает в inf.side значение to_left
1266     Записывает в inf.pos значение position->impl()
1267     Возвращает true
1269   Иначе
1269     Возвращает lower_link_point(k,inf,ordered_non_unique_tag())
1271 Иначе
1271   Если (position==header())
1272     Если (!comp_(k,key(rightmost()->value())))
1273       Записывает в inf.side значение to_right
1274       Записывает в inf.pos значение rightmost()->impl()
1275       Возвращает true
1277     Иначе
1277       Возвращает link_point(k,inf,ordered_non_unique_tag())
1279   Иначе
1280     Объявляет — index_node_type* before=position;
1281     Вызывает index_node_type::decrement(before)
1282     Если (!comp_(k,key(before->value())))
1283       Если (!comp_(key(position->value()),k))
1284         Если (before->right()==node_impl_pointer(0))
1285           Записывает в inf.side значение to_right
1286           Записывает в inf.pos значение before->impl()
1287           Возвращает true
1289         Иначе
1290           Записывает в inf.side значение to_left
1291           Записывает в inf.pos значение position->impl()
1292           Возвращает true
1295       Иначе
1295         Возвращает lower_link_point(k,inf,ordered_non_unique_tag())
1297     Иначе
1297       Возвращает link_point(k,inf,ordered_non_unique_tag())
```

<a id="sym-1698909"></a>

## boost::multi_index::detail::ordered_index_impl::delete_all_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1301 · function

```
void boost::multi_index::detail::ordered_index_impl::delete_all_nodes(index_node_type * x)
```

AST · строки 1301–1308

```
1303 Если (!x)
1303   Завершает вызов без значения
1305 Вызывает delete_all_nodes(index_node_type::from_impl(x->left()))
1306 Вызывает delete_all_nodes(index_node_type::from_impl(x->right()))
1307 Вызывает this->final_delete_node_(static_cast<final_node_type*>(x))
```

<a id="sym-1698910"></a>

## boost::multi_index::detail::ordered_index_impl::in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1310 · function

```
bool boost::multi_index::detail::ordered_index_impl::in_place(value_param_type v,index_node_type * x,ordered_unique_tag) const
```

AST · строки 1310–1322

```
1312 Объявляет — index_node_type* y;
1313 Если (x!=leftmost())
1314   Записывает в y значение x
1315   Вызывает index_node_type::decrement(y)
1316   Если (!comp_(key(y->value()),key(v)))
1316     Возвращает false
1319 Записывает в y значение x
1320 Вызывает index_node_type::increment(y)
1321 Возвращает y==header()||comp_(key(v),key(y->value()))
```

<a id="sym-1698911"></a>

## boost::multi_index::detail::ordered_index_impl::in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1324 · function

```
bool boost::multi_index::detail::ordered_index_impl::in_place(value_param_type v,index_node_type * x,ordered_non_unique_tag) const
```

AST · строки 1324–1337

```
1327 Объявляет — index_node_type* y;
1328 Если (x!=leftmost())
1329   Записывает в y значение x
1330   Вызывает index_node_type::decrement(y)
1331   Если (comp_(key(v),key(y->value())))
1331     Возвращает false
1334 Записывает в y значение x
1335 Вызывает index_node_type::increment(y)
1336 Возвращает y==header()||!comp_(key(y->value()),key(v))
```

<a id="sym-1698912"></a>

## boost::multi_index::detail::ordered_index_impl::detach_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1340 · function

```
void boost::multi_index::detail::ordered_index_impl::detach_iterators(index_node_type * x)
```

AST · строки 1340–1344

```
1342 Объявляет — iterator it=make_iterator(x);
1343 Вызывает safe_mode::detach_equivalent_iterators(it)
```

<a id="sym-1698913"></a>

## boost::multi_index::detail::ordered_index_impl::transfer_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1347 · function

```
void boost::multi_index::detail::ordered_index_impl::transfer_iterators(Dst & dst,index_node_type * x)
```

AST · строки 1347–1351

```
1349 Объявляет — iterator it=make_iterator(x);
1350 Вызывает safe_mode::transfer_equivalent_iterators(dst,it)
```

<a id="sym-1698914"></a>

## boost::multi_index::detail::ordered_index_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1355 · function

```
std::pair<iterator,bool> boost::multi_index::detail::ordered_index_impl::emplace_impl(BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST · строки 1355–1361

```
1357 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
1358 Объявляет — std::pair<final_node_type*,bool>p= this->final_emplace_(BOOST_MULTI_INDEX_FORWARD_PARAM_PACK);
1360 Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1698915"></a>

## boost::multi_index::detail::ordered_index_impl::emplace_hint_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1364 · function

```
iterator boost::multi_index::detail::ordered_index_impl::emplace_hint_impl(iterator position,BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST · строки 1364–1375

```
1367 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
1368 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
1369 Операция — BOOST_MULTI_INDEX_ORD_INDEX_CHECK_INVARIANT
1370 Объявляет — std::pair<final_node_type*,bool>p= this->final_emplace_hint_( static_cast<final_node_type*>(position.get_node()), BOOST_MULTI_INDEX_FORWARD_PARAM_PACK);
1374 Возвращает make_iterator(p.first)
```

<a id="sym-1698916"></a>

## boost::multi_index::detail::ordered_index_impl::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1379 · function

```
std::pair<iterator,iterator> boost::multi_index::detail::ordered_index_impl::range(LowerBounder lower,UpperBounder upper,none_unbounded_tag) const
```

AST · строки 1379–1402

```
1381 Объявляет — index_node_type* y=header();
1382 Объявляет — index_node_type* z=root();
1384 Цикл с условием — while(z)
1385   Если (!lower(key(z->value())))
1386     Записывает в z значение index_node_type::from_impl(z->right())
1388   Иначе
1388     Если (!upper(key(z->value())))
1389       Записывает в y значение z
1390       Записывает в z значение index_node_type::from_impl(z->left())
1392     Иначе
1393       Возвращает std::pair<iterator,iterator>( make_iterator( lower_range(index_node_type::from_impl(z->left()),z,lower)), make_iterator( upper_range(index_node_type::from_impl(z->right()),y,upper)))
1401 Возвращает std::pair<iterator,iterator>(make_iterator(y),make_iterator(y))
```

<a id="sym-1698917"></a>

## boost::multi_index::detail::ordered_index_impl::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1406 · function

```
std::pair<iterator,iterator> boost::multi_index::detail::ordered_index_impl::range(LowerBounder,UpperBounder upper,lower_unbounded_tag) const
```

AST · строки 1406–1411

```
1408 Возвращает std::pair<iterator,iterator>( begin(), make_iterator(upper_range(root(),header(),upper)))
```

<a id="sym-1698918"></a>

## boost::multi_index::detail::ordered_index_impl::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1415 · function

```
std::pair<iterator,iterator> boost::multi_index::detail::ordered_index_impl::range(LowerBounder lower,UpperBounder,upper_unbounded_tag) const
```

AST · строки 1415–1420

```
1417 Возвращает std::pair<iterator,iterator>( make_iterator(lower_range(root(),header(),lower)), end())
```

<a id="sym-1698919"></a>

## boost::multi_index::detail::ordered_index_impl::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1424 · function

```
std::pair<iterator,iterator> boost::multi_index::detail::ordered_index_impl::range(LowerBounder,UpperBounder,both_unbounded_tag) const
```

AST · строки 1424–1427

```
1426 Возвращает std::pair<iterator,iterator>(begin(),end())
```

<a id="sym-1698920"></a>

## boost::multi_index::detail::ordered_index_impl::lower_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1430 · function

```
index_node_type * boost::multi_index::detail::ordered_index_impl::lower_range(index_node_type * top,index_node_type * y,LowerBounder lower) const
```

AST · строки 1430–1442

```
1433 Цикл с условием — while(top)
1434   Если (lower(key(top->value())))
1435     Записывает в y значение top
1436     Записывает в top значение index_node_type::from_impl(top->left())
1438   Иначе
1438     Записывает в top значение index_node_type::from_impl(top->right())
1441 Возвращает y
```

<a id="sym-1698921"></a>

## boost::multi_index::detail::ordered_index_impl::upper_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1445 · function

```
index_node_type * boost::multi_index::detail::ordered_index_impl::upper_range(index_node_type * top,index_node_type * y,UpperBounder upper) const
```

AST · строки 1445–1457

```
1448 Цикл с условием — while(top)
1449   Если (!upper(key(top->value())))
1450     Записывает в y значение top
1451     Записывает в top значение index_node_type::from_impl(top->left())
1453   Иначе
1453     Записывает в top значение index_node_type::from_impl(top->right())
1456 Возвращает y
```

<a id="sym-1698922"></a>

## boost::multi_index::detail::ordered_index_impl::save_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1461 · function

```
void boost::multi_index::detail::ordered_index_impl::save_(Archive & ar,const unsigned int version,const index_saver_type & sm,ordered_unique_tag) const
```

Передаёт управление super::save_ с аргументами ar,version,sm. Сам вызов записан как отдельная инструкция.

AST · строки 1461–1466

```
1465 Вызывает super::save_(ar,version,sm)
```

<a id="sym-1698923"></a>

## boost::multi_index::detail::ordered_index_impl::load_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1469 · function

```
void boost::multi_index::detail::ordered_index_impl::load_(Archive & ar,const unsigned int version,const index_loader_type & lm,ordered_unique_tag)
```

Передаёт управление super::load_ с аргументами ar,version,lm. Сам вызов записан как отдельная инструкция.

AST · строки 1469–1474

```
1473 Вызывает super::load_(ar,version,lm)
```

<a id="sym-1698924"></a>

## boost::multi_index::detail::ordered_index_impl::save_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1477 · function

```
void boost::multi_index::detail::ordered_index_impl::save_(Archive & ar,const unsigned int version,const index_saver_type & sm,ordered_non_unique_tag) const
```

AST · строки 1477–1488

```
1481 Операция — typedef duplicates_iterator<index_node_type,value_compare> dup_iterator;
1483 Вызывает sm.save( dup_iterator(begin().get_node(),end().get_node(),value_comp()), dup_iterator(end().get_node(),value_comp()), ar,version)
1487 Вызывает super::save_(ar,version,sm)
```

<a id="sym-1698925"></a>

## boost::multi_index::detail::ordered_index_impl::load_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1491 · function

```
void boost::multi_index::detail::ordered_index_impl::load_(Archive & ar,const unsigned int version,const index_loader_type & lm,ordered_non_unique_tag)
```

AST · строки 1491–1501

```
1495 Вызывает lm.load( ::boost::bind( &ordered_index_impl::rearranger,this, ::boost::arg<1>(),::boost::arg<2>()), ar,version)
1500 Вызывает super::load_(ar,version,lm)
```

<a id="sym-1698926"></a>

## boost::multi_index::detail::ordered_index_impl::rearranger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1503 · function

```
void boost::multi_index::detail::ordered_index_impl::rearranger(index_node_type * position,index_node_type * x)
```

AST · строки 1503–1520

```
1505 Если (!position||comp_(key(position->value()),key(x->value())))
1506   Записывает в position значение lower_bound(key(x->value())).get_node()
1508 Иначе
1508   Если (comp_(key(x->value()),key(position->value())))
1510     Вызывает throw_exception(bad_archive_exception())
1512   Иначе
1512     Вызывает index_node_type::increment(position)
1514 Если (position!=x)
1515   Вызывает node_impl_type::rebalance_for_extract( x->impl(),header()->parent(),header()->left(),header()->right())
1517   Вызывает node_impl_type::restore( x->impl(),position->impl(),header()->impl())
```

<a id="sym-1698927"></a>

## boost::multi_index::detail::ordered_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1565 · function

```
ordered_index & boost::multi_index::detail::ordered_index::operator =(const ordered_index & x)
```

Границы Ctags · строки 1565–1569

```
1567 Записывает в this->final() значение x.final()
1568 Возвращает *this
```

<a id="sym-1698928"></a>

## boost::multi_index::detail::ordered_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1572 · function

```
ordered_index & boost::multi_index::detail::ordered_index::operator =(std::initializer_list<BOOST_DEDUCED_TYPENAME super::value_type> list)
```

Границы Ctags · строки 1572–1577

```
1575 Записывает в this->final() значение list
1576 Возвращает *this
```

<a id="sym-1698929"></a>

## boost::multi_index::detail::ordered_index::ordered_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1581 · function

```
boost::multi_index::detail::ordered_index::ordered_index(const ctor_args_list & args_list,const allocator_type & al)
```

AST · строки 1581–1583

```
1582 Инициализирует — : super(args_list,al)
1583 Пустое тело функции.
```

<a id="sym-1698930"></a>

## boost::multi_index::detail::ordered_index::ordered_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1585 · function

```
boost::multi_index::detail::ordered_index::ordered_index(const ordered_index & x)
```

AST · строки 1585–1585

```
1585 Инициализирует — :super(x)
1585 Пустое тело функции.
```

<a id="sym-1698931"></a>

## boost::multi_index::detail::ordered_index::ordered_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1587 · function

```
boost::multi_index::detail::ordered_index::ordered_index(const ordered_index & x,do_not_copy_elements_tag)
```

AST · строки 1587–1588

```
1587 Инициализирует — : super(x,do_not_copy_elements_tag())
1588 Пустое тело функции.
```

<a id="sym-1698932"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1605 · function

```
bool boost::multi_index::detail::operator ==(const ordered_index<KeyFromValue1,Compare1,SuperMeta1,TagList1,Category1,AugmentPolicy1> & x,const ordered_index<KeyFromValue2,Compare2,SuperMeta2,TagList2,Category2,AugmentPolicy2> & y)
```

AST · строки 1605–1612

```
1611 Возвращает x.size()==y.size()&&std::equal(x.begin(),x.end(),y.begin())
```

<a id="sym-1698933"></a>

## boost::multi_index::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1622 · function

```
bool boost::multi_index::detail::operator <(const ordered_index<KeyFromValue1,Compare1,SuperMeta1,TagList1,Category1,AugmentPolicy1> & x,const ordered_index<KeyFromValue2,Compare2,SuperMeta2,TagList2,Category2,AugmentPolicy2> & y)
```

AST · строки 1622–1629

```
1628 Возвращает std::lexicographical_compare(x.begin(),x.end(),y.begin(),y.end())
```

<a id="sym-1698934"></a>

## boost::multi_index::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1639 · function

```
bool boost::multi_index::detail::operator !=(const ordered_index<KeyFromValue1,Compare1,SuperMeta1,TagList1,Category1,AugmentPolicy1> & x,const ordered_index<KeyFromValue2,Compare2,SuperMeta2,TagList2,Category2,AugmentPolicy2> & y)
```

AST · строки 1639–1646

```
1645 Возвращает !(x==y)
```

<a id="sym-1698935"></a>

## boost::multi_index::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1656 · function

```
bool boost::multi_index::detail::operator >(const ordered_index<KeyFromValue1,Compare1,SuperMeta1,TagList1,Category1,AugmentPolicy1> & x,const ordered_index<KeyFromValue2,Compare2,SuperMeta2,TagList2,Category2,AugmentPolicy2> & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1656–1663

```
1662 Возвращает y<x
```

<a id="sym-1698936"></a>

## boost::multi_index::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1673 · function

```
bool boost::multi_index::detail::operator >=(const ordered_index<KeyFromValue1,Compare1,SuperMeta1,TagList1,Category1,AugmentPolicy1> & x,const ordered_index<KeyFromValue2,Compare2,SuperMeta2,TagList2,Category2,AugmentPolicy2> & y)
```

AST · строки 1673–1680

```
1679 Возвращает !(x<y)
```

<a id="sym-1698937"></a>

## boost::multi_index::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1690 · function

```
bool boost::multi_index::detail::operator <=(const ordered_index<KeyFromValue1,Compare1,SuperMeta1,TagList1,Category1,AugmentPolicy1> & x,const ordered_index<KeyFromValue2,Compare2,SuperMeta2,TagList2,Category2,AugmentPolicy2> & y)
```

AST · строки 1690–1697

```
1696 Возвращает !(x>y)
```

<a id="sym-1698938"></a>

## boost::multi_index::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl.hpp, строка 1705 · function

```
void boost::multi_index::detail::swap(ordered_index<KeyFromValue,Compare,SuperMeta,TagList,Category,AugmentPolicy> & x,ordered_index<KeyFromValue,Compare,SuperMeta,TagList,Category,AugmentPolicy> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 1705–1712

```
1711 Вызывает x.swap(y)
```

<a id="sym-1698939"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl_fwd.hpp, строка 36 · prototype

```
bool boost::multi_index::detail::operator ==(const ordered_index<KeyFromValue1,Compare1,SuperMeta1,TagList1,Category1,AugmentPolicy1> & x,const ordered_index<KeyFromValue2,Compare2,SuperMeta2,TagList2,Category2,AugmentPolicy2> & y)
```

[Разбор связанной реализации](symbols-1699.md#sym-1698932)

<a id="sym-1698940"></a>

## boost::multi_index::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl_fwd.hpp, строка 50 · prototype

```
bool boost::multi_index::detail::operator <(const ordered_index<KeyFromValue1,Compare1,SuperMeta1,TagList1,Category1,AugmentPolicy1> & x,const ordered_index<KeyFromValue2,Compare2,SuperMeta2,TagList2,Category2,AugmentPolicy2> & y)
```

[Разбор связанной реализации](symbols-1699.md#sym-1698933)

<a id="sym-1698941"></a>

## boost::multi_index::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl_fwd.hpp, строка 64 · prototype

```
bool boost::multi_index::detail::operator !=(const ordered_index<KeyFromValue1,Compare1,SuperMeta1,TagList1,Category1,AugmentPolicy1> & x,const ordered_index<KeyFromValue2,Compare2,SuperMeta2,TagList2,Category2,AugmentPolicy2> & y)
```

[Разбор связанной реализации](symbols-1699.md#sym-1698934)

<a id="sym-1698942"></a>

## boost::multi_index::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl_fwd.hpp, строка 78 · prototype

```
bool boost::multi_index::detail::operator >(const ordered_index<KeyFromValue1,Compare1,SuperMeta1,TagList1,Category1,AugmentPolicy1> & x,const ordered_index<KeyFromValue2,Compare2,SuperMeta2,TagList2,Category2,AugmentPolicy2> & y)
```

[Разбор связанной реализации](symbols-1699.md#sym-1698935)

<a id="sym-1698943"></a>

## boost::multi_index::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl_fwd.hpp, строка 92 · prototype

```
bool boost::multi_index::detail::operator >=(const ordered_index<KeyFromValue1,Compare1,SuperMeta1,TagList1,Category1,AugmentPolicy1> & x,const ordered_index<KeyFromValue2,Compare2,SuperMeta2,TagList2,Category2,AugmentPolicy2> & y)
```

[Разбор связанной реализации](symbols-1699.md#sym-1698936)

<a id="sym-1698944"></a>

## boost::multi_index::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl_fwd.hpp, строка 106 · prototype

```
bool boost::multi_index::detail::operator <=(const ordered_index<KeyFromValue1,Compare1,SuperMeta1,TagList1,Category1,AugmentPolicy1> & x,const ordered_index<KeyFromValue2,Compare2,SuperMeta2,TagList2,Category2,AugmentPolicy2> & y)
```

[Разбор связанной реализации](symbols-1699.md#sym-1698937)

<a id="sym-1698945"></a>

## boost::multi_index::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_impl_fwd.hpp, строка 116 · prototype

```
void boost::multi_index::detail::swap(ordered_index<KeyFromValue,Compare,SuperMeta,TagList,Category,AugmentPolicy> & x,ordered_index<KeyFromValue,Compare,SuperMeta,TagList,Category,AugmentPolicy> & y)
```

[Разбор связанной реализации](symbols-1699.md#sym-1698938)

<a id="sym-1698946"></a>

## boost::multi_index::detail::ordered_index_node_std_base::color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 97 · function

```
ordered_index_color & boost::multi_index::detail::ordered_index_node_std_base::color()
```

Границы Ctags · строки 97–97

```
97 Возвращает color_
```

<a id="sym-1698947"></a>

## boost::multi_index::detail::ordered_index_node_std_base::color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 98 · function

```
ordered_index_color boost::multi_index::detail::ordered_index_node_std_base::color() const
```

AST · строки 98–98

```
98 Возвращает color_
```

<a id="sym-1698948"></a>

## boost::multi_index::detail::ordered_index_node_std_base::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 99 · function

```
pointer & boost::multi_index::detail::ordered_index_node_std_base::parent()
```

Границы Ctags · строки 99–99

```
99 Возвращает parent_
```

<a id="sym-1698949"></a>

## boost::multi_index::detail::ordered_index_node_std_base::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 100 · function

```
pointer boost::multi_index::detail::ordered_index_node_std_base::parent() const
```

AST · строки 100–100

```
100 Возвращает parent_
```

<a id="sym-1698950"></a>

## boost::multi_index::detail::ordered_index_node_std_base::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 101 · function

```
pointer & boost::multi_index::detail::ordered_index_node_std_base::left()
```

Границы Ctags · строки 101–101

```
101 Возвращает left_
```

<a id="sym-1698951"></a>

## boost::multi_index::detail::ordered_index_node_std_base::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 102 · function

```
pointer boost::multi_index::detail::ordered_index_node_std_base::left() const
```

AST · строки 102–102

```
102 Возвращает left_
```

<a id="sym-1698952"></a>

## boost::multi_index::detail::ordered_index_node_std_base::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 103 · function

```
pointer & boost::multi_index::detail::ordered_index_node_std_base::right()
```

Границы Ctags · строки 103–103

```
103 Возвращает right_
```

<a id="sym-1698953"></a>

## boost::multi_index::detail::ordered_index_node_std_base::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 104 · function

```
pointer boost::multi_index::detail::ordered_index_node_std_base::right() const
```

AST · строки 104–104

```
104 Возвращает right_
```

<a id="sym-1698954"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::color_ref::color_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 145 · function

```
boost::multi_index::detail::ordered_index_node_compressed_base::color_ref::color_ref(uintptr_type * r_)
```

AST · строки 145–145

```
145 Инициализирует — :r(r_)
145 Пустое тело функции.
```

<a id="sym-1698955"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::color_ref::color_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 146 · function

```
boost::multi_index::detail::ordered_index_node_compressed_base::color_ref::color_ref(const color_ref & x)
```

AST · строки 146–146

```
146 Инициализирует — :r(x.r)
146 Пустое тело функции.
```

<a id="sym-1698956"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::color_ref::operator ordered_index_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 148 · function

```
boost::multi_index::detail::ordered_index_node_compressed_base::color_ref::operator ordered_index_color() const
```

Границы Ctags · строки 148–151

```
150 Возвращает ordered_index_color(*r&uintptr_type(1))
```

<a id="sym-1698957"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::color_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 153 · function

```
color_ref & boost::multi_index::detail::ordered_index_node_compressed_base::color_ref::operator =(ordered_index_color c)
```

Границы Ctags · строки 153–158

```
155 Обновляет *r операцией &= с ~uintptr_type(1)
156 Обновляет *r операцией |= с uintptr_type(c)
157 Возвращает *this
```

<a id="sym-1698958"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::color_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 160 · function

```
color_ref & boost::multi_index::detail::ordered_index_node_compressed_base::color_ref::operator =(const color_ref & x)
```

Границы Ctags с фрагментами · строки 160–163

```
162 Возвращает operator=(x.operator ordered_index_color())
```

<a id="sym-1698959"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::parent_ref::parent_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 171 · function

```
boost::multi_index::detail::ordered_index_node_compressed_base::parent_ref::parent_ref(uintptr_type * r_)
```

AST · строки 171–171

```
171 Инициализирует — :r(r_)
171 Пустое тело функции.
```

<a id="sym-1698960"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::parent_ref::parent_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 172 · function

```
boost::multi_index::detail::ordered_index_node_compressed_base::parent_ref::parent_ref(const parent_ref & x)
```

AST · строки 172–172

```
172 Инициализирует — :r(x.r)
172 Пустое тело функции.
```

<a id="sym-1698961"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::parent_ref::operator pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 174 · function

```
boost::multi_index::detail::ordered_index_node_compressed_base::parent_ref::operator pointer() const
```

Границы Ctags · строки 174–177

```
176 Возвращает (pointer)(void*)(*r&~uintptr_type(1))
```

<a id="sym-1698962"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::parent_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 179 · function

```
parent_ref & boost::multi_index::detail::ordered_index_node_compressed_base::parent_ref::operator =(pointer p)
```

Границы Ctags · строки 179–183

```
181 Записывает в *r значение ((uintptr_type)(void*)p)|(*r&uintptr_type(1))
182 Возвращает *this
```

<a id="sym-1698963"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::parent_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 185 · function

```
parent_ref & boost::multi_index::detail::ordered_index_node_compressed_base::parent_ref::operator =(const parent_ref & x)
```

Границы Ctags с фрагментами · строки 185–188

```
187 Возвращает operator=(x.operator pointer())
```

<a id="sym-1698964"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::parent_ref::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 190 · function

```
pointer boost::multi_index::detail::ordered_index_node_compressed_base::parent_ref::operator ->() const
```

AST с фрагментами · строки 190–193

```
192 Возвращает operator pointer()
```

<a id="sym-1698965"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 199 · function

```
color_ref boost::multi_index::detail::ordered_index_node_compressed_base::color()
```

Возвращает результат color_ref с аргументами &parentcolor_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает color_ref(&parentcolor_)
```

<a id="sym-1698966"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 200 · function

```
ordered_index_color boost::multi_index::detail::ordered_index_node_compressed_base::color() const
```

AST · строки 200–203

```
202 Возвращает ordered_index_color(parentcolor_&uintptr_type(1))
```

<a id="sym-1698967"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 205 · function

```
parent_ref boost::multi_index::detail::ordered_index_node_compressed_base::parent()
```

Возвращает результат parent_ref с аргументами &parentcolor_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает parent_ref(&parentcolor_)
```

<a id="sym-1698968"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 206 · function

```
pointer boost::multi_index::detail::ordered_index_node_compressed_base::parent() const
```

AST · строки 206–209

```
208 Возвращает (pointer)(void*)(parentcolor_&~uintptr_type(1))
```

<a id="sym-1698969"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 211 · function

```
pointer & boost::multi_index::detail::ordered_index_node_compressed_base::left()
```

Границы Ctags · строки 211–211

```
211 Возвращает left_
```

<a id="sym-1698970"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 212 · function

```
pointer boost::multi_index::detail::ordered_index_node_compressed_base::left() const
```

AST · строки 212–212

```
212 Возвращает left_
```

<a id="sym-1698971"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 213 · function

```
pointer & boost::multi_index::detail::ordered_index_node_compressed_base::right()
```

Границы Ctags · строки 213–213

```
213 Возвращает right_
```

<a id="sym-1698972"></a>

## boost::multi_index::detail::ordered_index_node_compressed_base::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 214 · function

```
pointer boost::multi_index::detail::ordered_index_node_compressed_base::right() const
```

AST · строки 214–214

```
214 Возвращает right_
```

<a id="sym-1698973"></a>

## boost::multi_index::detail::ordered_index_node_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 266 · function

```
void boost::multi_index::detail::ordered_index_node_impl::increment(pointer & x)
```

AST · строки 266–280

```
268 Если (x->right()!=pointer(0))
269   Записывает в x значение x->right()
270   Цикл с условием — while(x->left()!=pointer(0))
270     Записывает в x значение x->left()
272 Иначе
273   Объявляет — pointer y=x->parent();
274   Цикл с условием — while(x==y->right())
275     Записывает в x значение y
276     Записывает в y значение y->parent()
278   Если (x->right()!=y)
278     Записывает в x значение y
```

<a id="sym-1698974"></a>

## boost::multi_index::detail::ordered_index_node_impl::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 282 · function

```
void boost::multi_index::detail::ordered_index_node_impl::decrement(pointer & x)
```

AST · строки 282–299

```
284 Если (x->color()==red&&x->parent()->parent()==x)
285   Записывает в x значение x->right()
287 Иначе
287   Если (x->left()!=pointer(0))
288     Объявляет — pointer y=x->left();
289     Цикл с условием — while(y->right()!=pointer(0))
289       Записывает в y значение y->right()
290     Записывает в x значение y
291   Иначе
292     Объявляет — pointer y=x->parent();
293     Цикл с условием — while(x==y->left())
294       Записывает в x значение y
295       Записывает в y значение y->parent()
297     Записывает в x значение y
```

<a id="sym-1698975"></a>

## boost::multi_index::detail::ordered_index_node_impl::rotate_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 303 · function

```
void boost::multi_index::detail::ordered_index_node_impl::rotate_left(pointer x,parent_ref root)
```

AST · строки 303–316

```
305 Объявляет — pointer y=x->right();
306 Записывает в x->right() значение y->left()
307 Если (y->left()!=pointer(0))
307   Записывает в y->left()->parent() значение x
308 Записывает в y->parent() значение x->parent()
310 Если (x==root)
310   Записывает в root значение y
311 Иначе
311   Если (x==x->parent()->left())
311     Записывает в x->parent()->left() значение y
312   Иначе
312     Записывает в x->parent()->right() значение y
313 Записывает в y->left() значение x
314 Записывает в x->parent() значение y
315 Вызывает AugmentPolicy::rotate_left(x,y)
```

<a id="sym-1698976"></a>

## boost::multi_index::detail::ordered_index_node_impl::minimum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 318 · function

```
pointer boost::multi_index::detail::ordered_index_node_impl::minimum(pointer x)
```

AST · строки 318–322

```
320 Цикл с условием — while(x->left()!=pointer(0))
320   Записывает в x значение x->left()
321 Возвращает x
```

<a id="sym-1698977"></a>

## boost::multi_index::detail::ordered_index_node_impl::maximum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 324 · function

```
pointer boost::multi_index::detail::ordered_index_node_impl::maximum(pointer x)
```

AST · строки 324–328

```
326 Цикл с условием — while(x->right()!=pointer(0))
326   Записывает в x значение x->right()
327 Возвращает x
```

<a id="sym-1698978"></a>

## boost::multi_index::detail::ordered_index_node_impl::rotate_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 330 · function

```
void boost::multi_index::detail::ordered_index_node_impl::rotate_right(pointer x,parent_ref root)
```

AST · строки 330–343

```
332 Объявляет — pointer y=x->left();
333 Записывает в x->left() значение y->right()
334 Если (y->right()!=pointer(0))
334   Записывает в y->right()->parent() значение x
335 Записывает в y->parent() значение x->parent()
337 Если (x==root)
337   Записывает в root значение y
338 Иначе
338   Если (x==x->parent()->right())
338     Записывает в x->parent()->right() значение y
339   Иначе
339     Записывает в x->parent()->left() значение y
340 Записывает в y->right() значение x
341 Записывает в x->parent() значение y
342 Вызывает AugmentPolicy::rotate_right(x,y)
```

<a id="sym-1698979"></a>

## boost::multi_index::detail::ordered_index_node_impl::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 345 · function

```
void boost::multi_index::detail::ordered_index_node_impl::rebalance(pointer x,parent_ref root)
```

AST · строки 345–387

```
347 Записывает в x->color() значение red
348 Цикл с условием — while(x!=root&&x->parent()->color()==red)
349   Если (x->parent()==x->parent()->parent()->left())
350     Объявляет — pointer y=x->parent()->parent()->right();
351     Если (y!=pointer(0)&&y->color()==red)
352       Записывает в x->parent()->color() значение black
353       Записывает в y->color() значение black
354       Записывает в x->parent()->parent()->color() значение red
355       Записывает в x значение x->parent()->parent()
357     Иначе
358       Если (x==x->parent()->right())
359         Записывает в x значение x->parent()
360         Вызывает rotate_left(x,root)
362       Записывает в x->parent()->color() значение black
363       Записывает в x->parent()->parent()->color() значение red
364       Вызывает rotate_right(x->parent()->parent(),root)
367   Иначе
368     Объявляет — pointer y=x->parent()->parent()->left();
369     Если (y!=pointer(0)&&y->color()==red)
370       Записывает в x->parent()->color() значение black
371       Записывает в y->color() значение black
372       Записывает в x->parent()->parent()->color() значение red
373       Записывает в x значение x->parent()->parent()
375     Иначе
376       Если (x==x->parent()->left())
377         Записывает в x значение x->parent()
378         Вызывает rotate_right(x,root)
380       Записывает в x->parent()->color() значение black
381       Записывает в x->parent()->parent()->color() значение red
382       Вызывает rotate_left(x->parent()->parent(),root)
386 Записывает в root->color() значение black
```

<a id="sym-1698980"></a>

## boost::multi_index::detail::ordered_index_node_impl::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 389 · function

```
void boost::multi_index::detail::ordered_index_node_impl::link(pointer x,ordered_index_side side,pointer position,pointer header)
```

AST · строки 389–413

```
392 Если (side==to_left)
393   Записывает в position->left() значение x
394   Если (position==header)
395     Записывает в header->parent() значение x
396     Записывает в header->right() значение x
398   Иначе
398     Если (position==header->left())
399       Записывает в header->left() значение x
402 Иначе
403   Записывает в position->right() значение x
404   Если (position==header->right())
405     Записывает в header->right() значение x
408 Записывает в x->parent() значение position
409 Записывает в x->left() значение pointer(0)
410 Записывает в x->right() значение pointer(0)
411 Вызывает AugmentPolicy::add(x,pointer(header->parent()))
412 Вызывает ordered_index_node_impl::rebalance(x,header->parent())
```

<a id="sym-1698981"></a>

## boost::multi_index::detail::ordered_index_node_impl::rebalance_for_extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 415 · function

```
pointer boost::multi_index::detail::ordered_index_node_impl::rebalance_for_extract(pointer z,parent_ref root,pointer & leftmost,pointer & rightmost)
```

AST · строки 415–549

```
418 Объявляет — pointer y=z;
419 Объявляет — pointer x=pointer(0);
420 Объявляет — pointer x_parent=pointer(0);
421 Если (y->left()==pointer(0))
422   Записывает в x значение y->right()
424 Иначе
425   Если (y->right()==pointer(0))
426     Записывает в x значение y->left()
428   Иначе
429     Записывает в y значение y->right()
430     Цикл с условием — while(y->left()!=pointer(0))
430       Записывает в y значение y->left()
431     Записывает в x значение y->right()
434 Вызывает AugmentPolicy::remove(y,pointer(root))
435 Если (y!=z)
436   Вызывает AugmentPolicy::copy(z,y)
437   Записывает в z->left()->parent() значение y
438   Записывает в y->left() значение z->left()
439   Если (y!=z->right())
440     Записывает в x_parent значение y->parent()
441     Если (x!=pointer(0))
441       Записывает в x->parent() значение y->parent()
442     Записывает в y->parent()->left() значение x
443     Записывает в y->right() значение z->right()
444     Записывает в z->right()->parent() значение y
446   Иначе
447     Записывает в x_parent значение y
450   Если (root==z)
450     Записывает в root значение y
451   Иначе
451     Если (z->parent()->left()==z)
451       Записывает в z->parent()->left() значение y
452     Иначе
452       Записывает в z->parent()->right() значение y
453   Записывает в y->parent() значение z->parent()
454   Объявляет — ordered_index_color c=y->color();
455   Записывает в y->color() значение z->color()
456   Записывает в z->color() значение c
457   Записывает в y значение z
459 Иначе
460   Записывает в x_parent значение y->parent()
461   Если (x!=pointer(0))
461     Записывает в x->parent() значение y->parent()
462   Если (root==z)
463     Записывает в root значение x
465   Иначе
466     Если (z->parent()->left()==z)
466       Записывает в z->parent()->left() значение x
467     Иначе
467       Записывает в z->parent()->right() значение x
469   Если (leftmost==z)
470     Если (z->right()==pointer(0))
471       Записывает в leftmost значение z->parent()
473     Иначе
474       Записывает в leftmost значение minimum(x)
477   Если (rightmost==z)
478     Если (z->left()==pointer(0))
479       Записывает в rightmost значение z->parent()
481     Иначе
482       Записывает в rightmost значение maximum(x)
486 Если (y->color()!=red)
487   Цикл с условием — while(x!=root&&(x==pointer(0)|| x->color()==black))
488     Если (x==x_parent->left())
489       Объявляет — pointer w=x_parent->right();
490       Если (w->color()==red)
491         Записывает в w->color() значение black
492         Записывает в x_parent->color() значение red
493         Вызывает rotate_left(x_parent,root)
494         Записывает в w значение x_parent->right()
496       Если ((w->left()==pointer(0)||w->left()->color()==black) && (w->right()==pointer(0)||w->right()->color()==black))
498         Записывает в w->color() значение red
499         Записывает в x значение x_parent
500         Записывает в x_parent значение x_parent->parent()
502       Иначе
503         Если (w->right()==pointer(0 ) || w->right()->color()==black)
505           Если (w->left()!=pointer(0))
505             Записывает в w->left()->color() значение black
506           Записывает в w->color() значение red
507           Вызывает rotate_right(w,root)
508           Записывает в w значение x_parent->right()
510         Записывает в w->color() значение x_parent->color()
511         Записывает в x_parent->color() значение black
512         Если (w->right()!=pointer(0))
512           Записывает в w->right()->color() значение black
513         Вызывает rotate_left(x_parent,root)
514         Выходит из ближайшего цикла или switch — break;
517     Иначе
518       Объявляет — pointer w=x_parent->left();
519       Если (w->color()==red)
520         Записывает в w->color() значение black
521         Записывает в x_parent->color() значение red
522         Вызывает rotate_right(x_parent,root)
523         Записывает в w значение x_parent->left()
525       Если ((w->right()==pointer(0)||w->right()->color()==black) && (w->left()==pointer(0)||w->left()->color()==black))
527         Записывает в w->color() значение red
528         Записывает в x значение x_parent
529         Записывает в x_parent значение x_parent->parent()
531       Иначе
532         Если (w->left()==pointer(0)||w->left()->color()==black)
533           Если (w->right()!=pointer(0))
533             Записывает в w->right()->color() значение black
534           Записывает в w->color() значение red
535           Вызывает rotate_left(w,root)
536           Записывает в w значение x_parent->left()
538         Записывает в w->color() значение x_parent->color()
539         Записывает в x_parent->color() значение black
540         Если (w->left()!=pointer(0))
540           Записывает в w->left()->color() значение black
541         Вызывает rotate_right(x_parent,root)
542         Выходит из ближайшего цикла или switch — break;
546   Если (x!=pointer(0))
546     Записывает в x->color() значение black
548 Возвращает y
```

<a id="sym-1698982"></a>

## boost::multi_index::detail::ordered_index_node_impl::restore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 551 · function

```
void boost::multi_index::detail::ordered_index_node_impl::restore(pointer x,pointer position,pointer header)
```

AST · строки 551–560

```
553 Если (position->left()==pointer(0)||position->left()==header)
554   Вызывает link(x,to_left,position,header)
556 Иначе
557   Вызывает decrement(position)
558   Вызывает link(x,to_right,position,header)
```

<a id="sym-1698983"></a>

## boost::multi_index::detail::ordered_index_node_impl::black_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 565 · function

```
std::size_t boost::multi_index::detail::ordered_index_node_impl::black_count(pointer node,pointer root)
```

AST · строки 565–575

```
567 Если (node==pointer(0))
567   Возвращает 0
568 Объявляет — std::size_t sum=0;
569 Цикл — for(;;)
570   Если (node->color()==black)
570     Операция — ++sum
571   Если (node==root)
571     Выходит из ближайшего цикла или switch — break;
572   Записывает в node значение node->parent()
574 Возвращает sum
```

<a id="sym-1698984"></a>

## boost::multi_index::detail::ordered_index_node::color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 614 · function

```
impl_color_ref boost::multi_index::detail::ordered_index_node::color()
```

Возвращает результат trampoline::color без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–614

```
614 Возвращает trampoline::color()
```

<a id="sym-1698985"></a>

## boost::multi_index::detail::ordered_index_node::color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 615 · function

```
ordered_index_color boost::multi_index::detail::ordered_index_node::color() const
```

Возвращает результат trampoline::color без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–615

```
615 Возвращает trampoline::color()
```

<a id="sym-1698986"></a>

## boost::multi_index::detail::ordered_index_node::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 616 · function

```
impl_parent_ref boost::multi_index::detail::ordered_index_node::parent()
```

Возвращает результат trampoline::parent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–616

```
616 Возвращает trampoline::parent()
```

<a id="sym-1698987"></a>

## boost::multi_index::detail::ordered_index_node::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 617 · function

```
impl_pointer boost::multi_index::detail::ordered_index_node::parent() const
```

Возвращает результат trampoline::parent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–617

```
617 Возвращает trampoline::parent()
```

<a id="sym-1698988"></a>

## boost::multi_index::detail::ordered_index_node::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 618 · function

```
impl_pointer & boost::multi_index::detail::ordered_index_node::left()
```

Возвращает результат trampoline::left без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 618–618

```
618 Возвращает trampoline::left()
```

<a id="sym-1698989"></a>

## boost::multi_index::detail::ordered_index_node::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 619 · function

```
impl_pointer boost::multi_index::detail::ordered_index_node::left() const
```

Возвращает результат trampoline::left без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–619

```
619 Возвращает trampoline::left()
```

<a id="sym-1698990"></a>

## boost::multi_index::detail::ordered_index_node::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 620 · function

```
impl_pointer & boost::multi_index::detail::ordered_index_node::right()
```

Возвращает результат trampoline::right без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 620–620

```
620 Возвращает trampoline::right()
```

<a id="sym-1698991"></a>

## boost::multi_index::detail::ordered_index_node::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 621 · function

```
impl_pointer boost::multi_index::detail::ordered_index_node::right() const
```

Возвращает результат trampoline::right без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–621

```
621 Возвращает trampoline::right()
```

<a id="sym-1698992"></a>

## boost::multi_index::detail::ordered_index_node::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 623 · function

```
impl_pointer boost::multi_index::detail::ordered_index_node::impl()
```

AST · строки 623–627

```
625 Возвращает static_cast<impl_pointer>( static_cast<impl_type*>(static_cast<trampoline*>(this)))
```

<a id="sym-1698993"></a>

## boost::multi_index::detail::ordered_index_node::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 629 · function

```
const_impl_pointer boost::multi_index::detail::ordered_index_node::impl() const
```

AST · строки 629–633

```
631 Возвращает static_cast<const_impl_pointer>( static_cast<const impl_type*>(static_cast<const trampoline*>(this)))
```

<a id="sym-1698994"></a>

## boost::multi_index::detail::ordered_index_node::from_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 635 · function

```
ordered_index_node * boost::multi_index::detail::ordered_index_node::from_impl(impl_pointer x)
```

AST · строки 635–641

```
637 Возвращает static_cast<ordered_index_node*>( static_cast<trampoline*>( raw_ptr<impl_type*>(x)))
```

<a id="sym-1698995"></a>

## boost::multi_index::detail::ordered_index_node::from_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 643 · function

```
const ordered_index_node * boost::multi_index::detail::ordered_index_node::from_impl(const_impl_pointer x)
```

AST · строки 643–649

```
645 Возвращает static_cast<const ordered_index_node*>( static_cast<const trampoline*>( raw_ptr<const impl_type*>(x)))
```

<a id="sym-1698996"></a>

## boost::multi_index::detail::ordered_index_node::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 653 · function

```
void boost::multi_index::detail::ordered_index_node::increment(ordered_index_node * & x)
```

AST · строки 653–658

```
655 Объявляет — impl_pointer xi=x->impl();
656 Вызывает trampoline::increment(xi)
657 Записывает в x значение from_impl(xi)
```

<a id="sym-1698997"></a>

## boost::multi_index::detail::ordered_index_node::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_node.hpp, строка 660 · function

```
void boost::multi_index::detail::ordered_index_node::decrement(ordered_index_node * & x)
```

AST · строки 660–665

```
662 Объявляет — impl_pointer xi=x->impl();
663 Вызывает trampoline::decrement(xi)
664 Записывает в x значение from_impl(xi)
```

<a id="sym-1698998"></a>

## boost::multi_index::detail::ordered_index_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_ops.hpp, строка 65 · function

```
Node * boost::multi_index::detail::ordered_index_find(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp)
```

AST · строки 65–76

```
69 Операция — typedef typename KeyFromValue::result_type key_type;
71 Возвращает ordered_index_find( top,y,key,x,comp, mpl::and_< promotes_1st_arg<CompatibleCompare,CompatibleKey,key_type>, promotes_2nd_arg<CompatibleCompare,key_type,CompatibleKey> >())
```

<a id="sym-1698999"></a>

## boost::multi_index::detail::ordered_index_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_ops.hpp, строка 82 · function

```
Node * boost::multi_index::detail::ordered_index_find(Node * top,Node * y,const KeyFromValue & key,const BOOST_DEDUCED_TYPENAME KeyFromValue::result_type & x,const CompatibleCompare & comp,mpl::true_)
```

AST · строки 82–88

```
87 Возвращает ordered_index_find(top,y,key,x,comp,mpl::false_())
```

<a id="sym-1699000"></a>

## boost::multi_index::detail::ordered_index_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_ops.hpp, строка 94 · function

```
Node * boost::multi_index::detail::ordered_index_find(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp,mpl::false_)
```

AST · строки 94–109

```
98 Объявляет — Node* y0=y;
100 Цикл с условием — while (top)
101   Если (!comp(key(top->value()),x))
102     Записывает в y значение top
103     Записывает в top значение Node::from_impl(top->left())
105   Иначе
105     Записывает в top значение Node::from_impl(top->right())
108 Возвращает (y==y0||comp(x,key(y->value())))?y0:y
```

