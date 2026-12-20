# Записи 1707001–1708000

[По модулям](README.md) · [Предыдущий том](symbols-1707.md) · [Следующий том](symbols-1709.md)

<a id="sym-1707001"></a>

## boost::numeric::odeint::viennacl_operations::scale_sum3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/viennacl/viennacl_operations.hpp, строка 86 · function

```
void boost::numeric::odeint::viennacl_operations::scale_sum3::operator ()(viennacl::vector<T1> & v1,const viennacl::vector<T2> & v2,const viennacl::vector<T3> & v3,const viennacl::vector<T4> & v4) const
```

AST с фрагментами · строки 86–110

```
92 Объявляет — using namespace viennacl;
94 Объявляет — static generator::symbolic_vector <0, T1> sym_v1;
95 Объявляет — static generator::symbolic_vector <1, T2> sym_v2;
96 Объявляет — static generator::symbolic_vector <2, T3> sym_v3;
97 Объявляет — static generator::symbolic_vector <3, T4> sym_v4;
98 Объявляет — static generator::cpu_symbolic_scalar<4, Fac1> sym_a1;
99 Объявляет — static generator::cpu_symbolic_scalar<5, Fac2> sym_a2;
100 Объявляет — static generator::cpu_symbolic_scalar<6, Fac3> sym_a3;
102 Объявляет — static generator::custom_operation op( sym_v1 = sym_a1 * sym_v2 + sym_a2 * sym_v3 + sym_a3 * sym_v4, "scale_sum3" );
109 Вызывает ocl::enqueue( op(v1, v2, v3, v4, m_alpha1, m_alpha2, m_alpha3) )
```

<a id="sym-1707002"></a>

## boost::numeric::odeint::viennacl_operations::scale_sum4::scale_sum4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/viennacl/viennacl_operations.hpp, строка 124 · function

```
boost::numeric::odeint::viennacl_operations::scale_sum4::scale_sum4(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3,Fac4 alpha4)
```

AST · строки 124–125

```
125 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 )
125 Пустое тело функции.
```

<a id="sym-1707003"></a>

## boost::numeric::odeint::viennacl_operations::scale_sum4::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/viennacl/viennacl_operations.hpp, строка 128 · function

```
void boost::numeric::odeint::viennacl_operations::scale_sum4::operator ()(viennacl::vector<T1> & v1,const viennacl::vector<T2> & v2,const viennacl::vector<T3> & v3,const viennacl::vector<T4> & v4,const viennacl::vector<T5> & v5) const
```

AST с фрагментами · строки 128–157

```
135 Объявляет — using namespace viennacl;
137 Объявляет — static generator::symbolic_vector <0, T1> sym_v1;
138 Объявляет — static generator::symbolic_vector <1, T2> sym_v2;
139 Объявляет — static generator::symbolic_vector <2, T3> sym_v3;
140 Объявляет — static generator::symbolic_vector <3, T4> sym_v4;
141 Объявляет — static generator::symbolic_vector <4, T5> sym_v5;
142 Объявляет — static generator::cpu_symbolic_scalar<5, Fac1> sym_a1;
143 Объявляет — static generator::cpu_symbolic_scalar<6, Fac2> sym_a2;
144 Объявляет — static generator::cpu_symbolic_scalar<7, Fac3> sym_a3;
145 Объявляет — static generator::cpu_symbolic_scalar<8, Fac4> sym_a4;
147 Объявляет — static generator::custom_operation op( sym_v1 = sym_a1 * sym_v2 + sym_a2 * sym_v3 + sym_a3 * sym_v4 + sym_a4 * sym_v5, "scale_sum4" );
155 Вызывает ocl::enqueue( op(v1, v2, v3, v4, v5, m_alpha1, m_alpha2, m_alpha3, m_alpha4) )
```

<a id="sym-1707004"></a>

## boost::numeric::odeint::viennacl_operations::scale_sum5::scale_sum5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/viennacl/viennacl_operations.hpp, строка 172 · function

```
boost::numeric::odeint::viennacl_operations::scale_sum5::scale_sum5(Fac1 alpha1,Fac2 alpha2,Fac3 alpha3,Fac4 alpha4,Fac5 alpha5)
```

AST · строки 172–173

```
173 Инициализирует — : m_alpha1( alpha1 ) , m_alpha2( alpha2 ) , m_alpha3( alpha3 ) , m_alpha4( alpha4 ) , m_alpha5( alpha5 )
173 Пустое тело функции.
```

<a id="sym-1707005"></a>

## boost::numeric::odeint::viennacl_operations::scale_sum5::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/viennacl/viennacl_operations.hpp, строка 176 · function

```
void boost::numeric::odeint::viennacl_operations::scale_sum5::operator ()(viennacl::vector<T1> & v1,const viennacl::vector<T2> & v2,const viennacl::vector<T3> & v3,const viennacl::vector<T4> & v4,const viennacl::vector<T5> & v5,const viennacl::vector<T6> & v6) const
```

AST с фрагментами · строки 176–209

```
184 Объявляет — using namespace viennacl;
186 Объявляет — static generator::symbolic_vector < 0, T1> sym_v1;
187 Объявляет — static generator::symbolic_vector < 1, T2> sym_v2;
188 Объявляет — static generator::symbolic_vector < 2, T3> sym_v3;
189 Объявляет — static generator::symbolic_vector < 3, T4> sym_v4;
190 Объявляет — static generator::symbolic_vector < 4, T5> sym_v5;
191 Объявляет — static generator::symbolic_vector < 5, T6> sym_v6;
192 Объявляет — static generator::cpu_symbolic_scalar< 6, Fac1> sym_a1;
193 Объявляет — static generator::cpu_symbolic_scalar< 7, Fac2> sym_a2;
194 Объявляет — static generator::cpu_symbolic_scalar< 8, Fac3> sym_a3;
195 Объявляет — static generator::cpu_symbolic_scalar< 9, Fac4> sym_a4;
196 Объявляет — static generator::cpu_symbolic_scalar<10, Fac5> sym_a5;
198 Объявляет — static generator::custom_operation op( sym_v1 = sym_a1 * sym_v2 + sym_a2 * sym_v3 + sym_a3 * sym_v4 + sym_a4 * sym_v5 + sym_a5 * sym_v6, "scale_sum5" );
207 Вызывает ocl::enqueue( op(v1, v2, v3, v4, v5, v6, m_alpha1, m_alpha2, m_alpha3, m_alpha4, m_alpha5) )
```

<a id="sym-1707006"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/viennacl/viennacl_resize.hpp, строка 45 · function

```
void boost::numeric::odeint::resize_impl::resize(viennacl::vector<T> & x1,const viennacl::vector<T> & x2)
```

AST · строки 45–48

```
47 Вызывает x1.resize( x2.size() , false )
```

<a id="sym-1707007"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/external/viennacl/viennacl_resize.hpp, строка 54 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const viennacl::vector<T> & x1,const viennacl::vector<T> & x2)
```

AST · строки 54–57

```
56 Возвращает x1.size() == x2.size()
```

<a id="sym-1707008"></a>

## boost::numeric::odeint::checked_stepper::checked_stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 56 · function

```
boost::numeric::odeint::checked_stepper::checked_stepper(stepper_type & stepper,checker_type & checker)
```

AST · строки 56–57

```
57 Инициализирует — : m_stepper(stepper), m_checker(checker)
57 Пустое тело функции.
```

<a id="sym-1707009"></a>

## boost::numeric::odeint::checked_stepper::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 63 · function

```
void boost::numeric::odeint::checked_stepper::do_step(System system,StateInOut & state,const time_type t,const time_type dt)
```

AST · строки 63–69

```
66 Вызывает m_stepper.do_step(system, state, t, dt)
68 Вызывает m_checker()
```

<a id="sym-1707010"></a>

## boost::numeric::odeint::checked_stepper::checked_stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 97 · function

```
boost::numeric::odeint::checked_stepper::checked_stepper(stepper_type & stepper,checker_type & checker)
```

AST · строки 97–98

```
98 Инициализирует — : m_stepper(stepper), m_checker(checker)
98 Пустое тело функции.
```

<a id="sym-1707011"></a>

## boost::numeric::odeint::checked_stepper::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 104 · function

```
controlled_step_result boost::numeric::odeint::checked_stepper::try_step(System system,StateInOut & state,time_type & t,time_type & dt)
```

AST · строки 104–117

```
107 Если ( m_stepper.try_step(system, state, t, dt) == success )
110   Вызывает m_checker()
111   Возвращает success
112 Иначе
115   Возвращает fail
```

<a id="sym-1707012"></a>

## boost::numeric::odeint::checked_stepper::checked_stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 145 · function

```
boost::numeric::odeint::checked_stepper::checked_stepper(stepper_type & stepper,checker_type & checker)
```

AST · строки 145–146

```
146 Инициализирует — : m_stepper(stepper), m_checker(checker)
146 Пустое тело функции.
```

<a id="sym-1707013"></a>

## boost::numeric::odeint::checked_stepper::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 150 · function

```
std::pair<time_type,time_type> boost::numeric::odeint::checked_stepper::do_step(System system)
```

AST · строки 150–154

```
152 Вызывает m_checker()
153 Возвращает m_stepper.do_step(system)
```

<a id="sym-1707014"></a>

## boost::numeric::odeint::checked_stepper::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 158 · function

```
void boost::numeric::odeint::checked_stepper::initialize(const StateType & x0,time_type t0,time_type dt0)
```

Передаёт управление m_stepper.initialize с аргументами x0, t0, dt0. Сам вызов записан как отдельная инструкция.

AST · строки 158–159

```
159 Вызывает m_stepper.initialize(x0, t0, dt0)
```

<a id="sym-1707015"></a>

## boost::numeric::odeint::checked_stepper::calc_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 163 · function

```
void boost::numeric::odeint::checked_stepper::calc_state(time_type t,StateOut & x) const
```

Передаёт управление m_stepper.calc_state с аргументами t, x. Сам вызов записан как отдельная инструкция.

AST · строки 163–164

```
164 Вызывает m_stepper.calc_state(t, x)
```

<a id="sym-1707016"></a>

## boost::numeric::odeint::checked_stepper::calc_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 167 · function

```
void boost::numeric::odeint::checked_stepper::calc_state(time_type t,const StateOut & x) const
```

Передаёт управление m_stepper.calc_state с аргументами t, x. Сам вызов записан как отдельная инструкция.

AST · строки 167–168

```
168 Вызывает m_stepper.calc_state(t, x)
```

<a id="sym-1707017"></a>

## boost::numeric::odeint::checked_stepper::current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 170 · function

```
const state_type & boost::numeric::odeint::checked_stepper::current_state(void) const
```

Возвращает результат m_stepper.current_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 170–171

```
171 Возвращает m_stepper.current_state()
```

<a id="sym-1707018"></a>

## boost::numeric::odeint::checked_stepper::current_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 173 · function

```
time_type boost::numeric::odeint::checked_stepper::current_time(void) const
```

Возвращает результат m_stepper.current_time без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–174

```
174 Возвращает m_stepper.current_time()
```

<a id="sym-1707019"></a>

## boost::numeric::odeint::checked_stepper::previous_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 176 · function

```
const state_type & boost::numeric::odeint::checked_stepper::previous_state(void) const
```

Возвращает результат m_stepper.previous_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176–177

```
177 Возвращает m_stepper.previous_state()
```

<a id="sym-1707020"></a>

## boost::numeric::odeint::checked_stepper::previous_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 179 · function

```
time_type boost::numeric::odeint::checked_stepper::previous_time(void) const
```

Возвращает результат m_stepper.previous_time без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–180

```
180 Возвращает m_stepper.previous_time()
```

<a id="sym-1707021"></a>

## boost::numeric::odeint::checked_stepper::current_time_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 182 · function

```
time_type boost::numeric::odeint::checked_stepper::current_time_step(void) const
```

Возвращает результат m_stepper.current_time_step без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–183

```
183 Возвращает m_stepper.current_time_step()
```

<a id="sym-1707022"></a>

## boost::numeric::odeint::checked_observer::checked_observer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 203 · function

```
boost::numeric::odeint::checked_observer::checked_observer(observer_type & observer,checker_type & checker)
```

AST · строки 203–205

```
204 Инициализирует — : m_observer(observer), m_checker(checker)
205 Пустое тело функции.
```

<a id="sym-1707023"></a>

## boost::numeric::odeint::checked_observer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/check_adapter.hpp, строка 208 · function

```
void boost::numeric::odeint::checked_observer::operator ()(const State & state,Time t) const
```

AST · строки 208–214

```
211 Вызывает m_observer(state, t)
213 Вызывает m_checker.reset()
```

<a id="sym-1707024"></a>

## boost::numeric::odeint::detail::obs_caller::obs_caller

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/functors.hpp, строка 35 · function

```
boost::numeric::odeint::detail::obs_caller::obs_caller(size_t & m,Observer & obs)
```

AST · строки 35–35

```
35 Инициализирует — : m_n(m) , m_obs( obs )
35 Пустое тело функции.
```

<a id="sym-1707025"></a>

## boost::numeric::odeint::detail::obs_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/functors.hpp, строка 38 · function

```
void boost::numeric::odeint::detail::obs_caller::operator ()(std::pair<const State &,const Time &> x)
```

AST · строки 38–44

```
40 Операция — typedef typename odeint::unwrap_reference< Observer >::type observer_type;
41 Объявляет — observer_type &obs = m_obs;
42 Вызывает obs( x.first , x.second )
43 Операция — m_n++
```

<a id="sym-1707026"></a>

## boost::numeric::odeint::detail::obs_caller_time::obs_caller_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/functors.hpp, строка 53 · function

```
boost::numeric::odeint::detail::obs_caller_time::obs_caller_time(Time & t,Observer & obs)
```

AST · строки 53–53

```
53 Инициализирует — : m_t(t) , m_obs( obs )
53 Пустое тело функции.
```

<a id="sym-1707027"></a>

## boost::numeric::odeint::detail::obs_caller_time::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/functors.hpp, строка 56 · function

```
void boost::numeric::odeint::detail::obs_caller_time::operator ()(std::pair<const State &,const Time &> x)
```

AST · строки 56–62

```
58 Операция — typedef typename odeint::unwrap_reference< Observer >::type observer_type;
59 Объявляет — observer_type &obs = m_obs;
60 Вызывает obs( x.first , x.second )
61 Записывает в m_t значение x.second
```

<a id="sym-1707028"></a>

## boost::numeric::odeint::detail::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_adaptive.hpp, строка 46 · prototype

```
size_t boost::numeric::odeint::detail::integrate_const(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer,stepper_tag)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1708.md#sym-1707033) · [вариант 2](symbols-1708.md#sym-1707156)

Комментарий исходника

```
forward declaration
```

<a id="sym-1707029"></a>

## boost::numeric::odeint::detail::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_adaptive.hpp, строка 55 · function

```
size_t boost::numeric::odeint::detail::integrate_adaptive(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer,stepper_tag)
```

AST · строки 55–74

```
61 Объявляет — size_t steps = detail::integrate_const( stepper , system , start_state , start_time , end_time , dt , observer , stepper_tag() );
63 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
64 Объявляет — typename odeint::unwrap_reference< Stepper >::type &st = stepper;
66 Объявляет — Time end = start_time + dt*steps;
67 Если ( less_with_sign( end , end_time , dt ) )
69   Вызывает st.do_step( system , start_state , end , end_time - end )
70   Операция — steps++
71   Вызывает obs( start_state , end_time )
73 Возвращает steps
```

<a id="sym-1707030"></a>

## boost::numeric::odeint::detail::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_adaptive.hpp, строка 81 · function

```
size_t boost::numeric::odeint::detail::integrate_adaptive(Stepper stepper,System system,State & start_state,Time & start_time,Time end_time,Time & dt,Observer observer,controlled_stepper_tag)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_NUMERIC_ODEINT_INTEGRATE_DETAIL_INTEGRATE_ADAPTIVE_HPP_INCLUDED
```

AST · строки 81–113

```
87 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
88 Объявляет — typename odeint::unwrap_reference< Stepper >::type &st = stepper;
90 Объявляет — failed_step_checker fail_checker;
91 Объявляет — size_t count = 0;
92 Цикл с условием — while( less_with_sign( start_time , end_time , dt ) )
94   Вызывает obs( start_state , start_time )
95   Если ( less_with_sign( end_time , static_cast<Time>(start_time + dt) , dt ) )
97     Записывает в dt значение end_time - start_time
100   Объявляет — controlled_step_result res;
101   Тело цикла — do
103     Записывает в res значение st.try_step( system , start_state , start_time , dt )
104     Вызывает fail_checker()
101   Условие продолжения — ( res == fail )
107   Вызывает fail_checker.reset()
109   Операция — ++count
111 Вызывает obs( start_state , start_time )
112 Возвращает count
```

<a id="sym-1707031"></a>

## boost::numeric::odeint::detail::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_adaptive.hpp, строка 122 · function

```
size_t boost::numeric::odeint::detail::integrate_adaptive(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer,dense_output_stepper_tag)
```

AST · строки 122–150

```
127 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
128 Объявляет — typename odeint::unwrap_reference< Stepper >::type &st = stepper;
130 Объявляет — size_t count = 0;
131 Вызывает st.initialize( start_state , start_time , dt )
133 Цикл с условием — while( less_with_sign( st.current_time() , end_time , st.current_time_step() ) )
135   Цикл с условием — while( less_eq_with_sign( static_cast<Time>(st.current_time() + st.current_time_step()) , end_time , st.current_time_step() ) )
139     Вызывает obs( st.current_state() , st.current_time() )
140     Вызывает st.do_step( system )
141     Операция — ++count
144   Вызывает st.initialize( st.current_state() , st.current_time() , static_cast<Time>(end_time - st.current_time()) )
146 Вызывает obs( st.current_state() , st.current_time() )
148 Вызывает boost::numeric::odeint::copy( st.current_state() , start_state )
149 Возвращает count
```

<a id="sym-1707032"></a>

## boost::numeric::odeint::detail::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_const.hpp, строка 35 · prototype

```
size_t boost::numeric::odeint::detail::integrate_adaptive(Stepper stepper,System system,State & start_state,Time & start_time,Time end_time,Time & dt,Observer observer,controlled_stepper_tag)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1708.md#sym-1707030) · [вариант 2](symbols-1708.md#sym-1707153)

Комментарий исходника

```
forward declaration
```

<a id="sym-1707033"></a>

## boost::numeric::odeint::detail::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_const.hpp, строка 43 · function

```
size_t boost::numeric::odeint::detail::integrate_const(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer,stepper_tag)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_NUMERIC_ODEINT_INTEGRATE_DETAIL_INTEGRATE_CONST_HPP_INCLUDED
```

AST · строки 43–68

```
50 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
51 Объявляет — typename odeint::unwrap_reference< Stepper >::type &st = stepper;
53 Объявляет — Time time = start_time;
54 Объявляет — int step = 0;
56 Цикл с условием — while( less_eq_with_sign( static_cast<Time>(time+dt) , end_time , dt ) )
58   Вызывает obs( start_state , time )
59   Вызывает st.do_step( system , start_state , time , dt )
62   Операция — ++step
63   Записывает в time значение start_time + static_cast< typename unit_value_type<Time>::type >(step) * dt
65 Вызывает obs( start_state , time )
67 Возвращает step
```

<a id="sym-1707034"></a>

## boost::numeric::odeint::detail::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_const.hpp, строка 73 · function

```
size_t boost::numeric::odeint::detail::integrate_const(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer,controlled_stepper_tag)
```

AST · строки 73–101

```
79 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
81 Объявляет — Time time = start_time;
82 Объявляет — const Time time_step = dt;
83 Объявляет — int real_steps = 0;
84 Объявляет — int step = 0;
86 Цикл с условием — while( less_eq_with_sign( static_cast<Time>(time+time_step) , end_time , dt ) )
88   Вызывает obs( start_state , time )
90   Обновляет real_steps операцией += с detail::integrate_adaptive(stepper, system, start_state, time, static_cast<Time>(time + time_step), dt, null_observer(), controlled_stepper_tag())
95   Операция — step++
96   Записывает в time значение start_time + static_cast< typename unit_value_type<Time>::type >(step) * time_step
98 Вызывает obs( start_state , time )
100 Возвращает real_steps
```

<a id="sym-1707035"></a>

## boost::numeric::odeint::detail::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_const.hpp, строка 105 · function

```
size_t boost::numeric::odeint::detail::integrate_const(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer,dense_output_stepper_tag)
```

AST · строки 105–162

```
111 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
112 Объявляет — typename odeint::unwrap_reference< Stepper >::type &st = stepper;
114 Объявляет — Time time = start_time;
116 Вызывает st.initialize( start_state , time , dt )
117 Вызывает obs( start_state , time )
118 Обновляет time операцией += с dt
120 Объявляет — int obs_step( 1 );
121 Объявляет — int real_step( 0 );
123 Цикл с условием — while( less_eq_with_sign( static_cast<Time>(time+dt) , end_time , dt ) )
125   Цикл с условием — while( less_eq_with_sign( time , st.current_time() , dt ) )
127     Вызывает st.calc_state( time , start_state )
128     Вызывает obs( start_state , time )
129     Операция — ++obs_step
132     Записывает в time значение start_time + static_cast< typename unit_value_type<Time>::type >(obs_step) * dt
135   Если ( less_with_sign( static_cast<Time>(st.current_time()+st.current_time_step()) , end_time , st.current_time_step() ) )
139     Цикл с условием — while( less_eq_with_sign( st.current_time() , time , dt ) )
141       Вызывает st.do_step( system )
142       Операция — ++real_step
145   Иначе
145     Если ( less_with_sign( st.current_time() , end_time , st.current_time_step() ) )
147       Вызывает st.initialize( st.current_state() , st.current_time() , end_time - st.current_time() )
148       Вызывает st.do_step( system )
149       Операция — ++real_step
155 Если ( less_eq_with_sign( time , end_time , dt ) )
157   Вызывает st.calc_state( time , start_state )
158   Вызывает obs( start_state , time )
161 Возвращает real_step
```

<a id="sym-1707036"></a>

## boost::numeric::odeint::detail::integrate_adaptive_checked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_n_steps.hpp, строка 35 · prototype

```
size_t boost::numeric::odeint::detail::integrate_adaptive_checked(Stepper stepper,System system,State & start_state,Time & start_time,Time end_time,Time & dt,Observer observer,controlled_stepper_tag)
```

Комментарий исходника

```
forward declaration
```

<a id="sym-1707037"></a>

## boost::numeric::odeint::detail::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_n_steps.hpp, строка 44 · function

```
Time boost::numeric::odeint::detail::integrate_n_steps(Stepper stepper,System system,State & start_state,Time start_time,Time dt,size_t num_of_steps,Observer observer,stepper_tag)
```

AST · строки 44–65

```
49 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
50 Объявляет — typename odeint::unwrap_reference< Stepper >::type &st = stepper;
52 Объявляет — Time time = start_time;
54 Цикл — for( size_t step = 0; step < num_of_steps ; ++step )
56   Вызывает obs( start_state , time )
57   Вызывает st.do_step( system , start_state , time , dt )
60   Записывает в time значение start_time + static_cast< typename unit_value_type<Time>::type >( step+1 ) * dt
62 Вызывает obs( start_state , time )
64 Возвращает time
```

<a id="sym-1707038"></a>

## boost::numeric::odeint::detail::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_n_steps.hpp, строка 70 · function

```
Time boost::numeric::odeint::detail::integrate_n_steps(Stepper stepper,System system,State & start_state,Time start_time,Time dt,size_t num_of_steps,Observer observer,controlled_stepper_tag)
```

AST · строки 70–93

```
75 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
77 Объявляет — Time time = start_time;
78 Объявляет — Time time_step = dt;
80 Цикл — for( size_t step = 0; step < num_of_steps ; ++step )
82   Вызывает obs( start_state , time )
84   Вызывает detail::integrate_adaptive(stepper, system, start_state, time, static_cast<Time>(time + time_step), dt, null_observer(), controlled_stepper_tag())
88   Записывает в time значение start_time + static_cast< typename unit_value_type<Time>::type >(step+1) * time_step
90 Вызывает obs( start_state , time )
92 Возвращает time
```

<a id="sym-1707039"></a>

## boost::numeric::odeint::detail::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_n_steps.hpp, строка 98 · function

```
Time boost::numeric::odeint::detail::integrate_n_steps(Stepper stepper,System system,State & start_state,Time start_time,Time dt,size_t num_of_steps,Observer observer,dense_output_stepper_tag)
```

AST · строки 98–153

```
103 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
104 Объявляет — typename odeint::unwrap_reference< Stepper >::type &st = stepper;
106 Объявляет — Time time = start_time;
107 Объявляет — const Time end_time = start_time + static_cast< typename unit_value_type<Time>::type >(num_of_steps) * dt;
109 Вызывает st.initialize( start_state , time , dt )
111 Объявляет — size_t step = 0;
113 Цикл с условием — while( step < num_of_steps )
115   Цикл с условием — while( less_with_sign( time , st.current_time() , st.current_time_step() ) )
117     Вызывает st.calc_state( time , start_state )
118     Вызывает obs( start_state , time )
119     Операция — ++step
122     Записывает в time значение start_time + static_cast< typename unit_value_type<Time>::type >(step) * dt
126   Если ( less_with_sign( static_cast<Time>(st.current_time()+st.current_time_step()) , end_time , st.current_time_step() ) )
130     Вызывает st.do_step( system )
132   Иначе
132     Если ( less_with_sign( st.current_time() , end_time , st.current_time_step() ) )
134       Вызывает st.initialize( st.current_state() , st.current_time() , static_cast<Time>(end_time - st.current_time()) )
135       Вызывает st.do_step( system )
140 Цикл с условием — while( st.current_time() < end_time )
142   Если ( less_with_sign( end_time , static_cast<Time>(st.current_time()+st.current_time_step()) , st.current_time_step() ) )
145     Вызывает st.initialize( st.current_state() , st.current_time() , static_cast<Time>(end_time - st.current_time()) )
146   Вызывает st.do_step( system )
150 Вызывает obs( st.current_state() , end_time )
152 Возвращает time
```

<a id="sym-1707040"></a>

## boost::numeric::odeint::detail::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_times.hpp, строка 43 · function

```
size_t boost::numeric::odeint::detail::integrate_times(Stepper stepper,System system,State & start_state,TimeIterator start_time,TimeIterator end_time,Time dt,Observer observer,stepper_tag)
```

AST · строки 43–73

```
49 Операция — typedef typename odeint::unwrap_reference< Stepper >::type stepper_type;
50 Операция — typedef typename odeint::unwrap_reference< Observer >::type observer_type;
52 Объявляет — stepper_type &st = stepper;
53 Объявляет — observer_type &obs = observer;
54 Операция — typedef typename unit_value_type<Time>::type time_type;
56 Объявляет — size_t steps = 0;
57 Объявляет — Time current_dt = dt;
58 Цикл с условием — while( true )
60   Объявляет — Time current_time = *start_time++;
61   Вызывает obs( start_state , current_time )
62   Если ( start_time == end_time )
63     Выходит из ближайшего цикла или switch — break;
64   Цикл с условием — while( less_with_sign( current_time , static_cast<time_type>(*start_time) , current_dt ) )
66     Записывает в current_dt значение min_abs( dt , *start_time - current_time )
67     Вызывает st.do_step( system , start_state , current_time , current_dt )
68     Обновляет current_time операцией += с current_dt
69     Операция — steps++
72 Возвращает steps
```

<a id="sym-1707041"></a>

## boost::numeric::odeint::detail::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_times.hpp, строка 79 · function

```
size_t boost::numeric::odeint::detail::integrate_times(Stepper stepper,System system,State & start_state,TimeIterator start_time,TimeIterator end_time,Time dt,Observer observer,controlled_stepper_tag)
```

AST · строки 79–117

```
85 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
86 Объявляет — typename odeint::unwrap_reference< Stepper >::type &st = stepper;
87 Операция — typedef typename unit_value_type<Time>::type time_type;
89 Объявляет — failed_step_checker fail_checker;
90 Объявляет — size_t steps = 0;
91 Цикл с условием — while( true )
93   Объявляет — Time current_time = *start_time++;
94   Вызывает obs( start_state , current_time )
95   Если ( start_time == end_time )
96     Выходит из ближайшего цикла или switch — break;
97   Цикл с условием — while( less_with_sign( current_time , static_cast<time_type>(*start_time) , dt ) )
100     Объявляет — Time current_dt = min_abs( dt , *start_time - current_time );
101     Если ( st.try_step( system , start_state , current_time , current_dt ) == success )
103       Операция — ++steps
105       Вызывает fail_checker.reset()
107       Записывает в dt значение max_abs( dt , current_dt )
109     Иначе
111       Вызывает fail_checker()
112       Записывает в dt значение current_dt
116 Возвращает steps
```

<a id="sym-1707042"></a>

## boost::numeric::odeint::detail::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/detail/integrate_times.hpp, строка 123 · function

```
size_t boost::numeric::odeint::detail::integrate_times(Stepper stepper,System system,State & start_state,TimeIterator start_time,TimeIterator end_time,Time dt,Observer observer,dense_output_stepper_tag)
```

AST · строки 123–170

```
129 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
130 Объявляет — typename odeint::unwrap_reference< Stepper >::type &st = stepper;
132 Операция — typedef typename unit_value_type<Time>::type time_type;
134 Если ( start_time == end_time )
135   Возвращает 0
137 Объявляет — TimeIterator last_time_iterator = end_time;
138 Операция — --last_time_iterator
139 Объявляет — Time last_time_point = static_cast<time_type>(*last_time_iterator);
141 Вызывает st.initialize( start_state , *start_time , dt )
142 Вызывает obs( start_state , *start_time++ )
144 Объявляет — size_t count = 0;
145 Цикл с условием — while( start_time != end_time )
147   Цикл с условием — while( ( start_time != end_time ) && less_eq_with_sign( static_cast<time_type>(*start_time) , st.current_time() , st.current_time_step() ) )
149     Вызывает st.calc_state( *start_time , start_state )
150     Вызывает obs( start_state , *start_time )
151     Операция — start_time++
155   Если ( less_eq_with_sign( st.current_time() + st.current_time_step() , last_time_point , st.current_time_step() ) )
159     Вызывает st.do_step( system )
160     Операция — ++count
162   Иначе
162     Если ( start_time != end_time )
164       Вызывает st.initialize( st.current_state() , st.current_time() , last_time_point - st.current_time() )
165       Вызывает st.do_step( system )
166       Операция — ++count
169 Возвращает count
```

<a id="sym-1707043"></a>

## boost::numeric::odeint::integrate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate.hpp, строка 45 · function

```
boost::enable_if<typename has_value_type<State>::type,size_t>::type boost::numeric::odeint::integrate(System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer)
```

AST · строки 45–49

```
47 Операция — typedef controlled_runge_kutta< runge_kutta_dopri5< State , typename State::value_type , State , Time > > stepper_type;
48 Возвращает integrate_adaptive( stepper_type() , system , start_state , start_time , end_time , dt , observer )
```

<a id="sym-1707044"></a>

## boost::numeric::odeint::integrate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate.hpp, строка 53 · function

```
size_t boost::numeric::odeint::integrate(System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer)
```

AST · строки 53–57

```
55 Операция — typedef controlled_runge_kutta< runge_kutta_dopri5< State , Value , State , Time > > stepper_type;
56 Возвращает integrate_adaptive( stepper_type() , system , start_state , start_time , end_time , dt , observer )
```

<a id="sym-1707045"></a>

## boost::numeric::odeint::integrate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate.hpp, строка 66 · function

```
size_t boost::numeric::odeint::integrate(System system,State & start_state,Time start_time,Time end_time,Time dt)
```

AST · строки 66–69

```
68 Возвращает integrate( system , start_state , start_time , end_time , dt , null_observer() )
```

<a id="sym-1707046"></a>

## boost::numeric::odeint::integrate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate.hpp, строка 72 · function

```
size_t boost::numeric::odeint::integrate(System system,State & start_state,Time start_time,Time end_time,Time dt)
```

AST · строки 72–75

```
74 Возвращает integrate< Value >( system , start_state , start_time , end_time , dt , null_observer() )
```

<a id="sym-1707047"></a>

## boost::numeric::odeint::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_adaptive.hpp, строка 34 · function

```
size_t boost::numeric::odeint::integrate_adaptive(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer)
```

AST · строки 34–51

```
39 Операция — typedef typename odeint::unwrap_reference< Stepper >::type::stepper_category stepper_category;
40 Возвращает detail::integrate_adaptive( stepper , system , start_state , start_time , end_time , dt , observer , stepper_category() )
```

<a id="sym-1707048"></a>

## boost::numeric::odeint::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_adaptive.hpp, строка 58 · function

```
size_t boost::numeric::odeint::integrate_adaptive(Stepper stepper,System system,const State & start_state,Time start_time,Time end_time,Time dt,Observer observer)
```

AST · строки 58–68

```
63 Операция — typedef typename odeint::unwrap_reference< Stepper >::type::stepper_category stepper_category;
64 Возвращает detail::integrate_adaptive( stepper , system , start_state , start_time , end_time , dt , observer , stepper_category() )
```

<a id="sym-1707049"></a>

## boost::numeric::odeint::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_adaptive.hpp, строка 77 · function

```
size_t boost::numeric::odeint::integrate_adaptive(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt)
```

AST · строки 77–82

```
81 Возвращает integrate_adaptive( stepper , system , start_state , start_time , end_time , dt , null_observer() )
```

<a id="sym-1707050"></a>

## boost::numeric::odeint::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_adaptive.hpp, строка 89 · function

```
size_t boost::numeric::odeint::integrate_adaptive(Stepper stepper,System system,const State & start_state,Time start_time,Time end_time,Time dt)
```

AST · строки 89–94

```
93 Возвращает integrate_adaptive( stepper , system , start_state , start_time , end_time , dt , null_observer() )
```

<a id="sym-1707051"></a>

## boost::numeric::odeint::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_const.hpp, строка 39 · function

```
size_t boost::numeric::odeint::integrate_const(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer,StepOverflowChecker checker)
```

AST с фрагментами · строки 39–65

```
44 Операция — typedef typename odeint::unwrap_reference<Stepper>::type::stepper_category stepper_category;
47 Вложенное определение — BOOST_IF_CONSTEXPR (std::is_same<null_observer, Observer>::value) {
53 Фрагмент с неоднозначным синтаксисом — else { // unwrap references typedef typename odeint::unwrap_reference< Stepper >::type stepper_type;
56 Операция — typedef typename odeint::unwrap_reference< Observer >::type observer_type;
57 Операция — typedef typename odeint::unwrap_reference< StepOverflowChecker >::type checker_type;
59 Возвращает detail::integrate_const(checked_stepper<stepper_type, checker_type>(stepper, checker), system, start_state, start_time, end_time, dt, checked_observer<observer_type, checker_type>(observer, checker), stepper_category())
```

<a id="sym-1707052"></a>

## boost::numeric::odeint::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_const.hpp, строка 72 · function

```
size_t boost::numeric::odeint::integrate_const(Stepper stepper,System system,const State & start_state,Time start_time,Time end_time,Time dt,Observer observer,StepOverflowChecker checker)
```

AST с фрагментами · строки 72–97

```
77 Операция — typedef typename odeint::unwrap_reference<Stepper>::type::stepper_category stepper_category;
80 Вложенное определение — BOOST_IF_CONSTEXPR (std::is_same<null_observer, Observer>::value) {
86 Фрагмент с неоднозначным синтаксисом — else { typedef typename odeint::unwrap_reference< Stepper >::type stepper_type;
88 Операция — typedef typename odeint::unwrap_reference< Observer >::type observer_type;
89 Операция — typedef typename odeint::unwrap_reference< StepOverflowChecker >::type checker_type;
91 Возвращает detail::integrate_const(checked_stepper<stepper_type, checker_type>(stepper, checker), system, start_state, start_time, end_time, dt, checked_observer<observer_type, checker_type>(observer, checker), stepper_category())
```

<a id="sym-1707053"></a>

## boost::numeric::odeint::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_const.hpp, строка 104 · function

```
size_t boost::numeric::odeint::integrate_const(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer)
```

AST · строки 104–111

```
108 Операция — typedef typename odeint::unwrap_reference<Stepper>::type::stepper_category stepper_category;
109 Возвращает detail::integrate_const(stepper, system, start_state, start_time, end_time, dt, observer, stepper_category())
```

<a id="sym-1707054"></a>

## boost::numeric::odeint::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_const.hpp, строка 118 · function

```
size_t boost::numeric::odeint::integrate_const(Stepper stepper,System system,const State & start_state,Time start_time,Time end_time,Time dt,Observer observer)
```

AST · строки 118–125

```
122 Операция — typedef typename odeint::unwrap_reference<Stepper>::type::stepper_category stepper_category;
123 Возвращает detail::integrate_const(stepper, system, start_state, start_time, end_time, dt, observer, stepper_category())
```

<a id="sym-1707055"></a>

## boost::numeric::odeint::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_const.hpp, строка 132 · function

```
size_t boost::numeric::odeint::integrate_const(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt)
```

AST · строки 132–137

```
136 Возвращает integrate_const(stepper, system, start_state, start_time, end_time, dt, null_observer())
```

<a id="sym-1707056"></a>

## boost::numeric::odeint::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_const.hpp, строка 144 · function

```
size_t boost::numeric::odeint::integrate_const(Stepper stepper,System system,const State & start_state,Time start_time,Time end_time,Time dt)
```

AST · строки 144–149

```
148 Возвращает integrate_const(stepper, system, start_state, start_time, end_time, dt, null_observer())
```

<a id="sym-1707057"></a>

## boost::numeric::odeint::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_n_steps.hpp, строка 37 · function

```
Time boost::numeric::odeint::integrate_n_steps(Stepper stepper,System system,State & start_state,Time start_time,Time dt,size_t num_of_steps,Observer observer,StepOverflowChecker checker)
```

AST · строки 37–54

```
43 Операция — typedef typename odeint::unwrap_reference< Stepper >::type stepper_type;
44 Операция — typedef typename odeint::unwrap_reference< Observer >::type observer_type;
45 Операция — typedef typename odeint::unwrap_reference< StepOverflowChecker >::type checker_type;
46 Операция — typedef typename stepper_type::stepper_category stepper_category;
48 Возвращает detail::integrate_n_steps( checked_stepper<stepper_type, checker_type>(stepper, checker), system , start_state , start_time , dt , num_of_steps , checked_observer<observer_type, checker_type>(observer, checker), stepper_category() )
```

<a id="sym-1707058"></a>

## boost::numeric::odeint::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_n_steps.hpp, строка 60 · function

```
Time boost::numeric::odeint::integrate_n_steps(Stepper stepper,System system,const State & start_state,Time start_time,Time dt,size_t num_of_steps,Observer observer,StepOverflowChecker checker)
```

AST · строки 60–76

```
65 Операция — typedef typename odeint::unwrap_reference< Stepper >::type stepper_type;
66 Операция — typedef typename odeint::unwrap_reference< Observer >::type observer_type;
67 Операция — typedef typename odeint::unwrap_reference< StepOverflowChecker >::type checker_type;
68 Операция — typedef typename stepper_type::stepper_category stepper_category;
70 Возвращает detail::integrate_n_steps( checked_stepper<stepper_type, checker_type>(stepper, checker), system , start_state , start_time , dt , num_of_steps , checked_observer<observer_type, checker_type>(observer, checker), stepper_category() )
```

<a id="sym-1707059"></a>

## boost::numeric::odeint::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_n_steps.hpp, строка 83 · function

```
Time boost::numeric::odeint::integrate_n_steps(Stepper stepper,System system,State & start_state,Time start_time,Time dt,size_t num_of_steps,Observer observer)
```

AST · строки 83–93

```
87 Операция — typedef typename odeint::unwrap_reference<Stepper>::type::stepper_category stepper_category;
89 Возвращает detail::integrate_n_steps( stepper , system , start_state , start_time , dt , num_of_steps , observer , stepper_category() )
```

<a id="sym-1707060"></a>

## boost::numeric::odeint::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_n_steps.hpp, строка 99 · function

```
Time boost::numeric::odeint::integrate_n_steps(Stepper stepper,System system,const State & start_state,Time start_time,Time dt,size_t num_of_steps,Observer observer)
```

AST · строки 99–109

```
103 Операция — typedef typename odeint::unwrap_reference<Stepper>::type::stepper_category stepper_category;
105 Возвращает detail::integrate_n_steps( stepper , system , start_state , start_time , dt , num_of_steps , observer , stepper_category() )
```

<a id="sym-1707061"></a>

## boost::numeric::odeint::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_n_steps.hpp, строка 115 · function

```
Time boost::numeric::odeint::integrate_n_steps(Stepper stepper,System system,State & start_state,Time start_time,Time dt,size_t num_of_steps)
```

AST · строки 115–121

```
119 Возвращает integrate_n_steps(stepper, system, start_state, start_time, dt, num_of_steps, null_observer())
```

<a id="sym-1707062"></a>

## boost::numeric::odeint::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_n_steps.hpp, строка 127 · function

```
Time boost::numeric::odeint::integrate_n_steps(Stepper stepper,System system,const State & start_state,Time start_time,Time dt,size_t num_of_steps)
```

AST · строки 127–133

```
131 Возвращает integrate_n_steps(stepper, system, start_state, start_time, dt, num_of_steps, null_observer())
```

<a id="sym-1707063"></a>

## boost::numeric::odeint::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_times.hpp, строка 38 · function

```
size_t boost::numeric::odeint::integrate_times(Stepper stepper,System system,State & start_state,TimeIterator times_start,TimeIterator times_end,Time dt,Observer observer,StepOverflowChecker checker)
```

AST · строки 38–57

```
44 Операция — typedef typename odeint::unwrap_reference< Stepper >::type stepper_type;
45 Операция — typedef typename odeint::unwrap_reference< Observer >::type observer_type;
46 Операция — typedef typename odeint::unwrap_reference< StepOverflowChecker >::type checker_type;
47 Операция — typedef typename stepper_type::stepper_category stepper_category;
51 Возвращает detail::integrate_times( checked_stepper<stepper_type, checker_type>(stepper, checker) , system , start_state , times_start , times_end , dt , checked_observer<observer_type, checker_type>(observer, checker), stepper_category() )
```

<a id="sym-1707064"></a>

## boost::numeric::odeint::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_times.hpp, строка 63 · function

```
size_t boost::numeric::odeint::integrate_times(Stepper stepper,System system,const State & start_state,TimeIterator times_start,TimeIterator times_end,Time dt,Observer observer,StepOverflowChecker checker)
```

AST · строки 63–83

```
68 Операция — typedef typename odeint::unwrap_reference< Stepper >::type stepper_type;
69 Операция — typedef typename odeint::unwrap_reference< Observer >::type observer_type;
70 Операция — typedef typename odeint::unwrap_reference< StepOverflowChecker >::type checker_type;
71 Операция — typedef typename stepper_type::stepper_category stepper_category;
73 Объявляет — stepper_type &st = stepper;
74 Объявляет — observer_type &obs = observer;
75 Объявляет — checker_type &chk = checker;
77 Возвращает detail::integrate_times( checked_stepper<stepper_type, checker_type>(stepper, checker) , system , start_state , times_start , times_end , dt , checked_observer<observer_type, checker_type>(observer, checker), stepper_category() )
```

<a id="sym-1707065"></a>

## boost::numeric::odeint::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_times.hpp, строка 89 · function

```
size_t boost::numeric::odeint::integrate_times(Stepper stepper,System system,State & start_state,const TimeRange & times,Time dt,Observer observer,StepOverflowChecker checker)
```

AST · строки 89–97

```
94 Возвращает integrate_times( stepper , system , start_state , boost::begin( times ) , boost::end( times ) , dt , observer , checker )
```

<a id="sym-1707066"></a>

## boost::numeric::odeint::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_times.hpp, строка 103 · function

```
size_t boost::numeric::odeint::integrate_times(Stepper stepper,System system,const State & start_state,const TimeRange & times,Time dt,Observer observer,StepOverflowChecker checker)
```

AST · строки 103–111

```
108 Возвращает integrate_times( stepper , system , start_state , boost::begin( times ) , boost::end( times ) , dt , observer , checker )
```

<a id="sym-1707067"></a>

## boost::numeric::odeint::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_times.hpp, строка 120 · function

```
size_t boost::numeric::odeint::integrate_times(Stepper stepper,System system,State & start_state,TimeIterator times_start,TimeIterator times_end,Time dt,Observer observer)
```

AST · строки 120–131

```
125 Операция — typedef typename odeint::unwrap_reference< Stepper >::type::stepper_category stepper_category;
127 Возвращает detail::integrate_times( stepper , system , start_state , times_start , times_end , dt , observer , stepper_category() )
```

<a id="sym-1707068"></a>

## boost::numeric::odeint::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_times.hpp, строка 137 · function

```
size_t boost::numeric::odeint::integrate_times(Stepper stepper,System system,const State & start_state,TimeIterator times_start,TimeIterator times_end,Time dt,Observer observer)
```

AST · строки 137–147

```
142 Операция — typedef typename odeint::unwrap_reference< Stepper >::type::stepper_category stepper_category;
143 Возвращает detail::integrate_times( stepper , system , start_state , times_start , times_end , dt , observer , stepper_category() )
```

<a id="sym-1707069"></a>

## boost::numeric::odeint::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_times.hpp, строка 153 · function

```
size_t boost::numeric::odeint::integrate_times(Stepper stepper,System system,State & start_state,const TimeRange & times,Time dt,Observer observer)
```

AST · строки 153–161

```
158 Возвращает integrate_times( stepper , system , start_state , boost::begin( times ) , boost::end( times ) , dt , observer )
```

<a id="sym-1707070"></a>

## boost::numeric::odeint::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/integrate_times.hpp, строка 167 · function

```
size_t boost::numeric::odeint::integrate_times(Stepper stepper,System system,const State & start_state,const TimeRange & times,Time dt,Observer observer)
```

AST · строки 167–175

```
172 Возвращает integrate_times( stepper , system , start_state , boost::begin( times ) , boost::end( times ) , dt , observer)
```

<a id="sym-1707071"></a>

## boost::numeric::odeint::max_step_checker::max_step_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/max_step_checker.hpp, строка 50 · function

```
boost::numeric::odeint::max_step_checker::max_step_checker(const int max_steps=500)
```

AST · строки 50–54

```
51 Инициализирует — : m_max_steps(max_steps)
53 Вызывает reset()
```

<a id="sym-1707072"></a>

## boost::numeric::odeint::max_step_checker::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/max_step_checker.hpp, строка 59 · function

```
void boost::numeric::odeint::max_step_checker::reset()
```

Выполняет присваивание m_steps из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в m_steps значение 0
```

<a id="sym-1707073"></a>

## boost::numeric::odeint::max_step_checker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/max_step_checker.hpp, строка 67 · function

```
void boost::numeric::odeint::max_step_checker::operator ()(void)
```

AST · строки 67–75

```
69 Если ( m_steps++ >= m_max_steps )
71   Объявляет — char error_msg[200];
72   Вызывает std::snprintf(error_msg, 200, "Max number of iterations exceeded (%d).", m_max_steps)
73   Вызывает BOOST_THROW_EXCEPTION( no_progress_error(error_msg) )
```

<a id="sym-1707074"></a>

## boost::numeric::odeint::failed_step_checker::failed_step_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/max_step_checker.hpp, строка 92 · function

```
boost::numeric::odeint::failed_step_checker::failed_step_checker(const int max_steps=500)
```

AST · строки 92–94

```
93 Инициализирует — : max_step_checker(max_steps)
94 Пустое тело функции.
```

<a id="sym-1707075"></a>

## boost::numeric::odeint::failed_step_checker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/max_step_checker.hpp, строка 99 · function

```
void boost::numeric::odeint::failed_step_checker::operator ()(void)
```

AST · строки 99–107

```
101 Если ( m_steps++ >= m_max_steps )
103   Объявляет — char error_msg[200];
104   Вызывает std::snprintf(error_msg, 200, "Max number of iterations exceeded (%d). A new step size was not found.", m_max_steps)
105   Вызывает BOOST_THROW_EXCEPTION( step_adjustment_error(error_msg) )
```

<a id="sym-1707076"></a>

## boost::numeric::odeint::null_observer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/null_observer.hpp, строка 28 · function

```
void boost::numeric::odeint::null_observer::operator ()(const State &,Time) const
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-1707077"></a>

## boost::numeric::odeint::observer_collection::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/observer_collection.hpp, строка 36 · function

```
void boost::numeric::odeint::observer_collection::operator ()(const State & x,Time t)
```

AST · строки 36–40

```
38 Цикл — for( size_t i=0 ; i<m_observers.size() ; ++i )
39   Вызывает m_observers[i]( x , t )
```

<a id="sym-1707078"></a>

## boost::numeric::odeint::observer_collection::observers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/observer_collection.hpp, строка 42 · function

```
collection_type & boost::numeric::odeint::observer_collection::observers(void)
```

Границы Ctags · строки 42–42

```
42 Возвращает m_observers
```

<a id="sym-1707079"></a>

## boost::numeric::odeint::observer_collection::observers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/integrate/observer_collection.hpp, строка 43 · function

```
const collection_type & boost::numeric::odeint::observer_collection::observers(void) const
```

Границы Ctags · строки 43–43

```
43 Возвращает m_observers
```

<a id="sym-1707080"></a>

## boost::numeric::odeint::adaptive_iterator::adaptive_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/adaptive_iterator.hpp, строка 47 · function

```
boost::numeric::odeint::adaptive_iterator::adaptive_iterator(Stepper stepper,System sys,State & s,time_type t_start,time_type t_end,time_type dt)
```

AST · строки 47–49

```
48 Инициализирует — : adaptive_iterator_impl< iterator_type , Stepper , System , State , detail::ode_state_iterator_tag , StepperTag >( stepper , sys , s , t_start , t_end , dt )
49 Пустое тело функции.
```

<a id="sym-1707081"></a>

## boost::numeric::odeint::adaptive_iterator::adaptive_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/adaptive_iterator.hpp, строка 51 · function

```
boost::numeric::odeint::adaptive_iterator::adaptive_iterator(Stepper stepper,System sys,State & s)
```

AST · строки 51–53

```
52 Инициализирует — : adaptive_iterator_impl< iterator_type , Stepper , System , State , detail::ode_state_iterator_tag , StepperTag >( stepper , sys , s )
53 Пустое тело функции.
```

<a id="sym-1707082"></a>

## boost::numeric::odeint::make_adaptive_iterator_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/adaptive_iterator.hpp, строка 60 · function

```
adaptive_iterator<Stepper,System,State> boost::numeric::odeint::make_adaptive_iterator_begin(Stepper stepper,System system,State & x,typename traits::time_type<Stepper>::type t_start,typename traits::time_type<Stepper>::type t_end,typename traits::time_type<Stepper>::type dt)
```

AST · строки 60–69

```
68 Возвращает adaptive_iterator< Stepper , System , State >( stepper , system , x , t_start , t_end , dt )
```

<a id="sym-1707083"></a>

## boost::numeric::odeint::make_adaptive_iterator_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/adaptive_iterator.hpp, строка 73 · function

```
adaptive_iterator<Stepper,System,State> boost::numeric::odeint::make_adaptive_iterator_end(Stepper stepper,System system,State & x)
```

AST · строки 73–79

```
78 Возвращает adaptive_iterator< Stepper , System , State >( stepper , system , x )
```

<a id="sym-1707084"></a>

## boost::numeric::odeint::make_adaptive_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/adaptive_iterator.hpp, строка 84 · function

```
std::pair<adaptive_iterator<Stepper,System,State>,adaptive_iterator<Stepper,System,State>> boost::numeric::odeint::make_adaptive_range(Stepper stepper,System system,State & x,typename traits::time_type<Stepper>::type t_start,typename traits::time_type<Stepper>::type t_end,typename traits::time_type<Stepper>::type dt)
```

AST · строки 84–96

```
92 Возвращает std::make_pair( adaptive_iterator< Stepper , System , State >( stepper , system , x , t_start , t_end , dt ) , adaptive_iterator< Stepper , System , State >( stepper , system , x ) )
```

<a id="sym-1707085"></a>

## boost::numeric::odeint::adaptive_time_iterator::adaptive_time_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/adaptive_time_iterator.hpp, строка 47 · function

```
boost::numeric::odeint::adaptive_time_iterator::adaptive_time_iterator(Stepper stepper,System sys,State & s,time_type t_start,time_type t_end,time_type dt)
```

AST · строки 47–49

```
48 Инициализирует — : adaptive_iterator_impl< iterator_type , Stepper , System , State , detail::ode_state_time_iterator_tag , StepperTag >( stepper , sys , s , t_start , t_end , dt )
49 Пустое тело функции.
```

<a id="sym-1707086"></a>

## boost::numeric::odeint::adaptive_time_iterator::adaptive_time_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/adaptive_time_iterator.hpp, строка 51 · function

```
boost::numeric::odeint::adaptive_time_iterator::adaptive_time_iterator(Stepper stepper,System sys,State & s)
```

AST · строки 51–53

```
52 Инициализирует — : adaptive_iterator_impl< iterator_type , Stepper , System , State , detail::ode_state_time_iterator_tag , StepperTag >( stepper , sys , s )
53 Пустое тело функции.
```

<a id="sym-1707087"></a>

## boost::numeric::odeint::make_adaptive_time_iterator_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/adaptive_time_iterator.hpp, строка 60 · function

```
adaptive_time_iterator<Stepper,System,State> boost::numeric::odeint::make_adaptive_time_iterator_begin(Stepper stepper,System system,State & x,typename traits::time_type<Stepper>::type t_start,typename traits::time_type<Stepper>::type t_end,typename traits::time_type<Stepper>::type dt)
```

AST · строки 60–69

```
68 Возвращает adaptive_time_iterator< Stepper , System , State >( stepper , system , x , t_start , t_end , dt )
```

<a id="sym-1707088"></a>

## boost::numeric::odeint::make_adaptive_time_iterator_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/adaptive_time_iterator.hpp, строка 72 · function

```
adaptive_time_iterator<Stepper,System,State> boost::numeric::odeint::make_adaptive_time_iterator_end(Stepper stepper,System system,State & x)
```

AST · строки 72–78

```
77 Возвращает adaptive_time_iterator< Stepper , System , State >( stepper , system , x )
```

<a id="sym-1707089"></a>

## boost::numeric::odeint::make_adaptive_time_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/adaptive_time_iterator.hpp, строка 83 · function

```
std::pair<adaptive_time_iterator<Stepper,System,State>,adaptive_time_iterator<Stepper,System,State>> boost::numeric::odeint::make_adaptive_time_range(Stepper stepper,System system,State & x,typename traits::time_type<Stepper>::type t_start,typename traits::time_type<Stepper>::type t_end,typename traits::time_type<Stepper>::type dt)
```

AST · строки 83–94

```
91 Возвращает std::make_pair( adaptive_time_iterator< Stepper , System , State >( stepper , system , x , t_start , t_end , dt ) , adaptive_time_iterator< Stepper , System , State >( stepper , system , x ) )
```

<a id="sym-1707090"></a>

## boost::numeric::odeint::const_step_iterator::const_step_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/const_step_iterator.hpp, строка 49 · function

```
boost::numeric::odeint::const_step_iterator::const_step_iterator(Stepper stepper,System sys,State & s,time_type t_start,time_type t_end,time_type dt)
```

AST · строки 49–51

```
50 Инициализирует — : const_step_iterator_impl< iterator_type , Stepper , System , State , detail::ode_state_iterator_tag , StepperTag >( stepper , sys , s , t_start , t_end , dt )
51 Пустое тело функции.
```

<a id="sym-1707091"></a>

## boost::numeric::odeint::const_step_iterator::const_step_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/const_step_iterator.hpp, строка 53 · function

```
boost::numeric::odeint::const_step_iterator::const_step_iterator(Stepper stepper,System sys,State & s)
```

AST · строки 53–55

```
54 Инициализирует — : const_step_iterator_impl< iterator_type , Stepper , System , State , detail::ode_state_iterator_tag , StepperTag >( stepper , sys , s )
55 Пустое тело функции.
```

<a id="sym-1707092"></a>

## boost::numeric::odeint::make_const_step_iterator_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/const_step_iterator.hpp, строка 61 · function

```
const_step_iterator<Stepper,System,State> boost::numeric::odeint::make_const_step_iterator_begin(Stepper stepper,System system,State & x,typename traits::time_type<Stepper>::type t_start,typename traits::time_type<Stepper>::type t_end,typename traits::time_type<Stepper>::type dt)
```

AST · строки 61–70

```
69 Возвращает const_step_iterator< Stepper , System , State >( stepper , system , x , t_start , t_end , dt )
```

<a id="sym-1707093"></a>

## boost::numeric::odeint::make_const_step_iterator_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/const_step_iterator.hpp, строка 73 · function

```
const_step_iterator<Stepper,System,State> boost::numeric::odeint::make_const_step_iterator_end(Stepper stepper,System system,State & x)
```

AST · строки 73–79

```
78 Возвращает const_step_iterator< Stepper , System , State >( stepper , system , x )
```

<a id="sym-1707094"></a>

## boost::numeric::odeint::make_const_step_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/const_step_iterator.hpp, строка 83 · function

```
std::pair<const_step_iterator<Stepper,System,State>,const_step_iterator<Stepper,System,State>> boost::numeric::odeint::make_const_step_range(Stepper stepper,System system,State & x,typename traits::time_type<Stepper>::type t_start,typename traits::time_type<Stepper>::type t_end,typename traits::time_type<Stepper>::type dt)
```

AST · строки 83–95

```
91 Возвращает std::make_pair( const_step_iterator< Stepper , System , State >( stepper , system , x , t_start , t_end , dt ) , const_step_iterator< Stepper , System , State >( stepper , system , x ) )
```

<a id="sym-1707095"></a>

## boost::numeric::odeint::const_step_time_iterator::const_step_time_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/const_step_time_iterator.hpp, строка 46 · function

```
boost::numeric::odeint::const_step_time_iterator::const_step_time_iterator(Stepper stepper,System sys,State & s,time_type t_start,time_type t_end,time_type dt)
```

AST · строки 46–48

```
47 Инициализирует — : const_step_iterator_impl< iterator_type , Stepper , System , State , detail::ode_state_time_iterator_tag , StepperTag >( stepper , sys , s , t_start , t_end , dt )
48 Пустое тело функции.
```

<a id="sym-1707096"></a>

## boost::numeric::odeint::const_step_time_iterator::const_step_time_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/const_step_time_iterator.hpp, строка 50 · function

```
boost::numeric::odeint::const_step_time_iterator::const_step_time_iterator(Stepper stepper,System sys,State & s)
```

AST · строки 50–52

```
51 Инициализирует — : const_step_iterator_impl< iterator_type , Stepper , System , State , detail::ode_state_time_iterator_tag , StepperTag >( stepper , sys , s )
52 Пустое тело функции.
```

<a id="sym-1707097"></a>

## boost::numeric::odeint::make_const_step_time_iterator_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/const_step_time_iterator.hpp, строка 56 · function

```
const_step_time_iterator<Stepper,System,State> boost::numeric::odeint::make_const_step_time_iterator_begin(Stepper stepper,System system,State & x,typename traits::time_type<Stepper>::type t_start,typename traits::time_type<Stepper>::type t_end,typename traits::time_type<Stepper>::type dt)
```

AST · строки 56–65

```
64 Возвращает const_step_time_iterator< Stepper , System , State >( stepper , system , x , t_start , t_end , dt )
```

<a id="sym-1707098"></a>

## boost::numeric::odeint::make_const_step_time_iterator_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/const_step_time_iterator.hpp, строка 68 · function

```
const_step_time_iterator<Stepper,System,State> boost::numeric::odeint::make_const_step_time_iterator_end(Stepper stepper,System system,State & x)
```

AST · строки 68–74

```
73 Возвращает const_step_time_iterator< Stepper , System , State >( stepper , system , x )
```

<a id="sym-1707099"></a>

## boost::numeric::odeint::make_const_step_time_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/const_step_time_iterator.hpp, строка 79 · function

```
std::pair<const_step_time_iterator<Stepper,System,State>,const_step_time_iterator<Stepper,System,State>> boost::numeric::odeint::make_const_step_time_range(Stepper stepper,System system,State & x,typename traits::time_type<Stepper>::type t_start,typename traits::time_type<Stepper>::type t_end,typename traits::time_type<Stepper>::type dt)
```

AST · строки 79–90

```
87 Возвращает std::make_pair( const_step_time_iterator< Stepper , System , State >( stepper , system , x , t_start , t_end , dt ) , const_step_time_iterator< Stepper , System , State >( stepper , system , x ) )
```

<a id="sym-1707100"></a>

## boost::numeric::odeint::detail::ode_iterator_base::ode_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/detail/ode_iterator_base.hpp, строка 60 · function

```
boost::numeric::odeint::detail::ode_iterator_base::ode_iterator_base(stepper_type stepper,system_type sys,time_type t,time_type dt)
```

AST · строки 60–63

```
61 Инициализирует — : m_stepper( stepper ) , m_system( sys ) , m_t( t ) , m_dt( dt ) , m_at_end( false )
63 Пустое тело функции.
```

<a id="sym-1707101"></a>

## boost::numeric::odeint::detail::ode_iterator_base::ode_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/detail/ode_iterator_base.hpp, строка 65 · function

```
boost::numeric::odeint::detail::ode_iterator_base::ode_iterator_base(stepper_type stepper,system_type sys)
```

AST · строки 65–68

```
66 Инициализирует — : m_stepper( stepper ) , m_system( sys ) , m_t() , m_dt() , m_at_end( true )
68 Пустое тело функции.
```

<a id="sym-1707102"></a>

## boost::numeric::odeint::detail::ode_iterator_base::same

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/detail/ode_iterator_base.hpp, строка 71 · function

```
bool boost::numeric::odeint::detail::ode_iterator_base::same(const ode_iterator_base & iter) const
```

AST · строки 71–80

```
73 Возвращает ( //( static_cast<Iterator>(*this).get_state() == // static_cast<Iterator>(iter).get_state ) && ( m_t == iter.m_t ) && ( m_dt == iter.m_dt ) && ( m_at_end == iter.m_at_end ) )
```

<a id="sym-1707103"></a>

## boost::numeric::odeint::detail::ode_iterator_base::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/detail/ode_iterator_base.hpp, строка 87 · function

```
bool boost::numeric::odeint::detail::ode_iterator_base::equal(ode_iterator_base const & other) const
```

AST · строки 87–97

```
89 Если ( m_at_end == other.m_at_end )
91   Возвращает true
93 Иначе
95   Возвращает false
```

<a id="sym-1707104"></a>

## boost::numeric::odeint::detail::ode_iterator_base::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/detail/ode_iterator_base.hpp, строка 99 · function

```
const state_type & boost::numeric::odeint::detail::ode_iterator_base::dereference() const
```

Границы Ctags · строки 99–102

```
101 Возвращает static_cast<const Iterator*>(this)->get_state()
```

<a id="sym-1707105"></a>

## boost::numeric::odeint::detail::ode_iterator_base::ode_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/detail/ode_iterator_base.hpp, строка 138 · function

```
boost::numeric::odeint::detail::ode_iterator_base::ode_iterator_base(stepper_type stepper,system_type sys,time_type t,time_type dt)
```

AST · строки 138–142

```
140 Инициализирует — : m_stepper( stepper ) , m_system( sys ) , m_t( t ) , m_dt( dt ) , m_at_end( false )
142 Пустое тело функции.
```

<a id="sym-1707106"></a>

## boost::numeric::odeint::detail::ode_iterator_base::ode_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/detail/ode_iterator_base.hpp, строка 144 · function

```
boost::numeric::odeint::detail::ode_iterator_base::ode_iterator_base(stepper_type stepper,system_type sys)
```

AST · строки 144–146

```
145 Инициализирует — : m_stepper( stepper ) , m_system( sys ) , m_at_end( true )
146 Пустое тело функции.
```

<a id="sym-1707107"></a>

## boost::numeric::odeint::detail::ode_iterator_base::same

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/detail/ode_iterator_base.hpp, строка 148 · function

```
bool boost::numeric::odeint::detail::ode_iterator_base::same(ode_iterator_base const & iter)
```

AST · строки 148–157

```
150 Возвращает ( //( static_cast<Iterator>(*this).get_state() == // static_cast<Iterator>(iter).get_state ) && ( m_t == iter.m_t ) && ( m_dt == iter.m_dt ) && ( m_at_end == iter.m_at_end ) )
```

<a id="sym-1707108"></a>

## boost::numeric::odeint::detail::ode_iterator_base::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/detail/ode_iterator_base.hpp, строка 164 · function

```
bool boost::numeric::odeint::detail::ode_iterator_base::equal(ode_iterator_base const & other) const
```

AST · строки 164–174

```
166 Если ( m_at_end == other.m_at_end )
168   Возвращает true
170 Иначе
172   Возвращает false
```

<a id="sym-1707109"></a>

## boost::numeric::odeint::detail::ode_iterator_base::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/detail/ode_iterator_base.hpp, строка 176 · function

```
std::pair<const state_type &,const time_type &> boost::numeric::odeint::detail::ode_iterator_base::dereference() const
```

AST · строки 176–180

```
178 Возвращает std::pair< const state_type & , const time_type & >( static_cast<const Iterator*>(this)->get_state() , m_t )
```

<a id="sym-1707110"></a>

## boost::numeric::odeint::adaptive_iterator_impl::adaptive_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/adaptive_iterator_impl.hpp, строка 80 · function

```
boost::numeric::odeint::adaptive_iterator_impl::adaptive_iterator_impl(stepper_type stepper,system_type sys,state_type & s,time_type t,time_type t_end,time_type dt)
```

AST · строки 80–85

```
81 Инициализирует — : base_type( stepper , sys , t , dt ) , m_t_end( t_end ) , m_state( &s )
83 Если ( detail::less_with_sign( this->m_t_end , this->m_t , this->m_dt ) )
84   Записывает в this->m_at_end значение true
```

<a id="sym-1707111"></a>

## boost::numeric::odeint::adaptive_iterator_impl::adaptive_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/adaptive_iterator_impl.hpp, строка 94 · function

```
boost::numeric::odeint::adaptive_iterator_impl::adaptive_iterator_impl(stepper_type stepper,system_type sys,state_type & s)
```

AST · строки 94–95

```
95 Инициализирует — : base_type( stepper , sys ) , m_state( &s )
95 Пустое тело функции.
```

<a id="sym-1707112"></a>

## boost::numeric::odeint::adaptive_iterator_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/adaptive_iterator_impl.hpp, строка 101 · function

```
void boost::numeric::odeint::adaptive_iterator_impl::increment()
```

AST · строки 101–128

```
103 Если ( detail::less_with_sign( this->m_t , this->m_t_end , this->m_dt) )
105   Если ( detail::less_with_sign( this->m_t_end , static_cast<time_type>(this->m_t + this->m_dt) , this->m_dt ) )
109     Записывает в this->m_dt значение this->m_t_end - this->m_t
111   Объявляет — unwrapped_stepper_type &stepper = this->m_stepper;
112   Объявляет — const size_t max_attempts = 1000;
113   Объявляет — size_t trials = 0;
114   Объявляет — controlled_step_result res = success;
115   Тело цикла — do
117     Записывает в res значение stepper.try_step( this->m_system , *( this->m_state ) , this->m_t , this->m_dt )
118     Операция — ++trials
115   Условие продолжения — ( ( res == fail ) && ( trials < max_attempts ) )
121   Если ( trials == max_attempts )
123     Вызывает BOOST_THROW_EXCEPTION( std::overflow_error( "Adaptive iterator : Maximal number of iterations reached. A step size could not be found." ))
125 Иначе
126   Записывает в this->m_at_end значение true
```

<a id="sym-1707113"></a>

## boost::numeric::odeint::adaptive_iterator_impl::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/adaptive_iterator_impl.hpp, строка 130 · function

```
const state_type & boost::numeric::odeint::adaptive_iterator_impl::get_state() const
```

Границы Ctags · строки 130–133

```
132 Возвращает *this->m_state
```

<a id="sym-1707114"></a>

## boost::numeric::odeint::adaptive_iterator_impl::adaptive_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/adaptive_iterator_impl.hpp, строка 187 · function

```
boost::numeric::odeint::adaptive_iterator_impl::adaptive_iterator_impl(stepper_type stepper,system_type sys,state_type & s,time_type t,time_type t_end,time_type dt)
```

AST · строки 187–197

```
188 Инициализирует — : base_type( stepper , sys , t , dt ) , m_t_end( t_end )
190 Если ( detail::less_eq_with_sign( this->m_t , this->m_t_end , this->m_dt ) )
192   Объявляет — unwrapped_stepper_type &st = this->m_stepper;
193   Вызывает st.initialize( s , this->m_t , this->m_dt )
194 Иначе
195   Записывает в this->m_at_end значение true
```

<a id="sym-1707115"></a>

## boost::numeric::odeint::adaptive_iterator_impl::adaptive_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/adaptive_iterator_impl.hpp, строка 206 · function

```
boost::numeric::odeint::adaptive_iterator_impl::adaptive_iterator_impl(stepper_type stepper,system_type sys,state_type &)
```

AST · строки 206–207

```
207 Инициализирует — : base_type( stepper , sys )
207 Пустое тело функции.
```

<a id="sym-1707116"></a>

## boost::numeric::odeint::adaptive_iterator_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/adaptive_iterator_impl.hpp, строка 213 · function

```
void boost::numeric::odeint::adaptive_iterator_impl::increment()
```

AST · строки 213–233

```
215 Объявляет — unwrapped_stepper_type &stepper = this->m_stepper;
216 Если ( detail::less_with_sign( this->m_t , this->m_t_end , stepper.current_time_step() ) )
220   Если ( detail::less_with_sign( this->m_t_end , static_cast<time_type>(this->m_t + stepper.current_time_step()) , stepper.current_time_step() ) )
225     Вызывает stepper.initialize( stepper.current_state() , stepper.current_time() , static_cast<time_type>(this->m_t_end-this->m_t) )
228   Вызывает stepper.do_step( this->m_system )
229   Записывает в this->m_t значение stepper.current_time()
230 Иначе
231   Записывает в this->m_at_end значение true
```

<a id="sym-1707117"></a>

## boost::numeric::odeint::adaptive_iterator_impl::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/adaptive_iterator_impl.hpp, строка 236 · function

```
const state_type & boost::numeric::odeint::adaptive_iterator_impl::get_state() const
```

Границы Ctags · строки 236–240

```
238 Объявляет — const unwrapped_stepper_type &stepper = this->m_stepper;
239 Возвращает stepper.current_state()
```

<a id="sym-1707118"></a>

## boost::numeric::odeint::const_step_iterator_impl::const_step_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/const_step_iterator_impl.hpp, строка 66 · function

```
boost::numeric::odeint::const_step_iterator_impl::const_step_iterator_impl(stepper_type stepper,system_type sys,state_type & s,time_type t,time_type t_end,time_type dt)
```

AST · строки 66–71

```
67 Инициализирует — : base_type( stepper , sys , t , dt ) , m_t_start( t ) , m_t_end( t_end ) , m_state( &s ) , m_step( 0 )
69 Если ( detail::less_with_sign( this->m_t_end , this->m_t , this->m_dt ) )
70   Записывает в this->m_at_end значение true
```

<a id="sym-1707119"></a>

## boost::numeric::odeint::const_step_iterator_impl::const_step_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/const_step_iterator_impl.hpp, строка 80 · function

```
boost::numeric::odeint::const_step_iterator_impl::const_step_iterator_impl(stepper_type stepper,system_type sys,state_type &)
```

AST · строки 80–81

```
81 Инициализирует — : base_type( stepper , sys )
81 Пустое тело функции.
```

<a id="sym-1707120"></a>

## boost::numeric::odeint::const_step_iterator_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/const_step_iterator_impl.hpp, строка 87 · function

```
void boost::numeric::odeint::const_step_iterator_impl::increment()
```

AST · строки 87–100

```
89 Если ( detail::less_eq_with_sign( static_cast<time_type>(this->m_t+this->m_dt) , this->m_t_end , this->m_dt ) )
92   Объявляет — unwrapped_stepper_type &stepper = this->m_stepper;
93   Вызывает stepper.do_step( this->m_system , *this->m_state , this->m_t , this->m_dt )
95   Операция — this->m_step++
96   Записывает в this->m_t значение this->m_t_start + static_cast< typename unit_value_type<time_type>::type >(this->m_step)*this->m_dt
97 Иначе
98   Записывает в this->m_at_end значение true
```

<a id="sym-1707121"></a>

## boost::numeric::odeint::const_step_iterator_impl::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/const_step_iterator_impl.hpp, строка 103 · function

```
const state_type & boost::numeric::odeint::const_step_iterator_impl::get_state() const
```

Границы Ctags · строки 103–106

```
105 Возвращает *m_state
```

<a id="sym-1707122"></a>

## boost::numeric::odeint::const_step_iterator_impl::const_step_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/const_step_iterator_impl.hpp, строка 160 · function

```
boost::numeric::odeint::const_step_iterator_impl::const_step_iterator_impl(stepper_type stepper,system_type sys,state_type & s,time_type t,time_type t_end,time_type dt)
```

AST · строки 160–170

```
161 Инициализирует — : base_type( stepper , sys , t , dt ) , m_t_start( t ) , m_t_end( t_end ) , m_state( &s ) , m_step( 0 )
163 Если ( detail::less_eq_with_sign( this->m_t , this->m_t_end , this->m_dt ) )
165   Объявляет — unwrapped_stepper_type &st = this->m_stepper;
166   Вызывает st.initialize( * ( this->m_state ) , this->m_t , this->m_dt )
167 Иначе
168   Записывает в this->m_at_end значение true
```

<a id="sym-1707123"></a>

## boost::numeric::odeint::const_step_iterator_impl::const_step_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/const_step_iterator_impl.hpp, строка 179 · function

```
boost::numeric::odeint::const_step_iterator_impl::const_step_iterator_impl(stepper_type stepper,system_type sys,state_type & s)
```

AST · строки 179–182

```
180 Инициализирует — : base_type( stepper , sys ) , m_state( &s )
181 Пустое тело функции.
```

<a id="sym-1707124"></a>

## boost::numeric::odeint::const_step_iterator_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/const_step_iterator_impl.hpp, строка 190 · function

```
void boost::numeric::odeint::const_step_iterator_impl::increment(void)
```

AST · строки 190–208

```
192 Если ( detail::less_eq_with_sign( static_cast<time_type>(this->m_t+this->m_dt) , this->m_t_end , this->m_dt ) )
195   Объявляет — unwrapped_stepper_type &stepper = this->m_stepper;
197   Операция — this->m_step++
198   Записывает в this->m_t значение this->m_t_start + static_cast< typename unit_value_type<time_type>::type >(this->m_step)*this->m_dt
199   Цикл с условием — while( detail::less_with_sign( stepper.current_time() , this->m_t , stepper.current_time_step() ) )
202     Вызывает stepper.do_step( this->m_system )
204   Вызывает stepper.calc_state( this->m_t , *( this->m_state ) )
205 Иначе
206   Записывает в this->m_at_end значение true
```

<a id="sym-1707125"></a>

## boost::numeric::odeint::const_step_iterator_impl::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/const_step_iterator_impl.hpp, строка 211 · function

```
const state_type & boost::numeric::odeint::const_step_iterator_impl::get_state() const
```

Границы Ctags · строки 211–214

```
213 Возвращает *m_state
```

<a id="sym-1707126"></a>

## boost::numeric::odeint::n_step_iterator_impl::n_step_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/n_step_iterator_impl.hpp, строка 77 · function

```
boost::numeric::odeint::n_step_iterator_impl::n_step_iterator_impl(stepper_type stepper,system_type sys,state_type & s,time_type t,time_type dt,size_t num_of_steps)
```

AST · строки 77–81

```
79 Инициализирует — : base_type( stepper , sys , t , dt ) , m_t_start( t ) , m_state( &s ) , m_steps(num_of_steps) , m_step( 0 )
81 Пустое тело функции.
```

<a id="sym-1707127"></a>

## boost::numeric::odeint::n_step_iterator_impl::n_step_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/n_step_iterator_impl.hpp, строка 90 · function

```
boost::numeric::odeint::n_step_iterator_impl::n_step_iterator_impl(stepper_type stepper,system_type sys,state_type & s)
```

AST · строки 90–91

```
91 Инициализирует — : base_type( stepper , sys ) , m_state( &s )
91 Пустое тело функции.
```

<a id="sym-1707128"></a>

## boost::numeric::odeint::n_step_iterator_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/n_step_iterator_impl.hpp, строка 97 · function

```
void boost::numeric::odeint::n_step_iterator_impl::increment()
```

AST · строки 97–110

```
99 Если ( this->m_step < this->m_steps )
101   Объявляет — unwrapped_stepper_type &stepper = this->m_stepper;
102   Вызывает stepper.do_step( this->m_system , *this->m_state , this->m_t , this->m_dt )
104   Операция — this->m_step++
105   Записывает в this->m_t значение this->m_t_start + static_cast< typename unit_value_type<time_type>::type >(this->m_step)*this->m_dt
106 Иначе
107   Записывает в this->m_at_end значение true
```

<a id="sym-1707129"></a>

## boost::numeric::odeint::n_step_iterator_impl::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/n_step_iterator_impl.hpp, строка 113 · function

```
const state_type & boost::numeric::odeint::n_step_iterator_impl::get_state() const
```

Границы Ctags · строки 113–116

```
115 Возвращает *m_state
```

<a id="sym-1707130"></a>

## boost::numeric::odeint::n_step_iterator_impl::n_step_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/n_step_iterator_impl.hpp, строка 173 · function

```
boost::numeric::odeint::n_step_iterator_impl::n_step_iterator_impl(stepper_type stepper,system_type sys,state_type & s,time_type t,time_type dt,size_t num_of_steps)
```

AST · строки 173–180

```
175 Инициализирует — : base_type( stepper , sys , t , dt ) , m_t_start( t ) , m_state( &s ) , m_steps( num_of_steps ) , m_step( 0 )
178 Объявляет — unwrapped_stepper_type &st = this->m_stepper;
179 Вызывает st.initialize( * ( this->m_state ) , this->m_t , this->m_dt )
```

<a id="sym-1707131"></a>

## boost::numeric::odeint::n_step_iterator_impl::n_step_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/n_step_iterator_impl.hpp, строка 189 · function

```
boost::numeric::odeint::n_step_iterator_impl::n_step_iterator_impl(stepper_type stepper,system_type sys,state_type & s)
```

AST · строки 189–192

```
190 Инициализирует — : base_type( stepper , sys ) , m_state( &s )
191 Пустое тело функции.
```

<a id="sym-1707132"></a>

## boost::numeric::odeint::n_step_iterator_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/n_step_iterator_impl.hpp, строка 200 · function

```
void boost::numeric::odeint::n_step_iterator_impl::increment(void)
```

AST · строки 200–217

```
202 Если ( this->m_step < this->m_steps )
204   Объявляет — unwrapped_stepper_type &stepper = this->m_stepper;
206   Операция — this->m_step++
207   Записывает в this->m_t значение this->m_t_start + static_cast< typename unit_value_type<time_type>::type >(this->m_step)*this->m_dt
208   Цикл с условием — while( detail::less_with_sign( stepper.current_time() , this->m_t , stepper.current_time_step() ) )
211     Вызывает stepper.do_step( this->m_system )
213   Вызывает stepper.calc_state( this->m_t , *( this->m_state ) )
214 Иначе
215   Записывает в this->m_at_end значение true
```

<a id="sym-1707133"></a>

## boost::numeric::odeint::n_step_iterator_impl::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/n_step_iterator_impl.hpp, строка 220 · function

```
const state_type & boost::numeric::odeint::n_step_iterator_impl::get_state() const
```

Границы Ctags · строки 220–223

```
222 Возвращает *m_state
```

<a id="sym-1707134"></a>

## boost::numeric::odeint::times_iterator_impl::times_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/times_iterator_impl.hpp, строка 82 · function

```
boost::numeric::odeint::times_iterator_impl::times_iterator_impl(stepper_type stepper,system_type sys,state_type & s,time_iterator_type t_start,time_iterator_type t_end,time_type dt)
```

AST · строки 82–89

```
84 Инициализирует — : base_type( stepper , sys , *t_start , dt ) , m_t_start( t_start ) , m_t_end( t_end ) , m_state( &s )
87 Если ( t_start == t_end )
88   Записывает в this->m_at_end значение true
```

<a id="sym-1707135"></a>

## boost::numeric::odeint::times_iterator_impl::times_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/times_iterator_impl.hpp, строка 98 · function

```
boost::numeric::odeint::times_iterator_impl::times_iterator_impl(stepper_type stepper,system_type sys,state_type & s)
```

AST · строки 98–99

```
99 Инициализирует — : base_type( stepper , sys ) , m_state( &s )
99 Пустое тело функции.
```

<a id="sym-1707136"></a>

## boost::numeric::odeint::times_iterator_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/times_iterator_impl.hpp, строка 105 · function

```
void boost::numeric::odeint::times_iterator_impl::increment()
```

AST · строки 105–120

```
107 Объявляет — unwrapped_stepper_type &stepper = this->m_stepper;
108 Если ( ++m_t_start != m_t_end )
110   Цикл с условием — while( detail::less_with_sign( this->m_t , static_cast<time_type>(*m_t_start) , this->m_dt ) )
112     Объявляет — const time_type current_dt = detail::min_abs( this->m_dt , static_cast<time_type>(*m_t_start) - this->m_t );
113     Вызывает stepper.do_step( this->m_system , *( this->m_state ) , this->m_t , current_dt )
114     Обновляет this->m_t операцией += с current_dt
117 Иначе
118   Записывает в this->m_at_end значение true
```

<a id="sym-1707137"></a>

## boost::numeric::odeint::times_iterator_impl::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/times_iterator_impl.hpp, строка 123 · function

```
const state_type & boost::numeric::odeint::times_iterator_impl::get_state() const
```

Границы Ctags · строки 123–126

```
125 Возвращает *m_state
```

<a id="sym-1707138"></a>

## boost::numeric::odeint::times_iterator_impl::times_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/times_iterator_impl.hpp, строка 180 · function

```
boost::numeric::odeint::times_iterator_impl::times_iterator_impl(stepper_type stepper,system_type sys,state_type & s,time_iterator_type t_start,time_iterator_type t_end,time_type dt)
```

AST · строки 180–187

```
182 Инициализирует — : base_type( stepper , sys , *t_start , dt ) , m_t_start( t_start ) , m_t_end( t_end ) , m_state( &s )
185 Если ( t_start == t_end )
186   Записывает в this->m_at_end значение true
```

<a id="sym-1707139"></a>

## boost::numeric::odeint::times_iterator_impl::times_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/times_iterator_impl.hpp, строка 196 · function

```
boost::numeric::odeint::times_iterator_impl::times_iterator_impl(stepper_type stepper,system_type sys,state_type & s)
```

AST · строки 196–197

```
197 Инициализирует — : base_type( stepper , sys ) , m_state( &s )
197 Пустое тело функции.
```

<a id="sym-1707140"></a>

## boost::numeric::odeint::times_iterator_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/times_iterator_impl.hpp, строка 203 · function

```
void boost::numeric::odeint::times_iterator_impl::increment()
```

AST · строки 203–222

```
205 Если ( ++m_t_start != m_t_end )
207   Цикл с условием — while( detail::less_with_sign( this->m_t , static_cast<time_type>(*m_t_start) , this->m_dt ) )
209     Если ( detail::less_with_sign( static_cast<time_type>(*m_t_start) - this->m_t , this->m_dt , this->m_dt ) )
212       Объявляет — time_type current_dt = static_cast<time_type>(*m_t_start) - this->m_t;
213       Вызывает step_loop( current_dt )
214     Иначе
215       Вызывает step_loop( this->m_dt )
219 Иначе
220   Записывает в this->m_at_end значение true
```

<a id="sym-1707141"></a>

## boost::numeric::odeint::times_iterator_impl::step_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/times_iterator_impl.hpp, строка 225 · function

```
void boost::numeric::odeint::times_iterator_impl::step_loop(time_type & dt)
```

AST · строки 225–241

```
227 Объявляет — unwrapped_stepper_type &stepper = this->m_stepper;
228 Объявляет — const size_t max_attempts = 1000;
229 Объявляет — size_t trials = 0;
230 Объявляет — controlled_step_result res = success;
231 Тело цикла — do
233   Записывает в res значение stepper.try_step( this->m_system , *( this->m_state ) , this->m_t , dt )
234   Операция — ++trials
231 Условие продолжения — ( ( res == fail ) && ( trials < max_attempts ) )
237 Если ( trials == max_attempts )
239   Вызывает BOOST_THROW_EXCEPTION( std::overflow_error( "Adaptive iterator : Maximal number of iterations reached. A step size could not be found." ) )
```

<a id="sym-1707142"></a>

## boost::numeric::odeint::times_iterator_impl::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/times_iterator_impl.hpp, строка 244 · function

```
const state_type & boost::numeric::odeint::times_iterator_impl::get_state() const
```

Границы Ctags · строки 244–247

```
246 Возвращает *m_state
```

<a id="sym-1707143"></a>

## boost::numeric::odeint::times_iterator_impl::times_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/times_iterator_impl.hpp, строка 300 · function

```
boost::numeric::odeint::times_iterator_impl::times_iterator_impl(stepper_type stepper,system_type sys,state_type & s,time_iterator_type t_start,time_iterator_type t_end,time_type dt)
```

AST · строки 300–313

```
302 Инициализирует — : base_type( stepper , sys , *t_start , dt ) , m_t_start( t_start ) , m_t_end( t_end ) , m_final_time( *(t_end-1) ) , m_state( &s )
306 Если ( t_start != t_end )
308   Объявляет — unwrapped_stepper_type &st = this->m_stepper;
309   Вызывает st.initialize( *( this->m_state ) , this->m_t , this->m_dt )
310 Иначе
311   Записывает в this->m_at_end значение true
```

<a id="sym-1707144"></a>

## boost::numeric::odeint::times_iterator_impl::times_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/times_iterator_impl.hpp, строка 322 · function

```
boost::numeric::odeint::times_iterator_impl::times_iterator_impl(stepper_type stepper,system_type sys,state_type & s)
```

AST · строки 322–323

```
323 Инициализирует — : base_type( stepper , sys ) , m_state( &s )
323 Пустое тело функции.
```

<a id="sym-1707145"></a>

## boost::numeric::odeint::times_iterator_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/times_iterator_impl.hpp, строка 329 · function

```
void boost::numeric::odeint::times_iterator_impl::increment()
```

AST · строки 329–348

```
331 Объявляет — unwrapped_stepper_type &st = this->m_stepper;
332 Если ( ++m_t_start != m_t_end )
334   Записывает в this->m_t значение static_cast<time_type>(*m_t_start)
335   Цикл с условием — while( detail::less_with_sign( st.current_time() , this->m_t , this->m_dt ) )
338     Если ( detail::less_with_sign( m_final_time-st.current_time() , st.current_time_step() , st.current_time_step() ) )
340       Вызывает st.initialize( st.current_state() , st.current_time() , m_final_time-st.current_time() )
342     Вызывает st.do_step( this->m_system )
344   Вызывает st.calc_state( this->m_t , *( this->m_state ) )
345 Иначе
346   Записывает в this->m_at_end значение true
```

<a id="sym-1707146"></a>

## boost::numeric::odeint::times_iterator_impl::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/impl/times_iterator_impl.hpp, строка 351 · function

```
const state_type & boost::numeric::odeint::times_iterator_impl::get_state() const
```

Границы Ctags · строки 351–354

```
353 Возвращает *m_state
```

<a id="sym-1707147"></a>

## boost::numeric::odeint::detail::obs_caller::obs_caller

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/functors.hpp, строка 35 · function

```
boost::numeric::odeint::detail::obs_caller::obs_caller(size_t & m,Observer & obs)
```

AST · строки 35–35

```
35 Инициализирует — : m_n(m) , m_obs( obs )
35 Пустое тело функции.
```

<a id="sym-1707148"></a>

## boost::numeric::odeint::detail::obs_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/functors.hpp, строка 38 · function

```
void boost::numeric::odeint::detail::obs_caller::operator ()(std::pair<const State &,const Time &> x)
```

AST · строки 38–44

```
40 Операция — typedef typename odeint::unwrap_reference< Observer >::type observer_type;
41 Объявляет — observer_type &obs = m_obs;
42 Вызывает obs( x.first , x.second )
43 Операция — m_n++
```

<a id="sym-1707149"></a>

## boost::numeric::odeint::detail::obs_caller_time::obs_caller_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/functors.hpp, строка 53 · function

```
boost::numeric::odeint::detail::obs_caller_time::obs_caller_time(Time & t,Observer & obs)
```

AST · строки 53–53

```
53 Инициализирует — : m_t(t) , m_obs( obs )
53 Пустое тело функции.
```

<a id="sym-1707150"></a>

## boost::numeric::odeint::detail::obs_caller_time::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/functors.hpp, строка 56 · function

```
void boost::numeric::odeint::detail::obs_caller_time::operator ()(std::pair<const State &,const Time &> x)
```

AST · строки 56–62

```
58 Операция — typedef typename odeint::unwrap_reference< Observer >::type observer_type;
59 Объявляет — observer_type &obs = m_obs;
60 Вызывает obs( x.first , x.second )
61 Записывает в m_t значение x.second
```

<a id="sym-1707151"></a>

## boost::numeric::odeint::detail::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/integrate_adaptive.hpp, строка 41 · prototype

```
size_t boost::numeric::odeint::detail::integrate_const(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer,stepper_tag)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1708.md#sym-1707033) · [вариант 2](symbols-1708.md#sym-1707156)

Комментарий исходника

```
forward declaration
```

<a id="sym-1707152"></a>

## boost::numeric::odeint::detail::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/integrate_adaptive.hpp, строка 50 · function

```
size_t boost::numeric::odeint::detail::integrate_adaptive(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer,stepper_tag)
```

AST · строки 50–69

```
56 Объявляет — size_t steps = detail::integrate_const( stepper , system , start_state , start_time , end_time , dt , observer , stepper_tag() );
58 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
59 Объявляет — typename odeint::unwrap_reference< Stepper >::type &st = stepper;
61 Объявляет — Time end = start_time + dt*steps;
62 Если ( less_with_sign( end , end_time , dt ) )
64   Вызывает st.do_step( system , start_state , end , end_time - end )
65   Операция — steps++
66   Вызывает obs( start_state , end_time )
68 Возвращает steps
```

<a id="sym-1707153"></a>

## boost::numeric::odeint::detail::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/integrate_adaptive.hpp, строка 76 · function

```
size_t boost::numeric::odeint::detail::integrate_adaptive(Stepper stepper,System system,State & start_state,Time & start_time,Time end_time,Time & dt,Observer observer,controlled_stepper_tag)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_NUMERIC_ODEINT_INTEGRATE_DETAIL_INTEGRATE_ADAPTIVE_HPP_INCLUDED
```

AST · строки 76–89

```
82 Объявляет — size_t obs_calls = 0;
84 Вызывает boost::for_each( make_adaptive_time_range( stepper , system , start_state , start_time , end_time , dt ) , obs_caller< Observer >( obs_calls , observer ) )
88 Возвращает obs_calls-1
```

<a id="sym-1707154"></a>

## boost::numeric::odeint::detail::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/integrate_adaptive.hpp, строка 98 · function

```
size_t boost::numeric::odeint::detail::integrate_adaptive(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer,dense_output_stepper_tag)
```

AST · строки 98–110

```
103 Объявляет — size_t obs_calls = 0;
105 Вызывает boost::for_each( make_adaptive_time_range( stepper , system , start_state , start_time , end_time , dt ) , obs_caller< Observer >( obs_calls , observer ) )
109 Возвращает obs_calls-1
```

<a id="sym-1707155"></a>

## boost::numeric::odeint::detail::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/integrate_const.hpp, строка 37 · prototype

```
size_t boost::numeric::odeint::detail::integrate_adaptive(Stepper stepper,System system,State & start_state,Time & start_time,Time end_time,Time & dt,Observer observer,controlled_stepper_tag)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1708.md#sym-1707030) · [вариант 2](symbols-1708.md#sym-1707153)

Комментарий исходника

```
forward declaration
```

<a id="sym-1707156"></a>

## boost::numeric::odeint::detail::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/integrate_const.hpp, строка 45 · function

```
size_t boost::numeric::odeint::detail::integrate_const(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer,stepper_tag)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_NUMERIC_ODEINT_INTEGRATE_DETAIL_INTEGRATE_CONST_HPP_INCLUDED
```

AST · строки 45–60

```
51 Объявляет — size_t obs_calls = 0;
53 Вызывает boost::for_each( make_const_step_time_range( stepper , system , start_state , start_time , end_time , dt ) , // should we use traits<Stepper>::state_type here instead of State? NO! obs_caller< Observer >( obs_calls , observer ) )
59 Возвращает obs_calls-1
```

<a id="sym-1707157"></a>

## boost::numeric::odeint::detail::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/integrate_const.hpp, строка 65 · function

```
size_t boost::numeric::odeint::detail::integrate_const(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer,controlled_stepper_tag)
```

AST · строки 65–90

```
71 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
73 Объявляет — Time time = start_time;
74 Объявляет — const Time time_step = dt;
75 Объявляет — int step = 0;
77 Цикл с условием — while( less_eq_with_sign( static_cast<Time>(time+time_step) , end_time , dt ) )
79   Вызывает obs( start_state , time )
80   Вызывает detail::integrate_adaptive( stepper , system , start_state , time , time+time_step , dt , null_observer() , controlled_stepper_tag() )
84   Операция — ++step
85   Записывает в time значение start_time + static_cast< typename unit_value_type<Time>::type >(step) * time_step
87 Вызывает obs( start_state , time )
89 Возвращает step
```

<a id="sym-1707158"></a>

## boost::numeric::odeint::detail::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/integrate_const.hpp, строка 94 · function

```
size_t boost::numeric::odeint::detail::integrate_const(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer,dense_output_stepper_tag)
```

AST · строки 94–106

```
100 Объявляет — size_t obs_calls = 0;
102 Вызывает boost::for_each( make_const_step_time_range( stepper , system , start_state , start_time , end_time , dt ) , obs_caller< Observer >( obs_calls , observer ) )
105 Возвращает obs_calls-1
```

<a id="sym-1707159"></a>

## boost::numeric::odeint::detail::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/integrate_n_steps.hpp, строка 36 · prototype

```
size_t boost::numeric::odeint::detail::integrate_adaptive(Stepper stepper,System system,State & start_state,Time & start_time,Time end_time,Time & dt,Observer observer,controlled_stepper_tag)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1708.md#sym-1707030) · [вариант 2](symbols-1708.md#sym-1707153)

Комментарий исходника

```
forward declaration
```

<a id="sym-1707160"></a>

## boost::numeric::odeint::detail::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/integrate_n_steps.hpp, строка 45 · function

```
Time boost::numeric::odeint::detail::integrate_n_steps(Stepper stepper,System system,State & start_state,Time start_time,Time dt,size_t num_of_steps,Observer observer,stepper_tag)
```

AST · строки 45–56

```
51 Объявляет — Time t = start_time;
52 Вызывает boost::for_each( make_n_step_time_range( stepper , system , start_state , start_time , dt , num_of_steps ) , obs_caller_time< Observer , Time >( t , observer ) )
55 Возвращает t
```

<a id="sym-1707161"></a>

## boost::numeric::odeint::detail::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/integrate_n_steps.hpp, строка 61 · function

```
Time boost::numeric::odeint::detail::integrate_n_steps(Stepper stepper,System system,State & start_state,Time start_time,Time dt,size_t num_of_steps,Observer observer,controlled_stepper_tag)
```

AST · строки 61–83

```
66 Объявляет — typename odeint::unwrap_reference< Observer >::type &obs = observer;
68 Объявляет — Time time = start_time;
69 Объявляет — Time time_step = dt;
71 Цикл — for( size_t step = 0; step < num_of_steps ; ++step )
73   Вызывает obs( start_state , time )
74   Вызывает detail::integrate_adaptive( stepper , system , start_state , time , static_cast<Time>(time+time_step) , dt , null_observer() , controlled_stepper_tag() )
78   Записывает в time значение start_time + static_cast< typename unit_value_type<Time>::type >(step+1) * time_step
80 Вызывает obs( start_state , time )
82 Возвращает time
```

<a id="sym-1707162"></a>

## boost::numeric::odeint::detail::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/integrate_n_steps.hpp, строка 88 · function

```
Time boost::numeric::odeint::detail::integrate_n_steps(Stepper stepper,System system,State & start_state,Time start_time,Time dt,size_t num_of_steps,Observer observer,dense_output_stepper_tag)
```

AST · строки 88–99

```
94 Объявляет — Time t = start_time;
95 Вызывает boost::for_each( make_n_step_time_range( stepper , system , start_state , start_time , dt , num_of_steps ) , obs_caller_time< Observer , Time >( t , observer ) )
98 Возвращает t
```

<a id="sym-1707163"></a>

## boost::numeric::odeint::detail::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/detail/integrate_times.hpp, строка 43 · function

```
size_t boost::numeric::odeint::detail::integrate_times(Stepper stepper,System system,State & start_state,TimeIterator start_time,TimeIterator end_time,Time dt,Observer observer,StepperTag)
```

AST · строки 43–58

```
49 Объявляет — size_t obs_calls = 0;
51 Вызывает boost::for_each( make_times_time_range( stepper , system , start_state , start_time , end_time , dt ) , // should we use traits<Stepper>::state_type here instead of State? NO! obs_caller< Observer >( obs_calls , observer ) )
57 Возвращает obs_calls-1
```

<a id="sym-1707164"></a>

## boost::numeric::odeint::integrate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate.hpp, строка 45 · function

```
boost::enable_if<typename has_value_type<State>::type,size_t>::type boost::numeric::odeint::integrate(System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer)
```

AST · строки 45–49

```
47 Операция — typedef controlled_runge_kutta< runge_kutta_dopri5< State , typename State::value_type , State , Time > > stepper_type;
48 Возвращает integrate_adaptive( stepper_type() , system , start_state , start_time , end_time , dt , observer )
```

<a id="sym-1707165"></a>

## boost::numeric::odeint::integrate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate.hpp, строка 57 · function

```
size_t boost::numeric::odeint::integrate(System system,State & start_state,Time start_time,Time end_time,Time dt)
```

AST · строки 57–60

```
59 Возвращает integrate( system , start_state , start_time , end_time , dt , null_observer() )
```

<a id="sym-1707166"></a>

## boost::numeric::odeint::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_adaptive.hpp, строка 34 · function

```
size_t boost::numeric::odeint::integrate_adaptive(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer)
```

AST · строки 34–51

```
39 Операция — typedef typename odeint::unwrap_reference< Stepper >::type::stepper_category stepper_category;
40 Возвращает detail::integrate_adaptive( stepper , system , start_state , start_time , end_time , dt , observer , stepper_category() )
```

<a id="sym-1707167"></a>

## boost::numeric::odeint::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_adaptive.hpp, строка 58 · function

```
size_t boost::numeric::odeint::integrate_adaptive(Stepper stepper,System system,const State & start_state,Time start_time,Time end_time,Time dt,Observer observer)
```

AST · строки 58–68

```
63 Операция — typedef typename odeint::unwrap_reference< Stepper >::type::stepper_category stepper_category;
64 Возвращает detail::integrate_adaptive( stepper , system , start_state , start_time , end_time , dt , observer , stepper_category() )
```

<a id="sym-1707168"></a>

## boost::numeric::odeint::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_adaptive.hpp, строка 77 · function

```
size_t boost::numeric::odeint::integrate_adaptive(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt)
```

AST · строки 77–82

```
81 Возвращает integrate_adaptive( stepper , system , start_state , start_time , end_time , dt , null_observer() )
```

<a id="sym-1707169"></a>

## boost::numeric::odeint::integrate_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_adaptive.hpp, строка 89 · function

```
size_t boost::numeric::odeint::integrate_adaptive(Stepper stepper,System system,const State & start_state,Time start_time,Time end_time,Time dt)
```

AST · строки 89–94

```
93 Возвращает integrate_adaptive( stepper , system , start_state , start_time , end_time , dt , null_observer() )
```

<a id="sym-1707170"></a>

## boost::numeric::odeint::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_const.hpp, строка 41 · function

```
size_t boost::numeric::odeint::integrate_const(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt,Observer observer)
```

AST с фрагментами · строки 41–62

```
47 Операция — typedef typename odeint::unwrap_reference< Stepper >::type::stepper_category stepper_category;
49 Вложенное определение — BOOST_IF_CONSTEXPR ( std::is_same< null_observer , Observer >::value )
56 Операция — else { return detail::integrate_const( stepper , system , start_state , start_time , end_time , dt , observer , stepper_category() ); }
```

<a id="sym-1707171"></a>

## boost::numeric::odeint::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_const.hpp, строка 69 · function

```
size_t boost::numeric::odeint::integrate_const(Stepper stepper,System system,const State & start_state,Time start_time,Time end_time,Time dt,Observer observer)
```

AST с фрагментами · строки 69–90

```
75 Операция — typedef typename odeint::unwrap_reference< Stepper >::type::stepper_category stepper_category;
77 Вложенное определение — BOOST_IF_CONSTEXPR ( std::is_same< null_observer , Observer >::value )
84 Операция — else { return detail::integrate_const( stepper , system , start_state , start_time , end_time , dt , observer , stepper_category() ); }
```

<a id="sym-1707172"></a>

## boost::numeric::odeint::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_const.hpp, строка 100 · function

```
size_t boost::numeric::odeint::integrate_const(Stepper stepper,System system,State & start_state,Time start_time,Time end_time,Time dt)
```

AST · строки 100–106

```
105 Возвращает integrate_const( stepper , system , start_state , start_time , end_time , dt , null_observer() )
```

<a id="sym-1707173"></a>

## boost::numeric::odeint::integrate_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_const.hpp, строка 113 · function

```
size_t boost::numeric::odeint::integrate_const(Stepper stepper,System system,const State & start_state,Time start_time,Time end_time,Time dt)
```

AST · строки 113–119

```
118 Возвращает integrate_const( stepper , system , start_state , start_time , end_time , dt , null_observer() )
```

<a id="sym-1707174"></a>

## boost::numeric::odeint::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_n_steps.hpp, строка 36 · function

```
Time boost::numeric::odeint::integrate_n_steps(Stepper stepper,System system,State & start_state,Time start_time,Time dt,size_t num_of_steps,Observer observer)
```

AST · строки 36–46

```
41 Операция — typedef typename odeint::unwrap_reference< Stepper >::type::stepper_category stepper_category;
42 Возвращает detail::integrate_n_steps( stepper , system , start_state , start_time , dt , num_of_steps , observer , stepper_category() )
```

<a id="sym-1707175"></a>

## boost::numeric::odeint::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_n_steps.hpp, строка 52 · function

```
Time boost::numeric::odeint::integrate_n_steps(Stepper stepper,System system,const State & start_state,Time start_time,Time dt,size_t num_of_steps,Observer observer)
```

AST · строки 52–62

```
57 Операция — typedef typename odeint::unwrap_reference< Stepper >::type::stepper_category stepper_category;
58 Возвращает detail::integrate_n_steps( stepper , system , start_state , start_time , dt , num_of_steps , observer , stepper_category() )
```

<a id="sym-1707176"></a>

## boost::numeric::odeint::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_n_steps.hpp, строка 69 · function

```
Time boost::numeric::odeint::integrate_n_steps(Stepper stepper,System system,State & start_state,Time start_time,Time dt,size_t num_of_steps)
```

AST · строки 69–74

```
73 Возвращает integrate_n_steps( stepper , system , start_state , start_time , dt , num_of_steps , null_observer() )
```

<a id="sym-1707177"></a>

## boost::numeric::odeint::integrate_n_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_n_steps.hpp, строка 80 · function

```
Time boost::numeric::odeint::integrate_n_steps(Stepper stepper,System system,const State & start_state,Time start_time,Time dt,size_t num_of_steps)
```

AST · строки 80–85

```
84 Возвращает integrate_n_steps( stepper , system , start_state , start_time , dt , num_of_steps , null_observer() )
```

<a id="sym-1707178"></a>

## boost::numeric::odeint::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_times.hpp, строка 36 · function

```
size_t boost::numeric::odeint::integrate_times(Stepper stepper,System system,State & start_state,TimeIterator times_start,TimeIterator times_end,Time dt,Observer observer)
```

AST · строки 36–46

```
41 Операция — typedef typename odeint::unwrap_reference< Stepper >::type::stepper_category stepper_category;
42 Возвращает detail::integrate_times( stepper , system , start_state , times_start , times_end , dt , observer , stepper_category() )
```

<a id="sym-1707179"></a>

## boost::numeric::odeint::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_times.hpp, строка 52 · function

```
size_t boost::numeric::odeint::integrate_times(Stepper stepper,System system,const State & start_state,TimeIterator times_start,TimeIterator times_end,Time dt,Observer observer)
```

AST · строки 52–62

```
57 Операция — typedef typename odeint::unwrap_reference< Stepper >::type::stepper_category stepper_category;
58 Возвращает detail::integrate_times( stepper , system , start_state , times_start , times_end , dt , observer , stepper_category() )
```

<a id="sym-1707180"></a>

## boost::numeric::odeint::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_times.hpp, строка 68 · function

```
size_t boost::numeric::odeint::integrate_times(Stepper stepper,System system,State & start_state,const TimeRange & times,Time dt,Observer observer)
```

AST · строки 68–76

```
73 Возвращает integrate_times( stepper , system , start_state , boost::begin( times ) , boost::end( times ) , dt , observer )
```

<a id="sym-1707181"></a>

## boost::numeric::odeint::integrate_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/integrate_times.hpp, строка 82 · function

```
size_t boost::numeric::odeint::integrate_times(Stepper stepper,System system,const State & start_state,const TimeRange & times,Time dt,Observer observer)
```

AST · строки 82–90

```
87 Возвращает integrate_times( stepper , system , start_state , boost::begin( times ) , boost::end( times ) , dt , observer )
```

<a id="sym-1707182"></a>

## boost::numeric::odeint::null_observer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/null_observer.hpp, строка 28 · function

```
void boost::numeric::odeint::null_observer::operator ()(const State &,Time) const
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-1707183"></a>

## boost::numeric::odeint::observer_collection::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/observer_collection.hpp, строка 36 · function

```
void boost::numeric::odeint::observer_collection::operator ()(const State & x,Time t)
```

AST · строки 36–40

```
38 Цикл — for( size_t i=0 ; i<m_observers.size() ; ++i )
39   Вызывает m_observers[i]( x , t )
```

<a id="sym-1707184"></a>

## boost::numeric::odeint::observer_collection::observers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/observer_collection.hpp, строка 42 · function

```
collection_type & boost::numeric::odeint::observer_collection::observers(void)
```

Границы Ctags · строки 42–42

```
42 Возвращает m_observers
```

<a id="sym-1707185"></a>

## boost::numeric::odeint::observer_collection::observers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/integrate/observer_collection.hpp, строка 43 · function

```
const collection_type & boost::numeric::odeint::observer_collection::observers(void) const
```

Границы Ctags · строки 43–43

```
43 Возвращает m_observers
```

<a id="sym-1707186"></a>

## boost::numeric::odeint::n_step_iterator::n_step_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/n_step_iterator.hpp, строка 49 · function

```
boost::numeric::odeint::n_step_iterator::n_step_iterator(Stepper stepper,System sys,State & s,time_type t,time_type dt,size_t num_of_steps)
```

AST · строки 49–51

```
50 Инициализирует — : n_step_iterator_impl< iterator_type , Stepper , System , State , detail::ode_state_iterator_tag , StepperTag >( stepper , sys , s , t , dt , num_of_steps )
51 Пустое тело функции.
```

<a id="sym-1707187"></a>

## boost::numeric::odeint::n_step_iterator::n_step_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/n_step_iterator.hpp, строка 53 · function

```
boost::numeric::odeint::n_step_iterator::n_step_iterator(Stepper stepper,System sys,State & s)
```

AST · строки 53–55

```
54 Инициализирует — : n_step_iterator_impl< iterator_type , Stepper , System , State , detail::ode_state_iterator_tag , StepperTag >( stepper , sys , s )
55 Пустое тело функции.
```

<a id="sym-1707188"></a>

## boost::numeric::odeint::make_n_step_iterator_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/n_step_iterator.hpp, строка 61 · function

```
n_step_iterator<Stepper,System,State> boost::numeric::odeint::make_n_step_iterator_begin(Stepper stepper,System system,State & x,typename traits::time_type<Stepper>::type t,typename traits::time_type<Stepper>::type dt,size_t num_of_steps)
```

AST · строки 61–70

```
69 Возвращает n_step_iterator< Stepper , System , State >( stepper , system , x , t , dt , num_of_steps )
```

<a id="sym-1707189"></a>

## boost::numeric::odeint::make_n_step_iterator_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/n_step_iterator.hpp, строка 73 · function

```
n_step_iterator<Stepper,System,State> boost::numeric::odeint::make_n_step_iterator_end(Stepper stepper,System system,State & x)
```

AST · строки 73–79

```
78 Возвращает n_step_iterator< Stepper , System , State >( stepper , system , x )
```

<a id="sym-1707190"></a>

## boost::numeric::odeint::make_n_step_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/n_step_iterator.hpp, строка 83 · function

```
std::pair<n_step_iterator<Stepper,System,State>,n_step_iterator<Stepper,System,State>> boost::numeric::odeint::make_n_step_range(Stepper stepper,System system,State & x,typename traits::time_type<Stepper>::type t,typename traits::time_type<Stepper>::type dt,size_t num_of_steps)
```

AST · строки 83–95

```
91 Возвращает std::make_pair( n_step_iterator< Stepper , System , State >( stepper , system , x , t , dt , num_of_steps ) , n_step_iterator< Stepper , System , State >( stepper , system , x ) )
```

<a id="sym-1707191"></a>

## boost::numeric::odeint::n_step_time_iterator::n_step_time_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/n_step_time_iterator.hpp, строка 50 · function

```
boost::numeric::odeint::n_step_time_iterator::n_step_time_iterator(Stepper stepper,System sys,State & s,time_type t,time_type dt,size_t num_of_steps)
```

AST · строки 50–52

```
51 Инициализирует — : n_step_iterator_impl< iterator_type , Stepper , System , State , detail::ode_state_time_iterator_tag , StepperTag >( stepper , sys , s , t , dt , num_of_steps )
52 Пустое тело функции.
```

<a id="sym-1707192"></a>

## boost::numeric::odeint::n_step_time_iterator::n_step_time_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/n_step_time_iterator.hpp, строка 54 · function

```
boost::numeric::odeint::n_step_time_iterator::n_step_time_iterator(Stepper stepper,System sys,State & s)
```

AST · строки 54–56

```
55 Инициализирует — : n_step_iterator_impl< iterator_type , Stepper , System , State , detail::ode_state_time_iterator_tag , StepperTag >( stepper , sys , s )
56 Пустое тело функции.
```

<a id="sym-1707193"></a>

## boost::numeric::odeint::make_n_step_time_iterator_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/n_step_time_iterator.hpp, строка 62 · function

```
n_step_time_iterator<Stepper,System,State> boost::numeric::odeint::make_n_step_time_iterator_begin(Stepper stepper,System system,State & x,typename traits::time_type<Stepper>::type t,typename traits::time_type<Stepper>::type dt,size_t num_of_steps)
```

AST · строки 62–71

```
70 Возвращает n_step_time_iterator< Stepper , System , State >( stepper , system , x , t , dt , num_of_steps )
```

<a id="sym-1707194"></a>

## boost::numeric::odeint::make_n_step_time_iterator_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/n_step_time_iterator.hpp, строка 74 · function

```
n_step_time_iterator<Stepper,System,State> boost::numeric::odeint::make_n_step_time_iterator_end(Stepper stepper,System system,State & x)
```

AST · строки 74–80

```
79 Возвращает n_step_time_iterator< Stepper , System , State >( stepper , system , x )
```

<a id="sym-1707195"></a>

## boost::numeric::odeint::make_n_step_time_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/n_step_time_iterator.hpp, строка 84 · function

```
std::pair<n_step_time_iterator<Stepper,System,State>,n_step_time_iterator<Stepper,System,State>> boost::numeric::odeint::make_n_step_time_range(Stepper stepper,System system,State & x,typename traits::time_type<Stepper>::type t,typename traits::time_type<Stepper>::type dt,size_t num_of_steps)
```

AST · строки 84–96

```
92 Возвращает std::make_pair( n_step_time_iterator< Stepper , System , State >( stepper , system , x , t , dt , num_of_steps ) , n_step_time_iterator< Stepper , System , State >( stepper , system , x ) )
```

<a id="sym-1707196"></a>

## boost::numeric::odeint::times_iterator::times_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/times_iterator.hpp, строка 49 · function

```
boost::numeric::odeint::times_iterator::times_iterator(Stepper stepper,System sys,State & s,TimeIterator t_start,TimeIterator t_end,time_type dt)
```

AST · строки 49–52

```
51 Инициализирует — : times_iterator_impl< iterator_type , Stepper , System , State , TimeIterator, detail::ode_state_iterator_tag , StepperTag >( stepper , sys , s , t_start , t_end , dt )
52 Пустое тело функции.
```

<a id="sym-1707197"></a>

## boost::numeric::odeint::times_iterator::times_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/times_iterator.hpp, строка 54 · function

```
boost::numeric::odeint::times_iterator::times_iterator(Stepper stepper,System sys,State & s)
```

AST · строки 54–56

```
55 Инициализирует — : times_iterator_impl< iterator_type , Stepper , System , State , TimeIterator , detail::ode_state_iterator_tag , StepperTag >( stepper , sys , s )
56 Пустое тело функции.
```

<a id="sym-1707198"></a>

## boost::numeric::odeint::make_times_iterator_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/times_iterator.hpp, строка 62 · function

```
times_iterator<Stepper,System,State,TimeIterator> boost::numeric::odeint::make_times_iterator_begin(Stepper stepper,System system,State & x,TimeIterator t_start,TimeIterator t_end,typename traits::time_type<Stepper>::type dt)
```

AST · строки 62–71

```
70 Возвращает times_iterator< Stepper , System , State , TimeIterator >( stepper , system , x , t_start , t_end , dt )
```

<a id="sym-1707199"></a>

## boost::numeric::odeint::make_times_iterator_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/times_iterator.hpp, строка 75 · function

```
times_iterator<Stepper,System,State,TimeIterator> boost::numeric::odeint::make_times_iterator_end(Stepper stepper,System system,State & x)
```

AST · строки 75–82

```
81 Возвращает times_iterator< Stepper , System , State , TimeIterator >( stepper , system , x )
```

<a id="sym-1707200"></a>

## boost::numeric::odeint::make_times_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/times_iterator.hpp, строка 87 · function

```
std::pair<times_iterator<Stepper,System,State,TimeIterator>,times_iterator<Stepper,System,State,TimeIterator>> boost::numeric::odeint::make_times_range(Stepper stepper,System system,State & x,TimeIterator t_start,TimeIterator t_end,typename traits::time_type<Stepper>::type dt)
```

AST · строки 87–99

```
95 Возвращает std::make_pair( times_iterator< Stepper , System , State , TimeIterator >( stepper , system , x , t_start , t_end , dt ) , times_iterator< Stepper , System , State , TimeIterator >( stepper , system , x ) )
```

<a id="sym-1707201"></a>

## boost::numeric::odeint::times_time_iterator::times_time_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/times_time_iterator.hpp, строка 50 · function

```
boost::numeric::odeint::times_time_iterator::times_time_iterator(Stepper stepper,System sys,State & s,TimeIterator t_start,TimeIterator t_end,time_type dt)
```

AST · строки 50–53

```
52 Инициализирует — : times_iterator_impl< iterator_type , Stepper , System , State , TimeIterator, detail::ode_state_time_iterator_tag , StepperTag >( stepper , sys , s , t_start , t_end , dt )
53 Пустое тело функции.
```

<a id="sym-1707202"></a>

## boost::numeric::odeint::times_time_iterator::times_time_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/times_time_iterator.hpp, строка 55 · function

```
boost::numeric::odeint::times_time_iterator::times_time_iterator(Stepper stepper,System sys,State & s)
```

AST · строки 55–57

```
56 Инициализирует — : times_iterator_impl< iterator_type , Stepper , System , State , TimeIterator , detail::ode_state_time_iterator_tag , StepperTag >( stepper , sys , s )
57 Пустое тело функции.
```

<a id="sym-1707203"></a>

## boost::numeric::odeint::make_times_time_iterator_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/times_time_iterator.hpp, строка 63 · function

```
times_time_iterator<Stepper,System,State,TimeIterator> boost::numeric::odeint::make_times_time_iterator_begin(Stepper stepper,System system,State & x,TimeIterator t_start,TimeIterator t_end,typename traits::time_type<Stepper>::type dt)
```

AST · строки 63–72

```
71 Возвращает times_time_iterator< Stepper , System , State , TimeIterator >( stepper , system , x , t_start , t_end , dt )
```

<a id="sym-1707204"></a>

## boost::numeric::odeint::make_times_time_iterator_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/times_time_iterator.hpp, строка 76 · function

```
times_time_iterator<Stepper,System,State,TimeIterator> boost::numeric::odeint::make_times_time_iterator_end(Stepper stepper,System system,State & x)
```

AST · строки 76–83

```
82 Возвращает times_time_iterator< Stepper , System , State , TimeIterator >( stepper , system , x )
```

<a id="sym-1707205"></a>

## boost::numeric::odeint::make_times_time_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/iterator/times_time_iterator.hpp, строка 88 · function

```
std::pair<times_time_iterator<Stepper,System,State,TimeIterator>,times_time_iterator<Stepper,System,State,TimeIterator>> boost::numeric::odeint::make_times_time_range(Stepper stepper,System system,State & x,TimeIterator t_start,TimeIterator t_end,typename traits::time_type<Stepper>::type dt)
```

AST · строки 88–100

```
96 Возвращает std::make_pair( times_time_iterator< Stepper , System , State , TimeIterator >( stepper , system , x , t_start , t_end , dt ) , times_time_iterator< Stepper , System , State , TimeIterator >( stepper , system , x ) )
```

<a id="sym-1707206"></a>

## boost::numeric::odeint::adams_bashforth::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 120 · function

```
order_type boost::numeric::odeint::adams_bashforth::order(void) const
```

AST · строки 120–120

```
120 Возвращает order_value
```

<a id="sym-1707207"></a>

## boost::numeric::odeint::adams_bashforth::adams_bashforth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 122 · function

```
boost::numeric::odeint::adams_bashforth::adams_bashforth(const algebra_type & algebra=algebra_type ())
```

AST · строки 122–126

```
123 Инициализирует — : algebra_stepper_base_type( algebra ) , m_step_storage() , m_resizer() , m_coefficients() , m_steps_initialized( 0 ) , m_initializing_stepper()
126 Пустое тело функции.
```

<a id="sym-1707208"></a>

## boost::numeric::odeint::adams_bashforth::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 136 · function

```
void boost::numeric::odeint::adams_bashforth::do_step(System system,StateInOut & x,time_type t,time_type dt)
```

Передаёт управление do_step с аргументами  system , x , t , x , dt . Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает do_step( system , x , t , x , dt )
```

<a id="sym-1707209"></a>

## boost::numeric::odeint::adams_bashforth::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 145 · function

```
void boost::numeric::odeint::adams_bashforth::do_step(System system,const StateInOut & x,time_type t,time_type dt)
```

Передаёт управление do_step с аргументами  system , x , t , x , dt . Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает do_step( system , x , t , x , dt )
```

<a id="sym-1707210"></a>

## boost::numeric::odeint::adams_bashforth::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 159 · function

```
void boost::numeric::odeint::adams_bashforth::do_step(System system,const StateIn & in,time_type t,StateOut & out,time_type dt)
```

Передаёт управление do_step_impl с аргументами  system , in , t , out , dt . Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает do_step_impl( system , in , t , out , dt )
```

<a id="sym-1707211"></a>

## boost::numeric::odeint::adams_bashforth::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 168 · function

```
void boost::numeric::odeint::adams_bashforth::do_step(System system,const StateIn & in,time_type t,const StateOut & out,time_type dt)
```

Передаёт управление do_step_impl с аргументами  system , in , t , out , dt . Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает do_step_impl( system , in , t , out , dt )
```

<a id="sym-1707212"></a>

## boost::numeric::odeint::adams_bashforth::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 175 · function

```
void boost::numeric::odeint::adams_bashforth::adjust_size(const StateType & x)
```

Передаёт управление resize_impl с аргументами  x . Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает resize_impl( x )
```

<a id="sym-1707213"></a>

## boost::numeric::odeint::adams_bashforth::step_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 180 · function

```
const step_storage_type & boost::numeric::odeint::adams_bashforth::step_storage(void) const
```

Границы Ctags · строки 180–183

```
182 Возвращает m_step_storage
```

<a id="sym-1707214"></a>

## boost::numeric::odeint::adams_bashforth::step_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 185 · function

```
step_storage_type & boost::numeric::odeint::adams_bashforth::step_storage(void)
```

Границы Ctags · строки 185–188

```
187 Возвращает m_step_storage
```

<a id="sym-1707215"></a>

## boost::numeric::odeint::adams_bashforth::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 191 · function

```
void boost::numeric::odeint::adams_bashforth::initialize(ExplicitStepper explicit_stepper,System system,StateIn & x,time_type & t,time_type dt)
```

AST · строки 191–207

```
193 Объявляет — typename odeint::unwrap_reference< ExplicitStepper >::type &stepper = explicit_stepper;
194 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
196 Вызывает m_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
198 Цикл — for( size_t i=0 ; i+1<steps ; ++i )
200   Если ( i != 0 )
200     Вызывает m_step_storage.rotate()
201   Вызывает sys( x , m_step_storage[0].m_v , t )
202   Вызывает stepper.do_step_dxdt_impl( system, x, m_step_storage[0].m_v, t, dt )
204   Обновляет t операцией += с dt
206 Записывает в m_steps_initialized значение steps
```

<a id="sym-1707216"></a>

## boost::numeric::odeint::adams_bashforth::initialize::__anon8a891e8c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 196 · function

```
boost::numeric::odeint::adams_bashforth::initialize::__anon8a891e8c0102(auto&& arg)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — [this]
196 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707217"></a>

## boost::numeric::odeint::adams_bashforth::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 210 · function

```
void boost::numeric::odeint::adams_bashforth::initialize(System system,StateIn & x,time_type & t,time_type dt)
```

AST · строки 210–213

```
212 Вызывает initialize( std::ref( m_initializing_stepper ) , system , x , t , dt )
```

<a id="sym-1707218"></a>

## boost::numeric::odeint::adams_bashforth::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 215 · function

```
void boost::numeric::odeint::adams_bashforth::reset(void)
```

Выполняет присваивание m_steps_initialized из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–218

```
217 Записывает в m_steps_initialized значение 0
```

<a id="sym-1707219"></a>

## boost::numeric::odeint::adams_bashforth::is_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 220 · function

```
bool boost::numeric::odeint::adams_bashforth::is_initialized(void) const
```

AST · строки 220–223

```
222 Возвращает m_steps_initialized >= ( steps - 1 )
```

<a id="sym-1707220"></a>

## boost::numeric::odeint::adams_bashforth::initializing_stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 225 · function

```
const initializing_stepper_type & boost::numeric::odeint::adams_bashforth::initializing_stepper(void) const
```

Границы Ctags · строки 225–225

```
225 Возвращает m_initializing_stepper
```

<a id="sym-1707221"></a>

## boost::numeric::odeint::adams_bashforth::initializing_stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 227 · function

```
initializing_stepper_type & boost::numeric::odeint::adams_bashforth::initializing_stepper(void)
```

Границы Ctags · строки 227–227

```
227 Возвращает m_initializing_stepper
```

<a id="sym-1707222"></a>

## boost::numeric::odeint::adams_bashforth::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 232 · function

```
void boost::numeric::odeint::adams_bashforth::do_step_impl(System system,const StateIn & in,time_type t,StateOut & out,time_type dt)
```

AST · строки 232–254

```
234 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
235 Если ( m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); } ) )
237   Записывает в m_steps_initialized значение 0
240 Если ( m_steps_initialized + 1 < steps )
242   Если ( m_steps_initialized != 0 )
242     Вызывает m_step_storage.rotate()
243   Вызывает sys( in , m_step_storage[0].m_v , t )
244   Вызывает m_initializing_stepper.do_step_dxdt_impl( system, in, m_step_storage[0].m_v, t, out, dt )
246   Операция — ++m_steps_initialized
248 Иначе
250   Вызывает m_step_storage.rotate()
251   Вызывает sys( in , m_step_storage[0].m_v , t )
252   Вызывает detail::adams_bashforth_call_algebra< steps , algebra_type , operations_type >()( this->m_algebra , in , out , m_step_storage , m_coefficients , dt )
```

<a id="sym-1707223"></a>

## boost::numeric::odeint::adams_bashforth::do_step_impl::__anon8a891e8c0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 235 · function

```
boost::numeric::odeint::adams_bashforth::do_step_impl::__anon8a891e8c0202(auto&& arg)
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — [this]
235 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707224"></a>

## boost::numeric::odeint::adams_bashforth::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth.hpp, строка 258 · function

```
bool boost::numeric::odeint::adams_bashforth::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 258–266

```
260 Объявляет — bool resized( false );
261 Цикл — for( size_t i=0 ; i<steps ; ++i )
263   Обновляет resized операцией |= с adjust_size_by_resizeability( m_step_storage[i] , x , typename is_resizeable<deriv_type>::type() )
265 Возвращает resized
```

<a id="sym-1707225"></a>

## boost::numeric::odeint::adams_bashforth_moulton::adams_bashforth_moulton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 86 · function

```
boost::numeric::odeint::adams_bashforth_moulton::adams_bashforth_moulton(void)
```

AST · строки 86–89

```
87 Инициализирует — : m_adams_bashforth() , m_adams_moulton( m_adams_bashforth.algebra() ) , m_x() , m_resizer()
89 Пустое тело функции.
```

<a id="sym-1707226"></a>

## boost::numeric::odeint::adams_bashforth_moulton::adams_bashforth_moulton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 91 · function

```
boost::numeric::odeint::adams_bashforth_moulton::adams_bashforth_moulton(const algebra_type & algebra)
```

AST · строки 91–94

```
92 Инициализирует — : m_adams_bashforth( algebra ) , m_adams_moulton( m_adams_bashforth.algebra() ) , m_x() , m_resizer()
94 Пустое тело функции.
```

<a id="sym-1707227"></a>

## boost::numeric::odeint::adams_bashforth_moulton::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 96 · function

```
order_type boost::numeric::odeint::adams_bashforth_moulton::order(void) const
```

AST · строки 96–96

```
96 Возвращает order_value
```

<a id="sym-1707228"></a>

## boost::numeric::odeint::adams_bashforth_moulton::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 99 · function

```
void boost::numeric::odeint::adams_bashforth_moulton::do_step(System system,StateInOut & x,time_type t,time_type dt)
```

Передаёт управление do_step_impl1 с аргументами  system , x , t , dt . Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает do_step_impl1( system , x , t , dt )
```

<a id="sym-1707229"></a>

## boost::numeric::odeint::adams_bashforth_moulton::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 108 · function

```
void boost::numeric::odeint::adams_bashforth_moulton::do_step(System system,const StateInOut & x,time_type t,time_type dt)
```

Передаёт управление do_step_impl1 с аргументами  system , x , t , dt . Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает do_step_impl1( system , x , t , dt )
```

<a id="sym-1707230"></a>

## boost::numeric::odeint::adams_bashforth_moulton::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 114 · function

```
void boost::numeric::odeint::adams_bashforth_moulton::do_step(System system,const StateIn & in,time_type t,const StateOut & out,time_type dt)
```

Передаёт управление do_step_impl2 с аргументами  system , in , t , out , dt . Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает do_step_impl2( system , in , t , out , dt )
```

<a id="sym-1707231"></a>

## boost::numeric::odeint::adams_bashforth_moulton::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 123 · function

```
void boost::numeric::odeint::adams_bashforth_moulton::do_step(System system,const StateIn & in,time_type t,StateOut & out,time_type dt)
```

Передаёт управление do_step_impl2 с аргументами  system , in ,t , out , dt . Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает do_step_impl2( system , in ,t , out , dt )
```

<a id="sym-1707232"></a>

## boost::numeric::odeint::adams_bashforth_moulton::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 130 · function

```
void boost::numeric::odeint::adams_bashforth_moulton::adjust_size(const StateType & x)
```

AST · строки 130–135

```
132 Вызывает m_adams_bashforth.adjust_size( x )
133 Вызывает m_adams_moulton.adjust_size( x )
134 Вызывает resize_impl( x )
```

<a id="sym-1707233"></a>

## boost::numeric::odeint::adams_bashforth_moulton::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 139 · function

```
void boost::numeric::odeint::adams_bashforth_moulton::initialize(ExplicitStepper explicit_stepper,System system,StateIn & x,time_type & t,time_type dt)
```

Передаёт управление m_adams_bashforth.initialize с аргументами  explicit_stepper , system , x , t , dt . Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает m_adams_bashforth.initialize( explicit_stepper , system , x , t , dt )
```

<a id="sym-1707234"></a>

## boost::numeric::odeint::adams_bashforth_moulton::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 146 · function

```
void boost::numeric::odeint::adams_bashforth_moulton::initialize(System system,StateIn & x,time_type & t,time_type dt)
```

Передаёт управление m_adams_bashforth.initialize с аргументами  system , x , t , dt . Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает m_adams_bashforth.initialize( system , x , t , dt )
```

<a id="sym-1707235"></a>

## boost::numeric::odeint::adams_bashforth_moulton::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 152 · function

```
void boost::numeric::odeint::adams_bashforth_moulton::reset(void)
```

Передаёт управление m_adams_bashforth.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает m_adams_bashforth.reset()
```

<a id="sym-1707236"></a>

## boost::numeric::odeint::adams_bashforth_moulton::do_step_impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 162 · function

```
void boost::numeric::odeint::adams_bashforth_moulton::do_step_impl1(System system,StateInOut & x,time_type t,time_type dt)
```

AST · строки 162–174

```
164 Если ( m_adams_bashforth.is_initialized() )
166   Вызывает m_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_impl<StateInOut>(std::forward<decltype(arg)>(arg)); })
167   Вызывает m_adams_bashforth.do_step( system , x , t , m_x.m_v , dt )
168   Вызывает m_adams_moulton.do_step( system , x , m_x.m_v , t+dt , x , dt , m_adams_bashforth.step_storage() )
170 Иначе
172   Вызывает m_adams_bashforth.do_step( system , x , t , dt )
```

<a id="sym-1707237"></a>

## boost::numeric::odeint::adams_bashforth_moulton::do_step_impl1::__anon209476990102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 166 · function

```
boost::numeric::odeint::adams_bashforth_moulton::do_step_impl1::__anon209476990102(auto&& arg)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — [this]
166 Возвращает this->resize_impl<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707238"></a>

## boost::numeric::odeint::adams_bashforth_moulton::do_step_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 177 · function

```
void boost::numeric::odeint::adams_bashforth_moulton::do_step_impl2(System system,StateIn const & in,time_type t,StateInOut & out,time_type dt)
```

AST · строки 177–189

```
179 Если ( m_adams_bashforth.is_initialized() )
181   Вызывает m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
182   Вызывает m_adams_bashforth.do_step( system , in , t , m_x.m_v , dt )
183   Вызывает m_adams_moulton.do_step( system , in , m_x.m_v , t+dt , out , dt , m_adams_bashforth.step_storage() )
185 Иначе
187   Вызывает m_adams_bashforth.do_step( system , in , t , out , dt )
```

<a id="sym-1707239"></a>

## boost::numeric::odeint::adams_bashforth_moulton::do_step_impl2::__anon209476990202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 181 · function

```
boost::numeric::odeint::adams_bashforth_moulton::do_step_impl2::__anon209476990202(auto&& arg)
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [this]
181 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707240"></a>

## boost::numeric::odeint::adams_bashforth_moulton::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_bashforth_moulton.hpp, строка 193 · function

```
bool boost::numeric::odeint::adams_bashforth_moulton::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 193–196

```
195 Возвращает adjust_size_by_resizeability( m_x , x , typename is_resizeable< state_type >::type() )
```

<a id="sym-1707241"></a>

## boost::numeric::odeint::adams_moulton::adams_moulton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 90 · function

```
boost::numeric::odeint::adams_moulton::adams_moulton()
```

AST · строки 90–93

```
91 Инициализирует — : m_coefficients() , m_dxdt() , m_resizer() , m_algebra_instance() , m_algebra( m_algebra_instance )
93 Пустое тело функции.
```

<a id="sym-1707242"></a>

## boost::numeric::odeint::adams_moulton::adams_moulton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 95 · function

```
boost::numeric::odeint::adams_moulton::adams_moulton(algebra_type & algebra)
```

AST · строки 95–98

```
96 Инициализирует — : m_coefficients() , m_dxdt() , m_resizer() , m_algebra_instance() , m_algebra( algebra )
98 Пустое тело функции.
```

<a id="sym-1707243"></a>

## boost::numeric::odeint::adams_moulton::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 100 · function

```
adams_moulton & boost::numeric::odeint::adams_moulton::operator =(const adams_moulton & stepper)
```

Границы Ctags · строки 100–106

```
102 Записывает в m_dxdt значение stepper.m_dxdt
103 Записывает в m_resizer значение stepper.m_resizer
104 Записывает в m_algebra значение stepper.m_algebra
105 Возвращает *this
```

<a id="sym-1707244"></a>

## boost::numeric::odeint::adams_moulton::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 108 · function

```
order_type boost::numeric::odeint::adams_moulton::order(void) const
```

AST · строки 108–108

```
108 Возвращает order_value
```

<a id="sym-1707245"></a>

## boost::numeric::odeint::adams_moulton::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 117 · function

```
void boost::numeric::odeint::adams_moulton::do_step(System system,StateInOut & x,StateIn const & pred,time_type t,time_type dt,const ABBuf & buf)
```

Передаёт управление do_step с аргументами  system , x , pred , t , x , dt , buf . Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает do_step( system , x , pred , t , x , dt , buf )
```

<a id="sym-1707246"></a>

## boost::numeric::odeint::adams_moulton::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 123 · function

```
void boost::numeric::odeint::adams_moulton::do_step(System system,const StateInOut & x,StateIn const & pred,time_type t,time_type dt,const ABBuf & buf)
```

Передаёт управление do_step с аргументами  system , x , pred , t , x , dt , buf . Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает do_step( system , x , pred , t , x , dt , buf )
```

<a id="sym-1707247"></a>

## boost::numeric::odeint::adams_moulton::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 136 · function

```
void boost::numeric::odeint::adams_moulton::do_step(System system,const StateIn & in,const PredIn & pred,time_type t,StateOut & out,time_type dt,const ABBuf & buf)
```

Передаёт управление do_step_impl с аргументами  system , in , pred , t , out , dt , buf . Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает do_step_impl( system , in , pred , t , out , dt , buf )
```

<a id="sym-1707248"></a>

## boost::numeric::odeint::adams_moulton::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 142 · function

```
void boost::numeric::odeint::adams_moulton::do_step(System system,const StateIn & in,const PredIn & pred,time_type t,const StateOut & out,time_type dt,const ABBuf & buf)
```

Передаёт управление do_step_impl с аргументами  system , in , pred , t , out , dt , buf . Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает do_step_impl( system , in , pred , t , out , dt , buf )
```

<a id="sym-1707249"></a>

## boost::numeric::odeint::adams_moulton::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 150 · function

```
void boost::numeric::odeint::adams_moulton::adjust_size(const StateType & x)
```

Передаёт управление resize_impl с аргументами  x . Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает resize_impl( x )
```

<a id="sym-1707250"></a>

## boost::numeric::odeint::adams_moulton::algebra

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 155 · function

```
algebra_type & boost::numeric::odeint::adams_moulton::algebra()
```

Границы Ctags · строки 155–156

```
156 Возвращает m_algebra
```

<a id="sym-1707251"></a>

## boost::numeric::odeint::adams_moulton::algebra

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 158 · function

```
const algebra_type & boost::numeric::odeint::adams_moulton::algebra() const
```

Границы Ctags · строки 158–159

```
159 Возвращает m_algebra
```

<a id="sym-1707252"></a>

## boost::numeric::odeint::adams_moulton::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 166 · function

```
void boost::numeric::odeint::adams_moulton::do_step_impl(System system,const StateIn & in,const PredIn & pred,time_type t,StateOut & out,time_type dt,const ABBuf & buf)
```

AST · строки 166–172

```
168 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
169 Вызывает m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
170 Вызывает sys( pred , m_dxdt.m_v , t )
171 Вызывает detail::adams_moulton_call_algebra< steps , algebra_type , operations_type >()( m_algebra , in , out , m_dxdt.m_v , buf , m_coefficients , dt )
```

<a id="sym-1707253"></a>

## boost::numeric::odeint::adams_moulton::do_step_impl::__anonce39ba590102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 169 · function

```
boost::numeric::odeint::adams_moulton::do_step_impl::__anonce39ba590102(auto&& arg)
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [this]
169 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707254"></a>

## boost::numeric::odeint::adams_moulton::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adams_moulton.hpp, строка 176 · function

```
bool boost::numeric::odeint::adams_moulton::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 176–179

```
178 Возвращает adjust_size_by_resizeability( m_dxdt , x , typename is_resizeable<deriv_type>::type() )
```

<a id="sym-1707255"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 77 · function

```
order_type boost::numeric::odeint::adaptive_adams_bashforth_moulton::order() const
```

AST · строки 77–77

```
77 Возвращает order_value
```

<a id="sym-1707256"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::stepper_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 78 · function

```
order_type boost::numeric::odeint::adaptive_adams_bashforth_moulton::stepper_order() const
```

AST · строки 78–78

```
78 Возвращает order_value + 1
```

<a id="sym-1707257"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::error_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 79 · function

```
order_type boost::numeric::odeint::adaptive_adams_bashforth_moulton::error_order() const
```

AST · строки 79–79

```
79 Возвращает order_value
```

<a id="sym-1707258"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::adaptive_adams_bashforth_moulton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 81 · function

```
boost::numeric::odeint::adaptive_adams_bashforth_moulton::adaptive_adams_bashforth_moulton(const algebra_type & algebra=algebra_type ())
```

AST · строки 81–84

```
82 Инициализирует — :algebra_stepper_base_type( algebra ), m_coeff(), m_dxdt_resizer(), m_xnew_resizer(), m_xerr_resizer()
84 Пустое тело функции.
```

<a id="sym-1707259"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 87 · function

```
void boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step(System system,state_type & inOut,time_type t,time_type dt)
```

AST · строки 87–93

```
89 Вызывает m_xnew_resizer.adjust_size(inOut, [this](auto&& arg) { return this->resize_xnew_impl<state_type>(std::forward<decltype(arg)>(arg)); })
91 Вызывает do_step(system, inOut, t, m_xnew.m_v, dt, m_xerr.m_v)
92 Вызывает boost::numeric::odeint::copy( m_xnew.m_v , inOut)
```

<a id="sym-1707260"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step::__anon12fb6ee60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 89 · function

```
boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step::__anon12fb6ee60102(auto&& arg)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [this]
89 Возвращает this->resize_xnew_impl<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707261"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 96 · function

```
void boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step(System system,const state_type & in,time_type t,state_type & out,time_type dt)
```

Передаёт управление do_step с аргументами system, in, t, out, dt, m_xerr.m_v. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает do_step(system, in, t, out, dt, m_xerr.m_v)
```

<a id="sym-1707262"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 102 · function

```
void boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step(System system,state_type & inOut,time_type t,time_type dt,state_type & xerr)
```

AST · строки 102–108

```
104 Вызывает m_xnew_resizer.adjust_size(inOut, [this](auto&& arg) { return this->resize_xnew_impl<state_type>(std::forward<decltype(arg)>(arg)); })
106 Вызывает do_step(system, inOut, t, m_xnew.m_v, dt, xerr)
107 Вызывает boost::numeric::odeint::copy( m_xnew.m_v , inOut)
```

<a id="sym-1707263"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step::__anon12fb6ee60202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 104 · function

```
boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step::__anon12fb6ee60202(auto&& arg)
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — [this]
104 Возвращает this->resize_xnew_impl<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707264"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 111 · function

```
void boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step(System system,const state_type & in,time_type t,state_type & out,time_type dt,state_type & xerr)
```

AST · строки 111–123

```
113 Вызывает do_step_impl(system, in, t, out, dt, xerr)
115 Вызывает system(out, m_dxdt.m_v, t+dt)
116 Вызывает m_coeff.do_step(m_dxdt.m_v)
117 Вызывает m_coeff.confirm()
119 Если (m_coeff.m_eo < order_value)
121   Операция — m_coeff.m_eo ++
```

<a id="sym-1707265"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 126 · function

```
void boost::numeric::odeint::adaptive_adams_bashforth_moulton::initialize(ExplicitStepper stepper,System system,state_type & inOut,time_type & t,time_type dt)
```

AST · строки 126–151

```
128 Вызывает reset()
129 Записывает в dt значение dt/static_cast< time_type >(order_value)
131 Вызывает m_dxdt_resizer.adjust_size(inOut, [this](auto&& arg) { return this->resize_dxdt_impl<state_type>(std::forward<decltype(arg)>(arg)); })
133 Вызывает system( inOut , m_dxdt.m_v , t )
134 Цикл — for( size_t i=0 ; i<order_value; ++i )
136   Вызывает stepper.do_step_dxdt_impl( system, inOut, m_dxdt.m_v, t, dt )
138   Вызывает system( inOut , m_dxdt.m_v , t + dt)
140   Вызывает m_coeff.predict(t, dt)
141   Вызывает m_coeff.do_step(m_dxdt.m_v)
142   Вызывает m_coeff.confirm()
144   Обновляет t операцией += с dt
146   Если (m_coeff.m_eo < order_value)
148     Операция — ++m_coeff.m_eo
```

<a id="sym-1707266"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::initialize::__anon12fb6ee60302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 131 · function

```
boost::numeric::odeint::adaptive_adams_bashforth_moulton::initialize::__anon12fb6ee60302(auto&& arg)
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [this]
131 Возвращает this->resize_dxdt_impl<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707267"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 154 · function

```
void boost::numeric::odeint::adaptive_adams_bashforth_moulton::initialize(System system,state_type & inOut,time_type & t,time_type dt)
```

AST · строки 154–164

```
156 Вызывает reset()
157 Записывает в dt значение dt/static_cast< time_type >(order_value)
159 Цикл — for(size_t i=0; i<order_value; ++i)
161   Вызывает this->do_step(system, inOut, t, dt)
162   Обновляет t операцией += с dt
163 Операция — ;
```

<a id="sym-1707268"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 167 · function

```
void boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step_impl(System system,const state_type & in,time_type t,state_type & out,time_type & dt,state_type & xerr)
```

AST с фрагментами · строки 167–197

```
169 Объявляет — size_t eO = m_coeff.m_eo;
171 Вызывает m_xerr_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_xerr_impl<state_type>(std::forward<decltype(arg)>(arg)); })
172 Вызывает m_dxdt_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_dxdt_impl<state_type>(std::forward<decltype(arg)>(arg)); })
174 Вызывает m_coeff.predict(t, dt)
175 Если (m_coeff.m_steps_init == 1)
177   Вызывает system(in, m_dxdt.m_v, t)
178   Вызывает m_coeff.do_step(m_dxdt.m_v, 1)
181 Вызывает boost::numeric::odeint::copy( in , out )
182 Цикл — for(size_t i=0; i<eO; ++i)
184   Вызывает this->m_algebra.for_each3(out, out, m_coeff.phi[1][i].m_v, typename Operations::template scale_sum2<double, double>(1.0, dt*m_coeff.g[i]*m_coeff.beta[0][i]))
188 Вызывает system(out, m_dxdt.m_v, t+dt)
189 Вызывает m_coeff.do_step(m_dxdt.m_v)
191 Вызывает this->m_algebra.for_each3(out, out, m_coeff.phi[0][eO].m_v, typename Operations::template scale_sum2<double, double>(1.0, dt*m_coeff.g[eO]))
195 Вызывает this->m_algebra.for_each2(xerr, m_coeff.phi[0][eO].m_v, typename Operations::template scale_sum1<double>(dt*(m_coeff.g[eO])))
```

<a id="sym-1707269"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step_impl::__anon12fb6ee60402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 171 · function

```
boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step_impl::__anon12fb6ee60402(auto&& arg)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [this]
171 Возвращает this->resize_xerr_impl<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707270"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step_impl::__anon12fb6ee60502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 172 · function

```
boost::numeric::odeint::adaptive_adams_bashforth_moulton::do_step_impl::__anon12fb6ee60502(auto&& arg)
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — [this]
172 Возвращает this->resize_dxdt_impl<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707271"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::coeff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 199 · function

```
const coeff_type & boost::numeric::odeint::adaptive_adams_bashforth_moulton::coeff() const
```

Границы Ctags · строки 199–199

```
199 Возвращает m_coeff
```

<a id="sym-1707272"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::coeff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 200 · function

```
coeff_type & boost::numeric::odeint::adaptive_adams_bashforth_moulton::coeff()
```

Границы Ctags · строки 200–200

```
200 Возвращает m_coeff
```

<a id="sym-1707273"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 202 · function

```
void boost::numeric::odeint::adaptive_adams_bashforth_moulton::reset()
```

Передаёт управление m_coeff.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 202–202

```
202 Вызывает m_coeff.reset()
```

<a id="sym-1707274"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::dxdt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 203 · function

```
const deriv_type & boost::numeric::odeint::adaptive_adams_bashforth_moulton::dxdt() const
```

Границы Ctags · строки 203–203

```
203 Возвращает m_dxdt.m_v
```

<a id="sym-1707275"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::resize_dxdt_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 207 · function

```
bool boost::numeric::odeint::adaptive_adams_bashforth_moulton::resize_dxdt_impl(const StateType & x)
```

AST с фрагментами · строки 207–210

```
209 Возвращает adjust_size_by_resizeability( m_dxdt, x, typename is_resizeable<deriv_type>::type() )
```

<a id="sym-1707276"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::resize_xnew_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 212 · function

```
bool boost::numeric::odeint::adaptive_adams_bashforth_moulton::resize_xnew_impl(const StateType & x)
```

AST с фрагментами · строки 212–215

```
214 Возвращает adjust_size_by_resizeability( m_xnew, x, typename is_resizeable<state_type>::type() )
```

<a id="sym-1707277"></a>

## boost::numeric::odeint::adaptive_adams_bashforth_moulton::resize_xerr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/adaptive_adams_bashforth_moulton.hpp, строка 217 · function

```
bool boost::numeric::odeint::adaptive_adams_bashforth_moulton::resize_xerr_impl(const StateType & x)
```

AST с фрагментами · строки 217–220

```
219 Возвращает adjust_size_by_resizeability( m_xerr, x, typename is_resizeable<state_type>::type() )
```

<a id="sym-1707278"></a>

## boost::numeric::odeint::algebra_stepper_base::algebra_stepper_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/algebra_stepper_base.hpp, строка 34 · function

```
boost::numeric::odeint::algebra_stepper_base::algebra_stepper_base(const algebra_type & algebra=algebra_type ())
```

AST · строки 34–35

```
35 Инициализирует — : m_algebra( algebra )
35 Пустое тело функции.
```

<a id="sym-1707279"></a>

## boost::numeric::odeint::algebra_stepper_base::algebra

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/algebra_stepper_base.hpp, строка 37 · function

```
algebra_type & boost::numeric::odeint::algebra_stepper_base::algebra()
```

Границы Ctags · строки 37–40

```
39 Возвращает m_algebra
```

<a id="sym-1707280"></a>

## boost::numeric::odeint::algebra_stepper_base::algebra

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/algebra_stepper_base.hpp, строка 42 · function

```
const algebra_type & boost::numeric::odeint::algebra_stepper_base::algebra() const
```

Границы Ctags · строки 42–45

```
44 Возвращает m_algebra
```

<a id="sym-1707281"></a>

## boost::numeric::odeint::explicit_error_stepper_base::explicit_error_stepper_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 96 · function

```
boost::numeric::odeint::explicit_error_stepper_base::explicit_error_stepper_base(const algebra_type & algebra=algebra_type ())
```

AST · строки 96–98

```
97 Инициализирует — : algebra_stepper_base_type( algebra )
98 Пустое тело функции.
```

<a id="sym-1707282"></a>

## boost::numeric::odeint::explicit_error_stepper_base::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 100 · function

```
order_type boost::numeric::odeint::explicit_error_stepper_base::order(void) const
```

AST · строки 100–103

```
102 Возвращает order_value
```

<a id="sym-1707283"></a>

## boost::numeric::odeint::explicit_error_stepper_base::stepper_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 105 · function

```
order_type boost::numeric::odeint::explicit_error_stepper_base::stepper_order(void) const
```

AST · строки 105–108

```
107 Возвращает stepper_order_value
```

<a id="sym-1707284"></a>

## boost::numeric::odeint::explicit_error_stepper_base::error_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 110 · function

```
order_type boost::numeric::odeint::explicit_error_stepper_base::error_order(void) const
```

AST · строки 110–113

```
112 Возвращает error_order_value
```

<a id="sym-1707285"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 123 · function

```
void boost::numeric::odeint::explicit_error_stepper_base::do_step(System system,StateInOut & x,time_type t,time_type dt)
```

Передаёт управление do_step_v1 с аргументами  system , x , t , dt . Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает do_step_v1( system , x , t , dt )
```

<a id="sym-1707286"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 132 · function

```
void boost::numeric::odeint::explicit_error_stepper_base::do_step(System system,const StateInOut & x,time_type t,time_type dt)
```

Передаёт управление do_step_v1 с аргументами  system , x , t , dt . Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает do_step_v1( system , x , t , dt )
```

<a id="sym-1707287"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 148 · function

```
boost::disable_if<boost::is_same<DerivIn,time_type>,void>::type boost::numeric::odeint::explicit_error_stepper_base::do_step(System system,StateInOut & x,const DerivIn & dxdt,time_type t,time_type dt)
```

AST · строки 148–151

```
150 Вызывает this->stepper().do_step_impl( system , x , dxdt , t , x , dt )
```

<a id="sym-1707288"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step_dxdt_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 162 · function

```
void boost::numeric::odeint::explicit_error_stepper_base::do_step_dxdt_impl(System system,StateInOut & x,const DerivIn & dxdt,time_type t,time_type dt)
```

AST · строки 162–166

```
165 Вызывает this->stepper().do_step_impl( system , x , dxdt , t , x , dt )
```

<a id="sym-1707289"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 179 · function

```
boost::disable_if<boost::is_same<StateIn,time_type>,void>::type boost::numeric::odeint::explicit_error_stepper_base::do_step(System system,const StateIn & in,time_type t,StateOut & out,time_type dt)
```

AST · строки 179–185

```
181 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
182 Вызывает m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
183 Вызывает sys( in , m_dxdt.m_v ,t )
184 Вызывает this->stepper().do_step_impl( system , in , m_dxdt.m_v , t , out , dt )
```

<a id="sym-1707290"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step::__anon6cb84e970102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 182 · function

```
boost::numeric::odeint::explicit_error_stepper_base::do_step::__anon6cb84e970102(auto&& arg)
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [this]
182 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707291"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 196 · function

```
boost::disable_if<boost::is_same<DerivIn,time_type>,void>::type boost::numeric::odeint::explicit_error_stepper_base::do_step(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt)
```

AST · строки 196–199

```
198 Вызывает this->stepper().do_step_impl( system , in , dxdt , t , out , dt )
```

<a id="sym-1707292"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step_dxdt_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 209 · function

```
void boost::numeric::odeint::explicit_error_stepper_base::do_step_dxdt_impl(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt)
```

AST · строки 209–214

```
213 Вызывает this->stepper().do_step_impl( system , in , dxdt , t , out , dt )
```

<a id="sym-1707293"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 222 · function

```
void boost::numeric::odeint::explicit_error_stepper_base::do_step(System system,StateInOut & x,time_type t,time_type dt,Err & xerr)
```

Передаёт управление do_step_v5 с аргументами  system , x , t , dt , xerr . Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает do_step_v5( system , x , t , dt , xerr )
```

<a id="sym-1707294"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 231 · function

```
void boost::numeric::odeint::explicit_error_stepper_base::do_step(System system,const StateInOut & x,time_type t,time_type dt,Err & xerr)
```

Передаёт управление do_step_v5 с аргументами  system , x , t , dt , xerr . Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает do_step_v5( system , x , t , dt , xerr )
```

<a id="sym-1707295"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 246 · function

```
boost::disable_if<boost::is_same<DerivIn,time_type>,void>::type boost::numeric::odeint::explicit_error_stepper_base::do_step(System system,StateInOut & x,const DerivIn & dxdt,time_type t,time_type dt,Err & xerr)
```

AST · строки 246–249

```
248 Вызывает this->stepper().do_step_impl( system , x , dxdt , t , x , dt , xerr )
```

<a id="sym-1707296"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 258 · function

```
void boost::numeric::odeint::explicit_error_stepper_base::do_step(System system,const StateIn & in,time_type t,StateOut & out,time_type dt,Err & xerr)
```

AST · строки 258–264

```
260 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
261 Вызывает m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
262 Вызывает sys( in , m_dxdt.m_v ,t )
263 Вызывает this->stepper().do_step_impl( system , in , m_dxdt.m_v , t , out , dt , xerr )
```

<a id="sym-1707297"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step::__anon6cb84e970202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 261 · function

```
boost::numeric::odeint::explicit_error_stepper_base::do_step::__anon6cb84e970202(auto&& arg)
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — [this]
261 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707298"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 273 · function

```
void boost::numeric::odeint::explicit_error_stepper_base::do_step(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt,Err & xerr)
```

AST · строки 273–276

```
275 Вызывает this->stepper().do_step_impl( system , in , dxdt , t , out , dt , xerr )
```

<a id="sym-1707299"></a>

## boost::numeric::odeint::explicit_error_stepper_base::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 279 · function

```
void boost::numeric::odeint::explicit_error_stepper_base::adjust_size(const StateIn & x)
```

Передаёт управление resize_impl с аргументами  x . Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает resize_impl( x )
```

<a id="sym-1707300"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 289 · function

```
void boost::numeric::odeint::explicit_error_stepper_base::do_step_v1(System system,StateInOut & x,time_type t,time_type dt)
```

AST · строки 289–295

```
291 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
292 Вызывает m_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_impl<StateInOut>(std::forward<decltype(arg)>(arg)); })
293 Вызывает sys( x , m_dxdt.m_v , t )
294 Вызывает this->stepper().do_step_impl( system , x , m_dxdt.m_v , t , x , dt )
```

<a id="sym-1707301"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step_v1::__anon6cb84e970302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 292 · function

```
boost::numeric::odeint::explicit_error_stepper_base::do_step_v1::__anon6cb84e970302(auto&& arg)
```

Лямбда AST · строки 292–292

```
292 Захват лямбды — [this]
292 Возвращает this->resize_impl<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707302"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step_v5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 298 · function

```
void boost::numeric::odeint::explicit_error_stepper_base::do_step_v5(System system,StateInOut & x,time_type t,time_type dt,Err & xerr)
```

AST · строки 298–304

```
300 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
301 Вызывает m_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_impl<StateInOut>(std::forward<decltype(arg)>(arg)); })
302 Вызывает sys( x , m_dxdt.m_v ,t )
303 Вызывает this->stepper().do_step_impl( system , x , m_dxdt.m_v , t , x , dt , xerr )
```

<a id="sym-1707303"></a>

## boost::numeric::odeint::explicit_error_stepper_base::do_step_v5::__anon6cb84e970402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 301 · function

```
boost::numeric::odeint::explicit_error_stepper_base::do_step_v5::__anon6cb84e970402(auto&& arg)
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [this]
301 Возвращает this->resize_impl<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707304"></a>

## boost::numeric::odeint::explicit_error_stepper_base::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 307 · function

```
bool boost::numeric::odeint::explicit_error_stepper_base::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 307–310

```
309 Возвращает adjust_size_by_resizeability( m_dxdt , x , typename is_resizeable<deriv_type>::type() )
```

<a id="sym-1707305"></a>

## boost::numeric::odeint::explicit_error_stepper_base::stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 312 · function

```
stepper_type & boost::numeric::odeint::explicit_error_stepper_base::stepper(void)
```

Границы Ctags · строки 312–315

```
314 Возвращает *static_cast< stepper_type* >( this )
```

<a id="sym-1707306"></a>

## boost::numeric::odeint::explicit_error_stepper_base::stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_base.hpp, строка 317 · function

```
const stepper_type & boost::numeric::odeint::explicit_error_stepper_base::stepper(void) const
```

Границы Ctags · строки 317–320

```
319 Возвращает *static_cast< const stepper_type* >( this )
```

<a id="sym-1707307"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::explicit_error_stepper_fsal_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 96 · function

```
boost::numeric::odeint::explicit_error_stepper_fsal_base::explicit_error_stepper_fsal_base(const algebra_type & algebra=algebra_type ())
```

AST · строки 96–98

```
97 Инициализирует — : algebra_stepper_base_type( algebra ) , m_first_call( true )
98 Пустое тело функции.
```

<a id="sym-1707308"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 100 · function

```
order_type boost::numeric::odeint::explicit_error_stepper_fsal_base::order(void) const
```

AST · строки 100–103

```
102 Возвращает order_value
```

<a id="sym-1707309"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::stepper_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 105 · function

```
order_type boost::numeric::odeint::explicit_error_stepper_fsal_base::stepper_order(void) const
```

AST · строки 105–108

```
107 Возвращает stepper_order_value
```

<a id="sym-1707310"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::error_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 110 · function

```
order_type boost::numeric::odeint::explicit_error_stepper_fsal_base::error_order(void) const
```

AST · строки 110–113

```
112 Возвращает error_order_value
```

<a id="sym-1707311"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 122 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step(System system,StateInOut & x,time_type t,time_type dt)
```

Передаёт управление do_step_v1 с аргументами  system , x , t , dt . Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает do_step_v1( system , x , t , dt )
```

<a id="sym-1707312"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 131 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step(System system,const StateInOut & x,time_type t,time_type dt)
```

Передаёт управление do_step_v1 с аргументами  system , x , t , dt . Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает do_step_v1( system , x , t , dt )
```

<a id="sym-1707313"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 146 · function

```
boost::disable_if<boost::is_same<StateInOut,time_type>,void>::type boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step(System system,StateInOut & x,DerivInOut & dxdt,time_type t,time_type dt)
```

AST · строки 146–150

```
148 Записывает в m_first_call значение true
149 Вызывает this->stepper().do_step_impl( system , x , dxdt , t , x , dxdt , dt )
```

<a id="sym-1707314"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step_dxdt_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 161 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step_dxdt_impl(System system,StateInOut & x,DerivInOut & dxdt,time_type t,time_type dt)
```

AST · строки 161–165

```
163 Записывает в m_first_call значение true
164 Вызывает this->stepper().do_step_impl( system , x , dxdt , t , x , dxdt , dt )
```

<a id="sym-1707315"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 178 · function

```
boost::disable_if<boost::is_same<StateIn,time_type>,void>::type boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step(System system,const StateIn & in,time_type t,StateOut & out,time_type dt)
```

AST · строки 178–185

```
180 Если ( m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); }) || m_first_call )
182   Вызывает initialize( system , in , t )
184 Вызывает this->stepper().do_step_impl( system , in , m_dxdt.m_v , t , out , m_dxdt.m_v , dt )
```

<a id="sym-1707316"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step::__anon2a8d313c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 180 · function

```
boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step::__anon2a8d313c0102(auto&& arg)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — [this]
180 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707317"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 195 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step(System system,const StateIn & in,const DerivIn & dxdt_in,time_type t,StateOut & out,DerivOut & dxdt_out,time_type dt)
```

AST · строки 195–201

```
198 Записывает в m_first_call значение true
199 Вызывает this->stepper().do_step_impl( system, in, dxdt_in, t, out, dxdt_out, dt )
```

<a id="sym-1707318"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 213 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step(System system,StateInOut & x,time_type t,time_type dt,Err & xerr)
```

Передаёт управление do_step_v5 с аргументами  system , x , t , dt , xerr . Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает do_step_v5( system , x , t , dt , xerr )
```

<a id="sym-1707319"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 222 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step(System system,const StateInOut & x,time_type t,time_type dt,Err & xerr)
```

Передаёт управление do_step_v5 с аргументами  system , x , t , dt , xerr . Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает do_step_v5( system , x , t , dt , xerr )
```

<a id="sym-1707320"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 237 · function

```
boost::disable_if<boost::is_same<StateInOut,time_type>,void>::type boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step(System system,StateInOut & x,DerivInOut & dxdt,time_type t,time_type dt,Err & xerr)
```

AST · строки 237–241

```
239 Записывает в m_first_call значение true
240 Вызывает this->stepper().do_step_impl( system , x , dxdt , t , x , dxdt , dt , xerr )
```

<a id="sym-1707321"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 252 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step(System system,const StateIn & in,time_type t,StateOut & out,time_type dt,Err & xerr)
```

AST · строки 252–259

```
254 Если ( m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); }) || m_first_call )
256   Вызывает initialize( system , in , t )
258 Вызывает this->stepper().do_step_impl( system , in , m_dxdt.m_v , t , out , m_dxdt.m_v , dt , xerr )
```

<a id="sym-1707322"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step::__anon2a8d313c0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 254 · function

```
boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step::__anon2a8d313c0202(auto&& arg)
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — [this]
254 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707323"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 268 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step(System system,const StateIn & in,const DerivIn & dxdt_in,time_type t,StateOut & out,DerivOut & dxdt_out,time_type dt,Err & xerr)
```

AST · строки 268–273

```
271 Записывает в m_first_call значение true
272 Вызывает this->stepper().do_step_impl( system , in , dxdt_in , t , out , dxdt_out , dt , xerr )
```

<a id="sym-1707324"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 276 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::adjust_size(const StateIn & x)
```

Передаёт управление resize_impl с аргументами  x . Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает resize_impl( x )
```

<a id="sym-1707325"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 281 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::reset(void)
```

Выполняет присваивание m_first_call из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 281–284

```
283 Записывает в m_first_call значение true
```

<a id="sym-1707326"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 287 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::initialize(const DerivIn & deriv)
```

AST · строки 287–291

```
289 Вызывает boost::numeric::odeint::copy( deriv , m_dxdt.m_v )
290 Записывает в m_first_call значение false
```

<a id="sym-1707327"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 294 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::initialize(System system,const StateIn & x,time_type t)
```

AST · строки 294–299

```
296 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
297 Вызывает sys( x , m_dxdt.m_v , t )
298 Записывает в m_first_call значение false
```

<a id="sym-1707328"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::is_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 301 · function

```
bool boost::numeric::odeint::explicit_error_stepper_fsal_base::is_initialized(void) const
```

Возвращает результат применения оператора ! к m_first_call.

AST · строки 301–304

```
303 Возвращает ! m_first_call
```

<a id="sym-1707329"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 311 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step_v1(System system,StateInOut & x,time_type t,time_type dt)
```

AST · строки 311–318

```
313 Если ( m_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_impl<StateInOut>(std::forward<decltype(arg)>(arg)); }) || m_first_call )
315   Вызывает initialize( system , x , t )
317 Вызывает this->stepper().do_step_impl( system , x , m_dxdt.m_v , t , x , m_dxdt.m_v , dt )
```

<a id="sym-1707330"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step_v1::__anon2a8d313c0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 313 · function

```
boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step_v1::__anon2a8d313c0302(auto&& arg)
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — [this]
313 Возвращает this->resize_impl<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707331"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step_v5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 321 · function

```
void boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step_v5(System system,StateInOut & x,time_type t,time_type dt,Err & xerr)
```

AST · строки 321–328

```
323 Если ( m_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_impl<StateInOut>(std::forward<decltype(arg)>(arg)); }) || m_first_call )
325   Вызывает initialize( system , x , t )
327 Вызывает this->stepper().do_step_impl( system , x , m_dxdt.m_v , t , x , m_dxdt.m_v , dt , xerr )
```

<a id="sym-1707332"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step_v5::__anon2a8d313c0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 323 · function

```
boost::numeric::odeint::explicit_error_stepper_fsal_base::do_step_v5::__anon2a8d313c0402(auto&& arg)
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — [this]
323 Возвращает this->resize_impl<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707333"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 331 · function

```
bool boost::numeric::odeint::explicit_error_stepper_fsal_base::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 331–334

```
333 Возвращает adjust_size_by_resizeability( m_dxdt , x , typename is_resizeable<deriv_type>::type() )
```

<a id="sym-1707334"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 337 · function

```
stepper_type & boost::numeric::odeint::explicit_error_stepper_fsal_base::stepper(void)
```

Границы Ctags · строки 337–340

```
339 Возвращает *static_cast< stepper_type* >( this )
```

<a id="sym-1707335"></a>

## boost::numeric::odeint::explicit_error_stepper_fsal_base::stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_error_stepper_fsal_base.hpp, строка 342 · function

```
const stepper_type & boost::numeric::odeint::explicit_error_stepper_fsal_base::stepper(void) const
```

Границы Ctags · строки 342–345

```
344 Возвращает *static_cast< const stepper_type* >( this )
```

<a id="sym-1707336"></a>

## boost::numeric::odeint::explicit_stepper_base::explicit_stepper_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 93 · function

```
boost::numeric::odeint::explicit_stepper_base::explicit_stepper_base(const algebra_type & algebra=algebra_type ())
```

AST · строки 93–95

```
94 Инициализирует — : algebra_stepper_base_type( algebra )
95 Пустое тело функции.
```

<a id="sym-1707337"></a>

## boost::numeric::odeint::explicit_stepper_base::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 100 · function

```
order_type boost::numeric::odeint::explicit_stepper_base::order(void) const
```

AST · строки 100–103

```
102 Возвращает order_value
```

<a id="sym-1707338"></a>

## boost::numeric::odeint::explicit_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 112 · function

```
void boost::numeric::odeint::explicit_stepper_base::do_step(System system,StateInOut & x,time_type t,time_type dt)
```

Передаёт управление do_step_v1 с аргументами  system , x , t , dt . Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает do_step_v1( system , x , t , dt )
```

<a id="sym-1707339"></a>

## boost::numeric::odeint::explicit_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 121 · function

```
void boost::numeric::odeint::explicit_stepper_base::do_step(System system,const StateInOut & x,time_type t,time_type dt)
```

Передаёт управление do_step_v1 с аргументами  system , x , t , dt . Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает do_step_v1( system , x , t , dt )
```

<a id="sym-1707340"></a>

## boost::numeric::odeint::explicit_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 135 · function

```
boost::disable_if<boost::is_same<DerivIn,time_type>,void>::type boost::numeric::odeint::explicit_stepper_base::do_step(System system,StateInOut & x,const DerivIn & dxdt,time_type t,time_type dt)
```

AST · строки 135–138

```
137 Вызывает this->stepper().do_step_impl( system , x , dxdt , t , x , dt )
```

<a id="sym-1707341"></a>

## boost::numeric::odeint::explicit_stepper_base::do_step_dxdt_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 149 · function

```
void boost::numeric::odeint::explicit_stepper_base::do_step_dxdt_impl(System system,StateInOut & x,const DerivIn & dxdt,time_type t,time_type dt)
```

AST · строки 149–153

```
152 Вызывает this->stepper().do_step_impl( system , x , dxdt , t , x , dt )
```

<a id="sym-1707342"></a>

## boost::numeric::odeint::explicit_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 162 · function

```
void boost::numeric::odeint::explicit_stepper_base::do_step(System system,const StateIn & in,time_type t,StateOut & out,time_type dt)
```

AST · строки 162–168

```
164 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
165 Вызывает m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
166 Вызывает sys( in , m_dxdt.m_v ,t )
167 Вызывает this->stepper().do_step_impl( system , in , m_dxdt.m_v , t , out , dt )
```

<a id="sym-1707343"></a>

## boost::numeric::odeint::explicit_stepper_base::do_step::__anon810f58ee0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 165 · function

```
boost::numeric::odeint::explicit_stepper_base::do_step::__anon810f58ee0102(auto&& arg)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — [this]
165 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707344"></a>

## boost::numeric::odeint::explicit_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 177 · function

```
void boost::numeric::odeint::explicit_stepper_base::do_step(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt)
```

AST · строки 177–180

```
179 Вызывает this->stepper().do_step_impl( system , in , dxdt , t , out , dt )
```

<a id="sym-1707345"></a>

## boost::numeric::odeint::explicit_stepper_base::do_step_dxdt_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 191 · function

```
void boost::numeric::odeint::explicit_stepper_base::do_step_dxdt_impl(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt)
```

AST · строки 191–196

```
195 Вызывает this->stepper().do_step_impl( system , in , dxdt , t , out , dt )
```

<a id="sym-1707346"></a>

## boost::numeric::odeint::explicit_stepper_base::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 199 · function

```
void boost::numeric::odeint::explicit_stepper_base::adjust_size(const StateIn & x)
```

Передаёт управление resize_impl с аргументами  x . Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает resize_impl( x )
```

<a id="sym-1707347"></a>

## boost::numeric::odeint::explicit_stepper_base::stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 206 · function

```
stepper_type & boost::numeric::odeint::explicit_stepper_base::stepper(void)
```

Границы Ctags · строки 206–209

```
208 Возвращает *static_cast< stepper_type* >( this )
```

<a id="sym-1707348"></a>

## boost::numeric::odeint::explicit_stepper_base::stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 211 · function

```
const stepper_type & boost::numeric::odeint::explicit_stepper_base::stepper(void) const
```

Границы Ctags · строки 211–214

```
213 Возвращает *static_cast< const stepper_type* >( this )
```

<a id="sym-1707349"></a>

## boost::numeric::odeint::explicit_stepper_base::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 218 · function

```
bool boost::numeric::odeint::explicit_stepper_base::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 218–221

```
220 Возвращает adjust_size_by_resizeability( m_dxdt , x , typename is_resizeable<deriv_type>::type() )
```

<a id="sym-1707350"></a>

## boost::numeric::odeint::explicit_stepper_base::do_step_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 225 · function

```
void boost::numeric::odeint::explicit_stepper_base::do_step_v1(System system,StateInOut & x,time_type t,time_type dt)
```

AST · строки 225–231

```
227 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
228 Вызывает m_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_impl<StateInOut>(std::forward<decltype(arg)>(arg)); })
229 Вызывает sys( x , m_dxdt.m_v ,t )
230 Вызывает this->stepper().do_step_impl( system , x , m_dxdt.m_v , t , x , dt )
```

<a id="sym-1707351"></a>

## boost::numeric::odeint::explicit_stepper_base::do_step_v1::__anon810f58ee0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/explicit_stepper_base.hpp, строка 228 · function

```
boost::numeric::odeint::explicit_stepper_base::do_step_v1::__anon810f58ee0202(auto&& arg)
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — [this]
228 Возвращает this->resize_impl<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707352"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::symplectic_nystroem_stepper_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 92 · function

```
boost::numeric::odeint::symplectic_nystroem_stepper_base::symplectic_nystroem_stepper_base(const coef_type & coef_a,const coef_type & coef_b,const algebra_type & algebra=algebra_type ())
```

AST · строки 92–95

```
93 Инициализирует — : algebra_stepper_base_type( algebra ) , m_coef_a( coef_a ) , m_coef_b( coef_b ) , m_dqdt_resizer() , m_dpdt_resizer() , m_dqdt() , m_dpdt()
95 Пустое тело функции.
```

<a id="sym-1707353"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 98 · function

```
order_type boost::numeric::odeint::symplectic_nystroem_stepper_base::order(void) const
```

AST · строки 98–101

```
100 Возвращает order_value
```

<a id="sym-1707354"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 109 · function

```
void boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step(System system,const StateInOut & state,time_type t,time_type dt)
```

AST с фрагментами · строки 109–113

```
111 Операция — typedef typename odeint::unwrap_reference< System >::type system_type;
112 Фрагмент с неоднозначным синтаксисом — do_step_impl( system , state , t , state , dt , typename is_pair< system_type >::type() )
112 Операция — ;
```

<a id="sym-1707355"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 120 · function

```
void boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step(System system,StateInOut & state,time_type t,time_type dt)
```

AST с фрагментами · строки 120–124

```
122 Операция — typedef typename odeint::unwrap_reference< System >::type system_type;
123 Фрагмент с неоднозначным синтаксисом — do_step_impl( system , state , t , state , dt , typename is_pair< system_type >::type() )
123 Операция — ;
```

<a id="sym-1707356"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 137 · function

```
void boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step(System system,CoorInOut & q,MomentumInOut & p,time_type t,time_type dt)
```

AST · строки 137–140

```
139 Вызывает do_step( system , std::make_pair( std::ref( q ) , std::ref( p ) ) , t , dt )
```

<a id="sym-1707357"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 147 · function

```
void boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step(System system,const CoorInOut & q,const MomentumInOut & p,time_type t,time_type dt)
```

AST · строки 147–150

```
149 Вызывает do_step( system , std::make_pair( std::ref( q ) , std::ref( p ) ) , t , dt )
```

<a id="sym-1707358"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 162 · function

```
void boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step(System system,const StateIn & in,time_type t,StateOut & out,time_type dt)
```

AST с фрагментами · строки 162–166

```
164 Операция — typedef typename odeint::unwrap_reference< System >::type system_type;
165 Фрагмент с неоднозначным синтаксисом — do_step_impl( system , in , t , out , dt , typename is_pair< system_type >::type() )
165 Операция — ;
```

<a id="sym-1707359"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 170 · function

```
void boost::numeric::odeint::symplectic_nystroem_stepper_base::adjust_size(const StateType & x)
```

AST · строки 170–174

```
172 Вызывает resize_dqdt( x )
173 Вызывает resize_dpdt( x )
```

<a id="sym-1707360"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::coef_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 177 · function

```
const coef_type & boost::numeric::odeint::symplectic_nystroem_stepper_base::coef_a(void) const
```

Границы Ctags · строки 177–177

```
177 Возвращает m_coef_a
```

<a id="sym-1707361"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::coef_b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 180 · function

```
const coef_type & boost::numeric::odeint::symplectic_nystroem_stepper_base::coef_b(void) const
```

Границы Ctags · строки 180–180

```
180 Возвращает m_coef_b
```

<a id="sym-1707362"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 186 · function

```
void boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step_impl(System system,const StateIn & in,time_type,StateOut & out,time_type dt,std::integral_constant<bool,true>)
```

AST с фрагментами · строки 186–235

```
188 Операция — typedef typename odeint::unwrap_reference< System >::type system_type;
189 Операция — typedef typename odeint::unwrap_reference< typename system_type::first_type >::type coor_deriv_func_type;
190 Операция — typedef typename odeint::unwrap_reference< typename system_type::second_type >::type momentum_deriv_func_type;
191 Объявляет — system_type &sys = system;
192 Объявляет — coor_deriv_func_type &coor_func = sys.first;
193 Объявляет — momentum_deriv_func_type &momentum_func = sys.second;
195 Операция — typedef typename odeint::unwrap_reference< StateIn >::type state_in_type;
196 Операция — typedef typename odeint::unwrap_reference< typename state_in_type::first_type >::type coor_in_type;
197 Операция — typedef typename odeint::unwrap_reference< typename state_in_type::second_type >::type momentum_in_type;
198 Объявляет — const state_in_type &state_in = in;
199 Объявляет — const coor_in_type &coor_in = state_in.first;
200 Объявляет — const momentum_in_type &momentum_in = state_in.second;
202 Операция — typedef typename odeint::unwrap_reference< StateOut >::type state_out_type;
203 Операция — typedef typename odeint::unwrap_reference< typename state_out_type::first_type >::type coor_out_type;
204 Операция — typedef typename odeint::unwrap_reference< typename state_out_type::second_type >::type momentum_out_type;
205 Объявляет — state_out_type &state_out = out;
206 Объявляет — coor_out_type &coor_out = state_out.first;
207 Объявляет — momentum_out_type &momentum_out = state_out.second;
209 Вызывает m_dqdt_resizer.adjust_size(coor_in, [this](auto&& arg) { return this->resize_dqdt<coor_in_type>(std::forward<decltype(arg)>(arg)); })
210 Вызывает m_dpdt_resizer.adjust_size(momentum_in, [this](auto&& arg) { return this->resize_dpdt<momentum_in_type>(std::forward<decltype(arg)>(arg)); })
214 Цикл — for( size_t l=0 ; l<num_of_stages ; ++l )
216   Если ( l == 0 )
218     Вызывает coor_func( momentum_in , m_dqdt.m_v )
219     Вызывает this->m_algebra.for_each3( coor_out , coor_in , m_dqdt.m_v , typename operations_type::template scale_sum2< value_type , time_type >( 1.0 , m_coef_a[l] * dt ) )
221     Вызывает momentum_func( coor_out , m_dpdt.m_v )
222     Вызывает this->m_algebra.for_each3( momentum_out , momentum_in , m_dpdt.m_v , typename operations_type::template scale_sum2< value_type , time_type >( 1.0 , m_coef_b[l] * dt ) )
225   Иначе
227     Вызывает coor_func( momentum_out , m_dqdt.m_v )
228     Вызывает this->m_algebra.for_each3( coor_out , coor_out , m_dqdt.m_v , typename operations_type::template scale_sum2< value_type , time_type >( 1.0 , m_coef_a[l] * dt ) )
230     Вызывает momentum_func( coor_out , m_dpdt.m_v )
231     Вызывает this->m_algebra.for_each3( momentum_out , momentum_out , m_dpdt.m_v , typename operations_type::template scale_sum2< value_type , time_type >( 1.0 , m_coef_b[l] * dt ) )
```

<a id="sym-1707363"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step_impl::__anonbe56e0f30102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 209 · function

```
boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step_impl::__anonbe56e0f30102(auto&& arg)
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — [this]
209 Возвращает this->resize_dqdt<coor_in_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707364"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step_impl::__anonbe56e0f30202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 210 · function

```
boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step_impl::__anonbe56e0f30202(auto&& arg)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [this]
210 Возвращает this->resize_dpdt<momentum_in_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707365"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 240 · function

```
void boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step_impl(System system,const StateIn & in,time_type,StateOut & out,time_type dt,std::integral_constant<bool,false>)
```

AST с фрагментами · строки 240–281

```
242 Операция — typedef typename odeint::unwrap_reference< System >::type momentum_deriv_func_type;
243 Объявляет — momentum_deriv_func_type &momentum_func = system;
245 Операция — typedef typename odeint::unwrap_reference< StateIn >::type state_in_type;
246 Операция — typedef typename odeint::unwrap_reference< typename state_in_type::first_type >::type coor_in_type;
247 Операция — typedef typename odeint::unwrap_reference< typename state_in_type::second_type >::type momentum_in_type;
248 Объявляет — const state_in_type &state_in = in;
249 Объявляет — const coor_in_type &coor_in = state_in.first;
250 Объявляет — const momentum_in_type &momentum_in = state_in.second;
252 Операция — typedef typename odeint::unwrap_reference< StateOut >::type state_out_type;
253 Операция — typedef typename odeint::unwrap_reference< typename state_out_type::first_type >::type coor_out_type;
254 Операция — typedef typename odeint::unwrap_reference< typename state_out_type::second_type >::type momentum_out_type;
255 Объявляет — state_out_type &state_out = out;
256 Объявляет — coor_out_type &coor_out = state_out.first;
257 Объявляет — momentum_out_type &momentum_out = state_out.second;
261 Вызывает m_dpdt_resizer.adjust_size(momentum_in, [this](auto&& arg) { return this->resize_dpdt<momentum_in_type>(std::forward<decltype(arg)>(arg)); })
267 Вызывает this->m_algebra.for_each3( coor_out , coor_in , momentum_in , typename operations_type::template scale_sum2< value_type , time_type >( 1.0 , m_coef_a[0] * dt ) )
269 Вызывает momentum_func( coor_out , m_dpdt.m_v )
270 Вызывает this->m_algebra.for_each3( momentum_out , momentum_in , m_dpdt.m_v , typename operations_type::template scale_sum2< value_type , time_type >( 1.0 , m_coef_b[0] * dt ) )
273 Цикл — for( size_t l=1 ; l<num_of_stages ; ++l )
275   Вызывает this->m_algebra.for_each3( coor_out , coor_out , momentum_out , typename operations_type::template scale_sum2< value_type , time_type >( 1.0 , m_coef_a[l] * dt ) )
277   Вызывает momentum_func( coor_out , m_dpdt.m_v )
278   Вызывает this->m_algebra.for_each3( momentum_out , momentum_out , m_dpdt.m_v , typename operations_type::template scale_sum2< value_type , time_type >( 1.0 , m_coef_b[l] * dt ) )
```

<a id="sym-1707366"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step_impl::__anonbe56e0f30302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 261 · function

```
boost::numeric::odeint::symplectic_nystroem_stepper_base::do_step_impl::__anonbe56e0f30302(auto&& arg)
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — [this]
261 Возвращает this->resize_dpdt<momentum_in_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707367"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::resize_dqdt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 284 · function

```
bool boost::numeric::odeint::symplectic_nystroem_stepper_base::resize_dqdt(const StateIn & x)
```

AST с фрагментами · строки 284–287

```
286 Возвращает adjust_size_by_resizeability( m_dqdt , x , typename is_resizeable<coor_deriv_type>::type() )
```

<a id="sym-1707368"></a>

## boost::numeric::odeint::symplectic_nystroem_stepper_base::resize_dpdt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/base/symplectic_rkn_stepper_base.hpp, строка 290 · function

```
bool boost::numeric::odeint::symplectic_nystroem_stepper_base::resize_dpdt(const StateIn & x)
```

AST с фрагментами · строки 290–293

```
292 Возвращает adjust_size_by_resizeability( m_dpdt , x , typename is_resizeable<momentum_deriv_type>::type() )
```

<a id="sym-1707369"></a>

## boost::numeric::odeint::bulirsch_stoer::bulirsch_stoer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 91 · function

```
boost::numeric::odeint::bulirsch_stoer::bulirsch_stoer(value_type eps_abs=1E-6,value_type eps_rel=1E-6,value_type factor_x=1.0,value_type factor_dxdt=1.0,time_type max_dt=static_cast<time_type> (0))
```

AST с фрагментами · строки 91–124

```
95 Инициализирует — : m_error_checker( eps_abs , eps_rel , factor_x, factor_dxdt ) , m_midpoint() , m_last_step_rejected( false ) , m_first( true ) , m_max_dt(max_dt) , m_interval_sequence( m_k_max+1 ) , m_coeff( m_k_max+1 ) , m_cost( m_k_max+1 ) , m_facmin_table( m_k_max+1 ) , m_table( m_k_max ) , STEPFAC1( 0.65 ) , STEPFAC2( 0.94 ) , STEPFAC3( 0.02 ) , STEPFAC4( 4.0 ) , KFAC1( 0.8 ) , KFAC2( 0.9 )
105 Вызывает BOOST_USING_STD_MIN()
106 Вызывает BOOST_USING_STD_MAX()
108 Цикл — for( unsigned short i = 0; i < m_k_max+1; i++ )
110   Записывает в m_interval_sequence[i] значение 2 * (i+1)
111   Если ( i == 0 )
112     Записывает в m_cost[i] значение m_interval_sequence[i]
113   Иначе
114     Записывает в m_cost[i] значение m_cost[i-1] + m_interval_sequence[i]
115   Вызывает m_coeff[i].resize(i)
116   Обновляет m_facmin_table[i] операцией = pow с BOOST_PREVENT_MACRO_SUBSTITUTION( STEPFAC3 , static_cast< value_type >(1) / static_cast< value_type >( 2*i+1 ) )
117   Цикл — for( size_t k = 0 ; k < i ; ++k )
119     Объявляет — const value_type r = static_cast< value_type >( m_interval_sequence[i] ) / static_cast< value_type >( m_interval_sequence[k] );
120     Записывает в m_coeff[i][k] значение 1.0 / ( r*r - static_cast< value_type >( 1.0 ) )
123 Вызывает reset()
```

<a id="sym-1707370"></a>

## boost::numeric::odeint::bulirsch_stoer::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 133 · function

```
controlled_step_result boost::numeric::odeint::bulirsch_stoer::try_step(System system,StateInOut & x,time_type & t,time_type & dt)
```

Возвращает результат try_step_v1 с аргументами  system , x , t, dt . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает try_step_v1( system , x , t, dt )
```

<a id="sym-1707371"></a>

## boost::numeric::odeint::bulirsch_stoer::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 142 · function

```
controlled_step_result boost::numeric::odeint::bulirsch_stoer::try_step(System system,const StateInOut & x,time_type & t,time_type & dt)
```

Возвращает результат try_step_v1 с аргументами  system , x , t, dt . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает try_step_v1( system , x , t, dt )
```

<a id="sym-1707372"></a>

## boost::numeric::odeint::bulirsch_stoer::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 153 · function

```
controlled_step_result boost::numeric::odeint::bulirsch_stoer::try_step(System system,StateInOut & x,const DerivIn & dxdt,time_type & t,time_type & dt)
```

AST · строки 153–162

```
155 Вызывает m_xnew_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_m_xnew<StateInOut>(std::forward<decltype(arg)>(arg)); })
156 Объявляет — controlled_step_result res = try_step( system , x , dxdt , t , m_xnew.m_v , dt );
157 Если ( res == success )
159   Вызывает boost::numeric::odeint::copy( m_xnew.m_v , x )
161 Возвращает res
```

<a id="sym-1707373"></a>

## boost::numeric::odeint::bulirsch_stoer::try_step::__anon6c7ac06e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 155 · function

```
boost::numeric::odeint::bulirsch_stoer::try_step::__anon6c7ac06e0102(auto&& arg)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [this]
155 Возвращает this->resize_m_xnew<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707374"></a>

## boost::numeric::odeint::bulirsch_stoer::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 171 · function

```
boost::disable_if<boost::is_same<StateIn,time_type>,controlled_step_result>::type boost::numeric::odeint::bulirsch_stoer::try_step(System system,const StateIn & in,time_type & t,StateOut & out,time_type & dt)
```

AST · строки 171–177

```
173 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
174 Вызывает m_dxdt_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_m_dxdt<StateIn>(std::forward<decltype(arg)>(arg)); })
175 Вызывает sys( in , m_dxdt.m_v , t )
176 Возвращает try_step( system , in , m_dxdt.m_v , t , out , dt )
```

<a id="sym-1707375"></a>

## boost::numeric::odeint::bulirsch_stoer::try_step::__anon6c7ac06e0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 174 · function

```
boost::numeric::odeint::bulirsch_stoer::try_step::__anon6c7ac06e0202(auto&& arg)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — [this]
174 Возвращает this->resize_m_dxdt<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707376"></a>

## boost::numeric::odeint::bulirsch_stoer::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 186 · function

```
controlled_step_result boost::numeric::odeint::bulirsch_stoer::try_step(System system,const StateIn & in,const DerivIn & dxdt,time_type & t,StateOut & out,time_type & dt)
```

AST с фрагментами · строки 186–334

```
188 Если ( m_max_dt != static_cast<time_type>(0) && detail::less_with_sign(m_max_dt, dt, dt) )
192   Записывает в dt значение m_max_dt
193   Возвращает fail
196 Вызывает BOOST_USING_STD_MIN()
197 Вызывает BOOST_USING_STD_MAX()
199 Объявляет — static const value_type val1( 1.0 );
201 Если ( m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); }) )
203   Вызывает reset()
206 Если ( dt != m_dt_last )
208   Вызывает reset()
211 Объявляет — bool reject( true );
213 Объявляет — time_vector h_opt( m_k_max+1 );
214 Объявляет — inv_time_vector work( m_k_max+1 );
216 Объявляет — time_type new_h = dt;
219 Цикл — for( size_t k = 0 ; k <= m_current_k_opt+1 ; k++ )
222   Вызывает m_midpoint.set_steps( m_interval_sequence[k] )
223   Если ( k == 0 )
225     Вызывает m_midpoint.do_step( system , in , dxdt , t , out , dt )
228   Иначе
230     Вызывает m_midpoint.do_step( system , in , dxdt , t , m_table[k-1].m_v , dt )
231     Вызывает extrapolate( k , m_table , m_coeff , out )
233     Вызывает m_algebra.for_each3( m_err.m_v , out , m_table[0].m_v , typename operations_type::template scale_sum2< value_type , value_type >( val1 , -val1 ) )
235     Объявляет — const value_type error = m_error_checker.error( m_algebra , in , dxdt , m_err.m_v , dt );
236     Записывает в h_opt[k] значение calc_h_opt( dt , error , k )
237     Записывает в work[k] значение static_cast<value_type>( m_cost[k] ) / h_opt[k]
239     Если ( (k == m_current_k_opt-1) || m_first )
241       Если ( error < 1.0 )
244         Записывает в reject значение false
245         Если ( (work[k] < KFAC2*work[k-1]) || (m_current_k_opt <= 2) )
248           Обновляет m_current_k_opt операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( static_cast<int>(m_k_max)-1 , max BOOST_PREVENT_MACRO_SUBSTITUTION( 2 , static_cast<int>(k)+1 ) )
249           Записывает в new_h значение h_opt[k]
250           Обновляет new_h операцией *= с static_cast<value_type>( m_cost[k+1] ) / static_cast<value_type>( m_cost[k] )
251         Иначе
252           Обновляет m_current_k_opt операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( static_cast<int>(m_k_max)-1 , max BOOST_PREVENT_MACRO_SUBSTITUTION( 2 , static_cast<int>(k) ) )
253           Записывает в new_h значение h_opt[k]
255         Выходит из ближайшего цикла или switch — break;
257       Иначе
257         Если ( should_reject( error , k ) && !m_first )
259           Записывает в reject значение true
260           Записывает в new_h значение h_opt[k]
261           Выходит из ближайшего цикла или switch — break;
264     Если ( k == m_current_k_opt )
266       Если ( error < 1.0 )
269         Записывает в reject значение false
270         Если ( (work[k-1] < KFAC2*work[k]) )
272           Обновляет m_current_k_opt операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION( 2 , static_cast<int>(m_current_k_opt)-1 )
273           Записывает в new_h значение h_opt[m_current_k_opt]
275         Иначе
275           Если ( (work[k] < KFAC2*work[k-1]) && !m_last_step_rejected )
277             Обновляет m_current_k_opt операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( static_cast<int>(m_k_max-1) , static_cast<int>(m_current_k_opt)+1 )
278             Записывает в new_h значение h_opt[k]
279             Обновляет new_h операцией *= с static_cast<value_type>(m_cost[m_current_k_opt])/static_cast<value_type>(m_cost[k])
280           Иначе
281             Записывает в new_h значение h_opt[m_current_k_opt]
282         Выходит из ближайшего цикла или switch — break;
284       Иначе
284         Если ( should_reject( error , k ) )
286           Записывает в reject значение true
287           Записывает в new_h значение h_opt[m_current_k_opt]
288           Выходит из ближайшего цикла или switch — break;
291     Если ( k == m_current_k_opt+1 )
293       Если ( error < 1.0 )
295         Записывает в reject значение false
296         Если ( work[k-2] < KFAC2*work[k-1] )
297           Обновляет m_current_k_opt операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION( 2 , static_cast<int>(m_current_k_opt)-1 )
298         Если ( (work[k] < KFAC2*work[m_current_k_opt]) && !m_last_step_rejected )
299           Обновляет m_current_k_opt операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( static_cast<int>(m_k_max)-1 , static_cast<int>(k) )
300         Записывает в new_h значение h_opt[m_current_k_opt]
301       Иначе
303         Записывает в reject значение true
304         Записывает в new_h значение h_opt[m_current_k_opt]
306       Выходит из ближайшего цикла или switch — break;
311 Если ( !reject )
313   Обновляет t операцией += с dt
316 Если ( !m_last_step_rejected || boost::numeric::odeint::detail::less_with_sign(new_h, dt, dt) )
319   Если ( m_max_dt != static_cast<time_type>(0) )
321     Записывает в new_h значение detail::min_abs(m_max_dt, new_h)
323   Записывает в m_dt_last значение new_h
324   Записывает в dt значение new_h
327 Записывает в m_last_step_rejected значение reject
328 Записывает в m_first значение false
330 Если ( reject )
331   Возвращает fail
332 Иначе
333   Возвращает success
```

<a id="sym-1707377"></a>

## boost::numeric::odeint::bulirsch_stoer::try_step::__anon6c7ac06e0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 201 · function

```
boost::numeric::odeint::bulirsch_stoer::try_step::__anon6c7ac06e0302(auto&& arg)
```

Лямбда AST · строки 201–201

```
201 Захват лямбды — [this]
201 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707378"></a>

## boost::numeric::odeint::bulirsch_stoer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 337 · function

```
void boost::numeric::odeint::bulirsch_stoer::reset()
```

AST · строки 337–347

```
339 Записывает в m_first значение true
340 Записывает в m_last_step_rejected значение false
342 Записывает в m_current_k_opt значение 4
```

<a id="sym-1707379"></a>

## boost::numeric::odeint::bulirsch_stoer::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 353 · function

```
void boost::numeric::odeint::bulirsch_stoer::adjust_size(const StateIn & x)
```

AST · строки 353–359

```
355 Вызывает resize_m_dxdt( x )
356 Вызывает resize_m_xnew( x )
357 Вызывает resize_impl( x )
358 Вызывает m_midpoint.adjust_size( x )
```

<a id="sym-1707380"></a>

## boost::numeric::odeint::bulirsch_stoer::resize_m_dxdt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 365 · function

```
bool boost::numeric::odeint::bulirsch_stoer::resize_m_dxdt(const StateIn & x)
```

AST с фрагментами · строки 365–368

```
367 Возвращает adjust_size_by_resizeability( m_dxdt , x , typename is_resizeable<deriv_type>::type() )
```

<a id="sym-1707381"></a>

## boost::numeric::odeint::bulirsch_stoer::resize_m_xnew

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 371 · function

```
bool boost::numeric::odeint::bulirsch_stoer::resize_m_xnew(const StateIn & x)
```

AST с фрагментами · строки 371–374

```
373 Возвращает adjust_size_by_resizeability( m_xnew , x , typename is_resizeable<state_type>::type() )
```

<a id="sym-1707382"></a>

## boost::numeric::odeint::bulirsch_stoer::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 377 · function

```
bool boost::numeric::odeint::bulirsch_stoer::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 377–384

```
379 Объявляет — bool resized( false );
380 Цикл — for( size_t i = 0 ; i < m_k_max ; ++i )
381   Обновляет resized операцией |= с adjust_size_by_resizeability( m_table[i] , x , typename is_resizeable<state_type>::type() )
382 Обновляет resized операцией |= с adjust_size_by_resizeability( m_err , x , typename is_resizeable<state_type>::type() )
383 Возвращает resized
```

<a id="sym-1707383"></a>

## boost::numeric::odeint::bulirsch_stoer::try_step_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 388 · function

```
controlled_step_result boost::numeric::odeint::bulirsch_stoer::try_step_v1(System system,StateInOut & x,time_type & t,time_type & dt)
```

AST · строки 388–394

```
390 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
391 Вызывает m_dxdt_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_m_dxdt<StateInOut>(std::forward<decltype(arg)>(arg)); })
392 Вызывает sys( x , m_dxdt.m_v ,t )
393 Возвращает try_step( system , x , m_dxdt.m_v , t , dt )
```

<a id="sym-1707384"></a>

## boost::numeric::odeint::bulirsch_stoer::try_step_v1::__anon6c7ac06e0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 391 · function

```
boost::numeric::odeint::bulirsch_stoer::try_step_v1::__anon6c7ac06e0402(auto&& arg)
```

Лямбда AST · строки 391–391

```
391 Захват лямбды — [this]
391 Возвращает this->resize_m_dxdt<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707385"></a>

## boost::numeric::odeint::bulirsch_stoer::extrapolate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 398 · function

```
void boost::numeric::odeint::bulirsch_stoer::extrapolate(size_t k,state_table_type & table,const value_matrix & coeff,StateInOut & xest)
```

AST с фрагментами · строки 398–411

```
403 Объявляет — static const value_type val1 = static_cast< value_type >( 1.0 );
404 Цикл — for( int j=k-1 ; j>0 ; --j )
406   Вызывает m_algebra.for_each3( table[j-1].m_v , table[j].m_v , table[j-1].m_v , typename operations_type::template scale_sum2< value_type , value_type >( val1 + coeff[k][j] , -coeff[k][j] ) )
409 Вызывает m_algebra.for_each3( xest , table[0].m_v , xest , typename operations_type::template scale_sum2< value_type , value_type >( val1 + coeff[k][0] , -coeff[k][0]) )
```

<a id="sym-1707386"></a>

## boost::numeric::odeint::bulirsch_stoer::calc_h_opt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 413 · function

```
time_type boost::numeric::odeint::bulirsch_stoer::calc_h_opt(time_type h,value_type error,size_t k) const
```

AST с фрагментами · строки 413–430

```
416 Вызывает BOOST_USING_STD_MIN()
417 Вызывает BOOST_USING_STD_MAX()
418 Объявляет — using std::pow;
419 Объявляет — value_type expo( 1.0/(2*k+1) );
420 Объявляет — value_type facmin = m_facmin_table[k];
421 Объявляет — value_type fac;
422 Если (error == 0.0)
423   Записывает в fac значение 1.0/facmin
424 Иначе
426   Записывает в fac значение STEPFAC2 / pow BOOST_PREVENT_MACRO_SUBSTITUTION( error / STEPFAC1 , expo )
427   Обновляет fac операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION( static_cast<value_type>(facmin/STEPFAC4) , min BOOST_PREVENT_MACRO_SUBSTITUTION( static_cast<value_type>(1.0/facmin) , fac ) )
429 Возвращает h*fac
```

<a id="sym-1707387"></a>

## boost::numeric::odeint::bulirsch_stoer::set_k_opt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 432 · function

```
controlled_step_result boost::numeric::odeint::bulirsch_stoer::set_k_opt(size_t k,const inv_time_vector & work,const time_vector & h_opt,time_type & dt)
```

AST · строки 432–458

```
435 Если ( k == 1 )
437   Записывает в m_current_k_opt значение 2
438   Возвращает success
440 Если ( (work[k-1] < KFAC1*work[k]) || (k == m_k_max) )
442   Записывает в m_current_k_opt значение k-1
443   Записывает в dt значение h_opt[ m_current_k_opt ]
444   Возвращает success
446 Иначе
446   Если ( (work[k] < KFAC2*work[k-1]) || m_last_step_rejected || (k == m_k_max-1) )
448     Записывает в m_current_k_opt значение k
449     Записывает в dt значение h_opt[ m_current_k_opt ]
450     Возвращает success
452   Иначе
454     Записывает в m_current_k_opt значение k+1
455     Записывает в dt значение h_opt[ m_current_k_opt-1 ] * m_cost[ m_current_k_opt ] / m_cost[ m_current_k_opt-1 ]
456     Возвращает success
```

<a id="sym-1707388"></a>

## boost::numeric::odeint::bulirsch_stoer::in_convergence_window

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 460 · function

```
bool boost::numeric::odeint::bulirsch_stoer::in_convergence_window(size_t k) const
```

AST · строки 460–465

```
462 Если ( (k == m_current_k_opt-1) && !m_last_step_rejected )
463   Возвращает true
464 Возвращает ( (k == m_current_k_opt) || (k == m_current_k_opt+1) )
```

<a id="sym-1707389"></a>

## boost::numeric::odeint::bulirsch_stoer::should_reject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer.hpp, строка 467 · function

```
bool boost::numeric::odeint::bulirsch_stoer::should_reject(value_type error,size_t k) const
```

AST · строки 467–482

```
469 Если ( k == m_current_k_opt-1 )
471   Объявляет — const value_type d = m_interval_sequence[m_current_k_opt] * m_interval_sequence[m_current_k_opt+1] / (m_interval_sequence[0]*m_interval_sequence[0]);
474   Возвращает ( error > d*d )
476 Иначе
476   Если ( k == m_current_k_opt )
478     Объявляет — const value_type d = m_interval_sequence[m_current_k_opt] / m_interval_sequence[0];
479     Возвращает ( error > d*d )
480   Иначе
481     Возвращает error > 1.0
```

<a id="sym-1707390"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::bulirsch_stoer_dense_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 96 · function

```
boost::numeric::odeint::bulirsch_stoer_dense_out::bulirsch_stoer_dense_out(value_type eps_abs=1E-6,value_type eps_rel=1E-6,value_type factor_x=1.0,value_type factor_dxdt=1.0,time_type max_dt=static_cast<time_type> (0),bool control_interpolation=false)
```

AST с фрагментами · строки 96–153

```
101 Инициализирует — : m_error_checker( eps_abs , eps_rel , factor_x, factor_dxdt ) , m_max_dt(max_dt) , m_control_interpolation( control_interpolation) , m_last_step_rejected( false ) , m_first( true ) , m_current_state_x1( true ) , m_error( m_k_max ) , m_interval_sequence( m_k_max+1 ) , m_coeff( m_k_max+1 ) , m_cost( m_k_max+1 ) , m_facmin_table( m_k_max+1 ) , m_table( m_k_max ) , m_mp_states( m_k_max+1 ) , m_derivs( m_k_max+1 ) , m_diffs( 2*m_k_max+2 ) , STEPFAC1( 0.65 ) , STEPFAC2( 0.94 ) , STEPFAC3( 0.02 ) , STEPFAC4( 4.0 ) , KFAC1( 0.8 ) , KFAC2( 0.9 )
117 Вызывает BOOST_USING_STD_MIN()
118 Вызывает BOOST_USING_STD_MAX()
120 Цикл — for( unsigned short i = 0; i < m_k_max+1; i++ )
123   Записывает в m_interval_sequence[i] значение 2 + 4*i
124   Вызывает m_derivs[i].resize( m_interval_sequence[i] )
125   Если ( i == 0 )
127     Записывает в m_cost[i] значение m_interval_sequence[i]
128   Иначе
130     Записывает в m_cost[i] значение m_cost[i-1] + m_interval_sequence[i]
132   Обновляет m_facmin_table[i] операцией = pow с BOOST_PREVENT_MACRO_SUBSTITUTION( STEPFAC3 , static_cast< value_type >(1) / static_cast< value_type >( 2*i+1 ) )
133   Вызывает m_coeff[i].resize(i)
134   Цикл — for( size_t k = 0 ; k < i ; ++k )
136     Объявляет — const value_type r = static_cast< value_type >( m_interval_sequence[i] ) / static_cast< value_type >( m_interval_sequence[k] );
137     Записывает в m_coeff[i][k] значение 1.0 / ( r*r - static_cast< value_type >( 1.0 ) )
141   Записывает в m_current_k_opt значение 4
147 Объявляет — int num = 1;
148 Цикл — for( int i = 2*(m_k_max)+1 ; i >=0 ; i-- )
150   Вызывает m_diffs[i].resize( num )
151   Обновляет num операцией += с (i+1)%2
```

<a id="sym-1707391"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 156 · function

```
controlled_step_result boost::numeric::odeint::bulirsch_stoer_dense_out::try_step(System system,const StateIn & in,const DerivIn & dxdt,time_type & t,StateOut & out,DerivOut & dxdt_new,time_type & dt)
```

AST с фрагментами · строки 156–306

```
158 Если ( m_max_dt != static_cast<time_type>(0) && detail::less_with_sign(m_max_dt, dt, dt) )
162   Записывает в dt значение m_max_dt
163   Возвращает fail
166 Вызывает BOOST_USING_STD_MIN()
167 Вызывает BOOST_USING_STD_MAX()
168 Объявляет — using std::pow;
170 Объявляет — static const value_type val1( 1.0 );
172 Объявляет — bool reject( true );
174 Объявляет — time_vector h_opt( m_k_max+1 );
175 Объявляет — inv_time_vector work( m_k_max+1 );
177 Записывает в m_k_final значение 0
178 Объявляет — time_type new_h = dt;
182 Цикл — for( size_t k = 0 ; k <= m_current_k_opt+1 ; k++ )
184   Вызывает m_midpoint.set_steps( m_interval_sequence[k] )
185   Если ( k == 0 )
187     Вызывает m_midpoint.do_step( system , in , dxdt , t , out , dt , m_mp_states[k].m_v , m_derivs[k])
189   Иначе
191     Вызывает m_midpoint.do_step( system , in , dxdt , t , m_table[k-1].m_v , dt , m_mp_states[k].m_v , m_derivs[k] )
192     Вызывает extrapolate( k , m_table , m_coeff , out )
194     Вызывает m_algebra.for_each3( m_err.m_v , out , m_table[0].m_v , typename operations_type::template scale_sum2< value_type , value_type >( val1 , -val1 ) )
196     Объявляет — const value_type error = m_error_checker.error( m_algebra , in , dxdt , m_err.m_v , dt );
197     Записывает в h_opt[k] значение calc_h_opt( dt , error , k )
198     Записывает в work[k] значение static_cast<value_type>( m_cost[k] ) / h_opt[k]
200     Записывает в m_k_final значение k
202     Если ( (k == m_current_k_opt-1) || m_first )
204       Если ( error < 1.0 )
207         Записывает в reject значение false
208         Если ( (work[k] < KFAC2*work[k-1]) || (m_current_k_opt <= 2) )
211           Обновляет m_current_k_opt операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( static_cast<int>(m_k_max)-1 , max BOOST_PREVENT_MACRO_SUBSTITUTION( 2 , static_cast<int>(k)+1 ) )
212           Записывает в new_h значение h_opt[k] * static_cast<value_type>( m_cost[k+1] ) / static_cast<value_type>( m_cost[k] )
213         Иначе
214           Обновляет m_current_k_opt операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( static_cast<int>(m_k_max)-1 , max BOOST_PREVENT_MACRO_SUBSTITUTION( 2 , static_cast<int>(k) ) )
215           Записывает в new_h значение h_opt[k]
217         Выходит из ближайшего цикла или switch — break;
219       Иначе
219         Если ( should_reject( error , k ) && !m_first )
221           Записывает в reject значение true
222           Записывает в new_h значение h_opt[k]
223           Выходит из ближайшего цикла или switch — break;
226     Если ( k == m_current_k_opt )
228       Если ( error < 1.0 )
231         Записывает в reject значение false
232         Если ( (work[k-1] < KFAC2*work[k]) )
234           Обновляет m_current_k_opt операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION( 2 , static_cast<int>(m_current_k_opt)-1 )
235           Записывает в new_h значение h_opt[m_current_k_opt]
237         Иначе
237           Если ( (work[k] < KFAC2*work[k-1]) && !m_last_step_rejected )
239             Обновляет m_current_k_opt операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( static_cast<int>(m_k_max)-1 , static_cast<int>(m_current_k_opt)+1 )
240             Записывает в new_h значение h_opt[k]*static_cast<value_type>( m_cost[m_current_k_opt] ) / static_cast<value_type>( m_cost[k] )
241           Иначе
242             Записывает в new_h значение h_opt[m_current_k_opt]
243         Выходит из ближайшего цикла или switch — break;
245       Иначе
245         Если ( should_reject( error , k ) )
247           Записывает в reject значение true
248           Записывает в new_h значение h_opt[m_current_k_opt]
249           Выходит из ближайшего цикла или switch — break;
252     Если ( k == m_current_k_opt+1 )
254       Если ( error < 1.0 )
256         Записывает в reject значение false
257         Если ( work[k-2] < KFAC2*work[k-1] )
258           Обновляет m_current_k_opt операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION( 2 , static_cast<int>(m_current_k_opt)-1 )
259         Если ( (work[k] < KFAC2*work[m_current_k_opt]) && !m_last_step_rejected )
260           Обновляет m_current_k_opt операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( static_cast<int>(m_k_max)-1 , static_cast<int>(k) )
261         Записывает в new_h значение h_opt[m_current_k_opt]
262       Иначе
264         Записывает в reject значение true
265         Записывает в new_h значение h_opt[m_current_k_opt]
267       Выходит из ближайшего цикла или switch — break;
272 Если ( !reject )
276   Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
277   Вызывает sys( out , dxdt_new , t+dt )
280   Объявляет — value_type error = prepare_dense_output( m_k_final , in , dxdt , out , dxdt_new , dt );
282   Если ( error > static_cast<value_type>(10) )
284     Записывает в reject значение true
285     Записывает в new_h значение dt * pow BOOST_PREVENT_MACRO_SUBSTITUTION( error , static_cast<value_type>(-1)/(2*m_k_final+2) )
286   Иначе
287     Обновляет t операцией += с dt
291 Если ( !m_last_step_rejected || (new_h < dt) )
294   Если ( m_max_dt != static_cast<time_type>(0) )
296     Записывает в new_h значение detail::min_abs(m_max_dt, new_h)
298   Записывает в dt значение new_h
301 Записывает в m_last_step_rejected значение reject
302 Если ( reject )
303   Возвращает fail
304 Иначе
305   Возвращает success
```

<a id="sym-1707392"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 309 · function

```
void boost::numeric::odeint::bulirsch_stoer_dense_out::initialize(const StateType & x0,const time_type & t0,const time_type & dt0)
```

AST · строки 309–316

```
311 Вызывает m_resizer.adjust_size(x0, [this](auto&& arg) { return this->resize_impl<StateType>(std::forward<decltype(arg)>(arg)); })
312 Вызывает boost::numeric::odeint::copy( x0 , get_current_state() )
313 Записывает в m_t значение t0
314 Записывает в m_dt значение dt0
315 Вызывает reset()
```

<a id="sym-1707393"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::initialize::__anon8360e3330102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 311 · function

```
boost::numeric::odeint::bulirsch_stoer_dense_out::initialize::__anon8360e3330102(auto&& arg)
```

Лямбда AST · строки 311–311

```
311 Захват лямбды — [this]
311 Возвращает this->resize_impl<StateType>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707394"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 323 · function

```
std::pair<time_type,time_type> boost::numeric::odeint::bulirsch_stoer_dense_out::do_step(System system)
```

AST · строки 323–342

```
325 Если ( m_first )
327   Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
328   Вызывает sys( get_current_state() , get_current_deriv() , m_t )
331 Объявляет — failed_step_checker fail_checker;
332 Объявляет — controlled_step_result res = fail;
333 Записывает в m_t_last значение m_t
334 Цикл с условием — while( res == fail )
336   Записывает в res значение try_step( system , get_current_state() , get_current_deriv() , m_t , get_old_state() , get_old_deriv() , m_dt )
337   Записывает в m_first значение false
338   Вызывает fail_checker()
340 Вызывает toggle_current_state()
341 Возвращает std::make_pair( m_t_last , m_t )
```

<a id="sym-1707395"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::calc_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 346 · function

```
void boost::numeric::odeint::bulirsch_stoer_dense_out::calc_state(time_type t,StateOut & x) const
```

Передаёт управление do_interpolation с аргументами  t , x . Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает do_interpolation( t , x )
```

<a id="sym-1707396"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 351 · function

```
const state_type & boost::numeric::odeint::bulirsch_stoer_dense_out::current_state(void) const
```

Возвращает результат get_current_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 351–354

```
353 Возвращает get_current_state()
```

<a id="sym-1707397"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::current_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 356 · function

```
time_type boost::numeric::odeint::bulirsch_stoer_dense_out::current_time(void) const
```

AST · строки 356–359

```
358 Возвращает m_t
```

<a id="sym-1707398"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::previous_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 361 · function

```
const state_type & boost::numeric::odeint::bulirsch_stoer_dense_out::previous_state(void) const
```

Возвращает результат get_old_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 361–364

```
363 Возвращает get_old_state()
```

<a id="sym-1707399"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::previous_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 366 · function

```
time_type boost::numeric::odeint::bulirsch_stoer_dense_out::previous_time(void) const
```

AST · строки 366–369

```
368 Возвращает m_t_last
```

<a id="sym-1707400"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::current_time_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 371 · function

```
time_type boost::numeric::odeint::bulirsch_stoer_dense_out::current_time_step(void) const
```

AST · строки 371–374

```
373 Возвращает m_dt
```

<a id="sym-1707401"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 377 · function

```
void boost::numeric::odeint::bulirsch_stoer_dense_out::reset()
```

AST · строки 377–381

```
379 Записывает в m_first значение true
380 Записывает в m_last_step_rejected значение false
```

<a id="sym-1707402"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 384 · function

```
void boost::numeric::odeint::bulirsch_stoer_dense_out::adjust_size(const StateIn & x)
```

AST · строки 384–388

```
386 Вызывает resize_impl( x )
387 Вызывает m_midpoint.adjust_size( x )
```

<a id="sym-1707403"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::extrapolate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 399 · function

```
void boost::numeric::odeint::bulirsch_stoer_dense_out::extrapolate(size_t k,StateVector & table,const value_matrix & coeff,StateInOut & xest,size_t order_start_index=0)
```

AST с фрагментами · строки 399–412

```
402 Объявляет — static const value_type val1( 1.0 );
403 Цикл — for( int j=k-1 ; j>0 ; --j )
405   Вызывает m_algebra.for_each3( table[j-1].m_v , table[j].m_v , table[j-1].m_v , typename operations_type::template scale_sum2< value_type , value_type >( val1 + coeff[k + order_start_index][j + order_start_index] , -coeff[k + order_start_index][j + order_start_index] ) )
409 Вызывает m_algebra.for_each3( xest , table[0].m_v , xest , typename operations_type::template scale_sum2< value_type , value_type >( val1 + coeff[k + order_start_index][0 + order_start_index] , -coeff[k + order_start_index][0 + order_start_index]) )
```

<a id="sym-1707404"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::extrapolate_dense_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 416 · function

```
void boost::numeric::odeint::bulirsch_stoer_dense_out::extrapolate_dense_out(size_t k,StateVector & table,const value_matrix & coeff,size_t order_start_index=0)
```

AST с фрагментами · строки 416–430

```
420 Объявляет — static const value_type val1( 1.0 );
421 Цикл — for( int j=k ; j>1 ; --j )
423   Вызывает m_algebra.for_each3( table[j-1].m_v , table[j].m_v , table[j-1].m_v , typename operations_type::template scale_sum2< value_type , value_type >( val1 + coeff[k + order_start_index][j + order_start_index - 1] , -coeff[k + order_start_index][j + order_start_index - 1] ) )
427 Вызывает m_algebra.for_each3( table[0].m_v , table[1].m_v , table[0].m_v , typename operations_type::template scale_sum2< value_type , value_type >( val1 + coeff[k + order_start_index][order_start_index] , -coeff[k + order_start_index][order_start_index]) )
```

<a id="sym-1707405"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::calc_h_opt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 432 · function

```
time_type boost::numeric::odeint::bulirsch_stoer_dense_out::calc_h_opt(time_type h,value_type error,size_t k) const
```

AST с фрагментами · строки 432–449

```
434 Вызывает BOOST_USING_STD_MIN()
435 Вызывает BOOST_USING_STD_MAX()
436 Объявляет — using std::pow;
438 Объявляет — value_type expo = static_cast<value_type>(1)/(m_interval_sequence[k-1]);
439 Объявляет — value_type facmin = m_facmin_table[k];
440 Объявляет — value_type fac;
441 Если (error == 0.0)
442   Записывает в fac значение static_cast<value_type>(1)/facmin
443 Иначе
445   Записывает в fac значение STEPFAC2 / pow BOOST_PREVENT_MACRO_SUBSTITUTION( error / STEPFAC1 , expo )
446   Обновляет fac операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION( static_cast<value_type>( facmin/STEPFAC4 ) , min BOOST_PREVENT_MACRO_SUBSTITUTION( static_cast<value_type>(static_cast<value_type>(1)/facmin) , fac ) )
448 Возвращает h*fac
```

<a id="sym-1707406"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::in_convergence_window

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 451 · function

```
bool boost::numeric::odeint::bulirsch_stoer_dense_out::in_convergence_window(size_t k) const
```

AST · строки 451–456

```
453 Если ( (k == m_current_k_opt-1) && !m_last_step_rejected )
454   Возвращает true
455 Возвращает ( (k == m_current_k_opt) || (k == m_current_k_opt+1) )
```

<a id="sym-1707407"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::should_reject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 458 · function

```
bool boost::numeric::odeint::bulirsch_stoer_dense_out::should_reject(value_type error,size_t k) const
```

AST · строки 458–473

```
460 Если ( k == m_current_k_opt-1 )
462   Объявляет — const value_type d = m_interval_sequence[m_current_k_opt] * m_interval_sequence[m_current_k_opt+1] / (m_interval_sequence[0]*m_interval_sequence[0]);
465   Возвращает ( error > d*d )
467 Иначе
467   Если ( k == m_current_k_opt )
469     Объявляет — const value_type d = m_interval_sequence[m_current_k_opt+1] / m_interval_sequence[0];
470     Возвращает ( error > d*d )
471   Иначе
472     Возвращает error > 1.0
```

<a id="sym-1707408"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::prepare_dense_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 476 · function

```
value_type boost::numeric::odeint::bulirsch_stoer_dense_out::prepare_dense_output(int k,const StateIn1 & x_start,const DerivIn1 & dxdt_start,const StateIn2 &,const DerivIn2 &,time_type dt)
```

AST с фрагментами · строки 476–534

```
490 Цикл — for( int j = 0 ; j<=k ; j++ )
493   Объявляет — const value_type d = m_interval_sequence[j] / ( static_cast<value_type>(2) * dt );
494   Объявляет — value_type f = 1.0;
495   Цикл — for( int kappa = 0 ; kappa <= 2*j+1 ; ++kappa )
497     Вызывает calculate_finite_difference( j , kappa , f , dxdt_start )
498     Обновляет f операцией *= с d
501   Если ( j > 0 )
502     Вызывает extrapolate_dense_out( j , m_mp_states , m_coeff )
505 Объявляет — time_type d = dt/2;
508 Цикл — for( int kappa = 0 ; kappa<=2*k+1 ; kappa++ )
510   Цикл — for( int j=1 ; j<=(k-kappa/2) ; ++j )
511     Вызывает extrapolate_dense_out( j , m_diffs[kappa] , m_coeff , kappa/2 )
516   Вызывает m_algebra.for_each1( m_diffs[kappa][0].m_v , typename operations_type::template scale< time_type >( static_cast<time_type>(d) ) )
518   Обновляет d операцией *= с dt/(2*(kappa+2))
526 Объявляет — value_type error = 0.0;
527 Если ( m_control_interpolation )
529   Вызывает boost::numeric::odeint::copy( m_diffs[2*k+1][0].m_v , m_err.m_v )
530   Записывает в error значение m_error_checker.error( m_algebra , x_start , dxdt_start , m_err.m_v , dt )
533 Возвращает error
```

<a id="sym-1707409"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::calculate_finite_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 537 · function

```
void boost::numeric::odeint::bulirsch_stoer_dense_out::calculate_finite_difference(size_t j,size_t kappa,value_type fac,const DerivIn & dxdt)
```

AST с фрагментами · строки 537–572

```
539 Объявляет — const int m = m_interval_sequence[j]/2-1;
540 Если ( kappa == 0)
542   Вызывает m_algebra.for_each2( m_diffs[0][j].m_v , m_derivs[j][m].m_v , typename operations_type::template scale_sum1< value_type >( fac ) )
545 Иначе
548   Объявляет — const int j_diffs = j - kappa/2;
550   Вызывает m_algebra.for_each2( m_diffs[kappa][j_diffs].m_v , m_derivs[j][m+kappa].m_v , typename operations_type::template scale_sum1< value_type >( fac ) )
552   Объявляет — value_type sign = -1.0;
553   Объявляет — int c = 1;
555   Цикл — for( int i = m+static_cast<int>(kappa)-2 ; i >= m-static_cast<int>(kappa) ; i -= 2 )
557     Если ( i >= 0 )
559       Вызывает m_algebra.for_each3( m_diffs[kappa][j_diffs].m_v , m_diffs[kappa][j_diffs].m_v , m_derivs[j][i].m_v , typename operations_type::template scale_sum2< value_type , value_type >( 1.0 , sign * fac * boost::math::binomial_coefficient< value_type >( kappa , c ) ) )
563     Иначе
565       Вызывает m_algebra.for_each3( m_diffs[kappa][j_diffs].m_v , m_diffs[kappa][j_diffs].m_v , dxdt , typename operations_type::template scale_sum2< value_type , value_type >( 1.0 , sign * fac ) )
568     Обновляет sign операцией *= с -1
569     Операция — ++c
```

<a id="sym-1707410"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::do_interpolation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 575 · function

```
void boost::numeric::odeint::bulirsch_stoer_dense_out::do_interpolation(time_type t,StateOut & out) const
```

AST с фрагментами · строки 575–592

```
579 Объявляет — const value_type theta = 2 * get_unit_value( (t - m_t_last) / (m_t - m_t_last) ) - 1;
583 Вызывает boost::numeric::odeint::copy( m_mp_states[0].m_v , out )
585 Объявляет — value_type theta_pow( theta );
586 Цикл — for( size_t i=0 ; i<=2*m_k_final+1 ; ++i )
588   Вызывает m_algebra.for_each3( out , out , m_diffs[i][0].m_v , typename operations_type::template scale_sum2< value_type >( static_cast<value_type>(1) , theta_pow ) )
590   Обновляет theta_pow операцией *= с theta
```

<a id="sym-1707411"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 596 · function

```
bool boost::numeric::odeint::bulirsch_stoer_dense_out::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 596–618

```
598 Объявляет — bool resized( false );
600 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x1 , x , typename is_resizeable<state_type>::type() )
601 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x2 , x , typename is_resizeable<state_type>::type() )
602 Обновляет resized операцией |= с adjust_size_by_resizeability( m_dxdt1 , x , typename is_resizeable<state_type>::type() )
603 Обновляет resized операцией |= с adjust_size_by_resizeability( m_dxdt2 , x , typename is_resizeable<state_type>::type() )
604 Обновляет resized операцией |= с adjust_size_by_resizeability( m_err , x , typename is_resizeable<state_type>::type() )
606 Цикл — for( size_t i = 0 ; i < m_k_max ; ++i )
607   Обновляет resized операцией |= с adjust_size_by_resizeability( m_table[i] , x , typename is_resizeable<state_type>::type() )
608 Цикл — for( size_t i = 0 ; i < m_k_max+1 ; ++i )
609   Обновляет resized операцией |= с adjust_size_by_resizeability( m_mp_states[i] , x , typename is_resizeable<state_type>::type() )
610 Цикл — for( size_t i = 0 ; i < m_k_max+1 ; ++i )
611   Цикл — for( size_t j = 0 ; j < m_derivs[i].size() ; ++j )
612     Обновляет resized операцией |= с adjust_size_by_resizeability( m_derivs[i][j] , x , typename is_resizeable<deriv_type>::type() )
613 Цикл — for( size_t i = 0 ; i < 2*m_k_max+2 ; ++i )
614   Цикл — for( size_t j = 0 ; j < m_diffs[i].size() ; ++j )
615     Обновляет resized операцией |= с adjust_size_by_resizeability( m_diffs[i][j] , x , typename is_resizeable<deriv_type>::type() )
617 Возвращает resized
```

<a id="sym-1707412"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::get_current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 621 · function

```
state_type & boost::numeric::odeint::bulirsch_stoer_dense_out::get_current_state(void)
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x1.m_v, при ложном — m_x2.m_v.

Границы Ctags · строки 621–624

```
623 Возвращает m_current_state_x1 ? m_x1.m_v : m_x2.m_v
```

<a id="sym-1707413"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::get_current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 626 · function

```
const state_type & boost::numeric::odeint::bulirsch_stoer_dense_out::get_current_state(void) const
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x1.m_v, при ложном — m_x2.m_v.

Границы Ctags · строки 626–629

```
628 Возвращает m_current_state_x1 ? m_x1.m_v : m_x2.m_v
```

<a id="sym-1707414"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::get_old_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 631 · function

```
state_type & boost::numeric::odeint::bulirsch_stoer_dense_out::get_old_state(void)
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x2.m_v, при ложном — m_x1.m_v.

Границы Ctags · строки 631–634

```
633 Возвращает m_current_state_x1 ? m_x2.m_v : m_x1.m_v
```

<a id="sym-1707415"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::get_old_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 636 · function

```
const state_type & boost::numeric::odeint::bulirsch_stoer_dense_out::get_old_state(void) const
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x2.m_v, при ложном — m_x1.m_v.

Границы Ctags · строки 636–639

```
638 Возвращает m_current_state_x1 ? m_x2.m_v : m_x1.m_v
```

<a id="sym-1707416"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::get_current_deriv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 641 · function

```
deriv_type & boost::numeric::odeint::bulirsch_stoer_dense_out::get_current_deriv(void)
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_dxdt1.m_v, при ложном — m_dxdt2.m_v.

Границы Ctags · строки 641–644

```
643 Возвращает m_current_state_x1 ? m_dxdt1.m_v : m_dxdt2.m_v
```

<a id="sym-1707417"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::get_current_deriv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 646 · function

```
const deriv_type & boost::numeric::odeint::bulirsch_stoer_dense_out::get_current_deriv(void) const
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_dxdt1.m_v, при ложном — m_dxdt2.m_v.

Границы Ctags · строки 646–649

```
648 Возвращает m_current_state_x1 ? m_dxdt1.m_v : m_dxdt2.m_v
```

<a id="sym-1707418"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::get_old_deriv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 651 · function

```
deriv_type & boost::numeric::odeint::bulirsch_stoer_dense_out::get_old_deriv(void)
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_dxdt2.m_v, при ложном — m_dxdt1.m_v.

Границы Ctags · строки 651–654

```
653 Возвращает m_current_state_x1 ? m_dxdt2.m_v : m_dxdt1.m_v
```

<a id="sym-1707419"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::get_old_deriv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 656 · function

```
const deriv_type & boost::numeric::odeint::bulirsch_stoer_dense_out::get_old_deriv(void) const
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_dxdt2.m_v, при ложном — m_dxdt1.m_v.

Границы Ctags · строки 656–659

```
658 Возвращает m_current_state_x1 ? m_dxdt2.m_v : m_dxdt1.m_v
```

<a id="sym-1707420"></a>

## boost::numeric::odeint::bulirsch_stoer_dense_out::toggle_current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/bulirsch_stoer_dense_out.hpp, строка 662 · function

```
void boost::numeric::odeint::bulirsch_stoer_dense_out::toggle_current_state(void)
```

AST · строки 662–665

```
664 Записывает в m_current_state_x1 значение ! m_current_state_x1
```

<a id="sym-1707421"></a>

## boost::numeric::odeint::default_order_adjuster::default_order_adjuster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 52 · function

```
boost::numeric::odeint::default_order_adjuster::default_order_adjuster(const algebra_type & algebra=algebra_type ())
```

AST · строки 52–54

```
53 Инициализирует — : m_algebra( algebra )
54 Пустое тело функции.
```

<a id="sym-1707422"></a>

## boost::numeric::odeint::default_order_adjuster::adjust_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 56 · function

```
size_t boost::numeric::odeint::default_order_adjuster::adjust_order(size_t order,size_t init,std::array<wrapped_state_type,4> & xerr)
```

AST · строки 56–108

```
58 Объявляет — using std::abs;
60 Объявляет — value_type errc = abs(m_algebra.norm_inf(xerr[2].m_v));
62 Объявляет — value_type errm1 = 3*errc;
63 Объявляет — value_type errm2 = 3*errc;
65 Если (order > 2)
67   Записывает в errm2 значение abs(m_algebra.norm_inf(xerr[0].m_v))
69 Если (order >= 2)
71   Записывает в errm1 значение abs(m_algebra.norm_inf(xerr[1].m_v))
74 Объявляет — size_t o_new = order;
76 Если (order == 2 && errm1 <= 0.5*errc)
78   Записывает в o_new значение order - 1
80 Иначе
80   Если (order > 2 && errm2 < errc && errm1 < errc)
82     Записывает в o_new значение order - 1
85 Если (init < order)
87   Возвращает order+1
89 Иначе
89   Если (o_new == order - 1)
91     Возвращает order-1
93   Иначе
93     Если (order <= MaxOrder)
95       Объявляет — value_type errp = abs(m_algebra.norm_inf(xerr[3].m_v));
97       Если (order > 1 && errm1 < errc && errp)
99         Возвращает order-1
101       Иначе
101         Если (order < MaxOrder && errp < (0.5-0.25*order/MaxOrder) * errc)
103           Возвращает order+1
107 Возвращает order
```

<a id="sym-1707423"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::controlled_adams_bashforth_moulton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 157 · function

```
boost::numeric::odeint::controlled_adams_bashforth_moulton::controlled_adams_bashforth_moulton(step_adjuster_type step_adjuster=step_adjuster_type ())
```

AST · строки 157–161

```
158 Инициализирует — :m_stepper(), m_dxdt_resizer(), m_xerr_resizer(), m_xnew_resizer(), m_step_adjuster( step_adjuster ), m_order_adjuster()
161 Пустое тело функции.
```

<a id="sym-1707424"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 164 · function

```
void boost::numeric::odeint::controlled_adams_bashforth_moulton::initialize(ExplicitStepper stepper,System system,state_type & inOut,time_type & t,time_type dt)
```

Передаёт управление m_stepper.initialize с аргументами stepper, system, inOut, t, dt. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает m_stepper.initialize(stepper, system, inOut, t, dt)
```

<a id="sym-1707425"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 170 · function

```
void boost::numeric::odeint::controlled_adams_bashforth_moulton::initialize(System system,state_type & inOut,time_type & t,time_type dt)
```

Передаёт управление m_stepper.initialize с аргументами system, inOut, t, dt. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает m_stepper.initialize(system, inOut, t, dt)
```

<a id="sym-1707426"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::initialize_controlled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 176 · function

```
void boost::numeric::odeint::controlled_adams_bashforth_moulton::initialize_controlled(ExplicitStepper stepper,System system,state_type & inOut,time_type & t,time_type & dt)
```

AST · строки 176–204

```
178 Вызывает reset()
179 Объявляет — coeff_type &coeff = m_stepper.coeff();
181 Вызывает m_dxdt_resizer.adjust_size(inOut, [this](auto&& arg) { return this->resize_dxdt_impl<state_type>(std::forward<decltype(arg)>(arg)); })
183 Объявляет — controlled_step_result res = fail;
185 Цикл — for( size_t i=0 ; i<order_value; ++i )
187   Тело цикла — do
189     Записывает в res значение stepper.try_step( system, inOut, t, dt )
187   Условие продолжения — (res != success)
193   Вызывает system( inOut , m_dxdt.m_v , t )
195   Вызывает coeff.predict(t-dt, dt)
196   Вызывает coeff.do_step(m_dxdt.m_v)
197   Вызывает coeff.confirm()
199   Если (coeff.m_eo < order_value)
201     Операция — ++coeff.m_eo
```

<a id="sym-1707427"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::initialize_controlled::__anone339034e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 181 · function

```
boost::numeric::odeint::controlled_adams_bashforth_moulton::initialize_controlled::__anone339034e0102(auto&& arg)
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [this]
181 Возвращает this->resize_dxdt_impl<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707428"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 207 · function

```
controlled_step_result boost::numeric::odeint::controlled_adams_bashforth_moulton::try_step(System system,state_type & inOut,time_type & t,time_type & dt)
```

AST · строки 207–219

```
209 Вызывает m_xnew_resizer.adjust_size(inOut, [this](auto&& arg) { return this->resize_xnew_impl<state_type>(std::forward<decltype(arg)>(arg)); })
211 Объявляет — controlled_step_result res = try_step(system, inOut, t, m_xnew.m_v, dt);
213 Если (res == success)
215   Вызывает boost::numeric::odeint::copy( m_xnew.m_v , inOut)
218 Возвращает res
```

<a id="sym-1707429"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::try_step::__anone339034e0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 209 · function

```
boost::numeric::odeint::controlled_adams_bashforth_moulton::try_step::__anone339034e0202(auto&& arg)
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — [this]
209 Возвращает this->resize_xnew_impl<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707430"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 222 · function

```
controlled_step_result boost::numeric::odeint::controlled_adams_bashforth_moulton::try_step(System system,const state_type & in,time_type & t,state_type & out,time_type & dt)
```

AST с фрагментами · строки 222–277

```
224 Вызывает m_xerr_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_xerr_impl<state_type>(std::forward<decltype(arg)>(arg)); })
225 Вызывает m_dxdt_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_dxdt_impl<state_type>(std::forward<decltype(arg)>(arg)); })
227 Вызывает m_stepper.do_step_impl(system, in, t, out, dt, m_xerr[2].m_v)
229 Объявляет — coeff_type &coeff = m_stepper.coeff();
231 Объявляет — time_type dtPrev = dt;
232 Записывает в dt значение m_step_adjuster.adjust_stepsize(coeff.m_eo, dt, m_xerr[2].m_v, out, m_stepper.dxdt() )
234 Если (dt / dtPrev >= step_adjuster_type::threshold())
236   Вызывает system(out, m_dxdt.m_v, t+dtPrev)
238   Вызывает coeff.do_step(m_dxdt.m_v)
239   Вызывает coeff.confirm()
241   Обновляет t операцией += с dtPrev
243   Объявляет — size_t eo = coeff.m_eo;
246   Объявляет — double factor = 1;
247   Объявляет — algebra_type m_algebra;
249   Вызывает m_algebra.for_each2(m_xerr[2].m_v, coeff.phi[1][eo].m_v, typename operations_type::template scale_sum1<double>(factor*dt*(coeff.gs[eo])))
252   Если (eo > 1)
254     Вызывает m_algebra.for_each2(m_xerr[1].m_v, coeff.phi[1][eo-1].m_v, typename operations_type::template scale_sum1<double>(factor*dt*(coeff.gs[eo-1])))
257   Если (eo > 2)
259     Вызывает m_algebra.for_each2(m_xerr[0].m_v, coeff.phi[1][eo-2].m_v, typename operations_type::template scale_sum1<double>(factor*dt*(coeff.gs[eo-2])))
262   Если (eo < order_value && coeff.m_eo < coeff.m_steps_init-1)
264     Вызывает m_algebra.for_each2(m_xerr[3].m_v, coeff.phi[1][eo+1].m_v, typename operations_type::template scale_sum1<double>(factor*dt*(coeff.gs[eo+1])))
269   Записывает в coeff.m_eo значение m_order_adjuster.adjust_order(coeff.m_eo, coeff.m_steps_init-1, m_xerr)
271   Возвращает success
273 Иначе
275   Возвращает fail
```

<a id="sym-1707431"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::try_step::__anone339034e0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 224 · function

```
boost::numeric::odeint::controlled_adams_bashforth_moulton::try_step::__anone339034e0302(auto&& arg)
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — [this]
224 Возвращает this->resize_xerr_impl<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707432"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::try_step::__anone339034e0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 225 · function

```
boost::numeric::odeint::controlled_adams_bashforth_moulton::try_step::__anone339034e0402(auto&& arg)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — [this]
225 Возвращает this->resize_dxdt_impl<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707433"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 279 · function

```
void boost::numeric::odeint::controlled_adams_bashforth_moulton::reset()
```

Передаёт управление m_stepper.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 279–279

```
279 Вызывает m_stepper.reset()
```

<a id="sym-1707434"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::resize_dxdt_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 283 · function

```
bool boost::numeric::odeint::controlled_adams_bashforth_moulton::resize_dxdt_impl(const StateType & x)
```

AST с фрагментами · строки 283–286

```
285 Возвращает adjust_size_by_resizeability( m_dxdt, x, typename is_resizeable<deriv_type>::type() )
```

<a id="sym-1707435"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::resize_xerr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 288 · function

```
bool boost::numeric::odeint::controlled_adams_bashforth_moulton::resize_xerr_impl(const StateType & x)
```

AST с фрагментами · строки 288–297

```
290 Объявляет — bool resized( false );
292 Цикл — for(size_t i=0; i<m_xerr.size(); ++i)
294   Обновляет resized операцией |= с adjust_size_by_resizeability( m_xerr[i], x, typename is_resizeable<state_type>::type() )
296 Возвращает resized
```

<a id="sym-1707436"></a>

## boost::numeric::odeint::controlled_adams_bashforth_moulton::resize_xnew_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_adams_bashforth_moulton.hpp, строка 299 · function

```
bool boost::numeric::odeint::controlled_adams_bashforth_moulton::resize_xnew_impl(const StateType & x)
```

AST с фрагментами · строки 299–302

```
301 Возвращает adjust_size_by_resizeability( m_xnew, x, typename is_resizeable<state_type>::type() )
```

<a id="sym-1707437"></a>

## boost::numeric::odeint::default_error_checker::default_error_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 64 · function

```
boost::numeric::odeint::default_error_checker::default_error_checker(value_type eps_abs=static_cast<value_type> (1.0e-6),value_type eps_rel=static_cast<value_type> (1.0e-6),value_type a_x=static_cast<value_type> (1),value_type a_dxdt=static_cast<value_type> (1))
```

AST · строки 64–70

```
69 Инициализирует — : m_eps_abs( eps_abs ) , m_eps_rel( eps_rel ) , m_a_x( a_x ) , m_a_dxdt( a_dxdt )
70 Пустое тело функции.
```

<a id="sym-1707438"></a>

## boost::numeric::odeint::default_error_checker::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 74 · function

```
value_type boost::numeric::odeint::default_error_checker::error(const State & x_old,const Deriv & dxdt_old,Err & x_err,Time dt) const
```

AST · строки 74–77

```
76 Возвращает error( algebra_type() , x_old , dxdt_old , x_err , dt )
```

<a id="sym-1707439"></a>

## boost::numeric::odeint::default_error_checker::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 80 · function

```
value_type boost::numeric::odeint::default_error_checker::error(algebra_type & algebra,const State & x_old,const Deriv & dxdt_old,Err & x_err,Time dt) const
```

AST с фрагментами · строки 80–90

```
82 Объявляет — using std::abs;
84 Вызывает algebra.for_each3( x_err , x_old , dxdt_old , typename operations_type::template rel_error< value_type >( m_eps_abs , m_eps_rel , m_a_x , m_a_dxdt * abs(get_unit_value( dt )) ) )
89 Возвращает algebra.norm_inf( x_err )
```

<a id="sym-1707440"></a>

## boost::numeric::odeint::default_step_adjuster::default_step_adjuster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 109 · function

```
boost::numeric::odeint::default_step_adjuster::default_step_adjuster(const time_type max_dt=static_cast<time_type> (0))
```

AST · строки 109–111

```
110 Инициализирует — : m_max_dt(max_dt)
111 Пустое тело функции.
```

<a id="sym-1707441"></a>

## boost::numeric::odeint::default_step_adjuster::decrease_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 114 · function

```
time_type boost::numeric::odeint::default_step_adjuster::decrease_step(time_type dt,const value_type error,const int error_order) const
```

AST с фрагментами · строки 114–130

```
117 Вызывает BOOST_USING_STD_MIN()
118 Вызывает BOOST_USING_STD_MAX()
119 Объявляет — using std::pow;
121 Обновляет dt операцией *= max с BOOST_PREVENT_MACRO_SUBSTITUTION( static_cast<value_type>( static_cast<value_type>(9) / static_cast<value_type>(10) * pow(error, static_cast<value_type>(-1) / (error_order - 1))), static_cast<value_type>( static_cast<value_type>(1) / static_cast<value_type> (5)))
126 Если (m_max_dt != static_cast<time_type >(0))
128   Записывает в dt значение detail::min_abs(dt, m_max_dt)
129 Возвращает dt
```

<a id="sym-1707442"></a>

## boost::numeric::odeint::default_step_adjuster::increase_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 132 · function

```
time_type boost::numeric::odeint::default_step_adjuster::increase_step(time_type dt,value_type error,const int stepper_order) const
```

AST с фрагментами · строки 132–155

```
135 Вызывает BOOST_USING_STD_MIN()
136 Вызывает BOOST_USING_STD_MAX()
137 Объявляет — using std::pow;
140 Если (error < 0.5)
143   Обновляет error операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION ( static_cast<value_type>( pow( static_cast<value_type>(5.0) , -static_cast<value_type>(stepper_order) ) ) , error)
148   Обновляет dt операцией *= с static_cast<value_type>(9)/static_cast<value_type>(10) * pow(error, static_cast<value_type>(-1) / stepper_order)
150   Если (m_max_dt != static_cast<time_type >(0))
152     Записывает в dt значение detail::min_abs(dt, m_max_dt)
154 Возвращает dt
```

<a id="sym-1707443"></a>

## boost::numeric::odeint::default_step_adjuster::check_step_size_limit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 157 · function

```
bool boost::numeric::odeint::default_step_adjuster::check_step_size_limit(const time_type dt)
```

AST · строки 157–162

```
159 Если (m_max_dt != static_cast<time_type >(0))
160   Возвращает detail::less_eq_with_sign(dt, m_max_dt, dt)
161 Возвращает true
```

<a id="sym-1707444"></a>

## boost::numeric::odeint::default_step_adjuster::get_max_dt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 164 · function

```
time_type boost::numeric::odeint::default_step_adjuster::get_max_dt()
```

AST · строки 164–164

```
164 Возвращает m_max_dt
```

<a id="sym-1707445"></a>

## boost::numeric::odeint::controlled_runge_kutta::controlled_runge_kutta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 247 · function

```
boost::numeric::odeint::controlled_runge_kutta::controlled_runge_kutta(const error_checker_type & error_checker=error_checker_type (),const step_adjuster_type & step_adjuster=step_adjuster_type (),const stepper_type & stepper=stepper_type ())
```

AST · строки 247–253

```
252 Инициализирует — : m_stepper(stepper), m_error_checker(error_checker) , m_step_adjuster(step_adjuster)
253 Пустое тело функции.
```

<a id="sym-1707446"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 281 · function

```
controlled_step_result boost::numeric::odeint::controlled_runge_kutta::try_step(System system,StateInOut & x,time_type & t,time_type & dt)
```

Возвращает результат try_step_v1 с аргументами  system , x , t, dt . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает try_step_v1( system , x , t, dt )
```

<a id="sym-1707447"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 306 · function

```
controlled_step_result boost::numeric::odeint::controlled_runge_kutta::try_step(System system,const StateInOut & x,time_type & t,time_type & dt)
```

Возвращает результат try_step_v1 с аргументами  system , x , t, dt . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает try_step_v1( system , x , t, dt )
```

<a id="sym-1707448"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 338 · function

```
controlled_step_result boost::numeric::odeint::controlled_runge_kutta::try_step(System system,StateInOut & x,const DerivIn & dxdt,time_type & t,time_type & dt)
```

AST · строки 338–347

```
340 Вызывает m_xnew_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_m_xnew_impl<StateInOut>(std::forward<decltype(arg)>(arg)); })
341 Объявляет — controlled_step_result res = try_step( system , x , dxdt , t , m_xnew.m_v , dt );
342 Если ( res == success )
344   Вызывает boost::numeric::odeint::copy( m_xnew.m_v , x )
346 Возвращает res
```

<a id="sym-1707449"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 340 · function

```
boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040102(auto&& arg)
```

Лямбда AST · строки 340–340

```
340 Захват лямбды — [this]
340 Возвращает this->resize_m_xnew_impl<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707450"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 378 · function

```
boost::disable_if<boost::is_same<StateIn,time_type>,controlled_step_result>::type boost::numeric::odeint::controlled_runge_kutta::try_step(System system,const StateIn & in,time_type & t,StateOut & out,time_type & dt)
```

AST · строки 378–384

```
380 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
381 Вызывает m_dxdt_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_m_dxdt_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
382 Вызывает sys( in , m_dxdt.m_v , t )
383 Возвращает try_step( system , in , m_dxdt.m_v , t , out , dt )
```

<a id="sym-1707451"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 381 · function

```
boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040202(auto&& arg)
```

Лямбда AST · строки 381–381

```
381 Захват лямбды — [this]
381 Возвращает this->resize_m_dxdt_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707452"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 412 · function

```
controlled_step_result boost::numeric::odeint::controlled_runge_kutta::try_step(System system,const StateIn & in,const DerivIn & dxdt,time_type & t,StateOut & out,time_type & dt)
```

AST · строки 412–441

```
414 Объявляет — unwrapped_step_adjuster &step_adjuster = m_step_adjuster;
415 Если ( !step_adjuster.check_step_size_limit(dt) )
418   Записывает в dt значение step_adjuster.get_max_dt()
419   Возвращает fail
422 Вызывает m_xerr_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_m_xerr_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
425 Вызывает m_stepper.do_step( system , in , dxdt , t , out , dt , m_xerr.m_v )
427 Объявляет — value_type max_rel_err = m_error_checker.error( m_stepper.algebra() , in , dxdt , m_xerr.m_v , dt );
429 Если ( max_rel_err > 1.0 )
432   Записывает в dt значение step_adjuster.decrease_step(dt, max_rel_err, m_stepper.error_order())
433   Возвращает fail
434 Иначе
437   Обновляет t операцией += с dt
438   Записывает в dt значение step_adjuster.increase_step(dt, max_rel_err, m_stepper.stepper_order())
439   Возвращает success
```

<a id="sym-1707453"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 422 · function

```
boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040302(auto&& arg)
```

Лямбда AST · строки 422–422

```
422 Захват лямбды — [this]
422 Возвращает this->resize_m_xerr_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707454"></a>

## boost::numeric::odeint::controlled_runge_kutta::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 448 · function

```
void boost::numeric::odeint::controlled_runge_kutta::adjust_size(const StateType & x)
```

AST · строки 448–454

```
450 Вызывает resize_m_xerr_impl( x )
451 Вызывает resize_m_dxdt_impl( x )
452 Вызывает resize_m_xnew_impl( x )
453 Вызывает m_stepper.adjust_size( x )
```

<a id="sym-1707455"></a>

## boost::numeric::odeint::controlled_runge_kutta::stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 460 · function

```
stepper_type & boost::numeric::odeint::controlled_runge_kutta::stepper(void)
```

Границы Ctags · строки 460–463

```
462 Возвращает m_stepper
```

<a id="sym-1707456"></a>

## boost::numeric::odeint::controlled_runge_kutta::stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 469 · function

```
const stepper_type & boost::numeric::odeint::controlled_runge_kutta::stepper(void) const
```

Границы Ctags · строки 469–472

```
471 Возвращает m_stepper
```

<a id="sym-1707457"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 478 · function

```
controlled_step_result boost::numeric::odeint::controlled_runge_kutta::try_step_v1(System system,StateInOut & x,time_type & t,time_type & dt)
```

AST · строки 478–484

```
480 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
481 Вызывает m_dxdt_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_m_dxdt_impl<StateInOut>(std::forward<decltype(arg)>(arg)); })
482 Вызывает sys( x , m_dxdt.m_v ,t )
483 Возвращает try_step( system , x , m_dxdt.m_v , t , dt )
```

<a id="sym-1707458"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step_v1::__anonc9bbaa040402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 481 · function

```
boost::numeric::odeint::controlled_runge_kutta::try_step_v1::__anonc9bbaa040402(auto&& arg)
```

Лямбда AST · строки 481–481

```
481 Захват лямбды — [this]
481 Возвращает this->resize_m_dxdt_impl<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707459"></a>

## boost::numeric::odeint::controlled_runge_kutta::resize_m_xerr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 487 · function

```
bool boost::numeric::odeint::controlled_runge_kutta::resize_m_xerr_impl(const StateIn & x)
```

AST с фрагментами · строки 487–490

```
489 Возвращает adjust_size_by_resizeability( m_xerr , x , typename is_resizeable<state_type>::type() )
```

<a id="sym-1707460"></a>

## boost::numeric::odeint::controlled_runge_kutta::resize_m_dxdt_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 493 · function

```
bool boost::numeric::odeint::controlled_runge_kutta::resize_m_dxdt_impl(const StateIn & x)
```

AST с фрагментами · строки 493–496

```
495 Возвращает adjust_size_by_resizeability( m_dxdt , x , typename is_resizeable<deriv_type>::type() )
```

<a id="sym-1707461"></a>

## boost::numeric::odeint::controlled_runge_kutta::resize_m_xnew_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 499 · function

```
bool boost::numeric::odeint::controlled_runge_kutta::resize_m_xnew_impl(const StateIn & x)
```

AST с фрагментами · строки 499–502

```
501 Возвращает adjust_size_by_resizeability( m_xnew , x , typename is_resizeable<state_type>::type() )
```

<a id="sym-1707462"></a>

## boost::numeric::odeint::controlled_runge_kutta::controlled_runge_kutta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 584 · function

```
boost::numeric::odeint::controlled_runge_kutta::controlled_runge_kutta(const error_checker_type & error_checker=error_checker_type (),const step_adjuster_type & step_adjuster=step_adjuster_type (),const stepper_type & stepper=stepper_type ())
```

AST · строки 584–591

```
589 Инициализирует — : m_stepper( stepper ) , m_error_checker( error_checker ) , m_step_adjuster(step_adjuster) , m_first_call( true )
591 Пустое тело функции.
```

<a id="sym-1707463"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 617 · function

```
controlled_step_result boost::numeric::odeint::controlled_runge_kutta::try_step(System system,StateInOut & x,time_type & t,time_type & dt)
```

Возвращает результат try_step_v1 с аргументами  system , x , t , dt . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает try_step_v1( system , x , t , dt )
```

<a id="sym-1707464"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 643 · function

```
controlled_step_result boost::numeric::odeint::controlled_runge_kutta::try_step(System system,const StateInOut & x,time_type & t,time_type & dt)
```

Возвращает результат try_step_v1 с аргументами  system , x , t , dt . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–646

```
645 Возвращает try_step_v1( system , x , t , dt )
```

<a id="sym-1707465"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 679 · function

```
boost::disable_if<boost::is_same<StateIn,time_type>,controlled_step_result>::type boost::numeric::odeint::controlled_runge_kutta::try_step(System system,const StateIn & in,time_type & t,StateOut & out,time_type & dt)
```

AST · строки 679–686

```
681 Если ( m_dxdt_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_m_dxdt_impl<StateIn>(std::forward<decltype(arg)>(arg)); }) || m_first_call )
683   Вызывает initialize( system , in , t )
685 Возвращает try_step( system , in , m_dxdt.m_v , t , out , dt )
```

<a id="sym-1707466"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 681 · function

```
boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040502(auto&& arg)
```

Лямбда AST · строки 681–681

```
681 Захват лямбды — [this]
681 Возвращает this->resize_m_dxdt_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707467"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 714 · function

```
controlled_step_result boost::numeric::odeint::controlled_runge_kutta::try_step(System system,StateInOut & x,DerivInOut & dxdt,time_type & t,time_type & dt)
```

AST · строки 714–725

```
716 Вызывает m_xnew_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_m_xnew_impl<StateInOut>(std::forward<decltype(arg)>(arg)); })
717 Вызывает m_dxdt_new_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_m_dxdt_new_impl<StateInOut>(std::forward<decltype(arg)>(arg)); })
718 Объявляет — controlled_step_result res = try_step( system , x , dxdt , t , m_xnew.m_v , m_dxdtnew.m_v , dt );
719 Если ( res == success )
721   Вызывает boost::numeric::odeint::copy( m_xnew.m_v , x )
722   Вызывает boost::numeric::odeint::copy( m_dxdtnew.m_v , dxdt )
724 Возвращает res
```

<a id="sym-1707468"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 716 · function

```
boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040602(auto&& arg)
```

Лямбда AST · строки 716–716

```
716 Захват лямбды — [this]
716 Возвращает this->resize_m_xnew_impl<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707469"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 717 · function

```
boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040702(auto&& arg)
```

Лямбда AST · строки 717–717

```
717 Захват лямбды — [this]
717 Возвращает this->resize_m_dxdt_new_impl<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707470"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 753 · function

```
controlled_step_result boost::numeric::odeint::controlled_runge_kutta::try_step(System system,const StateIn & in,const DerivIn & dxdt_in,time_type & t,StateOut & out,DerivOut & dxdt_out,time_type & dt)
```

AST · строки 753–783

```
756 Объявляет — unwrapped_step_adjuster &step_adjuster = m_step_adjuster;
757 Если ( !step_adjuster.check_step_size_limit(dt) )
760   Записывает в dt значение step_adjuster.get_max_dt()
761   Возвращает fail
764 Вызывает m_xerr_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_m_xerr_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
768 Вызывает m_stepper.do_step( system , in , dxdt_in , t , out , dxdt_out , dt , m_xerr.m_v )
771 Объявляет — value_type max_rel_err = m_error_checker.error( m_stepper.algebra() , in , dxdt_in , m_xerr.m_v , dt );
773 Если ( max_rel_err > 1.0 )
776   Записывает в dt значение step_adjuster.decrease_step(dt, max_rel_err, m_stepper.error_order())
777   Возвращает fail
780 Обновляет t операцией += с dt
781 Записывает в dt значение step_adjuster.increase_step(dt, max_rel_err, m_stepper.stepper_order())
782 Возвращает success
```

<a id="sym-1707471"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 764 · function

```
boost::numeric::odeint::controlled_runge_kutta::try_step::__anonc9bbaa040802(auto&& arg)
```

Лямбда AST · строки 764–764

```
764 Захват лямбды — [this]
764 Возвращает this->resize_m_xerr_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707472"></a>

## boost::numeric::odeint::controlled_runge_kutta::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 789 · function

```
void boost::numeric::odeint::controlled_runge_kutta::reset(void)
```

Выполняет присваивание m_first_call из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 789–792

```
791 Записывает в m_first_call значение true
```

<a id="sym-1707473"></a>

## boost::numeric::odeint::controlled_runge_kutta::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 800 · function

```
void boost::numeric::odeint::controlled_runge_kutta::initialize(const DerivIn & deriv)
```

AST · строки 800–804

```
802 Вызывает boost::numeric::odeint::copy( deriv , m_dxdt.m_v )
803 Записывает в m_first_call значение false
```

<a id="sym-1707474"></a>

## boost::numeric::odeint::controlled_runge_kutta::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 815 · function

```
void boost::numeric::odeint::controlled_runge_kutta::initialize(System system,const StateIn & x,time_type t)
```

AST · строки 815–820

```
817 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
818 Вызывает sys( x , m_dxdt.m_v , t )
819 Записывает в m_first_call значение false
```

<a id="sym-1707475"></a>

## boost::numeric::odeint::controlled_runge_kutta::is_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 827 · function

```
bool boost::numeric::odeint::controlled_runge_kutta::is_initialized(void) const
```

Возвращает результат применения оператора ! к m_first_call.

AST · строки 827–830

```
829 Возвращает ! m_first_call
```

<a id="sym-1707476"></a>

## boost::numeric::odeint::controlled_runge_kutta::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 838 · function

```
void boost::numeric::odeint::controlled_runge_kutta::adjust_size(const StateType & x)
```

AST · строки 838–844

```
840 Вызывает resize_m_xerr_impl( x )
841 Вызывает resize_m_dxdt_impl( x )
842 Вызывает resize_m_dxdt_new_impl( x )
843 Вызывает resize_m_xnew_impl( x )
```

<a id="sym-1707477"></a>

## boost::numeric::odeint::controlled_runge_kutta::stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 851 · function

```
stepper_type & boost::numeric::odeint::controlled_runge_kutta::stepper(void)
```

Границы Ctags · строки 851–854

```
853 Возвращает m_stepper
```

<a id="sym-1707478"></a>

## boost::numeric::odeint::controlled_runge_kutta::stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 860 · function

```
const stepper_type & boost::numeric::odeint::controlled_runge_kutta::stepper(void) const
```

Границы Ctags · строки 860–863

```
862 Возвращает m_stepper
```

<a id="sym-1707479"></a>

## boost::numeric::odeint::controlled_runge_kutta::resize_m_xerr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 871 · function

```
bool boost::numeric::odeint::controlled_runge_kutta::resize_m_xerr_impl(const StateIn & x)
```

AST с фрагментами · строки 871–874

```
873 Возвращает adjust_size_by_resizeability( m_xerr , x , typename is_resizeable<state_type>::type() )
```

<a id="sym-1707480"></a>

## boost::numeric::odeint::controlled_runge_kutta::resize_m_dxdt_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 877 · function

```
bool boost::numeric::odeint::controlled_runge_kutta::resize_m_dxdt_impl(const StateIn & x)
```

AST с фрагментами · строки 877–880

```
879 Возвращает adjust_size_by_resizeability( m_dxdt , x , typename is_resizeable<deriv_type>::type() )
```

<a id="sym-1707481"></a>

## boost::numeric::odeint::controlled_runge_kutta::resize_m_dxdt_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 883 · function

```
bool boost::numeric::odeint::controlled_runge_kutta::resize_m_dxdt_new_impl(const StateIn & x)
```

AST с фрагментами · строки 883–886

```
885 Возвращает adjust_size_by_resizeability( m_dxdtnew , x , typename is_resizeable<deriv_type>::type() )
```

<a id="sym-1707482"></a>

## boost::numeric::odeint::controlled_runge_kutta::resize_m_xnew_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 889 · function

```
bool boost::numeric::odeint::controlled_runge_kutta::resize_m_xnew_impl(const StateIn & x)
```

AST с фрагментами · строки 889–892

```
891 Возвращает adjust_size_by_resizeability( m_xnew , x , typename is_resizeable<state_type>::type() )
```

<a id="sym-1707483"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 896 · function

```
controlled_step_result boost::numeric::odeint::controlled_runge_kutta::try_step_v1(System system,StateInOut & x,time_type & t,time_type & dt)
```

AST · строки 896–903

```
898 Если ( m_dxdt_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_m_dxdt_impl<StateInOut>(std::forward<decltype(arg)>(arg)); }) || m_first_call )
900   Вызывает initialize( system , x , t )
902 Возвращает try_step( system , x , m_dxdt.m_v , t , dt )
```

<a id="sym-1707484"></a>

## boost::numeric::odeint::controlled_runge_kutta::try_step_v1::__anonc9bbaa040902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/controlled_runge_kutta.hpp, строка 898 · function

```
boost::numeric::odeint::controlled_runge_kutta::try_step_v1::__anonc9bbaa040902(auto&& arg)
```

Лямбда AST · строки 898–898

```
898 Захват лямбды — [this]
898 Возвращает this->resize_m_dxdt_impl<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707485"></a>

## boost::numeric::odeint::dense_output_runge_kutta::dense_output_runge_kutta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 91 · function

```
boost::numeric::odeint::dense_output_runge_kutta::dense_output_runge_kutta(const stepper_type & stepper=stepper_type ())
```

AST · строки 91–95

```
92 Инициализирует — : m_stepper( stepper ) , m_resizer() , m_x1() , m_x2() , m_current_state_x1( true ) , m_t() , m_t_old() , m_dt()
95 Пустое тело функции.
```

<a id="sym-1707486"></a>

## boost::numeric::odeint::dense_output_runge_kutta::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 106 · function

```
void boost::numeric::odeint::dense_output_runge_kutta::initialize(const StateType & x0,time_type t0,time_type dt0)
```

AST · строки 106–112

```
108 Вызывает m_resizer.adjust_size(x0, [this](auto&& arg) { return this->resize_impl<StateType>(std::forward<decltype(arg)>(arg)); })
109 Вызывает boost::numeric::odeint::copy( x0 , get_current_state() )
110 Записывает в m_t значение t0
111 Записывает в m_dt значение dt0
```

<a id="sym-1707487"></a>

## boost::numeric::odeint::dense_output_runge_kutta::initialize::__anon07869c8d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 108 · function

```
boost::numeric::odeint::dense_output_runge_kutta::initialize::__anon07869c8d0102(auto&& arg)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [this]
108 Возвращает this->resize_impl<StateType>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707488"></a>

## boost::numeric::odeint::dense_output_runge_kutta::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 123 · function

```
std::pair<time_type,time_type> boost::numeric::odeint::dense_output_runge_kutta::do_step(System system)
```

AST · строки 123–130

```
125 Вызывает m_stepper.do_step( system , get_current_state() , m_t , get_old_state() , m_dt )
126 Записывает в m_t_old значение m_t
127 Обновляет m_t операцией += с m_dt
128 Вызывает toggle_current_state()
129 Возвращает std::make_pair( m_t_old , m_t )
```

<a id="sym-1707489"></a>

## boost::numeric::odeint::dense_output_runge_kutta::calc_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 143 · function

```
void boost::numeric::odeint::dense_output_runge_kutta::calc_state(time_type t,StateOut & x) const
```

AST · строки 143–150

```
145 Если ( t == current_time() )
147   Вызывает boost::numeric::odeint::copy( get_current_state() , x )
149 Вызывает m_stepper.calc_state( x , t , get_old_state() , m_t_old , get_current_state() , m_t )
```

<a id="sym-1707490"></a>

## boost::numeric::odeint::dense_output_runge_kutta::calc_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 159 · function

```
void boost::numeric::odeint::dense_output_runge_kutta::calc_state(time_type t,const StateOut & x) const
```

AST · строки 159–162

```
161 Вызывает m_stepper.calc_state( x , t , get_old_state() , m_t_old , get_current_state() , m_t )
```

<a id="sym-1707491"></a>

## boost::numeric::odeint::dense_output_runge_kutta::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 169 · function

```
void boost::numeric::odeint::dense_output_runge_kutta::adjust_size(const StateType & x)
```

AST · строки 169–173

```
171 Вызывает resize_impl( x )
172 Вызывает m_stepper.stepper().resize( x )
```

<a id="sym-1707492"></a>

## boost::numeric::odeint::dense_output_runge_kutta::current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 179 · function

```
const state_type & boost::numeric::odeint::dense_output_runge_kutta::current_state(void) const
```

Возвращает результат get_current_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 179–182

```
181 Возвращает get_current_state()
```

<a id="sym-1707493"></a>

## boost::numeric::odeint::dense_output_runge_kutta::current_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 188 · function

```
time_type boost::numeric::odeint::dense_output_runge_kutta::current_time(void) const
```

AST · строки 188–191

```
190 Возвращает m_t
```

<a id="sym-1707494"></a>

## boost::numeric::odeint::dense_output_runge_kutta::previous_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 197 · function

```
const state_type & boost::numeric::odeint::dense_output_runge_kutta::previous_state(void) const
```

Возвращает результат get_old_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 197–200

```
199 Возвращает get_old_state()
```

<a id="sym-1707495"></a>

## boost::numeric::odeint::dense_output_runge_kutta::previous_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 206 · function

```
time_type boost::numeric::odeint::dense_output_runge_kutta::previous_time(void) const
```

AST · строки 206–209

```
208 Возвращает m_t_old
```

<a id="sym-1707496"></a>

## boost::numeric::odeint::dense_output_runge_kutta::current_time_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 215 · function

```
time_type boost::numeric::odeint::dense_output_runge_kutta::current_time_step(void) const
```

AST · строки 215–218

```
217 Возвращает m_dt
```

<a id="sym-1707497"></a>

## boost::numeric::odeint::dense_output_runge_kutta::get_current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 223 · function

```
state_type & boost::numeric::odeint::dense_output_runge_kutta::get_current_state(void)
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x1.m_v, при ложном — m_x2.m_v.

Границы Ctags · строки 223–226

```
225 Возвращает m_current_state_x1 ? m_x1.m_v : m_x2.m_v
```

<a id="sym-1707498"></a>

## boost::numeric::odeint::dense_output_runge_kutta::get_current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 228 · function

```
const state_type & boost::numeric::odeint::dense_output_runge_kutta::get_current_state(void) const
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x1.m_v, при ложном — m_x2.m_v.

Границы Ctags · строки 228–231

```
230 Возвращает m_current_state_x1 ? m_x1.m_v : m_x2.m_v
```

<a id="sym-1707499"></a>

## boost::numeric::odeint::dense_output_runge_kutta::get_old_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 233 · function

```
state_type & boost::numeric::odeint::dense_output_runge_kutta::get_old_state(void)
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x2.m_v, при ложном — m_x1.m_v.

Границы Ctags · строки 233–236

```
235 Возвращает m_current_state_x1 ? m_x2.m_v : m_x1.m_v
```

<a id="sym-1707500"></a>

## boost::numeric::odeint::dense_output_runge_kutta::get_old_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 238 · function

```
const state_type & boost::numeric::odeint::dense_output_runge_kutta::get_old_state(void) const
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x2.m_v, при ложном — m_x1.m_v.

Границы Ctags · строки 238–241

```
240 Возвращает m_current_state_x1 ? m_x2.m_v : m_x1.m_v
```

<a id="sym-1707501"></a>

## boost::numeric::odeint::dense_output_runge_kutta::toggle_current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 243 · function

```
void boost::numeric::odeint::dense_output_runge_kutta::toggle_current_state(void)
```

AST · строки 243–246

```
245 Записывает в m_current_state_x1 значение ! m_current_state_x1
```

<a id="sym-1707502"></a>

## boost::numeric::odeint::dense_output_runge_kutta::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 250 · function

```
bool boost::numeric::odeint::dense_output_runge_kutta::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 250–256

```
252 Объявляет — bool resized = false;
253 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x1 , x , typename is_resizeable<state_type>::type() )
254 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x2 , x , typename is_resizeable<state_type>::type() )
255 Возвращает resized
```

<a id="sym-1707503"></a>

## boost::numeric::odeint::dense_output_runge_kutta::dense_output_runge_kutta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 304 · function

```
boost::numeric::odeint::dense_output_runge_kutta::dense_output_runge_kutta(const controlled_stepper_type & stepper=controlled_stepper_type ())
```

AST · строки 304–310

```
305 Инициализирует — : m_stepper( stepper ) , m_resizer() , m_current_state_x1( true ) , m_x1() , m_x2() , m_dxdt1() , m_dxdt2() , m_t() , m_t_old() , m_dt() , m_is_deriv_initialized( false )
310 Пустое тело функции.
```

<a id="sym-1707504"></a>

## boost::numeric::odeint::dense_output_runge_kutta::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 314 · function

```
void boost::numeric::odeint::dense_output_runge_kutta::initialize(const StateType & x0,time_type t0,time_type dt0)
```

AST · строки 314–321

```
316 Вызывает m_resizer.adjust_size(x0, [this](auto&& arg) { return this->resize<StateType>(std::forward<decltype(arg)>(arg)); })
317 Вызывает boost::numeric::odeint::copy( x0 , get_current_state() )
318 Записывает в m_t значение t0
319 Записывает в m_dt значение dt0
320 Записывает в m_is_deriv_initialized значение false
```

<a id="sym-1707505"></a>

## boost::numeric::odeint::dense_output_runge_kutta::initialize::__anon07869c8d0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 316 · function

```
boost::numeric::odeint::dense_output_runge_kutta::initialize::__anon07869c8d0202(auto&& arg)
```

Лямбда AST · строки 316–316

```
316 Захват лямбды — [this]
316 Возвращает this->resize<StateType>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707506"></a>

## boost::numeric::odeint::dense_output_runge_kutta::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 324 · function

```
std::pair<time_type,time_type> boost::numeric::odeint::dense_output_runge_kutta::do_step(System system)
```

AST · строки 324–345

```
326 Если ( !m_is_deriv_initialized )
328   Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
329   Вызывает sys( get_current_state() , get_current_deriv() , m_t )
330   Записывает в m_is_deriv_initialized значение true
333 Объявляет — failed_step_checker fail_checker;
334 Объявляет — controlled_step_result res = fail;
335 Записывает в m_t_old значение m_t
336 Тело цикла — do
338   Записывает в res значение m_stepper.try_step( system , get_current_state() , get_current_deriv() , m_t , get_old_state() , get_old_deriv() , m_dt )
340   Вызывает fail_checker()
336 Условие продолжения — ( res == fail )
343 Вызывает toggle_current_state()
344 Возвращает std::make_pair( m_t_old , m_t )
```

<a id="sym-1707507"></a>

## boost::numeric::odeint::dense_output_runge_kutta::calc_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 352 · function

```
void boost::numeric::odeint::dense_output_runge_kutta::calc_state(time_type t,StateOut & x) const
```

AST · строки 352–356

```
354 Вызывает m_stepper.stepper().calc_state( t , x , get_old_state() , get_old_deriv() , m_t_old , get_current_state() , get_current_deriv() , m_t )
```

<a id="sym-1707508"></a>

## boost::numeric::odeint::dense_output_runge_kutta::calc_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 359 · function

```
void boost::numeric::odeint::dense_output_runge_kutta::calc_state(time_type t,const StateOut & x) const
```

AST · строки 359–363

```
361 Вызывает m_stepper.stepper().calc_state( t , x , get_old_state() , get_old_deriv() , m_t_old , get_current_state() , get_current_deriv() , m_t )
```

<a id="sym-1707509"></a>

## boost::numeric::odeint::dense_output_runge_kutta::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 367 · function

```
bool boost::numeric::odeint::dense_output_runge_kutta::resize(const StateIn & x)
```

AST с фрагментами · строки 367–375

```
369 Объявляет — bool resized = false;
370 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x1 , x , typename is_resizeable<state_type>::type() )
371 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x2 , x , typename is_resizeable<state_type>::type() )
372 Обновляет resized операцией |= с adjust_size_by_resizeability( m_dxdt1 , x , typename is_resizeable<deriv_type>::type() )
373 Обновляет resized операцией |= с adjust_size_by_resizeability( m_dxdt2 , x , typename is_resizeable<deriv_type>::type() )
374 Возвращает resized
```

<a id="sym-1707510"></a>

## boost::numeric::odeint::dense_output_runge_kutta::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 379 · function

```
void boost::numeric::odeint::dense_output_runge_kutta::adjust_size(const StateType & x)
```

AST · строки 379–383

```
381 Вызывает resize( x )
382 Вызывает m_stepper.stepper().resize( x )
```

<a id="sym-1707511"></a>

## boost::numeric::odeint::dense_output_runge_kutta::current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 385 · function

```
const state_type & boost::numeric::odeint::dense_output_runge_kutta::current_state(void) const
```

Возвращает результат get_current_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 385–388

```
387 Возвращает get_current_state()
```

<a id="sym-1707512"></a>

## boost::numeric::odeint::dense_output_runge_kutta::current_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 390 · function

```
time_type boost::numeric::odeint::dense_output_runge_kutta::current_time(void) const
```

AST · строки 390–393

```
392 Возвращает m_t
```

<a id="sym-1707513"></a>

## boost::numeric::odeint::dense_output_runge_kutta::previous_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 395 · function

```
const state_type & boost::numeric::odeint::dense_output_runge_kutta::previous_state(void) const
```

Возвращает результат get_old_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 395–398

```
397 Возвращает get_old_state()
```

<a id="sym-1707514"></a>

## boost::numeric::odeint::dense_output_runge_kutta::previous_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 400 · function

```
time_type boost::numeric::odeint::dense_output_runge_kutta::previous_time(void) const
```

AST · строки 400–403

```
402 Возвращает m_t_old
```

<a id="sym-1707515"></a>

## boost::numeric::odeint::dense_output_runge_kutta::current_time_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 405 · function

```
time_type boost::numeric::odeint::dense_output_runge_kutta::current_time_step(void) const
```

AST · строки 405–408

```
407 Возвращает m_dt
```

<a id="sym-1707516"></a>

## boost::numeric::odeint::dense_output_runge_kutta::get_current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 413 · function

```
state_type & boost::numeric::odeint::dense_output_runge_kutta::get_current_state(void)
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x1.m_v, при ложном — m_x2.m_v.

Границы Ctags · строки 413–416

```
415 Возвращает m_current_state_x1 ? m_x1.m_v : m_x2.m_v
```

<a id="sym-1707517"></a>

## boost::numeric::odeint::dense_output_runge_kutta::get_current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 418 · function

```
const state_type & boost::numeric::odeint::dense_output_runge_kutta::get_current_state(void) const
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x1.m_v, при ложном — m_x2.m_v.

Границы Ctags · строки 418–421

```
420 Возвращает m_current_state_x1 ? m_x1.m_v : m_x2.m_v
```

<a id="sym-1707518"></a>

## boost::numeric::odeint::dense_output_runge_kutta::get_old_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 423 · function

```
state_type & boost::numeric::odeint::dense_output_runge_kutta::get_old_state(void)
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x2.m_v, при ложном — m_x1.m_v.

Границы Ctags · строки 423–426

```
425 Возвращает m_current_state_x1 ? m_x2.m_v : m_x1.m_v
```

<a id="sym-1707519"></a>

## boost::numeric::odeint::dense_output_runge_kutta::get_old_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 428 · function

```
const state_type & boost::numeric::odeint::dense_output_runge_kutta::get_old_state(void) const
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x2.m_v, при ложном — m_x1.m_v.

Границы Ctags · строки 428–431

```
430 Возвращает m_current_state_x1 ? m_x2.m_v : m_x1.m_v
```

<a id="sym-1707520"></a>

## boost::numeric::odeint::dense_output_runge_kutta::get_current_deriv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 433 · function

```
deriv_type & boost::numeric::odeint::dense_output_runge_kutta::get_current_deriv(void)
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_dxdt1.m_v, при ложном — m_dxdt2.m_v.

Границы Ctags · строки 433–436

```
435 Возвращает m_current_state_x1 ? m_dxdt1.m_v : m_dxdt2.m_v
```

<a id="sym-1707521"></a>

## boost::numeric::odeint::dense_output_runge_kutta::get_current_deriv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 438 · function

```
const deriv_type & boost::numeric::odeint::dense_output_runge_kutta::get_current_deriv(void) const
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_dxdt1.m_v, при ложном — m_dxdt2.m_v.

Границы Ctags · строки 438–441

```
440 Возвращает m_current_state_x1 ? m_dxdt1.m_v : m_dxdt2.m_v
```

<a id="sym-1707522"></a>

## boost::numeric::odeint::dense_output_runge_kutta::get_old_deriv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 443 · function

```
deriv_type & boost::numeric::odeint::dense_output_runge_kutta::get_old_deriv(void)
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_dxdt2.m_v, при ложном — m_dxdt1.m_v.

Границы Ctags · строки 443–446

```
445 Возвращает m_current_state_x1 ? m_dxdt2.m_v : m_dxdt1.m_v
```

<a id="sym-1707523"></a>

## boost::numeric::odeint::dense_output_runge_kutta::get_old_deriv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 448 · function

```
const deriv_type & boost::numeric::odeint::dense_output_runge_kutta::get_old_deriv(void) const
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_dxdt2.m_v, при ложном — m_dxdt1.m_v.

Границы Ctags · строки 448–451

```
450 Возвращает m_current_state_x1 ? m_dxdt2.m_v : m_dxdt1.m_v
```

<a id="sym-1707524"></a>

## boost::numeric::odeint::dense_output_runge_kutta::toggle_current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/dense_output_runge_kutta.hpp, строка 454 · function

```
void boost::numeric::odeint::dense_output_runge_kutta::toggle_current_state(void)
```

AST · строки 454–457

```
456 Записывает в m_current_state_x1 значение ! m_current_state_x1
```

<a id="sym-1707525"></a>

## boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_call_algebra.hpp, строка 35 · function

```
void boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 35–39

```
37 Операция — typedef typename Coefficients::value_type value_type;
38 Вызывает algebra.for_each3( out , in , steps[0].m_v , typename Operations::template scale_sum2< value_type , Time >( 1.0 , dt * coef[0] ) )
```

<a id="sym-1707526"></a>

## boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_call_algebra.hpp, строка 47 · function

```
void boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 47–52

```
49 Операция — typedef typename Coefficients::value_type value_type;
50 Вызывает algebra.for_each4( out , in , steps[0].m_v , steps[1].m_v , typename Operations::template scale_sum3< value_type , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] ) )
```

<a id="sym-1707527"></a>

## boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_call_algebra.hpp, строка 60 · function

```
void boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 60–65

```
62 Операция — typedef typename Coefficients::value_type value_type;
63 Вызывает algebra.for_each5( out , in , steps[0].m_v , steps[1].m_v , steps[2].m_v , typename Operations::template scale_sum4< value_type , Time , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] , dt * coef[2] ) )
```

<a id="sym-1707528"></a>

## boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_call_algebra.hpp, строка 73 · function

```
void boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 73–79

```
75 Операция — typedef typename Coefficients::value_type value_type;
76 Вызывает algebra.for_each6( out , in , steps[0].m_v , steps[1].m_v , steps[2].m_v , steps[3].m_v , typename Operations::template scale_sum5< value_type , Time , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] , dt * coef[2] , dt * coef[3] ) )
```

<a id="sym-1707529"></a>

## boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_call_algebra.hpp, строка 87 · function

```
void boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 87–93

```
89 Операция — typedef typename Coefficients::value_type value_type;
90 Вызывает algebra.for_each7( out , in , steps[0].m_v , steps[1].m_v , steps[2].m_v , steps[3].m_v , steps[4].m_v , typename Operations::template scale_sum6< value_type , Time , Time , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] , dt * coef[2] , dt * coef[3] , dt * coef[4] ) )
```

<a id="sym-1707530"></a>

## boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_call_algebra.hpp, строка 101 · function

```
void boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 101–107

```
103 Операция — typedef typename Coefficients::value_type value_type;
104 Вызывает algebra.for_each8( out , in , steps[0].m_v , steps[1].m_v , steps[2].m_v , steps[3].m_v , steps[4].m_v , steps[5].m_v , typename Operations::template scale_sum7< value_type , Time , Time , Time , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] , dt * coef[2] , dt * coef[3] , dt * coef[4] , dt * coef[5] ) )
```

<a id="sym-1707531"></a>

## boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_call_algebra.hpp, строка 115 · function

```
void boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 115–121

```
117 Операция — typedef typename Coefficients::value_type value_type;
118 Вызывает algebra.for_each9( out , in , steps[0].m_v , steps[1].m_v , steps[2].m_v , steps[3].m_v , steps[4].m_v , steps[5].m_v , steps[6].m_v , typename Operations::template scale_sum8< value_type , Time , Time , Time , Time , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] , dt * coef[2] , dt * coef[3] , dt * coef[4] , dt * coef[5] , dt * coef[6] ) )
```

<a id="sym-1707532"></a>

## boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_call_algebra.hpp, строка 129 · function

```
void boost::numeric::odeint::detail::adams_bashforth_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 129–135

```
131 Операция — typedef typename Coefficients::value_type value_type;
132 Вызывает algebra.for_each10( out , in , steps[0].m_v , steps[1].m_v , steps[2].m_v , steps[3].m_v , steps[4].m_v , steps[5].m_v , steps[6].m_v , steps[7].m_v , typename Operations::template scale_sum9< value_type , Time , Time , Time , Time , Time , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] , dt * coef[2] , dt * coef[3] , dt * coef[4] , dt * coef[5] , dt * coef[6] , dt * coef[7] ) )
```

<a id="sym-1707533"></a>

## boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_coefficients.hpp, строка 36 · function

```
boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients(void)
```

AST · строки 36–40

```
37 Инициализирует — : std::array< Value , 1 >()
39 Записывает в (*this)[0] значение static_cast< Value >( 1 )
```

<a id="sym-1707534"></a>

## boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_coefficients.hpp, строка 48 · function

```
boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients(void)
```

AST · строки 48–53

```
49 Инициализирует — : std::array< Value , 2 >()
51 Записывает в (*this)[0] значение static_cast< Value >( 3 ) / static_cast< Value >( 2 )
52 Записывает в (*this)[1] значение -static_cast< Value >( 1 ) / static_cast< Value >( 2 )
```

<a id="sym-1707535"></a>

## boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_coefficients.hpp, строка 61 · function

```
boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients(void)
```

AST · строки 61–67

```
62 Инициализирует — : std::array< Value , 3 >()
64 Записывает в (*this)[0] значение static_cast< Value >( 23 ) / static_cast< Value >( 12 )
65 Записывает в (*this)[1] значение -static_cast< Value >( 4 ) / static_cast< Value >( 3 )
66 Записывает в (*this)[2] значение static_cast< Value >( 5 ) / static_cast< Value >( 12 )
```

<a id="sym-1707536"></a>

## boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_coefficients.hpp, строка 75 · function

```
boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients(void)
```

AST · строки 75–82

```
76 Инициализирует — : std::array< Value , 4 >()
78 Записывает в (*this)[0] значение static_cast< Value >( 55 ) / static_cast< Value >( 24 )
79 Записывает в (*this)[1] значение -static_cast< Value >( 59 ) / static_cast< Value >( 24 )
80 Записывает в (*this)[2] значение static_cast< Value >( 37 ) / static_cast< Value >( 24 )
81 Записывает в (*this)[3] значение -static_cast< Value >( 3 ) / static_cast< Value >( 8 )
```

<a id="sym-1707537"></a>

## boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_coefficients.hpp, строка 90 · function

```
boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients(void)
```

AST · строки 90–98

```
91 Инициализирует — : std::array< Value , 5 >()
93 Записывает в (*this)[0] значение static_cast< Value >( 1901 ) / static_cast< Value >( 720 )
94 Записывает в (*this)[1] значение -static_cast< Value >( 1387 ) / static_cast< Value >( 360 )
95 Записывает в (*this)[2] значение static_cast< Value >( 109 ) / static_cast< Value >( 30 )
96 Записывает в (*this)[3] значение -static_cast< Value >( 637 ) / static_cast< Value >( 360 )
97 Записывает в (*this)[4] значение static_cast< Value >( 251 ) / static_cast< Value >( 720 )
```

<a id="sym-1707538"></a>

## boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_coefficients.hpp, строка 106 · function

```
boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients(void)
```

AST · строки 106–115

```
107 Инициализирует — : std::array< Value , 6 >()
109 Записывает в (*this)[0] значение static_cast< Value >( 4277 ) / static_cast< Value >( 1440 )
110 Записывает в (*this)[1] значение -static_cast< Value >( 2641 ) / static_cast< Value >( 480 )
111 Записывает в (*this)[2] значение static_cast< Value >( 4991 ) / static_cast< Value >( 720 )
112 Записывает в (*this)[3] значение -static_cast< Value >( 3649 ) / static_cast< Value >( 720 )
113 Записывает в (*this)[4] значение static_cast< Value >( 959 ) / static_cast< Value >( 480 )
114 Записывает в (*this)[5] значение -static_cast< Value >( 95 ) / static_cast< Value >( 288 )
```

<a id="sym-1707539"></a>

## boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_coefficients.hpp, строка 123 · function

```
boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients(void)
```

AST · строки 123–133

```
124 Инициализирует — : std::array< Value , 7 >()
126 Записывает в (*this)[0] значение static_cast< Value >( 198721 ) / static_cast< Value >( 60480 )
127 Записывает в (*this)[1] значение -static_cast< Value >( 18637 ) / static_cast< Value >( 2520 )
128 Записывает в (*this)[2] значение static_cast< Value >( 235183 ) / static_cast< Value >( 20160 )
129 Записывает в (*this)[3] значение -static_cast< Value >( 10754 ) / static_cast< Value >( 945 )
130 Записывает в (*this)[4] значение static_cast< Value >( 135713 ) / static_cast< Value >( 20160 )
131 Записывает в (*this)[5] значение -static_cast< Value >( 5603 ) / static_cast< Value >( 2520 )
132 Записывает в (*this)[6] значение static_cast< Value >( 19087 ) / static_cast< Value >( 60480 )
```

<a id="sym-1707540"></a>

## boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_bashforth_coefficients.hpp, строка 141 · function

```
boost::numeric::odeint::detail::adams_bashforth_coefficients::adams_bashforth_coefficients(void)
```

AST · строки 141–152

```
142 Инициализирует — : std::array< Value , 8 >()
144 Записывает в (*this)[0] значение static_cast< Value >( 16083 ) / static_cast< Value >( 4480 )
145 Записывает в (*this)[1] значение -static_cast< Value >( 1152169 ) / static_cast< Value >( 120960 )
146 Записывает в (*this)[2] значение static_cast< Value >( 242653 ) / static_cast< Value >( 13440 )
147 Записывает в (*this)[3] значение -static_cast< Value >( 296053 ) / static_cast< Value >( 13440 )
148 Записывает в (*this)[4] значение static_cast< Value >( 2102243 ) / static_cast< Value >( 120960 )
149 Записывает в (*this)[5] значение -static_cast< Value >( 115747 ) / static_cast< Value >( 13440 )
150 Записывает в (*this)[6] значение static_cast< Value >( 32863 ) / static_cast< Value >( 13440 )
151 Записывает в (*this)[7] значение -static_cast< Value >( 5257 ) / static_cast< Value >( 17280 )
```

<a id="sym-1707541"></a>

## boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_call_algebra.hpp, строка 35 · function

```
void boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const DerivIn & dxdt,const StepStorage &,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 35–39

```
37 Операция — typedef typename Coefficients::value_type value_type;
38 Вызывает algebra.for_each3( out , in , dxdt , typename Operations::template scale_sum2< value_type , Time >( 1.0 , dt * coef[0] ) )
```

<a id="sym-1707542"></a>

## boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_call_algebra.hpp, строка 47 · function

```
void boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const DerivIn & dxdt,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 47–52

```
49 Операция — typedef typename Coefficients::value_type value_type;
50 Вызывает algebra.for_each4( out , in , dxdt , steps[0].m_v , typename Operations::template scale_sum3< value_type , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] ) )
```

<a id="sym-1707543"></a>

## boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_call_algebra.hpp, строка 60 · function

```
void boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const DerivIn & dxdt,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 60–65

```
62 Операция — typedef typename Coefficients::value_type value_type;
63 Вызывает algebra.for_each5( out , in , dxdt , steps[0].m_v , steps[1].m_v , typename Operations::template scale_sum4< value_type , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] , dt * coef[2] ) )
```

<a id="sym-1707544"></a>

## boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_call_algebra.hpp, строка 73 · function

```
void boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const DerivIn & dxdt,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 73–79

```
75 Операция — typedef typename Coefficients::value_type value_type;
76 Вызывает algebra.for_each6( out , in , dxdt , steps[0].m_v , steps[1].m_v , steps[2].m_v , typename Operations::template scale_sum5< value_type , Time , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] , dt * coef[2] , dt * coef[3] ) )
```

<a id="sym-1707545"></a>

## boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_call_algebra.hpp, строка 87 · function

```
void boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const DerivIn & dxdt,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 87–93

```
89 Операция — typedef typename Coefficients::value_type value_type;
90 Вызывает algebra.for_each7( out , in , dxdt , steps[0].m_v , steps[1].m_v , steps[2].m_v , steps[3].m_v , typename Operations::template scale_sum6< value_type , Time , Time , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] , dt * coef[2] , dt * coef[3] , dt * coef[4] ) )
```

<a id="sym-1707546"></a>

## boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_call_algebra.hpp, строка 101 · function

```
void boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const DerivIn & dxdt,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 101–107

```
103 Операция — typedef typename Coefficients::value_type value_type;
104 Вызывает algebra.for_each8( out , in , dxdt , steps[0].m_v , steps[1].m_v , steps[2].m_v , steps[3].m_v , steps[4].m_v , typename Operations::template scale_sum7< value_type , Time , Time , Time , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] , dt * coef[2] , dt * coef[3] , dt * coef[4] , dt * coef[5] ) )
```

<a id="sym-1707547"></a>

## boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_call_algebra.hpp, строка 115 · function

```
void boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const DerivIn & dxdt,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 115–121

```
117 Операция — typedef typename Coefficients::value_type value_type;
118 Вызывает algebra.for_each9( out , in , dxdt , steps[0].m_v , steps[1].m_v , steps[2].m_v , steps[3].m_v , steps[4].m_v , steps[5].m_v , typename Operations::template scale_sum8< value_type , Time , Time , Time , Time , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] , dt * coef[2] , dt * coef[3] , dt * coef[4] , dt * coef[5] , dt * coef[6] ) )
```

<a id="sym-1707548"></a>

## boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_call_algebra.hpp, строка 129 · function

```
void boost::numeric::odeint::detail::adams_moulton_call_algebra::operator ()(Algebra & algebra,const StateIn & in,StateOut & out,const DerivIn & dxdt,const StepStorage & steps,const Coefficients & coef,Time dt) const
```

AST с фрагментами · строки 129–135

```
131 Операция — typedef typename Coefficients::value_type value_type;
132 Вызывает algebra.for_each10( out , in , dxdt , steps[0].m_v , steps[1].m_v , steps[2].m_v , steps[3].m_v , steps[4].m_v , steps[5].m_v , steps[6].m_v , typename Operations::template scale_sum9< value_type , Time , Time , Time , Time , Time , Time , Time >( 1.0 , dt * coef[0] , dt * coef[1] , dt * coef[2] , dt * coef[3] , dt * coef[4] , dt * coef[5] , dt * coef[6] , dt * coef[7] ) )
```

<a id="sym-1707549"></a>

## boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_coefficients.hpp, строка 37 · function

```
boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients(void)
```

AST · строки 37–41

```
38 Инициализирует — : std::array< Value , 1 >()
40 Записывает в (*this)[0] значение static_cast< Value >( 1 )
```

<a id="sym-1707550"></a>

## boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_coefficients.hpp, строка 49 · function

```
boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients(void)
```

AST · строки 49–54

```
50 Инициализирует — : std::array< Value , 2 >()
52 Записывает в (*this)[0] значение static_cast< Value >( 1 ) / static_cast< Value >( 2 )
53 Записывает в (*this)[1] значение static_cast< Value >( 1 ) / static_cast< Value >( 2 )
```

<a id="sym-1707551"></a>

## boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_coefficients.hpp, строка 62 · function

```
boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients(void)
```

AST · строки 62–68

```
63 Инициализирует — : std::array< Value , 3 >()
65 Записывает в (*this)[0] значение static_cast< Value >( 5 ) / static_cast< Value >( 12 )
66 Записывает в (*this)[1] значение static_cast< Value >( 2 ) / static_cast< Value >( 3 )
67 Записывает в (*this)[2] значение -static_cast< Value >( 1 ) / static_cast< Value >( 12 )
```

<a id="sym-1707552"></a>

## boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_coefficients.hpp, строка 76 · function

```
boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients(void)
```

AST · строки 76–83

```
77 Инициализирует — : std::array< Value , 4 >()
79 Записывает в (*this)[0] значение static_cast< Value >( 3 ) / static_cast< Value >( 8 )
80 Записывает в (*this)[1] значение static_cast< Value >( 19 ) / static_cast< Value >( 24 )
81 Записывает в (*this)[2] значение -static_cast< Value >( 5 ) / static_cast< Value >( 24 )
82 Записывает в (*this)[3] значение static_cast< Value >( 1 ) / static_cast< Value >( 24 )
```

<a id="sym-1707553"></a>

## boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_coefficients.hpp, строка 91 · function

```
boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients(void)
```

AST · строки 91–99

```
92 Инициализирует — : std::array< Value , 5 >()
94 Записывает в (*this)[0] значение static_cast< Value >( 251 ) / static_cast< Value >( 720 )
95 Записывает в (*this)[1] значение static_cast< Value >( 323 ) / static_cast< Value >( 360 )
96 Записывает в (*this)[2] значение -static_cast< Value >( 11 ) / static_cast< Value >( 30 )
97 Записывает в (*this)[3] значение static_cast< Value >( 53 ) / static_cast< Value >( 360 )
98 Записывает в (*this)[4] значение -static_cast< Value >( 19 ) / static_cast< Value >( 720 )
```

<a id="sym-1707554"></a>

## boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_coefficients.hpp, строка 107 · function

```
boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients(void)
```

AST · строки 107–116

```
108 Инициализирует — : std::array< Value , 6 >()
110 Записывает в (*this)[0] значение static_cast< Value >( 95 ) / static_cast< Value >( 288 )
111 Записывает в (*this)[1] значение static_cast< Value >( 1427 ) / static_cast< Value >( 1440 )
112 Записывает в (*this)[2] значение -static_cast< Value >( 133 ) / static_cast< Value >( 240 )
113 Записывает в (*this)[3] значение static_cast< Value >( 241 ) / static_cast< Value >( 720 )
114 Записывает в (*this)[4] значение -static_cast< Value >( 173 ) / static_cast< Value >( 1440 )
115 Записывает в (*this)[5] значение static_cast< Value >( 3 ) / static_cast< Value >( 160 )
```

<a id="sym-1707555"></a>

## boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_coefficients.hpp, строка 123 · function

```
boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients(void)
```

AST · строки 123–133

```
124 Инициализирует — : std::array< Value , 7 >()
126 Записывает в (*this)[0] значение static_cast< Value >( 19087 ) / static_cast< Value >( 60480 )
127 Записывает в (*this)[1] значение static_cast< Value >( 2713 ) / static_cast< Value >( 2520 )
128 Записывает в (*this)[2] значение -static_cast< Value >( 15487 ) / static_cast< Value >( 20160 )
129 Записывает в (*this)[3] значение static_cast< Value >( 586 ) / static_cast< Value >( 945 )
130 Записывает в (*this)[4] значение -static_cast< Value >( 6737 ) / static_cast< Value >( 20160 )
131 Записывает в (*this)[5] значение static_cast< Value >( 263 ) / static_cast< Value >( 2520 )
132 Записывает в (*this)[6] значение -static_cast< Value >( 863 ) / static_cast< Value >( 60480 )
```

<a id="sym-1707556"></a>

## boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adams_moulton_coefficients.hpp, строка 141 · function

```
boost::numeric::odeint::detail::adams_moulton_coefficients::adams_moulton_coefficients(void)
```

AST · строки 141–152

```
142 Инициализирует — : std::array< Value , 8 >()
144 Записывает в (*this)[0] значение static_cast< Value >( 5257 ) / static_cast< Value >( 17280 )
145 Записывает в (*this)[1] значение static_cast< Value >( 139849 ) / static_cast< Value >( 120960 )
146 Записывает в (*this)[2] значение -static_cast< Value >( 4511 ) / static_cast< Value >( 4480 )
147 Записывает в (*this)[3] значение static_cast< Value >( 123133 ) / static_cast< Value >( 120960 )
148 Записывает в (*this)[4] значение -static_cast< Value >( 88547 ) / static_cast< Value >( 120960 )
149 Записывает в (*this)[5] значение static_cast< Value >( 1537 ) / static_cast< Value >( 4480 )
150 Записывает в (*this)[6] значение -static_cast< Value >( 11351 ) / static_cast< Value >( 120960 )
151 Записывает в (*this)[7] значение static_cast< Value >( 275 ) / static_cast< Value >( 24192 )
```

<a id="sym-1707557"></a>

## boost::numeric::odeint::detail::adaptive_adams_coefficients::adaptive_adams_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adaptive_adams_coefficients.hpp, строка 67 · function

```
boost::numeric::odeint::detail::adaptive_adams_coefficients::adaptive_adams_coefficients(const algebra_type & algebra=algebra_type ())
```

AST · строки 67–98

```
68 Инициализирует — :m_eo(1), m_steps_init(1), beta(), phi(), m_ns(0), m_time_storage(), m_algebra(algebra), m_phi_resizer()
72 Цикл — for (size_t i=0; i<order_value+2; ++i)
74   Записывает в c[i] значение 1.0/(i+1)
75   Записывает в c[c_size+i] значение 1.0/((i+1)*(i+2))
78 Записывает в g[0] значение c[0]
79 Записывает в g[1] значение c[c_size]
81 Записывает в beta[0][0] значение 1
82 Записывает в beta[1][0] значение 1
84 Записывает в gs[0] значение 1.0
85 Записывает в gs[1] значение -1.0/2
86 Записывает в gs[2] значение -1.0/12
87 Записывает в gs[3] значение -1.0/24
88 Записывает в gs[4] значение -19.0/720
89 Записывает в gs[5] значение -3.0/160
90 Записывает в gs[6] значение -863.0/60480
91 Записывает в gs[7] значение -275.0/24192
92 Записывает в gs[8] значение -33953.0/3628800
93 Записывает в gs[9] значение 35.0/4436
94 Записывает в gs[10] значение 40.0/5891
95 Записывает в gs[11] значение 37.0/6250
96 Записывает в gs[12] значение 25.0/4771
97 Записывает в gs[13] значение 40.0/8547
```

<a id="sym-1707558"></a>

## boost::numeric::odeint::detail::adaptive_adams_coefficients::predict

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adaptive_adams_coefficients.hpp, строка 100 · function

```
void boost::numeric::odeint::detail::adaptive_adams_coefficients::predict(time_type t,time_type dt)
```

AST · строки 100–131

```
102 Объявляет — using std::abs;
104 Записывает в m_time_storage[0] значение t
106 Если (abs(m_time_storage[0] - m_time_storage[1] - dt) > 1e-16 || m_eo >= m_ns)
108   Записывает в m_ns значение 0
110 Иначе
110   Если (m_ns < order_value + 2)
112     Операция — m_ns++
115 Цикл — for(size_t i=1+m_ns; i<m_eo+1 && i<m_steps_init; ++i)
117   Объявляет — time_type diff = m_time_storage[0] - m_time_storage[i];
118   Записывает в beta[0][i] значение beta[0][i-1]*(m_time_storage[0] + dt - m_time_storage[i-1])/diff
121 Цикл — for(size_t i=2+m_ns; i<m_eo+2 && i<m_steps_init+1; ++i)
123   Объявляет — time_type diff = m_time_storage[0] + dt - m_time_storage[i-1];
124   Цикл — for(size_t j=0; j<m_eo+1-i+1; ++j)
126     Записывает в c[c_size*i+j] значение c[c_size*(i-1)+j] - c[c_size*(i-1)+j+1]*dt/diff
129   Записывает в g[i] значение c[c_size*i]
```

<a id="sym-1707559"></a>

## boost::numeric::odeint::detail::adaptive_adams_coefficients::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adaptive_adams_coefficients.hpp, строка 133 · function

```
void boost::numeric::odeint::detail::adaptive_adams_coefficients::do_step(const deriv_type & dxdt,const int o=0)
```

AST с фрагментами · строки 133–152

```
135 Вызывает m_phi_resizer.adjust_size(dxdt, [this](auto&& arg) { return this->resize_phi_impl<deriv_type>(std::forward<decltype(arg)>(arg)); })
137 Записывает в phi[o][0].m_v значение dxdt
139 Цикл — for(size_t i=1; i<m_eo+3 && i<m_steps_init+2 && i<order_value+2; ++i)
141   Если (o == 0)
143     Вызывает this->m_algebra.for_each3(phi[o][i].m_v, phi[o][i-1].m_v, phi[o+1][i-1].m_v, typename Operations::template scale_sum2<value_type, value_type>(1.0, -beta[o][i-1]))
146   Иначе
148     Вызывает this->m_algebra.for_each2(phi[o][i].m_v, phi[o][i-1].m_v, typename Operations::template scale_sum1<value_type>(1.0))
```

<a id="sym-1707560"></a>

## boost::numeric::odeint::detail::adaptive_adams_coefficients::do_step::__anon626cebec0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adaptive_adams_coefficients.hpp, строка 135 · function

```
boost::numeric::odeint::detail::adaptive_adams_coefficients::do_step::__anon626cebec0102(auto&& arg)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [this]
135 Возвращает this->resize_phi_impl<deriv_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707561"></a>

## boost::numeric::odeint::detail::adaptive_adams_coefficients::confirm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adaptive_adams_coefficients.hpp, строка 154 · function

```
void boost::numeric::odeint::detail::adaptive_adams_coefficients::confirm()
```

AST · строки 154–164

```
156 Вызывает beta.rotate()
157 Вызывает phi.rotate()
158 Вызывает m_time_storage.rotate()
160 Если (m_steps_init < order_value+1)
162   Операция — ++m_steps_init
```

<a id="sym-1707562"></a>

## boost::numeric::odeint::detail::adaptive_adams_coefficients::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adaptive_adams_coefficients.hpp, строка 166 · function

```
void boost::numeric::odeint::detail::adaptive_adams_coefficients::reset()
```

AST · строки 166–166

```
166 Записывает в m_eo значение 1
166 Записывает в m_steps_init значение 1
```

<a id="sym-1707563"></a>

## boost::numeric::odeint::detail::adaptive_adams_coefficients::resize_phi_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/adaptive_adams_coefficients.hpp, строка 178 · function

```
bool boost::numeric::odeint::detail::adaptive_adams_coefficients::resize_phi_impl(const StateType & x)
```

AST с фрагментами · строки 178–189

```
180 Объявляет — bool resized( false );
182 Цикл — for(size_t i=0; i<(order_value + 2); ++i)
184   Обновляет resized операцией |= с adjust_size_by_resizeability( phi[0][i], x, typename is_resizeable<deriv_type>::type() )
185   Обновляет resized операцией |= с adjust_size_by_resizeability( phi[1][i], x, typename is_resizeable<deriv_type>::type() )
186   Обновляет resized операцией |= с adjust_size_by_resizeability( phi[2][i], x, typename is_resizeable<deriv_type>::type() )
188 Возвращает resized
```

<a id="sym-1707564"></a>

## boost::numeric::odeint::detail::generic_rk_algorithm::stage_vector::do_insertion::do_insertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_algorithm.hpp, строка 123 · function

```
boost::numeric::odeint::detail::generic_rk_algorithm::stage_vector::do_insertion::do_insertion(stage_vector_base & base,const coef_a_type & a,const coef_c_type & c)
```

AST · строки 123–124

```
124 Инициализирует — : m_base( base ) , m_a( a ) , m_c( c )
124 Пустое тело функции.
```

<a id="sym-1707565"></a>

## boost::numeric::odeint::detail::generic_rk_algorithm::stage_vector::do_insertion::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_algorithm.hpp, строка 127 · function

```
void boost::numeric::odeint::detail::generic_rk_algorithm::stage_vector::do_insertion::operator ()(Index) const
```

AST · строки 127–132

```
130 Записывает в boost::fusion::at< Index >( m_base ).c значение m_c[ Index::value ]
131 Записывает в boost::fusion::at< Index >( m_base ).a значение boost::fusion::at< Index >( m_a )
```

<a id="sym-1707566"></a>

## boost::numeric::odeint::detail::generic_rk_algorithm::stage_vector::print_butcher::print_butcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_algorithm.hpp, строка 140 · function

```
boost::numeric::odeint::detail::generic_rk_algorithm::stage_vector::print_butcher::print_butcher(const stage_vector_base & base,std::ostream & os)
```

AST · строки 140–142

```
141 Инициализирует — : m_base( base ) , m_os( os )
142 Пустое тело функции.
```

<a id="sym-1707567"></a>

## boost::numeric::odeint::detail::generic_rk_algorithm::stage_vector::print_butcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_algorithm.hpp, строка 145 · function

```
void boost::numeric::odeint::detail::generic_rk_algorithm::stage_vector::print_butcher::operator ()(Index) const
```

AST · строки 145–150

```
146 Операция — m_os << boost::fusion::at<Index>(m_base).c << " | "
147 Цикл — for( size_t i=0 ; i<Index::value ; ++i )
148   Операция — m_os << boost::fusion::at<Index>(m_base).a[i] << " "
149 Операция — m_os << std::endl
```

<a id="sym-1707568"></a>

## boost::numeric::odeint::detail::generic_rk_algorithm::stage_vector::stage_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_algorithm.hpp, строка 154 · function

```
boost::numeric::odeint::detail::generic_rk_algorithm::stage_vector::stage_vector(const coef_a_type & a,const coef_b_type & b,const coef_c_type & c)
```

AST · строки 154–160

```
156 Операция — typedef boost::mpl::range_c< size_t , 0 , StageCount-1 > indices;
157 Вызывает boost::mpl::for_each< indices >( do_insertion( *this , a , c ) )
158 Записывает в boost::fusion::at_c< StageCount - 1 >( *this ).c значение c[ StageCount - 1 ]
159 Записывает в boost::fusion::at_c< StageCount - 1 >( *this ).a значение b
```

<a id="sym-1707569"></a>

## boost::numeric::odeint::detail::generic_rk_algorithm::stage_vector::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_algorithm.hpp, строка 162 · function

```
void boost::numeric::odeint::detail::generic_rk_algorithm::stage_vector::print(std::ostream & os) const
```

AST · строки 162–166

```
164 Операция — typedef boost::mpl::range_c< size_t , 0 , StageCount > indices;
165 Вызывает boost::mpl::for_each< indices >( print_butcher( *this , os ) )
```

<a id="sym-1707570"></a>

## boost::numeric::odeint::detail::generic_rk_algorithm::calculate_stage::calculate_stage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_algorithm.hpp, строка 185 · function

```
boost::numeric::odeint::detail::generic_rk_algorithm::calculate_stage::calculate_stage(Algebra & _algebra,System & _system,const StateIn & _x,const DerivIn & _dxdt,StateOut & _out,StateTemp & _x_tmp,Deriv * _F,Time _t,Time _dt)
```

AST · строки 185–188

```
187 Инициализирует — : algebra( _algebra ) , system( _system ) , x( _x ) , x_tmp( _x_tmp ) , x_out( _out) , dxdt( _dxdt ) , F( _F ) , t( _t ) , dt( _dt )
188 Пустое тело функции.
```

<a id="sym-1707571"></a>

## boost::numeric::odeint::detail::generic_rk_algorithm::calculate_stage::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_algorithm.hpp, строка 192 · function

```
void boost::numeric::odeint::detail::generic_rk_algorithm::calculate_stage::operator ()(stage<T,stage_number> const & stage) const
```

AST · строки 192–217

```
195 Если ( stage_number > 1 )
197   Ветка препроцессора — #ifdef BOOST_MSVC
198     Операция — #pragma warning( disable : 4307 34 )
200   Вызывает system( x_tmp , F[stage_number-2].m_v , t + stage.c * dt )
201   Ветка препроцессора — #ifdef BOOST_MSVC
202     Операция — #pragma warning( default : 4307 34 )
207 Если ( stage_number < StageCount )
208   Вызывает detail::template generic_rk_call_algebra< stage_number , Algebra >()( algebra , x_tmp , x , dxdt , F , detail::generic_rk_scale_sum< stage_number , Operations , Value , Time >( stage.a , dt) )
212 Иначе
213   Вызывает detail::template generic_rk_call_algebra< stage_number , Algebra >()( algebra , x_out , x , dxdt , F , detail::generic_rk_scale_sum< stage_number , Operations , Value , Time >( stage.a , dt ) )
```

<a id="sym-1707572"></a>

## boost::numeric::odeint::detail::generic_rk_algorithm::generic_rk_algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_algorithm.hpp, строка 221 · function

```
boost::numeric::odeint::detail::generic_rk_algorithm::generic_rk_algorithm(const coef_a_type & a,const coef_b_type & b,const coef_c_type & c)
```

AST · строки 221–223

```
222 Инициализирует — : m_stages( a , b , c )
223 Пустое тело функции.
```

<a id="sym-1707573"></a>

## boost::numeric::odeint::detail::generic_rk_algorithm::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_algorithm.hpp, строка 226 · function

```
void boost::numeric::odeint::detail::generic_rk_algorithm::do_step(Algebra & algebra,System system,const StateIn & in,const DerivIn & dxdt,Time t,StateOut & out,Time dt,StateTemp & x_tmp,Deriv F[StageCount-1]) const
```

AST · строки 226–235

```
230 Операция — typedef typename odeint::unwrap_reference< System >::type unwrapped_system_type;
231 Объявляет — unwrapped_system_type &sys = system;
232 Вызывает boost::fusion::for_each( m_stages , calculate_stage< unwrapped_system_type , StateIn , StateTemp , DerivIn , Deriv , StateOut , Time > ( algebra , sys , in , dxdt , out , x_tmp , F , t , dt ) )
```

<a id="sym-1707574"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 36 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(algebra_type & algebra,S1 & s1,S2 & s2,S3 & s3,S4 *,Op op) const
```

Передаёт управление algebra.for_each3 с аргументами  s1 , s2 , s3 , op . Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает algebra.for_each3( s1 , s2 , s3 , op )
```

<a id="sym-1707575"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 42 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(algebra_type & algebra,S1 & s1,S2 & s2,S4 *,Op op) const
```

Передаёт управление algebra.for_each2 с аргументами  s1 , s2 , op . Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает algebra.for_each2( s1 , s2 , op )
```

<a id="sym-1707576"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 52 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S3 & s3,S4 s4_array[1],Op op) const
```

Передаёт управление algebra.for_each4 с аргументами  s1 , s2 , s3 , s4_array[0].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает algebra.for_each4( s1 , s2 , s3 , s4_array[0].m_v , op )
```

<a id="sym-1707577"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 58 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S4 s4_array[1],Op op) const
```

Передаёт управление algebra.for_each3 с аргументами  s1 , s2 , s4_array[0].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает algebra.for_each3( s1 , s2 , s4_array[0].m_v , op )
```

<a id="sym-1707578"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 69 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S3 & s3,S4 s4_array[2],Op op) const
```

Передаёт управление algebra.for_each5 с аргументами  s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает algebra.for_each5( s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , op )
```

<a id="sym-1707579"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 75 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S4 s4_array[2],Op op) const
```

Передаёт управление algebra.for_each4 с аргументами  s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает algebra.for_each4( s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , op )
```

<a id="sym-1707580"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 86 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S3 & s3,S4 s4_array[3],Op op) const
```

Передаёт управление algebra.for_each6 с аргументами  s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает algebra.for_each6( s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , op )
```

<a id="sym-1707581"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 92 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S4 s4_array[3],Op op) const
```

Передаёт управление algebra.for_each5 с аргументами  s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает algebra.for_each5( s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , op )
```

<a id="sym-1707582"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 103 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S3 & s3,S4 s4_array[4],Op op) const
```

Передаёт управление algebra.for_each7 с аргументами  s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает algebra.for_each7( s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , op )
```

<a id="sym-1707583"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 109 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S4 s4_array[4],Op op) const
```

Передаёт управление algebra.for_each6 с аргументами  s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает algebra.for_each6( s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , op )
```

<a id="sym-1707584"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 119 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S3 & s3,S4 s4_array[5],Op op) const
```

Передаёт управление algebra.for_each8 с аргументами  s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает algebra.for_each8( s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , op )
```

<a id="sym-1707585"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 125 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S4 s4_array[5],Op op) const
```

Передаёт управление algebra.for_each7 с аргументами  s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает algebra.for_each7( s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , op )
```

<a id="sym-1707586"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 135 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S3 & s3,S4 s4_array[6],Op op) const
```

Передаёт управление algebra.for_each9 с аргументами  s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 135–139

```
137 Вызывает algebra.for_each9( s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , op )
```

<a id="sym-1707587"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 142 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S4 s4_array[6],Op op) const
```

Передаёт управление algebra.for_each8 с аргументами  s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 142–146

```
144 Вызывает algebra.for_each8( s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , op )
```

<a id="sym-1707588"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 153 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S3 & s3,S4 s4_array[7],Op op) const
```

Передаёт управление algebra.for_each10 с аргументами  s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 153–157

```
155 Вызывает algebra.for_each10( s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , op )
```

<a id="sym-1707589"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 160 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S4 s4_array[7],Op op) const
```

Передаёт управление algebra.for_each9 с аргументами  s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 160–164

```
162 Вызывает algebra.for_each9( s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , op )
```

<a id="sym-1707590"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 171 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S3 & s3,S4 s4_array[8],Op op) const
```

Передаёт управление algebra.for_each11 с аргументами  s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 171–175

```
173 Вызывает algebra.for_each11( s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , op )
```

<a id="sym-1707591"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 178 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S4 s4_array[8],Op op) const
```

Передаёт управление algebra.for_each10 с аргументами  s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 178–182

```
180 Вызывает algebra.for_each10( s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , op )
```

<a id="sym-1707592"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 189 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S3 & s3,S4 s4_array[9],Op op) const
```

Передаёт управление algebra.for_each12 с аргументами  s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 189–193

```
191 Вызывает algebra.for_each12( s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , op )
```

<a id="sym-1707593"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 196 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S4 s4_array[9],Op op) const
```

Передаёт управление algebra.for_each11 с аргументами  s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 196–200

```
198 Вызывает algebra.for_each11( s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , op )
```

<a id="sym-1707594"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 208 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S3 & s3,S4 s4_array[10],Op op) const
```

Передаёт управление algebra.for_each13 с аргументами  s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , s4_array[9].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 208–212

```
210 Вызывает algebra.for_each13( s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , s4_array[9].m_v , op )
```

<a id="sym-1707595"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 215 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S4 s4_array[10],Op op) const
```

Передаёт управление algebra.for_each12 с аргументами  s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , s4_array[9].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 215–219

```
217 Вызывает algebra.for_each12( s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , s4_array[9].m_v , op )
```

<a id="sym-1707596"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 226 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S3 & s3,S4 s4_array[11],Op op) const
```

Передаёт управление algebra.for_each14 с аргументами  s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , s4_array[9].m_v , s4_array[10].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 226–230

```
228 Вызывает algebra.for_each14( s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , s4_array[9].m_v , s4_array[10].m_v , op )
```

<a id="sym-1707597"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 233 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S4 s4_array[11],Op op) const
```

Передаёт управление algebra.for_each13 с аргументами  s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , s4_array[9].m_v , s4_array[10].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 233–237

```
235 Вызывает algebra.for_each13( s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , s4_array[9].m_v , s4_array[10].m_v , op )
```

<a id="sym-1707598"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 244 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S3 & s3,S4 s4_array[12],Op op) const
```

Передаёт управление algebra.for_each15 с аргументами  s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , s4_array[9].m_v , s4_array[10].m_v , s4_array[11].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 244–248

```
246 Вызывает algebra.for_each15( s1 , s2 , s3 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , s4_array[9].m_v , s4_array[10].m_v , s4_array[11].m_v , op )
```

<a id="sym-1707599"></a>

## boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_call_algebra.hpp, строка 251 · function

```
void boost::numeric::odeint::detail::generic_rk_call_algebra::operator ()(Algebra & algebra,S1 & s1,S2 & s2,S4 s4_array[12],Op op) const
```

Передаёт управление algebra.for_each14 с аргументами  s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , s4_array[9].m_v , s4_array[10].m_v , s4_array[11].m_v , op . Сам вызов записан как отдельная инструкция.

AST · строки 251–255

```
253 Вызывает algebra.for_each14( s1 , s2 , s4_array[0].m_v , s4_array[1].m_v , s4_array[2].m_v , s4_array[3].m_v , s4_array[4].m_v , s4_array[5].m_v , s4_array[6].m_v , s4_array[7].m_v , s4_array[8].m_v , s4_array[9].m_v , s4_array[10].m_v , s4_array[11].m_v , op )
```

<a id="sym-1707600"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 33 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum(const std::array<Fac,1> & a,Time dt)
```

AST · строки 33–34

```
33 Инициализирует — : Operations::template scale_sum2< Fac , Time >( 1.0 , a[0]*dt )
34 Пустое тело функции.
```

<a id="sym-1707601"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 43 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum(const std::array<Fac,2> & a,Time dt)
```

AST · строки 43–45

```
44 Инициализирует — : Operations::template scale_sum3< Fac , Time >( 1.0 , a[0]*dt , a[1]*dt )
45 Пустое тело функции.
```

<a id="sym-1707602"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 53 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum(const std::array<Fac,3> & a,Time dt)
```

AST · строки 53–55

```
54 Инициализирует — : Operations::template scale_sum4< Fac , Time >( 1.0 , a[0]*dt , a[1]*dt , a[2]*dt )
55 Пустое тело функции.
```

<a id="sym-1707603"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 63 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum(const std::array<Fac,4> & a,Time dt)
```

AST · строки 63–65

```
64 Инициализирует — : Operations::template scale_sum5< Fac , Time >( 1.0 , a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt )
65 Пустое тело функции.
```

<a id="sym-1707604"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 73 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum(const std::array<Fac,5> & a,Time dt)
```

AST · строки 73–75

```
74 Инициализирует — : Operations::template scale_sum6< Fac , Time >( 1.0 , a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt , a[4]*dt )
75 Пустое тело функции.
```

<a id="sym-1707605"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 83 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum(const std::array<Fac,6> & a,Time dt)
```

AST · строки 83–85

```
84 Инициализирует — : Operations::template scale_sum7< Fac , Time >( 1.0 , a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt , a[4]*dt , a[5]*dt )
85 Пустое тело функции.
```

<a id="sym-1707606"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 93 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum(const std::array<Fac,7> & a,Time dt)
```

AST · строки 93–95

```
94 Инициализирует — : Operations::template scale_sum8< Fac , Time >( 1.0 , a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt , a[4]*dt , a[5]*dt , a[6]*dt )
95 Пустое тело функции.
```

<a id="sym-1707607"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 103 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum(const std::array<Fac,8> & a,Time dt)
```

AST · строки 103–106

```
104 Инициализирует — : Operations::template scale_sum9< Fac , Time >( 1.0 , a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt , a[4]*dt , a[5]*dt , a[6]*dt , a[7]*dt )
106 Пустое тело функции.
```

<a id="sym-1707608"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 114 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum(const std::array<Fac,9> & a,Time dt)
```

AST · строки 114–117

```
115 Инициализирует — : Operations::template scale_sum10< Fac , Time >( 1.0 , a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt , a[4]*dt , a[5]*dt , a[6]*dt , a[7]*dt , a[8]*dt )
117 Пустое тело функции.
```

<a id="sym-1707609"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 125 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum(const std::array<Fac,10> & a,Time dt)
```

AST · строки 125–128

```
126 Инициализирует — : Operations::template scale_sum11< Fac , Time >( 1.0 , a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt , a[4]*dt , a[5]*dt , a[6]*dt , a[7]*dt , a[8]*dt , a[9]*dt )
128 Пустое тело функции.
```

<a id="sym-1707610"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 136 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum(const std::array<Fac,11> & a,Time dt)
```

AST · строки 136–139

```
137 Инициализирует — : Operations::template scale_sum12< Fac , Time >( 1.0 , a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt , a[4]*dt , a[5]*dt , a[6]*dt , a[7]*dt , a[8]*dt , a[9]*dt , a[10]*dt )
139 Пустое тело функции.
```

<a id="sym-1707611"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 147 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum(const std::array<Fac,12> & a,Time dt)
```

AST · строки 147–150

```
148 Инициализирует — : Operations::template scale_sum13< Fac , Time >( 1.0 , a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt , a[4]*dt , a[5]*dt , a[6]*dt , a[7]*dt , a[8]*dt , a[9]*dt , a[10]*dt , a[11]*dt )
150 Пустое тело функции.
```

<a id="sym-1707612"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 158 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum::generic_rk_scale_sum(const std::array<Fac,13> & a,Time dt)
```

AST · строки 158–161

```
159 Инициализирует — : Operations::template scale_sum14< Fac , Time >( 1.0 , a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt , a[4]*dt , a[5]*dt , a[6]*dt , a[7]*dt , a[8]*dt , a[9]*dt , a[10]*dt , a[11]*dt , a[12]*dt )
161 Пустое тело функции.
```

<a id="sym-1707613"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 174 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err(const std::array<Fac,1> & a,Time dt)
```

AST · строки 174–175

```
174 Инициализирует — : Operations::template scale_sum1< Time >( a[0]*dt )
175 Пустое тело функции.
```

<a id="sym-1707614"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 184 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err(const std::array<Fac,2> & a,Time dt)
```

AST · строки 184–186

```
185 Инициализирует — : Operations::template scale_sum2< Time >( a[0]*dt , a[1]*dt )
186 Пустое тело функции.
```

<a id="sym-1707615"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 194 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err(const std::array<Fac,3> & a,Time dt)
```

AST · строки 194–196

```
195 Инициализирует — : Operations::template scale_sum3< Time >( a[0]*dt , a[1]*dt , a[2]*dt )
196 Пустое тело функции.
```

<a id="sym-1707616"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 204 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err(const std::array<Fac,4> & a,Time dt)
```

AST · строки 204–206

```
205 Инициализирует — : Operations::template scale_sum4< Time >( a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt )
206 Пустое тело функции.
```

<a id="sym-1707617"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 214 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err(const std::array<Fac,5> & a,Time dt)
```

AST · строки 214–216

```
215 Инициализирует — : Operations::template scale_sum5< Time >( a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt , a[4]*dt )
216 Пустое тело функции.
```

<a id="sym-1707618"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 225 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err(const std::array<Fac,6> & a,Time dt)
```

AST · строки 225–227

```
226 Инициализирует — : Operations::template scale_sum6< Time >( a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt , a[4]*dt , a[5]*dt )
227 Пустое тело функции.
```

<a id="sym-1707619"></a>

## boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/generic_rk_operations.hpp, строка 237 · function

```
boost::numeric::odeint::detail::generic_rk_scale_sum_err::generic_rk_scale_sum_err(const std::array<Fac,13> & a,Time dt)
```

AST · строки 237–240

```
238 Инициализирует — : Operations::template scale_sum13< Time >( a[0]*dt , a[1]*dt , a[2]*dt , a[3]*dt , a[4]*dt , a[5]*dt , a[6]*dt , a[7]*dt , a[8]*dt , a[9]*dt , a[10]*dt , a[11]*dt , a[12]*dt )
240 Пустое тело функции.
```

<a id="sym-1707620"></a>

## boost::numeric::odeint::detail::pid_op::pid_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster.hpp, строка 53 · function

```
boost::numeric::odeint::detail::pid_op::pid_op(const size_t steps,const double _dt1,const double _dt2,const double _dt3,const double b1=1,const double b2=0,const double b3=0,const double a1=0,const double a2=0)
```

AST · строки 53–58

```
55 Инициализирует — :beta1(b1), beta2(b2), beta3(b3), alpha1(a1), alpha2(a2), dt1(_dt1), dt2(_dt2), dt3(_dt3), m_steps(steps)
58 Пустое тело функции.
```

<a id="sym-1707621"></a>

## boost::numeric::odeint::detail::pid_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster.hpp, строка 61 · function

```
void boost::numeric::odeint::detail::pid_op::operator ()(T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4)
```

AST · строки 61–72

```
63 Объявляет — using std::abs;
65 Записывает в t1 значение adapted_pow(abs(t2), -beta1/(m_steps + 1)) * adapted_pow(abs(t3), -beta2/(m_steps + 1)) * adapted_pow(abs(t4), -beta3/(m_steps + 1)) * adapted_pow(abs(dt1/dt2), -alpha1/(m_steps + 1))* adapted_pow(abs(dt2/dt3), -alpha2/(m_steps + 1))
71 Записывает в t1 значение 1/t1
```

<a id="sym-1707622"></a>

## boost::numeric::odeint::detail::pid_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster.hpp, строка 75 · function

```
void boost::numeric::odeint::detail::pid_op::operator ()(T1 & t1,const T2 & t2)
```

AST · строки 75–82

```
77 Объявляет — using std::abs;
79 Записывает в t1 значение adapted_pow(abs(t2), -beta1/(m_steps + 1))
81 Записывает в t1 значение 1/t1
```

<a id="sym-1707623"></a>

## boost::numeric::odeint::detail::pid_op::adapted_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster.hpp, строка 86 · function

```
value_type boost::numeric::odeint::detail::pid_op::adapted_pow(T base,double exp)
```

AST · строки 86–100

```
88 Если (exp == 0)
90   Возвращает 1
92 Иначе
92   Если (exp > 0)
94     Возвращает pow(base, exp)
96   Иначе
98     Возвращает 1/pow(base, -exp)
```

<a id="sym-1707624"></a>

## boost::numeric::odeint::detail::pid_step_adjuster::threshold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster.hpp, строка 115 · function

```
double boost::numeric::odeint::detail::pid_step_adjuster::threshold()
```

AST · строки 115–115

```
115 Возвращает 0.9
```

<a id="sym-1707625"></a>

## boost::numeric::odeint::detail::pid_step_adjuster::pid_step_adjuster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster.hpp, строка 129 · function

```
boost::numeric::odeint::detail::pid_step_adjuster::pid_step_adjuster(double abs_tol=1e-6,double rel_tol=1e-6,time_type dtmax=1.0)
```

AST · строки 129–132

```
130 Инициализирует — :m_dtmax(dtmax), m_error_storage(), m_dt_storage(), m_init(0), m_abs_tol(abs_tol), m_rel_tol(rel_tol)
132 Пустое тело функции.
```

<a id="sym-1707626"></a>

## boost::numeric::odeint::detail::pid_step_adjuster::adjust_stepsize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster.hpp, строка 134 · function

```
time_type boost::numeric::odeint::detail::pid_step_adjuster::adjust_stepsize(const size_t steps,time_type dt,state_type & err,const state_type & x,const deriv_type & dxdt)
```

AST с фрагментами · строки 134–178

```
136 Объявляет — using std::abs;
137 Вызывает m_algebra.for_each3( err , x , dxdt , typename operations_type::template rel_error< value_type >( m_abs_tol , m_rel_tol , 1.0 , 1.0 * abs(get_unit_value( dt )) ) )
140 Записывает в m_error_storage[0] значение err
141 Записывает в m_dt_storage[0] значение dt
143 Если (m_init >= 2)
145   Вызывает m_algebra.for_each4(err, m_error_storage[0], m_error_storage[1], m_error_storage[2], pid_op<>(steps, m_dt_storage[0], m_dt_storage[1], m_dt_storage[2], m_coeff[0], m_coeff[1], m_coeff[2], m_coeff[3], m_coeff[4]))
149 Иначе
151   Вызывает m_algebra.for_each2(err, m_error_storage[0], pid_op<>(steps, m_dt_storage[0], m_dt_storage[1], m_dt_storage[2], 0.7))
155 Объявляет — value_type ratio = 1 / m_algebra.norm_inf(err);
157 Объявляет — value_type kappa = 1.0;
158 Записывает в ratio значение 1.0 + kappa*atan((ratio - 1) / kappa)
160 Если (ratio*dt >= m_dtmax)
162   Записывает в ratio значение m_dtmax / dt
165 Если (ratio >= threshold())
167   Вызывает m_error_storage.rotate()
168   Вызывает m_dt_storage.rotate()
170   Операция — ++m_init
172 Иначе
174   Записывает в m_init значение 0
177 Возвращает dt * static_cast<time_type>(ratio)
```

<a id="sym-1707627"></a>

## boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster_coefficients.hpp, строка 44 · function

```
boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients()
```

AST · строки 44–52

```
45 Инициализирует — : std::array<double, 5>()
47 Записывает в (*this)[0] значение 1.0
48 Записывает в (*this)[1] значение 0.0
49 Записывает в (*this)[2] значение 0.0
50 Записывает в (*this)[3] значение 0.0
51 Записывает в (*this)[4] значение 0.0
```

<a id="sym-1707628"></a>

## boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster_coefficients.hpp, строка 59 · function

```
boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients()
```

AST · строки 59–67

```
60 Инициализирует — : std::array<double, 5>()
62 Записывает в (*this)[0] значение 1.0 / 2.0
63 Записывает в (*this)[1] значение 1.0 / 2.0
64 Записывает в (*this)[2] значение 0.0
65 Записывает в (*this)[3] значение 1.0 / 2.0
66 Записывает в (*this)[4] значение 0.0
```

<a id="sym-1707629"></a>

## boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster_coefficients.hpp, строка 74 · function

```
boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients()
```

AST · строки 74–82

```
75 Инициализирует — : std::array<double, 5>()
77 Записывает в (*this)[0] значение 1.0 / 5.0
78 Записывает в (*this)[1] значение 2.0 / 5.0
79 Записывает в (*this)[2] значение 0.0
80 Записывает в (*this)[3] значение 1.0 / 5.0
81 Записывает в (*this)[4] значение 0.0
```

<a id="sym-1707630"></a>

## boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster_coefficients.hpp, строка 89 · function

```
boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients()
```

AST · строки 89–97

```
90 Инициализирует — : std::array<double, 5>()
92 Записывает в (*this)[0] значение 1.0 / 6.0
93 Записывает в (*this)[1] значение 2.0 / 6.0
94 Записывает в (*this)[2] значение 0.0
95 Записывает в (*this)[3] значение 0.0
96 Записывает в (*this)[4] значение 0.0
```

<a id="sym-1707631"></a>

## boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster_coefficients.hpp, строка 104 · function

```
boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients()
```

AST · строки 104–112

```
105 Инициализирует — : std::array<double, 5>()
107 Записывает в (*this)[0] значение 1.0 / 4.0
108 Записывает в (*this)[1] значение 2.0 / 2.0
109 Записывает в (*this)[2] значение 1.0 / 4.0
110 Записывает в (*this)[3] значение 3.0 / 4.0
111 Записывает в (*this)[4] значение 1.0 / 4.0
```

<a id="sym-1707632"></a>

## boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster_coefficients.hpp, строка 119 · function

```
boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients()
```

AST · строки 119–127

```
120 Инициализирует — : std::array<double, 5>()
122 Записывает в (*this)[0] значение 1.0 / 6.0
123 Записывает в (*this)[1] значение 2.0 / 6.0
124 Записывает в (*this)[2] значение 1.0 / 6.0
125 Записывает в (*this)[3] значение 3.0 / 6.0
126 Записывает в (*this)[4] значение 1.0 / 6.0
```

<a id="sym-1707633"></a>

## boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster_coefficients.hpp, строка 134 · function

```
boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients()
```

AST · строки 134–142

```
135 Инициализирует — : std::array<double, 5>()
137 Записывает в (*this)[0] значение 1.0 / 18.0
138 Записывает в (*this)[1] значение 2.0 / 9.0
139 Записывает в (*this)[2] значение 1.0 / 18.0
140 Записывает в (*this)[3] значение 0.0
141 Записывает в (*this)[4] значение 0.0
```

<a id="sym-1707634"></a>

## boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster_coefficients.hpp, строка 149 · function

```
boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients()
```

AST · строки 149–157

```
150 Инициализирует — : std::array<double, 5>()
152 Записывает в (*this)[0] значение 5.0 / 4.0
153 Записывает в (*this)[1] значение 1.0 / 2.0
154 Записывает в (*this)[2] значение -3.0 / 4.0
155 Записывает в (*this)[3] значение -1.0 / 4.0
156 Записывает в (*this)[4] значение -3.0 / 4.0
```

<a id="sym-1707635"></a>

## boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/pid_step_adjuster_coefficients.hpp, строка 164 · function

```
boost::numeric::odeint::detail::pid_step_adjuster_coefficients::pid_step_adjuster_coefficients()
```

AST · строки 164–172

```
165 Инициализирует — : std::array<double, 5>()
167 Записывает в (*this)[0] значение 1.0 / 3.0
168 Записывает в (*this)[1] значение 1.0 / 18.0
169 Записывает в (*this)[2] значение -5.0 / 18.0
170 Записывает в (*this)[3] значение -5.0 / 16.0
171 Записывает в (*this)[4] значение -1.0 / 6.0
```

<a id="sym-1707636"></a>

## boost::numeric::odeint::detail::rotating_buffer::rotating_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/rotating_buffer.hpp, строка 36 · function

```
boost::numeric::odeint::detail::rotating_buffer::rotating_buffer(void)
```

AST · строки 36–37

```
36 Инициализирует — : m_first( 0 )
37 Пустое тело функции.
```

<a id="sym-1707637"></a>

## boost::numeric::odeint::detail::rotating_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/rotating_buffer.hpp, строка 39 · function

```
size_t boost::numeric::odeint::detail::rotating_buffer::size(void) const
```

AST · строки 39–42

```
41 Возвращает dim
```

<a id="sym-1707638"></a>

## boost::numeric::odeint::detail::rotating_buffer::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/rotating_buffer.hpp, строка 44 · function

```
value_type & boost::numeric::odeint::detail::rotating_buffer::operator [](size_t i)
```

Границы Ctags · строки 44–47

```
46 Возвращает m_data[ get_index( i ) ]
```

<a id="sym-1707639"></a>

## boost::numeric::odeint::detail::rotating_buffer::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/rotating_buffer.hpp, строка 49 · function

```
const value_type & boost::numeric::odeint::detail::rotating_buffer::operator [](size_t i) const
```

Границы Ctags · строки 49–52

```
51 Возвращает m_data[ get_index( i ) ]
```

<a id="sym-1707640"></a>

## boost::numeric::odeint::detail::rotating_buffer::rotate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/rotating_buffer.hpp, строка 54 · function

```
void boost::numeric::odeint::detail::rotating_buffer::rotate(void)
```

AST · строки 54–60

```
56 Если ( m_first == 0 )
57   Записывает в m_first значение dim-1
58 Иначе
59   Операция — --m_first
```

<a id="sym-1707641"></a>

## boost::numeric::odeint::detail::rotating_buffer::get_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/detail/rotating_buffer.hpp, строка 68 · function

```
size_t boost::numeric::odeint::detail::rotating_buffer::get_index(size_t i) const
```

AST · строки 68–71

```
70 Возвращает ( ( i + m_first ) % dim )
```

<a id="sym-1707642"></a>

## boost::numeric::odeint::euler::euler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/euler.hpp, строка 75 · function

```
boost::numeric::odeint::euler::euler(const algebra_type & algebra=algebra_type ())
```

AST · строки 75–76

```
75 Инициализирует — : stepper_base_type( algebra )
76 Пустое тело функции.
```

<a id="sym-1707643"></a>

## boost::numeric::odeint::euler::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/euler.hpp, строка 79 · function

```
void boost::numeric::odeint::euler::do_step_impl(System,const StateIn & in,const DerivIn & dxdt,time_type,StateOut & out,time_type dt)
```

AST с фрагментами · строки 79–84

```
81 Вызывает stepper_base_type::m_algebra.for_each3( out , in , dxdt , typename operations_type::template scale_sum2< value_type , time_type >( 1.0 , dt ) )
```

<a id="sym-1707644"></a>

## boost::numeric::odeint::euler::calc_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/euler.hpp, строка 87 · function

```
void boost::numeric::odeint::euler::calc_state(StateOut & x,time_type t,const StateIn1 & old_state,time_type t_old,const StateIn2 &,time_type) const
```

AST с фрагментами · строки 87–92

```
89 Объявляет — const time_type delta = t - t_old;
90 Вызывает stepper_base_type::m_algebra.for_each3( x , old_state , stepper_base_type::m_dxdt.m_v , typename operations_type::template scale_sum2< value_type , time_type >( 1.0 , delta ) )
```

<a id="sym-1707645"></a>

## boost::numeric::odeint::euler::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/euler.hpp, строка 95 · function

```
void boost::numeric::odeint::euler::adjust_size(const StateType & x)
```

Передаёт управление stepper_base_type::adjust_size с аргументами  x . Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает stepper_base_type::adjust_size( x )
```

<a id="sym-1707646"></a>

## boost::numeric::odeint::explicit_error_generic_rk::explicit_error_generic_rk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/explicit_error_generic_rk.hpp, строка 106 · function

```
boost::numeric::odeint::explicit_error_generic_rk::explicit_error_generic_rk(const coef_a_type & a,const coef_b_type & b,const coef_b_type & b2,const coef_c_type & c,const algebra_type & algebra=algebra_type ())
```

AST · строки 106–112

```
111 Инициализирует — : stepper_base_type( algebra ) , m_rk_algorithm( a , b , c ) , m_b2( b2 )
112 Пустое тело функции.
```

<a id="sym-1707647"></a>

## boost::numeric::odeint::explicit_error_generic_rk::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/explicit_error_generic_rk.hpp, строка 116 · function

```
void boost::numeric::odeint::explicit_error_generic_rk::do_step_impl(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt,Err & xerr)
```

AST · строки 116–125

```
120 Вызывает do_step_impl( system , in , dxdt , t , out , dt )
123 Вызывает detail::template generic_rk_call_algebra< StageCount , algebra_type >()( stepper_base_type::m_algebra , xerr , dxdt , m_F , detail::generic_rk_scale_sum_err< StageCount , operations_type , value_type , time_type >( m_b2 , dt) )
```

<a id="sym-1707648"></a>

## boost::numeric::odeint::explicit_error_generic_rk::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/explicit_error_generic_rk.hpp, строка 129 · function

```
void boost::numeric::odeint::explicit_error_generic_rk::do_step_impl(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt)
```

AST · строки 129–136

```
132 Вызывает m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
135 Вызывает m_rk_algorithm.do_step( stepper_base_type::m_algebra , system , in , dxdt , t , out , dt , m_x_tmp.m_v , m_F )
```

<a id="sym-1707649"></a>

## boost::numeric::odeint::explicit_error_generic_rk::do_step_impl::__anon5cc333090102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/explicit_error_generic_rk.hpp, строка 132 · function

```
boost::numeric::odeint::explicit_error_generic_rk::do_step_impl::__anon5cc333090102(auto&& arg)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [this]
132 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707650"></a>

## boost::numeric::odeint::explicit_error_generic_rk::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/explicit_error_generic_rk.hpp, строка 140 · function

```
void boost::numeric::odeint::explicit_error_generic_rk::adjust_size(const StateIn & x)
```

AST · строки 140–144

```
142 Вызывает resize_impl( x )
143 Вызывает stepper_base_type::adjust_size( x )
```

<a id="sym-1707651"></a>

## boost::numeric::odeint::explicit_error_generic_rk::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/explicit_error_generic_rk.hpp, строка 150 · function

```
bool boost::numeric::odeint::explicit_error_generic_rk::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 150–159

```
152 Объявляет — bool resized( false );
153 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x_tmp , x , typename is_resizeable<state_type>::type() )
154 Цикл — for( size_t i = 0 ; i < StageCount-1 ; ++i )
156   Обновляет resized операцией |= с adjust_size_by_resizeability( m_F[i] , x , typename is_resizeable<deriv_type>::type() )
158 Возвращает resized
```

<a id="sym-1707652"></a>

## boost::numeric::odeint::explicit_generic_rk::explicit_generic_rk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/explicit_generic_rk.hpp, строка 139 · function

```
boost::numeric::odeint::explicit_generic_rk::explicit_generic_rk(const coef_a_type & a,const coef_b_type & b,const coef_c_type & c,const algebra_type & algebra=algebra_type ())
```

AST · строки 139–142

```
141 Инициализирует — : stepper_base_type( algebra ) , m_rk_algorithm( a , b , c )
142 Пустое тело функции.
```

<a id="sym-1707653"></a>

## boost::numeric::odeint::explicit_generic_rk::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/explicit_generic_rk.hpp, строка 146 · function

```
void boost::numeric::odeint::explicit_generic_rk::do_step_impl(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt)
```

AST · строки 146–153

```
149 Вызывает m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
152 Вызывает m_rk_algorithm.do_step( stepper_base_type::m_algebra , system , in , dxdt , t , out , dt , m_x_tmp.m_v , m_F )
```

<a id="sym-1707654"></a>

## boost::numeric::odeint::explicit_generic_rk::do_step_impl::__anonf8378b200102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/explicit_generic_rk.hpp, строка 149 · function

```
boost::numeric::odeint::explicit_generic_rk::do_step_impl::__anonf8378b200102(auto&& arg)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [this]
149 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707655"></a>

## boost::numeric::odeint::explicit_generic_rk::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/explicit_generic_rk.hpp, строка 156 · function

```
void boost::numeric::odeint::explicit_generic_rk::adjust_size(const StateIn & x)
```

AST · строки 156–160

```
158 Вызывает resize_impl( x )
159 Вызывает stepper_base_type::adjust_size( x )
```

<a id="sym-1707656"></a>

## boost::numeric::odeint::explicit_generic_rk::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/explicit_generic_rk.hpp, строка 165 · function

```
bool boost::numeric::odeint::explicit_generic_rk::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 165–174

```
167 Объявляет — bool resized( false );
168 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x_tmp , x , typename is_resizeable<state_type>::type() )
169 Цикл — for( size_t i = 0 ; i < StageCount-1 ; ++i )
171   Обновляет resized операцией |= с adjust_size_by_resizeability( m_F[i] , x , typename is_resizeable<deriv_type>::type() )
173 Возвращает resized
```

<a id="sym-1707657"></a>

## boost::numeric::odeint::extrapolation_stepper::extrapolation_stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/extrapolation_stepper.hpp, строка 118 · function

```
boost::numeric::odeint::extrapolation_stepper::extrapolation_stepper(const algebra_type & algebra=algebra_type ())
```

AST · строки 118–137

```
119 Инициализирует — : stepper_base_type( algebra ), m_interval_sequence( m_k_max + 1 ), m_coeff( m_k_max + 1 ), m_table( m_k_max )
122 Цикл — for ( unsigned short i = 0; i < m_k_max + 1; i++ )
124   Записывает в m_interval_sequence[i] значение 2 * ( i + 1 )
125   Вызывает m_coeff[i].resize( i )
126   Цикл — for ( size_t k = 0; k < i; ++k )
128     Объявляет — const value_type r = static_cast< value_type >( m_interval_sequence[i] ) / static_cast< value_type >( m_interval_sequence[k] );
131     Записывает в m_coeff[i][k] значение static_cast< value_type >( 1 ) / ( r * r - static_cast< value_type >( 1 ) )
```

<a id="sym-1707658"></a>

## boost::numeric::odeint::extrapolation_stepper::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/extrapolation_stepper.hpp, строка 141 · function

```
void boost::numeric::odeint::extrapolation_stepper::do_step_impl(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt,Err & xerr)
```

AST с фрагментами · строки 141–154

```
146 Вызывает do_step_impl( system, in, dxdt, t, out, dt )
148 Объявляет — static const value_type val1( 1.0 );
150 Вызывает stepper_base_type::m_algebra.for_each3( xerr, out, m_table[0].m_v, typename operations_type::template scale_sum2< value_type, value_type >( val1, -val1 ) )
```

<a id="sym-1707659"></a>

## boost::numeric::odeint::extrapolation_stepper::do_step_impl_io

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/extrapolation_stepper.hpp, строка 157 · function

```
void boost::numeric::odeint::extrapolation_stepper::do_step_impl_io(System system,StateInOut & inout,const DerivIn & dxdt,time_type t,time_type dt,Err & xerr)
```

AST с фрагментами · строки 157–169

```
161 Вызывает do_step_impl_io( system, inout, dxdt, t, dt )
163 Объявляет — static const value_type val1( 1.0 );
165 Вызывает stepper_base_type::m_algebra.for_each3( xerr, inout, m_table[0].m_v, typename operations_type::template scale_sum2< value_type, value_type >( val1, -val1 ) )
```

<a id="sym-1707660"></a>

## boost::numeric::odeint::extrapolation_stepper::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/extrapolation_stepper.hpp, строка 172 · function

```
void boost::numeric::odeint::extrapolation_stepper::do_step_impl(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt)
```

AST · строки 172–185

```
175 Вызывает m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
176 Объявляет — size_t k = 0;
177 Вызывает m_midpoint.set_steps( m_interval_sequence[k] )
178 Вызывает m_midpoint.do_step( system, in, dxdt, t, out, dt )
179 Цикл — for ( k = 1; k <= m_k_max; ++k )
181   Вызывает m_midpoint.set_steps( m_interval_sequence[k] )
182   Вызывает m_midpoint.do_step( system, in, dxdt, t, m_table[k - 1].m_v, dt )
183   Вызывает extrapolate( k, m_table, m_coeff, out )
```

<a id="sym-1707661"></a>

## boost::numeric::odeint::extrapolation_stepper::do_step_impl::__anon52af40f20102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/extrapolation_stepper.hpp, строка 175 · function

```
boost::numeric::odeint::extrapolation_stepper::do_step_impl::__anon52af40f20102(auto&& arg)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [this]
175 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707662"></a>

## boost::numeric::odeint::extrapolation_stepper::do_step_impl_io

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/extrapolation_stepper.hpp, строка 188 · function

```
void boost::numeric::odeint::extrapolation_stepper::do_step_impl_io(System system,StateInOut & inout,const DerivIn & dxdt,time_type t,time_type dt)
```

AST · строки 188–195

```
192 Вызывает m_xout_resizer.adjust_size(inout, [this](auto&& arg) { return this->resize_m_xout<StateInOut>(std::forward<decltype(arg)>(arg)); })
193 Вызывает do_step_impl( system, inout, dxdt, t, m_xout.m_v, dt )
194 Вызывает boost::numeric::odeint::copy( m_xout.m_v, inout )
```

<a id="sym-1707663"></a>

## boost::numeric::odeint::extrapolation_stepper::do_step_impl_io::__anon52af40f20202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/extrapolation_stepper.hpp, строка 192 · function

```
boost::numeric::odeint::extrapolation_stepper::do_step_impl_io::__anon52af40f20202(auto&& arg)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — [this]
192 Возвращает this->resize_m_xout<StateInOut>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707664"></a>

## boost::numeric::odeint::extrapolation_stepper::do_step_dxdt_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/extrapolation_stepper.hpp, строка 198 · function

```
void boost::numeric::odeint::extrapolation_stepper::do_step_dxdt_impl(System system,StateInOut & x,const DerivIn & dxdt,time_type t,time_type dt)
```

Передаёт управление do_step_impl_io с аргументами  system , x , dxdt , t , dt . Сам вызов записан как отдельная инструкция.

AST · строки 198–202

```
201 Вызывает do_step_impl_io( system , x , dxdt , t , dt )
```

<a id="sym-1707665"></a>

## boost::numeric::odeint::extrapolation_stepper::do_step_dxdt_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/extrapolation_stepper.hpp, строка 205 · function

```
void boost::numeric::odeint::extrapolation_stepper::do_step_dxdt_impl(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt)
```

Передаёт управление do_step_impl с аргументами  system , in , dxdt , t , out , dt . Сам вызов записан как отдельная инструкция.

AST · строки 205–210

```
209 Вызывает do_step_impl( system , in , dxdt , t , out , dt )
```

<a id="sym-1707666"></a>

## boost::numeric::odeint::extrapolation_stepper::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/extrapolation_stepper.hpp, строка 213 · function

```
void boost::numeric::odeint::extrapolation_stepper::adjust_size(const StateIn & x)
```

AST · строки 213–217

```
215 Вызывает resize_impl( x )
216 Вызывает m_midpoint.adjust_size( x )
```

<a id="sym-1707667"></a>

## boost::numeric::odeint::extrapolation_stepper::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/extrapolation_stepper.hpp, строка 220 · function

```
bool boost::numeric::odeint::extrapolation_stepper::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 220–227

```
222 Объявляет — bool resized( false );
223 Цикл — for ( size_t i = 0; i < m_k_max; ++i )
224   Обновляет resized операцией |= с adjust_size_by_resizeability( m_table[i], x, typename is_resizeable< state_type >::type() )
226 Возвращает resized
```

<a id="sym-1707668"></a>

## boost::numeric::odeint::extrapolation_stepper::resize_m_xout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/extrapolation_stepper.hpp, строка 229 · function

```
bool boost::numeric::odeint::extrapolation_stepper::resize_m_xout(const StateIn & x)
```

AST с фрагментами · строки 229–233

```
231 Возвращает adjust_size_by_resizeability( m_xout, x, typename is_resizeable< state_type >::type() )
```

<a id="sym-1707669"></a>

## boost::numeric::odeint::extrapolation_stepper::extrapolate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/extrapolation_stepper.hpp, строка 236 · function

```
void boost::numeric::odeint::extrapolation_stepper::extrapolate(size_t k,state_table_type & table,const value_matrix & coeff,StateInOut & xest)
```

AST с фрагментами · строки 236–256

```
242 Объявляет — static const value_type val1 = static_cast< value_type >( 1.0 );
244 Цикл — for ( int j = k - 1; j > 0; --j )
246   Вызывает stepper_base_type::m_algebra.for_each3( table[j - 1].m_v, table[j].m_v, table[j - 1].m_v, typename operations_type::template scale_sum2< value_type, value_type >( val1 + coeff[k][j], -coeff[k][j] ) )
252 Вызывает stepper_base_type::m_algebra.for_each3( xest, table[0].m_v, xest, typename operations_type::template scale_sum2< value_type, value_type >( val1 + coeff[k][0], -coeff[k][0] ) )
```

<a id="sym-1707670"></a>

## boost::numeric::odeint::controller_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/generation_controlled_adams_bashforth_moulton.hpp, строка 43 · function

```
controller_type boost::numeric::odeint::controller_factory::operator ()(value_type abs_error,value_type rel_error,const stepper_type & stepper)
```

AST · строки 43–46

```
45 Возвращает controller_type(step_adjuster_type(abs_error, rel_error))
```

<a id="sym-1707671"></a>

## boost::numeric::odeint::controller_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/generation_controlled_adams_bashforth_moulton.hpp, строка 48 · function

```
controller_type boost::numeric::odeint::controller_factory::operator ()(value_type abs_error,value_type rel_error,time_type max_dt,const stepper_type & stepper)
```

AST · строки 48–52

```
51 Возвращает controller_type( step_adjuster_type(abs_error, rel_error, max_dt))
```

<a id="sym-1707672"></a>

## boost::numeric::odeint::controller_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/generation_controlled_runge_kutta.hpp, строка 41 · function

```
controller_type boost::numeric::odeint::controller_factory::operator ()(value_type abs_error,value_type rel_error,const stepper_type & stepper)
```

AST · строки 41–45

```
43 Возвращает controller_type( error_checker_type( abs_error , rel_error ) , step_adjuster_type() , stepper )
```

<a id="sym-1707673"></a>

## boost::numeric::odeint::controller_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/generation_controlled_runge_kutta.hpp, строка 47 · function

```
controller_type boost::numeric::odeint::controller_factory::operator ()(value_type abs_error,value_type rel_error,time_type max_dt,const stepper_type & stepper)
```

AST · строки 47–52

```
50 Возвращает controller_type( error_checker_type( abs_error , rel_error ) , step_adjuster_type(max_dt) , stepper )
```

<a id="sym-1707674"></a>

## boost::numeric::odeint::dense_output_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/generation_dense_output_runge_kutta.hpp, строка 41 · function

```
dense_output_type boost::numeric::odeint::dense_output_factory::operator ()(value_type abs_error,value_type rel_error,const stepper_type & stepper)
```

AST · строки 41–45

```
43 Возвращает dense_output_type( controller_type( error_checker_type( abs_error , rel_error ) , step_adjuster_type() , stepper ) )
```

<a id="sym-1707675"></a>

## boost::numeric::odeint::dense_output_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/generation_dense_output_runge_kutta.hpp, строка 47 · function

```
dense_output_type boost::numeric::odeint::dense_output_factory::operator ()(value_type abs_error,value_type rel_error,time_type max_dt,const stepper_type & stepper)
```

AST · строки 47–53

```
50 Возвращает dense_output_type( controller_type( error_checker_type( abs_error , rel_error) , step_adjuster_type( max_dt ) , stepper ) )
```

<a id="sym-1707676"></a>

## boost::numeric::odeint::dense_output_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/generation_rosenbrock4.hpp, строка 60 · function

```
dense_output_type boost::numeric::odeint::dense_output_factory::operator ()(value_type abs_error,value_type rel_error,const stepper_type & stepper)
```

AST · строки 60–63

```
62 Возвращает dense_output_type( controller_type( abs_error , rel_error , stepper ) )
```

<a id="sym-1707677"></a>

## boost::numeric::odeint::dense_output_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/generation_rosenbrock4.hpp, строка 65 · function

```
dense_output_type boost::numeric::odeint::dense_output_factory::operator ()(value_type abs_error,value_type rel_error,time_type max_dt,const stepper_type & stepper)
```

AST · строки 65–69

```
68 Возвращает dense_output_type( controller_type( abs_error , rel_error , max_dt , stepper ) )
```

<a id="sym-1707678"></a>

## boost::numeric::odeint::controller_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/make_controlled.hpp, строка 39 · function

```
Controller boost::numeric::odeint::controller_factory::operator ()(typename Stepper::value_type abs_error,typename Stepper::value_type rel_error,const Stepper & stepper)
```

Возвращает результат Controller с аргументами  abs_error , rel_error , stepper . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–45

```
44 Возвращает Controller( abs_error , rel_error , stepper )
```

<a id="sym-1707679"></a>

## boost::numeric::odeint::controller_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/make_controlled.hpp, строка 47 · function

```
Controller boost::numeric::odeint::controller_factory::operator ()(typename Stepper::value_type abs_error,typename Stepper::value_type rel_error,typename Stepper::time_type max_dt,const Stepper & stepper)
```

Возвращает результат Controller с аргументами  abs_error , rel_error , max_dt, stepper . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–54

```
53 Возвращает Controller( abs_error , rel_error , max_dt, stepper )
```

<a id="sym-1707680"></a>

## boost::numeric::odeint::make_controlled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/make_controlled.hpp, строка 71 · function

```
result_of::make_controlled<Stepper>::type boost::numeric::odeint::make_controlled(typename Stepper::value_type abs_error,typename Stepper::value_type rel_error,const Stepper & stepper=Stepper ())
```

AST · строки 71–81

```
76 Операция — typedef Stepper stepper_type;
77 Операция — typedef typename result_of::make_controlled< stepper_type >::type controller_type;
78 Операция — typedef controller_factory< stepper_type , controller_type > factory_type;
79 Объявляет — factory_type factory;
80 Возвращает factory( abs_error , rel_error , stepper )
```

<a id="sym-1707681"></a>

## boost::numeric::odeint::make_controlled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/make_controlled.hpp, строка 85 · function

```
result_of::make_controlled<Stepper>::type boost::numeric::odeint::make_controlled(typename Stepper::value_type abs_error,typename Stepper::value_type rel_error,typename Stepper::time_type max_dt,const Stepper & stepper=Stepper ())
```

AST · строки 85–96

```
91 Операция — typedef Stepper stepper_type;
92 Операция — typedef typename result_of::make_controlled< stepper_type >::type controller_type;
93 Операция — typedef controller_factory< stepper_type , controller_type > factory_type;
94 Объявляет — factory_type factory;
95 Возвращает factory( abs_error , rel_error , max_dt, stepper )
```

<a id="sym-1707682"></a>

## boost::numeric::odeint::dense_output_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/make_dense_output.hpp, строка 35 · function

```
DenseOutput boost::numeric::odeint::dense_output_factory::operator ()(typename Stepper::value_type abs_error,typename Stepper::value_type rel_error,const Stepper & stepper)
```

Возвращает результат DenseOutput с аргументами  abs_error , rel_error , stepper . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–41

```
40 Возвращает DenseOutput( abs_error , rel_error , stepper )
```

<a id="sym-1707683"></a>

## boost::numeric::odeint::dense_output_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/make_dense_output.hpp, строка 43 · function

```
DenseOutput boost::numeric::odeint::dense_output_factory::operator ()(typename Stepper::value_type abs_error,typename Stepper::value_type rel_error,typename Stepper::time_type max_dt,const Stepper & stepper)
```

Возвращает результат DenseOutput с аргументами  abs_error , rel_error , max_dt , stepper . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–50

```
49 Возвращает DenseOutput( abs_error , rel_error , max_dt , stepper )
```

<a id="sym-1707684"></a>

## boost::numeric::odeint::make_dense_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/make_dense_output.hpp, строка 67 · function

```
result_of::make_dense_output<Stepper>::type boost::numeric::odeint::make_dense_output(typename Stepper::value_type abs_error,typename Stepper::value_type rel_error,const Stepper & stepper=Stepper ())
```

AST · строки 67–77

```
72 Операция — typedef Stepper stepper_type;
73 Операция — typedef typename result_of::make_dense_output< stepper_type >::type dense_output_type;
74 Операция — typedef dense_output_factory< stepper_type , dense_output_type > factory_type;
75 Объявляет — factory_type factory;
76 Возвращает factory( abs_error , rel_error , stepper )
```

<a id="sym-1707685"></a>

## boost::numeric::odeint::make_dense_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/generation/make_dense_output.hpp, строка 81 · function

```
result_of::make_dense_output<Stepper>::type boost::numeric::odeint::make_dense_output(typename Stepper::value_type abs_error,typename Stepper::value_type rel_error,typename Stepper::time_type max_dt,const Stepper & stepper=Stepper ())
```

AST · строки 81–92

```
87 Операция — typedef Stepper stepper_type;
88 Операция — typedef typename result_of::make_dense_output< stepper_type >::type dense_output_type;
89 Операция — typedef dense_output_factory< stepper_type , dense_output_type > factory_type;
90 Объявляет — factory_type factory;
91 Возвращает factory( abs_error , rel_error , max_dt, stepper )
```

<a id="sym-1707686"></a>

## boost::numeric::odeint::implicit_euler::implicit_euler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/implicit_euler.hpp, строка 68 · function

```
boost::numeric::odeint::implicit_euler::implicit_euler(value_type epsilon=1E-6)
```

AST · строки 68–70

```
69 Инициализирует — : m_epsilon( epsilon )
70 Пустое тело функции.
```

<a id="sym-1707687"></a>

## boost::numeric::odeint::implicit_euler::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/implicit_euler.hpp, строка 74 · function

```
void boost::numeric::odeint::implicit_euler::do_step(System system,state_type & x,time_type t,time_type dt)
```

AST · строки 74–120

```
76 Операция — typedef typename odeint::unwrap_reference< System >::type system_type;
77 Операция — typedef typename odeint::unwrap_reference< typename system_type::first_type >::type deriv_func_type;
78 Операция — typedef typename odeint::unwrap_reference< typename system_type::second_type >::type jacobi_func_type;
79 Объявляет — system_type &sys = system;
80 Объявляет — deriv_func_type &deriv_func = sys.first;
81 Объявляет — jacobi_func_type &jacobi_func = sys.second;
83 Вызывает m_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_impl<state_type>(std::forward<decltype(arg)>(arg)); })
85 Цикл — for( size_t i=0 ; i<x.size() ; ++i )
86   Записывает в m_pm.m_v[i] значение i
88 Обновляет t операцией += с dt
91 Вызывает deriv_func( x , m_dxdt.m_v , t )
93 Записывает в m_b.m_v значение dt * m_dxdt.m_v
95 Вызывает jacobi_func( x , m_jacobi.m_v , t )
96 Обновляет m_jacobi.m_v операцией *= с dt
97 Обновляет m_jacobi.m_v операцией -= с boost::numeric::ublas::identity_matrix< value_type >( x.size() )
99 Вызывает solve( m_b.m_v , m_jacobi.m_v )
101 Записывает в m_x.m_v значение x - m_b.m_v
105 Цикл с условием — while( boost::numeric::ublas::norm_2( m_b.m_v ) > m_epsilon )
107   Вызывает deriv_func( m_x.m_v , m_dxdt.m_v , t )
108   Записывает в m_b.m_v значение x - m_x.m_v + dt*m_dxdt.m_v
115   Вызывает solve( m_b.m_v , m_jacobi.m_v )
117   Обновляет m_x.m_v операцией -= с m_b.m_v
119 Записывает в x значение m_x.m_v
```

<a id="sym-1707688"></a>

## boost::numeric::odeint::implicit_euler::do_step::__anon7450813d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/implicit_euler.hpp, строка 83 · function

```
boost::numeric::odeint::implicit_euler::do_step::__anon7450813d0102(auto&& arg)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — [this]
83 Возвращает this->resize_impl<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707689"></a>

## boost::numeric::odeint::implicit_euler::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/implicit_euler.hpp, строка 123 · function

```
void boost::numeric::odeint::implicit_euler::adjust_size(const StateType & x)
```

Передаёт управление resize_impl с аргументами  x . Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает resize_impl( x )
```

<a id="sym-1707690"></a>

## boost::numeric::odeint::implicit_euler::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/implicit_euler.hpp, строка 132 · function

```
bool boost::numeric::odeint::implicit_euler::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 132–141

```
134 Объявляет — bool resized = false;
135 Обновляет resized операцией |= с adjust_size_by_resizeability( m_dxdt , x , typename is_resizeable<deriv_type>::type() )
136 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x , x , typename is_resizeable<state_type>::type() )
137 Обновляет resized операцией |= с adjust_size_by_resizeability( m_b , x , typename is_resizeable<deriv_type>::type() )
138 Обновляет resized операцией |= с adjust_size_by_resizeability( m_jacobi , x , typename is_resizeable<matrix_type>::type() )
139 Обновляет resized операцией |= с adjust_size_by_resizeability( m_pm , x , typename is_resizeable<pmatrix_type>::type() )
140 Возвращает resized
```

<a id="sym-1707691"></a>

## boost::numeric::odeint::implicit_euler::solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/implicit_euler.hpp, строка 144 · function

```
void boost::numeric::odeint::implicit_euler::solve(state_type & x,matrix_type & m)
```

AST · строки 144–149

```
146 Объявляет — int res = boost::numeric::ublas::lu_factorize( m , m_pm.m_v );
147 Если ( res != 0 )
147   Вызывает std::exit(0)
148 Вызывает boost::numeric::ublas::lu_substitute( m , m_pm.m_v , x )
```

<a id="sym-1707692"></a>

## boost::numeric::odeint::modified_midpoint::modified_midpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 74 · function

```
boost::numeric::odeint::modified_midpoint::modified_midpoint(unsigned short steps=2,const algebra_type & algebra=algebra_type ())
```

AST · строки 74–76

```
75 Инициализирует — : stepper_base_type( algebra ) , m_steps( steps )
76 Пустое тело функции.
```

<a id="sym-1707693"></a>

## boost::numeric::odeint::modified_midpoint::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 79 · function

```
void boost::numeric::odeint::modified_midpoint::do_step_impl(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt)
```

AST с фрагментами · строки 79–117

```
81 Объявляет — static const value_type val1 = static_cast< value_type >( 1 );
82 Объявляет — static const value_type val05 = static_cast< value_type >( 1 ) / static_cast< value_type >( 2 );
84 Вызывает m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
86 Объявляет — const time_type h = dt / static_cast<value_type>( m_steps );
87 Объявляет — const time_type h2 = static_cast<value_type>(2) * h;
89 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
91 Объявляет — time_type th = t + h;
94 Вызывает stepper_base_type::m_algebra.for_each3( m_x1.m_v , in , dxdt , typename operations_type::template scale_sum2< value_type , time_type >( val1 , h ) )
97 Вызывает sys( m_x1.m_v , m_dxdt.m_v , th )
99 Вызывает boost::numeric::odeint::copy( in , m_x0.m_v )
101 Объявляет — unsigned short i = 1;
102 Цикл с условием — while( i != m_steps )
106   Вызывает stepper_base_type::m_algebra.for_each3( m_x1.m_v , m_x0.m_v , m_dxdt.m_v , typename operations_type::template scale_sum_swap2< value_type , time_type >( val1 , h2 ) )
108   Обновляет th операцией += с h
109   Вызывает sys( m_x1.m_v , m_dxdt.m_v , th)
110   Операция — i++
115 Вызывает stepper_base_type::m_algebra.for_each4( out , m_x0.m_v , m_x1.m_v , m_dxdt.m_v , typename operations_type::template scale_sum3< value_type , value_type , time_type >( val05 , val05 , val05*h ) )
```

<a id="sym-1707694"></a>

## boost::numeric::odeint::modified_midpoint::do_step_impl::__anon6013838a0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 84 · function

```
boost::numeric::odeint::modified_midpoint::do_step_impl::__anon6013838a0102(auto&& arg)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [this]
84 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707695"></a>

## boost::numeric::odeint::modified_midpoint::set_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 120 · function

```
void boost::numeric::odeint::modified_midpoint::set_steps(unsigned short steps)
```

Выполняет присваивание m_steps из steps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–121

```
121 Записывает в m_steps значение steps
```

<a id="sym-1707696"></a>

## boost::numeric::odeint::modified_midpoint::steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 124 · function

```
unsigned short boost::numeric::odeint::modified_midpoint::steps(void) const
```

AST · строки 124–125

```
125 Возвращает m_steps
```

<a id="sym-1707697"></a>

## boost::numeric::odeint::modified_midpoint::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 129 · function

```
void boost::numeric::odeint::modified_midpoint::adjust_size(const StateIn & x)
```

AST · строки 129–133

```
131 Вызывает resize_impl( x )
132 Вызывает stepper_base_type::adjust_size( x )
```

<a id="sym-1707698"></a>

## boost::numeric::odeint::modified_midpoint::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 138 · function

```
bool boost::numeric::odeint::modified_midpoint::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 138–145

```
140 Объявляет — bool resized( false );
141 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x0 , x , typename is_resizeable<state_type>::type() )
142 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x1 , x , typename is_resizeable<state_type>::type() )
143 Обновляет resized операцией |= с adjust_size_by_resizeability( m_dxdt , x , typename is_resizeable<deriv_type>::type() )
144 Возвращает resized
```

<a id="sym-1707699"></a>

## boost::numeric::odeint::modified_midpoint_dense_out::modified_midpoint_dense_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 189 · function

```
boost::numeric::odeint::modified_midpoint_dense_out::modified_midpoint_dense_out(unsigned short steps=2,const algebra_type & algebra=algebra_type ())
```

AST · строки 189–191

```
190 Инициализирует — : m_algebra( algebra ) , m_steps( steps )
191 Пустое тело функции.
```

<a id="sym-1707700"></a>

## boost::numeric::odeint::modified_midpoint_dense_out::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 200 · function

```
void boost::numeric::odeint::modified_midpoint_dense_out::do_step(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt,state_type & x_mp,deriv_table_type & derivs)
```

AST с фрагментами · строки 200–248

```
204 Объявляет — static const value_type val1 = static_cast< value_type >( 1 );
205 Объявляет — static const value_type val05 = static_cast< value_type >( 1 ) / static_cast< value_type >( 2 );
207 Вызывает m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize<StateIn>(std::forward<decltype(arg)>(arg)); })
209 Объявляет — const time_type h = dt / static_cast<value_type>( m_steps );
210 Объявляет — const time_type h2 = static_cast<value_type>( 2 ) * h;
212 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
214 Объявляет — time_type th = t + h;
217 Вызывает m_algebra.for_each3( m_x1.m_v , in , dxdt , typename operations_type::template scale_sum2< value_type , time_type >( val1 , h ) )
220 Если ( m_steps == 2 )
222   Вызывает boost::numeric::odeint::copy( m_x1.m_v , x_mp )
224 Вызывает sys( m_x1.m_v , derivs[0].m_v , th )
226 Вызывает boost::numeric::odeint::copy( in , m_x0.m_v )
228 Объявляет — unsigned short i = 1;
229 Цикл с условием — while( i != m_steps )
233   Вызывает m_algebra.for_each3( m_x1.m_v , m_x0.m_v , derivs[i-1].m_v , typename operations_type::template scale_sum_swap2< value_type , time_type >( val1 , h2 ) )
235   Если ( i == m_steps/2-1 )
237     Вызывает boost::numeric::odeint::copy( m_x1.m_v , x_mp )
239   Обновляет th операцией += с h
240   Вызывает sys( m_x1.m_v , derivs[i].m_v , th)
241   Операция — i++
246 Вызывает m_algebra.for_each4( out , m_x0.m_v , m_x1.m_v , derivs[m_steps-1].m_v , typename operations_type::template scale_sum3< value_type , value_type , time_type >( val05 , val05 , val05*h ) )
```

<a id="sym-1707701"></a>

## boost::numeric::odeint::modified_midpoint_dense_out::do_step::__anon6013838a0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 207 · function

```
boost::numeric::odeint::modified_midpoint_dense_out::do_step::__anon6013838a0202(auto&& arg)
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — [this]
207 Возвращает this->resize<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707702"></a>

## boost::numeric::odeint::modified_midpoint_dense_out::set_steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 251 · function

```
void boost::numeric::odeint::modified_midpoint_dense_out::set_steps(unsigned short steps)
```

Выполняет присваивание m_steps из steps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–252

```
252 Записывает в m_steps значение steps
```

<a id="sym-1707703"></a>

## boost::numeric::odeint::modified_midpoint_dense_out::steps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 255 · function

```
unsigned short boost::numeric::odeint::modified_midpoint_dense_out::steps(void) const
```

AST · строки 255–256

```
256 Возвращает m_steps
```

<a id="sym-1707704"></a>

## boost::numeric::odeint::modified_midpoint_dense_out::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 260 · function

```
bool boost::numeric::odeint::modified_midpoint_dense_out::resize(const StateIn & x)
```

AST с фрагментами · строки 260–266

```
262 Объявляет — bool resized( false );
263 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x0 , x , typename is_resizeable<state_type>::type() )
264 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x1 , x , typename is_resizeable<state_type>::type() )
265 Возвращает resized
```

<a id="sym-1707705"></a>

## boost::numeric::odeint::modified_midpoint_dense_out::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/modified_midpoint.hpp, строка 269 · function

```
void boost::numeric::odeint::modified_midpoint_dense_out::adjust_size(const StateIn & x)
```

Передаёт управление resize с аргументами  x . Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает resize( x )
```

<a id="sym-1707706"></a>

## boost::numeric::odeint::default_rosenbrock_coefficients::default_rosenbrock_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 61 · function

```
boost::numeric::odeint::default_rosenbrock_coefficients::default_rosenbrock_coefficients(void)
```

AST · строки 61–105

```
62 Инициализирует — : gamma ( static_cast< value_type >( 0.25 ) ) , d1 ( static_cast< value_type >( 0.25 ) ) , d2 ( static_cast< value_type >( -0.1043 ) ) , d3 ( static_cast< value_type >( 0.1035 ) ) , d4 ( static_cast< value_type >( 0.3620000000000023e-01 ) ) , c2 ( static_cast< value_type >( 0.386 ) ) , c3 ( static_cast< value_type >( 0.21 ) ) , c4 ( static_cast< value_type >( 0.63 ) ) , c21 ( static_cast< value_type >( -0.5668800000000000e+01 ) ) , a21 ( static_cast< value_type >( 0.1544000000000000e+01 ) ) , c31 ( static_cast< value_type >( -0.2430093356833875e+01 ) ) , c32 ( static_cast< value_type >( -0.2063599157091915e+00 ) ) , a31 ( static_cast< value_type >( 0.9466785280815826e+00 ) ) , a32 ( static_cast< value_type >( 0.2557011698983284e+00 ) ) , c41 ( static_cast< value_type >( -0.1073529058151375e+00 ) ) , c42 ( static_cast< value_type >( -0.9594562251023355e+01 ) ) , c43 ( static_cast< value_type >( -0.2047028614809616e+02 ) ) , a41 ( static_cast< value_type >( 0.3314825187068521e+01 ) ) , a42 ( static_cast< value_type >( 0.2896124015972201e+01 ) ) , a43 ( static_cast< value_type >( 0.9986419139977817e+00 ) ) , c51 ( static_cast< value_type >( 0.7496443313967647e+01 ) ) , c52 ( static_cast< value_type >( -0.1024680431464352e+02 ) ) , c53 ( static_cast< value_type >( -0.3399990352819905e+02 ) ) , c54 ( static_cast< value_type >( 0.1170890893206160e+02 ) ) , a51 ( static_cast< value_type >( 0.1221224509226641e+01 ) ) , a52 ( static_cast< value_type >( 0.6019134481288629e+01 ) ) , a53 ( static_cast< value_type >( 0.1253708332932087e+02 ) ) , a54 ( static_cast< value_type >( -0.6878860361058950e+00 ) ) , c61 ( static_cast< value_type >( 0.8083246795921522e+01 ) ) , c62 ( static_cast< value_type >( -0.7981132988064893e+01 ) ) , c63 ( static_cast< value_type >( -0.3152159432874371e+02 ) ) , c64 ( static_cast< value_type >( 0.1631930543123136e+02 ) ) , c65 ( static_cast< value_type >( -0.6058818238834054e+01 ) ) , d21 ( static_cast< value_type >( 0.1012623508344586e+02 ) ) , d22 ( static_cast< value_type >( -0.7487995877610167e+01 ) ) , d23 ( static_cast< value_type >( -0.3480091861555747e+02 ) ) , d24 ( static_cast< value_type >( -0.7992771707568823e+01 ) ) , d25 ( static_cast< value_type >( 0.1025137723295662e+01 ) ) , d31 ( static_cast< value_type >( -0.6762803392801253e+00 ) ) , d32 ( static_cast< value_type >( 0.6087714651680015e+01 ) ) , d33 ( static_cast< value_type >( 0.1643084320892478e+02 ) ) , d34 ( static_cast< value_type >( 0.2476722511418386e+02 ) ) , d35 ( static_cast< value_type >( -0.6594389125716872e+01 ) )
105 Пустое тело функции.
```

<a id="sym-1707707"></a>

## boost::numeric::odeint::rosenbrock4::rosenbrock4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 156 · function

```
boost::numeric::odeint::rosenbrock4::rosenbrock4(void)
```

AST · строки 156–163

```
157 Инициализирует — : m_resizer() , m_x_err_resizer() , m_jac() , m_pm() , m_dfdt() , m_dxdt() , m_dxdtnew() , m_g1() , m_g2() , m_g3() , m_g4() , m_g5() , m_cont3() , m_cont4() , m_xtmp() , m_x_err() , m_coef()
163 Пустое тело функции.
```

<a id="sym-1707708"></a>

## boost::numeric::odeint::rosenbrock4::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 166 · function

```
order_type boost::numeric::odeint::rosenbrock4::order() const
```

AST · строки 166–166

```
166 Возвращает stepper_order
```

<a id="sym-1707709"></a>

## boost::numeric::odeint::rosenbrock4::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 169 · function

```
void boost::numeric::odeint::rosenbrock4::do_step(System system,const state_type & x,time_type t,state_type & xout,time_type dt,state_type & xerr)
```

AST · строки 169–238

```
172 Операция — typedef typename odeint::unwrap_reference< System >::type system_type;
173 Операция — typedef typename odeint::unwrap_reference< typename system_type::first_type >::type deriv_func_type;
174 Операция — typedef typename odeint::unwrap_reference< typename system_type::second_type >::type jacobi_func_type;
175 Объявляет — system_type &sys = system;
176 Объявляет — deriv_func_type &deriv_func = sys.first;
177 Объявляет — jacobi_func_type &jacobi_func = sys.second;
179 Объявляет — const size_t n = x.size();
181 Вызывает m_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_impl<state_type>(std::forward<decltype(arg)>(arg)); })
183 Цикл — for( size_t i=0 ; i<n ; ++i )
184   Записывает в m_pm.m_v( i ) значение i
186 Вызывает deriv_func( x , m_dxdt.m_v , t )
187 Вызывает jacobi_func( x , m_jac.m_v , t , m_dfdt.m_v )
189 Обновляет m_jac.m_v операцией *= с -1.0
190 Обновляет m_jac.m_v операцией += с 1.0 / m_coef.gamma / dt * boost::numeric::ublas::identity_matrix< value_type >( n )
191 Вызывает boost::numeric::ublas::lu_factorize( m_jac.m_v , m_pm.m_v )
193 Цикл — for( size_t i=0 ; i<n ; ++i )
194   Записывает в m_g1.m_v[i] значение m_dxdt.m_v[i] + dt * m_coef.d1 * m_dfdt.m_v[i]
195 Вызывает boost::numeric::ublas::lu_substitute( m_jac.m_v , m_pm.m_v , m_g1.m_v )
198 Цикл — for( size_t i=0 ; i<n ; ++i )
199   Записывает в m_xtmp.m_v[i] значение x[i] + m_coef.a21 * m_g1.m_v[i]
200 Вызывает deriv_func( m_xtmp.m_v , m_dxdtnew.m_v , t + m_coef.c2 * dt )
201 Цикл — for( size_t i=0 ; i<n ; ++i )
202   Записывает в m_g2.m_v[i] значение m_dxdtnew.m_v[i] + dt * m_coef.d2 * m_dfdt.m_v[i] + m_coef.c21 * m_g1.m_v[i] / dt
203 Вызывает boost::numeric::ublas::lu_substitute( m_jac.m_v , m_pm.m_v , m_g2.m_v )
206 Цикл — for( size_t i=0 ; i<n ; ++i )
207   Записывает в m_xtmp.m_v[i] значение x[i] + m_coef.a31 * m_g1.m_v[i] + m_coef.a32 * m_g2.m_v[i]
208 Вызывает deriv_func( m_xtmp.m_v , m_dxdtnew.m_v , t + m_coef.c3 * dt )
209 Цикл — for( size_t i=0 ; i<n ; ++i )
210   Записывает в m_g3.m_v[i] значение m_dxdtnew.m_v[i] + dt * m_coef.d3 * m_dfdt.m_v[i] + ( m_coef.c31 * m_g1.m_v[i] + m_coef.c32 * m_g2.m_v[i] ) / dt
211 Вызывает boost::numeric::ublas::lu_substitute( m_jac.m_v , m_pm.m_v , m_g3.m_v )
214 Цикл — for( size_t i=0 ; i<n ; ++i )
215   Записывает в m_xtmp.m_v[i] значение x[i] + m_coef.a41 * m_g1.m_v[i] + m_coef.a42 * m_g2.m_v[i] + m_coef.a43 * m_g3.m_v[i]
216 Вызывает deriv_func( m_xtmp.m_v , m_dxdtnew.m_v , t + m_coef.c4 * dt )
217 Цикл — for( size_t i=0 ; i<n ; ++i )
218   Записывает в m_g4.m_v[i] значение m_dxdtnew.m_v[i] + dt * m_coef.d4 * m_dfdt.m_v[i] + ( m_coef.c41 * m_g1.m_v[i] + m_coef.c42 * m_g2.m_v[i] + m_coef.c43 * m_g3.m_v[i] ) / dt
219 Вызывает boost::numeric::ublas::lu_substitute( m_jac.m_v , m_pm.m_v , m_g4.m_v )
222 Цикл — for( size_t i=0 ; i<n ; ++i )
223   Записывает в m_xtmp.m_v[i] значение x[i] + m_coef.a51 * m_g1.m_v[i] + m_coef.a52 * m_g2.m_v[i] + m_coef.a53 * m_g3.m_v[i] + m_coef.a54 * m_g4.m_v[i]
224 Вызывает deriv_func( m_xtmp.m_v , m_dxdtnew.m_v , t + dt )
225 Цикл — for( size_t i=0 ; i<n ; ++i )
226   Записывает в m_g5.m_v[i] значение m_dxdtnew.m_v[i] + ( m_coef.c51 * m_g1.m_v[i] + m_coef.c52 * m_g2.m_v[i] + m_coef.c53 * m_g3.m_v[i] + m_coef.c54 * m_g4.m_v[i] ) / dt
227 Вызывает boost::numeric::ublas::lu_substitute( m_jac.m_v , m_pm.m_v , m_g5.m_v )
229 Цикл — for( size_t i=0 ; i<n ; ++i )
230   Обновляет m_xtmp.m_v[i] операцией += с m_g5.m_v[i]
231 Вызывает deriv_func( m_xtmp.m_v , m_dxdtnew.m_v , t + dt )
232 Цикл — for( size_t i=0 ; i<n ; ++i )
233   Записывает в xerr[i] значение m_dxdtnew.m_v[i] + ( m_coef.c61 * m_g1.m_v[i] + m_coef.c62 * m_g2.m_v[i] + m_coef.c63 * m_g3.m_v[i] + m_coef.c64 * m_g4.m_v[i] + m_coef.c65 * m_g5.m_v[i] ) / dt
234 Вызывает boost::numeric::ublas::lu_substitute( m_jac.m_v , m_pm.m_v , xerr )
236 Цикл — for( size_t i=0 ; i<n ; ++i )
237   Записывает в xout[i] значение m_xtmp.m_v[i] + xerr[i]
```

<a id="sym-1707710"></a>

## boost::numeric::odeint::rosenbrock4::do_step::__anonfe7217120102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 181 · function

```
boost::numeric::odeint::rosenbrock4::do_step::__anonfe7217120102(auto&& arg)
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [this]
181 Возвращает this->resize_impl<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707711"></a>

## boost::numeric::odeint::rosenbrock4::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 241 · function

```
void boost::numeric::odeint::rosenbrock4::do_step(System system,state_type & x,time_type t,time_type dt,state_type & xerr)
```

Передаёт управление do_step с аргументами  system , x , t , x , dt , xerr . Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает do_step( system , x , t , x , dt , xerr )
```

<a id="sym-1707712"></a>

## boost::numeric::odeint::rosenbrock4::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 250 · function

```
void boost::numeric::odeint::rosenbrock4::do_step(System system,const state_type & x,time_type t,state_type & xout,time_type dt)
```

AST · строки 250–254

```
252 Вызывает m_x_err_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_x_err<state_type>(std::forward<decltype(arg)>(arg)); })
253 Вызывает do_step( system , x , t , xout , dt , m_x_err.m_v )
```

<a id="sym-1707713"></a>

## boost::numeric::odeint::rosenbrock4::do_step::__anonfe7217120202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 252 · function

```
boost::numeric::odeint::rosenbrock4::do_step::__anonfe7217120202(auto&& arg)
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — [this]
252 Возвращает this->resize_x_err<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707714"></a>

## boost::numeric::odeint::rosenbrock4::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 257 · function

```
void boost::numeric::odeint::rosenbrock4::do_step(System system,state_type & x,time_type t,time_type dt)
```

AST · строки 257–261

```
259 Вызывает m_x_err_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_x_err<state_type>(std::forward<decltype(arg)>(arg)); })
260 Вызывает do_step( system , x , t , dt , m_x_err.m_v )
```

<a id="sym-1707715"></a>

## boost::numeric::odeint::rosenbrock4::do_step::__anonfe7217120302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 259 · function

```
boost::numeric::odeint::rosenbrock4::do_step::__anonfe7217120302(auto&& arg)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [this]
259 Возвращает this->resize_x_err<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707716"></a>

## boost::numeric::odeint::rosenbrock4::prepare_dense_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 263 · function

```
void boost::numeric::odeint::rosenbrock4::prepare_dense_output()
```

AST · строки 263–271

```
265 Объявляет — const size_t n = m_g1.m_v.size();
266 Цикл — for( size_t i=0 ; i<n ; ++i )
268   Записывает в m_cont3.m_v[i] значение m_coef.d21 * m_g1.m_v[i] + m_coef.d22 * m_g2.m_v[i] + m_coef.d23 * m_g3.m_v[i] + m_coef.d24 * m_g4.m_v[i] + m_coef.d25 * m_g5.m_v[i]
269   Записывает в m_cont4.m_v[i] значение m_coef.d31 * m_g1.m_v[i] + m_coef.d32 * m_g2.m_v[i] + m_coef.d33 * m_g3.m_v[i] + m_coef.d34 * m_g4.m_v[i] + m_coef.d35 * m_g5.m_v[i]
```

<a id="sym-1707717"></a>

## boost::numeric::odeint::rosenbrock4::calc_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 274 · function

```
void boost::numeric::odeint::rosenbrock4::calc_state(time_type t,state_type & x,const state_type & x_old,time_type t_old,const state_type & x_new,time_type t_new)
```

AST · строки 274–284

```
278 Объявляет — const size_t n = m_g1.m_v.size();
279 Объявляет — time_type dt = t_new - t_old;
280 Объявляет — time_type s = ( t - t_old ) / dt;
281 Объявляет — time_type s1 = 1.0 - s;
282 Цикл — for( size_t i=0 ; i<n ; ++i )
283   Записывает в x[i] значение x_old[i] * s1 + s * ( x_new[i] + s1 * ( m_cont3.m_v[i] + s * m_cont4.m_v[i] ) )
```

<a id="sym-1707718"></a>

## boost::numeric::odeint::rosenbrock4::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 289 · function

```
void boost::numeric::odeint::rosenbrock4::adjust_size(const StateType & x)
```

AST · строки 289–293

```
291 Вызывает resize_impl( x )
292 Вызывает resize_x_err( x )
```

<a id="sym-1707719"></a>

## boost::numeric::odeint::rosenbrock4::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 299 · function

```
bool boost::numeric::odeint::rosenbrock4::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 299–316

```
301 Объявляет — bool resized = false;
302 Обновляет resized операцией |= с adjust_size_by_resizeability( m_dxdt , x , typename is_resizeable<deriv_type>::type() )
303 Обновляет resized операцией |= с adjust_size_by_resizeability( m_dfdt , x , typename is_resizeable<deriv_type>::type() )
304 Обновляет resized операцией |= с adjust_size_by_resizeability( m_dxdtnew , x , typename is_resizeable<deriv_type>::type() )
305 Обновляет resized операцией |= с adjust_size_by_resizeability( m_xtmp , x , typename is_resizeable<state_type>::type() )
306 Обновляет resized операцией |= с adjust_size_by_resizeability( m_g1 , x , typename is_resizeable<state_type>::type() )
307 Обновляет resized операцией |= с adjust_size_by_resizeability( m_g2 , x , typename is_resizeable<state_type>::type() )
308 Обновляет resized операцией |= с adjust_size_by_resizeability( m_g3 , x , typename is_resizeable<state_type>::type() )
309 Обновляет resized операцией |= с adjust_size_by_resizeability( m_g4 , x , typename is_resizeable<state_type>::type() )
310 Обновляет resized операцией |= с adjust_size_by_resizeability( m_g5 , x , typename is_resizeable<state_type>::type() )
311 Обновляет resized операцией |= с adjust_size_by_resizeability( m_cont3 , x , typename is_resizeable<state_type>::type() )
312 Обновляет resized операцией |= с adjust_size_by_resizeability( m_cont4 , x , typename is_resizeable<state_type>::type() )
313 Обновляет resized операцией |= с adjust_size_by_resizeability( m_jac , x , typename is_resizeable<matrix_type>::type() )
314 Обновляет resized операцией |= с adjust_size_by_resizeability( m_pm , x , typename is_resizeable<pmatrix_type>::type() )
315 Возвращает resized
```

<a id="sym-1707720"></a>

## boost::numeric::odeint::rosenbrock4::resize_x_err

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4.hpp, строка 319 · function

```
bool boost::numeric::odeint::rosenbrock4::resize_x_err(const StateIn & x)
```

AST с фрагментами · строки 319–322

```
321 Возвращает adjust_size_by_resizeability( m_x_err , x , typename is_resizeable<state_type>::type() )
```

<a id="sym-1707721"></a>

## boost::numeric::odeint::rosenbrock4_controller::rosenbrock4_controller

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_controller.hpp, строка 59 · function

```
boost::numeric::odeint::rosenbrock4_controller::rosenbrock4_controller(value_type atol=1.0e-6,value_type rtol=1.0e-6,const stepper_type & stepper=stepper_type ())
```

AST · строки 59–65

```
61 Инициализирует — : m_stepper( stepper ) , m_atol( atol ) , m_rtol( rtol ) , m_max_dt( static_cast<time_type>(0) ) , m_first_step( true ) , m_err_old( 0.0 ) , m_dt_old( 0.0 ) , m_last_rejected( false )
65 Пустое тело функции.
```

<a id="sym-1707722"></a>

## boost::numeric::odeint::rosenbrock4_controller::rosenbrock4_controller

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_controller.hpp, строка 67 · function

```
boost::numeric::odeint::rosenbrock4_controller::rosenbrock4_controller(value_type atol,value_type rtol,time_type max_dt,const stepper_type & stepper=stepper_type ())
```

AST · строки 67–72

```
69 Инициализирует — : m_stepper( stepper ) , m_atol( atol ) , m_rtol( rtol ) , m_max_dt( max_dt ) , m_first_step( true ) , m_err_old( 0.0 ) , m_dt_old( 0.0 ) , m_last_rejected( false )
72 Пустое тело функции.
```

<a id="sym-1707723"></a>

## boost::numeric::odeint::rosenbrock4_controller::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_controller.hpp, строка 74 · function

```
value_type boost::numeric::odeint::rosenbrock4_controller::error(const state_type & x,const state_type & xold,const state_type & xerr)
```

AST с фрагментами · строки 74–88

```
76 Вызывает BOOST_USING_STD_MAX()
77 Объявляет — using std::abs;
78 Объявляет — using std::sqrt;
80 Объявляет — const size_t n = x.size();
81 Объявляет — value_type err = 0.0 , sk = 0.0;
82 Цикл — for( size_t i=0 ; i<n ; ++i )
84   Записывает в sk значение m_atol + m_rtol * max BOOST_PREVENT_MACRO_SUBSTITUTION ( abs( xold[i] ) , abs( x[i] ) )
85   Обновляет err операцией += с xerr[i] * xerr[i] / sk / sk
87 Возвращает sqrt( err / value_type( n ) )
```

<a id="sym-1707724"></a>

## boost::numeric::odeint::rosenbrock4_controller::last_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_controller.hpp, строка 90 · function

```
value_type boost::numeric::odeint::rosenbrock4_controller::last_error(void) const
```

AST · строки 90–93

```
92 Возвращает m_err_old
```

<a id="sym-1707725"></a>

## boost::numeric::odeint::rosenbrock4_controller::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_controller.hpp, строка 100 · function

```
boost::numeric::odeint::controlled_step_result boost::numeric::odeint::rosenbrock4_controller::try_step(System sys,state_type & x,time_type & t,time_type & dt)
```

AST · строки 100–109

```
102 Вызывает m_xnew_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_m_xnew<state_type>(std::forward<decltype(arg)>(arg)); })
103 Объявляет — boost::numeric::odeint::controlled_step_result res = try_step( sys , x , t , m_xnew.m_v , dt );
104 Если ( res == success )
106   Вызывает boost::numeric::odeint::copy( m_xnew.m_v , x )
108 Возвращает res
```

<a id="sym-1707726"></a>

## boost::numeric::odeint::rosenbrock4_controller::try_step::__anon5e9d8af50102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_controller.hpp, строка 102 · function

```
boost::numeric::odeint::rosenbrock4_controller::try_step::__anon5e9d8af50102(auto&& arg)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [this]
102 Возвращает this->resize_m_xnew<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707727"></a>

## boost::numeric::odeint::rosenbrock4_controller::try_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_controller.hpp, строка 114 · function

```
boost::numeric::odeint::controlled_step_result boost::numeric::odeint::rosenbrock4_controller::try_step(System sys,const state_type & x,time_type & t,state_type & xout,time_type & dt)
```

AST с фрагментами · строки 114–178

```
116 Если ( m_max_dt != static_cast<time_type>(0) && detail::less_with_sign(m_max_dt, dt, dt) )
120   Записывает в dt значение m_max_dt
121   Возвращает fail
124 Вызывает BOOST_USING_STD_MIN()
125 Вызывает BOOST_USING_STD_MAX()
126 Объявляет — using std::pow;
128 Объявляет — static const value_type safe = 0.9 , fac1 = 5.0 , fac2 = 1.0 / 6.0;
130 Вызывает m_xerr_resizer.adjust_size(x, [this](auto&& arg) { return this->resize_m_xerr<state_type>(std::forward<decltype(arg)>(arg)); })
132 Вызывает m_stepper.do_step( sys , x , t , xout , dt , m_xerr.m_v )
133 Объявляет — value_type err = error( xout , x , m_xerr.m_v );
135 Объявляет — value_type fac = max BOOST_PREVENT_MACRO_SUBSTITUTION ( fac2 , min BOOST_PREVENT_MACRO_SUBSTITUTION ( fac1 , static_cast< value_type >( pow( err , 0.25 ) / safe ) ) );
139 Объявляет — value_type dt_new = dt / fac;
140 Если ( err <= 1.0 )
142   Если ( m_first_step )
144     Записывает в m_first_step значение false
146   Иначе
148     Объявляет — value_type fac_pred = ( m_dt_old / dt ) * pow( err * err / m_err_old , 0.25 ) / safe;
149     Обновляет fac_pred операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION ( fac2 , min BOOST_PREVENT_MACRO_SUBSTITUTION ( fac1 , fac_pred ) )
151     Обновляет fac операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION ( fac , fac_pred )
152     Записывает в dt_new значение dt / fac
155   Записывает в m_dt_old значение dt
156   Обновляет m_err_old операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION ( static_cast< value_type >( 0.01 ) , err )
157   Если ( m_last_rejected )
158     Записывает в dt_new значение ( dt >= 0.0 ? min BOOST_PREVENT_MACRO_SUBSTITUTION ( dt_new , dt ) : max BOOST_PREVENT_MACRO_SUBSTITUTION ( dt_new , dt ) )
161   Обновляет t операцией += с dt
163   Если ( m_max_dt != static_cast<time_type>(0) )
165     Записывает в dt значение detail::min_abs(m_max_dt, dt_new)
166   Иначе
167     Записывает в dt значение dt_new
169   Записывает в m_last_rejected значение false
170   Возвращает success
172 Иначе
174   Записывает в dt значение dt_new
175   Записывает в m_last_rejected значение true
176   Возвращает fail
```

<a id="sym-1707728"></a>

## boost::numeric::odeint::rosenbrock4_controller::try_step::__anon5e9d8af50202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_controller.hpp, строка 130 · function

```
boost::numeric::odeint::rosenbrock4_controller::try_step::__anon5e9d8af50202(auto&& arg)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [this]
130 Возвращает this->resize_m_xerr<state_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707729"></a>

## boost::numeric::odeint::rosenbrock4_controller::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_controller.hpp, строка 182 · function

```
void boost::numeric::odeint::rosenbrock4_controller::adjust_size(const StateType & x)
```

AST · строки 182–186

```
184 Вызывает resize_m_xerr( x )
185 Вызывает resize_m_xnew( x )
```

<a id="sym-1707730"></a>

## boost::numeric::odeint::rosenbrock4_controller::stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_controller.hpp, строка 190 · function

```
stepper_type & boost::numeric::odeint::rosenbrock4_controller::stepper(void)
```

Границы Ctags · строки 190–193

```
192 Возвращает m_stepper
```

<a id="sym-1707731"></a>

## boost::numeric::odeint::rosenbrock4_controller::stepper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_controller.hpp, строка 195 · function

```
const stepper_type & boost::numeric::odeint::rosenbrock4_controller::stepper(void) const
```

Границы Ctags · строки 195–198

```
197 Возвращает m_stepper
```

<a id="sym-1707732"></a>

## boost::numeric::odeint::rosenbrock4_controller::resize_m_xerr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_controller.hpp, строка 206 · function

```
bool boost::numeric::odeint::rosenbrock4_controller::resize_m_xerr(const StateIn & x)
```

AST с фрагментами · строки 206–209

```
208 Возвращает adjust_size_by_resizeability( m_xerr , x , typename is_resizeable<state_type>::type() )
```

<a id="sym-1707733"></a>

## boost::numeric::odeint::rosenbrock4_controller::resize_m_xnew

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_controller.hpp, строка 212 · function

```
bool boost::numeric::odeint::rosenbrock4_controller::resize_m_xnew(const StateIn & x)
```

AST с фрагментами · строки 212–215

```
214 Возвращает adjust_size_by_resizeability( m_xnew , x , typename is_resizeable<state_type>::type() )
```

<a id="sym-1707734"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::rosenbrock4_dense_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 57 · function

```
boost::numeric::odeint::rosenbrock4_dense_output::rosenbrock4_dense_output(const controlled_stepper_type & stepper=controlled_stepper_type ())
```

AST · строки 57–63

```
58 Инициализирует — : m_stepper( stepper ) , m_x1() , m_x2() , m_current_state_x1( true ) , m_t() , m_t_old() , m_dt()
62 Пустое тело функции.
```

<a id="sym-1707735"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 68 · function

```
void boost::numeric::odeint::rosenbrock4_dense_output::initialize(const StateType & x0,time_type t0,time_type dt0)
```

AST · строки 68–74

```
70 Вызывает m_resizer.adjust_size(x0, [this](auto&& arg) { return this->resize_impl<StateType>(std::forward<decltype(arg)>(arg)); })
71 Записывает в get_current_state() значение x0
72 Записывает в m_t значение t0
73 Записывает в m_dt значение dt0
```

<a id="sym-1707736"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::initialize::__anon0ecaafb00102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 70 · function

```
boost::numeric::odeint::rosenbrock4_dense_output::initialize::__anon0ecaafb00102(auto&& arg)
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [this]
70 Возвращает this->resize_impl<StateType>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707737"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 77 · function

```
std::pair<time_type,time_type> boost::numeric::odeint::rosenbrock4_dense_output::do_step(System system)
```

AST · строки 77–92

```
79 Объявляет — unwrapped_controlled_stepper_type &stepper = m_stepper;
80 Объявляет — failed_step_checker fail_checker;
81 Объявляет — controlled_step_result res = fail;
82 Записывает в m_t_old значение m_t
83 Тело цикла — do
85   Записывает в res значение stepper.try_step( system , get_current_state() , m_t , get_old_state() , m_dt )
86   Вызывает fail_checker()
83 Условие продолжения — ( res == fail )
89 Вызывает stepper.stepper().prepare_dense_output()
90 Вызывает this->toggle_current_state()
91 Возвращает std::make_pair( m_t_old , m_t )
```

<a id="sym-1707738"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::calc_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 99 · function

```
void boost::numeric::odeint::rosenbrock4_dense_output::calc_state(time_type t,StateOut & x)
```

AST · строки 99–103

```
101 Объявляет — unwrapped_controlled_stepper_type &stepper = m_stepper;
102 Вызывает stepper.stepper().calc_state( t , x , get_old_state() , m_t_old , get_current_state() , m_t )
```

<a id="sym-1707739"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::calc_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 106 · function

```
void boost::numeric::odeint::rosenbrock4_dense_output::calc_state(time_type t,const StateOut & x)
```

AST · строки 106–110

```
108 Объявляет — unwrapped_controlled_stepper_type &stepper = m_stepper;
109 Вызывает stepper.stepper().calc_state( t , x , get_old_state() , m_t_old , get_current_state() , m_t )
```

<a id="sym-1707740"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 114 · function

```
void boost::numeric::odeint::rosenbrock4_dense_output::adjust_size(const StateType & x)
```

AST · строки 114–119

```
116 Объявляет — unwrapped_controlled_stepper_type &stepper = m_stepper;
117 Вызывает stepper.adjust_size( x )
118 Вызывает resize_impl( x )
```

<a id="sym-1707741"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 124 · function

```
const state_type & boost::numeric::odeint::rosenbrock4_dense_output::current_state(void) const
```

Возвращает результат get_current_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–127

```
126 Возвращает get_current_state()
```

<a id="sym-1707742"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::current_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 129 · function

```
time_type boost::numeric::odeint::rosenbrock4_dense_output::current_time(void) const
```

AST · строки 129–132

```
131 Возвращает m_t
```

<a id="sym-1707743"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::previous_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 134 · function

```
const state_type & boost::numeric::odeint::rosenbrock4_dense_output::previous_state(void) const
```

Возвращает результат get_old_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–137

```
136 Возвращает get_old_state()
```

<a id="sym-1707744"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::previous_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 139 · function

```
time_type boost::numeric::odeint::rosenbrock4_dense_output::previous_time(void) const
```

AST · строки 139–142

```
141 Возвращает m_t_old
```

<a id="sym-1707745"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::current_time_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 144 · function

```
time_type boost::numeric::odeint::rosenbrock4_dense_output::current_time_step(void) const
```

AST · строки 144–147

```
146 Возвращает m_dt
```

<a id="sym-1707746"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::get_current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 154 · function

```
state_type & boost::numeric::odeint::rosenbrock4_dense_output::get_current_state(void)
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x1.m_v, при ложном — m_x2.m_v.

Границы Ctags · строки 154–157

```
156 Возвращает m_current_state_x1 ? m_x1.m_v : m_x2.m_v
```

<a id="sym-1707747"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::get_current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 159 · function

```
const state_type & boost::numeric::odeint::rosenbrock4_dense_output::get_current_state(void) const
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x1.m_v, при ложном — m_x2.m_v.

Границы Ctags · строки 159–162

```
161 Возвращает m_current_state_x1 ? m_x1.m_v : m_x2.m_v
```

<a id="sym-1707748"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::get_old_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 164 · function

```
state_type & boost::numeric::odeint::rosenbrock4_dense_output::get_old_state(void)
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x2.m_v, при ложном — m_x1.m_v.

Границы Ctags · строки 164–167

```
166 Возвращает m_current_state_x1 ? m_x2.m_v : m_x1.m_v
```

<a id="sym-1707749"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::get_old_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 169 · function

```
const state_type & boost::numeric::odeint::rosenbrock4_dense_output::get_old_state(void) const
```

Выбирает возвращаемое выражение по условию m_current_state_x1. При истинном условии вычисляется m_x2.m_v, при ложном — m_x1.m_v.

Границы Ctags · строки 169–172

```
171 Возвращает m_current_state_x1 ? m_x2.m_v : m_x1.m_v
```

<a id="sym-1707750"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::toggle_current_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 174 · function

```
void boost::numeric::odeint::rosenbrock4_dense_output::toggle_current_state(void)
```

AST · строки 174–177

```
176 Записывает в m_current_state_x1 значение ! m_current_state_x1
```

<a id="sym-1707751"></a>

## boost::numeric::odeint::rosenbrock4_dense_output::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/rosenbrock4_dense_output.hpp, строка 181 · function

```
bool boost::numeric::odeint::rosenbrock4_dense_output::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 181–187

```
183 Объявляет — bool resized = false;
184 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x1 , x , typename is_resizeable<state_type>::type() )
185 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x2 , x , typename is_resizeable<state_type>::type() )
186 Возвращает resized
```

<a id="sym-1707752"></a>

## boost::numeric::odeint::rk4_coefficients_a1::rk4_coefficients_a1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta4.hpp, строка 47 · function

```
boost::numeric::odeint::rk4_coefficients_a1::rk4_coefficients_a1(void)
```

AST · строки 47–50

```
49 Записывает в (*this)[0] значение static_cast< Value >( 1 ) / static_cast< Value >( 2 )
```

<a id="sym-1707753"></a>

## boost::numeric::odeint::rk4_coefficients_a2::rk4_coefficients_a2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta4.hpp, строка 56 · function

```
boost::numeric::odeint::rk4_coefficients_a2::rk4_coefficients_a2(void)
```

AST · строки 56–60

```
58 Записывает в (*this)[0] значение static_cast<Value>(0)
59 Записывает в (*this)[1] значение static_cast< Value >( 1 ) / static_cast< Value >( 2 )
```

<a id="sym-1707754"></a>

## boost::numeric::odeint::rk4_coefficients_a3::rk4_coefficients_a3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta4.hpp, строка 67 · function

```
boost::numeric::odeint::rk4_coefficients_a3::rk4_coefficients_a3(void)
```

AST · строки 67–72

```
69 Записывает в (*this)[0] значение static_cast<Value>(0)
70 Записывает в (*this)[1] значение static_cast<Value>(0)
71 Записывает в (*this)[2] значение static_cast<Value>(1)
```

<a id="sym-1707755"></a>

## boost::numeric::odeint::rk4_coefficients_b::rk4_coefficients_b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta4.hpp, строка 78 · function

```
boost::numeric::odeint::rk4_coefficients_b::rk4_coefficients_b(void)
```

AST · строки 78–84

```
80 Записывает в (*this)[0] значение static_cast<Value>(1)/static_cast<Value>(6)
81 Записывает в (*this)[1] значение static_cast<Value>(1)/static_cast<Value>(3)
82 Записывает в (*this)[2] значение static_cast<Value>(1)/static_cast<Value>(3)
83 Записывает в (*this)[3] значение static_cast<Value>(1)/static_cast<Value>(6)
```

<a id="sym-1707756"></a>

## boost::numeric::odeint::rk4_coefficients_c::rk4_coefficients_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta4.hpp, строка 90 · function

```
boost::numeric::odeint::rk4_coefficients_c::rk4_coefficients_c(void)
```

AST · строки 90–96

```
92 Записывает в (*this)[0] значение static_cast<Value>(0)
93 Записывает в (*this)[1] значение static_cast< Value >( 1 ) / static_cast< Value >( 2 )
94 Записывает в (*this)[2] значение static_cast< Value >( 1 ) / static_cast< Value >( 2 )
95 Записывает в (*this)[3] значение static_cast<Value>(1)
```

<a id="sym-1707757"></a>

## boost::numeric::odeint::runge_kutta4::runge_kutta4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta4.hpp, строка 139 · function

```
boost::numeric::odeint::runge_kutta4::runge_kutta4(const algebra_type & algebra=algebra_type ())
```

AST · строки 139–142

```
139 Инициализирует — : stepper_base_type( boost::fusion::make_vector( rk4_coefficients_a1<Value>() , rk4_coefficients_a2<Value>() , rk4_coefficients_a3<Value>() ) , rk4_coefficients_b<Value>() , rk4_coefficients_c<Value>() , algebra )
142 Пустое тело функции.
```

<a id="sym-1707758"></a>

## boost::numeric::odeint::runge_kutta4_classic::runge_kutta4_classic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta4_classic.hpp, строка 83 · function

```
boost::numeric::odeint::runge_kutta4_classic::runge_kutta4_classic(const algebra_type & algebra=algebra_type ())
```

AST · строки 83–84

```
83 Инициализирует — : stepper_base_type( algebra )
84 Пустое тело функции.
```

<a id="sym-1707759"></a>

## boost::numeric::odeint::runge_kutta4_classic::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta4_classic.hpp, строка 88 · function

```
void boost::numeric::odeint::runge_kutta4_classic::do_step_impl(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt)
```

AST с фрагментами · строки 88–138

```
92 Объявляет — static const value_type val1 = static_cast< value_type >( 1 );
94 Вызывает m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
96 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
98 Объявляет — const time_type dh = dt / static_cast< value_type >( 2 );
99 Объявляет — const time_type th = t + dh;
103 Вызывает stepper_base_type::m_algebra.for_each3( m_x_tmp.m_v , in , dxdt , typename operations_type::template scale_sum2< value_type , time_type >( val1 , dh ) )
108 Вызывает sys( m_x_tmp.m_v , m_dxt.m_v , th )
111 Вызывает stepper_base_type::m_algebra.for_each3( m_x_tmp.m_v , in , m_dxt.m_v , typename operations_type::template scale_sum2< value_type , time_type >( val1 , dh ) )
116 Вызывает sys( m_x_tmp.m_v , m_dxm.m_v , th )
118 Вызывает stepper_base_type::m_algebra.for_each3( m_x_tmp.m_v , in , m_dxm.m_v , typename operations_type::template scale_sum2< value_type , time_type >( val1 , dt ) )
123 Вызывает sys( m_x_tmp.m_v , m_dxh.m_v , t + dt )
126 Объявляет — time_type dt6 = dt / static_cast< value_type >( 6 );
127 Объявляет — time_type dt3 = dt / static_cast< value_type >( 3 );
128 Вызывает stepper_base_type::m_algebra.for_each6( out , in , dxdt , m_dxt.m_v , m_dxm.m_v , m_dxh.m_v , typename operations_type::template scale_sum5< value_type , time_type , time_type , time_type , time_type >( 1.0 , dt6 , dt3 , dt3 , dt6 ) )
```

<a id="sym-1707760"></a>

## boost::numeric::odeint::runge_kutta4_classic::do_step_impl::__anon7954c9440102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta4_classic.hpp, строка 94 · function

```
boost::numeric::odeint::runge_kutta4_classic::do_step_impl::__anon7954c9440102(auto&& arg)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [this]
94 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707761"></a>

## boost::numeric::odeint::runge_kutta4_classic::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta4_classic.hpp, строка 141 · function

```
void boost::numeric::odeint::runge_kutta4_classic::adjust_size(const StateType & x)
```

AST · строки 141–145

```
143 Вызывает resize_impl( x )
144 Вызывает stepper_base_type::adjust_size( x )
```

<a id="sym-1707762"></a>

## boost::numeric::odeint::runge_kutta4_classic::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta4_classic.hpp, строка 150 · function

```
bool boost::numeric::odeint::runge_kutta4_classic::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 150–158

```
152 Объявляет — bool resized = false;
153 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x_tmp , x , typename is_resizeable<state_type>::type() )
154 Обновляет resized операцией |= с adjust_size_by_resizeability( m_dxm , x , typename is_resizeable<deriv_type>::type() )
155 Обновляет resized операцией |= с adjust_size_by_resizeability( m_dxt , x , typename is_resizeable<deriv_type>::type() )
156 Обновляет resized операцией |= с adjust_size_by_resizeability( m_dxh , x , typename is_resizeable<deriv_type>::type() )
157 Возвращает resized
```

<a id="sym-1707763"></a>

## boost::numeric::odeint::rk54_ck_coefficients_a1::rk54_ck_coefficients_a1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54.hpp, строка 48 · function

```
boost::numeric::odeint::rk54_ck_coefficients_a1::rk54_ck_coefficients_a1(void)
```

AST · строки 48–51

```
50 Записывает в (*this)[0] значение static_cast< Value >( 1 )/static_cast< Value >( 5 )
```

<a id="sym-1707764"></a>

## boost::numeric::odeint::rk54_ck_coefficients_a2::rk54_ck_coefficients_a2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54.hpp, строка 57 · function

```
boost::numeric::odeint::rk54_ck_coefficients_a2::rk54_ck_coefficients_a2(void)
```

AST · строки 57–61

```
59 Записывает в (*this)[0] значение static_cast<Value>( 3 )/static_cast<Value>( 40 )
60 Записывает в (*this)[1] значение static_cast<Value>( 9 )/static_cast<Value>( 40 )
```

<a id="sym-1707765"></a>

## boost::numeric::odeint::rk54_ck_coefficients_a3::rk54_ck_coefficients_a3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54.hpp, строка 68 · function

```
boost::numeric::odeint::rk54_ck_coefficients_a3::rk54_ck_coefficients_a3(void)
```

AST · строки 68–73

```
70 Записывает в (*this)[0] значение static_cast<Value>( 3 )/static_cast<Value>( 10 )
71 Записывает в (*this)[1] значение static_cast<Value>( -9 )/static_cast<Value>( 10 )
72 Записывает в (*this)[2] значение static_cast<Value>( 6 )/static_cast<Value>( 5 )
```

<a id="sym-1707766"></a>

## boost::numeric::odeint::rk54_ck_coefficients_a4::rk54_ck_coefficients_a4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54.hpp, строка 79 · function

```
boost::numeric::odeint::rk54_ck_coefficients_a4::rk54_ck_coefficients_a4(void)
```

AST · строки 79–85

```
81 Записывает в (*this)[0] значение static_cast<Value>( -11 )/static_cast<Value>( 54 )
82 Записывает в (*this)[1] значение static_cast<Value>( 5 )/static_cast<Value>( 2 )
83 Записывает в (*this)[2] значение static_cast<Value>( -70 )/static_cast<Value>( 27 )
84 Записывает в (*this)[3] значение static_cast<Value>( 35 )/static_cast<Value>( 27 )
```

<a id="sym-1707767"></a>

## boost::numeric::odeint::rk54_ck_coefficients_a5::rk54_ck_coefficients_a5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54.hpp, строка 91 · function

```
boost::numeric::odeint::rk54_ck_coefficients_a5::rk54_ck_coefficients_a5(void)
```

AST · строки 91–98

```
93 Записывает в (*this)[0] значение static_cast<Value>( 1631 )/static_cast<Value>( 55296 )
94 Записывает в (*this)[1] значение static_cast<Value>( 175 )/static_cast<Value>( 512 )
95 Записывает в (*this)[2] значение static_cast<Value>( 575 )/static_cast<Value>( 13824 )
96 Записывает в (*this)[3] значение static_cast<Value>( 44275 )/static_cast<Value>( 110592 )
97 Записывает в (*this)[4] значение static_cast<Value>( 253 )/static_cast<Value>( 4096 )
```

<a id="sym-1707768"></a>

## boost::numeric::odeint::rk54_ck_coefficients_b::rk54_ck_coefficients_b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54.hpp, строка 104 · function

```
boost::numeric::odeint::rk54_ck_coefficients_b::rk54_ck_coefficients_b(void)
```

AST · строки 104–112

```
106 Записывает в (*this)[0] значение static_cast<Value>( 37 )/static_cast<Value>( 378 )
107 Записывает в (*this)[1] значение static_cast<Value>( 0 )
108 Записывает в (*this)[2] значение static_cast<Value>( 250 )/static_cast<Value>( 621 )
109 Записывает в (*this)[3] значение static_cast<Value>( 125 )/static_cast<Value>( 594 )
110 Записывает в (*this)[4] значение static_cast<Value>( 0 )
111 Записывает в (*this)[5] значение static_cast<Value>( 512 )/static_cast<Value>( 1771 )
```

<a id="sym-1707769"></a>

## boost::numeric::odeint::rk54_ck_coefficients_db::rk54_ck_coefficients_db

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54.hpp, строка 118 · function

```
boost::numeric::odeint::rk54_ck_coefficients_db::rk54_ck_coefficients_db(void)
```

AST · строки 118–126

```
120 Записывает в (*this)[0] значение static_cast<Value>( 37 )/static_cast<Value>( 378 ) - static_cast<Value>( 2825 )/static_cast<Value>( 27648 )
121 Записывает в (*this)[1] значение static_cast<Value>( 0 )
122 Записывает в (*this)[2] значение static_cast<Value>( 250 )/static_cast<Value>( 621 ) - static_cast<Value>( 18575 )/static_cast<Value>( 48384 )
123 Записывает в (*this)[3] значение static_cast<Value>( 125 )/static_cast<Value>( 594 ) - static_cast<Value>( 13525 )/static_cast<Value>( 55296 )
124 Записывает в (*this)[4] значение static_cast<Value>( -277 )/static_cast<Value>( 14336 )
125 Записывает в (*this)[5] значение static_cast<Value>( 512 )/static_cast<Value>( 1771 ) - static_cast<Value>( 1 )/static_cast<Value>( 4 )
```

<a id="sym-1707770"></a>

## boost::numeric::odeint::rk54_ck_coefficients_c::rk54_ck_coefficients_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54.hpp, строка 133 · function

```
boost::numeric::odeint::rk54_ck_coefficients_c::rk54_ck_coefficients_c(void)
```

AST · строки 133–141

```
135 Записывает в (*this)[0] значение static_cast<Value>(0)
136 Записывает в (*this)[1] значение static_cast<Value>( 1 )/static_cast<Value>( 5 )
137 Записывает в (*this)[2] значение static_cast<Value>( 3 )/static_cast<Value>( 10 )
138 Записывает в (*this)[3] значение static_cast<Value>( 3 )/static_cast<Value>( 5 )
139 Записывает в (*this)[4] значение static_cast<Value>( 1 )
140 Записывает в (*this)[5] значение static_cast<Value>( 7 )/static_cast<Value>( 8 )
```

<a id="sym-1707771"></a>

## boost::numeric::odeint::runge_kutta_cash_karp54::runge_kutta_cash_karp54

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54.hpp, строка 183 · function

```
boost::numeric::odeint::runge_kutta_cash_karp54::runge_kutta_cash_karp54(const algebra_type & algebra=algebra_type ())
```

AST · строки 183–191

```
183 Инициализирует — : stepper_base_type( boost::fusion::make_vector( rk54_ck_coefficients_a1<Value>() , rk54_ck_coefficients_a2<Value>() , rk54_ck_coefficients_a3<Value>() , rk54_ck_coefficients_a4<Value>() , rk54_ck_coefficients_a5<Value>() ) , rk54_ck_coefficients_b<Value>() , rk54_ck_coefficients_db<Value>() , rk54_ck_coefficients_c<Value>() , algebra )
191 Пустое тело функции.
```

<a id="sym-1707772"></a>

## boost::numeric::odeint::runge_kutta_cash_karp54_classic::runge_kutta_cash_karp54_classic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54_classic.hpp, строка 87 · function

```
boost::numeric::odeint::runge_kutta_cash_karp54_classic::runge_kutta_cash_karp54_classic(const algebra_type & algebra=algebra_type ())
```

AST · строки 87–88

```
87 Инициализирует — : stepper_base_type( algebra )
88 Пустое тело функции.
```

<a id="sym-1707773"></a>

## boost::numeric::odeint::runge_kutta_cash_karp54_classic::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54_classic.hpp, строка 93 · function

```
void boost::numeric::odeint::runge_kutta_cash_karp54_classic::do_step_impl(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt,Err & xerr)
```

AST с фрагментами · строки 93–112

```
95 Объявляет — const value_type c1 = static_cast<value_type> ( 37 ) / static_cast<value_type>( 378 );
96 Объявляет — const value_type c3 = static_cast<value_type> ( 250 ) / static_cast<value_type>( 621 );
97 Объявляет — const value_type c4 = static_cast<value_type> ( 125 ) / static_cast<value_type>( 594 );
98 Объявляет — const value_type c6 = static_cast<value_type> ( 512 ) / static_cast<value_type>( 1771 );
100 Объявляет — const value_type dc1 = c1 - static_cast<value_type> ( 2825 ) / static_cast<value_type>( 27648 );
101 Объявляет — const value_type dc3 = c3 - static_cast<value_type> ( 18575 ) / static_cast<value_type>( 48384 );
102 Объявляет — const value_type dc4 = c4 - static_cast<value_type> ( 13525 ) / static_cast<value_type>( 55296 );
103 Объявляет — const value_type dc5 = static_cast<value_type> ( -277 ) / static_cast<value_type>( 14336 );
104 Объявляет — const value_type dc6 = c6 - static_cast<value_type> ( 1 ) / static_cast<value_type> ( 4 );
106 Вызывает do_step_impl( system , in , dxdt , t , out , dt )
109 Вызывает stepper_base_type::m_algebra.for_each6( xerr , dxdt , m_k3.m_v , m_k4.m_v , m_k5.m_v , m_k6.m_v , typename operations_type::template scale_sum5< time_type , time_type , time_type , time_type , time_type >( dt*dc1 , dt*dc3 , dt*dc4 , dt*dc5 , dt*dc6 ))
```

<a id="sym-1707774"></a>

## boost::numeric::odeint::runge_kutta_cash_karp54_classic::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54_classic.hpp, строка 117 · function

```
void boost::numeric::odeint::runge_kutta_cash_karp54_classic::do_step_impl(System system,const StateIn & in,const DerivIn & dxdt,time_type t,StateOut & out,time_type dt)
```

AST с фрагментами · строки 117–176

```
119 Объявляет — const value_type a2 = static_cast<value_type> ( 1 ) / static_cast<value_type> ( 5 );
120 Объявляет — const value_type a3 = static_cast<value_type> ( 3 ) / static_cast<value_type> ( 10 );
121 Объявляет — const value_type a4 = static_cast<value_type> ( 3 ) / static_cast<value_type> ( 5 );
122 Объявляет — const value_type a5 = static_cast<value_type> ( 1 );
123 Объявляет — const value_type a6 = static_cast<value_type> ( 7 ) / static_cast<value_type> ( 8 );
125 Объявляет — const value_type b21 = static_cast<value_type> ( 1 ) / static_cast<value_type> ( 5 );
126 Объявляет — const value_type b31 = static_cast<value_type> ( 3 ) / static_cast<value_type>( 40 );
127 Объявляет — const value_type b32 = static_cast<value_type> ( 9 ) / static_cast<value_type>( 40 );
128 Объявляет — const value_type b41 = static_cast<value_type> ( 3 ) / static_cast<value_type> ( 10 );
129 Объявляет — const value_type b42 = static_cast<value_type> ( -9 ) / static_cast<value_type> ( 10 );
130 Объявляет — const value_type b43 = static_cast<value_type> ( 6 ) / static_cast<value_type> ( 5 );
131 Объявляет — const value_type b51 = static_cast<value_type> ( -11 ) / static_cast<value_type>( 54 );
132 Объявляет — const value_type b52 = static_cast<value_type> ( 5 ) / static_cast<value_type> ( 2 );
133 Объявляет — const value_type b53 = static_cast<value_type> ( -70 ) / static_cast<value_type>( 27 );
134 Объявляет — const value_type b54 = static_cast<value_type> ( 35 ) / static_cast<value_type>( 27 );
135 Объявляет — const value_type b61 = static_cast<value_type> ( 1631 ) / static_cast<value_type>( 55296 );
136 Объявляет — const value_type b62 = static_cast<value_type> ( 175 ) / static_cast<value_type>( 512 );
137 Объявляет — const value_type b63 = static_cast<value_type> ( 575 ) / static_cast<value_type>( 13824 );
138 Объявляет — const value_type b64 = static_cast<value_type> ( 44275 ) / static_cast<value_type>( 110592 );
139 Объявляет — const value_type b65 = static_cast<value_type> ( 253 ) / static_cast<value_type>( 4096 );
141 Объявляет — const value_type c1 = static_cast<value_type> ( 37 ) / static_cast<value_type>( 378 );
142 Объявляет — const value_type c3 = static_cast<value_type> ( 250 ) / static_cast<value_type>( 621 );
143 Объявляет — const value_type c4 = static_cast<value_type> ( 125 ) / static_cast<value_type>( 594 );
144 Объявляет — const value_type c6 = static_cast<value_type> ( 512 ) / static_cast<value_type>( 1771 );
146 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
148 Вызывает m_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
151 Вызывает stepper_base_type::m_algebra.for_each3( m_x_tmp.m_v , in , dxdt , typename operations_type::template scale_sum2< value_type , time_type >( 1.0 , dt*b21 ) )
154 Вызывает sys( m_x_tmp.m_v , m_k2.m_v , t + dt*a2 )
156 Вызывает stepper_base_type::m_algebra.for_each4( m_x_tmp.m_v , in , dxdt , m_k2.m_v , typename operations_type::template scale_sum3< value_type , time_type , time_type >( 1.0 , dt*b31 , dt*b32 ))
159 Вызывает sys( m_x_tmp.m_v , m_k3.m_v , t + dt*a3 )
161 Вызывает stepper_base_type::m_algebra.for_each5( m_x_tmp.m_v , in , dxdt , m_k2.m_v , m_k3.m_v , typename operations_type::template scale_sum4< value_type , time_type , time_type , time_type >( 1.0 , dt*b41 , dt*b42 , dt*b43 ))
164 Вызывает sys( m_x_tmp.m_v, m_k4.m_v , t + dt*a4 )
165 Вызывает stepper_base_type::m_algebra.for_each6( m_x_tmp.m_v , in , dxdt , m_k2.m_v , m_k3.m_v , m_k4.m_v , typename operations_type::template scale_sum5< value_type , time_type , time_type , time_type , time_type >( 1.0 , dt*b51 , dt*b52 , dt*b53 , dt*b54 ))
168 Вызывает sys( m_x_tmp.m_v , m_k5.m_v , t + dt*a5 )
169 Вызывает stepper_base_type::m_algebra.for_each7( m_x_tmp.m_v , in , dxdt , m_k2.m_v , m_k3.m_v , m_k4.m_v , m_k5.m_v , typename operations_type::template scale_sum6< value_type , time_type , time_type , time_type , time_type , time_type >( 1.0 , dt*b61 , dt*b62 , dt*b63 , dt*b64 , dt*b65 ))
172 Вызывает sys( m_x_tmp.m_v , m_k6.m_v , t + dt*a6 )
173 Вызывает stepper_base_type::m_algebra.for_each6( out , in , dxdt , m_k3.m_v , m_k4.m_v , m_k6.m_v , typename operations_type::template scale_sum5< value_type , time_type , time_type , time_type , time_type >( 1.0 , dt*c1 , dt*c3 , dt*c4 , dt*c6 ))
```

<a id="sym-1707775"></a>

## boost::numeric::odeint::runge_kutta_cash_karp54_classic::do_step_impl::__anonc622a5640102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54_classic.hpp, строка 148 · function

```
boost::numeric::odeint::runge_kutta_cash_karp54_classic::do_step_impl::__anonc622a5640102(auto&& arg)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [this]
148 Возвращает this->resize_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707776"></a>

## boost::numeric::odeint::runge_kutta_cash_karp54_classic::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54_classic.hpp, строка 183 · function

```
void boost::numeric::odeint::runge_kutta_cash_karp54_classic::adjust_size(const StateIn & x)
```

AST · строки 183–187

```
185 Вызывает resize_impl( x )
186 Вызывает stepper_base_type::adjust_size( x )
```

<a id="sym-1707777"></a>

## boost::numeric::odeint::runge_kutta_cash_karp54_classic::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_cash_karp54_classic.hpp, строка 192 · function

```
bool boost::numeric::odeint::runge_kutta_cash_karp54_classic::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 192–202

```
194 Объявляет — bool resized = false;
195 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x_tmp , x , typename is_resizeable<state_type>::type() )
196 Обновляет resized операцией |= с adjust_size_by_resizeability( m_k2 , x , typename is_resizeable<deriv_type>::type() )
197 Обновляет resized операцией |= с adjust_size_by_resizeability( m_k3 , x , typename is_resizeable<deriv_type>::type() )
198 Обновляет resized операцией |= с adjust_size_by_resizeability( m_k4 , x , typename is_resizeable<deriv_type>::type() )
199 Обновляет resized операцией |= с adjust_size_by_resizeability( m_k5 , x , typename is_resizeable<deriv_type>::type() )
200 Обновляет resized операцией |= с adjust_size_by_resizeability( m_k6 , x , typename is_resizeable<deriv_type>::type() )
201 Возвращает resized
```

<a id="sym-1707778"></a>

## boost::numeric::odeint::runge_kutta_dopri5::runge_kutta_dopri5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_dopri5.hpp, строка 87 · function

```
boost::numeric::odeint::runge_kutta_dopri5::runge_kutta_dopri5(const algebra_type & algebra=algebra_type ())
```

AST · строки 87–88

```
87 Инициализирует — : stepper_base_type( algebra )
88 Пустое тело функции.
```

<a id="sym-1707779"></a>

## boost::numeric::odeint::runge_kutta_dopri5::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_dopri5.hpp, строка 92 · function

```
void boost::numeric::odeint::runge_kutta_dopri5::do_step_impl(System system,const StateIn & in,const DerivIn & dxdt_in,time_type t,StateOut & out,DerivOut & dxdt_out,time_type dt)
```

AST с фрагментами · строки 92–158

```
95 Объявляет — const value_type a2 = static_cast<value_type> ( 1 ) / static_cast<value_type>( 5 );
96 Объявляет — const value_type a3 = static_cast<value_type> ( 3 ) / static_cast<value_type> ( 10 );
97 Объявляет — const value_type a4 = static_cast<value_type> ( 4 ) / static_cast<value_type> ( 5 );
98 Объявляет — const value_type a5 = static_cast<value_type> ( 8 )/static_cast<value_type> ( 9 );
100 Объявляет — const value_type b21 = static_cast<value_type> ( 1 ) / static_cast<value_type> ( 5 );
102 Объявляет — const value_type b31 = static_cast<value_type> ( 3 ) / static_cast<value_type>( 40 );
103 Объявляет — const value_type b32 = static_cast<value_type> ( 9 ) / static_cast<value_type>( 40 );
105 Объявляет — const value_type b41 = static_cast<value_type> ( 44 ) / static_cast<value_type> ( 45 );
106 Объявляет — const value_type b42 = static_cast<value_type> ( -56 ) / static_cast<value_type> ( 15 );
107 Объявляет — const value_type b43 = static_cast<value_type> ( 32 ) / static_cast<value_type> ( 9 );
109 Объявляет — const value_type b51 = static_cast<value_type> ( 19372 ) / static_cast<value_type>( 6561 );
110 Объявляет — const value_type b52 = static_cast<value_type> ( -25360 ) / static_cast<value_type> ( 2187 );
111 Объявляет — const value_type b53 = static_cast<value_type> ( 64448 ) / static_cast<value_type>( 6561 );
112 Объявляет — const value_type b54 = static_cast<value_type> ( -212 ) / static_cast<value_type>( 729 );
114 Объявляет — const value_type b61 = static_cast<value_type> ( 9017 ) / static_cast<value_type>( 3168 );
115 Объявляет — const value_type b62 = static_cast<value_type> ( -355 ) / static_cast<value_type>( 33 );
116 Объявляет — const value_type b63 = static_cast<value_type> ( 46732 ) / static_cast<value_type>( 5247 );
117 Объявляет — const value_type b64 = static_cast<value_type> ( 49 ) / static_cast<value_type>( 176 );
118 Объявляет — const value_type b65 = static_cast<value_type> ( -5103 ) / static_cast<value_type>( 18656 );
120 Объявляет — const value_type c1 = static_cast<value_type> ( 35 ) / static_cast<value_type>( 384 );
121 Объявляет — const value_type c3 = static_cast<value_type> ( 500 ) / static_cast<value_type>( 1113 );
122 Объявляет — const value_type c4 = static_cast<value_type> ( 125 ) / static_cast<value_type>( 192 );
123 Объявляет — const value_type c5 = static_cast<value_type> ( -2187 ) / static_cast<value_type>( 6784 );
124 Объявляет — const value_type c6 = static_cast<value_type> ( 11 ) / static_cast<value_type>( 84 );
126 Объявляет — typename odeint::unwrap_reference< System >::type &sys = system;
128 Вызывает m_k_x_tmp_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_k_x_tmp_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
131 Вызывает stepper_base_type::m_algebra.for_each3( m_x_tmp.m_v , in , dxdt_in , typename operations_type::template scale_sum2< value_type , time_type >( 1.0 , dt*b21 ) )
134 Вызывает sys( m_x_tmp.m_v , m_k2.m_v , t + dt*a2 )
136 Вызывает stepper_base_type::m_algebra.for_each4( m_x_tmp.m_v , in , dxdt_in , m_k2.m_v , typename operations_type::template scale_sum3< value_type , time_type , time_type >( 1.0 , dt*b31 , dt*b32 ))
139 Вызывает sys( m_x_tmp.m_v , m_k3.m_v , t + dt*a3 )
141 Вызывает stepper_base_type::m_algebra.for_each5( m_x_tmp.m_v , in , dxdt_in , m_k2.m_v , m_k3.m_v , typename operations_type::template scale_sum4< value_type , time_type , time_type , time_type >( 1.0 , dt*b41 , dt*b42 , dt*b43 ))
144 Вызывает sys( m_x_tmp.m_v, m_k4.m_v , t + dt*a4 )
145 Вызывает stepper_base_type::m_algebra.for_each6( m_x_tmp.m_v , in , dxdt_in , m_k2.m_v , m_k3.m_v , m_k4.m_v , typename operations_type::template scale_sum5< value_type , time_type , time_type , time_type , time_type >( 1.0 , dt*b51 , dt*b52 , dt*b53 , dt*b54 ))
148 Вызывает sys( m_x_tmp.m_v , m_k5.m_v , t + dt*a5 )
149 Вызывает stepper_base_type::m_algebra.for_each7( m_x_tmp.m_v , in , dxdt_in , m_k2.m_v , m_k3.m_v , m_k4.m_v , m_k5.m_v , typename operations_type::template scale_sum6< value_type , time_type , time_type , time_type , time_type , time_type >( 1.0 , dt*b61 , dt*b62 , dt*b63 , dt*b64 , dt*b65 ))
152 Вызывает sys( m_x_tmp.m_v , m_k6.m_v , t + dt )
153 Вызывает stepper_base_type::m_algebra.for_each7( out , in , dxdt_in , m_k3.m_v , m_k4.m_v , m_k5.m_v , m_k6.m_v , typename operations_type::template scale_sum6< value_type , time_type , time_type , time_type , time_type , time_type >( 1.0 , dt*c1 , dt*c3 , dt*c4 , dt*c5 , dt*c6 ))
157 Вызывает sys( out , dxdt_out , t + dt )
```

<a id="sym-1707780"></a>

## boost::numeric::odeint::runge_kutta_dopri5::do_step_impl::__anond9c6ff410102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_dopri5.hpp, строка 128 · function

```
boost::numeric::odeint::runge_kutta_dopri5::do_step_impl::__anond9c6ff410102(auto&& arg)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [this]
128 Возвращает this->resize_k_x_tmp_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707781"></a>

## boost::numeric::odeint::runge_kutta_dopri5::do_step_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_dopri5.hpp, строка 163 · function

```
void boost::numeric::odeint::runge_kutta_dopri5::do_step_impl(System system,const StateIn & in,const DerivIn & dxdt_in,time_type t,StateOut & out,DerivOut & dxdt_out,time_type dt,Err & xerr)
```

AST с фрагментами · строки 163–199

```
166 Объявляет — const value_type c1 = static_cast<value_type> ( 35 ) / static_cast<value_type>( 384 );
167 Объявляет — const value_type c3 = static_cast<value_type> ( 500 ) / static_cast<value_type>( 1113 );
168 Объявляет — const value_type c4 = static_cast<value_type> ( 125 ) / static_cast<value_type>( 192 );
169 Объявляет — const value_type c5 = static_cast<value_type> ( -2187 ) / static_cast<value_type>( 6784 );
170 Объявляет — const value_type c6 = static_cast<value_type> ( 11 ) / static_cast<value_type>( 84 );
172 Объявляет — const value_type dc1 = c1 - static_cast<value_type> ( 5179 ) / static_cast<value_type>( 57600 );
173 Объявляет — const value_type dc3 = c3 - static_cast<value_type> ( 7571 ) / static_cast<value_type>( 16695 );
174 Объявляет — const value_type dc4 = c4 - static_cast<value_type> ( 393 ) / static_cast<value_type>( 640 );
175 Объявляет — const value_type dc5 = c5 - static_cast<value_type> ( -92097 ) / static_cast<value_type>( 339200 );
176 Объявляет — const value_type dc6 = c6 - static_cast<value_type> ( 187 ) / static_cast<value_type>( 2100 );
177 Объявляет — const value_type dc7 = static_cast<value_type>( -1 ) / static_cast<value_type> ( 40 );
180 Если ( same_instance( dxdt_in , dxdt_out ) )
182   Вызывает m_dxdt_tmp_resizer.adjust_size(in, [this](auto&& arg) { return this->resize_dxdt_tmp_impl<StateIn>(std::forward<decltype(arg)>(arg)); })
183   Вызывает boost::numeric::odeint::copy( dxdt_in , m_dxdt_tmp.m_v )
184   Вызывает do_step_impl( system , in , dxdt_in , t , out , dxdt_out , dt )
186   Вызывает stepper_base_type::m_algebra.for_each7( xerr , m_dxdt_tmp.m_v , m_k3.m_v , m_k4.m_v , m_k5.m_v , m_k6.m_v , dxdt_out , typename operations_type::template scale_sum6< time_type , time_type , time_type , time_type , time_type , time_type >( dt*dc1 , dt*dc3 , dt*dc4 , dt*dc5 , dt*dc6 , dt*dc7 ) )
190 Иначе
192   Вызывает do_step_impl( system , in , dxdt_in , t , out , dxdt_out , dt )
194   Вызывает stepper_base_type::m_algebra.for_each7( xerr , dxdt_in , m_k3.m_v , m_k4.m_v , m_k5.m_v , m_k6.m_v , dxdt_out , typename operations_type::template scale_sum6< time_type , time_type , time_type , time_type , time_type , time_type >( dt*dc1 , dt*dc3 , dt*dc4 , dt*dc5 , dt*dc6 , dt*dc7 ) )
```

<a id="sym-1707782"></a>

## boost::numeric::odeint::runge_kutta_dopri5::do_step_impl::__anond9c6ff410202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_dopri5.hpp, строка 182 · function

```
boost::numeric::odeint::runge_kutta_dopri5::do_step_impl::__anond9c6ff410202(auto&& arg)
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [this]
182 Возвращает this->resize_dxdt_tmp_impl<StateIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707783"></a>

## boost::numeric::odeint::runge_kutta_dopri5::calc_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_dopri5.hpp, строка 227 · function

```
void boost::numeric::odeint::runge_kutta_dopri5::calc_state(time_type t,StateOut & x,const StateIn1 & x_old,const DerivIn1 & deriv_old,time_type t_old,const StateIn2 &,const DerivIn2 & deriv_new,time_type t_new) const
```

AST с фрагментами · строки 227–269

```
231 Объявляет — const value_type b1 = static_cast<value_type> ( 35 ) / static_cast<value_type>( 384 );
232 Объявляет — const value_type b3 = static_cast<value_type> ( 500 ) / static_cast<value_type>( 1113 );
233 Объявляет — const value_type b4 = static_cast<value_type> ( 125 ) / static_cast<value_type>( 192 );
234 Объявляет — const value_type b5 = static_cast<value_type> ( -2187 ) / static_cast<value_type>( 6784 );
235 Объявляет — const value_type b6 = static_cast<value_type> ( 11 ) / static_cast<value_type>( 84 );
237 Объявляет — const time_type dt = ( t_new - t_old );
238 Объявляет — const value_type theta = ( t - t_old ) / dt;
239 Объявляет — const value_type X1 = static_cast< value_type >( 5 ) * ( static_cast< value_type >( 2558722523LL ) - static_cast< value_type >( 31403016 ) * theta ) / static_cast< value_type >( 11282082432LL );
240 Объявляет — const value_type X3 = static_cast< value_type >( 100 ) * ( static_cast< value_type >( 882725551 ) - static_cast< value_type >( 15701508 ) * theta ) / static_cast< value_type >( 32700410799LL );
241 Объявляет — const value_type X4 = static_cast< value_type >( 25 ) * ( static_cast< value_type >( 443332067 ) - static_cast< value_type >( 31403016 ) * theta ) / static_cast< value_type >( 1880347072LL ) ;
242 Объявляет — const value_type X5 = static_cast< value_type >( 32805 ) * ( static_cast< value_type >( 23143187 ) - static_cast< value_type >( 3489224 ) * theta ) / static_cast< value_type >( 199316789632LL );
243 Объявляет — const value_type X6 = static_cast< value_type >( 55 ) * ( static_cast< value_type >( 29972135 ) - static_cast< value_type >( 7076736 ) * theta ) / static_cast< value_type >( 822651844 );
244 Объявляет — const value_type X7 = static_cast< value_type >( 10 ) * ( static_cast< value_type >( 7414447 ) - static_cast< value_type >( 829305 ) * theta ) / static_cast< value_type >( 29380423 );
246 Объявляет — const value_type theta_m_1 = theta - static_cast< value_type >( 1 );
247 Объявляет — const value_type theta_sq = theta * theta;
248 Объявляет — const value_type A = theta_sq * ( static_cast< value_type >( 3 ) - static_cast< value_type >( 2 ) * theta );
249 Объявляет — const value_type B = theta_sq * theta_m_1;
250 Объявляет — const value_type C = theta_sq * theta_m_1 * theta_m_1;
251 Объявляет — const value_type D = theta * theta_m_1 * theta_m_1;
253 Объявляет — const value_type b1_theta = A * b1 - C * X1 + D;
254 Объявляет — const value_type b3_theta = A * b3 + C * X3;
255 Объявляет — const value_type b4_theta = A * b4 - C * X4;
256 Объявляет — const value_type b5_theta = A * b5 + C * X5;
257 Объявляет — const value_type b6_theta = A * b6 - C * X6;
258 Объявляет — const value_type b7_theta = B + C * X7;
267 Вызывает stepper_base_type::m_algebra.for_each8( x , x_old , deriv_old , m_k3.m_v , m_k4.m_v , m_k5.m_v , m_k6.m_v , deriv_new , typename operations_type::template scale_sum7< value_type , time_type , time_type , time_type , time_type , time_type , time_type >( 1.0 , dt * b1_theta , dt * b3_theta , dt * b4_theta , dt * b5_theta , dt * b6_theta , dt * b7_theta ) )
```

<a id="sym-1707784"></a>

## boost::numeric::odeint::runge_kutta_dopri5::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_dopri5.hpp, строка 273 · function

```
void boost::numeric::odeint::runge_kutta_dopri5::adjust_size(const StateIn & x)
```

AST · строки 273–278

```
275 Вызывает resize_k_x_tmp_impl( x )
276 Вызывает resize_dxdt_tmp_impl( x )
277 Вызывает stepper_base_type::adjust_size( x )
```

<a id="sym-1707785"></a>

## boost::numeric::odeint::runge_kutta_dopri5::resize_k_x_tmp_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_dopri5.hpp, строка 284 · function

```
bool boost::numeric::odeint::runge_kutta_dopri5::resize_k_x_tmp_impl(const StateIn & x)
```

AST с фрагментами · строки 284–294

```
286 Объявляет — bool resized = false;
287 Обновляет resized операцией |= с adjust_size_by_resizeability( m_x_tmp , x , typename is_resizeable<state_type>::type() )
288 Обновляет resized операцией |= с adjust_size_by_resizeability( m_k2 , x , typename is_resizeable<deriv_type>::type() )
289 Обновляет resized операцией |= с adjust_size_by_resizeability( m_k3 , x , typename is_resizeable<deriv_type>::type() )
290 Обновляет resized операцией |= с adjust_size_by_resizeability( m_k4 , x , typename is_resizeable<deriv_type>::type() )
291 Обновляет resized операцией |= с adjust_size_by_resizeability( m_k5 , x , typename is_resizeable<deriv_type>::type() )
292 Обновляет resized операцией |= с adjust_size_by_resizeability( m_k6 , x , typename is_resizeable<deriv_type>::type() )
293 Возвращает resized
```

<a id="sym-1707786"></a>

## boost::numeric::odeint::runge_kutta_dopri5::resize_dxdt_tmp_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_dopri5.hpp, строка 297 · function

```
bool boost::numeric::odeint::runge_kutta_dopri5::resize_dxdt_tmp_impl(const StateIn & x)
```

AST с фрагментами · строки 297–300

```
299 Возвращает adjust_size_by_resizeability( m_dxdt_tmp , x , typename is_resizeable<deriv_type>::type() )
```

<a id="sym-1707787"></a>

## boost::numeric::odeint::rk78_coefficients_a1::rk78_coefficients_a1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 49 · function

```
boost::numeric::odeint::rk78_coefficients_a1::rk78_coefficients_a1(void)
```

AST · строки 49–52

```
51 Записывает в (*this)[0] значение static_cast< Value >( 2 )/static_cast< Value >( 27 )
```

<a id="sym-1707788"></a>

## boost::numeric::odeint::rk78_coefficients_a2::rk78_coefficients_a2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 58 · function

```
boost::numeric::odeint::rk78_coefficients_a2::rk78_coefficients_a2(void)
```

AST · строки 58–62

```
60 Записывает в (*this)[0] значение static_cast< Value >( 1 )/static_cast< Value >( 36 )
61 Записывает в (*this)[1] значение static_cast< Value >( 1 )/static_cast< Value >( 12 )
```

<a id="sym-1707789"></a>

## boost::numeric::odeint::rk78_coefficients_a3::rk78_coefficients_a3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 69 · function

```
boost::numeric::odeint::rk78_coefficients_a3::rk78_coefficients_a3(void)
```

AST · строки 69–74

```
71 Записывает в (*this)[0] значение static_cast< Value >( 1 )/static_cast< Value >( 24 )
72 Записывает в (*this)[1] значение static_cast< Value >( 0 )
73 Записывает в (*this)[2] значение static_cast< Value >( 1 )/static_cast< Value >( 8 )
```

<a id="sym-1707790"></a>

## boost::numeric::odeint::rk78_coefficients_a4::rk78_coefficients_a4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 80 · function

```
boost::numeric::odeint::rk78_coefficients_a4::rk78_coefficients_a4(void)
```

AST · строки 80–86

```
82 Записывает в (*this)[0] значение static_cast< Value >( 5 )/static_cast< Value >( 12 )
83 Записывает в (*this)[1] значение static_cast< Value >( 0 )
84 Записывает в (*this)[2] значение static_cast< Value >( -25 )/static_cast< Value >( 16 )
85 Записывает в (*this)[3] значение static_cast< Value >( 25 )/static_cast< Value >( 16 )
```

<a id="sym-1707791"></a>

## boost::numeric::odeint::rk78_coefficients_a5::rk78_coefficients_a5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 92 · function

```
boost::numeric::odeint::rk78_coefficients_a5::rk78_coefficients_a5(void)
```

AST · строки 92–99

```
94 Записывает в (*this)[0] значение static_cast< Value >( 1 )/static_cast< Value >( 20 )
95 Записывает в (*this)[1] значение static_cast< Value >( 0 )
96 Записывает в (*this)[2] значение static_cast< Value >( 0 )
97 Записывает в (*this)[3] значение static_cast< Value >( 1 )/static_cast< Value >( 4 )
98 Записывает в (*this)[4] значение static_cast< Value >( 1 )/static_cast< Value >( 5 )
```

<a id="sym-1707792"></a>

## boost::numeric::odeint::rk78_coefficients_a6::rk78_coefficients_a6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 106 · function

```
boost::numeric::odeint::rk78_coefficients_a6::rk78_coefficients_a6(void)
```

AST · строки 106–114

```
108 Записывает в (*this)[0] значение static_cast< Value >( -25 )/static_cast< Value >( 108 )
109 Записывает в (*this)[1] значение static_cast< Value >( 0 )
110 Записывает в (*this)[2] значение static_cast< Value >( 0 )
111 Записывает в (*this)[3] значение static_cast< Value >( 125 )/static_cast< Value >( 108 )
112 Записывает в (*this)[4] значение static_cast< Value >( -65 )/static_cast< Value >( 27 )
113 Записывает в (*this)[5] значение static_cast< Value >( 125 )/static_cast< Value >( 54 )
```

<a id="sym-1707793"></a>

## boost::numeric::odeint::rk78_coefficients_a7::rk78_coefficients_a7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 120 · function

```
boost::numeric::odeint::rk78_coefficients_a7::rk78_coefficients_a7(void)
```

AST · строки 120–129

```
122 Записывает в (*this)[0] значение static_cast< Value >( 31 )/static_cast< Value >( 300 )
123 Записывает в (*this)[1] значение static_cast< Value >( 0 )
124 Записывает в (*this)[2] значение static_cast< Value >( 0 )
125 Записывает в (*this)[3] значение static_cast< Value >( 0 )
126 Записывает в (*this)[4] значение static_cast< Value >( 61 )/static_cast< Value >( 225 )
127 Записывает в (*this)[5] значение static_cast< Value >( -2 )/static_cast< Value >( 9 )
128 Записывает в (*this)[6] значение static_cast< Value >( 13 )/static_cast< Value >( 900 )
```

<a id="sym-1707794"></a>

## boost::numeric::odeint::rk78_coefficients_a8::rk78_coefficients_a8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 135 · function

```
boost::numeric::odeint::rk78_coefficients_a8::rk78_coefficients_a8(void)
```

AST · строки 135–145

```
137 Записывает в (*this)[0] значение static_cast< Value >( 2 )
138 Записывает в (*this)[1] значение static_cast< Value >( 0 )
139 Записывает в (*this)[2] значение static_cast< Value >( 0 )
140 Записывает в (*this)[3] значение static_cast< Value >( -53 )/static_cast< Value >( 6 )
141 Записывает в (*this)[4] значение static_cast< Value >( 704 )/static_cast< Value >( 45 )
142 Записывает в (*this)[5] значение static_cast< Value >( -107 )/static_cast< Value >( 9 )
143 Записывает в (*this)[6] значение static_cast< Value >( 67 )/static_cast< Value >( 90 )
144 Записывает в (*this)[7] значение static_cast< Value >( 3 )
```

<a id="sym-1707795"></a>

## boost::numeric::odeint::rk78_coefficients_a9::rk78_coefficients_a9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 151 · function

```
boost::numeric::odeint::rk78_coefficients_a9::rk78_coefficients_a9(void)
```

AST · строки 151–162

```
153 Записывает в (*this)[0] значение static_cast< Value >( -91 )/static_cast< Value >( 108 )
154 Записывает в (*this)[1] значение static_cast< Value >( 0 )
155 Записывает в (*this)[2] значение static_cast< Value >( 0 )
156 Записывает в (*this)[3] значение static_cast< Value >( 23 )/static_cast< Value >( 108 )
157 Записывает в (*this)[4] значение static_cast< Value >( -976 )/static_cast< Value >( 135 )
158 Записывает в (*this)[5] значение static_cast< Value >( 311 )/static_cast< Value >( 54 )
159 Записывает в (*this)[6] значение static_cast< Value >( -19 )/static_cast< Value >( 60 )
160 Записывает в (*this)[7] значение static_cast< Value >( 17 )/static_cast< Value >( 6 )
161 Записывает в (*this)[8] значение static_cast< Value >( -1 )/static_cast< Value >( 12 )
```

<a id="sym-1707796"></a>

## boost::numeric::odeint::rk78_coefficients_a10::rk78_coefficients_a10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 168 · function

```
boost::numeric::odeint::rk78_coefficients_a10::rk78_coefficients_a10(void)
```

AST · строки 168–180

```
170 Записывает в (*this)[0] значение static_cast< Value >( 2383 )/static_cast< Value >( 4100 )
171 Записывает в (*this)[1] значение static_cast< Value >( 0 )
172 Записывает в (*this)[2] значение static_cast< Value >( 0 )
173 Записывает в (*this)[3] значение static_cast< Value >( -341 )/static_cast< Value >( 164 )
174 Записывает в (*this)[4] значение static_cast< Value >( 4496 )/static_cast< Value >( 1025 )
175 Записывает в (*this)[5] значение static_cast< Value >( -301 )/static_cast< Value >( 82 )
176 Записывает в (*this)[6] значение static_cast< Value >( 2133 )/static_cast< Value >( 4100 )
177 Записывает в (*this)[7] значение static_cast< Value >( 45 )/static_cast< Value >( 82 )
178 Записывает в (*this)[8] значение static_cast< Value >( 45 )/static_cast< Value >( 164 )
179 Записывает в (*this)[9] значение static_cast< Value >( 18 )/static_cast< Value >( 41 )
```

<a id="sym-1707797"></a>

## boost::numeric::odeint::rk78_coefficients_a11::rk78_coefficients_a11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 186 · function

```
boost::numeric::odeint::rk78_coefficients_a11::rk78_coefficients_a11(void)
```

AST · строки 186–199

```
188 Записывает в (*this)[0] значение static_cast< Value >( 3 )/static_cast< Value >( 205 )
189 Записывает в (*this)[1] значение static_cast< Value >( 0 )
190 Записывает в (*this)[2] значение static_cast< Value >( 0 )
191 Записывает в (*this)[3] значение static_cast< Value >( 0 )
192 Записывает в (*this)[4] значение static_cast< Value >( 0 )
193 Записывает в (*this)[5] значение static_cast< Value >( -6 )/static_cast< Value >( 41 )
194 Записывает в (*this)[6] значение static_cast< Value >( -3 )/static_cast< Value >( 205 )
195 Записывает в (*this)[7] значение static_cast< Value >( -3 )/static_cast< Value >( 41 )
196 Записывает в (*this)[8] значение static_cast< Value >( 3 )/static_cast< Value >( 41 )
197 Записывает в (*this)[9] значение static_cast< Value >( 6 )/static_cast< Value >( 41 )
198 Записывает в (*this)[10] значение static_cast< Value >( 0 )
```

<a id="sym-1707798"></a>

## boost::numeric::odeint::rk78_coefficients_a12::rk78_coefficients_a12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 205 · function

```
boost::numeric::odeint::rk78_coefficients_a12::rk78_coefficients_a12(void)
```

AST · строки 205–219

```
207 Записывает в (*this)[0] значение static_cast< Value >( -1777 )/static_cast< Value >( 4100 )
208 Записывает в (*this)[1] значение static_cast< Value >( 0 )
209 Записывает в (*this)[2] значение static_cast< Value >( 0 )
210 Записывает в (*this)[3] значение static_cast< Value >( -341 )/static_cast< Value >( 164 )
211 Записывает в (*this)[4] значение static_cast< Value >( 4496 )/static_cast< Value >( 1025 )
212 Записывает в (*this)[5] значение static_cast< Value >( -289 )/static_cast< Value >( 82 )
213 Записывает в (*this)[6] значение static_cast< Value >( 2193 )/static_cast< Value >( 4100 )
214 Записывает в (*this)[7] значение static_cast< Value >( 51 )/static_cast< Value >( 82 )
215 Записывает в (*this)[8] значение static_cast< Value >( 33 )/static_cast< Value >( 164 )
216 Записывает в (*this)[9] значение static_cast< Value >( 12 )/static_cast< Value >( 41 )
217 Записывает в (*this)[10] значение static_cast< Value >( 0 )
218 Записывает в (*this)[11] значение static_cast< Value >( 1 )
```

<a id="sym-1707799"></a>

## boost::numeric::odeint::rk78_coefficients_b::rk78_coefficients_b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 225 · function

```
boost::numeric::odeint::rk78_coefficients_b::rk78_coefficients_b(void)
```

AST · строки 225–240

```
227 Записывает в (*this)[0] значение static_cast< Value >( 0 )
228 Записывает в (*this)[1] значение static_cast< Value >( 0 )
229 Записывает в (*this)[2] значение static_cast< Value >( 0 )
230 Записывает в (*this)[3] значение static_cast< Value >( 0 )
231 Записывает в (*this)[4] значение static_cast< Value >( 0 )
232 Записывает в (*this)[5] значение static_cast< Value >( 34 )/static_cast<Value>( 105 )
233 Записывает в (*this)[6] значение static_cast< Value >( 9 )/static_cast<Value>( 35 )
234 Записывает в (*this)[7] значение static_cast< Value >( 9 )/static_cast<Value>( 35 )
235 Записывает в (*this)[8] значение static_cast< Value >( 9 )/static_cast<Value>( 280 )
236 Записывает в (*this)[9] значение static_cast< Value >( 9 )/static_cast<Value>( 280 )
237 Записывает в (*this)[10] значение static_cast< Value >( 0 )
238 Записывает в (*this)[11] значение static_cast< Value >( 41 )/static_cast<Value>( 840 )
239 Записывает в (*this)[12] значение static_cast< Value >( 41 )/static_cast<Value>( 840 )
```

<a id="sym-1707800"></a>

## boost::numeric::odeint::rk78_coefficients_db::rk78_coefficients_db

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 246 · function

```
boost::numeric::odeint::rk78_coefficients_db::rk78_coefficients_db(void)
```

AST · строки 246–261

```
248 Записывает в (*this)[0] значение static_cast< Value >( 0 ) - static_cast< Value >( 41 )/static_cast<Value>( 840 )
249 Записывает в (*this)[1] значение static_cast< Value >( 0 )
250 Записывает в (*this)[2] значение static_cast< Value >( 0 )
251 Записывает в (*this)[3] значение static_cast< Value >( 0 )
252 Записывает в (*this)[4] значение static_cast< Value >( 0 )
253 Записывает в (*this)[5] значение static_cast< Value >( 0 )
254 Записывает в (*this)[6] значение static_cast< Value >( 0 )
255 Записывает в (*this)[7] значение static_cast< Value >( 0 )
256 Записывает в (*this)[8] значение static_cast< Value >( 0 )
257 Записывает в (*this)[9] значение static_cast< Value >( 0 )
258 Записывает в (*this)[10] значение static_cast< Value >( 0 ) - static_cast< Value >( 41 )/static_cast<Value>( 840 )
259 Записывает в (*this)[11] значение static_cast< Value >( 41 )/static_cast<Value>( 840 )
260 Записывает в (*this)[12] значение static_cast< Value >( 41 )/static_cast<Value>( 840 )
```

<a id="sym-1707801"></a>

## boost::numeric::odeint::rk78_coefficients_c::rk78_coefficients_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 268 · function

```
boost::numeric::odeint::rk78_coefficients_c::rk78_coefficients_c(void)
```

AST · строки 268–283

```
270 Записывает в (*this)[0] значение static_cast< Value >( 0 )
271 Записывает в (*this)[1] значение static_cast< Value >( 2 )/static_cast< Value >( 27 )
272 Записывает в (*this)[2] значение static_cast< Value >( 1 )/static_cast< Value >( 9 )
273 Записывает в (*this)[3] значение static_cast< Value >( 1 )/static_cast<Value>( 6 )
274 Записывает в (*this)[4] значение static_cast< Value >( 5 )/static_cast<Value>( 12 )
275 Записывает в (*this)[5] значение static_cast< Value >( 1 )/static_cast<Value>( 2 )
276 Записывает в (*this)[6] значение static_cast< Value >( 5 )/static_cast<Value>( 6 )
277 Записывает в (*this)[7] значение static_cast< Value >( 1 )/static_cast<Value>( 6 )
278 Записывает в (*this)[8] значение static_cast< Value >( 2 )/static_cast<Value>( 3 )
279 Записывает в (*this)[9] значение static_cast< Value >( 1 )/static_cast<Value>( 3 )
280 Записывает в (*this)[10] значение static_cast< Value >( 1 )
281 Записывает в (*this)[11] значение static_cast< Value >( 0 )
282 Записывает в (*this)[12] значение static_cast< Value >( 1 )
```

<a id="sym-1707802"></a>

## boost::numeric::odeint::runge_kutta_fehlberg78::runge_kutta_fehlberg78

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/runge_kutta_fehlberg78.hpp, строка 328 · function

```
boost::numeric::odeint::runge_kutta_fehlberg78::runge_kutta_fehlberg78(const algebra_type & algebra=algebra_type ())
```

AST · строки 328–334

```
328 Инициализирует — : stepper_base_type( boost::fusion::make_vector( rk78_coefficients_a1<Value>() , rk78_coefficients_a2<Value>() , rk78_coefficients_a3<Value>() , rk78_coefficients_a4<Value>() , rk78_coefficients_a5<Value>() , rk78_coefficients_a6<Value>() , rk78_coefficients_a7<Value>() , rk78_coefficients_a8<Value>() , rk78_coefficients_a9<Value>() , rk78_coefficients_a10<Value>() , rk78_coefficients_a11<Value>() , rk78_coefficients_a12<Value>() ) , rk78_coefficients_b<Value>() , rk78_coefficients_db<Value>() , rk78_coefficients_c<Value>() , algebra )
334 Пустое тело функции.
```

<a id="sym-1707803"></a>

## boost::numeric::odeint::detail::symplectic_euler_coef::coef_a_type::coef_a_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/symplectic_euler.hpp, строка 43 · function

```
boost::numeric::odeint::detail::symplectic_euler_coef::coef_a_type::coef_a_type(void)
```

AST · строки 43–46

```
45 Записывает в (*this)[0] значение static_cast< Value >( 1 )
```

<a id="sym-1707804"></a>

## boost::numeric::odeint::detail::symplectic_euler_coef::coef_b_type::coef_b_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/symplectic_euler.hpp, строка 52 · function

```
boost::numeric::odeint::detail::symplectic_euler_coef::coef_b_type::coef_b_type(void)
```

AST · строки 52–55

```
54 Записывает в (*this)[0] значение static_cast< Value >( 1 )
```

<a id="sym-1707805"></a>

## boost::numeric::odeint::symplectic_euler::symplectic_euler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/symplectic_euler.hpp, строка 96 · function

```
boost::numeric::odeint::symplectic_euler::symplectic_euler(const algebra_type & algebra=algebra_type ())
```

AST · строки 96–100

```
97 Инициализирует — : stepper_base_type( detail::symplectic_euler_coef::coef_a_type< value_type >() , detail::symplectic_euler_coef::coef_b_type< value_type >() , algebra )
100 Пустое тело функции.
```

<a id="sym-1707806"></a>

## boost::numeric::odeint::detail::symplectic_rkn_sb3a_m4_mclachlan::coef_a_type::coef_a_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/symplectic_rkn_sb3a_m4_mclachlan.hpp, строка 49 · function

```
boost::numeric::odeint::detail::symplectic_rkn_sb3a_m4_mclachlan::coef_a_type::coef_a_type(void)
```

AST · строки 49–59

```
51 Объявляет — using std::sqrt;
53 Объявляет — Value z = sqrt( static_cast< Value >( 7 ) / static_cast< Value >( 8 ) ) / static_cast< Value >( 3 );
54 Записывает в (*this)[0] значение static_cast< Value >( 1 ) / static_cast< Value >( 2 ) - z
55 Записывает в (*this)[1] значение static_cast< Value >( -1 ) / static_cast< Value >( 3 ) + z
56 Записывает в (*this)[2] значение static_cast< Value >( 2 ) / static_cast< Value >( 3 )
57 Записывает в (*this)[3] значение (*this)[1]
58 Записывает в (*this)[4] значение (*this)[0]
```

<a id="sym-1707807"></a>

## boost::numeric::odeint::detail::symplectic_rkn_sb3a_m4_mclachlan::coef_b_type::coef_b_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/symplectic_rkn_sb3a_m4_mclachlan.hpp, строка 65 · function

```
boost::numeric::odeint::detail::symplectic_rkn_sb3a_m4_mclachlan::coef_b_type::coef_b_type(void)
```

AST · строки 65–72

```
67 Записывает в (*this)[0] значение static_cast< Value >( 1 )
68 Записывает в (*this)[1] значение static_cast< Value >( -1 ) / static_cast< Value >( 2 )
69 Записывает в (*this)[2] значение (*this)[1]
70 Записывает в (*this)[3] значение (*this)[0]
71 Записывает в (*this)[4] значение static_cast< Value >( 0 )
```

<a id="sym-1707808"></a>

## boost::numeric::odeint::symplectic_rkn_sb3a_m4_mclachlan::symplectic_rkn_sb3a_m4_mclachlan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/symplectic_rkn_sb3a_m4_mclachlan.hpp, строка 116 · function

```
boost::numeric::odeint::symplectic_rkn_sb3a_m4_mclachlan::symplectic_rkn_sb3a_m4_mclachlan(const algebra_type & algebra=algebra_type ())
```

AST · строки 116–121

```
117 Инициализирует — : stepper_base_type( detail::symplectic_rkn_sb3a_m4_mclachlan::coef_a_type< value_type >() , detail::symplectic_rkn_sb3a_m4_mclachlan::coef_b_type< value_type >() , algebra )
121 Пустое тело функции.
```

<a id="sym-1707809"></a>

## boost::numeric::odeint::detail::symplectic_rkn_sb3a_mclachlan::coef_a_type::coef_a_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/symplectic_rkn_sb3a_mclachlan.hpp, строка 53 · function

```
boost::numeric::odeint::detail::symplectic_rkn_sb3a_mclachlan::coef_a_type::coef_a_type(void)
```

AST · строки 53–62

```
55 Записывает в (*this)[0] значение static_cast< Value >( 0.40518861839525227722 )
56 Записывает в (*this)[1] значение static_cast< Value >( -0.28714404081652408900 )
57 Записывает в (*this)[2] значение static_cast< Value >( 1 ) / static_cast< Value >( 2 ) - ( (*this)[0] + (*this)[1] )
58 Записывает в (*this)[3] значение (*this)[2]
59 Записывает в (*this)[4] значение (*this)[1]
60 Записывает в (*this)[5] значение (*this)[0]
```

<a id="sym-1707810"></a>

## boost::numeric::odeint::detail::symplectic_rkn_sb3a_mclachlan::coef_b_type::coef_b_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/symplectic_rkn_sb3a_mclachlan.hpp, строка 68 · function

```
boost::numeric::odeint::detail::symplectic_rkn_sb3a_mclachlan::coef_b_type::coef_b_type(void)
```

AST · строки 68–76

```
70 Записывает в (*this)[0] значение static_cast< Value >( -3 ) / static_cast< Value >( 73 )
71 Записывает в (*this)[1] значение static_cast< Value >( 17 ) / static_cast< Value >( 59 )
72 Записывает в (*this)[2] значение static_cast< Value >( 1 ) - static_cast< Value >( 2 ) * ( (*this)[0] + (*this)[1] )
73 Записывает в (*this)[3] значение (*this)[1]
74 Записывает в (*this)[4] значение (*this)[0]
75 Записывает в (*this)[5] значение static_cast< Value >( 0 )
```

<a id="sym-1707811"></a>

## boost::numeric::odeint::symplectic_rkn_sb3a_mclachlan::symplectic_rkn_sb3a_mclachlan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/symplectic_rkn_sb3a_mclachlan.hpp, строка 119 · function

```
boost::numeric::odeint::symplectic_rkn_sb3a_mclachlan::symplectic_rkn_sb3a_mclachlan(const algebra_type & algebra=algebra_type ())
```

AST · строки 119–124

```
120 Инициализирует — : stepper_base_type( detail::symplectic_rkn_sb3a_mclachlan::coef_a_type< value_type >() , detail::symplectic_rkn_sb3a_mclachlan::coef_b_type< value_type >() , algebra )
124 Пустое тело функции.
```

<a id="sym-1707812"></a>

## boost::numeric::odeint::velocity_verlet::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 82 · function

```
order_type boost::numeric::odeint::velocity_verlet::order(void) const
```

AST · строки 82–85

```
84 Возвращает order_value
```

<a id="sym-1707813"></a>

## boost::numeric::odeint::velocity_verlet::velocity_verlet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 88 · function

```
boost::numeric::odeint::velocity_verlet::velocity_verlet(const algebra_type & algebra=algebra_type ())
```

AST · строки 88–90

```
89 Инициализирует — : algebra_stepper_base_type( algebra ) , m_first_call( true ) , m_a1() , m_a2() , m_current_a1( true )
90 Пустое тело функции.
```

<a id="sym-1707814"></a>

## boost::numeric::odeint::velocity_verlet::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 94 · function

```
void boost::numeric::odeint::velocity_verlet::do_step(System system,StateInOut & x,time_type t,time_type dt)
```

Передаёт управление do_step_v1 с аргументами  system , x , t , dt . Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает do_step_v1( system , x , t , dt )
```

<a id="sym-1707815"></a>

## boost::numeric::odeint::velocity_verlet::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 101 · function

```
void boost::numeric::odeint::velocity_verlet::do_step(System system,const StateInOut & x,time_type t,time_type dt)
```

Передаёт управление do_step_v1 с аргументами  system , x , t , dt . Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает do_step_v1( system , x , t , dt )
```

<a id="sym-1707816"></a>

## boost::numeric::odeint::velocity_verlet::do_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 109 · function

```
void boost::numeric::odeint::velocity_verlet::do_step(System system,CoorIn const & qin,VelocityIn const & pin,AccelerationIn const & ain,CoorOut & qout,VelocityOut & pout,AccelerationOut & aout,time_type t,time_type dt)
```

AST с фрагментами · строки 109–126

```
112 Объявляет — const value_type one = static_cast< value_type >( 1.0 );
113 Объявляет — const value_type one_half = static_cast< value_type >( 0.5 );
115 Вызывает algebra_stepper_base_type::m_algebra.for_each4( qout , qin , pin , ain , typename operations_type::template scale_sum3< value_type , time_type , time_square_type >( one , one * dt , one_half * dt * dt ) )
119 Объявляет — typename odeint::unwrap_reference< System >::type & sys = system;
121 Вызывает sys( qout , pin , aout , t + dt )
123 Вызывает algebra_stepper_base_type::m_algebra.for_each4( pout , pin , ain , aout , typename operations_type::template scale_sum3< value_type , time_type , time_type >( one , one_half * dt , one_half * dt ) )
```

<a id="sym-1707817"></a>

## boost::numeric::odeint::velocity_verlet::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 130 · function

```
void boost::numeric::odeint::velocity_verlet::adjust_size(const StateIn & x)
```

AST · строки 130–134

```
132 Если ( resize_impl( x ) )
133   Записывает в m_first_call значение true
```

<a id="sym-1707818"></a>

## boost::numeric::odeint::velocity_verlet::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 136 · function

```
void boost::numeric::odeint::velocity_verlet::reset(void)
```

Выполняет присваивание m_first_call из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в m_first_call значение true
```

<a id="sym-1707819"></a>

## boost::numeric::odeint::velocity_verlet::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 149 · function

```
void boost::numeric::odeint::velocity_verlet::initialize(const AccelerationIn & ain)
```

AST · строки 149–155

```
152 Вызывает m_resizer.adjust_size(ain, [this](auto&& arg) { return this->resize_impl<AccelerationIn>(std::forward<decltype(arg)>(arg)); })
153 Вызывает boost::numeric::odeint::copy( ain , get_current_acc() )
154 Записывает в m_first_call значение false
```

<a id="sym-1707820"></a>

## boost::numeric::odeint::velocity_verlet::initialize::__anond778a2a60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 152 · function

```
boost::numeric::odeint::velocity_verlet::initialize::__anond778a2a60102(auto&& arg)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — [this]
152 Возвращает this->resize_impl<AccelerationIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707821"></a>

## boost::numeric::odeint::velocity_verlet::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 159 · function

```
void boost::numeric::odeint::velocity_verlet::initialize(System system,const CoorIn & qin,const VelocityIn & pin,time_type t)
```

AST · строки 159–163

```
161 Вызывает m_resizer.adjust_size(qin, [this](auto&& arg) { return this->resize_impl<CoorIn>(std::forward<decltype(arg)>(arg)); })
162 Вызывает initialize_acc( system , qin , pin , t )
```

<a id="sym-1707822"></a>

## boost::numeric::odeint::velocity_verlet::initialize::__anond778a2a60202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 161 · function

```
boost::numeric::odeint::velocity_verlet::initialize::__anond778a2a60202(auto&& arg)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [this]
161 Возвращает this->resize_impl<CoorIn>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707823"></a>

## boost::numeric::odeint::velocity_verlet::is_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 165 · function

```
bool boost::numeric::odeint::velocity_verlet::is_initialized(void) const
```

Возвращает результат применения оператора ! к m_first_call.

AST · строки 165–168

```
167 Возвращает ! m_first_call
```

<a id="sym-1707824"></a>

## boost::numeric::odeint::velocity_verlet::initialize_acc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 174 · function

```
void boost::numeric::odeint::velocity_verlet::initialize_acc(System system,const CoorIn & qin,const VelocityIn & pin,time_type t)
```

AST · строки 174–179

```
176 Объявляет — typename odeint::unwrap_reference< System >::type & sys = system;
177 Вызывает sys( qin , pin , get_current_acc() , t )
178 Записывает в m_first_call значение false
```

<a id="sym-1707825"></a>

## boost::numeric::odeint::velocity_verlet::do_step_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 182 · function

```
void boost::numeric::odeint::velocity_verlet::do_step_v1(System system,StateInOut & x,time_type t,time_type dt)
```

AST · строки 182–203

```
184 Операция — typedef typename odeint::unwrap_reference< StateInOut >::type state_in_type;
185 Операция — typedef typename odeint::unwrap_reference< typename state_in_type::first_type >::type coor_in_type;
186 Операция — typedef typename odeint::unwrap_reference< typename state_in_type::second_type >::type momentum_in_type;
188 Операция — typedef typename boost::remove_reference< coor_in_type >::type xyz_type;
189 Объявляет — state_in_type & statein = x;
190 Объявляет — coor_in_type & qinout = statein.first;
191 Объявляет — momentum_in_type & pinout = statein.second;
194 Если ( m_resizer.adjust_size(qinout, [this](auto&& arg) { return this->resize_impl<xyz_type>(std::forward<decltype(arg)>(arg)); }) || m_first_call )
197   Вызывает initialize_acc( system , qinout , pinout , t )
201 Вызывает do_step( system , qinout , pinout , get_current_acc() , qinout , pinout , get_old_acc() , t , dt )
202 Вызывает toggle_current_acc()
```

<a id="sym-1707826"></a>

## boost::numeric::odeint::velocity_verlet::do_step_v1::__anond778a2a60302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 194 · function

```
boost::numeric::odeint::velocity_verlet::do_step_v1::__anond778a2a60302(auto&& arg)
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — [this]
194 Возвращает this->resize_impl<xyz_type>(std::forward<decltype(arg)>(arg))
```

<a id="sym-1707827"></a>

## boost::numeric::odeint::velocity_verlet::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 206 · function

```
bool boost::numeric::odeint::velocity_verlet::resize_impl(const StateIn & x)
```

AST с фрагментами · строки 206–212

```
208 Объявляет — bool resized = false;
209 Обновляет resized операцией |= с adjust_size_by_resizeability( m_a1 , x , typename is_resizeable< acceleration_type >::type() )
210 Обновляет resized операцией |= с adjust_size_by_resizeability( m_a2 , x , typename is_resizeable< acceleration_type >::type() )
211 Возвращает resized
```

<a id="sym-1707828"></a>

## boost::numeric::odeint::velocity_verlet::get_current_acc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 214 · function

```
acceleration_type & boost::numeric::odeint::velocity_verlet::get_current_acc(void)
```

Выбирает возвращаемое выражение по условию m_current_a1. При истинном условии вычисляется m_a1.m_v, при ложном — m_a2.m_v.

Границы Ctags · строки 214–217

```
216 Возвращает m_current_a1 ? m_a1.m_v : m_a2.m_v
```

<a id="sym-1707829"></a>

## boost::numeric::odeint::velocity_verlet::get_current_acc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 219 · function

```
const acceleration_type & boost::numeric::odeint::velocity_verlet::get_current_acc(void) const
```

Выбирает возвращаемое выражение по условию m_current_a1. При истинном условии вычисляется m_a1.m_v, при ложном — m_a2.m_v.

Границы Ctags · строки 219–222

```
221 Возвращает m_current_a1 ? m_a1.m_v : m_a2.m_v
```

<a id="sym-1707830"></a>

## boost::numeric::odeint::velocity_verlet::get_old_acc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 224 · function

```
acceleration_type & boost::numeric::odeint::velocity_verlet::get_old_acc(void)
```

Выбирает возвращаемое выражение по условию m_current_a1. При истинном условии вычисляется m_a2.m_v, при ложном — m_a1.m_v.

Границы Ctags · строки 224–227

```
226 Возвращает m_current_a1 ? m_a2.m_v : m_a1.m_v
```

<a id="sym-1707831"></a>

## boost::numeric::odeint::velocity_verlet::get_old_acc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 229 · function

```
const acceleration_type & boost::numeric::odeint::velocity_verlet::get_old_acc(void) const
```

Выбирает возвращаемое выражение по условию m_current_a1. При истинном условии вычисляется m_a2.m_v, при ложном — m_a1.m_v.

Границы Ctags · строки 229–232

```
231 Возвращает m_current_a1 ? m_a2.m_v : m_a1.m_v
```

<a id="sym-1707832"></a>

## boost::numeric::odeint::velocity_verlet::toggle_current_acc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/stepper/velocity_verlet.hpp, строка 234 · function

```
void boost::numeric::odeint::velocity_verlet::toggle_current_acc(void)
```

AST · строки 234–237

```
236 Записывает в m_current_a1 значение ! m_current_a1
```

<a id="sym-1707833"></a>

## boost::numeric::odeint::detail::do_copying

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/copy.hpp, строка 36 · function

```
void boost::numeric::odeint::detail::do_copying(const Container1 & from,Container2 & to,std::integral_constant<bool,true>)
```

AST · строки 36–39

```
38 Вызывает boost::range::copy( from , boost::begin( to ) )
```

<a id="sym-1707834"></a>

## boost::numeric::odeint::detail::do_copying

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/copy.hpp, строка 42 · function

```
void boost::numeric::odeint::detail::do_copying(const Container1 & from,Container2 & to,std::integral_constant<bool,false>)
```

Выполняет присваивание to из from. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в to значение from
```

<a id="sym-1707835"></a>

## boost::numeric::odeint::copy_impl_sfinae::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/copy.hpp, строка 58 · function

```
void boost::numeric::odeint::copy_impl_sfinae::copy(const Container1 & from,Container2 & to)
```

AST · строки 58–62

```
60 Операция — typedef typename boost::numeric::odeint::detail::is_range< Container1 >::type is_range_type;
61 Вызывает detail::do_copying( from , to , is_range_type() )
```

<a id="sym-1707836"></a>

## boost::numeric::odeint::copy_impl::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/copy.hpp, строка 69 · function

```
void boost::numeric::odeint::copy_impl::copy(const Container1 & from,Container2 & to)
```

AST · строки 69–72

```
71 Вызывает copy_impl_sfinae< Container1 , Container2 >::copy( from , to )
```

<a id="sym-1707837"></a>

## boost::numeric::odeint::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/copy.hpp, строка 77 · function

```
void boost::numeric::odeint::copy(const Container1 & from,Container2 & to)
```

AST · строки 77–80

```
79 Вызывает copy_impl< Container1 , Container2 >::copy( from , to )
```

<a id="sym-1707838"></a>

## boost::numeric::odeint::detail::BOOST_NUMERIC_ODEINT_HAS_NAMED_TRAIT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/detail/is_range.hpp, строка 39 · prototype

```
boost::numeric::odeint::detail::BOOST_NUMERIC_ODEINT_HAS_NAMED_TRAIT(has_iterator,iterator)
```

[Одноимённые определения макроса](macros.md#macro-116)

<a id="sym-1707839"></a>

## boost::numeric::odeint::detail::BOOST_NUMERIC_ODEINT_HAS_NAMED_TRAIT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/detail/is_range.hpp, строка 40 · prototype

```
boost::numeric::odeint::detail::BOOST_NUMERIC_ODEINT_HAS_NAMED_TRAIT(has_const_iterator,const_iterator)
```

[Одноимённые определения макроса](macros.md#macro-116)

<a id="sym-1707840"></a>

## boost::numeric::odeint::detail::less_with_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/detail/less_with_sign.hpp, строка 33 · function

```
bool boost::numeric::odeint::detail::less_with_sign(T t1,T t2,T dt)
```

AST · строки 33–41

```
35 Если ( get_unit_value(dt) > 0 )
37   Возвращает t2-t1 > std::numeric_limits<T>::epsilon()
38 Иначе
40   Возвращает t1-t2 > std::numeric_limits<T>::epsilon()
```

<a id="sym-1707841"></a>

## boost::numeric::odeint::detail::less_eq_with_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/detail/less_with_sign.hpp, строка 47 · function

```
bool boost::numeric::odeint::detail::less_eq_with_sign(T t1,T t2,T dt)
```

AST · строки 47–53

```
49 Если ( get_unit_value(dt) > 0 )
50   Возвращает t1-t2 <= std::numeric_limits<T>::epsilon()
51 Иначе
52   Возвращает t2-t1 <= std::numeric_limits<T>::epsilon()
```

<a id="sym-1707842"></a>

## boost::numeric::odeint::detail::min_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/detail/less_with_sign.hpp, строка 56 · function

```
T boost::numeric::odeint::detail::min_abs(T t1,T t2)
```

AST с фрагментами · строки 56–64

```
58 Вызывает BOOST_USING_STD_MIN()
59 Вызывает BOOST_USING_STD_MAX()
60 Если ( get_unit_value(t1)>0 )
61   Возвращает min BOOST_PREVENT_MACRO_SUBSTITUTION ( t1 , t2 )
62 Иначе
63   Возвращает max BOOST_PREVENT_MACRO_SUBSTITUTION ( t1 , t2 )
```

<a id="sym-1707843"></a>

## boost::numeric::odeint::detail::max_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/detail/less_with_sign.hpp, строка 67 · function

```
T boost::numeric::odeint::detail::max_abs(T t1,T t2)
```

AST с фрагментами · строки 67–75

```
69 Вызывает BOOST_USING_STD_MIN()
70 Вызывает BOOST_USING_STD_MAX()
71 Если ( get_unit_value(t1)>0 )
72   Возвращает max BOOST_PREVENT_MACRO_SUBSTITUTION ( t1 , t2 )
73 Иначе
74   Возвращает min BOOST_PREVENT_MACRO_SUBSTITUTION ( t1 , t2 )
```

<a id="sym-1707844"></a>

## boost::numeric::odeint::same_size_impl_sfinae::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/multi_array_adaption.hpp, строка 91 · function

```
bool boost::numeric::odeint::same_size_impl_sfinae::same_size(T1 const & x1,T2 const & x2)
```

AST · строки 91–99

```
93 Цикл — for( size_t i=0 ; i<T1::dimensionality ; ++i )
95   Если ( x1.shape()[i] != x2.shape()[i] )
95     Возвращает false
96   Если ( x1.index_bases()[i] != x2.index_bases()[i] )
96     Возвращает false
98 Возвращает true
```

<a id="sym-1707845"></a>

## boost::numeric::odeint::resize_impl_sfinae::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/multi_array_adaption.hpp, строка 113 · function

```
void boost::numeric::odeint::resize_impl_sfinae::resize(T1 & x1,const T2 & x2)
```

AST · строки 113–121

```
115 Объявляет — std::array< int , T1::dimensionality > extents;
116 Цикл — for( size_t i=0 ; i<T1::dimensionality ; ++i )
116   Записывает в extents[i] значение x2.shape()[i]
117 Вызывает x1.resize( extents )
118 Объявляет — std::array< int , T1::dimensionality > origins;
119 Цикл — for( size_t i=0 ; i<T1::dimensionality ; ++i )
119   Записывает в origins[i] значение x2.index_bases()[i]
120 Вызывает x1.reindex( origins )
```

<a id="sym-1707846"></a>

## boost::numeric::odeint::odeint_error::odeint_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/odeint_error.hpp, строка 35 · function

```
boost::numeric::odeint::odeint_error::odeint_error(const std::string & s)
```

AST · строки 35–37

```
36 Инициализирует — : std::runtime_error(s)
37 Пустое тело функции.
```

<a id="sym-1707847"></a>

## boost::numeric::odeint::no_progress_error::no_progress_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/odeint_error.hpp, строка 50 · function

```
boost::numeric::odeint::no_progress_error::no_progress_error(const std::string & s)
```

AST · строки 50–52

```
51 Инициализирует — : odeint_error(s)
52 Пустое тело функции.
```

<a id="sym-1707848"></a>

## boost::numeric::odeint::step_adjustment_error::step_adjustment_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/odeint_error.hpp, строка 66 · function

```
boost::numeric::odeint::step_adjustment_error::step_adjustment_error(const std::string & s)
```

AST · строки 66–68

```
67 Инициализирует — : odeint_error(s)
68 Пустое тело функции.
```

<a id="sym-1707849"></a>

## boost::numeric::odeint::resize_impl_sfinae::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/resize.hpp, строка 43 · function

```
void boost::numeric::odeint::resize_impl_sfinae::resize(StateOut & x1,const StateIn & x2)
```

AST · строки 43–46

```
45 Вызывает x1.resize( boost::size( x2 ) )
```

<a id="sym-1707850"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/resize.hpp, строка 54 · function

```
void boost::numeric::odeint::resize_impl::resize(StateOut & x1,const StateIn & x2)
```

AST · строки 54–57

```
56 Вызывает resize_impl_sfinae< StateOut , StateIn >::resize( x1 , x2 )
```

<a id="sym-1707851"></a>

## boost::numeric::odeint::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/resize.hpp, строка 63 · function

```
void boost::numeric::odeint::resize(StateOut & x1,const StateIn & x2)
```

AST · строки 63–66

```
65 Вызывает resize_impl< StateOut , StateIn >::resize( x1 , x2 )
```

<a id="sym-1707852"></a>

## boost::numeric::odeint::detail::resizer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/resize.hpp, строка 76 · function

```
void boost::numeric::odeint::detail::resizer::operator ()(StateOut & x1,const StateIn & x2) const
```

AST с фрагментами · строки 76–79

```
78 Фрагмент с неоднозначным синтаксисом — resize_op( x1 , x2 , typename is_resizeable< StateOut >::type() )
78 Операция — ;
```

<a id="sym-1707853"></a>

## boost::numeric::odeint::detail::resizer::resize_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/resize.hpp, строка 82 · function

```
void boost::numeric::odeint::detail::resizer::resize_op(StateOut & x1,const StateIn & x2,std::true_type) const
```

Передаёт управление resize с аргументами  x1 , x2 . Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает resize( x1 , x2 )
```

<a id="sym-1707854"></a>

## boost::numeric::odeint::detail::resizer::resize_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/resize.hpp, строка 88 · function

```
void boost::numeric::odeint::detail::resizer::resize_op(StateOut &,const StateIn &,std::false_type) const
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-1707855"></a>

## boost::numeric::odeint::resize_impl_sfinae::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/resize.hpp, строка 103 · function

```
void boost::numeric::odeint::resize_impl_sfinae::resize(FusionSeq & x1,const FusionSeq & x2)
```

AST · строки 103–108

```
105 Операция — typedef boost::fusion::vector< FusionSeq& , const FusionSeq& > Sequences;
106 Объявляет — Sequences sequences( x1 , x2 );
107 Вызывает boost::fusion::for_each( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( detail::resizer() ) )
```

<a id="sym-1707856"></a>

## boost::numeric::odeint::adjust_size_by_resizeability

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/resizer.hpp, строка 32 · function

```
bool boost::numeric::odeint::adjust_size_by_resizeability(ResizeWrappedState & x,const State & y,std::true_type)
```

AST · строки 32–41

```
34 Если ( !same_size( x.m_v , y ) )
36   Вызывает resize( x.m_v , y )
37   Возвращает true
39 Иначе
40   Возвращает false
```

<a id="sym-1707857"></a>

## boost::numeric::odeint::adjust_size_by_resizeability

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/resizer.hpp, строка 44 · function

```
bool boost::numeric::odeint::adjust_size_by_resizeability(ResizeWrappedState &,const State &,std::false_type)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–47

```
46 Возвращает false
```

<a id="sym-1707858"></a>

## boost::numeric::odeint::always_resizer::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/resizer.hpp, строка 52 · function

```
bool boost::numeric::odeint::always_resizer::adjust_size(const State & x,ResizeFunction f)
```

Возвращает результат f с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает f( x )
```

<a id="sym-1707859"></a>

## boost::numeric::odeint::initially_resizer::initially_resizer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/resizer.hpp, строка 64 · function

```
boost::numeric::odeint::initially_resizer::initially_resizer()
```

AST · строки 64–65

```
64 Инициализирует — : m_initialized( false )
65 Пустое тело функции.
```

<a id="sym-1707860"></a>

## boost::numeric::odeint::initially_resizer::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/resizer.hpp, строка 68 · function

```
bool boost::numeric::odeint::initially_resizer::adjust_size(const State & x,ResizeFunction f)
```

AST · строки 68–76

```
70 Если ( !m_initialized )
72   Записывает в m_initialized значение true
73   Возвращает f( x )
74 Иначе
75   Возвращает false
```

<a id="sym-1707861"></a>

## boost::numeric::odeint::never_resizer::adjust_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/resizer.hpp, строка 83 · function

```
bool boost::numeric::odeint::never_resizer::adjust_size(const State &,ResizeFunction)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–86

```
85 Возвращает false
```

<a id="sym-1707862"></a>

## boost::numeric::odeint::same_instance_impl::same_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/same_instance.hpp, строка 28 · function

```
bool boost::numeric::odeint::same_instance_impl::same_instance(const T1 &,const T2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–31

```
30 Возвращает false
```

<a id="sym-1707863"></a>

## boost::numeric::odeint::same_instance_impl::same_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/same_instance.hpp, строка 37 · function

```
bool boost::numeric::odeint::same_instance_impl::same_instance(const T & x1,const T & x2)
```

AST · строки 37–41

```
40 Возвращает (&x1 == &x2)
```

<a id="sym-1707864"></a>

## boost::numeric::odeint::same_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/same_instance.hpp, строка 46 · function

```
bool boost::numeric::odeint::same_instance(const T1 & x1,const T2 & x2)
```

AST · строки 46–49

```
48 Возвращает same_instance_impl< T1 , T2 >::same_instance( x1 , x2 )
```

<a id="sym-1707865"></a>

## boost::numeric::odeint::same_size_impl_sfinae::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/same_size.hpp, строка 43 · function

```
bool boost::numeric::odeint::same_size_impl_sfinae::same_size(const State1 & x1,const State2 & x2)
```

AST · строки 43–46

```
45 Возвращает ( boost::size( x1 ) == boost::size( x2 ) )
```

<a id="sym-1707866"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/same_size.hpp, строка 55 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const State1 & x1,const State2 & x2)
```

AST · строки 55–58

```
57 Возвращает same_size_impl_sfinae< State1 , State2 >::same_size( x1 , x2 )
```

<a id="sym-1707867"></a>

## boost::numeric::odeint::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/same_size.hpp, строка 64 · function

```
bool boost::numeric::odeint::same_size(const State1 & x1,const State2 & x2)
```

AST · строки 64–67

```
66 Возвращает same_size_impl< State1 , State2 >::same_size( x1 , x2 )
```

<a id="sym-1707868"></a>

## boost::numeric::odeint::detail::same_size_fusion::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/same_size.hpp, строка 76 · function

```
bool boost::numeric::odeint::detail::same_size_fusion::operator ()(const S1 & x1,const S2 & x2) const
```

AST с фрагментами · строки 76–79

```
78 Возвращает same_size_op( x1 , x2 , typename is_resizeable< S1 >::type() )
```

<a id="sym-1707869"></a>

## boost::numeric::odeint::detail::same_size_fusion::same_size_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/same_size.hpp, строка 82 · function

```
bool boost::numeric::odeint::detail::same_size_fusion::same_size_op(const S1 & x1,const S2 & x2,std::true_type) const
```

Возвращает результат same_size с аргументами  x1 , x2 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает same_size( x1 , x2 )
```

<a id="sym-1707870"></a>

## boost::numeric::odeint::detail::same_size_fusion::same_size_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/same_size.hpp, строка 88 · function

```
bool boost::numeric::odeint::detail::same_size_fusion::same_size_op(const S1 &,const S2 &,std::false_type) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–91

```
90 Возвращает true
```

<a id="sym-1707871"></a>

## boost::numeric::odeint::same_size_impl_sfinae::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/same_size.hpp, строка 101 · function

```
bool boost::numeric::odeint::same_size_impl_sfinae::same_size(const FusionSeq & x1,const FusionSeq & x2)
```

AST · строки 101–107

```
103 Операция — typedef boost::fusion::vector< const FusionSeq& , const FusionSeq& > Sequences;
104 Объявляет — Sequences sequences( x1 , x2 );
105 Возвращает boost::fusion::all( boost::fusion::zip_view< Sequences >( sequences ) , boost::fusion::make_fused( detail::same_size_fusion() ) )
```

<a id="sym-1707872"></a>

## boost::numeric::odeint::split_impl::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/split.hpp, строка 32 · prototype

```
void boost::numeric::odeint::split_impl::split(const Container1 & from,Container2 & to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1707873"></a>

## boost::numeric::odeint::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/split.hpp, строка 36 · function

```
void boost::numeric::odeint::split(const Container1 & from,Container2 & to)
```

AST · строки 36–39

```
38 Вызывает split_impl< Container1 , Container2 >::split( from , to )
```

<a id="sym-1707874"></a>

## boost::numeric::odeint::unsplit_impl::unsplit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/split.hpp, строка 48 · prototype

```
void boost::numeric::odeint::unsplit_impl::unsplit(const Container1 & from,Container2 & to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1707875"></a>

## boost::numeric::odeint::unsplit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/split.hpp, строка 52 · function

```
void boost::numeric::odeint::unsplit(const Container1 & from,Container2 & to)
```

AST · строки 52–55

```
54 Вызывает unsplit_impl< Container1 , Container2 >::unsplit( from , to )
```

<a id="sym-1707876"></a>

## boost::numeric::odeint::detail::split_offsets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/split_adaptor.hpp, строка 35 · function

```
std::pair<std::size_t,std::size_t> boost::numeric::odeint::detail::split_offsets(std::size_t total_length,std::size_t index,std::size_t parts)
```

AST · строки 35–48

```
37 Вызывает BOOST_NUMERIC_ODEINT_ASSERT( parts > 0 )
38 Вызывает BOOST_NUMERIC_ODEINT_ASSERT( index < parts )
39 Объявляет — const std::size_t slice = total_length / parts, partial = total_length % parts, lo = (std::min)(index, partial), hi = (std::max<std::ptrdiff_t>)(0, index - partial), begin_offset = lo * (slice + 1) + hi * slice, length = slice + (index < partial ? 1 : 0), end_offset = begin_offset + length;
47 Возвращает std::make_pair( begin_offset, end_offset )
```

<a id="sym-1707877"></a>

## boost::numeric::odeint::detail::make_split_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/split_adaptor.hpp, строка 61 · function

```
iterator_range<typename range_iterator<RandomAccessRange>::type> boost::numeric::odeint::detail::make_split_range(RandomAccessRange & rng,std::size_t index,std::size_t parts)
```

AST · строки 61–65

```
63 Объявляет — const std::pair<std::size_t, std::size_t> off = split_offsets(boost::size(rng), index, parts);
64 Возвращает make_iterator_range( boost::begin(rng) + off.first, boost::begin(rng) + off.second )
```

<a id="sym-1707878"></a>

## boost::numeric::odeint::detail::make_split_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/split_adaptor.hpp, строка 69 · function

```
iterator_range<typename range_iterator<const RandomAccessRange>::type> boost::numeric::odeint::detail::make_split_range(const RandomAccessRange & rng,std::size_t index,std::size_t parts)
```

AST · строки 69–73

```
71 Объявляет — const std::pair<std::size_t, std::size_t> off = split_offsets(boost::size(rng), index, parts);
72 Возвращает make_iterator_range( boost::begin(rng) + off.first, boost::begin(rng) + off.second )
```

<a id="sym-1707879"></a>

## boost::numeric::odeint::detail::split::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/split_adaptor.hpp, строка 78 · function

```
boost::numeric::odeint::detail::split::split(std::size_t index,std::size_t parts)
```

AST · строки 78–79

```
79 Инициализирует — : index(index), parts(parts)
79 Пустое тело функции.
```

<a id="sym-1707880"></a>

## boost::numeric::odeint::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/split_adaptor.hpp, строка 85 · function

```
iterator_range<typename range_iterator<RandomAccessRange>::type> boost::numeric::odeint::detail::operator |(RandomAccessRange & rng,const split & f)
```

Возвращает результат make_split_range с аргументами  rng, f.index, f.parts . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает make_split_range( rng, f.index, f.parts )
```

<a id="sym-1707881"></a>

## boost::numeric::odeint::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/split_adaptor.hpp, строка 92 · function

```
iterator_range<typename range_iterator<const RandomAccessRange>::type> boost::numeric::odeint::detail::operator |(const RandomAccessRange & rng,const split & f)
```

Возвращает результат make_split_range с аргументами  rng, f.index, f.parts . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает make_split_range( rng, f.index, f.parts )
```

<a id="sym-1707882"></a>

## boost::numeric::odeint::vector_space_norm_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 46 · function

```
result_type boost::numeric::odeint::vector_space_norm_inf::operator ()(const boost::numeric::ublas::vector<T,A> & x) const
```

Возвращает результат boost::numeric::ublas::norm_inf с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает boost::numeric::ublas::norm_inf( x )
```

<a id="sym-1707883"></a>

## boost::numeric::odeint::vector_space_norm_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 58 · function

```
result_type boost::numeric::odeint::vector_space_norm_inf::operator ()(const boost::numeric::ublas::matrix<T,L,A> & x) const
```

Возвращает результат boost::numeric::ublas::norm_inf с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает boost::numeric::ublas::norm_inf( x )
```

<a id="sym-1707884"></a>

## boost::numeric::ublas::scalar_abs::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 81 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::scalar_abs::apply(argument_type t)
```

AST · строки 81–84

```
82 Объявляет — using std::abs;
83 Возвращает abs (t)
```

<a id="sym-1707885"></a>

## boost::numeric::ublas::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 92 · function

```
BOOST_UBLAS_INLINE typename vector_unary_traits<E,scalar_abs<typename E::value_type>>::result_type boost::numeric::ublas::abs(const vector_expression<E> & e)
```

AST · строки 92–95

```
93 Операция — typedef typename vector_unary_traits<E, scalar_abs<typename E::value_type> >::expression_type expression_type;
94 Возвращает expression_type (e ())
```

<a id="sym-1707886"></a>

## boost::numeric::ublas::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 101 · function

```
BOOST_UBLAS_INLINE typename matrix_unary1_traits<E,scalar_abs<typename E::value_type>>::result_type boost::numeric::ublas::abs(const matrix_expression<E> & e)
```

AST · строки 101–104

```
102 Операция — typedef typename matrix_unary1_traits<E, scalar_abs<typename E::value_type> >::expression_type expression_type;
103 Возвращает expression_type (e ())
```

<a id="sym-1707887"></a>

## boost::numeric::ublas::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 112 · function

```
BOOST_UBLAS_INLINE typename vector_binary_traits<E1,E2,scalar_divides<typename E1::value_type,typename E2::value_type>>::result_type boost::numeric::ublas::operator /(const vector_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 112–117

```
114 Операция — typedef typename vector_binary_traits<E1, E2, scalar_divides<typename E1::value_type, typename E2::value_type> >::expression_type expression_type;
116 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1707888"></a>

## boost::numeric::ublas::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 125 · function

```
BOOST_UBLAS_INLINE typename matrix_binary_traits<E1,E2,scalar_divides<typename E1::value_type,typename E2::value_type>>::result_type boost::numeric::ublas::operator /(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 125–130

```
127 Операция — typedef typename matrix_binary_traits<E1, E2, scalar_divides<typename E1::value_type, typename E2::value_type> >::expression_type expression_type;
129 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1707889"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 139 · function

```
boost::numeric::ublas::operator +(const T1 & e1,const vector_expression<E2> & e2)
```

AST · строки 139–143

```
141 Операция — typedef typename vector_binary_scalar1_traits<const T1, E2, scalar_plus<T1, typename E2::value_type> >::expression_type expression_type;
142 Возвращает expression_type (e1, e2 ())
```

<a id="sym-1707890"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 152 · function

```
boost::numeric::ublas::operator +(const T1 & e1,const matrix_expression<E2> & e2)
```

AST · строки 152–156

```
154 Операция — typedef typename matrix_binary_scalar1_traits<const T1, E2, scalar_plus<T1, typename E2::value_type> >::expression_type expression_type;
155 Возвращает expression_type (e1, e2 ())
```

<a id="sym-1707891"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 206 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const boost::numeric::ublas::matrix<T,L,A> & m1,const boost::numeric::ublas::matrix<T2,L2,A2> & m2)
```

AST · строки 206–210

```
209 Возвращает ( ( m1.size1() == m2.size1() ) && ( m1.size2() == m2.size2() ) )
```

<a id="sym-1707892"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 216 · function

```
void boost::numeric::odeint::resize_impl::resize(boost::numeric::ublas::matrix<T,L,A> & m1,const boost::numeric::ublas::matrix<T2,L2,A2> & m2)
```

AST · строки 216–220

```
219 Вызывает m1.resize( m2.size1() , m2.size2() )
```

<a id="sym-1707893"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 229 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const boost::numeric::ublas::matrix<T,L,A> & m,const boost::numeric::ublas::vector<T_V,A_V> & v)
```

AST · строки 229–233

```
232 Возвращает ( ( m.size1() == v.size() ) && ( m.size2() == v.size() ) )
```

<a id="sym-1707894"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 239 · function

```
void boost::numeric::odeint::resize_impl::resize(boost::numeric::ublas::matrix<T,L,A> & m,const boost::numeric::ublas::vector<T_V,A_V> & v)
```

AST · строки 239–243

```
242 Вызывает m.resize( v.size() , v.size() )
```

<a id="sym-1707895"></a>

## boost::numeric::odeint::same_size_impl::same_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 254 · function

```
bool boost::numeric::odeint::same_size_impl::same_size(const boost::numeric::ublas::permutation_matrix<T,A> & m,const boost::numeric::ublas::vector<T_V,A_V> & v)
```

AST · строки 254–258

```
257 Возвращает ( m.size() == v.size() )
```

<a id="sym-1707896"></a>

## boost::numeric::odeint::resize_impl::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 265 · function

```
void boost::numeric::odeint::resize_impl::resize(const boost::numeric::ublas::vector<T_V,A_V> & v,boost::numeric::ublas::permutation_matrix<T,A> & m)
```

AST · строки 265–269

```
268 Вызывает m.resize( v.size() , v.size() )
```

<a id="sym-1707897"></a>

## boost::numeric::odeint::state_wrapper::state_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/ublas_wrapper.hpp, строка 286 · function

```
boost::numeric::odeint::state_wrapper::state_wrapper()
```

AST · строки 286–287

```
286 Инициализирует — : m_v( 1 )
287 Пустое тело функции.
```

<a id="sym-1707898"></a>

## boost::numeric::odeint::detail::get_unit_value_impl::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/unit_helper.hpp, строка 40 · function

```
T boost::numeric::odeint::detail::get_unit_value_impl::value(const T & t)
```

AST · строки 40–43

```
42 Возвращает t
```

<a id="sym-1707899"></a>

## boost::numeric::odeint::detail::get_unit_value_impl::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/unit_helper.hpp, строка 51 · function

```
T boost::numeric::odeint::detail::get_unit_value_impl::value(const boost::units::quantity<Unit,T> & t)
```

Возвращает результат t.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает t.value()
```

<a id="sym-1707900"></a>

## boost::numeric::odeint::detail::set_unit_value_impl::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/unit_helper.hpp, строка 66 · function

```
void boost::numeric::odeint::detail::set_unit_value_impl::set_value(T & t,const V & v)
```

Выполняет присваивание t из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в t значение v
```

<a id="sym-1707901"></a>

## boost::numeric::odeint::detail::set_unit_value_impl::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/unit_helper.hpp, строка 76 · function

```
void boost::numeric::odeint::detail::set_unit_value_impl::set_value(boost::units::quantity<Unit,T> & t,const V & v)
```

AST · строки 76–79

```
78 Записывает в t значение boost::units::quantity<Unit , T>::from_value(v)
```

<a id="sym-1707902"></a>

## boost::numeric::odeint::get_unit_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/unit_helper.hpp, строка 89 · function

```
detail::get_unit_value_impl<T>::result_type boost::numeric::odeint::get_unit_value(const T & t)
```

AST · строки 89–92

```
91 Возвращает detail::get_unit_value_impl<T>::value(t)
```

<a id="sym-1707903"></a>

## boost::numeric::odeint::set_unit_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/util/unit_helper.hpp, строка 96 · function

```
void boost::numeric::odeint::set_unit_value(T & t,const V & v)
```

AST · строки 96–99

```
98 Возвращает detail::set_unit_value_impl<T , V>::set_value(t , v)
```

<a id="sym-1707904"></a>

## boost::numeric::odeint::get_version_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/odeint/version.hpp, строка 42 · function

```
std::string boost::numeric::odeint::get_version_string(void)
```

AST · строки 42–48

```
44 Объявляет — std::ostringstream str;
45 Операция — str << "v" << version::major << "." << version::minor
46 Если ( version::patch_level != 0 )
46   Операция — str << "_" << version::patch_level
47 Возвращает str.str()
```

<a id="sym-1707905"></a>

## boost::numeric::ublas::index_manipulator::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 30 · function

```
BOOST_UBLAS_INLINE const type & boost::numeric::ublas::index_manipulator::operator () () const
```

Границы Ctags · строки 30–32

```
31 Возвращает *static_cast<const type *> (this)
```

<a id="sym-1707906"></a>

## boost::numeric::ublas::index_manipulator::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 34 · function

```
BOOST_UBLAS_INLINE type & boost::numeric::ublas::index_manipulator::operator () ()
```

Границы Ctags · строки 34–36

```
35 Возвращает *static_cast<type *> (this)
```

<a id="sym-1707907"></a>

## boost::numeric::ublas::vector_move_to_manip::vector_move_to_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 50 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_move_to_manip::vector_move_to_manip(const T & k)
```

AST · строки 50–50

```
50 Инициализирует — : i(k)
50 Пустое тело функции.
```

<a id="sym-1707908"></a>

## boost::numeric::ublas::vector_move_to_manip::manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 54 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_move_to_manip::manip(V & k) const
```

Выполняет присваивание k из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в k значение i
```

<a id="sym-1707909"></a>

## boost::numeric::ublas::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 78 · function

```
BOOST_UBLAS_INLINE vector_move_to_manip<T> boost::numeric::ublas::move_to(T i)
```

AST · строки 78–80

```
79 Возвращает vector_move_to_manip<T>(i)
```

<a id="sym-1707910"></a>

## boost::numeric::ublas::static_vector_move_to_manip::manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 94 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::static_vector_move_to_manip::manip(V & k) const
```

Выполняет присваивание k из I. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в k значение I
```

<a id="sym-1707911"></a>

## boost::numeric::ublas::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 117 · function

```
BOOST_UBLAS_INLINE static_vector_move_to_manip<I> boost::numeric::ublas::move_to()
```

AST · строки 117–119

```
118 Возвращает static_vector_move_to_manip<I>()
```

<a id="sym-1707912"></a>

## boost::numeric::ublas::vector_move_manip::vector_move_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 132 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_move_manip::vector_move_manip(const T & k)
```

AST · строки 132–132

```
132 Инициализирует — : i(k)
132 Пустое тело функции.
```

<a id="sym-1707913"></a>

## boost::numeric::ublas::vector_move_manip::manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 135 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_move_manip::manip(V & k) const
```

AST · строки 135–135

```
135 Обновляет k операцией += с i
```

<a id="sym-1707914"></a>

## boost::numeric::ublas::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 160 · function

```
BOOST_UBLAS_INLINE vector_move_manip<T> boost::numeric::ublas::move(T i)
```

AST · строки 160–162

```
161 Возвращает vector_move_manip<T>(i)
```

<a id="sym-1707915"></a>

## boost::numeric::ublas::static_vector_move_manip::manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 178 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::static_vector_move_manip::manip(V & k) const
```

AST · строки 178–182

```
181 Записывает в k значение k + I
```

<a id="sym-1707916"></a>

## boost::numeric::ublas::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 207 · function

```
static_vector_move_manip<I> boost::numeric::ublas::move()
```

AST · строки 207–209

```
208 Возвращает static_vector_move_manip<I>()
```

<a id="sym-1707917"></a>

## boost::numeric::ublas::matrix_move_to_manip::matrix_move_to_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 225 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_move_to_manip::matrix_move_to_manip(T k,T l)
```

AST · строки 225–225

```
225 Инициализирует — : i(k), j(l)
225 Пустое тело функции.
```

<a id="sym-1707918"></a>

## boost::numeric::ublas::matrix_move_to_manip::manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 229 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_move_to_manip::manip(V1 & k,V2 & l) const
```

AST · строки 229–232

```
230 Записывает в k значение i
231 Записывает в l значение j
```

<a id="sym-1707919"></a>

## boost::numeric::ublas::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 263 · function

```
BOOST_UBLAS_INLINE matrix_move_to_manip<T> boost::numeric::ublas::move_to(T i,T j)
```

AST · строки 263–265

```
264 Возвращает matrix_move_to_manip<T>(i, j)
```

<a id="sym-1707920"></a>

## boost::numeric::ublas::static_matrix_move_to_manip::manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 282 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::static_matrix_move_to_manip::manip(V & k,K & l) const
```

AST · строки 282–285

```
283 Записывает в k значение I
284 Записывает в l значение J
```

<a id="sym-1707921"></a>

## boost::numeric::ublas::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 311 · function

```
BOOST_UBLAS_INLINE static_matrix_move_to_manip<I,J> boost::numeric::ublas::move_to()
```

AST · строки 311–313

```
312 Возвращает static_matrix_move_to_manip<I, J>()
```

<a id="sym-1707922"></a>

## boost::numeric::ublas::matrix_move_manip::matrix_move_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 327 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_move_manip::matrix_move_manip(T k,T l)
```

AST · строки 327–327

```
327 Инициализирует — : i(k), j(l)
327 Пустое тело функции.
```

<a id="sym-1707923"></a>

## boost::numeric::ublas::matrix_move_manip::manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 331 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_move_manip::manip(V & k,K & l) const
```

AST · строки 331–334

```
332 Обновляет k операцией += с i
333 Обновляет l операцией += с j
```

<a id="sym-1707924"></a>

## boost::numeric::ublas::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 363 · function

```
BOOST_UBLAS_INLINE matrix_move_manip<T> boost::numeric::ublas::move(T i,T j)
```

AST · строки 363–365

```
364 Возвращает matrix_move_manip<T>(i, j)
```

<a id="sym-1707925"></a>

## boost::numeric::ublas::static_matrix_move_manip::manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 382 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::static_matrix_move_manip::manip(V & k,K & l) const
```

AST · строки 382–387

```
385 Записывает в k значение k + I
386 Записывает в l значение l + J
```

<a id="sym-1707926"></a>

## boost::numeric::ublas::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 418 · function

```
BOOST_UBLAS_INLINE static_matrix_move_manip<I,J> boost::numeric::ublas::move()
```

AST · строки 418–420

```
419 Возвращает static_matrix_move_manip<I, J>()
```

<a id="sym-1707927"></a>

## boost::numeric::ublas::begin1_manip::manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 434 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::begin1_manip::manip(V & k,K &) const
```

Выполняет присваивание k из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 434–436

```
435 Записывает в k значение 0
```

<a id="sym-1707928"></a>

## boost::numeric::ublas::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 461 · function

```
begin1_manip boost::numeric::ublas::begin1()
```

Возвращает результат begin1_manip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–463

```
462 Возвращает begin1_manip()
```

<a id="sym-1707929"></a>

## boost::numeric::ublas::begin2_manip::manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 478 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::begin2_manip::manip(V &,K & l) const
```

Выполняет присваивание l из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 478–480

```
479 Записывает в l значение 0
```

<a id="sym-1707930"></a>

## boost::numeric::ublas::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 505 · function

```
begin2_manip boost::numeric::ublas::begin2()
```

Возвращает результат begin2_manip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–507

```
506 Возвращает begin2_manip()
```

<a id="sym-1707931"></a>

## boost::numeric::ublas::next_row_manip::manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 522 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::next_row_manip::manip(V & k,K & l) const
```

AST · строки 522–525

```
523 Операция — k++
524 Записывает в l значение 0
```

<a id="sym-1707932"></a>

## boost::numeric::ublas::next_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 550 · function

```
next_row_manip boost::numeric::ublas::next_row()
```

Возвращает результат next_row_manip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–552

```
551 Возвращает next_row_manip()
```

<a id="sym-1707933"></a>

## boost::numeric::ublas::next_column_manip::manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 566 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::next_column_manip::manip(V & k,K & l) const
```

AST · строки 566–569

```
567 Записывает в k значение 0
568 Операция — l++
```

<a id="sym-1707934"></a>

## boost::numeric::ublas::next_column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 594 · function

```
next_column_manip boost::numeric::ublas::next_column()
```

Возвращает результат next_column_manip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–596

```
595 Возвращает next_column_manip()
```

<a id="sym-1707935"></a>

## boost::numeric::ublas::fill_policy::index_assign::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 623 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fill_policy::index_assign::apply(T & e,const S & i,const V & v)
```

AST · строки 623–625

```
624 Записывает в e()(i) значение v
```

<a id="sym-1707936"></a>

## boost::numeric::ublas::fill_policy::index_assign::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 628 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fill_policy::index_assign::apply(T & e,const S & i,const S & j,const V & v)
```

AST · строки 628–630

```
629 Записывает в e()(i, j) значение v
```

<a id="sym-1707937"></a>

## boost::numeric::ublas::fill_policy::index_plus_assign::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 645 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fill_policy::index_plus_assign::apply(T & e,const S & i,const V & v)
```

AST · строки 645–647

```
646 Обновляет e()(i) операцией += с v
```

<a id="sym-1707938"></a>

## boost::numeric::ublas::fill_policy::index_plus_assign::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 650 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fill_policy::index_plus_assign::apply(T & e,const S & i,const S & j,const V & v)
```

AST · строки 650–652

```
651 Обновляет e()(i, j) операцией += с v
```

<a id="sym-1707939"></a>

## boost::numeric::ublas::fill_policy::index_minus_assign::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 667 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fill_policy::index_minus_assign::apply(T & e,const S & i,const V & v)
```

AST · строки 667–669

```
668 Обновляет e()(i) операцией -= с v
```

<a id="sym-1707940"></a>

## boost::numeric::ublas::fill_policy::index_minus_assign::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 672 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fill_policy::index_minus_assign::apply(T & e,const S & i,const S & j,const V & v)
```

AST · строки 672–674

```
673 Обновляет e()(i, j) операцией -= с v
```

<a id="sym-1707941"></a>

## boost::numeric::ublas::fill_policy::sparse_push_back::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 690 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fill_policy::sparse_push_back::apply(T & e,const S & i,const V & v)
```

AST · строки 690–692

```
691 Вызывает e().push_back(i, v)
```

<a id="sym-1707942"></a>

## boost::numeric::ublas::fill_policy::sparse_push_back::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 695 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fill_policy::sparse_push_back::apply(T & e,const S & i,const S & j,const V & v)
```

AST · строки 695–697

```
696 Вызывает e().push_back(i,j, v)
```

<a id="sym-1707943"></a>

## boost::numeric::ublas::fill_policy::sparse_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 711 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fill_policy::sparse_insert::apply(T & e,const S & i,const V & v)
```

AST · строки 711–713

```
712 Вызывает e().insert_element(i, v)
```

<a id="sym-1707944"></a>

## boost::numeric::ublas::fill_policy::sparse_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 716 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fill_policy::sparse_insert::apply(T & e,const S & i,const S & j,const V & v)
```

AST · строки 716–718

```
717 Вызывает e().insert_element(i,j, v)
```

<a id="sym-1707945"></a>

## boost::numeric::ublas::traverse_policy::no_wrap::apply1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 747 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::traverse_policy::no_wrap::apply1(const S1 &,S2 &,S3 &)
```

AST · строки 747–748

```
747 Пустое тело функции.
```

<a id="sym-1707946"></a>

## boost::numeric::ublas::traverse_policy::no_wrap::apply2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 755 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::traverse_policy::no_wrap::apply2(const S1 &,const S1 &,S2 &,S3 &)
```

AST · строки 755–756

```
755 Пустое тело функции.
```

<a id="sym-1707947"></a>

## boost::numeric::ublas::traverse_policy::wrap::apply1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 770 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::traverse_policy::wrap::apply1(const S1 & s,S2 & i1,S3 & i2)
```

AST · строки 770–775

```
771 Если (i2>=s)
772   Операция — i1++
773   Записывает в i2 значение 0
```

<a id="sym-1707948"></a>

## boost::numeric::ublas::traverse_policy::wrap::apply2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 782 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::traverse_policy::wrap::apply2(const S1 & s1,const S1 & s2,S2 & i1,S3 & i2)
```

AST · строки 782–785

```
783 Если (i2>=s2)
783   Записывает в i2 значение 0
784 Иначе
784   Обновляет i1 операцией -= с s1
```

<a id="sym-1707949"></a>

## boost::numeric::ublas::traverse_policy::by_row_policy::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 806 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::traverse_policy::by_row_policy::advance(S1 &,S2 & j)
```

AST · строки 806–806

```
806 Операция — j++
```

<a id="sym-1707950"></a>

## boost::numeric::ublas::traverse_policy::by_row_policy::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 810 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::traverse_policy::by_row_policy::next(const E1 & e,const E2 & me,S1 & i,S2 & j,const S3 &,const S3 & j0,S4 & k,S5 & l)
```

AST · строки 810–825

```
811 Операция — l++
811 Операция — j++
812 Если (l>=e().size2())
813   Записывает в l значение 0
813   Операция — k++
813   Записывает в j значение j0
813   Операция — i++
818   Если (k>=e().size1())
819     Записывает в j значение j0+e().size2()
820     Вызывает Wrap::apply2(e().size1(), me().size2(), i, j)
821     Возвращает false
824 Возвращает true
```

<a id="sym-1707951"></a>

## boost::numeric::ublas::traverse_policy::by_row_policy::apply_wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 829 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::traverse_policy::by_row_policy::apply_wrap(const E & e,S1 & i,S2 & j)
```

AST · строки 829–831

```
830 Вызывает Wrap::apply1(e().size2(), i, j)
```

<a id="sym-1707952"></a>

## boost::numeric::ublas::traverse_policy::by_column_policy::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 852 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::traverse_policy::by_column_policy::advance(S1 & i,S2 &)
```

AST · строки 852–852

```
852 Операция — i++
```

<a id="sym-1707953"></a>

## boost::numeric::ublas::traverse_policy::by_column_policy::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 856 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::traverse_policy::by_column_policy::next(const E1 & e,const E2 & me,S1 & i,S2 & j,const S3 & i0,const S3 &,S4 & k,S5 & l)
```

AST · строки 856–871

```
857 Операция — k++
857 Операция — i++
858 Если (k>=e().size1())
859   Записывает в k значение 0
859   Операция — l++
859   Записывает в i значение i0
859   Операция — j++
864   Если (l>=e().size2())
865     Записывает в i значение i0+e().size1()
866     Вызывает Wrap::apply2(e().size2(), me().size1(), j, i)
867     Возвращает false
870 Возвращает true
```

<a id="sym-1707954"></a>

## boost::numeric::ublas::traverse_policy::by_column_policy::apply_wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 875 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::traverse_policy::by_column_policy::apply_wrap(const E & e,S1 & i,S2 & j)
```

AST · строки 875–877

```
876 Вызывает Wrap::apply1(e().size1(), j, i)
```

<a id="sym-1707955"></a>

## boost::numeric::ublas::traverse_policy::by_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 895 · function

```
by_row_policy<DEFAULT_WRAP_POLICY> boost::numeric::ublas::traverse_policy::by_row()
```

AST · строки 895–897

```
896 Возвращает by_row_policy<DEFAULT_WRAP_POLICY>()
```

<a id="sym-1707956"></a>

## boost::numeric::ublas::traverse_policy::by_row_wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 899 · function

```
by_row_policy<wrap> boost::numeric::ublas::traverse_policy::by_row_wrap()
```

AST · строки 899–901

```
900 Возвращает by_row_policy<wrap>()
```

<a id="sym-1707957"></a>

## boost::numeric::ublas::traverse_policy::by_row_no_wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 903 · function

```
by_row_policy<no_wrap> boost::numeric::ublas::traverse_policy::by_row_no_wrap()
```

AST · строки 903–905

```
904 Возвращает by_row_policy<no_wrap>()
```

<a id="sym-1707958"></a>

## boost::numeric::ublas::traverse_policy::by_column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 907 · function

```
by_column_policy<DEFAULT_WRAP_POLICY> boost::numeric::ublas::traverse_policy::by_column()
```

AST · строки 907–909

```
908 Возвращает by_column_policy<DEFAULT_WRAP_POLICY>()
```

<a id="sym-1707959"></a>

## boost::numeric::ublas::traverse_policy::by_column_wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 911 · function

```
by_column_policy<wrap> boost::numeric::ublas::traverse_policy::by_column_wrap()
```

AST · строки 911–913

```
912 Возвращает by_column_policy<wrap>()
```

<a id="sym-1707960"></a>

## boost::numeric::ublas::traverse_policy::by_column_no_wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 915 · function

```
by_column_policy<no_wrap> boost::numeric::ublas::traverse_policy::by_column_no_wrap()
```

AST · строки 915–917

```
916 Возвращает by_column_policy<no_wrap>()
```

<a id="sym-1707961"></a>

## boost::numeric::ublas::vector_expression_assigner::vector_expression_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 936 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_expression_assigner::vector_expression_assigner(E & e)
```

AST · строки 936–937

```
936 Инициализирует — :ve(&e), i(0)
936 Пустое тело функции.
```

<a id="sym-1707962"></a>

## boost::numeric::ublas::vector_expression_assigner::vector_expression_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 940 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_expression_assigner::vector_expression_assigner(size_type k,E & e)
```

AST · строки 940–943

```
940 Инициализирует — :ve(&e), i(k)
940 Пустое тело функции.
```

<a id="sym-1707963"></a>

## boost::numeric::ublas::vector_expression_assigner::vector_expression_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 946 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_expression_assigner::vector_expression_assigner(E & e,value_type val)
```

AST с фрагментами · строки 946–948

```
946 Инициализирует — :ve(&e), i(0)
947 Фрагмент с неоднозначным синтаксисом — operator,(val)
947 Операция — ;
```

<a id="sym-1707964"></a>

## boost::numeric::ublas::vector_expression_assigner::vector_expression_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 952 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_expression_assigner::vector_expression_assigner(E & e,const vector_expression<AE> & nve)
```

AST с фрагментами · строки 952–954

```
952 Инициализирует — :ve(&e), i(0)
953 Фрагмент с неоднозначным синтаксисом — operator,(nve)
953 Операция — ;
```

<a id="sym-1707965"></a>

## boost::numeric::ublas::vector_expression_assigner::vector_expression_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 958 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_expression_assigner::vector_expression_assigner(E & e,const index_manipulator<T> & ta)
```

AST с фрагментами · строки 958–960

```
958 Инициализирует — :ve(&e), i(0)
959 Фрагмент с неоднозначным синтаксисом — operator,(ta)
959 Операция — ;
```

<a id="sym-1707966"></a>

## boost::numeric::ublas::vector_expression_assigner::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 963 · function

```
BOOST_UBLAS_INLINE vector_expression_assigner & boost::numeric::ublas::vector_expression_assigner::operator ,(const value_type & val)
```

Границы Ctags · строки 963–966

```
964 Вызывает apply(val)
965 Возвращает *this
```

<a id="sym-1707967"></a>

## boost::numeric::ublas::vector_expression_assigner::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 970 · function

```
BOOST_UBLAS_INLINE vector_expression_assigner & boost::numeric::ublas::vector_expression_assigner::operator ,(const vector_expression<AE> & nve)
```

Границы Ctags · строки 970–974

```
971 Цикл — for (typename AE::size_type k = 0; k!= nve().size(); k++)
972   Операция — operator,(nve()(k))
973 Возвращает *this
```

<a id="sym-1707968"></a>

## boost::numeric::ublas::vector_expression_assigner::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 978 · function

```
BOOST_UBLAS_INLINE vector_expression_assigner & boost::numeric::ublas::vector_expression_assigner::operator ,(const index_manipulator<T> & ta)
```

Границы Ctags · строки 978–981

```
979 Вызывает ta().manip(i)
980 Возвращает *this
```

<a id="sym-1707969"></a>

## boost::numeric::ublas::vector_expression_assigner::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 985 · function

```
BOOST_UBLAS_INLINE vector_expression_assigner<E,T> boost::numeric::ublas::vector_expression_assigner::operator ,(fill_policy_wrapper<T>) const
```

AST · строки 985–987

```
986 Возвращает vector_expression_assigner<E, T>(i, *ve)
```

<a id="sym-1707970"></a>

## boost::numeric::ublas::vector_expression_assigner::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 991 · function

```
BOOST_UBLAS_INLINE vector_expression_assigner & boost::numeric::ublas::vector_expression_assigner::apply(const typename E::expression_type::value_type & val)
```

Границы Ctags · строки 991–994

```
992 Вызывает Fill_Policy::apply(*ve, i++, val)
993 Возвращает *this
```

<a id="sym-1707971"></a>

## boost::numeric::ublas::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1054 · function

```
BOOST_UBLAS_INLINE vector_expression_assigner<vector_expression<E>> boost::numeric::ublas::operator <<=(vector_expression<E> & v,const typename E::value_type & val)
```

AST · строки 1054–1056

```
1055 Возвращает vector_expression_assigner<vector_expression<E> >(v,val)
```

<a id="sym-1707972"></a>

## boost::numeric::ublas::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1067 · function

```
BOOST_UBLAS_INLINE vector_expression_assigner<vector_expression<E1>> boost::numeric::ublas::operator <<=(vector_expression<E1> & v,const vector_expression<E2> & ve)
```

AST · строки 1067–1069

```
1068 Возвращает vector_expression_assigner<vector_expression<E1> >(v,ve)
```

<a id="sym-1707973"></a>

## boost::numeric::ublas::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1080 · function

```
BOOST_UBLAS_INLINE vector_expression_assigner<vector_expression<E>> boost::numeric::ublas::operator <<=(vector_expression<E> & v,const index_manipulator<T> & nv)
```

AST · строки 1080–1082

```
1081 Возвращает vector_expression_assigner<vector_expression<E> >(v,nv)
```

<a id="sym-1707974"></a>

## boost::numeric::ublas::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1093 · function

```
BOOST_UBLAS_INLINE vector_expression_assigner<vector_expression<E>,T> boost::numeric::ublas::operator <<=(vector_expression<E> & v,fill_policy_wrapper<T>)
```

AST · строки 1093–1095

```
1094 Возвращает vector_expression_assigner<vector_expression<E>, T>(v)
```

<a id="sym-1707975"></a>

## boost::numeric::ublas::matrix_expression_assigner::matrix_expression_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1111 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_expression_assigner::matrix_expression_assigner(E & e)
```

AST · строки 1111–1112

```
1111 Инициализирует — : me(&e), i(0), j(0)
1111 Пустое тело функции.
```

<a id="sym-1707976"></a>

## boost::numeric::ublas::matrix_expression_assigner::matrix_expression_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1115 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_expression_assigner::matrix_expression_assigner(E & e,size_type k,size_type l)
```

AST · строки 1115–1116

```
1115 Инициализирует — : me(&e), i(k), j(l)
1115 Пустое тело функции.
```

<a id="sym-1707977"></a>

## boost::numeric::ublas::matrix_expression_assigner::matrix_expression_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1119 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_expression_assigner::matrix_expression_assigner(E & e,typename E::expression_type::value_type val)
```

AST с фрагментами · строки 1119–1121

```
1119 Инициализирует — : me(&e), i(0), j(0)
1120 Фрагмент с неоднозначным синтаксисом — operator,(val)
1120 Операция — ;
```

<a id="sym-1707978"></a>

## boost::numeric::ublas::matrix_expression_assigner::matrix_expression_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1125 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_expression_assigner::matrix_expression_assigner(E & e,const vector_expression<AE> & nve)
```

AST с фрагментами · строки 1125–1127

```
1125 Инициализирует — :me(&e), i(0), j(0)
1126 Фрагмент с неоднозначным синтаксисом — operator,(nve)
1126 Операция — ;
```

<a id="sym-1707979"></a>

## boost::numeric::ublas::matrix_expression_assigner::matrix_expression_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1131 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_expression_assigner::matrix_expression_assigner(E & e,const matrix_expression<AE> & nme)
```

AST с фрагментами · строки 1131–1133

```
1131 Инициализирует — :me(&e), i(0), j(0)
1132 Фрагмент с неоднозначным синтаксисом — operator,(nme)
1132 Операция — ;
```

<a id="sym-1707980"></a>

## boost::numeric::ublas::matrix_expression_assigner::matrix_expression_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1137 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_expression_assigner::matrix_expression_assigner(E & e,const index_manipulator<T> & ta)
```

AST с фрагментами · строки 1137–1139

```
1137 Инициализирует — :me(&e), i(0), j(0)
1138 Фрагмент с неоднозначным синтаксисом — operator,(ta)
1138 Операция — ;
```

<a id="sym-1707981"></a>

## boost::numeric::ublas::matrix_expression_assigner::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1142 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner & boost::numeric::ublas::matrix_expression_assigner::operator ,(const typename E::expression_type::value_type & val)
```

Границы Ctags · строки 1142–1145

```
1143 Вызывает Traverse_Policy::apply_wrap(*me, i ,j)
1144 Возвращает apply(val)
```

<a id="sym-1707982"></a>

## boost::numeric::ublas::matrix_expression_assigner::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1149 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner & boost::numeric::ublas::matrix_expression_assigner::operator ,(const vector_expression<AE> & nve)
```

Границы Ctags с фрагментами · строки 1149–1154

```
1150 Цикл — for (typename AE::size_type k = 0; k!= nve().size(); k++)
1151   Фрагмент с неоднозначным синтаксисом — operator,(nve()(k))
1151   Операция — ;
1153 Возвращает *this
```

<a id="sym-1707983"></a>

## boost::numeric::ublas::matrix_expression_assigner::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1158 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner & boost::numeric::ublas::matrix_expression_assigner::operator ,(const matrix_expression<AE> & nme)
```

Возвращает результат apply с аргументами nme. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1158–1160

```
1159 Возвращает apply(nme)
```

<a id="sym-1707984"></a>

## boost::numeric::ublas::matrix_expression_assigner::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1164 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner & boost::numeric::ublas::matrix_expression_assigner::operator ,(const index_manipulator<T> & ta)
```

Границы Ctags · строки 1164–1167

```
1165 Вызывает ta().manip(i, j)
1166 Возвращает *this
```

<a id="sym-1707985"></a>

## boost::numeric::ublas::matrix_expression_assigner::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1171 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner<E,T,Traverse_Policy> boost::numeric::ublas::matrix_expression_assigner::operator ,(fill_policy_wrapper<T>) const
```

AST · строки 1171–1173

```
1172 Возвращает matrix_expression_assigner<E, T, Traverse_Policy>(*me, i, j)
```

<a id="sym-1707986"></a>

## boost::numeric::ublas::matrix_expression_assigner::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1178 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner<E,Fill_Policy,T> boost::numeric::ublas::matrix_expression_assigner::operator ,(traverse_policy_wrapper<T>)
```

AST · строки 1178–1181

```
1179 Вызывает Traverse_Policy::apply_wrap(*me, i ,j)
1180 Возвращает matrix_expression_assigner<E, Fill_Policy, T>(*me, i, j)
```

<a id="sym-1707987"></a>

## boost::numeric::ublas::matrix_expression_assigner::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1185 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner & boost::numeric::ublas::matrix_expression_assigner::apply(const typename E::expression_type::value_type & val)
```

Границы Ctags · строки 1185–1189

```
1186 Вызывает Fill_Policy::apply(*me, i, j, val)
1187 Вызывает Traverse_Policy::advance(i,j)
1188 Возвращает *this
```

<a id="sym-1707988"></a>

## boost::numeric::ublas::matrix_expression_assigner::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1193 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner & boost::numeric::ublas::matrix_expression_assigner::apply(const matrix_expression<AE> & nme)
```

Границы Ctags · строки 1193–1201

```
1194 Объявляет — size_type bi = i;
1195 Объявляет — size_type bj = j;
1196 Объявляет — typename AE::size_type k=0, l=0;
1197 Вызывает Fill_Policy::apply(*me, i, j, nme()(k, l))
1198 Цикл с условием — while (Traverse_Policy::next(nme, *me, i, j, bi, bj, k, l))
1199   Вызывает Fill_Policy::apply(*me, i, j, nme()(k, l))
1200 Возвращает *this
```

<a id="sym-1707989"></a>

## boost::numeric::ublas::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1217 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner<matrix_expression<E>> boost::numeric::ublas::operator <<=(matrix_expression<E> & me,const typename E::value_type & val)
```

AST · строки 1217–1219

```
1218 Возвращает matrix_expression_assigner<matrix_expression<E> >(me,val)
```

<a id="sym-1707990"></a>

## boost::numeric::ublas::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1230 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner<matrix_expression<E>,T> boost::numeric::ublas::operator <<=(matrix_expression<E> & me,fill_policy_wrapper<T>)
```

AST · строки 1230–1232

```
1231 Возвращает matrix_expression_assigner<matrix_expression<E>, T>(me)
```

<a id="sym-1707991"></a>

## boost::numeric::ublas::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1243 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner<matrix_expression<E>> boost::numeric::ublas::operator <<=(matrix_expression<E> & me,const index_manipulator<T> & ta)
```

AST · строки 1243–1245

```
1244 Возвращает matrix_expression_assigner<matrix_expression<E> >(me,ta)
```

<a id="sym-1707992"></a>

## boost::numeric::ublas::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1256 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner<matrix_expression<E>,fill_policy::index_assign,T> boost::numeric::ublas::operator <<=(matrix_expression<E> & me,traverse_policy_wrapper<T>)
```

AST · строки 1256–1258

```
1257 Возвращает matrix_expression_assigner<matrix_expression<E>, fill_policy::index_assign, T>(me)
```

<a id="sym-1707993"></a>

## boost::numeric::ublas::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1269 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner<matrix_expression<E1>> boost::numeric::ublas::operator <<=(matrix_expression<E1> & me,const vector_expression<E2> & ve)
```

AST · строки 1269–1271

```
1270 Возвращает matrix_expression_assigner<matrix_expression<E1> >(me,ve)
```

<a id="sym-1707994"></a>

## boost::numeric::ublas::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/assignment.hpp, строка 1282 · function

```
BOOST_UBLAS_INLINE matrix_expression_assigner<matrix_expression<E1>> boost::numeric::ublas::operator <<=(matrix_expression<E1> & me1,const matrix_expression<E2> & me2)
```

AST · строки 1282–1284

```
1283 Возвращает matrix_expression_assigner<matrix_expression<E1> >(me1,me2)
```

<a id="sym-1707995"></a>

## boost::numeric::ublas::hidden::banded_indexing::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 44 · function

```
BOOST_UBLAS_INLINE T boost::numeric::ublas::hidden::banded_indexing::size(T,T size2)
```

AST · строки 44–46

```
45 Возвращает size2
```

<a id="sym-1707996"></a>

## boost::numeric::ublas::hidden::banded_indexing::get_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 54 · function

```
BOOST_UBLAS_INLINE T boost::numeric::ublas::hidden::banded_indexing::get_index(T,T size2,T lower,T upper,T i,T j)
```

AST · строки 54–56

```
55 Возвращает column_major::element (upper + i - j, lower + 1 + upper, j, size2)
```

<a id="sym-1707997"></a>

## boost::numeric::ublas::hidden::banded_indexing::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 67 · function

```
BOOST_UBLAS_INLINE T boost::numeric::ublas::hidden::banded_indexing::size(T size1,T)
```

AST · строки 67–69

```
68 Возвращает size1
```

<a id="sym-1707998"></a>

## boost::numeric::ublas::hidden::banded_indexing::get_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 77 · function

```
BOOST_UBLAS_INLINE T boost::numeric::ublas::hidden::banded_indexing::get_index(T size1,T,T lower,T upper,T i,T j)
```

AST · строки 77–79

```
78 Возвращает row_major::element (i, size1, lower + j - i, lower + 1 + upper)
```

<a id="sym-1707999"></a>

## boost::numeric::ublas::banded_matrix::banded_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 128 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::banded_matrix()
```

AST · строки 128–131

```
128 Инициализирует — : matrix_container<self_type> (), size1_ (0), size2_ (0), lower_ (0), upper_ (0), data_ (0)
131 Пустое тело функции.
```

<a id="sym-1708000"></a>

## boost::numeric::ublas::banded_matrix::banded_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 133 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::banded_matrix(size_type size1,size_type size2,size_type lower=0,size_type upper=0)
```

AST · строки 133–143

```
133 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), lower_ (lower), upper_ (upper), #if defined(BOOST_UBLAS_OWN_BANDED) || (BOOST_UBLAS_LEGACY_BANDED) data_ ((std::max) (size1, size2) * (lower + 1 + upper)) #else data_ ( hidden::banded_indexing<orientation_category>::size(size1, size2) * (lower + 1 + upper))
142 Пустое тело функции.
```

