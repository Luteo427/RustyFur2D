# Записи 1694001–1695000

[По модулям](README.md) · [Предыдущий том](symbols-1694.md) · [Следующий том](symbols-1696.md)

<a id="sym-1694001"></a>

## boost::rv::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/core.hpp, строка 88 · prototype

```
void boost::rv::operator =(rv const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694002"></a>

## boost::move_detail::move_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/core.hpp, строка 197 · function

```
boost::move_detail::move_return(T & x)
```

AST · строки 197–200

```
199 Возвращает x
```

<a id="sym-1694003"></a>

## boost::move_detail::move_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/core.hpp, строка 207 · function

```
boost::move_detail::move_return(T & x)
```

AST с фрагментами · строки 207–210

```
209 Возвращает *BOOST_MOVE_TO_RV_CAST(::boost::rv<T>*, ::boost::move_detail::addressof(x))
```

<a id="sym-1694004"></a>

## boost::move_detail::move_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/core.hpp, строка 217 · function

```
boost::move_detail::move_return(::boost::rv<T> & x)
```

AST · строки 217–220

```
219 Возвращает x
```

<a id="sym-1694005"></a>

## boost::move_detail::unrv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/core.hpp, строка 223 · function

```
BOOST_MOVE_FORCEINLINE T & boost::move_detail::unrv(::boost::rv<T> & rv)
```

Возвращает результат BOOST_MOVE_TO_LV_CAST с аргументами T&, rv. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags с фрагментами · строки 223–224

```
224 Возвращает BOOST_MOVE_TO_LV_CAST(T&, rv)
```

<a id="sym-1694006"></a>

## boost::move_detail::move_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/core.hpp, строка 459 · function

```
BOOST_MOVE_FORCEINLINE typename::boost::move_detail::enable_if_c<::boost::move_detail::is_lvalue_reference<Ret>::value,T &>::type boost::move_detail::move_return(T & x)
```

AST · строки 459–462

```
461 Возвращает x
```

<a id="sym-1694007"></a>

## boost::move_detail::move_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/core.hpp, строка 468 · function

```
BOOST_MOVE_FORCEINLINE typename::boost::move_detail::enable_if_c<!::boost::move_detail::is_lvalue_reference<Ret>::value,Ret &&>::type boost::move_detail::move_return(T && t)
```

AST · строки 468–471

```
470 Возвращает static_cast< Ret&& >(t)
```

<a id="sym-1694008"></a>

## boost::move_upd::bool_conversion::for_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/default_delete.hpp, строка 87 · prototype

```
int boost::move_upd::bool_conversion::for_arg()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694009"></a>

## boost::move_upd::call_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/default_delete.hpp, строка 103 · function

```
void boost::move_upd::call_delete(T * p,is_array_del<true>)
```

AST · строки 103–106

```
105 Операция — delete [] p
```

<a id="sym-1694010"></a>

## boost::move_upd::call_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/default_delete.hpp, строка 109 · function

```
void boost::move_upd::call_delete(T * p,is_array_del<false>)
```

AST · строки 109–112

```
111 Операция — delete p
```

<a id="sym-1694011"></a>

## boost::movelib::default_delete::default_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/default_delete.hpp, строка 158 · prototype

```
BOOST_CONSTEXPR boost::movelib::default_delete::default_delete()
```

Комментарий исходника

```
! Default constructor.
!
```

<a id="sym-1694012"></a>

## boost::movelib::default_delete::default_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/default_delete.hpp, строка 172 · prototype

```
boost::movelib::default_delete::default_delete(const default_delete &)
```

Комментарий исходника

```
! Trivial copy constructor
!
```

<a id="sym-1694013"></a>

## boost::movelib::default_delete::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/default_delete.hpp, строка 175 · prototype

```
default_delete & boost::movelib::default_delete::operator =(const default_delete &)
```

Комментарий исходника

```
! Trivial assignment
!
```

<a id="sym-1694014"></a>

## boost::movelib::default_delete::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/default_delete.hpp, строка 201 · function

```
boost::movelib::default_delete::BOOST_MOVE_DOC1ST(default_delete &,typename bmupd::enable_def_del<U BOOST_MOVE_I T BOOST_MOVE_I default_delete &>::type)
```

Границы Ctags · строки 201–209

```
207 Вызывает BOOST_MOVE_STATIC_ASSERT(( !bmupd::missing_virtual_destructor<default_delete, U>::value ))
208 Возвращает *this
```

<a id="sym-1694015"></a>

## boost::movelib::default_delete::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/default_delete.hpp, строка 220 · function

```
boost::movelib::default_delete::BOOST_MOVE_DOC1ST(void,typename bmupd::enable_defdel_call<U BOOST_MOVE_I T BOOST_MOVE_I void>::type)
```

Границы Ctags · строки 220–230

```
224 Вызывает BOOST_MOVE_STATIC_ASSERT(sizeof(U) > 0)
227 Вызывает BOOST_MOVE_STATIC_ASSERT(( !bmupd::missing_virtual_destructor<default_delete, U>::value ))
228 Объявляет — element_type * const p = static_cast<element_type*>(ptr);
229 Вызывает move_upd::call_delete(p, move_upd::is_array_del<bmupmu::is_array<T>::value>())
```

<a id="sym-1694016"></a>

## boost::movelib::default_delete::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/default_delete.hpp, строка 234 · function

```
void boost::movelib::default_delete::operator ()(BOOST_MOVE_DOC0PTR (bmupd::nullptr_type)) const
```

AST · строки 234–235

```
235 Вызывает BOOST_MOVE_STATIC_ASSERT(sizeof(element_type) > 0)
```

<a id="sym-1694017"></a>

## boost::move_detail::addressof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/addressof.hpp, строка 39 · function

```
BOOST_MOVE_FORCEINLINE T * boost::move_detail::addressof(T & v)
```

Возвращает результат __builtin_addressof с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает __builtin_addressof(v)
```

<a id="sym-1694018"></a>

## boost::movelib::destruct_n::destruct_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/destruct_n.hpp, строка 34 · function

```
boost::movelib::destruct_n::destruct_n(RandItUninit raw)
```

AST · строки 34–36

```
35 Инициализирует — : m_ptr(raw), m_size()
36 Пустое тело функции.
```

<a id="sym-1694019"></a>

## boost::movelib::destruct_n::incr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/destruct_n.hpp, строка 38 · function

```
void boost::movelib::destruct_n::incr()
```

AST · строки 38–41

```
40 Операция — ++m_size
```

<a id="sym-1694020"></a>

## boost::movelib::destruct_n::incr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/destruct_n.hpp, строка 43 · function

```
void boost::movelib::destruct_n::incr(std::size_t n)
```

AST · строки 43–46

```
45 Обновляет m_size операцией += с n
```

<a id="sym-1694021"></a>

## boost::movelib::destruct_n::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/destruct_n.hpp, строка 48 · function

```
void boost::movelib::destruct_n::release()
```

Выполняет присваивание m_size из 0u. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в m_size значение 0u
```

<a id="sym-1694022"></a>

## boost::movelib::destruct_n::~destruct_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/destruct_n.hpp, строка 53 · function

```
boost::movelib::destruct_n::~destruct_n()
```

AST · строки 53–58

```
55 Цикл с условием — while(m_size--)
56   Вызывает m_ptr[m_size].~T()
```

<a id="sym-1694023"></a>

## boost::move_detail::force_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/force_ptr.hpp, строка 28 · function

```
BOOST_MOVE_FORCEINLINE T boost::move_detail::force_ptr(const volatile void * p)
```

AST · строки 28–31

```
30 Возвращает static_cast<T>(const_cast<void*>(p))
```

<a id="sym-1694024"></a>

## boost::move_detail::mref::mref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/fwd_macros.hpp, строка 47 · function

```
boost::move_detail::mref::mref(T & t)
```

AST · строки 47–47

```
47 Инициализирует — : t_(t)
47 Пустое тело функции.
```

<a id="sym-1694025"></a>

## boost::move_detail::mref::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/fwd_macros.hpp, строка 49 · function

```
T & boost::move_detail::mref::get()
```

Границы Ctags · строки 49–49

```
49 Возвращает t_
```

<a id="sym-1694026"></a>

## boost::move_detail::mref::mref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/fwd_macros.hpp, строка 55 · function

```
boost::move_detail::mref::mref(T && t)
```

AST · строки 55–55

```
55 Инициализирует — : t_(t)
55 Пустое тело функции.
```

<a id="sym-1694027"></a>

## boost::move_detail::mref::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/fwd_macros.hpp, строка 57 · function

```
T && boost::move_detail::mref::get()
```

Границы Ctags · строки 57–57

```
57 Возвращает ::boost::move(t_)
```

<a id="sym-1694028"></a>

## boost::movelib::detail::iterator_to_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/iterator_to_raw_pointer.hpp, строка 30 · function

```
T * boost::movelib::detail::iterator_to_pointer(T * i)
```

AST · строки 30–31

```
31 Возвращает i
```

<a id="sym-1694029"></a>

## boost::movelib::detail::iterator_to_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/iterator_to_raw_pointer.hpp, строка 35 · function

```
boost::movelib::iterator_traits<Iterator>::pointer boost::movelib::detail::iterator_to_pointer(const Iterator & i)
```

AST с фрагментами · строки 35–36

```
36 Возвращает i.operator->()
```

<a id="sym-1694030"></a>

## boost::movelib::iterator_to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/iterator_to_raw_pointer.hpp, строка 50 · function

```
boost::movelib::detail::iterator_to_element_ptr<Iterator>::type boost::movelib::iterator_to_raw_pointer(const Iterator & i)
```

AST · строки 50–54

```
52 Возвращает ::boost::movelib::to_raw_pointer ( ::boost::movelib::detail::iterator_to_pointer(i) )
```

<a id="sym-1694031"></a>

## boost::move_detail::launder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/launder.hpp, строка 29 · function

```
BOOST_MOVE_FORCEINLINE T * boost::move_detail::launder(T * p)
```

Возвращает результат __builtin_launder с аргументами  p . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает __builtin_launder( p )
```

<a id="sym-1694032"></a>

## boost::move_detail::launder_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/launder.hpp, строка 45 · function

```
BOOST_MOVE_FORCEINLINE T boost::move_detail::launder_cast(const volatile void * p)
```

AST · строки 45–48

```
47 Возвращает (launder)((T)p)
```

<a id="sym-1694033"></a>

## boost::move_detail::bool_::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/meta_utils.hpp, строка 59 · function

```
boost::move_detail::bool_::operator bool() const
```

Границы Ctags · строки 59–59

```
59 Возвращает C_
```

<a id="sym-1694034"></a>

## boost::move_detail::bool_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/meta_utils.hpp, строка 60 · function

```
bool boost::move_detail::bool_::operator ()() const
```

AST · строки 60–60

```
60 Возвращает C_
```

<a id="sym-1694035"></a>

## boost::move_detail::identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/meta_utils.hpp, строка 211 · function

```
BOOST_MOVE_FORCEINLINE reference boost::move_detail::identity::operator ()(reference t) const
```

AST · строки 211–212

```
212 Возвращает t
```

<a id="sym-1694036"></a>

## boost::move_detail::is_class_or_union::is_class_or_union_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/meta_utils.hpp, строка 223 · prototype

```
char boost::move_detail::is_class_or_union::is_class_or_union_tester(void (U::*)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1694037"></a>

## boost::move_detail::is_class_or_union::is_class_or_union_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/meta_utils.hpp, строка 225 · prototype

```
twochar boost::move_detail::is_class_or_union::is_class_or_union_tester(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694038"></a>

## boost::move_detail::has_pointer_type::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/meta_utils.hpp, строка 241 · prototype

```
two boost::move_detail::has_pointer_type::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694039"></a>

## boost::move_detail::has_pointer_type::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/meta_utils.hpp, строка 242 · prototype

```
char boost::move_detail::has_pointer_type::test(typename U::pointer * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694040"></a>

## boost::move_detail::is_convertible::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/meta_utils.hpp, строка 267 · prototype

```
false_t boost::move_detail::is_convertible::dispatch(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694041"></a>

## boost::move_detail::is_convertible::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/meta_utils.hpp, строка 268 · prototype

```
true_t boost::move_detail::is_convertible::dispatch(U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694042"></a>

## boost::move_detail::is_convertible::trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/meta_utils.hpp, строка 269 · prototype

```
t_reference boost::move_detail::is_convertible::trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694043"></a>

## boost::move_detail::integral_constant::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/meta_utils_core.hpp, строка 99 · function

```
boost::move_detail::integral_constant::operator T() const
```

Границы Ctags · строки 99–99

```
99 Возвращает value
```

<a id="sym-1694044"></a>

## boost::move_detail::integral_constant::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/meta_utils_core.hpp, строка 100 · function

```
T boost::move_detail::integral_constant::operator ()() const
```

AST · строки 100–100

```
100 Возвращает value
```

<a id="sym-1694045"></a>

## QueryPerformanceCounter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 78 · prototype

```
BOOST_MOVE_WINAPI_IMPORT_EXCEPT_WM int BOOST_MOVE_WINAPI_CC QueryPerformanceCounter(::_LARGE_INTEGER * lpPerformanceCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694046"></a>

## QueryPerformanceFrequency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 81 · prototype

```
BOOST_MOVE_WINAPI_IMPORT_EXCEPT_WM int BOOST_MOVE_WINAPI_CC QueryPerformanceFrequency(::_LARGE_INTEGER * lpFrequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694047"></a>

## boost::move_detail::QueryPerformanceCounter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 89 · function

```
BOOST_FORCEINLINE int boost::move_detail::QueryPerformanceCounter(long long * lpPerformanceCount)
```

AST · строки 89–92

```
91 Возвращает ::QueryPerformanceCounter(reinterpret_cast< ::_LARGE_INTEGER* >(lpPerformanceCount))
```

<a id="sym-1694048"></a>

## boost::move_detail::QueryPerformanceFrequency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 94 · function

```
BOOST_FORCEINLINE int boost::move_detail::QueryPerformanceFrequency(long long * lpFrequency)
```

AST · строки 94–97

```
96 Возвращает ::QueryPerformanceFrequency(reinterpret_cast< ::_LARGE_INTEGER* >(lpFrequency))
```

<a id="sym-1694049"></a>

## boost::move_detail::QPFHolder::get_nsec_per_tic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 103 · function

```
double boost::move_detail::QPFHolder::get_nsec_per_tic()
```

AST · строки 103–110

```
105 Объявляет — long long freq;
108 Операция — (void)boost::move_detail::QueryPerformanceFrequency(&freq)
109 Возвращает double(1000000000.0L / double(freq))
```

<a id="sym-1694050"></a>

## boost::move_detail::nsec_clock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 118 · function

```
boost::uint64_t boost::move_detail::nsec_clock()
```

Границы Ctags · строки 118–127

```
120 Объявляет — double nanosecs_per_tic = QPFHolder<0>::nanosecs_per_tic;
122 Объявляет — long long pcount;
125 Операция — (void)boost::move_detail::QueryPerformanceCounter( &pcount )
126 Возвращает static_cast<boost::uint64_t>(nanosecs_per_tic * double(pcount))
```

<a id="sym-1694051"></a>

## nsec_clock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 135 · function

```
boost::uint64_t nsec_clock()
```

Границы Ctags · строки 135–143

```
137 Объявляет — boost::uint64_t count = ::mach_absolute_time();
139 Объявляет — mach_timebase_info_data_t info;
140 Вызывает mach_timebase_info(&info)
141 Возвращает static_cast<boost::uint64_t> ( static_cast<double>(count)*(static_cast<double>(info.numer) / info.denom) )
```

<a id="sym-1694052"></a>

## nsec_clock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 161 · function

```
boost::uint64_t nsec_clock()
```

Границы Ctags · строки 161–169

```
163 Объявляет — struct timespec count;
164 Вызывает ::clock_gettime(BOOST_MOVE_DETAIL_CLOCK_MONOTONIC, &count)
165 Объявляет — boost::uint64_t r = static_cast<boost::uint64_t>(count.tv_sec);
166 Обновляет r операцией *= с 1000000000U
167 Обновляет r операцией += с static_cast<boost::uint64_t>(count.tv_nsec)
168 Возвращает r
```

<a id="sym-1694053"></a>

## boost::move_detail::cpu_times::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 183 · function

```
void boost::move_detail::cpu_times::clear()
```

AST · строки 183–183

```
183 Записывает в wall значение user = system = 0
```

<a id="sym-1694054"></a>

## boost::move_detail::cpu_times::cpu_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 185 · function

```
boost::move_detail::cpu_times::cpu_times()
```

Передаёт управление this->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–186

```
186 Вызывает this->clear()
```

<a id="sym-1694055"></a>

## boost::move_detail::get_cpu_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 190 · function

```
void boost::move_detail::get_cpu_times(boost::move_detail::cpu_times & current)
```

AST · строки 190–193

```
192 Записывает в current.wall значение nsec_clock()
```

<a id="sym-1694056"></a>

## boost::move_detail::cpu_timer::cpu_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 201 · function

```
boost::move_detail::cpu_timer::cpu_timer()
```

Передаёт управление start без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 201–201

```
201 Вызывает start()
```

<a id="sym-1694057"></a>

## boost::move_detail::cpu_timer::is_stopped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 204 · function

```
bool boost::move_detail::cpu_timer::is_stopped() const
```

AST · строки 204–204

```
204 Возвращает m_is_stopped
```

<a id="sym-1694058"></a>

## boost::move_detail::cpu_timer::elapsed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 205 · prototype

```
cpu_times boost::move_detail::cpu_timer::elapsed() const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694064)

<a id="sym-1694059"></a>

## boost::move_detail::cpu_timer::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 208 · prototype

```
void boost::move_detail::cpu_timer::start()
```

[Разбор связанной реализации](symbols-1695.md#sym-1694062)

Комментарий исходника

```
actions
```

<a id="sym-1694060"></a>

## boost::move_detail::cpu_timer::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 209 · prototype

```
void boost::move_detail::cpu_timer::stop()
```

[Разбор связанной реализации](symbols-1695.md#sym-1694063)

<a id="sym-1694061"></a>

## boost::move_detail::cpu_timer::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 210 · prototype

```
void boost::move_detail::cpu_timer::resume()
```

[Разбор связанной реализации](symbols-1695.md#sym-1694065)

<a id="sym-1694062"></a>

## boost::move_detail::cpu_timer::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 220 · function

```
void boost::move_detail::cpu_timer::start()
```

AST · строки 220–224

```
222 Записывает в m_is_stopped значение false
223 Вызывает get_cpu_times(m_times)
```

<a id="sym-1694063"></a>

## boost::move_detail::cpu_timer::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 226 · function

```
void boost::move_detail::cpu_timer::stop()
```

AST · строки 226–237

```
228 Если (is_stopped())
229   Завершает вызов без значения
230 Записывает в m_is_stopped значение true
232 Объявляет — cpu_times current;
233 Вызывает get_cpu_times(current)
234 Записывает в m_times.wall значение (current.wall - m_times.wall)
235 Записывает в m_times.user значение (current.user - m_times.user)
236 Записывает в m_times.system значение (current.system - m_times.system)
```

<a id="sym-1694064"></a>

## boost::move_detail::cpu_timer::elapsed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 239 · function

```
cpu_times boost::move_detail::cpu_timer::elapsed() const
```

AST · строки 239–249

```
241 Если (is_stopped())
242   Возвращает m_times
243 Объявляет — cpu_times current;
244 Вызывает get_cpu_times(current)
245 Обновляет current.wall операцией -= с m_times.wall
246 Обновляет current.user операцией -= с m_times.user
247 Обновляет current.system операцией -= с m_times.system
248 Возвращает current
```

<a id="sym-1694065"></a>

## boost::move_detail::cpu_timer::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/nsec_clock.hpp, строка 251 · function

```
void boost::move_detail::cpu_timer::resume()
```

AST · строки 251–261

```
253 Если (is_stopped())
255   Объявляет — cpu_times current (m_times);
256   Вызывает start()
257   Обновляет m_times.wall операцией -= с current.wall
258   Обновляет m_times.user операцией -= с current.user
259   Обновляет m_times.system операцией -= с current.system
```

<a id="sym-1694066"></a>

## operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/placement_new.hpp, строка 26 · function

```
void * operator new(std::size_t,void * p,boost_move_new_t)
```

AST · строки 26–27

```
27 Возвращает p
```

<a id="sym-1694067"></a>

## operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/placement_new.hpp, строка 29 · function

```
void operator delete(void *,void *,boost_move_new_t)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-1694068"></a>

## boost::movelib::detail::has_internal_pointer_element::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/pointer_element.hpp, строка 133 · prototype

```
char boost::movelib::detail::has_internal_pointer_element::test(int,typename X::element_type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694069"></a>

## boost::movelib::detail::has_internal_pointer_element::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/pointer_element.hpp, строка 136 · prototype

```
int boost::movelib::detail::has_internal_pointer_element::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694070"></a>

## boost::movelib::iterator_arrow_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 32 · function

```
iterator_traits<I>::pointer boost::movelib::iterator_arrow_result(const I & i)
```

AST с фрагментами · строки 32–33

```
33 Возвращает i.operator->()
```

<a id="sym-1694071"></a>

## boost::movelib::iterator_arrow_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 36 · function

```
BOOST_MOVE_FORCEINLINE T * boost::movelib::iterator_arrow_result(T * p)
```

AST · строки 36–37

```
37 Возвращает p
```

<a id="sym-1694072"></a>

## boost::movelib::reverse_iterator::reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 52 · function

```
boost::movelib::reverse_iterator::reverse_iterator()
```

AST · строки 52–54

```
53 Инициализирует — : m_current()
54 Пустое тело функции.
```

<a id="sym-1694073"></a>

## boost::movelib::reverse_iterator::reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 56 · function

```
boost::movelib::reverse_iterator::reverse_iterator(It r)
```

AST · строки 56–58

```
57 Инициализирует — : m_current(r)
58 Пустое тело функции.
```

<a id="sym-1694074"></a>

## boost::movelib::reverse_iterator::reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 60 · function

```
boost::movelib::reverse_iterator::reverse_iterator(const reverse_iterator & r)
```

AST · строки 60–62

```
61 Инициализирует — : m_current(r.base())
62 Пустое тело функции.
```

<a id="sym-1694075"></a>

## boost::movelib::reverse_iterator::reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 66 · function

```
boost::movelib::reverse_iterator::reverse_iterator(const reverse_iterator<OtherIt> & r,typename boost::move_detail::enable_if_convertible<OtherIt,It>::type * =0)
```

AST · строки 66–70

```
69 Инициализирует — : m_current(r.base())
70 Пустое тело функции.
```

<a id="sym-1694076"></a>

## boost::movelib::reverse_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 72 · function

```
reverse_iterator & boost::movelib::reverse_iterator::operator =(const reverse_iterator & r)
```

Границы Ctags · строки 72–73

```
73 Записывает в m_current значение r.base()
73 Возвращает *this
```

<a id="sym-1694077"></a>

## boost::movelib::reverse_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 77 · function

```
boost::move_detail::enable_if_convertible<OtherIt,It,reverse_iterator &>::type boost::movelib::reverse_iterator::operator =(const reverse_iterator<OtherIt> & r)
```

AST · строки 77–78

```
78 Записывает в m_current значение r.base()
78 Возвращает *this
```

<a id="sym-1694078"></a>

## boost::movelib::reverse_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 80 · function

```
It boost::movelib::reverse_iterator::base() const
```

AST · строки 80–81

```
81 Возвращает m_current
```

<a id="sym-1694079"></a>

## boost::movelib::reverse_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 83 · function

```
reference boost::movelib::reverse_iterator::operator *() const
```

AST · строки 83–89

```
85 Объявляет — It temp(m_current);
86 Операция — --temp
87 Объявляет — reference r = *temp;
88 Возвращает r
```

<a id="sym-1694080"></a>

## boost::movelib::reverse_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 91 · function

```
pointer boost::movelib::reverse_iterator::operator ->() const
```

AST · строки 91–96

```
93 Объявляет — It temp(m_current);
94 Операция — --temp
95 Возвращает (iterator_arrow_result)(temp)
```

<a id="sym-1694081"></a>

## boost::movelib::reverse_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 98 · function

```
reference boost::movelib::reverse_iterator::operator [](difference_type off) const
```

AST · строки 98–101

```
100 Возвращает this->m_current[difference_type(-off - 1)]
```

<a id="sym-1694082"></a>

## boost::movelib::reverse_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 103 · function

```
reverse_iterator & boost::movelib::reverse_iterator::operator ++()
```

Границы Ctags · строки 103–107

```
105 Операция — --m_current
106 Возвращает *this
```

<a id="sym-1694083"></a>

## boost::movelib::reverse_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 109 · function

```
reverse_iterator boost::movelib::reverse_iterator::operator ++(int)
```

AST · строки 109–114

```
111 Объявляет — reverse_iterator temp((*this));
112 Операция — --m_current
113 Возвращает temp
```

<a id="sym-1694084"></a>

## boost::movelib::reverse_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 116 · function

```
reverse_iterator & boost::movelib::reverse_iterator::operator --()
```

Границы Ctags · строки 116–120

```
118 Операция — ++m_current
119 Возвращает *this
```

<a id="sym-1694085"></a>

## boost::movelib::reverse_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 122 · function

```
reverse_iterator boost::movelib::reverse_iterator::operator --(int)
```

AST · строки 122–127

```
124 Объявляет — reverse_iterator temp((*this));
125 Операция — ++m_current
126 Возвращает temp
```

<a id="sym-1694086"></a>

## boost::movelib::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 129 · function

```
bool boost::movelib::operator ==(const reverse_iterator & l,const reverse_iterator & r)
```

Результат определяет оператор == для левого операнда l.m_current и правого операнда r.m_current.

AST · строки 129–130

```
130 Возвращает l.m_current == r.m_current
```

<a id="sym-1694087"></a>

## boost::movelib::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 132 · function

```
bool boost::movelib::operator !=(const reverse_iterator & l,const reverse_iterator & r)
```

Результат определяет оператор != для левого операнда l.m_current и правого операнда r.m_current.

AST · строки 132–133

```
133 Возвращает l.m_current != r.m_current
```

<a id="sym-1694088"></a>

## boost::movelib::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 135 · function

```
bool boost::movelib::operator <(const reverse_iterator & l,const reverse_iterator & r)
```

Результат определяет оператор > для левого операнда l.m_current и правого операнда r.m_current.

AST · строки 135–136

```
136 Возвращает l.m_current > r.m_current
```

<a id="sym-1694089"></a>

## boost::movelib::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 138 · function

```
bool boost::movelib::operator <=(const reverse_iterator & l,const reverse_iterator & r)
```

Результат определяет оператор >= для левого операнда l.m_current и правого операнда r.m_current.

AST · строки 138–139

```
139 Возвращает l.m_current >= r.m_current
```

<a id="sym-1694090"></a>

## boost::movelib::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 141 · function

```
bool boost::movelib::operator >(const reverse_iterator & l,const reverse_iterator & r)
```

Результат определяет оператор < для левого операнда l.m_current и правого операнда r.m_current.

AST · строки 141–142

```
142 Возвращает l.m_current < r.m_current
```

<a id="sym-1694091"></a>

## boost::movelib::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 144 · function

```
bool boost::movelib::operator >=(const reverse_iterator & l,const reverse_iterator & r)
```

Результат определяет оператор <= для левого операнда l.m_current и правого операнда r.m_current.

AST · строки 144–145

```
145 Возвращает l.m_current <= r.m_current
```

<a id="sym-1694092"></a>

## boost::movelib::reverse_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 147 · function

```
reverse_iterator & boost::movelib::reverse_iterator::operator +=(difference_type off)
```

Границы Ctags · строки 147–148

```
148 Обновляет m_current операцией -= с off
148 Возвращает *this
```

<a id="sym-1694093"></a>

## boost::movelib::reverse_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 150 · function

```
reverse_iterator & boost::movelib::reverse_iterator::operator -=(difference_type off)
```

Границы Ctags · строки 150–151

```
151 Обновляет m_current операцией += с off
151 Возвращает *this
```

<a id="sym-1694094"></a>

## boost::movelib::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 153 · function

```
reverse_iterator boost::movelib::operator +(reverse_iterator l,difference_type off)
```

AST · строки 153–154

```
154 Возвращает (l += off)
```

<a id="sym-1694095"></a>

## boost::movelib::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 156 · function

```
reverse_iterator boost::movelib::operator +(difference_type off,reverse_iterator r)
```

AST · строки 156–157

```
157 Возвращает (r += off)
```

<a id="sym-1694096"></a>

## boost::movelib::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 159 · function

```
reverse_iterator boost::movelib::operator -(reverse_iterator l,difference_type off)
```

AST · строки 159–160

```
160 Возвращает (l-= off)
```

<a id="sym-1694097"></a>

## boost::movelib::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 162 · function

```
difference_type boost::movelib::operator -(const reverse_iterator & l,const reverse_iterator & r)
```

AST · строки 162–163

```
163 Возвращает r.m_current - l.m_current
```

<a id="sym-1694098"></a>

## boost::movelib::make_reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/reverse_iterator.hpp, строка 170 · function

```
reverse_iterator<Iterator> boost::movelib::make_reverse_iterator(Iterator i)
```

AST · строки 170–171

```
171 Возвращает reverse_iterator<Iterator>(i)
```

<a id="sym-1694099"></a>

## boost::movelib::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/to_raw_pointer.hpp, строка 32 · function

```
BOOST_MOVE_FORCEINLINE T * boost::movelib::to_raw_pointer(T * p)
```

AST · строки 32–33

```
33 Возвращает p
```

<a id="sym-1694100"></a>

## boost::movelib::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/to_raw_pointer.hpp, строка 37 · function

```
boost::movelib::pointer_element<Pointer>::type * boost::movelib::to_raw_pointer(const Pointer & p)
```

AST с фрагментами · строки 37–38

```
38 Возвращает ::boost::movelib::to_raw_pointer(p.operator->())
```

<a id="sym-1694101"></a>

## boost_move_tt_declval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 257 · prototype

```
T && boost_move_tt_declval()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694102"></a>

## boost_move_tt_is_assignable::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 272 · prototype

```
char boost_move_tt_is_assignable::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694103"></a>

## boost_move_tt_is_assignable::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 274 · prototype

```
twochar boost_move_tt_is_assignable::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694104"></a>

## boost_move_tt_is_constructible::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 287 · prototype

```
char boost_move_tt_is_constructible::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694105"></a>

## boost_move_tt_is_constructible::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 289 · prototype

```
twochar boost_move_tt_is_constructible::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694106"></a>

## boost::move_detail::is_reference_convertible_to_pointer::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 778 · prototype

```
char boost::move_detail::is_reference_convertible_to_pointer::test(U *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694107"></a>

## boost::move_detail::is_reference_convertible_to_pointer::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 779 · prototype

```
twochar boost::move_detail::is_reference_convertible_to_pointer::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694108"></a>

## boost::move_detail::is_reference_convertible_to_pointer::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 780 · prototype

```
T & boost::move_detail::is_reference_convertible_to_pointer::source()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694109"></a>

## boost::move_detail::empty_helper_t1::empty_helper_t1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 918 · prototype

```
boost::move_detail::empty_helper_t1::empty_helper_t1()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694110"></a>

## boost::move_detail::empty_helper_t1::empty_helper_t1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 922 · prototype

```
boost::move_detail::empty_helper_t1::empty_helper_t1(const empty_helper_t1 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694111"></a>

## boost::move_detail::empty_helper_t1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 923 · prototype

```
empty_helper_t1 & boost::move_detail::empty_helper_t1::operator =(const empty_helper_t1 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694112"></a>

## boost::move_detail::has_boost_move_no_copy_constructor_or_assign_type::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 950 · prototype

```
yes_type boost::move_detail::has_boost_move_no_copy_constructor_or_assign_type::test(typename U::boost_move_no_copy_constructor_or_assign *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694113"></a>

## boost::move_detail::has_boost_move_no_copy_constructor_or_assign_type::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 953 · prototype

```
no_type boost::move_detail::has_boost_move_no_copy_constructor_or_assign_type::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694114"></a>

## boost::move_detail::is_copy_constructible::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 978 · prototype

```
add_reference<U>::type boost::move_detail::is_copy_constructible::source()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694115"></a>

## boost::move_detail::is_copy_constructible::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 979 · prototype

```
no_type boost::move_detail::is_copy_constructible::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694116"></a>

## boost::move_detail::is_copy_constructible::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 982 · prototype

```
yes_type boost::move_detail::is_copy_constructible::test(U &,bool_<sizeof (U (source<U> ()))> * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694117"></a>

## boost::move_detail::is_copy_constructible::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 985 · prototype

```
yes_type boost::move_detail::is_copy_constructible::test(U &,decltype(U (source<U> ())) * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694118"></a>

## boost::move_detail::is_copy_assignable::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 1018 · prototype

```
add_reference<U>::type boost::move_detail::is_copy_assignable::source()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694119"></a>

## boost::move_detail::is_copy_assignable::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 1019 · prototype

```
decltype(source<U &> ()=source<const U &> (),yes_type ()) boost::move_detail::is_copy_assignable::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694120"></a>

## boost::move_detail::is_copy_assignable::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 1020 · prototype

```
no_type boost::move_detail::is_copy_assignable::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694121"></a>

## boost::move_detail::alignment_of_hack::alignment_of_hack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 1127 · prototype

```
boost::move_detail::alignment_of_hack::alignment_of_hack()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694122"></a>

## boost::move_detail::alignment_of_hack::~alignment_of_hack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 1128 · prototype

```
boost::move_detail::alignment_of_hack::~alignment_of_hack()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694123"></a>

## boost::move_detail::aligned_storage::aligned_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/type_traits.hpp, строка 1349 · prototype

```
boost::move_detail::aligned_storage::aligned_storage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694124"></a>

## boost::move_upmu::has_pointer_type::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/unique_ptr_meta_utils.hpp, строка 383 · prototype

```
two boost::move_upmu::has_pointer_type::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694125"></a>

## boost::move_upmu::has_pointer_type::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/unique_ptr_meta_utils.hpp, строка 384 · prototype

```
char boost::move_upmu::has_pointer_type::test(typename U::pointer * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694126"></a>

## boost::move_upmu::is_convertible::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/unique_ptr_meta_utils.hpp, строка 431 · prototype

```
false_t boost::move_upmu::is_convertible::dispatch(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694127"></a>

## boost::move_upmu::is_convertible::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/unique_ptr_meta_utils.hpp, строка 432 · prototype

```
true_t boost::move_upmu::is_convertible::dispatch(U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694128"></a>

## boost::move_upmu::is_convertible::trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/unique_ptr_meta_utils.hpp, строка 433 · prototype

```
t_reference boost::move_upmu::is_convertible::trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694129"></a>

## boost::movelib::ignore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/detail/workaround.hpp, строка 78 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::movelib::ignore(T1 const &)
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-1694130"></a>

## boost::move_iterator::move_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 61 · function

```
boost::move_iterator::move_iterator()
```

AST · строки 61–63

```
62 Инициализирует — : m_it()
63 Пустое тело функции.
```

<a id="sym-1694131"></a>

## boost::move_iterator::move_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 65 · function

```
boost::move_iterator::move_iterator(const It & i)
```

AST · строки 65–67

```
66 Инициализирует — : m_it(i)
67 Пустое тело функции.
```

<a id="sym-1694132"></a>

## boost::move_iterator::move_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 70 · function

```
boost::move_iterator::move_iterator(const move_iterator<U> & u)
```

AST · строки 70–72

```
71 Инициализирует — : m_it(u.m_it)
72 Пустое тело функции.
```

<a id="sym-1694133"></a>

## boost::move_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 74 · function

```
reference boost::move_iterator::operator *() const
```

AST · строки 74–81

```
76 Ветка препроцессора — #if defined(BOOST_NO_CXX11_RVALUE_REFERENCES) || defined(BOOST_MOVE_OLD_RVALUE_REF_BINDING_RULES)
77   Возвращает *m_it
78   Ветка препроцессора — #else
79     Возвращает ::boost::move(*m_it)
```

<a id="sym-1694134"></a>

## boost::move_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 83 · function

```
pointer boost::move_iterator::operator ->() const
```

AST · строки 83–84

```
84 Возвращает m_it
```

<a id="sym-1694135"></a>

## boost::move_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 86 · function

```
move_iterator & boost::move_iterator::operator ++()
```

Границы Ctags · строки 86–87

```
87 Операция — ++m_it
87 Возвращает *this
```

<a id="sym-1694136"></a>

## boost::move_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 89 · function

```
move_iterator<iterator_type> boost::move_iterator::operator ++(int)
```

AST · строки 89–90

```
90 Объявляет — move_iterator<iterator_type> tmp(*this);
90 Операция — ++(*this)
90 Возвращает tmp
```

<a id="sym-1694137"></a>

## boost::move_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 92 · function

```
move_iterator & boost::move_iterator::operator --()
```

Границы Ctags · строки 92–93

```
93 Операция — --m_it
93 Возвращает *this
```

<a id="sym-1694138"></a>

## boost::move_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 95 · function

```
move_iterator<iterator_type> boost::move_iterator::operator --(int)
```

AST · строки 95–96

```
96 Объявляет — move_iterator<iterator_type> tmp(*this);
96 Операция — --(*this)
96 Возвращает tmp
```

<a id="sym-1694139"></a>

## boost::move_iterator::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 98 · function

```
move_iterator<iterator_type> boost::move_iterator::operator +(difference_type n) const
```

AST · строки 98–99

```
99 Возвращает move_iterator<iterator_type>(m_it + n)
```

<a id="sym-1694140"></a>

## boost::move_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 101 · function

```
move_iterator & boost::move_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 101–102

```
102 Обновляет m_it операцией += с n
102 Возвращает *this
```

<a id="sym-1694141"></a>

## boost::move_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 104 · function

```
move_iterator<iterator_type> boost::move_iterator::operator -(difference_type n) const
```

AST · строки 104–105

```
105 Возвращает move_iterator<iterator_type>(m_it - n)
```

<a id="sym-1694142"></a>

## boost::move_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 107 · function

```
move_iterator & boost::move_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 107–108

```
108 Обновляет m_it операцией -= с n
108 Возвращает *this
```

<a id="sym-1694143"></a>

## boost::move_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 110 · function

```
reference boost::move_iterator::operator [](difference_type n) const
```

AST · строки 110–117

```
112 Ветка препроцессора — #if defined(BOOST_NO_CXX11_RVALUE_REFERENCES) || defined(BOOST_MOVE_OLD_RVALUE_REF_BINDING_RULES)
113   Возвращает m_it[n]
114   Ветка препроцессора — #else
115     Возвращает ::boost::move(m_it[n])
```

<a id="sym-1694144"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 119 · function

```
bool boost::operator ==(const move_iterator & x,const move_iterator & y)
```

Результат определяет оператор == для левого операнда x.m_it и правого операнда y.m_it.

AST · строки 119–120

```
120 Возвращает x.m_it == y.m_it
```

<a id="sym-1694145"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 122 · function

```
bool boost::operator !=(const move_iterator & x,const move_iterator & y)
```

Результат определяет оператор != для левого операнда x.m_it и правого операнда y.m_it.

AST · строки 122–123

```
123 Возвращает x.m_it != y.m_it
```

<a id="sym-1694146"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 125 · function

```
bool boost::operator <(const move_iterator & x,const move_iterator & y)
```

Результат определяет оператор < для левого операнда x.m_it и правого операнда y.m_it.

AST · строки 125–126

```
126 Возвращает x.m_it < y.m_it
```

<a id="sym-1694147"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 128 · function

```
bool boost::operator <=(const move_iterator & x,const move_iterator & y)
```

Результат определяет оператор <= для левого операнда x.m_it и правого операнда y.m_it.

AST · строки 128–129

```
129 Возвращает x.m_it <= y.m_it
```

<a id="sym-1694148"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 131 · function

```
bool boost::operator >(const move_iterator & x,const move_iterator & y)
```

Результат определяет оператор > для левого операнда x.m_it и правого операнда y.m_it.

AST · строки 131–132

```
132 Возвращает x.m_it > y.m_it
```

<a id="sym-1694149"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 134 · function

```
bool boost::operator >=(const move_iterator & x,const move_iterator & y)
```

Результат определяет оператор >= для левого операнда x.m_it и правого операнда y.m_it.

AST · строки 134–135

```
135 Возвращает x.m_it >= y.m_it
```

<a id="sym-1694150"></a>

## boost::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 137 · function

```
difference_type boost::operator -(const move_iterator & x,const move_iterator & y)
```

AST · строки 137–138

```
138 Возвращает x.m_it - y.m_it
```

<a id="sym-1694151"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 140 · function

```
move_iterator boost::operator +(difference_type n,const move_iterator & x)
```

Возвращает результат move_iterator с аргументами x.m_it + n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–141

```
141 Возвращает move_iterator(x.m_it + n)
```

<a id="sym-1694152"></a>

## boost::make_move_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 173 · function

```
move_iterator<It> boost::make_move_iterator(const It & it)
```

AST · строки 173–174

```
174 Возвращает move_iterator<It>(it)
```

<a id="sym-1694153"></a>

## boost::back_move_insert_iterator::back_move_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 198 · function

```
boost::back_move_insert_iterator::back_move_insert_iterator(C & x)
```

AST · строки 198–198

```
198 Инициализирует — : container_m(&x)
198 Пустое тело функции.
```

<a id="sym-1694154"></a>

## boost::back_move_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 200 · function

```
back_move_insert_iterator & boost::back_move_insert_iterator::operator =(reference x)
```

Границы Ctags · строки 200–201

```
201 Вызывает container_m->push_back(boost::move(x))
201 Возвращает *this
```

<a id="sym-1694155"></a>

## boost::back_move_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 203 · function

```
back_move_insert_iterator & boost::back_move_insert_iterator::operator =(BOOST_RV_REF (value_type)x)
```

Границы Ctags с фрагментами · строки 203–204

```
204 Объявляет — reference rx = x;
204 Возвращает this->operator=(rx)
```

<a id="sym-1694156"></a>

## boost::back_move_insert_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 206 · function

```
back_move_insert_iterator & boost::back_move_insert_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 206–206

```
206 Возвращает *this
```

<a id="sym-1694157"></a>

## boost::back_move_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 207 · function

```
back_move_insert_iterator & boost::back_move_insert_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 207–207

```
207 Возвращает *this
```

<a id="sym-1694158"></a>

## boost::back_move_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 208 · function

```
back_move_insert_iterator & boost::back_move_insert_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 208–208

```
208 Возвращает *this
```

<a id="sym-1694159"></a>

## boost::back_move_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 214 · function

```
back_move_insert_iterator<C> boost::back_move_inserter(C & x)
```

AST · строки 214–217

```
216 Возвращает back_move_insert_iterator<C>(x)
```

<a id="sym-1694160"></a>

## boost::front_move_insert_iterator::front_move_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 240 · function

```
boost::front_move_insert_iterator::front_move_insert_iterator(C & x)
```

AST · строки 240–240

```
240 Инициализирует — : container_m(&x)
240 Пустое тело функции.
```

<a id="sym-1694161"></a>

## boost::front_move_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 242 · function

```
front_move_insert_iterator & boost::front_move_insert_iterator::operator =(reference x)
```

Границы Ctags · строки 242–243

```
243 Вызывает container_m->push_front(boost::move(x))
243 Возвращает *this
```

<a id="sym-1694162"></a>

## boost::front_move_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 245 · function

```
front_move_insert_iterator & boost::front_move_insert_iterator::operator =(BOOST_RV_REF (value_type)x)
```

Границы Ctags с фрагментами · строки 245–246

```
246 Объявляет — reference rx = x;
246 Возвращает this->operator=(rx)
```

<a id="sym-1694163"></a>

## boost::front_move_insert_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 248 · function

```
front_move_insert_iterator & boost::front_move_insert_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 248–248

```
248 Возвращает *this
```

<a id="sym-1694164"></a>

## boost::front_move_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 249 · function

```
front_move_insert_iterator & boost::front_move_insert_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 249–249

```
249 Возвращает *this
```

<a id="sym-1694165"></a>

## boost::front_move_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 250 · function

```
front_move_insert_iterator & boost::front_move_insert_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 250–250

```
250 Возвращает *this
```

<a id="sym-1694166"></a>

## boost::front_move_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 256 · function

```
front_move_insert_iterator<C> boost::front_move_inserter(C & x)
```

AST · строки 256–259

```
258 Возвращает front_move_insert_iterator<C>(x)
```

<a id="sym-1694167"></a>

## boost::move_insert_iterator::move_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 280 · function

```
boost::move_insert_iterator::move_insert_iterator(C & x,typename C::iterator pos)
```

AST · строки 280–282

```
281 Инициализирует — : container_m(&x), pos_(pos)
282 Пустое тело функции.
```

<a id="sym-1694168"></a>

## boost::move_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 284 · function

```
move_insert_iterator & boost::move_insert_iterator::operator =(reference x)
```

Границы Ctags · строки 284–289

```
286 Записывает в pos_ значение container_m->insert(pos_, ::boost::move(x))
287 Операция — ++pos_
288 Возвращает *this
```

<a id="sym-1694169"></a>

## boost::move_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 291 · function

```
move_insert_iterator & boost::move_insert_iterator::operator =(BOOST_RV_REF (value_type)x)
```

Границы Ctags с фрагментами · строки 291–292

```
292 Объявляет — reference rx = x;
292 Возвращает this->operator=(rx)
```

<a id="sym-1694170"></a>

## boost::move_insert_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 294 · function

```
move_insert_iterator & boost::move_insert_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 294–294

```
294 Возвращает *this
```

<a id="sym-1694171"></a>

## boost::move_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 295 · function

```
move_insert_iterator & boost::move_insert_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 295–295

```
295 Возвращает *this
```

<a id="sym-1694172"></a>

## boost::move_insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 296 · function

```
move_insert_iterator & boost::move_insert_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 296–296

```
296 Возвращает *this
```

<a id="sym-1694173"></a>

## boost::move_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/iterator.hpp, строка 302 · function

```
move_insert_iterator<C> boost::move_inserter(C & x,typename C::iterator it)
```

AST · строки 302–305

```
304 Возвращает move_insert_iterator<C>(x, it)
```

<a id="sym-1694174"></a>

## boost::movelib::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/make_unique.hpp, строка 105 · function

```
boost::movelib::BOOST_MOVE_DOC1ST(unique_ptr<T>,typename::boost::move_upmu::unique_ptr_if<T>::t_is_not_array)
```

Границы Ctags · строки 105–108

```
108 Возвращает unique_ptr<T>(new T(::boost::forward<Args>(args)...))
```

<a id="sym-1694175"></a>

## boost::movelib::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/make_unique.hpp, строка 114 · function

```
boost::movelib::BOOST_MOVE_DOC1ST(unique_ptr<T>,typename::boost::move_upmu::unique_ptr_if<T>::t_is_not_array)
```

Границы Ctags · строки 114–117

```
117 Возвращает unique_ptr<T>(new (*boost::move_upmu::nothrow_holder<>::pnothrow)T(::boost::forward<Args>(args)...))
```

<a id="sym-1694176"></a>

## boost::movelib::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/make_unique.hpp, строка 140 · function

```
boost::movelib::BOOST_MOVE_DOC1ST(unique_ptr<T>,typename::boost::move_upmu::unique_ptr_if<T>::t_is_not_array)
```

Границы Ctags · строки 140–145

```
144 Возвращает unique_ptr<T>(new T)
```

<a id="sym-1694177"></a>

## boost::movelib::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/make_unique.hpp, строка 151 · function

```
boost::movelib::BOOST_MOVE_DOC1ST(unique_ptr<T>,typename::boost::move_upmu::unique_ptr_if<T>::t_is_not_array)
```

Границы Ctags · строки 151–156

```
155 Возвращает unique_ptr<T>(new (*boost::move_upmu::nothrow_holder<>::pnothrow)T)
```

<a id="sym-1694178"></a>

## boost::movelib::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/make_unique.hpp, строка 163 · function

```
boost::movelib::BOOST_MOVE_DOC1ST(unique_ptr<T>,typename::boost::move_upmu::unique_ptr_if<T>::t_is_array_of_unknown_bound)
```

Границы Ctags · строки 163–169

```
167 Операция — typedef typename ::boost::move_upmu::remove_extent<T>::type U;
168 Возвращает unique_ptr<T>(new U[n]())
```

<a id="sym-1694179"></a>

## boost::movelib::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/make_unique.hpp, строка 176 · function

```
boost::movelib::BOOST_MOVE_DOC1ST(unique_ptr<T>,typename::boost::move_upmu::unique_ptr_if<T>::t_is_array_of_unknown_bound)
```

Границы Ctags · строки 176–182

```
180 Операция — typedef typename ::boost::move_upmu::remove_extent<T>::type U;
181 Возвращает unique_ptr<T>(new (*boost::move_upmu::nothrow_holder<>::pnothrow)U[n]())
```

<a id="sym-1694180"></a>

## boost::movelib::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/make_unique.hpp, строка 189 · function

```
boost::movelib::BOOST_MOVE_DOC1ST(unique_ptr<T>,typename::boost::move_upmu::unique_ptr_if<T>::t_is_array_of_unknown_bound)
```

Границы Ctags · строки 189–195

```
193 Операция — typedef typename ::boost::move_upmu::remove_extent<T>::type U;
194 Возвращает unique_ptr<T>(new U[n])
```

<a id="sym-1694181"></a>

## boost::movelib::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/make_unique.hpp, строка 202 · function

```
boost::movelib::BOOST_MOVE_DOC1ST(unique_ptr<T>,typename::boost::move_upmu::unique_ptr_if<T>::t_is_array_of_unknown_bound)
```

Границы Ctags · строки 202–208

```
206 Операция — typedef typename ::boost::move_upmu::remove_extent<T>::type U;
207 Возвращает unique_ptr<T>(new (*boost::move_upmu::nothrow_holder<>::pnothrow) U[n])
```

<a id="sym-1694182"></a>

## boost::movelib::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/make_unique.hpp, строка 215 · prototype

```
boost::movelib::BOOST_MOVE_DOC1ST(unspecified,typename::boost::move_upmu::unique_ptr_if<T>::t_is_array_of_known_bound)
```

[Одноимённые определения макроса](macros.md#macro-107)

Комментарий исходника

```
! <b>Remarks</b>: This function shall not participate in overload resolution unless T is
!   an array of known bound.
```

<a id="sym-1694183"></a>

## boost::movelib::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/make_unique.hpp, строка 222 · prototype

```
boost::movelib::BOOST_MOVE_DOC1ST(unspecified,typename::boost::move_upmu::unique_ptr_if<T>::t_is_array_of_known_bound)
```

[Одноимённые определения макроса](macros.md#macro-107)

Комментарий исходника

```
! <b>Remarks</b>: This function shall not participate in overload resolution unless T is
!   an array of known bound.
```

<a id="sym-1694184"></a>

## boost::movelib::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/make_unique.hpp, строка 229 · prototype

```
boost::movelib::BOOST_MOVE_DOC1ST(unspecified,typename::boost::move_upmu::unique_ptr_if<T>::t_is_array_of_known_bound)
```

[Одноимённые определения макроса](macros.md#macro-107)

Комментарий исходника

```
! <b>Remarks</b>: This function shall not participate in overload resolution unless T is
!   an array of known bound.
```

<a id="sym-1694185"></a>

## boost::movelib::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/make_unique.hpp, строка 236 · prototype

```
boost::movelib::BOOST_MOVE_DOC1ST(unspecified,typename::boost::move_upmu::unique_ptr_if<T>::t_is_array_of_known_bound)
```

[Одноимённые определения макроса](macros.md#macro-107)

Комментарий исходника

```
! <b>Remarks</b>: This function shall not participate in overload resolution unless T is
!   an array of known bound.
```

<a id="sym-1694186"></a>

## boost::move_upd::is_noncopyable::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 60 · prototype

```
false_t boost::move_upd::is_noncopyable::dispatch(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694187"></a>

## boost::move_upd::is_noncopyable::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 61 · prototype

```
true_t boost::move_upd::is_noncopyable::dispatch(typename U::boost_move_no_copy_constructor_or_assign *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694188"></a>

## boost::move_upd::unique_ptr_data::unique_ptr_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 95 · function

```
boost::move_upd::unique_ptr_data::unique_ptr_data()
```

AST · строки 95–97

```
96 Инициализирует — : m_p(), d()
97 Пустое тело функции.
```

<a id="sym-1694189"></a>

## boost::move_upd::unique_ptr_data::unique_ptr_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 99 · function

```
boost::move_upd::unique_ptr_data::unique_ptr_data(P p)
```

AST · строки 99–101

```
100 Инициализирует — : m_p(p), d()
101 Пустое тело функции.
```

<a id="sym-1694190"></a>

## boost::move_upd::unique_ptr_data::unique_ptr_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 103 · function

```
boost::move_upd::unique_ptr_data::unique_ptr_data(P p,deleter_arg_type1 d1)
```

AST · строки 103–105

```
104 Инициализирует — : m_p(p), d(d1)
105 Пустое тело функции.
```

<a id="sym-1694191"></a>

## boost::move_upd::unique_ptr_data::unique_ptr_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 108 · function

```
boost::move_upd::unique_ptr_data::unique_ptr_data(P p,BOOST_FWD_REF (U)d1)
```

AST · строки 108–110

```
109 Инициализирует — : m_p(p), d(::boost::forward<U>(d1))
110 Пустое тело функции.
```

<a id="sym-1694192"></a>

## boost::move_upd::unique_ptr_data::deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 112 · function

```
del_ref boost::move_upd::unique_ptr_data::deleter()
```

AST · строки 112–112

```
112 Возвращает d
```

<a id="sym-1694193"></a>

## boost::move_upd::unique_ptr_data::deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 113 · function

```
del_cref boost::move_upd::unique_ptr_data::deleter() const
```

AST · строки 113–113

```
113 Возвращает d
```

<a id="sym-1694194"></a>

## boost::move_upd::unique_ptr_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 119 · prototype

```
unique_ptr_data & boost::move_upd::unique_ptr_data::operator =(const unique_ptr_data &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694195"></a>

## boost::move_upd::unique_ptr_data::unique_ptr_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 120 · prototype

```
boost::move_upd::unique_ptr_data::unique_ptr_data(const unique_ptr_data &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694196"></a>

## boost::move_upd::unique_ptr_data::unique_ptr_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 131 · function

```
boost::move_upd::unique_ptr_data::unique_ptr_data()
```

AST · строки 131–133

```
132 Инициализирует — : D(), m_p()
133 Пустое тело функции.
```

<a id="sym-1694197"></a>

## boost::move_upd::unique_ptr_data::unique_ptr_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 135 · function

```
boost::move_upd::unique_ptr_data::unique_ptr_data(P p)
```

AST · строки 135–137

```
136 Инициализирует — : D(), m_p(p)
137 Пустое тело функции.
```

<a id="sym-1694198"></a>

## boost::move_upd::unique_ptr_data::unique_ptr_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 139 · function

```
boost::move_upd::unique_ptr_data::unique_ptr_data(P p,deleter_arg_type1 d1)
```

AST · строки 139–141

```
140 Инициализирует — : D(d1), m_p(p)
141 Пустое тело функции.
```

<a id="sym-1694199"></a>

## boost::move_upd::unique_ptr_data::unique_ptr_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 144 · function

```
boost::move_upd::unique_ptr_data::unique_ptr_data(P p,BOOST_FWD_REF (U)d)
```

AST · строки 144–146

```
145 Инициализирует — : D(::boost::forward<U>(d)), m_p(p)
146 Пустое тело функции.
```

<a id="sym-1694200"></a>

## boost::move_upd::unique_ptr_data::deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 148 · function

```
del_ref boost::move_upd::unique_ptr_data::deleter()
```

Границы Ctags · строки 148–148

```
148 Возвращает static_cast<del_ref>(*this)
```

<a id="sym-1694201"></a>

## boost::move_upd::unique_ptr_data::deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 149 · function

```
del_cref boost::move_upd::unique_ptr_data::deleter() const
```

AST · строки 149–149

```
149 Возвращает static_cast<del_cref>(*this)
```

<a id="sym-1694202"></a>

## boost::move_upd::unique_ptr_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 154 · prototype

```
unique_ptr_data & boost::move_upd::unique_ptr_data::operator =(const unique_ptr_data &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694203"></a>

## boost::move_upd::unique_ptr_data::unique_ptr_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 155 · prototype

```
boost::move_upd::unique_ptr_data::unique_ptr_data(const unique_ptr_data &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694204"></a>

## boost::move_upd::get_element_type::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 168 · prototype

```
char boost::move_upd::get_element_type::test(int,typename X::element_type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694205"></a>

## boost::move_upd::get_element_type::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 169 · prototype

```
int boost::move_upd::get_element_type::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694206"></a>

## boost::move_upd::is_rvalue_convertible::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 266 · prototype

```
false_t boost::move_upd::is_rvalue_convertible::dispatch(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694207"></a>

## boost::move_upd::is_rvalue_convertible::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 267 · prototype

```
true_t boost::move_upd::is_rvalue_convertible::dispatch(U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694208"></a>

## boost::move_upd::is_rvalue_convertible::trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 268 · prototype

```
t_from boost::move_upd::is_rvalue_convertible::trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694209"></a>

## boost::movelib::unique_ptr::unique_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 357 · prototype

```
boost::movelib::unique_ptr::unique_ptr(const unique_ptr &)
```

Явное объявление · строки 357–357

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1694210"></a>

## boost::movelib::unique_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 358 · prototype

```
unique_ptr & boost::movelib::unique_ptr::operator =(const unique_ptr &)
```

Явное объявление · строки 358–358

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1694211"></a>

## boost::movelib::unique_ptr::unique_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 391 · function

```
BOOST_CONSTEXPR boost::movelib::unique_ptr::unique_ptr()
```

Границы Ctags · строки 391–398

```
396 Вызывает BOOST_MOVE_STATIC_ASSERT(!bmupmu::is_pointer<D>::value)
397 Вызывает BOOST_MOVE_STATIC_ASSERT(!bmupmu::is_reference<D>::value)
```

<a id="sym-1694212"></a>

## boost::movelib::unique_ptr::unique_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 402 · function

```
BOOST_CONSTEXPR boost::movelib::unique_ptr::unique_ptr(BOOST_MOVE_DOC0PTR (bmupd::nullptr_type))
```

Границы Ctags · строки 402–409

```
407 Вызывает BOOST_MOVE_STATIC_ASSERT(!bmupmu::is_pointer<D>::value)
408 Вызывает BOOST_MOVE_STATIC_ASSERT(!bmupmu::is_reference<D>::value)
```

<a id="sym-1694213"></a>

## boost::movelib::unique_ptr::unique_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 476 · function

```
boost::movelib::unique_ptr::unique_ptr(BOOST_MOVE_DOC0PTR (bmupd::nullptr_type),BOOST_MOVE_SEEDOC (deleter_arg_type1)d1)
```

AST · строки 476–478

```
477 Инициализирует — : m_data(pointer(), d1)
478 Пустое тело функции.
```

<a id="sym-1694214"></a>

## boost::movelib::unique_ptr::unique_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 514 · function

```
boost::movelib::unique_ptr::unique_ptr(BOOST_MOVE_DOC0PTR (bmupd::nullptr_type),BOOST_MOVE_SEEDOC (deleter_arg_type2)d2)
```

AST · строки 514–516

```
515 Инициализирует — : m_data(pointer(), ::boost::move(d2))
516 Пустое тело функции.
```

<a id="sym-1694215"></a>

## boost::movelib::unique_ptr::unique_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 528 · function

```
boost::movelib::unique_ptr::unique_ptr(BOOST_RV_REF (unique_ptr)u)
```

Границы Ctags · строки 528–530

```
530 Пустое тело функции.
```

<a id="sym-1694216"></a>

## boost::movelib::unique_ptr::~unique_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 565 · function

```
boost::movelib::unique_ptr::~unique_ptr()
```

AST · строки 565–566

```
566 Если (m_data.m_p)
566   Вызывает m_data.deleter()(m_data.m_p)
```

<a id="sym-1694217"></a>

## boost::movelib::unique_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 577 · function

```
unique_ptr & boost::movelib::unique_ptr::operator =(BOOST_RV_REF (unique_ptr)u)
```

Границы Ctags · строки 577–582

```
579 Вызывает this->reset(u.release())
580 Записывает в m_data.deleter() значение ::boost::move_if_not_lvalue_reference<D>(u.get_deleter())
581 Возвращает *this
```

<a id="sym-1694218"></a>

## boost::movelib::unique_ptr::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 597 · function

```
boost::movelib::unique_ptr::BOOST_MOVE_DOC1ST(unique_ptr &,typename bmupd::enable_up_moveconv_assign<T BOOST_MOVE_I D BOOST_MOVE_I U BOOST_MOVE_I E BOOST_MOVE_I unique_ptr &>::type)
```

Границы Ctags · строки 597–604

```
601 Вызывает this->reset(u.release())
602 Записывает в m_data.deleter() значение ::boost::move_if_not_lvalue_reference<E>(u.get_deleter())
603 Возвращает *this
```

<a id="sym-1694219"></a>

## boost::movelib::unique_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 611 · function

```
unique_ptr & boost::movelib::unique_ptr::operator =(BOOST_MOVE_DOC0PTR (bmupd::nullptr_type))
```

Границы Ctags · строки 611–612

```
612 Вызывает this->reset()
612 Возвращает *this
```

<a id="sym-1694220"></a>

## boost::movelib::unique_ptr::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 619 · function

```
boost::movelib::unique_ptr::BOOST_MOVE_DOC1ST(element_type &,typename bmupmu::add_lvalue_reference<element_type>::type)
```

Границы Ctags · строки 619–624

```
622 Вызывает BOOST_MOVE_STATIC_ASSERT((!bmupmu::is_array<T>::value))
623 Возвращает *m_data.m_p
```

<a id="sym-1694221"></a>

## boost::movelib::unique_ptr::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 631 · function

```
boost::movelib::unique_ptr::BOOST_MOVE_DOC1ST(element_type &,typename bmupmu::add_lvalue_reference<element_type>::type)
```

Границы Ctags · строки 631–637

```
634 Вызывает assert( bmupmu::extent<T>::value == 0 || i < bmupmu::extent<T>::value )
635 Вызывает assert(m_data.m_p)
636 Возвращает m_data.m_p[i]
```

<a id="sym-1694222"></a>

## boost::movelib::unique_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 646 · function

```
pointer boost::movelib::unique_ptr::operator ->() const
```

AST · строки 646–651

```
648 Вызывает BOOST_MOVE_STATIC_ASSERT((!bmupmu::is_array<T>::value))
649 Вызывает assert(m_data.m_p)
650 Возвращает m_data.m_p
```

<a id="sym-1694223"></a>

## boost::movelib::unique_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 655 · function

```
pointer boost::movelib::unique_ptr::get() const
```

Границы Ctags · строки 655–656

```
656 Возвращает m_data.m_p
```

<a id="sym-1694224"></a>

## boost::movelib::unique_ptr::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 660 · function

```
boost::movelib::unique_ptr::BOOST_MOVE_DOC1ST(D &,typename bmupmu::add_lvalue_reference<D>::type)
```

Возвращает результат m_data.deleter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 660–662

```
662 Возвращает m_data.deleter()
```

<a id="sym-1694225"></a>

## boost::movelib::unique_ptr::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 666 · function

```
boost::movelib::unique_ptr::BOOST_MOVE_DOC1ST(const D &,typename bmupmu::add_const_lvalue_reference<D>::type)
```

Возвращает результат m_data.deleter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 666–668

```
668 Возвращает m_data.deleter()
```

<a id="sym-1694226"></a>

## boost::movelib::unique_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 673 · function

```
boost::movelib::unique_ptr::operator bool() const
```

Границы Ctags · строки 673–682

```
679 Возвращает m_data.m_p ? &bmupd::bool_conversion::for_bool : bmupd::explicit_bool_arg(0)
```

<a id="sym-1694227"></a>

## boost::movelib::unique_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 687 · function

```
pointer boost::movelib::unique_ptr::release()
```

Границы Ctags · строки 687–692

```
689 Объявляет — const pointer tmp = m_data.m_p;
690 Записывает в m_data.m_p значение pointer()
691 Возвращает tmp
```

<a id="sym-1694228"></a>

## boost::movelib::unique_ptr::BOOST_MOVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 708 · function

```
boost::movelib::unique_ptr::BOOST_MOVE_DOC1ST(void,typename bmupd::enable_up_ptr<T BOOST_MOVE_I Pointer BOOST_MOVE_I pointer BOOST_MOVE_I void>::type)
```

Границы Ctags · строки 708–718

```
713 Вызывает BOOST_MOVE_STATIC_ASSERT(( !bmupd::missing_virtual_destructor <D, typename bmupd::get_element_type<Pointer>::type>::value ))
715 Объявляет — pointer tmp = m_data.m_p;
716 Записывает в m_data.m_p значение p
717 Если (tmp)
717   Вызывает m_data.deleter()(tmp)
```

<a id="sym-1694229"></a>

## boost::movelib::unique_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 729 · function

```
void boost::movelib::unique_ptr::reset()
```

Границы Ctags · строки 729–730

```
730 Вызывает this->reset(pointer())
```

<a id="sym-1694230"></a>

## boost::movelib::unique_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 734 · function

```
void boost::movelib::unique_ptr::reset(BOOST_MOVE_DOC0PTR (bmupd::nullptr_type))
```

Передаёт управление this->reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 734–735

```
735 Вызывает this->reset()
```

<a id="sym-1694231"></a>

## boost::movelib::unique_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 740 · function

```
void boost::movelib::unique_ptr::swap(unique_ptr & u)
```

AST · строки 740–744

```
742 Вызывает ::boost::adl_move_swap(m_data.m_p, u.m_data.m_p)
743 Вызывает ::boost::adl_move_swap(m_data.deleter(), u.m_data.deleter())
```

<a id="sym-1694232"></a>

## boost::movelib::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 750 · function

```
void boost::movelib::swap(unique_ptr<T,D> & x,unique_ptr<T,D> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 750–751

```
751 Вызывает x.swap(y)
```

<a id="sym-1694233"></a>

## boost::movelib::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 756 · function

```
bool boost::movelib::operator ==(const unique_ptr<T1,D1> & x,const unique_ptr<T2,D2> & y)
```

AST · строки 756–757

```
757 Возвращает x.get() == y.get()
```

<a id="sym-1694234"></a>

## boost::movelib::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 762 · function

```
bool boost::movelib::operator !=(const unique_ptr<T1,D1> & x,const unique_ptr<T2,D2> & y)
```

AST · строки 762–763

```
763 Возвращает x.get() != y.get()
```

<a id="sym-1694235"></a>

## boost::movelib::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 770 · function

```
bool boost::movelib::operator <(const unique_ptr<T1,D1> & x,const unique_ptr<T2,D2> & y)
```

AST · строки 770–771

```
771 Возвращает x.get() < y.get()
```

<a id="sym-1694236"></a>

## boost::movelib::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 776 · function

```
bool boost::movelib::operator <=(const unique_ptr<T1,D1> & x,const unique_ptr<T2,D2> & y)
```

AST · строки 776–777

```
777 Возвращает !(y < x)
```

<a id="sym-1694237"></a>

## boost::movelib::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 782 · function

```
bool boost::movelib::operator >(const unique_ptr<T1,D1> & x,const unique_ptr<T2,D2> & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 782–783

```
783 Возвращает y < x
```

<a id="sym-1694238"></a>

## boost::movelib::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 788 · function

```
bool boost::movelib::operator >=(const unique_ptr<T1,D1> & x,const unique_ptr<T2,D2> & y)
```

AST · строки 788–789

```
789 Возвращает !(x < y)
```

<a id="sym-1694239"></a>

## boost::movelib::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 794 · function

```
bool boost::movelib::operator ==(const unique_ptr<T,D> & x,BOOST_MOVE_DOC0PTR (bmupd::nullptr_type))
```

Возвращает результат применения оператора ! к x.

AST · строки 794–795

```
795 Возвращает !x
```

<a id="sym-1694240"></a>

## boost::movelib::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 800 · function

```
bool boost::movelib::operator ==(BOOST_MOVE_DOC0PTR (bmupd::nullptr_type),const unique_ptr<T,D> & x)
```

Возвращает результат применения оператора ! к x.

AST · строки 800–801

```
801 Возвращает !x
```

<a id="sym-1694241"></a>

## boost::movelib::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 806 · function

```
bool boost::movelib::operator !=(const unique_ptr<T,D> & x,BOOST_MOVE_DOC0PTR (bmupd::nullptr_type))
```

AST · строки 806–807

```
807 Возвращает !!x
```

<a id="sym-1694242"></a>

## boost::movelib::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 812 · function

```
bool boost::movelib::operator !=(BOOST_MOVE_DOC0PTR (bmupd::nullptr_type),const unique_ptr<T,D> & x)
```

AST · строки 812–813

```
813 Возвращает !!x
```

<a id="sym-1694243"></a>

## boost::movelib::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 819 · function

```
bool boost::movelib::operator <(const unique_ptr<T,D> & x,BOOST_MOVE_DOC0PTR (bmupd::nullptr_type))
```

AST с фрагментами · строки 819–820

```
820 Возвращает x.get() < typename unique_ptr<T, D>::pointer()
```

<a id="sym-1694244"></a>

## boost::movelib::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 826 · function

```
bool boost::movelib::operator <(BOOST_MOVE_DOC0PTR (bmupd::nullptr_type),const unique_ptr<T,D> & x)
```

AST с фрагментами · строки 826–827

```
827 Возвращает typename unique_ptr<T, D>::pointer() < x.get()
```

<a id="sym-1694245"></a>

## boost::movelib::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 832 · function

```
bool boost::movelib::operator >(const unique_ptr<T,D> & x,BOOST_MOVE_DOC0PTR (bmupd::nullptr_type))
```

AST с фрагментами · строки 832–833

```
833 Возвращает x.get() > typename unique_ptr<T, D>::pointer()
```

<a id="sym-1694246"></a>

## boost::movelib::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 838 · function

```
bool boost::movelib::operator >(BOOST_MOVE_DOC0PTR (bmupd::nullptr_type),const unique_ptr<T,D> & x)
```

AST с фрагментами · строки 838–839

```
839 Возвращает typename unique_ptr<T, D>::pointer() > x.get()
```

<a id="sym-1694247"></a>

## boost::movelib::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 844 · function

```
bool boost::movelib::operator <=(const unique_ptr<T,D> & x,BOOST_MOVE_DOC0PTR (bmupd::nullptr_type))
```

AST · строки 844–845

```
845 Возвращает !(bmupd::nullptr_type() < x)
```

<a id="sym-1694248"></a>

## boost::movelib::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 850 · function

```
bool boost::movelib::operator <=(BOOST_MOVE_DOC0PTR (bmupd::nullptr_type),const unique_ptr<T,D> & x)
```

AST · строки 850–851

```
851 Возвращает !(x < bmupd::nullptr_type())
```

<a id="sym-1694249"></a>

## boost::movelib::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 856 · function

```
bool boost::movelib::operator >=(const unique_ptr<T,D> & x,BOOST_MOVE_DOC0PTR (bmupd::nullptr_type))
```

AST · строки 856–857

```
857 Возвращает !(x < bmupd::nullptr_type())
```

<a id="sym-1694250"></a>

## boost::movelib::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/unique_ptr.hpp, строка 862 · function

```
bool boost::movelib::operator >=(BOOST_MOVE_DOC0PTR (bmupd::nullptr_type),const unique_ptr<T,D> & x)
```

AST · строки 862–863

```
863 Возвращает !(bmupd::nullptr_type() < x)
```

<a id="sym-1694251"></a>

## boost::move_if_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility.hpp, строка 47 · function

```
boost::move_if_noexcept(T & x)
```

AST · строки 47–50

```
49 Возвращает x
```

<a id="sym-1694252"></a>

## boost::move_if_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility.hpp, строка 56 · function

```
boost::move_if_noexcept(T & x)
```

AST · строки 56–59

```
58 Возвращает *static_cast<rv<T>* >(::boost::move_detail::addressof(x))
```

<a id="sym-1694253"></a>

## boost::move_if_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility.hpp, строка 67 · function

```
boost::move_if_noexcept(rv<T> & x)
```

AST · строки 67–70

```
69 Возвращает x
```

<a id="sym-1694254"></a>

## boost::move_if_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility.hpp, строка 78 · function

```
boost::move_if_noexcept(T & x)
```

AST · строки 78–81

```
80 Возвращает x
```

<a id="sym-1694255"></a>

## boost::move_if_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility.hpp, строка 89 · function

```
boost::move_if_noexcept(rv<T> & x)
```

AST · строки 89–92

```
91 Возвращает x
```

<a id="sym-1694256"></a>

## boost::move_if_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility.hpp, строка 124 · prototype

```
rvalue_reference_or_const_lvalue_reference boost::move_if_noexcept(input_reference)
```

Комментарий исходника

```
! This function provides a way to convert a reference into a rvalue reference
! in compilers with rvalue references. For other compilers converts T & into
! <i>::boost::rv<T> &</i> so that move emulation is activated. Reference
! would be converted to rvalue reference only if input type is nothrow move
! constructible or if it has no copy constructor. In all other cases const
! reference would be returned
```

<a id="sym-1694257"></a>

## boost::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 55 · function

```
BOOST_MOVE_FORCEINLINE typename::boost::move_detail::enable_if_and<T &,enable_move_utility_emulation<T>,has_move_emulation_disabled<T>>::type boost::move(T & x)
```

AST · строки 55–58

```
57 Возвращает x
```

<a id="sym-1694258"></a>

## boost::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 66 · function

```
BOOST_MOVE_FORCEINLINE typename::boost::move_detail::enable_if_and<rv<T> &,enable_move_utility_emulation<T>,has_move_emulation_enabled<T>>::type boost::move(T & x)
```

Границы Ctags с фрагментами · строки 66–69

```
68 Возвращает *BOOST_MOVE_TO_RV_CAST(::boost::rv<T>*, ::boost::move_detail::addressof(x) )
```

<a id="sym-1694259"></a>

## boost::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 77 · function

```
BOOST_MOVE_FORCEINLINE typename::boost::move_detail::enable_if_and<rv<T> &,enable_move_utility_emulation<T>,has_move_emulation_enabled<T>>::type boost::move(rv<T> & x)
```

AST · строки 77–80

```
79 Возвращает x
```

<a id="sym-1694260"></a>

## boost::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 94 · function

```
BOOST_MOVE_FORCEINLINE typename::boost::move_detail::enable_if_and<T &,enable_move_utility_emulation<T>,::boost::move_detail::is_rv<T>>::type boost::forward(const typename::boost::move_detail::identity<T>::type & x)
```

AST · строки 94–97

```
96 Возвращает const_cast<T&>(x)
```

<a id="sym-1694261"></a>

## boost::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 105 · function

```
BOOST_MOVE_FORCEINLINE typename::boost::move_detail::enable_if_and<const T &,enable_move_utility_emulation<T>,::boost::move_detail::is_not_rv<T>>::type boost::forward(const typename::boost::move_detail::identity<T>::type & x)
```

AST · строки 105–108

```
107 Возвращает x
```

<a id="sym-1694262"></a>

## boost::move_if_not_lvalue_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 122 · function

```
BOOST_MOVE_FORCEINLINE typename::boost::move_detail::enable_if_and<T &,enable_move_utility_emulation<T>,::boost::move_detail::is_rv<T>>::type boost::move_if_not_lvalue_reference(const typename::boost::move_detail::identity<T>::type & x)
```

AST · строки 122–125

```
124 Возвращает const_cast<T&>(x)
```

<a id="sym-1694263"></a>

## boost::move_if_not_lvalue_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 137 · function

```
boost::move_if_not_lvalue_reference(typename::boost::move_detail::remove_reference<T>::type & x)
```

Границы Ctags · строки 137–140

```
139 Возвращает x
```

<a id="sym-1694264"></a>

## boost::move_if_not_lvalue_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 152 · function

```
boost::move_if_not_lvalue_reference(typename::boost::move_detail::remove_reference<T>::type & x)
```

Возвращает результат move с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 152–155

```
154 Возвращает move(x)
```

<a id="sym-1694265"></a>

## boost::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 199 · prototype

```
rvalue_reference boost::move(input_reference)
```

Комментарий исходника

```
! This function provides a way to convert a reference into a rvalue reference
! in compilers with rvalue references. For other compilers if `T` is Boost.Move
! enabled type then it converts `T&` into <tt>::boost::rv<T> &</tt> so that
! move emulation is activated, else it returns `T &`.
```

<a id="sym-1694266"></a>

## boost::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 205 · function

```
BOOST_MOVE_FORCEINLINE typename::boost::move_detail::remove_reference<T>::type && boost::move(T && t)
```

Границы Ctags · строки 205–206

```
206 Возвращает t
```

<a id="sym-1694267"></a>

## boost::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 212 · function

```
BOOST_MOVE_INTRINSIC_CAST typename::boost::move_detail::remove_reference<T>::type && boost::move(T && t)
```

Границы Ctags · строки 212–213

```
213 Возвращает static_cast<typename ::boost::move_detail::remove_reference<T>::type &&>(t)
```

<a id="sym-1694268"></a>

## boost::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 236 · prototype

```
output_reference boost::forward(input_reference)
```

Комментарий исходника

```
! This function provides limited form of forwarding that is usually enough for
! in-place construction and avoids the exponential overloading for
! achieve the limited forwarding in C++03.
!
! For compilers with rvalue references this function provides perfect forwarding.
!
! Otherwise:
! * If input_reference binds to const ::boost::rv<T> & then it output_reference is
!   ::boost::rv<T> &
!
! * Else, output_reference is equal to input_reference.
```

<a id="sym-1694269"></a>

## boost::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 242 · function

```
BOOST_MOVE_FORCEINLINE T && boost::forward(typename::boost::move_detail::identity<T>::type && t)
```

Границы Ctags · строки 242–243

```
243 Возвращает t
```

<a id="sym-1694270"></a>

## boost::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 249 · function

```
BOOST_MOVE_INTRINSIC_CAST T && boost::forward(typename::boost::move_detail::remove_reference<T>::type & t)
```

Границы Ctags · строки 249–250

```
250 Возвращает static_cast<T&&>(t)
```

<a id="sym-1694271"></a>

## boost::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 254 · function

```
BOOST_MOVE_INTRINSIC_CAST T && boost::forward(typename::boost::move_detail::remove_reference<T>::type && t)
```

Границы Ctags · строки 254–259

```
257 Вызывает BOOST_MOVE_STATIC_ASSERT(!boost::move_detail::is_lvalue_reference<T>::value)
258 Возвращает static_cast<T&&>(t)
```

<a id="sym-1694272"></a>

## boost::move_if_not_lvalue_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 278 · prototype

```
output_reference boost::move_if_not_lvalue_reference(input_reference)
```

Комментарий исходника

```
! <b>Effects</b>: Calls `boost::move` if `input_reference` is not a lvalue reference.
!   Otherwise returns the reference
```

<a id="sym-1694273"></a>

## boost::move_detail::declval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/move/utility_core.hpp, строка 313 · prototype

```
boost::move_detail::add_rvalue_reference<T>::type boost::move_detail::declval()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694274"></a>

## boost::mp11::detail::mp_drop_impl::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/algorithm.hpp, строка 334 · prototype

```
mp_identity<L<W...>> boost::mp11::detail::mp_drop_impl::f(U * ...,mp_identity<W> * ...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694275"></a>

## boost::mp11::detail::cx_find_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/algorithm.hpp, строка 736 · function

```
std::size_t boost::mp11::detail::cx_find_index(bool const * first,bool const * last)
```

AST · строки 736–747

```
738 Объявляет — std::size_t m = 0;
740 Цикл с условием — while( first != last && !*first )
742   Операция — ++m
743   Операция — ++first
746 Возвращает m
```

<a id="sym-1694276"></a>

## boost::mp11::detail::cx_find_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/algorithm.hpp, строка 751 · function

```
std::size_t boost::mp11::detail::cx_find_index(bool const * first,bool const * last)
```

AST · строки 751–754

```
753 Возвращает first == last || *first? 0: 1 + cx_find_index( first + 1, last )
```

<a id="sym-1694277"></a>

## boost::mp11::detail::mp_for_each_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/algorithm.hpp, строка 1052 · function

```
BOOST_MP11_CONSTEXPR F boost::mp11::detail::mp_for_each_impl(mp_list<T...>,F && f)
```

AST · строки 1052–1056

```
1054 Операция — using A = int[sizeof...(T)];
1055 Возвращает (void)A{ ((void)f(T()), 0)... }, std::forward<F>(f)
```

<a id="sym-1694278"></a>

## boost::mp11::detail::mp_for_each_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/algorithm.hpp, строка 1058 · function

```
BOOST_MP11_CONSTEXPR F boost::mp11::detail::mp_for_each_impl(mp_list<>,F && f)
```

AST · строки 1058–1061

```
1060 Возвращает std::forward<F>(f)
```

<a id="sym-1694279"></a>

## boost::mp11::mp_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/algorithm.hpp, строка 1069 · function

```
BOOST_MP11_CONSTEXPR mp_if_c<mp_size<L>::value<=1024,F> boost::mp11::mp_for_each(F && f)
```

AST · строки 1069–1072

```
1071 Возвращает detail::mp_for_each_impl( mp_rename<L, mp_list>(), std::forward<F>(f) )
```

<a id="sym-1694280"></a>

## boost::mp11::mp_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/algorithm.hpp, строка 1086 · function

```
BOOST_MP11_CONSTEXPR F boost::mp11::mp_for_each(F && f)
```

AST · строки 1086–1089

```
1088 Возвращает detail::mp_for_each_impl( mp_rename<L, mp_list>(), std::forward<F>(f) )
```

<a id="sym-1694281"></a>

## boost::mp11::detail::mp_starts_with_impl::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/algorithm.hpp, строка 1116 · prototype

```
mp_false boost::mp11::detail::mp_starts_with_impl::check(L)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694282"></a>

## boost::mp11::detail::mp_starts_with_impl::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/algorithm.hpp, строка 1119 · prototype

```
mp_true boost::mp11::detail::mp_starts_with_impl::check(mp_list<T2...,T...>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694283"></a>

## gets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/config.hpp, строка 71 · prototype

```
char * gets(char * __s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694284"></a>

## boost::mp11::detail::cx_plus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_count.hpp, строка 26 · function

```
std::size_t boost::mp11::detail::cx_plus()
```

AST · строки 26–29

```
28 Возвращает 0
```

<a id="sym-1694285"></a>

## boost::mp11::detail::cx_plus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_count.hpp, строка 31 · function

```
std::size_t boost::mp11::detail::cx_plus(T1 t1,T...t)
```

AST · строки 31–34

```
33 Возвращает static_cast<std::size_t>(t1) + cx_plus(t...)
```

<a id="sym-1694286"></a>

## boost::mp11::detail::cx_plus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_count.hpp, строка 37 · function

```
std::size_t boost::mp11::detail::cx_plus(T1 t1,T2 t2,T3 t3,T4 t4,T5 t5,T6 t6,T7 t7,T8 t8,T9 t9,T10 t10,T...t)
```

AST · строки 37–40

```
39 Возвращает static_cast<std::size_t>(t1 + t2 + t3 + t4 + t5 + t6 + t7 + t8 + t9 + t10) + cx_plus(t...)
```

<a id="sym-1694287"></a>

## boost::mp11::detail::cx_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_count.hpp, строка 48 · function

```
std::size_t boost::mp11::detail::cx_count()
```

AST · строки 48–60

```
50 Объявляет — constexpr bool a[] = { false, std::is_same<T, V>::value... };
52 Объявляет — std::size_t r = 0;
54 Цикл — for( std::size_t i = 0; i < sizeof...(T); ++i )
56   Обновляет r операцией += с a[ i+1 ]
59 Возвращает r
```

<a id="sym-1694288"></a>

## boost::mp11::detail::cx_count_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_count.hpp, строка 95 · function

```
std::size_t boost::mp11::detail::cx_count_if()
```

AST · строки 95–107

```
97 Объявляет — constexpr bool a[] = { false, static_cast<bool>( P<T>::value )... };
99 Объявляет — std::size_t r = 0;
101 Цикл — for( std::size_t i = 0; i < sizeof...(T); ++i )
103   Обновляет r операцией += с a[ i+1 ]
106 Возвращает r
```

<a id="sym-1694289"></a>

## boost::mp11::detail::mp_valid_impl::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_defer.hpp, строка 68 · prototype

```
mp_true boost::mp11::detail::mp_valid_impl::check(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694290"></a>

## boost::mp11::detail::mp_valid_impl::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_defer.hpp, строка 69 · prototype

```
mp_false boost::mp11::detail::mp_valid_impl::check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694291"></a>

## boost::mp11::detail::mp_map_find_impl::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_map_find.hpp, строка 74 · prototype

```
mp_identity<L<K,U...>> boost::mp11::detail::mp_map_find_impl::f(mp_identity<L<K,U...>> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694292"></a>

## boost::mp11::detail::mp_map_find_impl::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_map_find.hpp, строка 75 · prototype

```
mp_identity<void> boost::mp11::detail::mp_map_find_impl::f(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694293"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 41 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST · строки 41–51

```
43 Если ( i < N / 2 )
45   Возвращает mp_with_index_impl_<N/2>::template call<K>( i, std::forward<F>(f) )
47 Иначе
49   Возвращает mp_with_index_impl_<N-N/2>::template call<K+N/2>( i - N/2, std::forward<F>(f) )
```

<a id="sym-1694294"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 60 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t,F && f)
```

AST · строки 60–63

```
62 Возвращает std::forward<F>(f)( mp_size_t<K+0>() )
```

<a id="sym-1694295"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 68 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 68–76

```
70 Выбор ветви — switch( i )
72   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
74   Ветка 1
74     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
```

<a id="sym-1694296"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 81 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 81–90

```
83 Выбор ветви — switch( i )
85   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
87   Ветка 1
87     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
88   Ветка 2
88     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
```

<a id="sym-1694297"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 95 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 95–105

```
97 Выбор ветви — switch( i )
99   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
101   Ветка 1
101     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
102   Ветка 2
102     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
103   Ветка 3
103     Возвращает std::forward<F>(f)( mp_size_t<K+3>() )
```

<a id="sym-1694298"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 110 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 110–121

```
112 Выбор ветви — switch( i )
114   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
116   Ветка 1
116     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
117   Ветка 2
117     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
118   Ветка 3
118     Возвращает std::forward<F>(f)( mp_size_t<K+3>() )
119   Ветка 4
119     Возвращает std::forward<F>(f)( mp_size_t<K+4>() )
```

<a id="sym-1694299"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 126 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 126–138

```
128 Выбор ветви — switch( i )
130   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
132   Ветка 1
132     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
133   Ветка 2
133     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
134   Ветка 3
134     Возвращает std::forward<F>(f)( mp_size_t<K+3>() )
135   Ветка 4
135     Возвращает std::forward<F>(f)( mp_size_t<K+4>() )
136   Ветка 5
136     Возвращает std::forward<F>(f)( mp_size_t<K+5>() )
```

<a id="sym-1694300"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 143 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 143–156

```
145 Выбор ветви — switch( i )
147   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
149   Ветка 1
149     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
150   Ветка 2
150     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
151   Ветка 3
151     Возвращает std::forward<F>(f)( mp_size_t<K+3>() )
152   Ветка 4
152     Возвращает std::forward<F>(f)( mp_size_t<K+4>() )
153   Ветка 5
153     Возвращает std::forward<F>(f)( mp_size_t<K+5>() )
154   Ветка 6
154     Возвращает std::forward<F>(f)( mp_size_t<K+6>() )
```

<a id="sym-1694301"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 161 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 161–175

```
163 Выбор ветви — switch( i )
165   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
167   Ветка 1
167     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
168   Ветка 2
168     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
169   Ветка 3
169     Возвращает std::forward<F>(f)( mp_size_t<K+3>() )
170   Ветка 4
170     Возвращает std::forward<F>(f)( mp_size_t<K+4>() )
171   Ветка 5
171     Возвращает std::forward<F>(f)( mp_size_t<K+5>() )
172   Ветка 6
172     Возвращает std::forward<F>(f)( mp_size_t<K+6>() )
173   Ветка 7
173     Возвращает std::forward<F>(f)( mp_size_t<K+7>() )
```

<a id="sym-1694302"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 180 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 180–195

```
182 Выбор ветви — switch( i )
184   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
186   Ветка 1
186     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
187   Ветка 2
187     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
188   Ветка 3
188     Возвращает std::forward<F>(f)( mp_size_t<K+3>() )
189   Ветка 4
189     Возвращает std::forward<F>(f)( mp_size_t<K+4>() )
190   Ветка 5
190     Возвращает std::forward<F>(f)( mp_size_t<K+5>() )
191   Ветка 6
191     Возвращает std::forward<F>(f)( mp_size_t<K+6>() )
192   Ветка 7
192     Возвращает std::forward<F>(f)( mp_size_t<K+7>() )
193   Ветка 8
193     Возвращает std::forward<F>(f)( mp_size_t<K+8>() )
```

<a id="sym-1694303"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 200 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 200–216

```
202 Выбор ветви — switch( i )
204   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
206   Ветка 1
206     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
207   Ветка 2
207     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
208   Ветка 3
208     Возвращает std::forward<F>(f)( mp_size_t<K+3>() )
209   Ветка 4
209     Возвращает std::forward<F>(f)( mp_size_t<K+4>() )
210   Ветка 5
210     Возвращает std::forward<F>(f)( mp_size_t<K+5>() )
211   Ветка 6
211     Возвращает std::forward<F>(f)( mp_size_t<K+6>() )
212   Ветка 7
212     Возвращает std::forward<F>(f)( mp_size_t<K+7>() )
213   Ветка 8
213     Возвращает std::forward<F>(f)( mp_size_t<K+8>() )
214   Ветка 9
214     Возвращает std::forward<F>(f)( mp_size_t<K+9>() )
```

<a id="sym-1694304"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 221 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 221–238

```
223 Выбор ветви — switch( i )
225   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
227   Ветка 1
227     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
228   Ветка 2
228     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
229   Ветка 3
229     Возвращает std::forward<F>(f)( mp_size_t<K+3>() )
230   Ветка 4
230     Возвращает std::forward<F>(f)( mp_size_t<K+4>() )
231   Ветка 5
231     Возвращает std::forward<F>(f)( mp_size_t<K+5>() )
232   Ветка 6
232     Возвращает std::forward<F>(f)( mp_size_t<K+6>() )
233   Ветка 7
233     Возвращает std::forward<F>(f)( mp_size_t<K+7>() )
234   Ветка 8
234     Возвращает std::forward<F>(f)( mp_size_t<K+8>() )
235   Ветка 9
235     Возвращает std::forward<F>(f)( mp_size_t<K+9>() )
236   Ветка 10
236     Возвращает std::forward<F>(f)( mp_size_t<K+10>() )
```

<a id="sym-1694305"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 243 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 243–261

```
245 Выбор ветви — switch( i )
247   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
249   Ветка 1
249     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
250   Ветка 2
250     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
251   Ветка 3
251     Возвращает std::forward<F>(f)( mp_size_t<K+3>() )
252   Ветка 4
252     Возвращает std::forward<F>(f)( mp_size_t<K+4>() )
253   Ветка 5
253     Возвращает std::forward<F>(f)( mp_size_t<K+5>() )
254   Ветка 6
254     Возвращает std::forward<F>(f)( mp_size_t<K+6>() )
255   Ветка 7
255     Возвращает std::forward<F>(f)( mp_size_t<K+7>() )
256   Ветка 8
256     Возвращает std::forward<F>(f)( mp_size_t<K+8>() )
257   Ветка 9
257     Возвращает std::forward<F>(f)( mp_size_t<K+9>() )
258   Ветка 10
258     Возвращает std::forward<F>(f)( mp_size_t<K+10>() )
259   Ветка 11
259     Возвращает std::forward<F>(f)( mp_size_t<K+11>() )
```

<a id="sym-1694306"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 266 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 266–285

```
268 Выбор ветви — switch( i )
270   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
272   Ветка 1
272     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
273   Ветка 2
273     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
274   Ветка 3
274     Возвращает std::forward<F>(f)( mp_size_t<K+3>() )
275   Ветка 4
275     Возвращает std::forward<F>(f)( mp_size_t<K+4>() )
276   Ветка 5
276     Возвращает std::forward<F>(f)( mp_size_t<K+5>() )
277   Ветка 6
277     Возвращает std::forward<F>(f)( mp_size_t<K+6>() )
278   Ветка 7
278     Возвращает std::forward<F>(f)( mp_size_t<K+7>() )
279   Ветка 8
279     Возвращает std::forward<F>(f)( mp_size_t<K+8>() )
280   Ветка 9
280     Возвращает std::forward<F>(f)( mp_size_t<K+9>() )
281   Ветка 10
281     Возвращает std::forward<F>(f)( mp_size_t<K+10>() )
282   Ветка 11
282     Возвращает std::forward<F>(f)( mp_size_t<K+11>() )
283   Ветка 12
283     Возвращает std::forward<F>(f)( mp_size_t<K+12>() )
```

<a id="sym-1694307"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 290 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 290–310

```
292 Выбор ветви — switch( i )
294   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
296   Ветка 1
296     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
297   Ветка 2
297     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
298   Ветка 3
298     Возвращает std::forward<F>(f)( mp_size_t<K+3>() )
299   Ветка 4
299     Возвращает std::forward<F>(f)( mp_size_t<K+4>() )
300   Ветка 5
300     Возвращает std::forward<F>(f)( mp_size_t<K+5>() )
301   Ветка 6
301     Возвращает std::forward<F>(f)( mp_size_t<K+6>() )
302   Ветка 7
302     Возвращает std::forward<F>(f)( mp_size_t<K+7>() )
303   Ветка 8
303     Возвращает std::forward<F>(f)( mp_size_t<K+8>() )
304   Ветка 9
304     Возвращает std::forward<F>(f)( mp_size_t<K+9>() )
305   Ветка 10
305     Возвращает std::forward<F>(f)( mp_size_t<K+10>() )
306   Ветка 11
306     Возвращает std::forward<F>(f)( mp_size_t<K+11>() )
307   Ветка 12
307     Возвращает std::forward<F>(f)( mp_size_t<K+12>() )
308   Ветка 13
308     Возвращает std::forward<F>(f)( mp_size_t<K+13>() )
```

<a id="sym-1694308"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 315 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 315–336

```
317 Выбор ветви — switch( i )
319   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
321   Ветка 1
321     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
322   Ветка 2
322     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
323   Ветка 3
323     Возвращает std::forward<F>(f)( mp_size_t<K+3>() )
324   Ветка 4
324     Возвращает std::forward<F>(f)( mp_size_t<K+4>() )
325   Ветка 5
325     Возвращает std::forward<F>(f)( mp_size_t<K+5>() )
326   Ветка 6
326     Возвращает std::forward<F>(f)( mp_size_t<K+6>() )
327   Ветка 7
327     Возвращает std::forward<F>(f)( mp_size_t<K+7>() )
328   Ветка 8
328     Возвращает std::forward<F>(f)( mp_size_t<K+8>() )
329   Ветка 9
329     Возвращает std::forward<F>(f)( mp_size_t<K+9>() )
330   Ветка 10
330     Возвращает std::forward<F>(f)( mp_size_t<K+10>() )
331   Ветка 11
331     Возвращает std::forward<F>(f)( mp_size_t<K+11>() )
332   Ветка 12
332     Возвращает std::forward<F>(f)( mp_size_t<K+12>() )
333   Ветка 13
333     Возвращает std::forward<F>(f)( mp_size_t<K+13>() )
334   Ветка 14
334     Возвращает std::forward<F>(f)( mp_size_t<K+14>() )
```

<a id="sym-1694309"></a>

## boost::mp11::detail::mp_with_index_impl_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 341 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::detail::mp_with_index_impl_::call(std::size_t i,F && f)
```

AST с фрагментами · строки 341–363

```
343 Выбор ветви — switch( i )
345   Объявляет — BOOST_MP11_UNREACHABLE_DEFAULT case 0: return std::forward<F>(f)( mp_size_t<K+0>() );
347   Ветка 1
347     Возвращает std::forward<F>(f)( mp_size_t<K+1>() )
348   Ветка 2
348     Возвращает std::forward<F>(f)( mp_size_t<K+2>() )
349   Ветка 3
349     Возвращает std::forward<F>(f)( mp_size_t<K+3>() )
350   Ветка 4
350     Возвращает std::forward<F>(f)( mp_size_t<K+4>() )
351   Ветка 5
351     Возвращает std::forward<F>(f)( mp_size_t<K+5>() )
352   Ветка 6
352     Возвращает std::forward<F>(f)( mp_size_t<K+6>() )
353   Ветка 7
353     Возвращает std::forward<F>(f)( mp_size_t<K+7>() )
354   Ветка 8
354     Возвращает std::forward<F>(f)( mp_size_t<K+8>() )
355   Ветка 9
355     Возвращает std::forward<F>(f)( mp_size_t<K+9>() )
356   Ветка 10
356     Возвращает std::forward<F>(f)( mp_size_t<K+10>() )
357   Ветка 11
357     Возвращает std::forward<F>(f)( mp_size_t<K+11>() )
358   Ветка 12
358     Возвращает std::forward<F>(f)( mp_size_t<K+12>() )
359   Ветка 13
359     Возвращает std::forward<F>(f)( mp_size_t<K+13>() )
360   Ветка 14
360     Возвращает std::forward<F>(f)( mp_size_t<K+14>() )
361   Ветка 15
361     Возвращает std::forward<F>(f)( mp_size_t<K+15>() )
```

<a id="sym-1694310"></a>

## boost::mp11::mp_with_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 368 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::mp_with_index(std::size_t i,F && f)
```

AST · строки 368–372

```
370 Вызывает assert( i < N )
371 Возвращает detail::mp_with_index_impl_<N>::template call<0>( i, std::forward<F>(f) )
```

<a id="sym-1694311"></a>

## boost::mp11::mp_with_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/detail/mp_with_index.hpp, строка 374 · function

```
BOOST_MP11_CONSTEXPR14 decltype(std::declval<F> ()(std::declval<mp_size_t<0>> ())) boost::mp11::mp_with_index(std::size_t i,F && f)
```

AST · строки 374–377

```
376 Возвращает mp_with_index<std::size_t{N::value}>( i, std::forward<F>(f) )
```

<a id="sym-1694312"></a>

## boost::mp11::detail::mp_is_set_helper_start::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/set.hpp, строка 104 · prototype

```
mp_false boost::mp11::detail::mp_is_set_helper_start::contains(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694313"></a>

## boost::mp11::detail::mp_is_set_helper::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/set.hpp, строка 112 · prototype

```
mp_true boost::mp11::detail::mp_is_set_helper::contains(mp_identity<T>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694314"></a>

## boost::mp11::detail::tuple_apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 36 · function

```
decltype(std::forward<F> (f)(get<J> (std::forward<Tp> (tp))...)) boost::mp11::detail::tuple_apply_impl(F && f,Tp && tp,integer_sequence<std::size_t,J...>)
```

AST · строки 36–40

```
39 Возвращает std::forward<F>(f)( get<J>(std::forward<Tp>(tp))... )
```

<a id="sym-1694315"></a>

## boost::mp11::tuple_apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 46 · function

```
decltype(detail::tuple_apply_impl (std::forward<F> (f),std::forward<Tp> (tp),Seq ())) boost::mp11::tuple_apply(F && f,Tp && tp)
```

AST · строки 46–50

```
49 Возвращает detail::tuple_apply_impl( std::forward<F>(f), std::forward<Tp>(tp), Seq() )
```

<a id="sym-1694316"></a>

## boost::mp11::detail::construct_from_tuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 56 · function

```
BOOST_MP11_CONSTEXPR T boost::mp11::detail::construct_from_tuple_impl(Tp && tp,integer_sequence<std::size_t,J...>)
```

AST · строки 56–59

```
58 Возвращает T( get<J>(std::forward<Tp>(tp))... )
```

<a id="sym-1694317"></a>

## boost::mp11::construct_from_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 65 · function

```
BOOST_MP11_CONSTEXPR T boost::mp11::construct_from_tuple(Tp && tp)
```

AST · строки 65–68

```
67 Возвращает detail::construct_from_tuple_impl<T>( std::forward<Tp>(tp), Seq() )
```

<a id="sym-1694318"></a>

## boost::mp11::detail::tuple_for_each_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 74 · function

```
BOOST_MP11_CONSTEXPR F boost::mp11::detail::tuple_for_each_impl(Tp && tp,integer_sequence<std::size_t,J...>,F && f)
```

AST · строки 74–78

```
76 Операция — using A = int[sizeof...(J)];
77 Возвращает (void)A{ ((void)f(get<J>(std::forward<Tp>(tp))), 0)... }, std::forward<F>(f)
```

<a id="sym-1694319"></a>

## boost::mp11::detail::tuple_for_each_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 80 · function

```
BOOST_MP11_CONSTEXPR F boost::mp11::detail::tuple_for_each_impl(Tp &&,integer_sequence<std::size_t>,F && f)
```

AST · строки 80–83

```
82 Возвращает std::forward<F>(f)
```

<a id="sym-1694320"></a>

## boost::mp11::tuple_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 87 · function

```
BOOST_MP11_CONSTEXPR F boost::mp11::tuple_for_each(Tp && tp,F && f)
```

AST · строки 87–91

```
89 Операция — using seq = make_index_sequence<std::tuple_size<typename std::remove_reference<Tp>::type>::value>;
90 Возвращает detail::tuple_for_each_impl( std::forward<Tp>(tp), seq(), std::forward<F>(f) )
```

<a id="sym-1694321"></a>

## boost::mp11::detail::tp_forward_r

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 99 · function

```
std::tuple<T &&...> boost::mp11::detail::tp_forward_r(T &&...t)
```

AST · строки 99–102

```
101 Возвращает std::tuple<T&&...>( std::forward<T>( t )... )
```

<a id="sym-1694322"></a>

## boost::mp11::detail::tp_forward_v

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 104 · function

```
std::tuple<T...> boost::mp11::detail::tp_forward_v(T &&...t)
```

AST · строки 104–107

```
106 Возвращает std::tuple<T...>( std::forward<T>( t )... )
```

<a id="sym-1694323"></a>

## boost::mp11::detail::tp_extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 110 · function

```
decltype(tp_forward_r (get<J> (std::forward<Tp> (tp))...)) boost::mp11::detail::tp_extract(Tp &&...tp)
```

AST · строки 110–114

```
113 Возвращает tp_forward_r( get<J>( std::forward<Tp>( tp ) )... )
```

<a id="sym-1694324"></a>

## boost::mp11::detail::tuple_transform_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 119 · function

```
decltype(tp_forward_v (tuple_apply (f,tp_extract<J> (std::forward<Tp> (tp)...))...)) boost::mp11::detail::tuple_transform_impl(integer_sequence<std::size_t,J...>,F const & f,Tp &&...tp)
```

AST · строки 119–123

```
122 Возвращает tp_forward_v( tuple_apply( f, tp_extract<J>( std::forward<Tp>(tp)... ) )... )
```

<a id="sym-1694325"></a>

## boost::mp11::detail::tuple_transform_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 128 · function

```
decltype(tp_forward_v (f (get<J> (std::forward<Tp1> (tp1)))...)) boost::mp11::detail::tuple_transform_impl(integer_sequence<std::size_t,J...>,F const & f,Tp1 && tp1)
```

AST · строки 128–132

```
131 Возвращает tp_forward_v( f( get<J>( std::forward<Tp1>(tp1) ) )... )
```

<a id="sym-1694326"></a>

## boost::mp11::detail::tuple_transform_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 135 · function

```
decltype(tp_forward_v (f (get<J> (std::forward<Tp1> (tp1)),get<J> (std::forward<Tp2> (tp2)))...)) boost::mp11::detail::tuple_transform_impl(integer_sequence<std::size_t,J...>,F const & f,Tp1 && tp1,Tp2 && tp2)
```

AST · строки 135–139

```
138 Возвращает tp_forward_v( f( get<J>( std::forward<Tp1>(tp1) ), get<J>( std::forward<Tp2>(tp2) ) )... )
```

<a id="sym-1694327"></a>

## boost::mp11::detail::tuple_transform_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 142 · function

```
decltype(tp_forward_v (f (get<J> (std::forward<Tp1> (tp1)),get<J> (std::forward<Tp2> (tp2)),get<J> (std::forward<Tp3> (tp3)))...)) boost::mp11::detail::tuple_transform_impl(integer_sequence<std::size_t,J...>,F const & f,Tp1 && tp1,Tp2 && tp2,Tp3 && tp3)
```

AST · строки 142–146

```
145 Возвращает tp_forward_v( f( get<J>( std::forward<Tp1>(tp1) ), get<J>( std::forward<Tp2>(tp2) ), get<J>( std::forward<Tp3>(tp3) ) )... )
```

<a id="sym-1694328"></a>

## boost::mp11::tuple_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 156 · function

```
decltype(detail::tuple_transform_impl (Seq (),f,std::forward<Tp1> (tp1),std::forward<Tp> (tp)...)) boost::mp11::tuple_transform(F const & f,Tp1 && tp1,Tp &&...tp)
```

AST · строки 156–160

```
159 Возвращает detail::tuple_transform_impl( Seq(), f, std::forward<Tp1>(tp1), std::forward<Tp>(tp)... )
```

<a id="sym-1694329"></a>

## boost::mp11::tuple_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mp11/tuple.hpp, строка 168 · function

```
decltype(detail::tuple_transform_impl (Seq (),f,std::forward<Tp> (tp)...)) boost::mp11::tuple_transform(F const & f,Tp &&...tp)
```

AST · строки 168–172

```
171 Возвращает detail::tuple_transform_impl( Seq(), f, std::forward<Tp>(tp)... )
```

<a id="sym-1694330"></a>

## boost::mpi::allocator::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/allocator.hpp, строка 101 · function

```
boost::mpi::allocator::allocator()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1694331"></a>

## boost::mpi::allocator::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/allocator.hpp, строка 104 · function

```
boost::mpi::allocator::allocator(const allocator &)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1694332"></a>

## boost::mpi::allocator::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/allocator.hpp, строка 111 · function

```
boost::mpi::allocator::allocator(const allocator<U> &)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1694333"></a>

## boost::mpi::allocator::~allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/allocator.hpp, строка 114 · function

```
boost::mpi::allocator::~allocator()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1694334"></a>

## boost::mpi::allocator::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/allocator.hpp, строка 117 · function

```
pointer boost::mpi::allocator::address(reference x) const
```

Применяет унарный оператор & к x и возвращает результат.

AST · строки 117–120

```
119 Возвращает &x
```

<a id="sym-1694335"></a>

## boost::mpi::allocator::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/allocator.hpp, строка 123 · function

```
const_pointer boost::mpi::allocator::address(const_reference x) const
```

Применяет унарный оператор & к x и возвращает результат.

AST · строки 123–126

```
125 Возвращает &x
```

<a id="sym-1694336"></a>

## boost::mpi::allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/allocator.hpp, строка 136 · function

```
pointer boost::mpi::allocator::allocate(size_type n,allocator<void>::const_pointer=0)
```

AST · строки 136–144

```
138 Объявляет — pointer result;
139 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Alloc_mem, (static_cast<MPI_Aint>(n * sizeof(T)), MPI_INFO_NULL, &result))
143 Возвращает result
```

<a id="sym-1694337"></a>

## boost::mpi::allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/allocator.hpp, строка 153 · function

```
void boost::mpi::allocator::deallocate(pointer p,size_type)
```

AST · строки 153–156

```
155 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Free_mem, (p))
```

<a id="sym-1694338"></a>

## boost::mpi::allocator::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/allocator.hpp, строка 162 · function

```
size_type boost::mpi::allocator::max_size() const
```

AST · строки 162–165

```
164 Возвращает (std::numeric_limits<std::size_t>::max)() / sizeof(T)
```

<a id="sym-1694339"></a>

## boost::mpi::allocator::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/allocator.hpp, строка 168 · function

```
void boost::mpi::allocator::construct(pointer p,const T & val)
```

AST · строки 168–171

```
170 Операция — new ((void *)p) T(val)
```

<a id="sym-1694340"></a>

## boost::mpi::allocator::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/allocator.hpp, строка 174 · function

```
void boost::mpi::allocator::destroy(pointer p)
```

AST · строки 174–177

```
176 Вызывает ((T*)p)->~T()
```

<a id="sym-1694341"></a>

## boost::mpi::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/allocator.hpp, строка 187 · function

```
bool boost::mpi::operator ==(const allocator<T1> &,const allocator<T2> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 187–190

```
189 Возвращает true
```

<a id="sym-1694342"></a>

## boost::mpi::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/allocator.hpp, строка 199 · function

```
bool boost::mpi::operator !=(const allocator<T1> &,const allocator<T2> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 199–202

```
201 Возвращает false
```

<a id="sym-1694343"></a>

## boost::mpi::cartesian_dimension::cartesian_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 48 · function

```
boost::mpi::cartesian_dimension::cartesian_dimension(int sz=0,bool p=false)
```

AST · строки 48–48

```
48 Инициализирует — : size(sz), periodic(p)
48 Пустое тело функции.
```

<a id="sym-1694344"></a>

## boost::mpi::cartesian_dimension::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 53 · function

```
void boost::mpi::cartesian_dimension::serialize(Archive & ar,const unsigned int version)
```

AST · строки 53–56

```
55 Операция — ar & size & periodic
```

<a id="sym-1694345"></a>

## boost::mpi::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 68 · function

```
bool boost::mpi::operator ==(cartesian_dimension const & d1,cartesian_dimension const & d2)
```

AST · строки 68–70

```
69 Возвращает &d1 == &d2 || (d1.size == d2.size && d1.periodic == d2.periodic)
```

<a id="sym-1694346"></a>

## boost::mpi::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 77 · function

```
bool boost::mpi::operator !=(cartesian_dimension const & d1,cartesian_dimension const & d2)
```

AST · строки 77–79

```
78 Возвращает !(d1 == d2)
```

<a id="sym-1694347"></a>

## boost::mpi::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 84 · prototype

```
std::ostream & boost::mpi::operator <<(std::ostream & out,cartesian_dimension const & d)
```

Комментарий исходника

```
@brief Pretty printing of a cartesian dimension (size, periodic)
```

<a id="sym-1694348"></a>

## boost::mpi::cartesian_topology::cartesian_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 112 · prototype

```
boost::mpi::cartesian_topology::cartesian_topology()
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1694349"></a>

## boost::mpi::cartesian_topology::cartesian_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 115 · prototype

```
boost::mpi::cartesian_topology::cartesian_topology(cartesian_topology const &)
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1694350"></a>

## boost::mpi::cartesian_topology::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 116 · prototype

```
cartesian_topology & boost::mpi::cartesian_topology::operator =(cartesian_topology const &)
```

Явное объявление · строки 116–116

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1694351"></a>

## boost::mpi::cartesian_topology::cartesian_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 120 · function

```
boost::mpi::cartesian_topology::cartesian_topology(cartesian_topology && other)
```

AST · строки 120–120

```
120 Инициализирует — : super(other)
120 Пустое тело функции.
```

<a id="sym-1694352"></a>

## boost::mpi::cartesian_topology::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 121 · function

```
cartesian_topology & boost::mpi::cartesian_topology::operator =(cartesian_topology && other)
```

Границы Ctags · строки 121–124

```
122 Вызывает stl().swap(other.stl())
123 Возвращает *this
```

<a id="sym-1694353"></a>

## boost::mpi::cartesian_topology::~cartesian_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 126 · prototype

```
boost::mpi::cartesian_topology::~cartesian_topology()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1694354"></a>

## boost::mpi::cartesian_topology::cartesian_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 132 · function

```
boost::mpi::cartesian_topology::cartesian_topology(int ndim)
```

AST · строки 132–133

```
133 Инициализирует — : super(ndim)
133 Пустое тело функции.
```

<a id="sym-1694355"></a>

## boost::mpi::cartesian_topology::cartesian_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 138 · function

```
boost::mpi::cartesian_topology::cartesian_topology(std::vector<cartesian_dimension> const & dims)
```

AST · строки 138–139

```
139 Инициализирует — : super(dims)
139 Пустое тело функции.
```

<a id="sym-1694356"></a>

## boost::mpi::cartesian_topology::cartesian_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 146 · function

```
boost::mpi::cartesian_topology::cartesian_topology(InitArr dims)
```

AST · строки 146–151

```
147 Инициализирует — : super(0)
148 Вложенное определение — BOOST_FOREACH(cartesian_dimension const& d, dims) {
```

<a id="sym-1694357"></a>

## boost::mpi::cartesian_topology::cartesian_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 157 · function

```
boost::mpi::cartesian_topology::cartesian_topology(std::initializer_list<cartesian_dimension> dims)
```

AST · строки 157–158

```
158 Инициализирует — : super(dims)
158 Пустое тело функции.
```

<a id="sym-1694358"></a>

## boost::mpi::cartesian_topology::cartesian_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 165 · function

```
boost::mpi::cartesian_topology::cartesian_topology(cartesian_dimension (& dims)[NDIM])
```

AST · строки 165–166

```
166 Инициализирует — : super(dims, dims+NDIM)
166 Пустое тело функции.
```

<a id="sym-1694359"></a>

## boost::mpi::cartesian_topology::cartesian_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 177 · function

```
boost::mpi::cartesian_topology::cartesian_topology(DimRg const & dim_rg,PerRg const & period_rg)
```

AST · строки 177–191

```
178 Инициализирует — : super(0)
179 Вложенное определение — BOOST_FOREACH(int d, dim_rg) {
182 Объявляет — super::iterator it = begin();
183 Вложенное определение — BOOST_FOREACH(bool p, period_rg) {
```

<a id="sym-1694360"></a>

## boost::mpi::cartesian_topology::cartesian_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 202 · function

```
boost::mpi::cartesian_topology::cartesian_topology(DimIter dit,PerIter pit,int n)
```

AST · строки 202–207

```
203 Инициализирует — : super(n)
204 Цикл — for(int i = 0; i < n; ++i)
205   Записывает в (*this)[i] значение cartesian_dimension(*dit++, *pit++)
```

<a id="sym-1694361"></a>

## boost::mpi::cartesian_topology::stl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 212 · function

```
std::vector<cartesian_dimension> & boost::mpi::cartesian_topology::stl()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 212–212

```
212 Возвращает *this
```

<a id="sym-1694362"></a>

## boost::mpi::cartesian_topology::stl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 216 · function

```
std::vector<cartesian_dimension> const & boost::mpi::cartesian_topology::stl() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 216–216

```
216 Возвращает *this
```

<a id="sym-1694363"></a>

## boost::mpi::cartesian_topology::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 220 · prototype

```
void boost::mpi::cartesian_topology::split(std::vector<int> & dims,std::vector<bool> & periodics) const
```

Комментарий исходника

```
Split the topology in two sequences of sizes and periodicities.
```

<a id="sym-1694364"></a>

## boost::mpi::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 225 · function

```
bool boost::mpi::operator ==(cartesian_topology const & t1,cartesian_topology const & t2)
```

AST · строки 225–227

```
226 Возвращает t1.stl() == t2.stl()
```

<a id="sym-1694365"></a>

## boost::mpi::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 231 · function

```
bool boost::mpi::operator !=(cartesian_topology const & t1,cartesian_topology const & t2)
```

AST · строки 231–233

```
232 Возвращает t1.stl() != t2.stl()
```

<a id="sym-1694366"></a>

## boost::mpi::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 238 · prototype

```
std::ostream & boost::mpi::operator <<(std::ostream & out,cartesian_topology const & t)
```

Комментарий исходника

```
@brief Pretty printing of a cartesian topology
```

<a id="sym-1694367"></a>

## boost::mpi::cartesian_communicator::cartesian_communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 260 · function

```
boost::mpi::cartesian_communicator::cartesian_communicator(const shared_ptr<MPI_Comm> & comm_ptr)
```

AST · строки 260–265

```
261 Инициализирует — : communicator()
263 Записывает в this->comm_ptr значение comm_ptr
264 Вызывает BOOST_ASSERT(has_cartesian_topology())
```

<a id="sym-1694368"></a>

## boost::mpi::cartesian_communicator::cartesian_communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 295 · function

```
boost::mpi::cartesian_communicator::cartesian_communicator(const MPI_Comm & comm,comm_create_kind kind)
```

AST · строки 295–299

```
296 Инициализирует — : communicator(comm, kind)
298 Вызывает BOOST_ASSERT(has_cartesian_topology())
```

<a id="sym-1694369"></a>

## boost::mpi::cartesian_communicator::cartesian_communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 322 · prototype

```
boost::mpi::cartesian_communicator::cartesian_communicator(const communicator & comm,const cartesian_topology & dims,bool reorder=false)
```

Комментарий исходника

```
Create a new communicator whose topology is described by the
 given cartesian. The indices of the vertices in the cartesian will be
 assumed to be the ranks of the processes within the
 communicator. There may be fewer vertices in the cartesian than
 there are processes in the communicator; in this case, the
 resulting communicator will be a NULL communicator.

 @param comm The communicator that the new, cartesian communicator
 will be based on. 

 @param dims the cartesian dimension of the new communicator. The size indicate 
 the number of dimension. Some dimensions be set to zero, in which case
 the corresponding dimension value is left to the system.
 
 @param reorder Whether MPI is permitted to re-order the process
 ranks within the returned communicator, to better optimize
 communication. If false, the ranks of each process in the
 returned process will match precisely the rank of that process
 within the original communicator.
```

<a id="sym-1694370"></a>

## boost::mpi::cartesian_communicator::cartesian_communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 333 · prototype

```
boost::mpi::cartesian_communicator::cartesian_communicator(const cartesian_communicator & comm,const std::vector<int> & keep)
```

Комментарий исходника

```
Create a new cartesian communicator whose topology is a subset of
an existing cartesian cimmunicator.
@param comm the original communicator.
@param keep and array containiing the dimension to keep from the existing 
communicator.
```

<a id="sym-1694371"></a>

## boost::mpi::cartesian_communicator::ndims

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 341 · prototype

```
int boost::mpi::cartesian_communicator::ndims() const
```

Комментарий исходника

```
Retrive the number of dimension of the underlying toppology.
```

<a id="sym-1694372"></a>

## boost::mpi::cartesian_communicator::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 347 · prototype

```
int boost::mpi::cartesian_communicator::rank(const std::vector<int> & coords) const
```

Комментарий исходника

```
Return the rank of the process at the given coordinates.
@param coords the coordinates. the size must match the communicator's topology.
```

<a id="sym-1694373"></a>

## boost::mpi::cartesian_communicator::shifted_ranks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 353 · prototype

```
std::pair<int,int> boost::mpi::cartesian_communicator::shifted_ranks(int dim,int disp) const
```

Комментарий исходника

```
Return the rank of the source and target destination process through a shift.
@param dim the dimension in which the shift takes place. 0 <= dim <= ndim().
@param disp the shift displacement, can be positive (upward) or negative (downward).
```

<a id="sym-1694374"></a>

## boost::mpi::cartesian_communicator::coordinates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 359 · prototype

```
std::vector<int> boost::mpi::cartesian_communicator::coordinates(int rk) const
```

Комментарий исходника

```
Provides the coordinates of the process with the given rank.
@param rk the ranks in this communicator.
@returns the coordinates.
```

<a id="sym-1694375"></a>

## boost::mpi::cartesian_communicator::topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 364 · prototype

```
void boost::mpi::cartesian_communicator::topology(cartesian_topology & dims,std::vector<int> & coords) const
```

Комментарий исходника

```
Retrieve the topology and coordinates of this process in the grid.
```

<a id="sym-1694376"></a>

## boost::mpi::cartesian_communicator::topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 369 · prototype

```
cartesian_topology boost::mpi::cartesian_communicator::topology() const
```

Комментарий исходника

```
Retrieve the topology of the grid.
```

<a id="sym-1694377"></a>

## boost::mpi::cartesian_dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/cartesian_communicator.hpp, строка 379 · prototype

```
std::vector<int> & boost::mpi::cartesian_dimensions(int nb_proc,std::vector<int> & dims)
```

Комментарий исходника

```
Given en number of processes, and a partially filled sequence 
of dimension, try to complete the dimension sequence.
@param nb_proc the numer of mpi processes.fill a sequence of dimension.
@param dims a sequence of positive or null dimensions. Non zero dimension 
 will be left untouched.
```

<a id="sym-1694378"></a>

## boost::mpi::all_gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 52 · prototype

```
void boost::mpi::all_gather(const communicator & comm,const T & in_value,std::vector<T> & out_values)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694435)

<a id="sym-1694379"></a>

## boost::mpi::all_gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 60 · prototype

```
void boost::mpi::all_gather(const communicator & comm,const T & in_value,T * out_values)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694434)

<a id="sym-1694380"></a>

## boost::mpi::all_gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 67 · prototype

```
void boost::mpi::all_gather(const communicator & comm,const T * in_values,int n,std::vector<T> & out_values)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694437)

<a id="sym-1694381"></a>

## boost::mpi::all_gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 75 · prototype

```
void boost::mpi::all_gather(const communicator & comm,const T * in_values,int n,T * out_values)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694436)

<a id="sym-1694382"></a>

## boost::mpi::all_gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 82 · prototype

```
void boost::mpi::all_gatherv(const communicator & comm,const T & in_value,T * out_values,const std::vector<int> & sizes)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694440)

<a id="sym-1694383"></a>

## boost::mpi::all_gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 90 · prototype

```
void boost::mpi::all_gatherv(const communicator & comm,const T * in_values,T * out_values,const std::vector<int> & sizes)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694441)

<a id="sym-1694384"></a>

## boost::mpi::all_gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 98 · prototype

```
void boost::mpi::all_gatherv(const communicator & comm,std::vector<T> const & in_values,std::vector<T> & out_values,const std::vector<int> & sizes)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694442)

<a id="sym-1694385"></a>

## boost::mpi::all_gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 106 · prototype

```
void boost::mpi::all_gatherv(const communicator & comm,const T & in_value,T * out_values,const std::vector<int> & sizes,const std::vector<int> & displs)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694443)

<a id="sym-1694386"></a>

## boost::mpi::all_gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 114 · prototype

```
void boost::mpi::all_gatherv(const communicator & comm,const T * in_values,T * out_values,const std::vector<int> & sizes,const std::vector<int> & displs)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694444)

<a id="sym-1694387"></a>

## boost::mpi::all_gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 122 · prototype

```
void boost::mpi::all_gatherv(const communicator & comm,std::vector<T> const & in_values,std::vector<T> & out_values,const std::vector<int> & sizes,const std::vector<int> & displs)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694445)

<a id="sym-1694388"></a>

## boost::mpi::all_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 176 · prototype

```
void boost::mpi::all_reduce(const communicator & comm,const T * value,int n,T * out_value,Op op)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694449)

<a id="sym-1694389"></a>

## boost::mpi::all_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 183 · prototype

```
void boost::mpi::all_reduce(const communicator & comm,const T & value,T & out_value,Op op)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694452)

<a id="sym-1694390"></a>

## boost::mpi::all_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 188 · prototype

```
T boost::mpi::all_reduce(const communicator & comm,const T & value,Op op)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694453)

Комментарий исходника

```
\overload
```

<a id="sym-1694391"></a>

## boost::mpi::all_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 195 · prototype

```
void boost::mpi::all_reduce(const communicator & comm,inplace_t<T * > value,int n,Op op)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694450)

<a id="sym-1694392"></a>

## boost::mpi::all_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 202 · prototype

```
void boost::mpi::all_reduce(const communicator & comm,inplace_t<T> value,Op op)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694451)

<a id="sym-1694393"></a>

## boost::mpi::all_to_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 231 · prototype

```
void boost::mpi::all_to_all(const communicator & comm,const std::vector<T> & in_values,std::vector<T> & out_values)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694457)

<a id="sym-1694394"></a>

## boost::mpi::all_to_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 238 · prototype

```
void boost::mpi::all_to_all(const communicator & comm,const T * in_values,T * out_values)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694456)

Комментарий исходника

```
\overload
```

<a id="sym-1694395"></a>

## boost::mpi::all_to_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 245 · prototype

```
void boost::mpi::all_to_all(const communicator & comm,const std::vector<T> & in_values,int n,std::vector<T> & out_values)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694459)

<a id="sym-1694396"></a>

## boost::mpi::all_to_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 253 · prototype

```
void boost::mpi::all_to_all(const communicator & comm,const T * in_values,int n,T * out_values)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694458)

<a id="sym-1694397"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 294 · prototype

```
void boost::mpi::broadcast(const communicator & comm,T & value,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694470)

Комментарий исходника

```
@brief Broadcast a value from a root process to all other
processes.

@c broadcast is a collective algorithm that transfers a value from
an arbitrary @p root process to every other process that is part of
the given communicator. The @c broadcast algorithm can transmit any
Serializable value, values that have associated MPI data types,
packed archives, skeletons, and the content of skeletons; see the
@c send primitive for communicators for a complete list. The type
@c T shall be the same for all processes that are a part of the
communicator @p comm, unless packed archives are being transferred:
with packed archives, the root sends a @c packed_oarchive or @c
packed_skeleton_oarchive whereas the other processes receive a
@c packed_iarchive or @c packed_skeleton_iarchve, respectively.

When the type @c T has an associated MPI data type, this routine
invokes @c MPI_Bcast to perform the broadcast.

  @param comm The communicator over which the broadcast will
  occur.

  @param value The value (or values, if @p n is provided) to be
  transmitted (if the rank of @p comm is equal to @p root) or
  received (if the rank of @p comm is not equal to @p root). When
  the @p value is a @c skeleton_proxy, only the skeleton of the
  object will be broadcast. In this case, the @p root will build a
  skeleton from the object help in the proxy and all of the
  non-roots will reshape the objects held in their proxies based on
  the skeleton sent from the root.

  @param n When supplied, the number of values that the pointer @p
  values points to, for broadcasting an array of values. The value
  of @p n must be the same for all processes in @p comm.

  @param root The rank/process ID of the process that will be
  transmitting the value.
```

<a id="sym-1694398"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 300 · prototype

```
void boost::mpi::broadcast(const communicator & comm,T * values,int n,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694471)

Комментарий исходника

```
\overload
```

<a id="sym-1694399"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 306 · prototype

```
void boost::mpi::broadcast(const communicator & comm,skeleton_proxy<T> & value,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694720)

Комментарий исходника

```
\overload
```

<a id="sym-1694400"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 313 · prototype

```
void boost::mpi::broadcast(const communicator & comm,const skeleton_proxy<T> & value,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694719)

<a id="sym-1694401"></a>

## boost::mpi::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 345 · prototype

```
void boost::mpi::gather(const communicator & comm,const T & in_value,std::vector<T> & out_values,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694478)

<a id="sym-1694402"></a>

## boost::mpi::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 353 · prototype

```
void boost::mpi::gather(const communicator & comm,const T & in_value,T * out_values,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694476)

<a id="sym-1694403"></a>

## boost::mpi::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 359 · prototype

```
void boost::mpi::gather(const communicator & comm,const T & in_value,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694477)

Комментарий исходника

```
\overload
```

<a id="sym-1694404"></a>

## boost::mpi::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 366 · prototype

```
void boost::mpi::gather(const communicator & comm,const T * in_values,int n,std::vector<T> & out_values,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694480)

<a id="sym-1694405"></a>

## boost::mpi::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 374 · prototype

```
void boost::mpi::gather(const communicator & comm,const T * in_values,int n,T * out_values,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694479)

<a id="sym-1694406"></a>

## boost::mpi::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 381 · prototype

```
void boost::mpi::gather(const communicator & comm,const T * in_values,int n,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694481)

Комментарий исходника

```
\overload
```

<a id="sym-1694407"></a>

## boost::mpi::gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 411 · prototype

```
void boost::mpi::gatherv(const communicator & comm,const std::vector<T> & in_values,T * out_values,const std::vector<int> & sizes,const std::vector<int> & displs,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694487)

<a id="sym-1694408"></a>

## boost::mpi::gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 420 · prototype

```
void boost::mpi::gatherv(const communicator & comm,const T * in_values,int in_size,T * out_values,const std::vector<int> & sizes,const std::vector<int> & displs,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694486)

<a id="sym-1694409"></a>

## boost::mpi::gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 428 · prototype

```
void boost::mpi::gatherv(const communicator & comm,const std::vector<T> & in_values,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694489)

Комментарий исходника

```
\overload
```

<a id="sym-1694410"></a>

## boost::mpi::gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 434 · prototype

```
void boost::mpi::gatherv(const communicator & comm,const T * in_values,int in_size,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694488)

Комментарий исходника

```
\overload
```

<a id="sym-1694411"></a>

## boost::mpi::gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 441 · prototype

```
void boost::mpi::gatherv(const communicator & comm,const T * in_values,int in_size,T * out_values,const std::vector<int> & sizes,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694490)

<a id="sym-1694412"></a>

## boost::mpi::gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 449 · prototype

```
void boost::mpi::gatherv(const communicator & comm,const std::vector<T> & in_values,T * out_values,const std::vector<int> & sizes,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694491)

<a id="sym-1694413"></a>

## boost::mpi::scatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 483 · prototype

```
void boost::mpi::scatter(const communicator & comm,const std::vector<T> & in_values,T & out_value,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694523)

<a id="sym-1694414"></a>

## boost::mpi::scatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 491 · prototype

```
void boost::mpi::scatter(const communicator & comm,const T * in_values,T & out_value,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694522)

<a id="sym-1694415"></a>

## boost::mpi::scatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 497 · prototype

```
void boost::mpi::scatter(const communicator & comm,T & out_value,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694524)

Комментарий исходника

```
\overload
```

<a id="sym-1694416"></a>

## boost::mpi::scatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 504 · prototype

```
void boost::mpi::scatter(const communicator & comm,const std::vector<T> & in_values,T * out_values,int n,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694526)

<a id="sym-1694417"></a>

## boost::mpi::scatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 512 · prototype

```
void boost::mpi::scatter(const communicator & comm,const T * in_values,T * out_values,int n,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694525)

<a id="sym-1694418"></a>

## boost::mpi::scatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 519 · prototype

```
void boost::mpi::scatter(const communicator & comm,T * out_values,int n,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694527)

Комментарий исходника

```
\overload
```

<a id="sym-1694419"></a>

## boost::mpi::scatterv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 551 · prototype

```
void boost::mpi::scatterv(const communicator & comm,const std::vector<T> & in_values,const std::vector<int> & sizes,const std::vector<int> & displs,T * out_values,int out_size,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694533)

<a id="sym-1694420"></a>

## boost::mpi::scatterv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 560 · prototype

```
void boost::mpi::scatterv(const communicator & comm,const T * in_values,const std::vector<int> & sizes,const std::vector<int> & displs,T * out_values,int out_size,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694532)

<a id="sym-1694421"></a>

## boost::mpi::scatterv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 568 · prototype

```
void boost::mpi::scatterv(const communicator & comm,T * out_values,int out_size,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694534)

Комментарий исходника

```
\overload
```

<a id="sym-1694422"></a>

## boost::mpi::scatterv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 575 · prototype

```
void boost::mpi::scatterv(const communicator & comm,const T * in_values,const std::vector<int> & sizes,T * out_values,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694535)

<a id="sym-1694423"></a>

## boost::mpi::scatterv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 583 · prototype

```
void boost::mpi::scatterv(const communicator & comm,const std::vector<T> & in_values,const std::vector<int> & sizes,T * out_values,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694536)

<a id="sym-1694424"></a>

## boost::mpi::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 639 · prototype

```
void boost::mpi::reduce(const communicator & comm,const T & in_value,T & out_value,Op op,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694506)

<a id="sym-1694425"></a>

## boost::mpi::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 646 · prototype

```
void boost::mpi::reduce(const communicator & comm,const T & in_value,Op op,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694507)

Комментарий исходника

```
\overload
```

<a id="sym-1694426"></a>

## boost::mpi::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 653 · prototype

```
void boost::mpi::reduce(const communicator & comm,const T * in_values,int n,T * out_values,Op op,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694502)

<a id="sym-1694427"></a>

## boost::mpi::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 661 · prototype

```
void boost::mpi::reduce(const communicator & comm,const T * in_values,int n,Op op,int root)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694503)

<a id="sym-1694428"></a>

## boost::mpi::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 713 · prototype

```
void boost::mpi::scan(const communicator & comm,const T & in_value,T & out_value,Op op)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694512)

<a id="sym-1694429"></a>

## boost::mpi::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 720 · prototype

```
T boost::mpi::scan(const communicator & comm,const T & in_value,Op op)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694514)

<a id="sym-1694430"></a>

## boost::mpi::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives.hpp, строка 727 · prototype

```
void boost::mpi::scan(const communicator & comm,const T * in_values,int n,T * out_values,Op op)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694513)

<a id="sym-1694431"></a>

## boost::mpi::detail::all_gather_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gather.hpp, строка 33 · function

```
void boost::mpi::detail::all_gather_impl(const communicator & comm,const T * in_values,int n,T * out_values,mpl::true_)
```

AST · строки 33–40

```
36 Объявляет — MPI_Datatype type = get_mpi_datatype<T>(*in_values);
37 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Allgather, (const_cast<T*>(in_values), n, type, out_values, n, type, comm))
```

<a id="sym-1694432"></a>

## boost::mpi::detail::all_gather_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gather.hpp, строка 47 · function

```
void boost::mpi::detail::all_gather_impl(const communicator & comm,const T * in_values,int n,T * out_values,int const * sizes,int const * skips,mpl::false_)
```

AST · строки 47–89

```
50 Объявляет — int nproc = comm.size();
53 Объявляет — packed_oarchive oa(comm);
54 Цикл — for (int i = 0; i < n; ++i)
55   Операция — oa << in_values[i]
57 Объявляет — std::vector<int> oasizes(nproc);
58 Объявляет — int oasize = oa.size();
59 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Allgather, (&oasize, 1, MPI_INT, c_data(oasizes), 1, MPI_INT, MPI_Comm(comm)))
67 Объявляет — std::vector<int> offsets(nproc);
68 Вызывает sizes2offsets(oasizes, offsets)
69 Объявляет — packed_iarchive::buffer_type recv_buffer(std::accumulate(oasizes.begin(), oasizes.end(), 0));
70 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Allgatherv, (const_cast<void*>(oa.address()), int(oa.size()), MPI_BYTE, c_data(recv_buffer), c_data(oasizes), c_data(offsets), MPI_BYTE, MPI_Comm(comm)))
74 Цикл — for (int src = 0; src < nproc; ++src)
75   Объявляет — int nb = sizes ? sizes[src] : n;
76   Объявляет — int skip = skips ? skips[src] : 0;
77   Вызывает std::advance(out_values, skip)
78   Если (src == comm.rank())
79     Цикл — for (int i = 0; i < nb; ++i)
80       Записывает в *out_values++ значение *in_values++
82   Иначе
83     Объявляет — packed_iarchive ia(comm, recv_buffer, boost::archive::no_header, offsets[src]);
84     Цикл — for (int i = 0; i < nb; ++i)
85       Операция — ia >> *out_values++
```

<a id="sym-1694433"></a>

## boost::mpi::detail::all_gather_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gather.hpp, строка 96 · function

```
void boost::mpi::detail::all_gather_impl(const communicator & comm,const T * in_values,int n,T * out_values,mpl::false_ isnt_mpi_type)
```

AST · строки 96–100

```
99 Вызывает all_gather_impl(comm, in_values, n, out_values, (int const*)0, (int const*)0, isnt_mpi_type)
```

<a id="sym-1694434"></a>

## boost::mpi::all_gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gather.hpp, строка 105 · function

```
void boost::mpi::all_gather(const communicator & comm,const T & in_value,T * out_values)
```

AST · строки 105–108

```
107 Вызывает detail::all_gather_impl(comm, &in_value, 1, out_values, is_mpi_datatype<T>())
```

<a id="sym-1694435"></a>

## boost::mpi::all_gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gather.hpp, строка 112 · function

```
void boost::mpi::all_gather(const communicator & comm,const T & in_value,std::vector<T> & out_values)
```

AST · строки 112–117

```
114 Объявляет — using detail::c_data;
115 Вызывает out_values.resize(comm.size())
116 Вызывает ::boost::mpi::all_gather(comm, in_value, c_data(out_values))
```

<a id="sym-1694436"></a>

## boost::mpi::all_gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gather.hpp, строка 121 · function

```
void boost::mpi::all_gather(const communicator & comm,const T * in_values,int n,T * out_values)
```

AST · строки 121–124

```
123 Вызывает detail::all_gather_impl(comm, in_values, n, out_values, is_mpi_datatype<T>())
```

<a id="sym-1694437"></a>

## boost::mpi::all_gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gather.hpp, строка 128 · function

```
void boost::mpi::all_gather(const communicator & comm,const T * in_values,int n,std::vector<T> & out_values)
```

AST · строки 128–133

```
130 Объявляет — using detail::c_data;
131 Вызывает out_values.resize(comm.size() * n)
132 Вызывает ::boost::mpi::all_gather(comm, in_values, n, c_data(out_values))
```

<a id="sym-1694438"></a>

## boost::mpi::detail::all_gatherv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gatherv.hpp, строка 35 · function

```
void boost::mpi::detail::all_gatherv_impl(const communicator & comm,const T * in_values,T * out_values,int const * sizes,int const * displs,mpl::true_)
```

AST · строки 35–49

```
39 Объявляет — scoped_array<int> new_offsets_mem(make_offsets(comm, sizes, displs, -1));
40 Если (new_offsets_mem)
40   Записывает в displs значение new_offsets_mem.get()
41 Объявляет — MPI_Datatype type = get_mpi_datatype<T>(*in_values);
42 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Allgatherv, (const_cast<T*>(in_values), sizes[comm.rank()], type, out_values, const_cast<int*>(sizes), const_cast<int*>(displs), type, comm))
```

<a id="sym-1694439"></a>

## boost::mpi::detail::all_gatherv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gatherv.hpp, строка 56 · function

```
void boost::mpi::detail::all_gatherv_impl(const communicator & comm,const T * in_values,T * out_values,int const * sizes,int const * displs,mpl::false_ isnt_mpi_type)
```

AST · строки 56–64

```
61 Объявляет — scoped_array<int> skipped(make_skipped_slots(comm, sizes, displs));
62 Вызывает all_gather_impl(comm, in_values, sizes[comm.rank()], out_values, sizes, skipped.get(), isnt_mpi_type)
```

<a id="sym-1694440"></a>

## boost::mpi::all_gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gatherv.hpp, строка 69 · function

```
void boost::mpi::all_gatherv(const communicator & comm,const T & in_value,T * out_values,const std::vector<int> & sizes)
```

AST · строки 69–76

```
72 Объявляет — using detail::c_data;
73 Вызывает assert(sizes.size() == comm.size())
74 Вызывает assert(sizes[comm.rank()] == 1)
75 Вызывает detail::all_gatherv_impl(comm, &in_value, out_values, c_data(sizes), 0, is_mpi_datatype<T>())
```

<a id="sym-1694441"></a>

## boost::mpi::all_gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gatherv.hpp, строка 80 · function

```
void boost::mpi::all_gatherv(const communicator & comm,const T * in_values,T * out_values,const std::vector<int> & sizes)
```

AST · строки 80–86

```
83 Объявляет — using detail::c_data;
84 Вызывает assert(int(sizes.size()) == comm.size())
85 Вызывает detail::all_gatherv_impl(comm, in_values, out_values, c_data(sizes), 0, is_mpi_datatype<T>())
```

<a id="sym-1694442"></a>

## boost::mpi::all_gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gatherv.hpp, строка 90 · function

```
void boost::mpi::all_gatherv(const communicator & comm,std::vector<T> const & in_values,std::vector<T> & out_values,const std::vector<int> & sizes)
```

AST · строки 90–98

```
93 Объявляет — using detail::c_data;
94 Вызывает assert(int(sizes.size()) == comm.size())
95 Вызывает assert(int(in_values.size()) == sizes[comm.rank()])
96 Вызывает out_values.resize(std::accumulate(sizes.begin(), sizes.end(), 0))
97 Вызывает ::boost::mpi::all_gatherv(comm, c_data(in_values), c_data(out_values), sizes)
```

<a id="sym-1694443"></a>

## boost::mpi::all_gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gatherv.hpp, строка 103 · function

```
void boost::mpi::all_gatherv(const communicator & comm,const T & in_value,T * out_values,const std::vector<int> & sizes,const std::vector<int> & displs)
```

AST · строки 103–111

```
106 Объявляет — using detail::c_data;
107 Вызывает assert(sizes.size() == comm.size())
108 Вызывает assert(displs.size() == comm.size())
109 Вызывает detail::all_gatherv_impl(comm, &in_value, 1, out_values, c_data(sizes), c_data(displs), is_mpi_datatype<T>())
```

<a id="sym-1694444"></a>

## boost::mpi::all_gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gatherv.hpp, строка 115 · function

```
void boost::mpi::all_gatherv(const communicator & comm,const T * in_values,T * out_values,const std::vector<int> & sizes,const std::vector<int> & displs)
```

AST · строки 115–123

```
118 Объявляет — using detail::c_data;
119 Вызывает assert(sizes.size() == comm.size())
120 Вызывает assert(displs.size() == comm.size())
121 Вызывает detail::all_gatherv_impl(comm, in_values, out_values, c_data(sizes), c_data(displs), is_mpi_datatype<T>())
```

<a id="sym-1694445"></a>

## boost::mpi::all_gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_gatherv.hpp, строка 127 · function

```
void boost::mpi::all_gatherv(const communicator & comm,std::vector<T> const & in_values,std::vector<T> & out_values,const std::vector<int> & sizes,const std::vector<int> & displs)
```

AST · строки 127–136

```
130 Объявляет — using detail::c_data;
131 Вызывает assert(sizes.size() == comm.size())
132 Вызывает assert(displs.size() == comm.size())
133 Вызывает assert(in_values.size() == sizes[comm.rank()])
134 Вызывает out_values.resize(std::accumulate(sizes.begin(), sizes.end(), 0))
135 Вызывает ::boost::mpi::all_gatherv(comm, c_data(in_values), c_data(out_values), sizes, displs)
```

<a id="sym-1694446"></a>

## boost::mpi::detail::all_reduce_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_reduce.hpp, строка 32 · function

```
void boost::mpi::detail::all_reduce_impl(const communicator & comm,const T * in_values,int n,T * out_values,Op,mpl::true_,mpl::true_)
```

AST · строки 32–40

```
36 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Allreduce, (const_cast<T*>(in_values), out_values, n, boost::mpi::get_mpi_datatype<T>(*in_values), (is_mpi_op<Op, T>::op()), comm))
```

<a id="sym-1694447"></a>

## boost::mpi::detail::all_reduce_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_reduce.hpp, строка 50 · function

```
void boost::mpi::detail::all_reduce_impl(const communicator & comm,const T * in_values,int n,T * out_values,Op,mpl::false_,mpl::true_)
```

AST · строки 50–59

```
54 Объявляет — user_op<Op, T> mpi_op;
55 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Allreduce, (const_cast<T*>(in_values), out_values, n, boost::mpi::get_mpi_datatype<T>(*in_values), mpi_op.get_mpi_op(), comm))
```

<a id="sym-1694448"></a>

## boost::mpi::detail::all_reduce_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_reduce.hpp, строка 69 · function

```
void boost::mpi::detail::all_reduce_impl(const communicator & comm,const T * in_values,int n,T * out_values,Op op,mpl::false_,mpl::false_)
```

AST · строки 69–85

```
73 Если (in_values == MPI_IN_PLACE)
79   Объявляет — std::vector<T> tmp_in( out_values, out_values + n);
80   Вызывает reduce(comm, detail::c_data(tmp_in), n, out_values, op, 0)
81 Иначе
82   Вызывает reduce(comm, in_values, n, out_values, op, 0)
84 Вызывает broadcast(comm, out_values, n, 0)
```

<a id="sym-1694449"></a>

## boost::mpi::all_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_reduce.hpp, строка 90 · function

```
void boost::mpi::all_reduce(const communicator & comm,const T * in_values,int n,T * out_values,Op op)
```

AST · строки 90–95

```
93 Вызывает detail::all_reduce_impl(comm, in_values, n, out_values, op, is_mpi_op<Op, T>(), is_mpi_datatype<T>())
```

<a id="sym-1694450"></a>

## boost::mpi::all_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_reduce.hpp, строка 99 · function

```
void boost::mpi::all_reduce(const communicator & comm,inplace_t<T * > inout_values,int n,Op op)
```

AST · строки 99–102

```
101 Вызывает all_reduce(comm, static_cast<const T*>(MPI_IN_PLACE), n, inout_values.buffer, op)
```

<a id="sym-1694451"></a>

## boost::mpi::all_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_reduce.hpp, строка 106 · function

```
void boost::mpi::all_reduce(const communicator & comm,inplace_t<T> inout_values,Op op)
```

AST · строки 106–109

```
108 Вызывает all_reduce(comm, static_cast<const T*>(MPI_IN_PLACE), 1, &(inout_values.buffer), op)
```

<a id="sym-1694452"></a>

## boost::mpi::all_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_reduce.hpp, строка 113 · function

```
void boost::mpi::all_reduce(const communicator & comm,const T & in_value,T & out_value,Op op)
```

AST · строки 113–117

```
115 Вызывает detail::all_reduce_impl(comm, &in_value, 1, &out_value, op, is_mpi_op<Op, T>(), is_mpi_datatype<T>())
```

<a id="sym-1694453"></a>

## boost::mpi::all_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_reduce.hpp, строка 120 · function

```
T boost::mpi::all_reduce(const communicator & comm,const T & in_value,Op op)
```

AST · строки 120–125

```
122 Объявляет — T result;
123 Вызывает ::boost::mpi::all_reduce(comm, in_value, result, op)
124 Возвращает result
```

<a id="sym-1694454"></a>

## boost::mpi::detail::all_to_all_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_to_all.hpp, строка 30 · function

```
void boost::mpi::detail::all_to_all_impl(const communicator & comm,const T * in_values,int n,T * out_values,mpl::true_)
```

AST · строки 30–37

```
33 Объявляет — MPI_Datatype type = get_mpi_datatype<T>(*in_values);
34 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Alltoall, (const_cast<T*>(in_values), n, type, out_values, n, type, comm))
```

<a id="sym-1694455"></a>

## boost::mpi::detail::all_to_all_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_to_all.hpp, строка 44 · function

```
void boost::mpi::detail::all_to_all_impl(const communicator & comm,const T * in_values,int n,T * out_values,mpl::false_)
```

AST · строки 44–112

```
47 Объявляет — int size = comm.size();
48 Объявляет — int rank = comm.rank();
51 Объявляет — std::vector<int> send_sizes(size);
54 Объявляет — std::vector<int> send_disps(size);
57 Объявляет — std::vector<char, allocator<char> > outgoing;
60 Цикл — for (int dest = 0; dest < size; ++dest)
62   Записывает в send_disps[dest] значение outgoing.size()
65   Если (dest != rank)
66     Объявляет — packed_oarchive oa(comm, outgoing);
67     Цикл — for (int i = 0; i < n; ++i)
68       Операция — oa << in_values[dest * n + i]
72   Записывает в send_sizes[dest] значение outgoing.size() - send_disps[dest]
76 Объявляет — std::vector<int> recv_sizes(size);
77 Вызывает all_to_all(comm, send_sizes, recv_sizes)
80 Объявляет — std::vector<int> recv_disps(size);
81 Объявляет — int sum = 0;
82 Цикл — for (int src = 0; src < size; ++src)
83   Записывает в recv_disps[src] значение sum
84   Обновляет sum операцией += с recv_sizes[src]
86 Объявляет — std::vector<char, allocator<char> > incoming(sum > 0? sum : 1);
89 Если (outgoing.empty())
90   Вызывает outgoing.push_back(0)
93 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Alltoallv, (detail::c_data(outgoing), detail::c_data(send_sizes), detail::c_data(send_disps), MPI_PACKED, detail::c_data(incoming), detail::c_data(recv_sizes), detail::c_data(recv_disps), MPI_PACKED, comm))
101 Цикл — for (int src = 0; src < size; ++src)
102   Если (src == rank)
103     Вызывает std::copy(in_values + src * n, in_values + (src + 1) * n, out_values + src * n)
105   Иначе
106     Объявляет — packed_iarchive ia(comm, incoming, boost::archive::no_header, recv_disps[src]);
108     Цикл — for (int i = 0; i < n; ++i)
109       Операция — ia >> out_values[src * n + i]
```

<a id="sym-1694456"></a>

## boost::mpi::all_to_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_to_all.hpp, строка 117 · function

```
void boost::mpi::all_to_all(const communicator & comm,const T * in_values,T * out_values)
```

AST · строки 117–120

```
119 Вызывает detail::all_to_all_impl(comm, in_values, 1, out_values, is_mpi_datatype<T>())
```

<a id="sym-1694457"></a>

## boost::mpi::all_to_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_to_all.hpp, строка 124 · function

```
void boost::mpi::all_to_all(const communicator & comm,const std::vector<T> & in_values,std::vector<T> & out_values)
```

AST · строки 124–130

```
127 Вызывает BOOST_ASSERT((int)in_values.size() == comm.size())
128 Вызывает out_values.resize(comm.size())
129 Вызывает ::boost::mpi::all_to_all(comm, detail::c_data(in_values), detail::c_data(out_values))
```

<a id="sym-1694458"></a>

## boost::mpi::all_to_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_to_all.hpp, строка 134 · function

```
void boost::mpi::all_to_all(const communicator & comm,const T * in_values,int n,T * out_values)
```

AST · строки 134–137

```
136 Вызывает detail::all_to_all_impl(comm, in_values, n, out_values, is_mpi_datatype<T>())
```

<a id="sym-1694459"></a>

## boost::mpi::all_to_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/all_to_all.hpp, строка 141 · function

```
void boost::mpi::all_to_all(const communicator & comm,const std::vector<T> & in_values,int n,std::vector<T> & out_values)
```

AST · строки 141–147

```
144 Вызывает BOOST_ASSERT((int)in_values.size() == comm.size() * n)
145 Вызывает out_values.resize(comm.size() * n)
146 Вызывает ::boost::mpi::all_to_all(comm, detail::c_data(in_values), n, detail::c_data(out_values))
```

<a id="sym-1694460"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/broadcast.hpp, строка 27 · prototype

```
BOOST_MPI_DECL void boost::mpi::broadcast(const communicator & comm,const packed_oarchive & oa,int root)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 799](symbols-1662.md#sym-1661736)

<a id="sym-1694461"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/broadcast.hpp, строка 36 · prototype

```
BOOST_MPI_DECL void boost::mpi::broadcast(const communicator & comm,packed_oarchive & oa,int root)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 799](symbols-1662.md#sym-1661736)

<a id="sym-1694462"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/broadcast.hpp, строка 44 · prototype

```
BOOST_MPI_DECL void boost::mpi::broadcast(const communicator & comm,packed_iarchive & ia,int root)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 799](symbols-1662.md#sym-1661736)

<a id="sym-1694463"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/broadcast.hpp, строка 52 · prototype

```
BOOST_MPI_DECL void boost::mpi::broadcast(const communicator & comm,const packed_skeleton_oarchive & oa,int root)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 799](symbols-1662.md#sym-1661736)

<a id="sym-1694464"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/broadcast.hpp, строка 61 · prototype

```
void boost::mpi::broadcast(const communicator & comm,packed_skeleton_oarchive & oa,int root)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 799](symbols-1662.md#sym-1661736)

<a id="sym-1694465"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/broadcast.hpp, строка 69 · prototype

```
void boost::mpi::broadcast(const communicator & comm,packed_skeleton_iarchive & ia,int root)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 799](symbols-1662.md#sym-1661736)

<a id="sym-1694466"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/broadcast.hpp, строка 76 · prototype

```
void boost::mpi::broadcast(const communicator & comm,content & c,int root)
```

Употребления имени в той же области · [строка 799](symbols-1662.md#sym-1661736)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694467"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/broadcast.hpp, строка 82 · prototype

```
void boost::mpi::broadcast(const communicator & comm,const content & c,int root)
```

Употребления имени в той же области · [строка 799](symbols-1662.md#sym-1661736)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694468"></a>

## boost::mpi::detail::broadcast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/broadcast.hpp, строка 93 · function

```
void boost::mpi::detail::broadcast_impl(const communicator & comm,T * values,int n,int root,mpl::true_)
```

AST · строки 93–100

```
96 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Bcast, (values, n, boost::mpi::get_mpi_datatype<T>(*values), root, MPI_Comm(comm)))
```

<a id="sym-1694469"></a>

## boost::mpi::detail::broadcast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/broadcast.hpp, строка 106 · function

```
void boost::mpi::detail::broadcast_impl(const communicator & comm,T * values,int n,int root,mpl::false_ non_mpi_datatype)
```

AST · строки 106–135

```
110 Если (comm.rank() == root)
111   Объявляет — packed_oarchive oa(comm);
112   Цикл — for (int i = 0; i < n; ++i)
113     Операция — oa << values[i]
115   Объявляет — std::size_t asize = oa.size();
116   Вызывает broadcast(comm, asize, root)
117   Объявляет — void const* aptr = oa.address();
118   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Bcast, (const_cast<void*>(aptr), asize, MPI_BYTE, root, MPI_Comm(comm)))
122 Иначе
123   Объявляет — packed_iarchive ia(comm);
124   Объявляет — std::size_t asize;
125   Вызывает broadcast(comm, asize, root)
126   Вызывает ia.resize(asize)
127   Объявляет — void* aptr = ia.address();
128   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Bcast, (aptr, asize, MPI_BYTE, root, MPI_Comm(comm)))
132   Цикл — for (int i = 0; i < n; ++i)
133     Операция — ia >> values[i]
```

<a id="sym-1694470"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/broadcast.hpp, строка 139 · function

```
void boost::mpi::broadcast(const communicator & comm,T & value,int root)
```

AST · строки 139–142

```
141 Вызывает detail::broadcast_impl(comm, &value, 1, root, is_mpi_datatype<T>())
```

<a id="sym-1694471"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/broadcast.hpp, строка 145 · function

```
void boost::mpi::broadcast(const communicator & comm,T * values,int n,int root)
```

AST · строки 145–148

```
147 Вызывает detail::broadcast_impl(comm, values, n, root, is_mpi_datatype<T>())
```

<a id="sym-1694472"></a>

## boost::mpi::detail::gather_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gather.hpp, строка 33 · function

```
void boost::mpi::detail::gather_impl(const communicator & comm,const T * in_values,int n,T * out_values,int root,mpl::true_)
```

AST · строки 33–40

```
36 Объявляет — MPI_Datatype type = get_mpi_datatype<T>(*in_values);
37 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Gather, (const_cast<T*>(in_values), n, type, out_values, n, type, root, comm))
```

<a id="sym-1694473"></a>

## boost::mpi::detail::gather_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gather.hpp, строка 46 · function

```
void boost::mpi::detail::gather_impl(const communicator & comm,const T * in_values,int n,int root,mpl::true_ is_mpi_type)
```

AST · строки 46–51

```
49 Вызывает assert(comm.rank() != root)
50 Вызывает gather_impl(comm, in_values, n, (T*)0, root, is_mpi_type)
```

<a id="sym-1694474"></a>

## boost::mpi::detail::gather_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gather.hpp, строка 58 · function

```
void boost::mpi::detail::gather_impl(const communicator & comm,const T * in_values,int n,T * out_values,int const * nslot,int const * nskip,int root,mpl::false_)
```

AST · строки 58–105

```
61 Объявляет — int nproc = comm.size();
64 Объявляет — packed_oarchive oa(comm);
65 Цикл — for (int i = 0; i < n; ++i)
66   Операция — oa << in_values[i]
68 Объявляет — bool is_root = comm.rank() == root;
69 Объявляет — std::vector<int> oasizes(is_root ? nproc : 0);
70 Объявляет — int oasize = oa.size();
71 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Gather, (&oasize, 1, MPI_INT, c_data(oasizes), 1, MPI_INT, root, MPI_Comm(comm)))
79 Объявляет — std::vector<int> offsets;
80 Если (is_root)
80   Вызывает sizes2offsets(oasizes, offsets)
81 Объявляет — packed_iarchive::buffer_type recv_buffer(is_root ? std::accumulate(oasizes.begin(), oasizes.end(), 0) : 0);
82 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Gatherv, (const_cast<void*>(oa.address()), int(oa.size()), MPI_BYTE, c_data(recv_buffer), c_data(oasizes), c_data(offsets), MPI_BYTE, root, MPI_Comm(comm)))
86 Если (is_root)
87   Цикл — for (int src = 0; src < nproc; ++src)
89     Объявляет — int nb = nslot ? nslot[src] : n;
90     Объявляет — int skip = nskip ? nskip[src] : 0;
91     Вызывает std::advance(out_values, skip)
92     Если (src == root)
93       Вызывает BOOST_ASSERT(nb == n)
94       Цикл — for (int i = 0; i < nb; ++i)
95         Записывает в *out_values++ значение *in_values++
97     Иначе
98       Объявляет — packed_iarchive ia(comm, recv_buffer, boost::archive::no_header, offsets[src]);
99       Цикл — for (int i = 0; i < nb; ++i)
100         Операция — ia >> *out_values++
```

<a id="sym-1694475"></a>

## boost::mpi::detail::gather_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gather.hpp, строка 112 · function

```
void boost::mpi::detail::gather_impl(const communicator & comm,const T * in_values,int n,T * out_values,int root,mpl::false_ is_mpi_type)
```

AST · строки 112–116

```
115 Вызывает gather_impl(comm, in_values, n, out_values, (int const*)0, (int const*)0, root, is_mpi_type)
```

<a id="sym-1694476"></a>

## boost::mpi::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gather.hpp, строка 121 · function

```
void boost::mpi::gather(const communicator & comm,const T & in_value,T * out_values,int root)
```

AST · строки 121–125

```
123 Вызывает BOOST_ASSERT(out_values || (comm.rank() != root))
124 Вызывает detail::gather_impl(comm, &in_value, 1, out_values, root, is_mpi_datatype<T>())
```

<a id="sym-1694477"></a>

## boost::mpi::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gather.hpp, строка 128 · function

```
void boost::mpi::gather(const communicator & comm,const T & in_value,int root)
```

AST · строки 128–132

```
130 Вызывает BOOST_ASSERT(comm.rank() != root)
131 Вызывает detail::gather_impl(comm, &in_value, 1, (T*)0, root, is_mpi_datatype<T>())
```

<a id="sym-1694478"></a>

## boost::mpi::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gather.hpp, строка 136 · function

```
void boost::mpi::gather(const communicator & comm,const T & in_value,std::vector<T> & out_values,int root)
```

AST · строки 136–144

```
139 Объявляет — using detail::c_data;
140 Если (comm.rank() == root)
141   Вызывает out_values.resize(comm.size())
143 Вызывает ::boost::mpi::gather(comm, in_value, c_data(out_values), root)
```

<a id="sym-1694479"></a>

## boost::mpi::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gather.hpp, строка 148 · function

```
void boost::mpi::gather(const communicator & comm,const T * in_values,int n,T * out_values,int root)
```

AST · строки 148–153

```
151 Вызывает detail::gather_impl(comm, in_values, n, out_values, root, is_mpi_datatype<T>())
```

<a id="sym-1694480"></a>

## boost::mpi::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gather.hpp, строка 157 · function

```
void boost::mpi::gather(const communicator & comm,const T * in_values,int n,std::vector<T> & out_values,int root)
```

AST · строки 157–164

```
160 Если (comm.rank() == root)
161   Вызывает out_values.resize(comm.size() * n)
163 Вызывает ::boost::mpi::gather(comm, in_values, n, out_values.data(), root)
```

<a id="sym-1694481"></a>

## boost::mpi::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gather.hpp, строка 167 · function

```
void boost::mpi::gather(const communicator & comm,const T * in_values,int n,int root)
```

AST · строки 167–171

```
169 Вызывает BOOST_ASSERT(comm.rank() != root)
170 Вызывает detail::gather_impl(comm, in_values, n, root, is_mpi_datatype<T>())
```

<a id="sym-1694482"></a>

## boost::mpi::detail::gatherv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gatherv.hpp, строка 31 · function

```
void boost::mpi::detail::gatherv_impl(const communicator & comm,const T * in_values,int in_size,T * out_values,const int * sizes,const int * displs,int root,mpl::true_)
```

AST · строки 31–39

```
34 Объявляет — MPI_Datatype type = get_mpi_datatype<T>(*in_values);
35 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Gatherv, (const_cast<T*>(in_values), in_size, type, out_values, const_cast<int*>(sizes), const_cast<int*>(displs), type, root, comm))
```

<a id="sym-1694483"></a>

## boost::mpi::detail::gatherv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gatherv.hpp, строка 45 · function

```
void boost::mpi::detail::gatherv_impl(const communicator & comm,const T * in_values,int in_size,int root,mpl::true_)
```

AST · строки 45–52

```
48 Объявляет — MPI_Datatype type = get_mpi_datatype<T>(*in_values);
49 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Gatherv, (const_cast<T*>(in_values), in_size, type, 0, 0, 0, type, root, comm))
```

<a id="sym-1694484"></a>

## boost::mpi::detail::gatherv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gatherv.hpp, строка 61 · function

```
void boost::mpi::detail::gatherv_impl(const communicator & comm,const T * in_values,int in_size,T * out_values,const int * sizes,const int * displs,int root,mpl::false_)
```

AST · строки 61–67

```
65 Объявляет — scoped_array<int> skipped(make_skipped_slots(comm, sizes, displs, root));
66 Вызывает gather_impl(comm, in_values, in_size, out_values, sizes, skipped.get(), root, mpl::false_())
```

<a id="sym-1694485"></a>

## boost::mpi::detail::gatherv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gatherv.hpp, строка 74 · function

```
void boost::mpi::detail::gatherv_impl(const communicator & comm,const T * in_values,int in_size,int root,mpl::false_)
```

AST · строки 74–79

```
77 Вызывает gather_impl(comm, in_values, in_size, (T*)0,(int const*)0,(int const*)0, root, mpl::false_())
```

<a id="sym-1694486"></a>

## boost::mpi::gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gatherv.hpp, строка 84 · function

```
void boost::mpi::gatherv(const communicator & comm,const T * in_values,int in_size,T * out_values,const std::vector<int> & sizes,const std::vector<int> & displs,int root)
```

AST · строки 84–94

```
88 Если (comm.rank() == root)
89   Вызывает detail::gatherv_impl(comm, in_values, in_size, out_values, detail::c_data(sizes), detail::c_data(displs), root, is_mpi_datatype<T>())
92 Иначе
93   Вызывает detail::gatherv_impl(comm, in_values, in_size, root, is_mpi_datatype<T>())
```

<a id="sym-1694487"></a>

## boost::mpi::gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gatherv.hpp, строка 98 · function

```
void boost::mpi::gatherv(const communicator & comm,const std::vector<T> & in_values,T * out_values,const std::vector<int> & sizes,const std::vector<int> & displs,int root)
```

AST · строки 98–103

```
102 Вызывает ::boost::mpi::gatherv(comm, detail::c_data(in_values), in_values.size(), out_values, sizes, displs, root)
```

<a id="sym-1694488"></a>

## boost::mpi::gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gatherv.hpp, строка 106 · function

```
void boost::mpi::gatherv(const communicator & comm,const T * in_values,int in_size,int root)
```

AST · строки 106–110

```
108 Вызывает BOOST_ASSERT(comm.rank() != root)
109 Вызывает detail::gatherv_impl(comm, in_values, in_size, root, is_mpi_datatype<T>())
```

<a id="sym-1694489"></a>

## boost::mpi::gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gatherv.hpp, строка 113 · function

```
void boost::mpi::gatherv(const communicator & comm,const std::vector<T> & in_values,int root)
```

AST · строки 113–117

```
115 Вызывает BOOST_ASSERT(comm.rank() != root)
116 Вызывает detail::gatherv_impl(comm, detail::c_data(in_values), in_values.size(), root, is_mpi_datatype<T>())
```

<a id="sym-1694490"></a>

## boost::mpi::gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gatherv.hpp, строка 124 · function

```
void boost::mpi::gatherv(const communicator & comm,const T * in_values,int in_size,T * out_values,const std::vector<int> & sizes,int root)
```

AST · строки 124–135

```
127 Объявляет — int nprocs = comm.size();
129 Объявляет — std::vector<int> displs( nprocs );
130 Цикл — for (int rank = 0, aux = 0; rank < nprocs; ++rank)
131   Записывает в displs[rank] значение aux
132   Обновляет aux операцией += с sizes[rank]
134 Вызывает ::boost::mpi::gatherv(comm, in_values, in_size, out_values, sizes, displs, root)
```

<a id="sym-1694491"></a>

## boost::mpi::gatherv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/gatherv.hpp, строка 139 · function

```
void boost::mpi::gatherv(const communicator & comm,const std::vector<T> & in_values,T * out_values,const std::vector<int> & sizes,int root)
```

AST · строки 139–143

```
142 Вызывает ::boost::mpi::gatherv(comm, detail::c_data(in_values), in_values.size(), out_values, sizes, root)
```

<a id="sym-1694492"></a>

## boost::mpi::detail::reduce_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 48 · function

```
void boost::mpi::detail::reduce_impl(const communicator & comm,const T * in_values,int n,T * out_values,Op,int root,mpl::true_,mpl::true_)
```

AST · строки 48–56

```
52 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Reduce, (const_cast<T*>(in_values), out_values, n, boost::mpi::get_mpi_datatype<T>(*in_values), (is_mpi_op<Op, T>::op()), root, comm))
```

<a id="sym-1694493"></a>

## boost::mpi::detail::reduce_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 62 · function

```
void boost::mpi::detail::reduce_impl(const communicator & comm,const T * in_values,int n,Op,int root,mpl::true_,mpl::true_)
```

AST · строки 62–69

```
65 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Reduce, (const_cast<T*>(in_values), 0, n, boost::mpi::get_mpi_datatype<T>(*in_values), (is_mpi_op<Op, T>::op()), root, comm))
```

<a id="sym-1694494"></a>

## boost::mpi::detail::reduce_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 80 · function

```
void boost::mpi::detail::reduce_impl(const communicator & comm,const T * in_values,int n,T * out_values,Op op,int root,mpl::false_,mpl::true_)
```

AST · строки 80–89

```
84 Объявляет — user_op<Op, T> mpi_op;
85 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Reduce, (const_cast<T*>(in_values), out_values, n, boost::mpi::get_mpi_datatype<T>(*in_values), mpi_op.get_mpi_op(), root, comm))
```

<a id="sym-1694495"></a>

## boost::mpi::detail::reduce_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 96 · function

```
void boost::mpi::detail::reduce_impl(const communicator & comm,const T * in_values,int n,Op op,int root,mpl::false_,mpl::true_)
```

AST · строки 96–104

```
99 Объявляет — user_op<Op, T> mpi_op;
100 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Reduce, (const_cast<T*>(in_values), 0, n, boost::mpi::get_mpi_datatype<T>(*in_values), mpi_op.get_mpi_op(), root, comm))
```

<a id="sym-1694496"></a>

## boost::mpi::detail::tree_reduce_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 113 · function

```
void boost::mpi::detail::tree_reduce_impl(const communicator & comm,const T * in_values,int n,T * out_values,Op op,int root,mpl::true_)
```

AST · строки 113–150

```
117 Вызывает std::copy(in_values, in_values + n, out_values)
119 Объявляет — int size = comm.size();
120 Объявляет — int rank = comm.rank();
123 Объявляет — detail::computation_tree tree(rank, size, root);
125 Объявляет — int tag = environment::collectives_tag();
127 Объявляет — MPI_Status status;
128 Объявляет — int children = 0;
129 Цикл — for (int child = tree.child_begin(); children < tree.branching_factor() && child != root; ++children, child = (child + 1) % size)
133   Объявляет — packed_iarchive ia(comm);
134   Вызывает detail::packed_archive_recv(comm, child, tag, ia, status)
136   Объявляет — T incoming;
137   Цикл — for (int i = 0; i < n; ++i)
138     Операция — ia >> incoming
139     Записывает в out_values[i] значение op(out_values[i], incoming)
144 Если (tree.parent() != rank)
145   Объявляет — packed_oarchive oa(comm);
146   Цикл — for (int i = 0; i < n; ++i)
147     Операция — oa << out_values[i]
148   Вызывает detail::packed_archive_send(comm, tree.parent(), tag, oa)
```

<a id="sym-1694497"></a>

## boost::mpi::detail::tree_reduce_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 155 · function

```
void boost::mpi::detail::tree_reduce_impl(const communicator & comm,const T * in_values,int n,Op op,int root,mpl::true_)
```

AST · строки 155–161

```
158 Объявляет — scoped_array<T> results(new T[n]);
159 Вызывает detail::tree_reduce_impl(comm, in_values, n, results.get(), op, root, mpl::true_())
```

<a id="sym-1694498"></a>

## boost::mpi::detail::tree_reduce_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 166 · function

```
void boost::mpi::detail::tree_reduce_impl(const communicator & comm,const T * in_values,int n,T * out_values,Op op,int root,mpl::false_)
```

AST · строки 166–202

```
170 Объявляет — int tag = environment::collectives_tag();
172 Объявляет — int left_child = root / 2;
173 Объявляет — int right_child = (root + comm.size()) / 2;
175 Объявляет — MPI_Status status;
176 Если (left_child != root)
179   Объявляет — packed_iarchive ia(comm);
180   Вызывает detail::packed_archive_recv(comm, left_child, tag, ia, status)
181   Объявляет — T incoming;
182   Цикл — for (int i = 0; i < n; ++i)
183     Операция — ia >> incoming
184     Записывает в out_values[i] значение op(incoming, in_values[i])
186 Иначе
188   Вызывает std::copy(in_values, in_values + n, out_values)
191 Если (right_child != root)
194   Объявляет — packed_iarchive ia(comm);
195   Вызывает detail::packed_archive_recv(comm, right_child, tag, ia, status)
196   Объявляет — T incoming;
197   Цикл — for (int i = 0; i < n; ++i)
198     Операция — ia >> incoming
199     Записывает в out_values[i] значение op(out_values[i], incoming)
```

<a id="sym-1694499"></a>

## boost::mpi::detail::tree_reduce_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 207 · function

```
void boost::mpi::detail::tree_reduce_impl(const communicator & comm,const T * in_values,int n,Op op,int root,mpl::false_)
```

AST · строки 207–281

```
210 Объявляет — int size = comm.size();
211 Объявляет — int rank = comm.rank();
213 Объявляет — int tag = environment::collectives_tag();
217 Объявляет — int grandparent = root;
218 Объявляет — int parent = root;
219 Объявляет — int left_bound = 0;
220 Объявляет — int right_bound = size;
221 Объявляет — int left_child, right_child;
222 Тело цикла — do
223   Записывает в left_child значение (left_bound + parent) / 2
224   Записывает в right_child значение (parent + right_bound) / 2
226   Если (rank < parent)
228     Записывает в grandparent значение parent
229     Записывает в right_bound значение parent
230     Записывает в parent значение left_child
231   Иначе
231     Если (rank > parent)
233       Записывает в grandparent значение parent
234       Записывает в left_bound значение parent + 1
235       Записывает в parent значение right_child
236     Иначе
238       Выходит из ближайшего цикла или switch — break;
222 Условие продолжения — (true)
245 Записывает в parent значение grandparent
247 Объявляет — MPI_Status status;
248 Объявляет — scoped_array<T> out_values(new T[n]);
249 Если (left_child != rank)
252   Объявляет — packed_iarchive ia(comm);
253   Вызывает detail::packed_archive_recv(comm, left_child, tag, ia, status)
254   Объявляет — T incoming;
255   Цикл — for (int i = 0; i < n; ++i)
256     Операция — ia >> incoming
257     Записывает в out_values[i] значение op(incoming, in_values[i])
259 Иначе
261   Вызывает std::copy(in_values, in_values + n, out_values.get())
264 Если (right_child != rank)
267   Объявляет — packed_iarchive ia(comm);
268   Вызывает detail::packed_archive_recv(comm, right_child, tag, ia, status)
269   Объявляет — T incoming;
270   Цикл — for (int i = 0; i < n; ++i)
271     Операция — ia >> incoming
272     Записывает в out_values[i] значение op(out_values[i], incoming)
277 Объявляет — packed_oarchive oa(comm);
278 Цикл — for (int i = 0; i < n; ++i)
279   Операция — oa << out_values[i]
280 Вызывает detail::packed_archive_send(comm, parent, tag, oa)
```

<a id="sym-1694500"></a>

## boost::mpi::detail::reduce_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 288 · function

```
void boost::mpi::detail::reduce_impl(const communicator & comm,const T * in_values,int n,T * out_values,Op op,int root,mpl::false_,mpl::false_)
```

AST · строки 288–294

```
292 Вызывает detail::tree_reduce_impl(comm, in_values, n, out_values, op, root, is_commutative<Op, T>())
```

<a id="sym-1694501"></a>

## boost::mpi::detail::reduce_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 301 · function

```
void boost::mpi::detail::reduce_impl(const communicator & comm,const T * in_values,int n,Op op,int root,mpl::false_,mpl::false_)
```

AST · строки 301–307

```
305 Вызывает detail::tree_reduce_impl(comm, in_values, n, op, root, is_commutative<Op, T>())
```

<a id="sym-1694502"></a>

## boost::mpi::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 312 · function

```
void boost::mpi::reduce(const communicator & comm,const T * in_values,int n,T * out_values,Op op,int root)
```

AST · строки 312–321

```
315 Если (comm.rank() == root)
316   Вызывает detail::reduce_impl(comm, in_values, n, out_values, op, root, is_mpi_op<Op, T>(), is_mpi_datatype<T>())
318 Иначе
319   Вызывает detail::reduce_impl(comm, in_values, n, op, root, is_mpi_op<Op, T>(), is_mpi_datatype<T>())
```

<a id="sym-1694503"></a>

## boost::mpi::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 325 · function

```
void boost::mpi::reduce(const communicator & comm,const T * in_values,int n,Op op,int root)
```

AST · строки 325–331

```
327 Вызывает BOOST_ASSERT(comm.rank() != root)
329 Вызывает detail::reduce_impl(comm, in_values, n, op, root, is_mpi_op<Op, T>(), is_mpi_datatype<T>())
```

<a id="sym-1694504"></a>

## boost::mpi::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 335 · function

```
void boost::mpi::reduce(const communicator & comm,std::vector<T> const & in_values,Op op,int root)
```

AST · строки 335–339

```
338 Вызывает reduce(comm, detail::c_data(in_values), in_values.size(), op, root)
```

<a id="sym-1694505"></a>

## boost::mpi::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 343 · function

```
void boost::mpi::reduce(const communicator & comm,std::vector<T> const & in_values,std::vector<T> & out_values,Op op,int root)
```

AST · строки 343–349

```
346 Если (root == comm.rank())
346   Вызывает out_values.resize(in_values.size())
347 Вызывает reduce(comm, detail::c_data(in_values), in_values.size(), detail::c_data(out_values), op, root)
```

<a id="sym-1694506"></a>

## boost::mpi::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 354 · function

```
void boost::mpi::reduce(const communicator & comm,const T & in_value,T & out_value,Op op,int root)
```

AST · строки 354–363

```
357 Если (comm.rank() == root)
358   Вызывает detail::reduce_impl(comm, &in_value, 1, &out_value, op, root, is_mpi_op<Op, T>(), is_mpi_datatype<T>())
360 Иначе
361   Вызывает detail::reduce_impl(comm, &in_value, 1, op, root, is_mpi_op<Op, T>(), is_mpi_datatype<T>())
```

<a id="sym-1694507"></a>

## boost::mpi::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/reduce.hpp, строка 366 · function

```
void boost::mpi::reduce(const communicator & comm,const T & in_value,Op op,int root)
```

AST · строки 366–372

```
368 Вызывает BOOST_ASSERT(comm.rank() != root)
370 Вызывает detail::reduce_impl(comm, &in_value, 1, op, root, is_mpi_op<Op, T>(), is_mpi_datatype<T>())
```

<a id="sym-1694508"></a>

## boost::mpi::detail::scan_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scan.hpp, строка 49 · function

```
void boost::mpi::detail::scan_impl(const communicator & comm,const T * in_values,int n,T * out_values,Op,mpl::true_,mpl::true_)
```

AST · строки 49–56

```
52 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Scan, (const_cast<T*>(in_values), out_values, n, boost::mpi::get_mpi_datatype<T>(*in_values), (is_mpi_op<Op, T>::op()), comm))
```

<a id="sym-1694509"></a>

## boost::mpi::detail::scan_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scan.hpp, строка 67 · function

```
void boost::mpi::detail::scan_impl(const communicator & comm,const T * in_values,int n,T * out_values,Op op,mpl::false_,mpl::true_)
```

AST · строки 67–75

```
70 Объявляет — user_op<Op, T> mpi_op;
71 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Scan, (const_cast<T*>(in_values), out_values, n, boost::mpi::get_mpi_datatype<T>(*in_values), mpi_op.get_mpi_op(), comm))
```

<a id="sym-1694510"></a>

## boost::mpi::detail::upper_lower_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scan.hpp, строка 83 · function

```
void boost::mpi::detail::upper_lower_scan(const communicator & comm,const T * in_values,int n,T * out_values,Op & op,int lower,int upper)
```

AST · строки 83–125

```
86 Объявляет — int tag = environment::collectives_tag();
87 Объявляет — int rank = comm.rank();
89 Если (lower + 1 == upper)
90   Вызывает std::copy(in_values, in_values + n, out_values)
91 Иначе
92   Объявляет — int middle = (lower + upper) / 2;
94   Если (rank < middle)
96     Вызывает upper_lower_scan(comm, in_values, n, out_values, op, lower, middle)
100     Если (rank == middle - 1)
101       Объявляет — packed_oarchive oa(comm);
102       Цикл — for (int i = 0; i < n; ++i)
103         Операция — oa << out_values[i]
105       Цикл — for (int p = middle; p < upper; ++p)
106         Вызывает comm.send(p, tag, oa)
108   Иначе
110     Вызывает upper_lower_scan(comm, in_values, n, out_values, op, middle, upper)
113     Объявляет — packed_iarchive ia(comm);
114     Вызывает comm.recv(middle - 1, tag, ia)
117     Объявляет — T left_value;
118     Цикл — for (int i = 0; i < n; ++i)
120       Операция — ia >> left_value
121       Записывает в out_values[i] значение op(left_value, out_values[i])
```

<a id="sym-1694511"></a>

## boost::mpi::detail::scan_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scan.hpp, строка 132 · function

```
void boost::mpi::detail::scan_impl(const communicator & comm,const T * in_values,int n,T * out_values,Op op,mpl::false_,mpl::false_)
```

AST · строки 132–136

```
135 Вызывает upper_lower_scan(comm, in_values, n, out_values, op, 0, comm.size())
```

<a id="sym-1694512"></a>

## boost::mpi::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scan.hpp, строка 142 · function

```
void boost::mpi::scan(const communicator & comm,const T & in_value,T & out_value,Op op)
```

AST · строки 142–146

```
144 Вызывает detail::scan_impl(comm, &in_value, 1, &out_value, op, is_mpi_op<Op, T>(), is_mpi_datatype<T>())
```

<a id="sym-1694513"></a>

## boost::mpi::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scan.hpp, строка 150 · function

```
void boost::mpi::scan(const communicator & comm,const T * in_values,int n,T * out_values,Op op)
```

AST · строки 150–154

```
152 Вызывает detail::scan_impl(comm, in_values, n, out_values, op, is_mpi_op<Op, T>(), is_mpi_datatype<T>())
```

<a id="sym-1694514"></a>

## boost::mpi::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scan.hpp, строка 158 · function

```
T boost::mpi::scan(const communicator & comm,const T & in_value,Op op)
```

AST · строки 158–164

```
160 Объявляет — T out_value;
161 Вызывает detail::scan_impl(comm, &in_value, 1, &out_value, op, is_mpi_op<Op, T>(), is_mpi_datatype<T>())
163 Возвращает out_value
```

<a id="sym-1694515"></a>

## boost::mpi::detail::scatter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatter.hpp, строка 30 · function

```
void boost::mpi::detail::scatter_impl(const communicator & comm,const T * in_values,T * out_values,int n,int root,mpl::true_)
```

AST · строки 30–37

```
33 Объявляет — MPI_Datatype type = get_mpi_datatype<T>(*in_values);
34 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Scatter, (const_cast<T*>(in_values), n, type, out_values, n, type, root, comm))
```

<a id="sym-1694516"></a>

## boost::mpi::detail::scatter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatter.hpp, строка 43 · function

```
void boost::mpi::detail::scatter_impl(const communicator & comm,T * out_values,int n,int root,mpl::true_)
```

AST · строки 43–51

```
46 Объявляет — MPI_Datatype type = get_mpi_datatype<T>(*out_values);
47 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Scatter, (0, n, type, out_values, n, type, root, comm))
```

<a id="sym-1694517"></a>

## boost::mpi::detail::fill_scatter_sendbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatter.hpp, строка 62 · function

```
void boost::mpi::detail::fill_scatter_sendbuf(const communicator & comm,T const * values,int const * nslots,int const * skipped_slots,packed_oarchive::buffer_type & sendbuf,std::vector<int> & archsizes)
```

AST · строки 62–82

```
65 Объявляет — int nproc = comm.size();
66 Вызывает archsizes.resize(nproc)
68 Цикл — for (int dest = 0; dest < nproc; ++dest)
69   Если (skipped_slots)
70     Цикл — for(int k= 0; k < skipped_slots[dest]; ++k)
70       Операция — ++values
72   Объявляет — packed_oarchive procarchive(comm);
73   Цикл — for (int i = 0; i < nslots[dest]; ++i)
74     Операция — procarchive << *values++
76   Объявляет — int archsize = procarchive.size();
77   Вызывает sendbuf.resize(sendbuf.size() + archsize)
78   Записывает в archsizes[dest] значение archsize
79   Объявляет — char const* aptr = static_cast<char const*>(procarchive.address());
80   Вызывает std::copy(aptr, aptr+archsize, sendbuf.end()-archsize)
```

<a id="sym-1694518"></a>

## boost::mpi::detail::non_const_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatter.hpp, строка 86 · function

```
T * boost::mpi::detail::non_const_data(std::vector<T,A> const & v)
```

AST · строки 86–89

```
87 Объявляет — using detail::c_data;
88 Возвращает const_cast<T*>(c_data(v))
```

<a id="sym-1694519"></a>

## boost::mpi::detail::dispatch_scatter_sendbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatter.hpp, строка 96 · function

```
void boost::mpi::detail::dispatch_scatter_sendbuf(const communicator & comm,packed_oarchive::buffer_type const & sendbuf,std::vector<int> const & archsizes,T const * in_values,T * out_values,int n,int root)
```

AST · строки 96–127

```
101 Объявляет — int myarchsize;
102 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Scatter, (non_const_data(archsizes), 1, MPI_INT, &myarchsize, 1, MPI_INT, root, comm))
105 Объявляет — std::vector<int> offsets;
106 Если (root == comm.rank())
107   Вызывает sizes2offsets(archsizes, offsets)
110 Объявляет — packed_iarchive::buffer_type recvbuf;
111 Вызывает recvbuf.resize(myarchsize)
112 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Scatterv, (non_const_data(sendbuf), non_const_data(archsizes), c_data(offsets), MPI_BYTE, c_data(recvbuf), recvbuf.size(), MPI_BYTE, root, MPI_Comm(comm)))
117 Если ( in_values != 0 && root == comm.rank())
119   Вызывает std::copy(in_values + root * n, in_values + (root + 1) * n, out_values)
120 Иначе
122   Объявляет — packed_iarchive iarchv(comm, recvbuf);
123   Цикл — for (int i = 0; i < n; ++i)
124     Операция — iarchv >> out_values[i]
```

<a id="sym-1694520"></a>

## boost::mpi::detail::scatter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatter.hpp, строка 133 · function

```
void boost::mpi::detail::scatter_impl(const communicator & comm,const T * in_values,T * out_values,int n,int root,mpl::false_)
```

AST · строки 133–144

```
136 Объявляет — packed_oarchive::buffer_type sendbuf;
137 Объявляет — std::vector<int> archsizes;
139 Если (root == comm.rank())
140   Объявляет — std::vector<int> nslots(comm.size(), n);
141   Вызывает fill_scatter_sendbuf(comm, in_values, c_data(nslots), (int const*)0, sendbuf, archsizes)
143 Вызывает dispatch_scatter_sendbuf(comm, sendbuf, archsizes, in_values, out_values, n, root)
```

<a id="sym-1694521"></a>

## boost::mpi::detail::scatter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatter.hpp, строка 148 · function

```
void boost::mpi::detail::scatter_impl(const communicator & comm,T * out_values,int n,int root,mpl::false_ is_mpi_type)
```

AST · строки 148–152

```
151 Вызывает scatter_impl(comm, (T const*)0, out_values, n, root, is_mpi_type)
```

<a id="sym-1694522"></a>

## boost::mpi::scatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatter.hpp, строка 157 · function

```
void boost::mpi::scatter(const communicator & comm,const T * in_values,T & out_value,int root)
```

AST · строки 157–160

```
159 Вызывает detail::scatter_impl(comm, in_values, &out_value, 1, root, is_mpi_datatype<T>())
```

<a id="sym-1694523"></a>

## boost::mpi::scatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatter.hpp, строка 164 · function

```
void boost::mpi::scatter(const communicator & comm,const std::vector<T> & in_values,T & out_value,int root)
```

AST · строки 164–169

```
167 Объявляет — using detail::c_data;
168 Вызывает ::boost::mpi::scatter<T>(comm, c_data(in_values), out_value, root)
```

<a id="sym-1694524"></a>

## boost::mpi::scatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatter.hpp, строка 172 · function

```
void boost::mpi::scatter(const communicator & comm,T & out_value,int root)
```

AST · строки 172–176

```
174 Вызывает BOOST_ASSERT(comm.rank() != root)
175 Вызывает detail::scatter_impl(comm, &out_value, 1, root, is_mpi_datatype<T>())
```

<a id="sym-1694525"></a>

## boost::mpi::scatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatter.hpp, строка 180 · function

```
void boost::mpi::scatter(const communicator & comm,const T * in_values,T * out_values,int n,int root)
```

AST · строки 180–184

```
183 Вызывает detail::scatter_impl(comm, in_values, out_values, n, root, is_mpi_datatype<T>())
```

<a id="sym-1694526"></a>

## boost::mpi::scatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatter.hpp, строка 188 · function

```
void boost::mpi::scatter(const communicator & comm,const std::vector<T> & in_values,T * out_values,int n,int root)
```

AST · строки 188–192

```
191 Вызывает ::boost::mpi::scatter(comm, detail::c_data(in_values), out_values, n, root)
```

<a id="sym-1694527"></a>

## boost::mpi::scatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatter.hpp, строка 195 · function

```
void boost::mpi::scatter(const communicator & comm,T * out_values,int n,int root)
```

AST · строки 195–199

```
197 Вызывает BOOST_ASSERT(comm.rank() != root)
198 Вызывает detail::scatter_impl(comm, out_values, n, root, is_mpi_datatype<T>())
```

<a id="sym-1694528"></a>

## boost::mpi::detail::scatterv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatterv.hpp, строка 28 · function

```
void boost::mpi::detail::scatterv_impl(const communicator & comm,const T * in_values,T * out_values,int out_size,const int * sizes,const int * displs,int root,mpl::true_)
```

AST · строки 28–41

```
31 Вызывает assert(!sizes || out_size == sizes[comm.rank()])
32 Вызывает assert(!bool(in_values) || bool(sizes))
34 Объявляет — scoped_array<int> new_offsets_mem(make_offsets(comm, sizes, displs, root));
35 Если (new_offsets_mem)
35   Записывает в displs значение new_offsets_mem.get()
36 Объявляет — MPI_Datatype type = get_mpi_datatype<T>(*in_values);
37 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Scatterv, (const_cast<T*>(in_values), const_cast<int*>(sizes), const_cast<int*>(displs), type, out_values, out_size, type, root, comm))
```

<a id="sym-1694529"></a>

## boost::mpi::detail::scatterv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatterv.hpp, строка 47 · function

```
void boost::mpi::detail::scatterv_impl(const communicator & comm,T * out_values,int out_size,int root,mpl::true_ is_mpi_type)
```

AST · строки 47–52

```
50 Вызывает scatterv_impl(comm, (T const*)0, out_values, out_size, (const int*)0, (const int*)0, root, is_mpi_type)
```

<a id="sym-1694530"></a>

## boost::mpi::detail::scatterv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatterv.hpp, строка 62 · function

```
void boost::mpi::detail::scatterv_impl(const communicator & comm,const T * in_values,T * out_values,int out_size,int const * sizes,int const * displs,int root,mpl::false_)
```

AST · строки 62–81

```
65 Объявляет — packed_oarchive::buffer_type sendbuf;
66 Объявляет — bool is_root = comm.rank() == root;
67 Объявляет — int nproc = comm.size();
68 Объявляет — std::vector<int> archsizes;
69 Если (is_root)
70   Вызывает assert(out_size == sizes[comm.rank()])
71   Вызывает archsizes.resize(nproc)
72   Объявляет — std::vector<int> skipped;
73   Если (displs)
74     Вызывает skipped.resize(nproc)
75     Вызывает offsets2skipped(sizes, displs, c_data(skipped), nproc)
76     Записывает в displs значение c_data(skipped)
78   Вызывает fill_scatter_sendbuf(comm, in_values, sizes, (int const*)0, sendbuf, archsizes)
80 Вызывает dispatch_scatter_sendbuf(comm, sendbuf, archsizes, (T const*)0, out_values, out_size, root)
```

<a id="sym-1694531"></a>

## boost::mpi::detail::scatterv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatterv.hpp, строка 88 · function

```
void boost::mpi::detail::scatterv_impl(const communicator & comm,T * out_values,int n,int root,mpl::false_ isnt_mpi_type)
```

AST · строки 88–93

```
91 Вызывает assert(root != comm.rank())
92 Вызывает scatterv_impl(comm, (T const*)0, out_values, n, (int const*)0, (int const*)0, root, isnt_mpi_type)
```

<a id="sym-1694532"></a>

## boost::mpi::scatterv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatterv.hpp, строка 99 · function

```
void boost::mpi::scatterv(const communicator & comm,const T * in_values,const std::vector<int> & sizes,const std::vector<int> & displs,T * out_values,int out_size,int root)
```

AST · строки 99–106

```
103 Объявляет — using detail::c_data;
104 Вызывает detail::scatterv_impl(comm, in_values, out_values, out_size, c_data(sizes), c_data(displs), root, is_mpi_datatype<T>())
```

<a id="sym-1694533"></a>

## boost::mpi::scatterv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatterv.hpp, строка 110 · function

```
void boost::mpi::scatterv(const communicator & comm,const std::vector<T> & in_values,const std::vector<int> & sizes,const std::vector<int> & displs,T * out_values,int out_size,int root)
```

AST · строки 110–117

```
114 Объявляет — using detail::c_data;
115 Вызывает ::boost::mpi::scatterv(comm, c_data(in_values), sizes, displs, out_values, out_size, root)
```

<a id="sym-1694534"></a>

## boost::mpi::scatterv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatterv.hpp, строка 120 · function

```
void boost::mpi::scatterv(const communicator & comm,T * out_values,int out_size,int root)
```

AST · строки 120–124

```
122 Вызывает BOOST_ASSERT(comm.rank() != root)
123 Вызывает detail::scatterv_impl(comm, out_values, out_size, root, is_mpi_datatype<T>())
```

<a id="sym-1694535"></a>

## boost::mpi::scatterv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatterv.hpp, строка 131 · function

```
void boost::mpi::scatterv(const communicator & comm,const T * in_values,const std::vector<int> & sizes,T * out_values,int root)
```

AST · строки 131–138

```
134 Объявляет — using detail::c_data;
135 Вызывает detail::scatterv_impl(comm, in_values, out_values, sizes[comm.rank()], c_data(sizes), (int const*)0, root, is_mpi_datatype<T>())
```

<a id="sym-1694536"></a>

## boost::mpi::scatterv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatterv.hpp, строка 142 · function

```
void boost::mpi::scatterv(const communicator & comm,const std::vector<T> & in_values,const std::vector<int> & sizes,T * out_values,int root)
```

AST · строки 142–146

```
145 Вызывает ::boost::mpi::scatterv(comm, detail::c_data(in_values), sizes, out_values, root)
```

<a id="sym-1694537"></a>

## boost::mpi::scatterv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatterv.hpp, строка 150 · function

```
void boost::mpi::scatterv(const communicator & comm,const T * in_values,T * out_values,int n,int root)
```

AST · строки 150–155

```
153 Вызывает detail::scatterv_impl(comm, in_values, out_values, n, (int const*)0, (int const*)0, root, is_mpi_datatype<T>())
```

<a id="sym-1694538"></a>

## boost::mpi::scatterv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/collectives/scatterv.hpp, строка 159 · function

```
void boost::mpi::scatterv(const communicator & comm,const std::vector<T> & in_values,T * out_values,int out_size,int root)
```

AST · строки 159–163

```
162 Вызывает ::boost::mpi::scatterv(comm, detail::c_data(in_values), out_values, out_size, root)
```

<a id="sym-1694539"></a>

## boost::mpi::communicator::communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 144 · prototype

```
boost::mpi::communicator::communicator()
```

Комментарий исходника

```
Build a new Boost.MPI communicator for @c MPI_COMM_WORLD.

Constructs a Boost.MPI communicator that attaches to @c
MPI_COMM_WORLD. This is the equivalent of constructing with
@c (MPI_COMM_WORLD, comm_attach).
```

<a id="sym-1694540"></a>

## boost::mpi::communicator::communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 175 · prototype

```
boost::mpi::communicator::communicator(const MPI_Comm & comm,comm_create_kind kind)
```

Комментарий исходника

```
Build a new Boost.MPI communicator based on the MPI communicator
@p comm.

@p comm may be any valid MPI communicator. If @p comm is
MPI_COMM_NULL, an empty communicator (that cannot be used for
communication) is created and the @p kind parameter is
ignored. Otherwise, the @p kind parameters determines how the
Boost.MPI communicator will be related to @p comm:

  - If @p kind is @c comm_duplicate, duplicate @c comm to create
  a new communicator. This new communicator will be freed when
  the Boost.MPI communicator (and all copies of it) is destroyed.
  This option is only permitted if @p comm is a valid MPI
  intracommunicator or if the underlying MPI implementation
  supports MPI 2.0 (which supports duplication of
  intercommunicators).

  - If @p kind is @c comm_take_ownership, take ownership of @c
  comm. It will be freed automatically when all of the Boost.MPI
  communicators go out of scope. This option must not be used
  when @c comm is MPI_COMM_WORLD.

  - If @p kind is @c comm_attach, this Boost.MPI communicator
  will reference the existing MPI communicator @p comm but will
  not free @p comm when the Boost.MPI communicator goes out of
  scope. This option should only be used when the communicator is
  managed by the user or MPI library (e.g., MPI_COMM_WORLD).
```

<a id="sym-1694541"></a>

## boost::mpi::communicator::communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 190 · prototype

```
boost::mpi::communicator::communicator(const communicator & comm,const boost::mpi::group & subgroup)
```

Комментарий исходника

```
Build a new Boost.MPI communicator based on a subgroup of another
MPI communicator.

This routine will construct a new communicator containing all of
the processes from communicator @c comm that are listed within
the group @c subgroup. Equivalent to @c MPI_Comm_create.

@param comm An MPI communicator.

@param subgroup A subgroup of the MPI communicator, @p comm, for
which we will construct a new communicator.
```

<a id="sym-1694542"></a>

## boost::mpi::communicator::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 201 · prototype

```
int boost::mpi::communicator::rank() const
```

Комментарий исходника

```
@brief Determine the rank of the executing process in a
communicator.

This routine is equivalent to @c MPI_Comm_rank.

  @returns The rank of the process in the communicator, which
  will be a value in [0, size())
```

<a id="sym-1694543"></a>

## boost::mpi::communicator::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 210 · prototype

```
int boost::mpi::communicator::size() const
```

Комментарий исходника

```
@brief Determine the number of processes in a communicator.

This routine is equivalent to @c MPI_Comm_size.

  @returns The number of processes in the communicator.
```

<a id="sym-1694544"></a>

## boost::mpi::communicator::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 217 · prototype

```
boost::mpi::group boost::mpi::communicator::group() const
```

Комментарий исходника

```
This routine constructs a new group whose members are the
processes within this communicator. Equivalent to
calling @c MPI_Comm_group.
```

<a id="sym-1694545"></a>

## boost::mpi::communicator::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 289 · prototype

```
void boost::mpi::communicator::send(int dest,int tag,const T & value) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694623)

Комментарий исходника

```
@brief Send data to another process.

 This routine executes a potentially blocking send with tag @p tag
 to the process with rank @p dest. It can be received by the
 destination process with a matching @c recv call.

 The given @p value must be suitable for transmission over
 MPI. There are several classes of types that meet these
 requirements:

   - Types with mappings to MPI data types: If @c
   is_mpi_datatype<T> is convertible to @c mpl::true_, then @p
   value will be transmitted using the MPI data type
   @c get_mpi_datatype<T>(). All primitive C++ data types that have
   MPI equivalents, e.g., @c int, @c float, @c char, @c double,
   etc., have built-in mappings to MPI data types. You may turn a
   Serializable type with fixed structure into an MPI data type by
   specializing @c is_mpi_datatype for your type.

   - Serializable types: Any type that provides the @c serialize()
   functionality required by the Boost.Serialization library can be
   transmitted and received.

   - Packed archives and skeletons: Data that has been packed into
   an @c mpi::packed_oarchive or the skeletons of data that have
   been backed into an @c mpi::packed_skeleton_oarchive can be
   transmitted, but will be received as @c mpi::packed_iarchive and
   @c mpi::packed_skeleton_iarchive, respectively, to allow the
   values (or skeletons) to be extracted by the destination process.

   - Content: Content associated with a previously-transmitted
   skeleton can be transmitted by @c send and received by @c
   recv. The receiving process may only receive content into the
   content of a value that has been constructed with the matching
   skeleton.

 For types that have mappings to an MPI data type (including the
 concent of a type), an invocation of this routine will result in
 a single MPI_Send call. For variable-length data, e.g.,
 serialized types and packed archives, two messages will be sent
 via MPI_Send: one containing the length of the data and the
 second containing the data itself.

 Std::vectors of MPI data type
 are considered variable size, e.g. their number of elements is 
 unknown and must be transmited (although the serialization process
 is skipped). You can use the array specialized versions of 
 communication methods is both sender and receiver know the vector 
 size.
 
 Note that the transmission mode for variable-length data is an 
 implementation detail that is subject to change.

 @param dest The rank of the remote process to which the data
 will be sent.

 @param tag The tag that will be associated with this message. Tags
 may be any integer between zero and an implementation-defined
 upper limit. This limit is accessible via @c environment::max_tag().

 @param value The value that will be transmitted to the
 receiver. The type @c T of this value must meet the aforementioned
 criteria for transmission.
```

<a id="sym-1694546"></a>

## boost::mpi::communicator::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 292 · prototype

```
void boost::mpi::communicator::send(int dest,int tag,const std::vector<T,A> & value) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694628)

<a id="sym-1694547"></a>

## boost::mpi::communicator::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 323 · prototype

```
void boost::mpi::communicator::send(int dest,int tag,const skeleton_proxy<T> & proxy) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694721)

Комментарий исходника

```
@brief Send the skeleton of an object.

 This routine executes a potentially blocking send with tag @p
 tag to the process with rank @p dest. It can be received by the
 destination process with a matching @c recv call. This variation
 on @c send will be used when a send of a skeleton is explicitly
 requested via code such as:

 @code
   comm.send(dest, tag, skeleton(object));
 @endcode

 The semantics of this routine are equivalent to that of sending
 a @c packed_skeleton_oarchive storing the skeleton of the @c
 object.

 @param dest The rank of the remote process to which the skeleton
 will be sent.

 @param tag The tag that will be associated with this message. Tags
 may be any integer between zero and an implementation-defined
 upper limit. This limit is accessible via @c environment::max_tag().

 @param proxy The @c skeleton_proxy containing a reference to the
 object whose skeleton will be transmitted.
```

<a id="sym-1694548"></a>

## boost::mpi::communicator::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 353 · prototype

```
void boost::mpi::communicator::send(int dest,int tag,const T * values,int n) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694629)

Комментарий исходника

```
@brief Send an array of values to another process.

 This routine executes a potentially blocking send of an array of
 data with tag @p tag to the process with rank @p dest. It can be
 received by the destination process with a matching array @c
 recv call.

 If @c T is an MPI datatype, an invocation of this routine will
 be mapped to a single call to MPI_Send, using the datatype @c
 get_mpi_datatype<T>().

 @param dest The process rank of the remote process to which
 the data will be sent.

 @param tag The tag that will be associated with this message. Tags
 may be any integer between zero and an implementation-defined
 upper limit. This limit is accessible via @c environment::max_tag().

 @param values The array of values that will be transmitted to the
 receiver. The type @c T of these values must be mapped to an MPI
 data type.

 @param n The number of values stored in the array. The destination
 process must call receive with at least this many elements to
 correctly receive the message.
```

<a id="sym-1694549"></a>

## boost::mpi::communicator::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 370 · prototype

```
void boost::mpi::communicator::send(int dest,int tag) const
```

Употребления имени в той же области · [строка 1280](symbols-1695.md#sym-1694622) · [строка 1317](symbols-1695.md#sym-1694625) · [строка 1332](symbols-1695.md#sym-1694626)

Комментарий исходника

```
@brief Send a message to another process without any data.

 This routine executes a potentially blocking send of a message
 to another process. The message contains no extra data, and can
 therefore only be received by a matching call to @c recv().

 @param dest The process rank of the remote process to which
 the message will be sent.

 @param tag The tag that will be associated with this message. Tags
 may be any integer between zero and an implementation-defined
 upper limit. This limit is accessible via @c environment::max_tag().
```

<a id="sym-1694550"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 404 · prototype

```
status boost::mpi::communicator::recv(int source,int tag,T & value) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694632)

Комментарий исходника

```
@brief Receive data from a remote process.

This routine blocks until it receives a message from the process @p
source with the given @p tag. The type @c T of the @p value must be
suitable for transmission over MPI, which includes serializable
types, types that can be mapped to MPI data types (including most
built-in C++ types), packed MPI archives, skeletons, and content
associated with skeletons; see the documentation of @c send for a
complete description.

  @param source The process that will be sending data. This will
  either be a process rank within the communicator or the
  constant @c any_source, indicating that we can receive the
  message from any process.

  @param tag The tag that matches a particular kind of message sent
  by the source process. This may be any tag value permitted by @c
  send. Alternatively, the argument may be the constant @c any_tag,
  indicating that this receive matches a message with any tag.

  @param value Will contain the value of the message after a
  successful receive. The type of this value must match the value
  transmitted by the sender, unless the sender transmitted a packed
  archive or skeleton: in these cases, the sender transmits a @c
  packed_oarchive or @c packed_skeleton_oarchive and the
  destination receives a @c packed_iarchive or @c
  packed_skeleton_iarchive, respectively.

  @returns Information about the received message.
```

<a id="sym-1694551"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 407 · prototype

```
status boost::mpi::communicator::recv(int source,int tag,std::vector<T,A> & value) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694637)

<a id="sym-1694552"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 432 · prototype

```
status boost::mpi::communicator::recv(int source,int tag,const skeleton_proxy<T> & proxy) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694722)

Комментарий исходника

```
@brief Receive a skeleton from a remote process.

 This routine blocks until it receives a message from the process @p
 source with the given @p tag containing a skeleton.

 @param source The process that will be sending data. This will
 either be a process rank within the communicator or the constant
 @c any_source, indicating that we can receive the message from
 any process.

 @param tag The tag that matches a particular kind of message
 sent by the source process. This may be any tag value permitted
 by @c send. Alternatively, the argument may be the constant @c
 any_tag, indicating that this receive matches a message with any
 tag.

 @param proxy The @c skeleton_proxy containing a reference to the
 object that will be reshaped to match the received skeleton.

 @returns Information about the received message.
```

<a id="sym-1694553"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 457 · prototype

```
status boost::mpi::communicator::recv(int source,int tag,skeleton_proxy<T> & proxy) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694723)

Комментарий исходника

```
@brief Receive a skeleton from a remote process.

 This routine blocks until it receives a message from the process @p
 source with the given @p tag containing a skeleton.

 @param source The process that will be sending data. This will
 either be a process rank within the communicator or the constant
 @c any_source, indicating that we can receive the message from
 any process.

 @param tag The tag that matches a particular kind of message
 sent by the source process. This may be any tag value permitted
 by @c send. Alternatively, the argument may be the constant @c
 any_tag, indicating that this receive matches a message with any
 tag.

 @param proxy The @c skeleton_proxy containing a reference to the
 object that will be reshaped to match the received skeleton.

 @returns Information about the received message.
```

<a id="sym-1694554"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 489 · prototype

```
status boost::mpi::communicator::recv(int source,int tag,T * values,int n) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694638)

Комментарий исходника

```
@brief Receive an array of values from a remote process.

This routine blocks until it receives an array of values from the
process @p source with the given @p tag. If the type @c T is 

  @param source The process that will be sending data. This will
  either be a process rank within the communicator or the
  constant @c any_source, indicating that we can receive the
  message from any process.

  @param tag The tag that matches a particular kind of message sent
  by the source process. This may be any tag value permitted by @c
  send. Alternatively, the argument may be the constant @c any_tag,
  indicating that this receive matches a message with any tag.

  @param values Will contain the values in the message after a
  successful receive. The type of these elements must match the
  type of the elements transmitted by the sender.

  @param n The number of values that can be stored into the @p
  values array. This shall not be smaller than the number of
  elements transmitted by the sender.

  @throws std::range_error if the message to be received contains
  more than @p n values.

  @returns Information about the received message.
```

<a id="sym-1694555"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 510 · prototype

```
status boost::mpi::communicator::recv(int source,int tag) const
```

Употребления имени в той же области · [строка 1441](symbols-1695.md#sym-1694635)

Комментарий исходника

```
@brief Receive a message from a remote process without any data.

 This routine blocks until it receives a message from the process
 @p source with the given @p tag.

 @param source The process that will be sending the message. This
 will either be a process rank within the communicator or the
 constant @c any_source, indicating that we can receive the
 message from any process.

 @param tag The tag that matches a particular kind of message
 sent by the source process. This may be any tag value permitted
 by @c send. Alternatively, the argument may be the constant @c
 any_tag, indicating that this receive matches a message with any
 tag.

 @returns Information about the received message.
```

<a id="sym-1694556"></a>

## boost::mpi::communicator::sendrecv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 516 · prototype

```
status boost::mpi::communicator::sendrecv(int dest,int stag,const T & sval,int src,int rtag,T & rval) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694641)

Комментарий исходника

```
@brief Send a message to remote process and receive another message
 from another process.
```

<a id="sym-1694557"></a>

## boost::mpi::communicator::isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 543 · prototype

```
request boost::mpi::communicator::isend(int dest,int tag,const T & value) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694644)

Комментарий исходника

```
@brief Send a message to a remote process without blocking.

 The @c isend method is functionality identical to the @c send
 method and transmits data in the same way, except that @c isend
 will not block while waiting for the data to be
 transmitted. Instead, a request object will be immediately
 returned, allowing one to query the status of the communication
 or wait until it has completed.

 @param dest The rank of the remote process to which the data
 will be sent.

 @param tag The tag that will be associated with this message. Tags
 may be any integer between zero and an implementation-defined
 upper limit. This limit is accessible via @c environment::max_tag().

 @param value The value that will be transmitted to the
 receiver. The type @c T of this value must meet the aforementioned
 criteria for transmission. If modified before transmited, the 
 modification may or may not be transmited.

 @returns a @c request object that describes this communication.
```

<a id="sym-1694558"></a>

## boost::mpi::communicator::isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 571 · prototype

```
request boost::mpi::communicator::isend(int dest,int tag,const skeleton_proxy<T> & proxy) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694724)

Комментарий исходника

```
@brief Send the skeleton of an object without blocking.

 This routine is functionally identical to the @c send method for
 @c skeleton_proxy objects except that @c isend will not block
 while waiting for the data to be transmitted. Instead, a request
 object will be immediately returned, allowing one to query the
 status of the communication or wait until it has completed.  

 The semantics of this routine are equivalent to a non-blocking
 send of a @c packed_skeleton_oarchive storing the skeleton of
 the @c object.

 @param dest The rank of the remote process to which the skeleton
 will be sent.

 @param tag The tag that will be associated with this message. Tags
 may be any integer between zero and an implementation-defined
 upper limit. This limit is accessible via @c environment::max_tag().

 @param proxy The @c skeleton_proxy containing a reference to the
 object whose skeleton will be transmitted.

 @returns a @c request object that describes this communication.
```

<a id="sym-1694559"></a>

## boost::mpi::communicator::isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 601 · prototype

```
request boost::mpi::communicator::isend(int dest,int tag,const T * values,int n) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694650)

Комментарий исходника

```
@brief Send an array of values to another process without
 blocking.

 This routine is functionally identical to the @c send method for
 arrays except that @c isend will not block while waiting for the
 data to be transmitted. Instead, a request object will be
 immediately returned, allowing one to query the status of the
 communication or wait until it has completed.

 @param dest The process rank of the remote process to which
 the data will be sent.

 @param tag The tag that will be associated with this message. Tags
 may be any integer between zero and an implementation-defined
 upper limit. This limit is accessible via @c environment::max_tag().

 @param values The array of values that will be transmitted to the
 receiver. The type @c T of these values must be mapped to an MPI
 data type.

 @param n The number of values stored in the array. The destination
 process must call receive with at least this many elements to
 correctly receive the message.

 @returns a @c request object that describes this communication.
```

<a id="sym-1694560"></a>

## boost::mpi::communicator::isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 604 · prototype

```
request boost::mpi::communicator::isend(int dest,int tag,const std::vector<T,A> & values) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694645)

<a id="sym-1694561"></a>

## boost::mpi::communicator::isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 626 · prototype

```
request boost::mpi::communicator::isend(int dest,int tag) const
```

Комментарий исходника

```
@brief Send a message to another process without any data
 without blocking.

 This routine is functionally identical to the @c send method for
 sends with no data, except that @c isend will not block while
 waiting for the message to be transmitted. Instead, a request
 object will be immediately returned, allowing one to query the
 status of the communication or wait until it has completed.

 @param dest The process rank of the remote process to which
 the message will be sent.

 @param tag The tag that will be associated with this message. Tags
 may be any integer between zero and an implementation-defined
 upper limit. This limit is accessible via @c environment::max_tag().


 @returns a @c request object that describes this communication.
```

<a id="sym-1694562"></a>

## boost::mpi::communicator::irecv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 659 · prototype

```
request boost::mpi::communicator::irecv(int source,int tag,T & value) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694653)

Комментарий исходника

```
@brief Prepare to receive a message from a remote process.

 The @c irecv method is functionally identical to the @c recv
 method and receive data in the same way, except that @c irecv
 will not block while waiting for data to be
 transmitted. Instead, it immediately returns a request object
 that allows one to query the status of the receive or wait until
 it has completed.

  @param source The process that will be sending data. This will
  either be a process rank within the communicator or the
  constant @c any_source, indicating that we can receive the
  message from any process.

  @param tag The tag that matches a particular kind of message sent
  by the source process. This may be any tag value permitted by @c
  send. Alternatively, the argument may be the constant @c any_tag,
  indicating that this receive matches a message with any tag.

  @param value Will contain the value of the message after a
  successful receive. The type of this value must match the value
  transmitted by the sender, unless the sender transmitted a packed
  archive or skeleton: in these cases, the sender transmits a @c
  packed_oarchive or @c packed_skeleton_oarchive and the
  destination receives a @c packed_iarchive or @c
  packed_skeleton_iarchive, respectively.

  @returns a @c request object that describes this communication.
```

<a id="sym-1694563"></a>

## boost::mpi::communicator::irecv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 688 · prototype

```
request boost::mpi::communicator::irecv(int source,int tag,T * values,int n) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694659)

Комментарий исходника

```
@brief Initiate receipt of an array of values from a remote process.

This routine initiates a receive operation for an array of values
transmitted by process @p source with the given @p tag. 

   @param source The process that will be sending data. This will
   either be a process rank within the communicator or the
   constant @c any_source, indicating that we can receive the
   message from any process.

   @param tag The tag that matches a particular kind of message sent
   by the source process. This may be any tag value permitted by @c
   send. Alternatively, the argument may be the constant @c any_tag,
   indicating that this receive matches a message with any tag.

   @param values Will contain the values in the message after a
   successful receive. The type of these elements must match the
   type of the elements transmitted by the sender.

   @param n The number of values that can be stored into the @p
   values array. This shall not be smaller than the number of
   elements transmitted by the sender.

   @returns a @c request object that describes this communication.
```

<a id="sym-1694564"></a>

## boost::mpi::communicator::irecv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 691 · prototype

```
request boost::mpi::communicator::irecv(int source,int tag,std::vector<T,A> & values) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694658)

<a id="sym-1694565"></a>

## boost::mpi::communicator::irecv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 713 · prototype

```
request boost::mpi::communicator::irecv(int source,int tag) const
```

Комментарий исходника

```
@brief Initiate receipt of a message from a remote process that
 carries no data.

 This routine initiates a receive operation for a message from
 process @p source with the given @p tag that carries no data.

   @param source The process that will be sending the message. This
   will either be a process rank within the communicator or the
   constant @c any_source, indicating that we can receive the
   message from any process.

   @param tag The tag that matches a particular kind of message
   sent by the source process. This may be any tag value permitted
   by @c send. Alternatively, the argument may be the constant @c
   any_tag, indicating that this receive matches a message with any
   tag.

   @returns a @c request object that describes this communication.
```

<a id="sym-1694566"></a>

## boost::mpi::communicator::probe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 734 · prototype

```
status boost::mpi::communicator::probe(int source=any_source,int tag=any_tag) const
```

Комментарий исходника

```
@brief Waits until a message is available to be received.

This operation waits until a message matching (@p source, @p tag)
is available to be received. It then returns information about
that message. The functionality is equivalent to @c MPI_Probe. To
check if a message is available without blocking, use @c iprobe.

  @param source Determine if there is a message available from
  this rank. If @c any_source, then the message returned may come
  from any source.

  @param tag Determine if there is a message available with the
  given tag. If @c any_tag, then the message returned may have any
  tag.

  @returns Returns information about the first message that
  matches the given criteria.
```

<a id="sym-1694567"></a>

## boost::mpi::communicator::iprobe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 758 · prototype

```
optional<status> boost::mpi::communicator::iprobe(int source=any_source,int tag=any_tag) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1694568"></a>

## boost::mpi::communicator::barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 775 · prototype

```
void boost::mpi::communicator::barrier() const
```

Комментарий исходника

```
@brief Wait for all processes within a communicator to reach the
barrier.

This routine is a collective operation that blocks each process
until all processes have entered it, then releases all of the
processes "simultaneously". It is equivalent to @c MPI_Barrier.
```

<a id="sym-1694569"></a>

## boost::mpi::communicator::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 785 · function

```
boost::mpi::communicator::operator bool() const
```

Границы Ctags · строки 785–785

```
785 Возвращает (bool)comm_ptr
```

<a id="sym-1694570"></a>

## boost::mpi::communicator::operator MPI_Comm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 796 · prototype

```
boost::mpi::communicator::operator MPI_Comm() const
```

Комментарий исходника

```
@brief Access the MPI communicator associated with a Boost.MPI
communicator.

This routine permits the implicit conversion from a Boost.MPI
communicator to an MPI communicator.

  @returns The associated MPI communicator.
```

<a id="sym-1694571"></a>

## boost::mpi::communicator::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 816 · prototype

```
communicator boost::mpi::communicator::split(int color,int key) const
```

Комментарий исходника

```
Split the communicator into multiple, disjoint communicators
each of which is based on a particular color. This is a
collective operation that returns a new communicator that is a
subgroup of @p this.

  @param color The color of this process. All processes with the
  same @p color value will be placed into the same group.

  @param key A key value that will be used to determine the
  ordering of processes with the same color in the resulting
  communicator. If omitted, the rank of the processes in @p this
  will determine the ordering of processes in the resulting
  group.

  @returns A new communicator containing all of the processes in
  @p this that have the same @p color.
```

<a id="sym-1694572"></a>

## boost::mpi::communicator::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 817 · prototype

```
communicator boost::mpi::communicator::split(int color) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1694573"></a>

## boost::mpi::communicator::as_intercommunicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 827 · prototype

```
optional<intercommunicator> boost::mpi::communicator::as_intercommunicator() const
```

Комментарий исходника

```
Determine if the communicator is in fact an intercommunicator
and, if so, return that intercommunicator.

@returns an @c optional containing the intercommunicator, if this
communicator is in fact an intercommunicator. Otherwise, returns
an empty @c optional.
```

<a id="sym-1694574"></a>

## boost::mpi::communicator::as_graph_communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 840 · prototype

```
optional<graph_communicator> boost::mpi::communicator::as_graph_communicator() const
```

Комментарий исходника

```
Determine if the communicator has a graph topology and, if so,
return that @c graph_communicator. Even though the communicators
have different types, they refer to the same underlying
communication space and can be used interchangeably for
communication.

@returns an @c optional containing the graph communicator, if this
communicator does in fact have a graph topology. Otherwise, returns
an empty @c optional.
```

<a id="sym-1694575"></a>

## boost::mpi::communicator::has_graph_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 845 · prototype

```
bool boost::mpi::communicator::has_graph_topology() const
```

Комментарий исходника

```
Determines whether this communicator has a Graph topology.
```

<a id="sym-1694576"></a>

## boost::mpi::communicator::as_cartesian_communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 858 · prototype

```
optional<cartesian_communicator> boost::mpi::communicator::as_cartesian_communicator() const
```

Комментарий исходника

```
Determine if the communicator has a cartesian topology and, if so,
return that @c cartesian_communicator. Even though the communicators
have different types, they refer to the same underlying
communication space and can be used interchangeably for
communication.

@returns an @c optional containing the cartesian communicator, if this
communicator does in fact have a cartesian topology. Otherwise, returns
an empty @c optional.
```

<a id="sym-1694577"></a>

## boost::mpi::communicator::has_cartesian_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 863 · prototype

```
bool boost::mpi::communicator::has_cartesian_topology() const
```

Комментарий исходника

```
Determines whether this communicator has a Cartesian topology.
```

<a id="sym-1694578"></a>

## boost::mpi::communicator::abort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 878 · prototype

```
void boost::mpi::communicator::abort(int errcode) const
```

Комментарий исходника

```
Abort all tasks in the group of this communicator.

 Makes a "best attempt" to abort all of the tasks in the group of
 this communicator. Depending on the underlying MPI
 implementation, this may either abort the entire program (and
 possibly return @p errcode to the environment) or only abort
 some processes, allowing the others to continue. Consult the
 documentation for your MPI implementation. This is equivalent to
 a call to @c MPI_Abort

 @param errcode The error code to return from aborted processes.
 @returns Will not return.
```

<a id="sym-1694579"></a>

## boost::mpi::communicator::sendrecv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 888 · prototype

```
status boost::mpi::communicator::sendrecv_impl(int dest,int stag,const T & sval,int src,int rtag,T & rval,mpl::true_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694639)

Комментарий исходника

```
INTERNAL ONLY

Implementation of sendrecv for mpi type.
```

<a id="sym-1694580"></a>

## boost::mpi::communicator::sendrecv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 897 · prototype

```
status boost::mpi::communicator::sendrecv_impl(int dest,int stag,const T & sval,int src,int rtag,T & rval,mpl::false_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694640)

Комментарий исходника

```
INTERNAL ONLY

Implementation of sendrecv for complex types, which must be passed as archives.
```

<a id="sym-1694581"></a>

## boost::mpi::communicator::comm_free::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 909 · function

```
void boost::mpi::communicator::comm_free::operator ()(MPI_Comm * comm) const
```

AST · строки 909–918

```
911 Вызывает BOOST_ASSERT( comm != 0 )
912 Вызывает BOOST_ASSERT(*comm != MPI_COMM_NULL)
913 Объявляет — int finalized;
914 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Finalized, (&finalized))
915 Если (!finalized)
916   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Comm_free, (comm))
917 Операция — delete comm
```

<a id="sym-1694582"></a>

## boost::mpi::communicator::send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 929 · prototype

```
void boost::mpi::communicator::send_impl(int dest,int tag,const T & value,mpl::true_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694621)

Комментарий исходника

```
INTERNAL ONLY

We're sending a type that has an associated MPI datatype, so we
map directly to that datatype.
```

<a id="sym-1694583"></a>

## boost::mpi::communicator::send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 939 · prototype

```
void boost::mpi::communicator::send_impl(int dest,int tag,const T & value,mpl::false_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694622)

Комментарий исходника

```
INTERNAL ONLY

We're sending a type that does not have an associated MPI
datatype, so it must be serialized then sent as MPI_PACKED data,
to be deserialized on the receiver side.
```

<a id="sym-1694584"></a>

## boost::mpi::communicator::array_send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 949 · prototype

```
void boost::mpi::communicator::array_send_impl(int dest,int tag,const T * values,int n,mpl::true_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694624)

<a id="sym-1694585"></a>

## boost::mpi::communicator::array_send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 960 · prototype

```
void boost::mpi::communicator::array_send_impl(int dest,int tag,const T * values,int n,mpl::false_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694625)

<a id="sym-1694586"></a>

## boost::mpi::communicator::isend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 970 · prototype

```
request boost::mpi::communicator::isend_impl(int dest,int tag,const T & value,mpl::true_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694642)

Комментарий исходника

```
INTERNAL ONLY

We're sending a type that has an associated MPI datatype, so we
map directly to that datatype.
```

<a id="sym-1694587"></a>

## boost::mpi::communicator::isend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 980 · prototype

```
request boost::mpi::communicator::isend_impl(int dest,int tag,const T & value,mpl::false_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694643)

Комментарий исходника

```
INTERNAL ONLY

We're sending a type that does not have an associated MPI
datatype, so it must be serialized then sent as MPI_PACKED data,
to be deserialized on the receiver side.
```

<a id="sym-1694588"></a>

## boost::mpi::communicator::array_isend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 990 · prototype

```
request boost::mpi::communicator::array_isend_impl(int dest,int tag,const T * values,int n,mpl::true_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694648)

<a id="sym-1694589"></a>

## boost::mpi::communicator::array_isend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1002 · prototype

```
request boost::mpi::communicator::array_isend_impl(int dest,int tag,const T * values,int n,mpl::false_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694649)

<a id="sym-1694590"></a>

## boost::mpi::communicator::recv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1012 · prototype

```
status boost::mpi::communicator::recv_impl(int source,int tag,T & value,mpl::true_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694630)

Комментарий исходника

```
INTERNAL ONLY

We're receiving a type that has an associated MPI datatype, so we
map directly to that datatype.
```

<a id="sym-1694591"></a>

## boost::mpi::communicator::recv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1022 · prototype

```
status boost::mpi::communicator::recv_impl(int source,int tag,T & value,mpl::false_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694631)

Комментарий исходника

```
INTERNAL ONLY

We're receiving a type that does not have an associated MPI
datatype, so it must have been serialized then sent as
MPI_PACKED. We'll receive it and then deserialize.
```

<a id="sym-1694592"></a>

## boost::mpi::communicator::array_recv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1032 · prototype

```
status boost::mpi::communicator::array_recv_impl(int source,int tag,T * values,int n,mpl::true_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694633)

<a id="sym-1694593"></a>

## boost::mpi::communicator::array_recv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1043 · prototype

```
status boost::mpi::communicator::array_recv_impl(int source,int tag,T * values,int n,mpl::false_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694634)

<a id="sym-1694594"></a>

## boost::mpi::communicator::irecv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1052 · prototype

```
request boost::mpi::communicator::irecv_impl(int source,int tag,T & value,mpl::true_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694651)

Комментарий исходника

```
INTERNAL ONLY

We're receiving a type that has an associated MPI datatype, so we
map directly to that datatype.
```

<a id="sym-1694595"></a>

## boost::mpi::communicator::irecv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1062 · prototype

```
request boost::mpi::communicator::irecv_impl(int source,int tag,T & value,mpl::false_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694652)

Комментарий исходника

```
INTERNAL ONLY

We're receiving a type that does not have an associated MPI
datatype, so it must have been serialized then sent as
MPI_PACKED. We'll receive it and then deserialize.
```

<a id="sym-1694596"></a>

## boost::mpi::communicator::array_irecv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1072 · prototype

```
request boost::mpi::communicator::array_irecv_impl(int source,int tag,T * values,int n,mpl::true_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694654)

<a id="sym-1694597"></a>

## boost::mpi::communicator::array_irecv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1083 · prototype

```
request boost::mpi::communicator::array_irecv_impl(int source,int tag,T * values,int n,mpl::false_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694655)

<a id="sym-1694598"></a>

## boost::mpi::communicator::irecv_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1089 · prototype

```
request boost::mpi::communicator::irecv_vector(int source,int tag,std::vector<T,A> & values,mpl::true_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694656)

Комментарий исходника

```
We're sending/receivig a vector with associated MPI datatype.
We need to send/recv the size and then the data and make sure
blocking and non blocking method agrees on the format.
```

<a id="sym-1694599"></a>

## boost::mpi::communicator::isend_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1092 · prototype

```
request boost::mpi::communicator::isend_vector(int dest,int tag,const std::vector<T,A> & values,mpl::true_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694646)

<a id="sym-1694600"></a>

## boost::mpi::communicator::send_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1095 · prototype

```
void boost::mpi::communicator::send_vector(int dest,int tag,const std::vector<T,A> & value,mpl::true_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694626)

<a id="sym-1694601"></a>

## boost::mpi::communicator::recv_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1098 · prototype

```
status boost::mpi::communicator::recv_vector(int source,int tag,std::vector<T,A> & value,mpl::true_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694635)

<a id="sym-1694602"></a>

## boost::mpi::communicator::irecv_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1105 · prototype

```
request boost::mpi::communicator::irecv_vector(int source,int tag,std::vector<T,A> & values,mpl::false_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694657)

Комментарий исходника

```
We're sending/receivig a vector with no associated MPI datatype.
We need to send/recv it as an archive and make sure
blocking and non blocking method agrees on the format.
```

<a id="sym-1694603"></a>

## boost::mpi::communicator::isend_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1108 · prototype

```
request boost::mpi::communicator::isend_vector(int dest,int tag,const std::vector<T,A> & values,mpl::false_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694647)

<a id="sym-1694604"></a>

## boost::mpi::communicator::send_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1111 · prototype

```
void boost::mpi::communicator::send_vector(int dest,int tag,const std::vector<T,A> & value,mpl::false_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694627)

<a id="sym-1694605"></a>

## boost::mpi::communicator::recv_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1114 · prototype

```
status boost::mpi::communicator::recv_vector(int source,int tag,std::vector<T,A> & value,mpl::false_) const
```

[Разбор связанной реализации](symbols-1695.md#sym-1694636)

<a id="sym-1694606"></a>

## boost::mpi::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1130 · prototype

```
BOOST_MPI_DECL bool boost::mpi::operator ==(const communicator & comm1,const communicator & comm2)
```

Комментарий исходника

```
@brief Determines whether two communicators are identical.

Equivalent to calling @c MPI_Comm_compare and checking whether the
result is @c MPI_IDENT.

@returns True when the two communicators refer to the same
underlying MPI communicator.
```

<a id="sym-1694607"></a>

## boost::mpi::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1137 · function

```
bool boost::mpi::operator !=(const communicator & comm1,const communicator & comm2)
```

AST · строки 1137–1140

```
1139 Возвращает !(comm1 == comm2)
```

<a id="sym-1694608"></a>

## boost::mpi::communicator::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1156 · prototype

```
BOOST_MPI_DECL void boost::mpi::communicator::send(int dest,int tag,const packed_oarchive & ar) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1280](symbols-1695.md#sym-1694622) · [строка 1317](symbols-1695.md#sym-1694625) · [строка 1332](symbols-1695.md#sym-1694626)

<a id="sym-1694609"></a>

## boost::mpi::communicator::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1164 · prototype

```
BOOST_MPI_DECL void boost::mpi::communicator::send(int dest,int tag,const packed_skeleton_oarchive & ar) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1280](symbols-1695.md#sym-1694622) · [строка 1317](symbols-1695.md#sym-1694625) · [строка 1332](symbols-1695.md#sym-1694626)

<a id="sym-1694610"></a>

## boost::mpi::communicator::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1172 · prototype

```
BOOST_MPI_DECL void boost::mpi::communicator::send(int dest,int tag,const content & c) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1280](symbols-1695.md#sym-1694622) · [строка 1317](symbols-1695.md#sym-1694625) · [строка 1332](symbols-1695.md#sym-1694626)

<a id="sym-1694611"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1179 · prototype

```
BOOST_MPI_DECL status boost::mpi::communicator::recv(int source,int tag,packed_iarchive & ar) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1441](symbols-1695.md#sym-1694635)

<a id="sym-1694612"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1187 · prototype

```
BOOST_MPI_DECL status boost::mpi::communicator::recv(int source,int tag,packed_skeleton_iarchive & ar) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1441](symbols-1695.md#sym-1694635)

<a id="sym-1694613"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1195 · prototype

```
BOOST_MPI_DECL status boost::mpi::communicator::recv(int source,int tag,const content & c) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1441](symbols-1695.md#sym-1694635)

<a id="sym-1694614"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1203 · function

```
status boost::mpi::communicator::recv(int source,int tag,content & c) const
```

Границы Ctags · строки 1203–1207

```
1206 Возвращает recv<const content>(source,tag,c)
```

<a id="sym-1694615"></a>

## boost::mpi::communicator::isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1214 · prototype

```
BOOST_MPI_DECL request boost::mpi::communicator::isend(int dest,int tag,const packed_oarchive & ar) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1694616"></a>

## boost::mpi::communicator::isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1222 · prototype

```
BOOST_MPI_DECL request boost::mpi::communicator::isend(int dest,int tag,const packed_skeleton_oarchive & ar) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1694617"></a>

## boost::mpi::communicator::isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1230 · prototype

```
BOOST_MPI_DECL request boost::mpi::communicator::isend(int dest,int tag,const content & c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1694618"></a>

## boost::mpi::communicator::irecv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1237 · prototype

```
BOOST_MPI_DECL request boost::mpi::communicator::irecv(int source,int tag,packed_skeleton_iarchive & ar) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1694619"></a>

## boost::mpi::communicator::irecv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1245 · prototype

```
BOOST_MPI_DECL request boost::mpi::communicator::irecv(int source,int tag,const content & c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1694620"></a>

## boost::mpi::communicator::irecv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1253 · function

```
request boost::mpi::communicator::irecv(int source,int tag,content & c) const
```

Границы Ctags · строки 1253–1257

```
1256 Возвращает irecv<const content>(source, tag, c)
```

<a id="sym-1694621"></a>

## boost::mpi::communicator::send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1263 · function

```
void boost::mpi::communicator::send_impl(int dest,int tag,const T & value,mpl::true_) const
```

AST · строки 1263–1269

```
1266 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Send, (const_cast<T*>(&value), 1, get_mpi_datatype<T>(value), dest, tag, MPI_Comm(*this)))
```

<a id="sym-1694622"></a>

## boost::mpi::communicator::send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1276 · function

```
void boost::mpi::communicator::send_impl(int dest,int tag,const T & value,mpl::false_) const
```

AST · строки 1276–1281

```
1278 Объявляет — packed_oarchive oa(*this);
1279 Операция — oa << value
1280 Вызывает send(dest, tag, oa)
```

<a id="sym-1694623"></a>

## boost::mpi::communicator::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1286 · function

```
void boost::mpi::communicator::send(int dest,int tag,const T & value) const
```

AST · строки 1286–1289

```
1288 Вызывает this->send_impl(dest, tag, value, is_mpi_datatype<T>())
```

<a id="sym-1694624"></a>

## boost::mpi::communicator::array_send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1295 · function

```
void boost::mpi::communicator::array_send_impl(int dest,int tag,const T * values,int n,mpl::true_) const
```

AST · строки 1295–1302

```
1298 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Send, (const_cast<T*>(values), n, get_mpi_datatype<T>(*values), dest, tag, MPI_Comm(*this)))
```

<a id="sym-1694625"></a>

## boost::mpi::communicator::array_send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1309 · function

```
void boost::mpi::communicator::array_send_impl(int dest,int tag,const T * values,int n,mpl::false_) const
```

AST · строки 1309–1318

```
1312 Объявляет — packed_oarchive oa(*this);
1313 Объявляет — T const* v = values;
1314 Цикл с условием — while (v < values+n)
1315   Операция — oa << *v++
1317 Вызывает send(dest, tag, oa)
```

<a id="sym-1694626"></a>

## boost::mpi::communicator::send_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1321 · function

```
void boost::mpi::communicator::send_vector(int dest,int tag,const std::vector<T,A> & values,mpl::true_ primitive) const
```

AST · строки 1321–1337

```
1324 Ветка препроцессора — #if defined(BOOST_MPI_USE_IMPROBE)
1325   Вызывает array_send_impl(dest, tag, values.data(), values.size(), primitive)
1326   Ветка препроцессора — #else
1331     Объявляет — typename std::vector<T,A>::size_type size = values.size();
1332     Вызывает send(dest, tag, size)
1334     Вызывает this->array_send_impl(dest, tag, values.data(), size, primitive)
```

<a id="sym-1694627"></a>

## boost::mpi::communicator::send_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1340 · function

```
void boost::mpi::communicator::send_vector(int dest,int tag,const std::vector<T,A> & value,mpl::false_ primitive) const
```

Передаёт управление this->send_impl с аргументами dest, tag, value, primitive. Сам вызов записан как отдельная инструкция.

AST · строки 1340–1344

```
1343 Вызывает this->send_impl(dest, tag, value, primitive)
```

<a id="sym-1694628"></a>

## boost::mpi::communicator::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1347 · function

```
void boost::mpi::communicator::send(int dest,int tag,const std::vector<T,A> & value) const
```

AST · строки 1347–1350

```
1349 Вызывает send_vector(dest, tag, value, is_mpi_datatype<T>())
```

<a id="sym-1694629"></a>

## boost::mpi::communicator::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1354 · function

```
void boost::mpi::communicator::send(int dest,int tag,const T * values,int n) const
```

AST · строки 1354–1357

```
1356 Вызывает this->array_send_impl(dest, tag, values, n, is_mpi_datatype<T>())
```

<a id="sym-1694630"></a>

## boost::mpi::communicator::recv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1362 · function

```
status boost::mpi::communicator::recv_impl(int source,int tag,T & value,mpl::true_) const
```

AST · строки 1362–1370

```
1364 Объявляет — status stat;
1365 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Recv, (const_cast<T*>(&value), 1, get_mpi_datatype<T>(value), source, tag, MPI_Comm(*this), &stat.m_status))
1369 Возвращает stat
```

<a id="sym-1694631"></a>

## boost::mpi::communicator::recv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1374 · function

```
status boost::mpi::communicator::recv_impl(int source,int tag,T & value,mpl::false_) const
```

AST · строки 1374–1384

```
1377 Объявляет — packed_iarchive ia(*this);
1378 Объявляет — status stat = recv(source, tag, ia);
1381 Операция — ia >> value
1383 Возвращает stat
```

<a id="sym-1694632"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1389 · function

```
status boost::mpi::communicator::recv(int source,int tag,T & value) const
```

AST · строки 1389–1392

```
1391 Возвращает this->recv_impl(source, tag, value, is_mpi_datatype<T>())
```

<a id="sym-1694633"></a>

## boost::mpi::communicator::array_recv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1396 · function

```
status boost::mpi::communicator::array_recv_impl(int source,int tag,T * values,int n,mpl::true_) const
```

AST · строки 1396–1405

```
1399 Объявляет — status stat;
1400 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Recv, (const_cast<T*>(values), n, get_mpi_datatype<T>(*values), source, tag, MPI_Comm(*this), &stat.m_status))
1404 Возвращает stat
```

<a id="sym-1694634"></a>

## boost::mpi::communicator::array_recv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1409 · function

```
status boost::mpi::communicator::array_recv_impl(int source,int tag,T * values,int n,mpl::false_) const
```

AST · строки 1409–1420

```
1412 Объявляет — packed_iarchive ia(*this);
1413 Объявляет — status stat = recv(source, tag, ia);
1414 Объявляет — T* v = values;
1415 Цикл с условием — while (v != values+n)
1416   Операция — ia >> *v++
1418 Записывает в stat.m_count значение n
1419 Возвращает stat
```

<a id="sym-1694635"></a>

## boost::mpi::communicator::recv_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1423 · function

```
status boost::mpi::communicator::recv_vector(int source,int tag,std::vector<T,A> & values,mpl::true_ primitive) const
```

AST · строки 1423–1448

```
1426 Ветка препроцессора — #if defined(BOOST_MPI_USE_IMPROBE)
1428   Объявляет — MPI_Message msg;
1429   Объявляет — status stat;
1430   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Mprobe, (source,tag,*this,&msg,&stat.m_status))
1431   Объявляет — int count;
1432   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Get_count, (&stat.m_status,get_mpi_datatype<T>(),&count))
1433   Вызывает values.resize(count)
1434   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Mrecv, (values.data(), count, get_mpi_datatype<T>(), &msg, &stat.m_status))
1435   Возвращает stat
1437   Ветка препроцессора — #else
1440     Объявляет — typename std::vector<T,A>::size_type size = 0;
1441     Вызывает recv(source, tag, size)
1443     Вызывает values.resize(size)
1445     Возвращает this->array_recv_impl(source, tag, values.data(), size, primitive)
```

<a id="sym-1694636"></a>

## boost::mpi::communicator::recv_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1451 · function

```
status boost::mpi::communicator::recv_vector(int source,int tag,std::vector<T,A> & value,mpl::false_ false_type) const
```

Возвращает результат this->recv_impl с аргументами source, tag, value, false_type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1451–1455

```
1454 Возвращает this->recv_impl(source, tag, value, false_type)
```

<a id="sym-1694637"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1458 · function

```
status boost::mpi::communicator::recv(int source,int tag,std::vector<T,A> & value) const
```

AST · строки 1458–1461

```
1460 Возвращает recv_vector(source, tag, value, is_mpi_datatype<T>())
```

<a id="sym-1694638"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1465 · function

```
status boost::mpi::communicator::recv(int source,int tag,T * values,int n) const
```

AST · строки 1465–1468

```
1467 Возвращает this->array_recv_impl(source, tag, values, n, is_mpi_datatype<T>())
```

<a id="sym-1694639"></a>

## boost::mpi::communicator::sendrecv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1472 · function

```
status boost::mpi::communicator::sendrecv_impl(int dest,int stag,const T & sval,int src,int rtag,T & rval,mpl::true_) const
```

AST · строки 1472–1485

```
1475 Объявляет — status stat;
1476 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Sendrecv, (const_cast<T*>(&sval), 1, get_mpi_datatype<T>(sval), dest, stag, &rval, 1, get_mpi_datatype<T>(rval), src, rtag, MPI_Comm(*this), &stat.m_status))
1484 Возвращает stat
```

<a id="sym-1694640"></a>

## boost::mpi::communicator::sendrecv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1488 · function

```
status boost::mpi::communicator::sendrecv_impl(int dest,int stag,const T & sval,int src,int rtag,T & rval,mpl::false_) const
```

AST · строки 1488–1499

```
1491 Объявляет — int const SEND = 0;
1492 Объявляет — int const RECV = 1;
1493 Объявляет — request srrequests[2];
1494 Записывает в srrequests[SEND] значение this->isend_impl(dest, stag, sval, mpl::false_())
1495 Записывает в srrequests[RECV] значение this->irecv_impl(src, rtag, rval, mpl::false_())
1496 Объявляет — status srstatuses[2];
1497 Вызывает wait_all(srrequests, srrequests + 2, srstatuses)
1498 Возвращает srstatuses[RECV]
```

<a id="sym-1694641"></a>

## boost::mpi::communicator::sendrecv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1502 · function

```
status boost::mpi::communicator::sendrecv(int dest,int stag,const T & sval,int src,int rtag,T & rval) const
```

AST · строки 1502–1505

```
1504 Возвращает this->sendrecv_impl(dest, stag, sval, src, rtag, rval, is_mpi_datatype<T>())
```

<a id="sym-1694642"></a>

## boost::mpi::communicator::isend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1512 · function

```
request boost::mpi::communicator::isend_impl(int dest,int tag,const T & value,mpl::true_) const
```

Возвращает результат request::make_trivial_send с аргументами *this, dest, tag, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1512–1515

```
1514 Возвращает request::make_trivial_send(*this, dest, tag, value)
```

<a id="sym-1694643"></a>

## boost::mpi::communicator::isend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1522 · function

```
request boost::mpi::communicator::isend_impl(int dest,int tag,const T & value,mpl::false_) const
```

AST · строки 1522–1529

```
1524 Объявляет — shared_ptr<packed_oarchive> archive(new packed_oarchive(*this));
1525 Операция — *archive << value
1526 Объявляет — request result = isend(dest, tag, *archive);
1527 Вызывает result.preserve(archive)
1528 Возвращает result
```

<a id="sym-1694644"></a>

## boost::mpi::communicator::isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1534 · function

```
request boost::mpi::communicator::isend(int dest,int tag,const T & value) const
```

AST · строки 1534–1537

```
1536 Возвращает this->isend_impl(dest, tag, value, is_mpi_datatype<T>())
```

<a id="sym-1694645"></a>

## boost::mpi::communicator::isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1540 · function

```
request boost::mpi::communicator::isend(int dest,int tag,const std::vector<T,A> & values) const
```

AST · строки 1540–1543

```
1542 Возвращает this->isend_vector(dest, tag, values, is_mpi_datatype<T>())
```

<a id="sym-1694646"></a>

## boost::mpi::communicator::isend_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1547 · function

```
request boost::mpi::communicator::isend_vector(int dest,int tag,const std::vector<T,A> & values,mpl::true_ primitive) const
```

Возвращает результат request::make_dynamic_primitive_array_send с аргументами *this, dest, tag, values. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1547–1551

```
1550 Возвращает request::make_dynamic_primitive_array_send(*this, dest, tag, values)
```

<a id="sym-1694647"></a>

## boost::mpi::communicator::isend_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1555 · function

```
request boost::mpi::communicator::isend_vector(int dest,int tag,const std::vector<T,A> & values,mpl::false_ no) const
```

Возвращает результат this->isend_impl с аргументами dest, tag, values, no. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1555–1559

```
1558 Возвращает this->isend_impl(dest, tag, values, no)
```

<a id="sym-1694648"></a>

## boost::mpi::communicator::array_isend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1563 · function

```
request boost::mpi::communicator::array_isend_impl(int dest,int tag,const T * values,int n,mpl::true_) const
```

Возвращает результат request::make_trivial_send с аргументами *this, dest, tag, values, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1563–1567

```
1566 Возвращает request::make_trivial_send(*this, dest, tag, values, n)
```

<a id="sym-1694649"></a>

## boost::mpi::communicator::array_isend_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1571 · function

```
request boost::mpi::communicator::array_isend_impl(int dest,int tag,const T * values,int n,mpl::false_) const
```

AST · строки 1571–1582

```
1574 Объявляет — shared_ptr<packed_oarchive> archive(new packed_oarchive(*this));
1575 Объявляет — T const* v = values;
1576 Цикл с условием — while (v < values+n)
1577   Операция — *archive << *v++
1579 Объявляет — request result = isend(dest, tag, *archive);
1580 Вызывает result.preserve(archive)
1581 Возвращает result
```

<a id="sym-1694650"></a>

## boost::mpi::communicator::isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1587 · function

```
request boost::mpi::communicator::isend(int dest,int tag,const T * values,int n) const
```

AST · строки 1587–1590

```
1589 Возвращает array_isend_impl(dest, tag, values, n, is_mpi_datatype<T>())
```

<a id="sym-1694651"></a>

## boost::mpi::communicator::irecv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1596 · function

```
request boost::mpi::communicator::irecv_impl(int source,int tag,T & value,mpl::true_) const
```

Возвращает результат request::make_trivial_recv с аргументами *this, source, tag, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1596–1599

```
1598 Возвращает request::make_trivial_recv(*this, source, tag, value)
```

<a id="sym-1694652"></a>

## boost::mpi::communicator::irecv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1603 · function

```
request boost::mpi::communicator::irecv_impl(int source,int tag,T & value,mpl::false_) const
```

Возвращает результат request::make_serialized с аргументами *this, source, tag, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1603–1606

```
1605 Возвращает request::make_serialized(*this, source, tag, value)
```

<a id="sym-1694653"></a>

## boost::mpi::communicator::irecv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1610 · function

```
request boost::mpi::communicator::irecv(int source,int tag,T & value) const
```

AST · строки 1610–1613

```
1612 Возвращает this->irecv_impl(source, tag, value, is_mpi_datatype<T>())
```

<a id="sym-1694654"></a>

## boost::mpi::communicator::array_irecv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1617 · function

```
request boost::mpi::communicator::array_irecv_impl(int source,int tag,T * values,int n,mpl::true_) const
```

Возвращает результат request::make_trivial_recv с аргументами *this, source, tag, values, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1617–1621

```
1620 Возвращает request::make_trivial_recv(*this, source, tag, values, n)
```

<a id="sym-1694655"></a>

## boost::mpi::communicator::array_irecv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1625 · function

```
request boost::mpi::communicator::array_irecv_impl(int source,int tag,T * values,int n,mpl::false_) const
```

Возвращает результат request::make_serialized_array с аргументами *this, source, tag, values, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1625–1629

```
1628 Возвращает request::make_serialized_array(*this, source, tag, values, n)
```

<a id="sym-1694656"></a>

## boost::mpi::communicator::irecv_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1633 · function

```
request boost::mpi::communicator::irecv_vector(int source,int tag,std::vector<T,A> & values,mpl::true_ primitive) const
```

Возвращает результат request::make_dynamic_primitive_array_recv с аргументами *this, source, tag, values. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1633–1637

```
1636 Возвращает request::make_dynamic_primitive_array_recv(*this, source, tag, values)
```

<a id="sym-1694657"></a>

## boost::mpi::communicator::irecv_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1641 · function

```
request boost::mpi::communicator::irecv_vector(int source,int tag,std::vector<T,A> & values,mpl::false_ no) const
```

Возвращает результат irecv_impl с аргументами source, tag, values, no. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1641–1645

```
1644 Возвращает irecv_impl(source, tag, values, no)
```

<a id="sym-1694658"></a>

## boost::mpi::communicator::irecv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1649 · function

```
request boost::mpi::communicator::irecv(int source,int tag,std::vector<T,A> & values) const
```

AST · строки 1649–1652

```
1651 Возвращает irecv_vector(source, tag, values, is_mpi_datatype<T>())
```

<a id="sym-1694659"></a>

## boost::mpi::communicator::irecv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/communicator.hpp, строка 1656 · function

```
request boost::mpi::communicator::irecv(int source,int tag,T * values,int n) const
```

AST · строки 1656–1659

```
1658 Возвращает this->array_irecv_impl(source, tag, values, n, is_mpi_datatype<T>())
```

<a id="sym-1694660"></a>

## boost::mpi::get_mpi_datatype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 189 · function

```
MPI_Datatype boost::mpi::get_mpi_datatype(const T & x)
```

AST · строки 189–193

```
191 Вызывает BOOST_MPL_ASSERT((is_mpi_datatype<T>))
192 Возвращает detail::mpi_datatype_cache().datatype(x)
```

<a id="sym-1694661"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 210 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(packed,MPI_PACKED,builtin)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694662"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 213 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(char,MPI_CHAR,builtin)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694663"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 217 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(bool,MPI_CXX_BOOL,logical)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
We need to pick a boolean type, MPI_CXX_BOOL seems appropriate
```

<a id="sym-1694664"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 220 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(short,MPI_SHORT,integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694665"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 223 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(int,MPI_INT,integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694666"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 226 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(long,MPI_LONG,integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694667"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 229 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(float,MPI_FLOAT,floating_point)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694668"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 232 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(double,MPI_DOUBLE,floating_point)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694669"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 235 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(long double,MPI_LONG_DOUBLE,floating_point)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694670"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 238 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(unsigned char,MPI_UNSIGNED_CHAR,builtin)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694671"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 241 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(unsigned short,MPI_UNSIGNED_SHORT,integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694672"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 244 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(unsigned,MPI_UNSIGNED,integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694673"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 247 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(unsigned long,MPI_UNSIGNED_LONG,integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694674"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 252 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(std::pair<BOOST_MPI_LIST2 (float,int)>,MPI_FLOAT_INT,builtin)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694675"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 255 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(std::pair<BOOST_MPI_LIST2 (double,int)>,MPI_DOUBLE_INT,builtin)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694676"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 258 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(std::pair<BOOST_MPI_LIST2 (long double,int)>,MPI_LONG_DOUBLE_INT,builtin)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1694677"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 289 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(wchar_t,MPI_WCHAR,builtin)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694678"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 295 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(long long,MPI_LONG_LONG_INT,builtin)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694679"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 298 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(__int64,MPI_LONG_LONG_INT,builtin)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694680"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 309 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(unsigned long long,MPI_UNSIGNED_LONG_LONG,builtin)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694681"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 313 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(unsigned __int64,MPI_UNSIGNED_LONG_LONG,builtin)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694682"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 318 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(signed char,MPI_SIGNED_CHAR,builtin)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694683"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 326 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(boost::serialization::library_version_type,get_mpi_datatype (uint_least16_t ()),integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

Комментарий исходника

```
direct support for special primitive data types of the serialization library
```

<a id="sym-1694684"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 327 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(boost::archive::version_type,get_mpi_datatype (uint_least8_t ()),integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694685"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 328 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(boost::archive::class_id_type,get_mpi_datatype (int_least16_t ()),integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694686"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 329 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(boost::archive::class_id_reference_type,get_mpi_datatype (int_least16_t ()),integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694687"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 330 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(boost::archive::class_id_optional_type,get_mpi_datatype (int_least16_t ()),integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694688"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 331 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(boost::archive::object_id_type,get_mpi_datatype (uint_least32_t ()),integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694689"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 332 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(boost::archive::object_reference_type,get_mpi_datatype (uint_least32_t ()),integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694690"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 333 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(boost::archive::tracking_type,get_mpi_datatype (bool ()),builtin)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694691"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 334 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(boost::serialization::collection_size_type,get_mpi_datatype (std::size_t ()),integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694692"></a>

## boost::mpi::BOOST_MPI_DATATYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype.hpp, строка 335 · prototype

```
boost::mpi::BOOST_MPI_DATATYPE(boost::serialization::item_version_type,get_mpi_datatype (uint_least8_t ()),integer)
```

[Одноимённые определения макроса](macros.md#macro-109)

<a id="sym-1694693"></a>

## boost::mpi::get_mpi_datatype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype_fwd.hpp, строка 28 · prototype

```
MPI_Datatype boost::mpi::get_mpi_datatype(const T & x)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694660)

<a id="sym-1694694"></a>

## boost::mpi::get_mpi_datatype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/datatype_fwd.hpp, строка 29 · function

```
MPI_Datatype boost::mpi::get_mpi_datatype()
```

AST · строки 29–30

```
30 Возвращает get_mpi_datatype(T())
```

<a id="sym-1694695"></a>

## boost::mpi::detail::c_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/antiques.hpp, строка 22 · function

```
T * boost::mpi::detail::c_data(std::vector<T,A> & v)
```

AST · строки 22–22

```
22 Возвращает v.empty() ? static_cast<T*>(0) : &(v[0])
```

<a id="sym-1694696"></a>

## boost::mpi::detail::c_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/antiques.hpp, строка 25 · function

```
T const * boost::mpi::detail::c_data(std::vector<T,A> const & v)
```

AST · строки 25–25

```
25 Возвращает v.empty() ? static_cast<T const*>(0) : &(v[0])
```

<a id="sym-1694697"></a>

## boost::mpi::detail::unconst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/antiques.hpp, строка 36 · function

```
void * boost::mpi::detail::unconst(void const * addr)
```

AST · строки 36–36

```
36 Возвращает const_cast<void*>(addr)
```

<a id="sym-1694698"></a>

## boost::mpi::binary_buffer_iprimitive::binary_buffer_iprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_iprimitive.hpp, строка 36 · function

```
boost::mpi::binary_buffer_iprimitive::binary_buffer_iprimitive(buffer_type & b,MPI_Comm const &,int position=0)
```

AST · строки 36–40

```
37 Инициализирует — : buffer_(b), position(position)
39 Пустое тело функции.
```

<a id="sym-1694699"></a>

## boost::mpi::binary_buffer_iprimitive::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_iprimitive.hpp, строка 42 · function

```
void * boost::mpi::binary_buffer_iprimitive::address()
```

Возвращает результат detail::c_data с аргументами buffer_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает detail::c_data(buffer_)
```

<a id="sym-1694700"></a>

## boost::mpi::binary_buffer_iprimitive::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_iprimitive.hpp, строка 47 · function

```
void const * boost::mpi::binary_buffer_iprimitive::address() const
```

Возвращает результат detail::c_data с аргументами buffer_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает detail::c_data(buffer_)
```

<a id="sym-1694701"></a>

## boost::mpi::binary_buffer_iprimitive::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_iprimitive.hpp, строка 52 · function

```
const std::size_t & boost::mpi::binary_buffer_iprimitive::size() const
```

Границы Ctags · строки 52–55

```
54 Возвращает size_ = buffer_.size()
```

<a id="sym-1694702"></a>

## boost::mpi::binary_buffer_iprimitive::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_iprimitive.hpp, строка 57 · function

```
void boost::mpi::binary_buffer_iprimitive::resize(std::size_t s)
```

Передаёт управление buffer_.resize с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает buffer_.resize(s)
```

<a id="sym-1694703"></a>

## boost::mpi::binary_buffer_iprimitive::load_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_iprimitive.hpp, строка 62 · function

```
void boost::mpi::binary_buffer_iprimitive::load_binary(void * address,std::size_t count)
```

Передаёт управление load_impl с аргументами address,count. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает load_impl(address,count)
```

<a id="sym-1694704"></a>

## boost::mpi::binary_buffer_iprimitive::load_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_iprimitive.hpp, строка 69 · function

```
void boost::mpi::binary_buffer_iprimitive::load_array(serialization::array_wrapper<T> const & x,unsigned int)
```

AST с фрагментами · строки 69–74

```
71 Вызывает BOOST_MPL_ASSERT((serialization::is_bitwise_serializable<BOOST_DEDUCED_TYPENAME remove_const<T>::type>))
72 Если (x.count())
73   Вызывает load_impl(x.address(), sizeof(T)*x.count())
```

<a id="sym-1694705"></a>

## boost::mpi::binary_buffer_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_iprimitive.hpp, строка 79 · function

```
void boost::mpi::binary_buffer_iprimitive::load(serialization::array_wrapper<T> const & x)
```

Передаёт управление load_array с аргументами x,0u. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает load_array(x,0u)
```

<a id="sym-1694706"></a>

## boost::mpi::binary_buffer_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_iprimitive.hpp, строка 86 · function

```
void boost::mpi::binary_buffer_iprimitive::load(T & t)
```

AST с фрагментами · строки 86–90

```
88 Вызывает BOOST_MPL_ASSERT((serialization::is_bitwise_serializable<BOOST_DEDUCED_TYPENAME remove_const<T>::type>))
89 Вызывает load_impl(&t, sizeof(T))
```

<a id="sym-1694707"></a>

## boost::mpi::binary_buffer_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_iprimitive.hpp, строка 93 · function

```
void boost::mpi::binary_buffer_iprimitive::load(std::basic_string<CharType> & s)
```

AST с фрагментами · строки 93–104

```
95 Объявляет — unsigned int l;
96 Вызывает load(l)
98 Ветка препроцессора — #if BOOST_WORKAROUND(_RWSTD_VER, BOOST_TESTED_AT(20101))
99   Если (NULL != s.data())
99     Операция — 
101 Вызывает s.resize(l)
103 Вызывает load_impl(const_cast<CharType *>(s.data()), l*sizeof(CharType))
```

<a id="sym-1694708"></a>

## boost::mpi::binary_buffer_iprimitive::load_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_iprimitive.hpp, строка 108 · function

```
void boost::mpi::binary_buffer_iprimitive::load_impl(void * p,int l)
```

AST · строки 108–114

```
110 Вызывает assert(position+l<=static_cast<int>(buffer_.size()))
111 Если (l)
112   Вызывает std::memcpy(p,&buffer_[position],l)
113 Обновляет position операцией += с l
```

<a id="sym-1694709"></a>

## boost::mpi::binary_buffer_oprimitive::binary_buffer_oprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_oprimitive.hpp, строка 36 · function

```
boost::mpi::binary_buffer_oprimitive::binary_buffer_oprimitive(buffer_type & b,MPI_Comm const &)
```

AST · строки 36–39

```
37 Инициализирует — : buffer_(b)
38 Пустое тело функции.
```

<a id="sym-1694710"></a>

## boost::mpi::binary_buffer_oprimitive::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_oprimitive.hpp, строка 41 · function

```
void const * boost::mpi::binary_buffer_oprimitive::address() const
```

Возвращает результат detail::c_data с аргументами buffer_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает detail::c_data(buffer_)
```

<a id="sym-1694711"></a>

## boost::mpi::binary_buffer_oprimitive::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_oprimitive.hpp, строка 46 · function

```
const std::size_t & boost::mpi::binary_buffer_oprimitive::size() const
```

Границы Ctags · строки 46–49

```
48 Возвращает size_ = buffer_.size()
```

<a id="sym-1694712"></a>

## boost::mpi::binary_buffer_oprimitive::size_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_oprimitive.hpp, строка 51 · function

```
const std::size_t * boost::mpi::binary_buffer_oprimitive::size_ptr() const
```

AST · строки 51–54

```
53 Возвращает &size()
```

<a id="sym-1694713"></a>

## boost::mpi::binary_buffer_oprimitive::save_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_oprimitive.hpp, строка 56 · function

```
void boost::mpi::binary_buffer_oprimitive::save_binary(void const * address,std::size_t count)
```

Передаёт управление save_impl с аргументами address,count. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает save_impl(address,count)
```

<a id="sym-1694714"></a>

## boost::mpi::binary_buffer_oprimitive::save_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_oprimitive.hpp, строка 63 · function

```
void boost::mpi::binary_buffer_oprimitive::save_array(serialization::array_wrapper<T> const & x,unsigned int)
```

AST с фрагментами · строки 63–69

```
66 Вызывает BOOST_MPL_ASSERT((serialization::is_bitwise_serializable<BOOST_DEDUCED_TYPENAME remove_const<T>::type>))
67 Если (x.count())
68   Вызывает save_impl(x.address(), x.count()*sizeof(T))
```

<a id="sym-1694715"></a>

## boost::mpi::binary_buffer_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_oprimitive.hpp, строка 72 · function

```
void boost::mpi::binary_buffer_oprimitive::save(serialization::array_wrapper<T> const & x)
```

Передаёт управление save_array с аргументами x,0u. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает save_array(x,0u)
```

<a id="sym-1694716"></a>

## boost::mpi::binary_buffer_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_oprimitive.hpp, строка 81 · function

```
void boost::mpi::binary_buffer_oprimitive::save(const T & t)
```

AST с фрагментами · строки 81–85

```
83 Вызывает BOOST_MPL_ASSERT((serialization::is_bitwise_serializable<BOOST_DEDUCED_TYPENAME remove_const<T>::type>))
84 Вызывает save_impl(&t, sizeof(T))
```

<a id="sym-1694717"></a>

## boost::mpi::binary_buffer_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_oprimitive.hpp, строка 88 · function

```
void boost::mpi::binary_buffer_oprimitive::save(const std::basic_string<CharType> & s)
```

AST · строки 88–93

```
90 Объявляет — unsigned int l = static_cast<unsigned int>(s.size());
91 Вызывает save(l)
92 Вызывает save_impl(s.data(),s.size()*sizeof(CharType))
```

<a id="sym-1694718"></a>

## boost::mpi::binary_buffer_oprimitive::save_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/binary_buffer_oprimitive.hpp, строка 97 · function

```
void boost::mpi::binary_buffer_oprimitive::save_impl(void const * p,int l)
```

AST · строки 97–101

```
99 Объявляет — char const* ptr = reinterpret_cast<char const*>(p);
100 Вызывает buffer_.insert(buffer_.end(),ptr,ptr+l)
```

<a id="sym-1694719"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/broadcast_sc.hpp, строка 18 · function

```
void boost::mpi::broadcast(const communicator & comm,const skeleton_proxy<T> & proxy,int root)
```

AST · строки 18–29

```
20 Если (comm.rank() == root)
21   Объявляет — packed_skeleton_oarchive oa(comm);
22   Операция — oa << proxy.object
23   Вызывает broadcast(comm, oa, root)
24 Иначе
25   Объявляет — packed_skeleton_iarchive ia(comm);
26   Вызывает broadcast(comm, ia, root)
27   Операция — ia >> proxy.object
```

<a id="sym-1694720"></a>

## boost::mpi::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/broadcast_sc.hpp, строка 33 · function

```
void boost::mpi::broadcast(const communicator & comm,skeleton_proxy<T> & proxy,int root)
```

AST · строки 33–37

```
35 Объявляет — const skeleton_proxy<T>& const_proxy(proxy);
36 Вызывает broadcast(comm, const_proxy, root)
```

<a id="sym-1694721"></a>

## boost::mpi::communicator::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/communicator_sc.hpp, строка 18 · function

```
void boost::mpi::communicator::send(int dest,int tag,const skeleton_proxy<T> & proxy) const
```

AST · строки 18–23

```
20 Объявляет — packed_skeleton_oarchive ar(*this);
21 Операция — ar << proxy.object
22 Вызывает send(dest, tag, ar)
```

<a id="sym-1694722"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/communicator_sc.hpp, строка 27 · function

```
status boost::mpi::communicator::recv(int source,int tag,const skeleton_proxy<T> & proxy) const
```

AST · строки 27–33

```
29 Объявляет — packed_skeleton_iarchive ar(*this);
30 Объявляет — status result = recv(source, tag, ar);
31 Операция — ar >> proxy.object
32 Возвращает result
```

<a id="sym-1694723"></a>

## boost::mpi::communicator::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/communicator_sc.hpp, строка 36 · function

```
status boost::mpi::communicator::recv(int source,int tag,skeleton_proxy<T> & proxy) const
```

AST · строки 36–42

```
38 Объявляет — packed_skeleton_iarchive ar(*this);
39 Объявляет — status result = recv(source, tag, ar);
40 Операция — ar >> proxy.object
41 Возвращает result
```

<a id="sym-1694724"></a>

## boost::mpi::communicator::isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/communicator_sc.hpp, строка 46 · function

```
request boost::mpi::communicator::isend(int dest,int tag,const skeleton_proxy<T> & proxy) const
```

AST · строки 46–55

```
48 Объявляет — shared_ptr<packed_skeleton_oarchive> archive(new packed_skeleton_oarchive(*this));
51 Операция — *archive << proxy.object
52 Объявляет — request result = isend(dest, tag, *archive);
53 Вызывает result.preserve(archive)
54 Возвращает result
```

<a id="sym-1694725"></a>

## boost::mpi::detail::computation_tree::computation_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/computation_tree.hpp, строка 22 · prototype

```
boost::mpi::detail::computation_tree::computation_tree(int rank,int size,int root,int branching_factor=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694726"></a>

## boost::mpi::detail::computation_tree::branching_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/computation_tree.hpp, строка 25 · function

```
int boost::mpi::detail::computation_tree::branching_factor() const
```

AST · строки 25–25

```
25 Возвращает branching_factor_
```

<a id="sym-1694727"></a>

## boost::mpi::detail::computation_tree::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/computation_tree.hpp, строка 28 · function

```
int boost::mpi::detail::computation_tree::level() const
```

AST · строки 28–28

```
28 Возвращает level_
```

<a id="sym-1694728"></a>

## boost::mpi::detail::computation_tree::level_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/computation_tree.hpp, строка 35 · prototype

```
int boost::mpi::detail::computation_tree::level_index(int n) const
```

Комментарий исходника

```
Returns the index corresponding to the n^th level of the tree.

@param n The level in the tree whose index will be returned.
```

<a id="sym-1694729"></a>

## boost::mpi::detail::computation_tree::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/computation_tree.hpp, строка 44 · prototype

```
int boost::mpi::detail::computation_tree::parent() const
```

Комментарий исходника

```
@brief Returns the parent of this process.

 @returns If this process is the root, returns itself. Otherwise,
 returns the process number that is the parent in the computation
 tree.
```

<a id="sym-1694730"></a>

## boost::mpi::detail::computation_tree::child_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/computation_tree.hpp, строка 47 · prototype

```
int boost::mpi::detail::computation_tree::child_begin() const
```

Комментарий исходника

```
Returns the index for the first child of this process.
```

<a id="sym-1694731"></a>

## boost::mpi::detail::content_oarchive::content_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/content_oarchive.hpp, строка 31 · function

```
boost::mpi::detail::content_oarchive::content_oarchive()
```

AST · строки 31–33

```
32 Инициализирует — : committed(false)
33 Пустое тело функции.
```

<a id="sym-1694732"></a>

## boost::mpi::detail::content_oarchive::get_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/content_oarchive.hpp, строка 35 · function

```
content boost::mpi::detail::content_oarchive::get_content()
```

AST · строки 35–44

```
37 Если (!committed)
40   Записывает в c значение this->get_mpi_datatype()
41   Записывает в committed значение true
43 Возвращает c
```

<a id="sym-1694733"></a>

## boost::mpi::get_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/content_oarchive.hpp, строка 53 · function

```
const content boost::mpi::get_content(const T & x)
```

AST · строки 53–58

```
55 Объявляет — detail::content_oarchive ar;
56 Операция — ar << x
57 Возвращает ar.get_content()
```

<a id="sym-1694734"></a>

## boost::mpi::detail::forward_iprimitive::forward_iprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_iprimitive.hpp, строка 33 · function

```
boost::mpi::detail::forward_iprimitive::forward_iprimitive(implementation_archive_type & ar)
```

AST · строки 33–35

```
34 Инициализирует — : implementation_archive(ar)
35 Пустое тело функции.
```

<a id="sym-1694735"></a>

## boost::mpi::detail::forward_iprimitive::load_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_iprimitive.hpp, строка 38 · function

```
void boost::mpi::detail::forward_iprimitive::load_binary(void * address,std::size_t count)
```

Передаёт управление implementation_archive.load_binary с аргументами address,count. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает implementation_archive.load_binary(address,count)
```

<a id="sym-1694736"></a>

## boost::mpi::detail::forward_iprimitive::load_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_iprimitive.hpp, строка 45 · function

```
void boost::mpi::detail::forward_iprimitive::load_array(serialization::array_wrapper<T> & x,unsigned int file_version)
```

Передаёт управление implementation_archive.load_array с аргументами x,file_version. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает implementation_archive.load_array(x,file_version)
```

<a id="sym-1694737"></a>

## boost::mpi::detail::forward_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_iprimitive.hpp, строка 61 · function

```
void boost::mpi::detail::forward_iprimitive::load(T & t)
```

AST · строки 61–64

```
63 Операция — implementation_archive >> t
```

<a id="sym-1694738"></a>

## boost::mpi::detail::forward_oprimitive::forward_oprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_oprimitive.hpp, строка 34 · function

```
boost::mpi::detail::forward_oprimitive::forward_oprimitive(implementation_archive_type & ar)
```

AST · строки 34–36

```
35 Инициализирует — : implementation_archive(ar)
36 Пустое тело функции.
```

<a id="sym-1694739"></a>

## boost::mpi::detail::forward_oprimitive::save_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_oprimitive.hpp, строка 39 · function

```
void boost::mpi::detail::forward_oprimitive::save_binary(const void * address,std::size_t count)
```

Передаёт управление implementation_archive.save_binary с аргументами address,count. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает implementation_archive.save_binary(address,count)
```

<a id="sym-1694740"></a>

## boost::mpi::detail::forward_oprimitive::save_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_oprimitive.hpp, строка 46 · function

```
void boost::mpi::detail::forward_oprimitive::save_array(serialization::array_wrapper<T> const & x,unsigned int file_version)
```

Передаёт управление implementation_archive.save_array с аргументами x,file_version. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает implementation_archive.save_array(x,file_version)
```

<a id="sym-1694741"></a>

## boost::mpi::detail::forward_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_oprimitive.hpp, строка 62 · function

```
void boost::mpi::detail::forward_oprimitive::save(const T & t)
```

AST · строки 62–65

```
64 Операция — implementation_archive << t
```

<a id="sym-1694742"></a>

## boost::mpi::detail::forward_skeleton_iarchive::forward_skeleton_iarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_skeleton_iarchive.hpp, строка 28 · function

```
boost::mpi::detail::forward_skeleton_iarchive::forward_skeleton_iarchive(implementation_archive_type & ar)
```

AST · строки 28–32

```
29 Инициализирует — : archive::detail::common_iarchive<Archive>(archive::no_header), implementation_archive(ar)
31 Пустое тело функции.
```

<a id="sym-1694743"></a>

## boost::mpi::detail::forward_skeleton_iarchive::load_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_skeleton_iarchive.hpp, строка 43 · function

```
void boost::mpi::detail::forward_skeleton_iarchive::load_override(T & t)
```

AST · строки 43–46

```
45 Вызывает archive::load(* this->This(), t)
```

<a id="sym-1694744"></a>

## boost::mpi::detail::forward_skeleton_iarchive::BOOST_ARCHIVE_FORWARD_IMPLEMENTATION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_skeleton_iarchive.hpp, строка 55 · function

```
archive::class_id_optional_type boost::mpi::detail::forward_skeleton_iarchive::BOOST_ARCHIVE_FORWARD_IMPLEMENTATION(archive::version_type)
```

Границы Ctags · строки 55–69

```
66 Объявляет — serialization::collection_size_type length(s.size());
67 Вызывает load_override(length)
68 Вызывает s.resize(length)
```

<a id="sym-1694745"></a>

## boost::mpi::detail::forward_skeleton_oarchive::forward_skeleton_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_skeleton_oarchive.hpp, строка 28 · function

```
boost::mpi::detail::forward_skeleton_oarchive::forward_skeleton_oarchive(implementation_archive_type & ar)
```

AST · строки 28–32

```
29 Инициализирует — : archive::detail::common_oarchive<Archive>(archive::no_header), implementation_archive(ar)
31 Пустое тело функции.
```

<a id="sym-1694746"></a>

## boost::mpi::detail::forward_skeleton_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_skeleton_oarchive.hpp, строка 43 · function

```
void boost::mpi::detail::forward_skeleton_oarchive::save_override(T const & t)
```

AST · строки 43–46

```
45 Вызывает archive::save(* this->This(), t)
```

<a id="sym-1694747"></a>

## boost::mpi::detail::forward_skeleton_oarchive::BOOST_ARCHIVE_FORWARD_IMPLEMENTATION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/forward_skeleton_oarchive.hpp, строка 55 · function

```
archive::class_id_optional_type boost::mpi::detail::forward_skeleton_oarchive::BOOST_ARCHIVE_FORWARD_IMPLEMENTATION(archive::version_type)
```

Границы Ctags · строки 55–67

```
66 Вызывает save_override(serialization::collection_size_type(t.size()))
```

<a id="sym-1694748"></a>

## boost::mpi::detail::ignore_iprimitive::ignore_iprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/ignore_iprimitive.hpp, строка 30 · function

```
boost::mpi::detail::ignore_iprimitive::ignore_iprimitive()
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-1694749"></a>

## boost::mpi::detail::ignore_iprimitive::load_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/ignore_iprimitive.hpp, строка 35 · function

```
void boost::mpi::detail::ignore_iprimitive::load_binary(void *,std::size_t)
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-1694750"></a>

## boost::mpi::detail::ignore_iprimitive::load_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/ignore_iprimitive.hpp, строка 40 · function

```
void boost::mpi::detail::ignore_iprimitive::load_array(serialization::array_wrapper<T> &,unsigned int)
```

AST · строки 40–41

```
41 Пустое тело функции.
```

<a id="sym-1694751"></a>

## boost::mpi::detail::ignore_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/ignore_iprimitive.hpp, строка 47 · function

```
void boost::mpi::detail::ignore_iprimitive::load(T &)
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-1694752"></a>

## boost::mpi::detail::ignore_oprimitive::ignore_oprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/ignore_oprimitive.hpp, строка 29 · function

```
boost::mpi::detail::ignore_oprimitive::ignore_oprimitive()
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-1694753"></a>

## boost::mpi::detail::ignore_oprimitive::save_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/ignore_oprimitive.hpp, строка 33 · function

```
void boost::mpi::detail::ignore_oprimitive::save_binary(const void *,std::size_t)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1694754"></a>

## boost::mpi::detail::ignore_oprimitive::save_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/ignore_oprimitive.hpp, строка 39 · function

```
void boost::mpi::detail::ignore_oprimitive::save_array(serialization::array_wrapper<T> const &,unsigned int)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1694755"></a>

## boost::mpi::detail::ignore_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/ignore_oprimitive.hpp, строка 55 · function

```
void boost::mpi::detail::ignore_oprimitive::save(const T &)
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-1694756"></a>

## boost::mpi::detail::ignore_skeleton_oarchive::ignore_skeleton_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/ignore_skeleton_oarchive.hpp, строка 28 · function

```
boost::mpi::detail::ignore_skeleton_oarchive::ignore_skeleton_oarchive()
```

AST · строки 28–31

```
29 Инициализирует — : archive::detail::common_oarchive<Archive>(archive::no_header)
30 Пустое тело функции.
```

<a id="sym-1694757"></a>

## boost::mpi::detail::ignore_skeleton_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/ignore_skeleton_oarchive.hpp, строка 41 · function

```
void boost::mpi::detail::ignore_skeleton_oarchive::save_override(T const & t)
```

AST · строки 41–44

```
43 Вызывает archive::save(* this->This(), t)
```

<a id="sym-1694758"></a>

## boost::mpi::detail::ignore_skeleton_oarchive::BOOST_ARCHIVE_IGNORE_IMPLEMENTATION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/ignore_skeleton_oarchive.hpp, строка 51 · function

```
archive::class_id_optional_type boost::mpi::detail::ignore_skeleton_oarchive::BOOST_ARCHIVE_IGNORE_IMPLEMENTATION(archive::version_type)
```

Границы Ctags · строки 51–66

```
64 Если (s.size())
65   Вызывает save_override(serialization::make_array(s.data(),s.size()))
```

<a id="sym-1694759"></a>

## boost::mpi::detail::type_info_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_cache.hpp, строка 38 · function

```
bool boost::mpi::detail::type_info_compare::operator ()(std::type_info const * lhs,std::type_info const * rhs) const
```

Возвращает результат lhs->before с аргументами *rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает lhs->before(*rhs)
```

<a id="sym-1694760"></a>

## boost::mpi::detail::mpi_datatype_map::mpi_datatype_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_cache.hpp, строка 56 · prototype

```
boost::mpi::detail::mpi_datatype_map::mpi_datatype_map()
```

Вхождение вызова · строки 56–56

```
56 В теле другой функции вызывается mpi_datatype_map(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1694761"></a>

## boost::mpi::detail::mpi_datatype_map::~mpi_datatype_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_cache.hpp, строка 57 · prototype

```
boost::mpi::detail::mpi_datatype_map::~mpi_datatype_map()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694762"></a>

## boost::mpi::detail::mpi_datatype_map::datatype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_cache.hpp, строка 60 · function

```
MPI_Datatype boost::mpi::detail::mpi_datatype_map::datatype(const T & x=T (),typename boost::enable_if<is_mpi_builtin_datatype<T>>::type * =0)
```

AST · строки 60–63

```
62 Возвращает get_mpi_datatype<T>(x)
```

<a id="sym-1694763"></a>

## boost::mpi::detail::mpi_datatype_map::datatype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_cache.hpp, строка 66 · function

```
MPI_Datatype boost::mpi::detail::mpi_datatype_map::datatype(const T & x=T (),typename boost::disable_if<is_mpi_builtin_datatype<T>>::type * =0)
```

AST · строки 66–81

```
68 Вызывает BOOST_MPL_ASSERT((is_mpi_datatype<T>))
71 Объявляет — std::type_info const* t = &typeid(T);
72 Объявляет — MPI_Datatype datatype = get(t);
73 Если (datatype == MPI_DATATYPE_NULL)
75   Объявляет — mpi_datatype_oarchive ar(x);
76   Записывает в datatype значение ar.get_mpi_datatype()
77   Вызывает set(t, datatype)
80 Возвращает datatype
```

<a id="sym-1694764"></a>

## boost::mpi::detail::mpi_datatype_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_cache.hpp, строка 83 · prototype

```
void boost::mpi::detail::mpi_datatype_map::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694765"></a>

## boost::mpi::detail::mpi_datatype_map::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_cache.hpp, строка 86 · prototype

```
MPI_Datatype boost::mpi::detail::mpi_datatype_map::get(const std::type_info * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694766"></a>

## boost::mpi::detail::mpi_datatype_map::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_cache.hpp, строка 87 · prototype

```
void boost::mpi::detail::mpi_datatype_map::set(const std::type_info * t,MPI_Datatype datatype)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 77](symbols-1695.md#sym-1694763)

<a id="sym-1694767"></a>

## boost::mpi::detail::mpi_datatype_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_cache.hpp, строка 91 · prototype

```
BOOST_MPI_DECL mpi_datatype_map & boost::mpi::detail::mpi_datatype_cache()
```

Комментарий исходника

```
Retrieve the MPI datatype cache
```

<a id="sym-1694768"></a>

## boost::mpi::detail::mpi_datatype_oarchive::mpi_datatype_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_oarchive.hpp, строка 38 · function

```
boost::mpi::detail::mpi_datatype_oarchive::mpi_datatype_oarchive(const T & x)
```

AST · строки 38–43

```
39 Инициализирует — : mpi_datatype_primitive(&x)
41 Вызывает BOOST_MPL_ASSERT((is_mpi_datatype<T>))
42 Операция — *this << x
```

<a id="sym-1694769"></a>

## boost::mpi::detail::mpi_datatype_oarchive::save_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_oarchive.hpp, строка 46 · function

```
void boost::mpi::detail::mpi_datatype_oarchive::save_override(T const & t)
```

AST · строки 46–49

```
48 Вызывает save_enum(t,boost::is_enum<T>())
```

<a id="sym-1694770"></a>

## boost::mpi::detail::mpi_datatype_oarchive::save_enum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_oarchive.hpp, строка 52 · function

```
void boost::mpi::detail::mpi_datatype_oarchive::save_enum(T const & t,mpl::false_)
```

AST · строки 52–55

```
54 Вызывает ignore_skeleton_oarchive<mpi_datatype_oarchive>::save_override(t)
```

<a id="sym-1694771"></a>

## boost::mpi::detail::mpi_datatype_oarchive::save_enum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_oarchive.hpp, строка 58 · function

```
void boost::mpi::detail::mpi_datatype_oarchive::save_enum(T const & t,mpl::true_)
```

AST · строки 58–64

```
61 Операция — typedef typename boost::uint_t<8*sizeof(T)>::least int_type;
62 Вызывает BOOST_STATIC_ASSERT((sizeof(T)==sizeof(int_type)))
63 Вызывает this->save(*reinterpret_cast<int_type const*>(&t))
```

<a id="sym-1694772"></a>

## boost::mpi::detail::mpi_datatype_primitive::mpi_datatype_primitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_primitive.hpp, строка 44 · function

```
boost::mpi::detail::mpi_datatype_primitive::mpi_datatype_primitive()
```

AST · строки 44–47

```
45 Инициализирует — : is_committed(false), origin(0)
47 Пустое тело функции.
```

<a id="sym-1694773"></a>

## boost::mpi::detail::mpi_datatype_primitive::mpi_datatype_primitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_primitive.hpp, строка 49 · function

```
boost::mpi::detail::mpi_datatype_primitive::mpi_datatype_primitive(void const * orig)
```

AST · строки 49–58

```
50 Инициализирует — : is_committed(false), origin()
53 Ветка препроцессора — #if BOOST_MPI_VERSION >= 2
54   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Get_address,(const_cast<void*>(orig), &origin))
55   Ветка препроцессора — #else
56     Вызывает BOOST_MPI_CHECK_RESULT(MPI_Address,(const_cast<void*>(orig), &origin))
```

<a id="sym-1694774"></a>

## boost::mpi::detail::mpi_datatype_primitive::save_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_primitive.hpp, строка 60 · function

```
void boost::mpi::detail::mpi_datatype_primitive::save_binary(void const * address,std::size_t count)
```

Передаёт управление save_impl с аргументами address,MPI_BYTE,count. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает save_impl(address,MPI_BYTE,count)
```

<a id="sym-1694775"></a>

## boost::mpi::detail::mpi_datatype_primitive::save_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_primitive.hpp, строка 67 · function

```
void boost::mpi::detail::mpi_datatype_primitive::save_array(serialization::array_wrapper<T> const & x,unsigned int)
```

AST · строки 67–71

```
69 Если (x.count())
70   Вызывает save_impl(x.address(), boost::mpi::get_mpi_datatype(*x.address()), x.count())
```

<a id="sym-1694776"></a>

## boost::mpi::detail::mpi_datatype_primitive::get_mpi_datatype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_primitive.hpp, строка 76 · function

```
MPI_Datatype boost::mpi::detail::mpi_datatype_primitive::get_mpi_datatype()
```

AST · строки 76–105

```
78 Если (!is_committed)
80   Ветка препроцессора — #if BOOST_MPI_VERSION >= 2
81     Вызывает BOOST_MPI_CHECK_RESULT(MPI_Type_create_struct, ( addresses.size(), c_data(lengths), c_data(addresses), c_data(types), &datatype_ ))
89     Ветка препроцессора — #else
90       Вызывает BOOST_MPI_CHECK_RESULT(MPI_Type_struct, ( addresses.size(), c_data(lengths), c_data(addresses), c_data(types), &datatype_ ))
99   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Type_commit,(&datatype_))
101   Записывает в is_committed значение true
104 Возвращает datatype_
```

<a id="sym-1694777"></a>

## boost::mpi::detail::mpi_datatype_primitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_primitive.hpp, строка 109 · function

```
void boost::mpi::detail::mpi_datatype_primitive::save(const T & t)
```

AST · строки 109–112

```
111 Вызывает save_impl(&t, boost::mpi::get_mpi_datatype(t), 1)
```

<a id="sym-1694778"></a>

## boost::mpi::detail::mpi_datatype_primitive::save_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_primitive.hpp, строка 116 · function

```
void boost::mpi::detail::mpi_datatype_primitive::save_impl(void const * p,MPI_Datatype t,int l)
```

AST · строки 116–131

```
118 Вызывает BOOST_ASSERT ( !is_committed )
122 Объявляет — MPI_Aint a;
123 Ветка препроцессора — #if BOOST_MPI_VERSION >= 2
124   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Get_address,(const_cast<void*>(p), &a))
125   Ветка препроцессора — #else
126     Вызывает BOOST_MPI_CHECK_RESULT(MPI_Address,(const_cast<void*>(p), &a))
128 Вызывает addresses.push_back(a-origin)
129 Вызывает types.push_back(t)
130 Вызывает lengths.push_back(l)
```

<a id="sym-1694779"></a>

## boost::mpi::detail::mpi_datatype_primitive::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/mpi_datatype_primitive.hpp, строка 134 · function

```
T * boost::mpi::detail::mpi_datatype_primitive::get_data(std::vector<T> & v)
```

Возвращает результат detail::c_data с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает detail::c_data(v)
```

<a id="sym-1694780"></a>

## boost::mpi::detail::sizes2offsets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/offsets.hpp, строка 20 · prototype

```
BOOST_MPI_DECL void boost::mpi::detail::sizes2offsets(int const * sizes,int * offsets,int n)
```

Комментарий исходника

```
Convert a sequence of sizes [S0..Sn] to a sequence displacement
[O0..On] where O[0] = 0 and O[k+1] = O[k]+S[k].
```

<a id="sym-1694781"></a>

## boost::mpi::detail::sizes2offsets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/offsets.hpp, строка 23 · prototype

```
BOOST_MPI_DECL void boost::mpi::detail::sizes2offsets(std::vector<int> const & sizes,std::vector<int> & offsets)
```

Комментарий исходника

```
Same as size2offset(sizes.data(), offsets.data(), sizes.size())
```

<a id="sym-1694782"></a>

## boost::mpi::detail::offsets2skipped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/offsets.hpp, строка 29 · prototype

```
void boost::mpi::detail::offsets2skipped(int const * sizes,int const * offsets,int * skipped,int n)
```

Комментарий исходника

```
Given a sequence of sizes (typically the number of records dispatched
to each process in a scater) and a sequence of displacements (typically the
slot index at with those record starts), convert the later to a number
of skipped slots.
```

<a id="sym-1694783"></a>

## boost::mpi::detail::make_offsets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/offsets.hpp, строка 36 · prototype

```
BOOST_MPI_DECL int * boost::mpi::detail::make_offsets(communicator const & comm,int const * sizes,int const * displs,int root=-1)
```

Комментарий исходника

```
Reconstruct offsets from sizes assuming no padding.
Only takes place if on the root process and if
displs are not already provided.
If memory was allocated, returns a pointer to it
otherwise null.
```

<a id="sym-1694784"></a>

## boost::mpi::detail::make_skipped_slots

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/offsets.hpp, строка 43 · prototype

```
int * boost::mpi::detail::make_skipped_slots(communicator const & comm,int const * sizes,int const * displs,int root=-1)
```

Комментарий исходника

```
Reconstruct skip slots from sizes and offsets.
Only takes place if on the root process and if
displs are provided.
If memory was allocated, returns a pointer to it
otherwise null.
```

<a id="sym-1694785"></a>

## boost::mpi::packed_iprimitive::packed_iprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_iprimitive.hpp, строка 33 · function

```
boost::mpi::packed_iprimitive::packed_iprimitive(buffer_type & b,MPI_Comm const & comm,int position=0)
```

AST · строки 33–38

```
34 Инициализирует — : buffer_(b), comm(comm), position(position)
37 Пустое тело функции.
```

<a id="sym-1694786"></a>

## boost::mpi::packed_iprimitive::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_iprimitive.hpp, строка 40 · function

```
void * boost::mpi::packed_iprimitive::address()
```

Возвращает результат detail::c_data с аргументами buffer_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает detail::c_data(buffer_)
```

<a id="sym-1694787"></a>

## boost::mpi::packed_iprimitive::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_iprimitive.hpp, строка 45 · function

```
void const * boost::mpi::packed_iprimitive::address() const
```

Возвращает результат detail::c_data с аргументами buffer_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает detail::c_data(buffer_)
```

<a id="sym-1694788"></a>

## boost::mpi::packed_iprimitive::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_iprimitive.hpp, строка 50 · function

```
const std::size_t & boost::mpi::packed_iprimitive::size() const
```

Границы Ctags · строки 50–53

```
52 Возвращает size_ = buffer_.size()
```

<a id="sym-1694789"></a>

## boost::mpi::packed_iprimitive::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_iprimitive.hpp, строка 55 · function

```
void boost::mpi::packed_iprimitive::resize(std::size_t s)
```

Передаёт управление buffer_.resize с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает buffer_.resize(s)
```

<a id="sym-1694790"></a>

## boost::mpi::packed_iprimitive::load_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_iprimitive.hpp, строка 60 · function

```
void boost::mpi::packed_iprimitive::load_binary(void * address,std::size_t count)
```

Передаёт управление load_impl с аргументами address,MPI_BYTE,count. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает load_impl(address,MPI_BYTE,count)
```

<a id="sym-1694791"></a>

## boost::mpi::packed_iprimitive::load_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_iprimitive.hpp, строка 67 · function

```
void boost::mpi::packed_iprimitive::load_array(serialization::array_wrapper<T> const & x,unsigned int)
```

AST · строки 67–71

```
69 Если (x.count())
70   Вызывает load_impl(x.address(), get_mpi_datatype(*x.address()), x.count())
```

<a id="sym-1694792"></a>

## boost::mpi::packed_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_iprimitive.hpp, строка 85 · function

```
void boost::mpi::packed_iprimitive::load(T & t)
```

AST · строки 85–88

```
87 Вызывает load_impl(&t, get_mpi_datatype(t), 1)
```

<a id="sym-1694793"></a>

## boost::mpi::packed_iprimitive::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_iprimitive.hpp, строка 91 · function

```
void boost::mpi::packed_iprimitive::load(std::basic_string<CharType> & s)
```

AST · строки 91–100

```
93 Объявляет — unsigned int l;
94 Вызывает load(l)
95 Вызывает s.resize(l)
97 Если (l)
98   Вызывает load_impl(const_cast<CharType *>(s.data()), get_mpi_datatype(CharType()),l)
```

<a id="sym-1694794"></a>

## boost::mpi::packed_iprimitive::load_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_iprimitive.hpp, строка 104 · function

```
void boost::mpi::packed_iprimitive::load_impl(void * p,MPI_Datatype t,int l)
```

AST · строки 104–108

```
106 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Unpack, (const_cast<char*>(detail::c_data(buffer_)), buffer_.size(), &position, p, l, t, comm))
```

<a id="sym-1694795"></a>

## boost::mpi::packed_oprimitive::packed_oprimitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_oprimitive.hpp, строка 33 · function

```
boost::mpi::packed_oprimitive::packed_oprimitive(buffer_type & b,MPI_Comm const & comm)
```

AST · строки 33–37

```
34 Инициализирует — : buffer_(b), comm(comm)
36 Пустое тело функции.
```

<a id="sym-1694796"></a>

## boost::mpi::packed_oprimitive::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_oprimitive.hpp, строка 39 · function

```
void const * boost::mpi::packed_oprimitive::address() const
```

Возвращает результат detail::c_data с аргументами buffer_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает detail::c_data(buffer_)
```

<a id="sym-1694797"></a>

## boost::mpi::packed_oprimitive::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_oprimitive.hpp, строка 44 · function

```
const std::size_t & boost::mpi::packed_oprimitive::size() const
```

Границы Ctags · строки 44–47

```
46 Возвращает size_ = buffer_.size()
```

<a id="sym-1694798"></a>

## boost::mpi::packed_oprimitive::size_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_oprimitive.hpp, строка 49 · function

```
const std::size_t * boost::mpi::packed_oprimitive::size_ptr() const
```

AST · строки 49–52

```
51 Возвращает &size()
```

<a id="sym-1694799"></a>

## boost::mpi::packed_oprimitive::save_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_oprimitive.hpp, строка 54 · function

```
void boost::mpi::packed_oprimitive::save_binary(void const * address,std::size_t count)
```

Передаёт управление save_impl с аргументами address,MPI_BYTE,count. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает save_impl(address,MPI_BYTE,count)
```

<a id="sym-1694800"></a>

## boost::mpi::packed_oprimitive::save_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_oprimitive.hpp, строка 61 · function

```
void boost::mpi::packed_oprimitive::save_array(serialization::array_wrapper<T> const & x,unsigned int)
```

AST · строки 61–65

```
63 Если (x.count())
64   Вызывает save_impl(x.address(), get_mpi_datatype(*x.address()), x.count())
```

<a id="sym-1694801"></a>

## boost::mpi::packed_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_oprimitive.hpp, строка 78 · function

```
void boost::mpi::packed_oprimitive::save(const T & t)
```

AST · строки 78–81

```
80 Вызывает save_impl(&t, get_mpi_datatype<T>(t), 1)
```

<a id="sym-1694802"></a>

## boost::mpi::packed_oprimitive::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_oprimitive.hpp, строка 84 · function

```
void boost::mpi::packed_oprimitive::save(const std::basic_string<CharType> & s)
```

AST · строки 84–90

```
86 Объявляет — unsigned int l = static_cast<unsigned int>(s.size());
87 Вызывает save(l)
88 Если (l)
89   Вызывает save_impl(s.data(),get_mpi_datatype(CharType()),s.size())
```

<a id="sym-1694803"></a>

## boost::mpi::packed_oprimitive::save_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_oprimitive.hpp, строка 94 · function

```
void boost::mpi::packed_oprimitive::save_impl(void const * p,MPI_Datatype t,int l)
```

AST · строки 94–113

```
97 Объявляет — int memory_needed;
98 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Pack_size,(l,t,comm,&memory_needed))
100 Объявляет — int position = buffer_.size();
101 Вызывает buffer_.resize(position + memory_needed)
104 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Pack, (const_cast<void*>(p),l,t, detail::c_data(buffer_), buffer_.size(), &position,comm))
110 Вызывает BOOST_ASSERT(std::size_t(position) <= buffer_.size())
111 Если (std::size_t(position) < buffer_.size())
112   Вызывает buffer_.resize(position)
```

<a id="sym-1694804"></a>

## boost::mpi::packed_oprimitive::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/packed_oprimitive.hpp, строка 115 · function

```
buffer_type::value_type * boost::mpi::packed_oprimitive::get_data(buffer_type & b)
```

Возвращает результат detail::c_data с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает detail::c_data(b)
```

<a id="sym-1694805"></a>

## boost::mpi::detail::packed_archive_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/point_to_point.hpp, строка 25 · prototype

```
BOOST_MPI_DECL void boost::mpi::detail::packed_archive_send(communicator const & comm,int dest,int tag,const packed_oarchive & ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694806"></a>

## boost::mpi::detail::packed_archive_isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/point_to_point.hpp, строка 36 · prototype

```
BOOST_MPI_DECL request boost::mpi::detail::packed_archive_isend(communicator const & comm,int dest,int tag,const packed_oarchive & ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694807"></a>

## boost::mpi::detail::packed_archive_isend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/point_to_point.hpp, строка 43 · prototype

```
BOOST_MPI_DECL request boost::mpi::detail::packed_archive_isend(communicator const & comm,int dest,int tag,const packed_iarchive & ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694808"></a>

## boost::mpi::detail::packed_archive_recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/point_to_point.hpp, строка 48 · prototype

```
BOOST_MPI_DECL void boost::mpi::detail::packed_archive_recv(communicator const & comm,int source,int tag,packed_iarchive & ar,MPI_Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694809"></a>

## boost::mpi::detail::serialized_irecv_data::serialized_irecv_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 25 · function

```
boost::mpi::detail::serialized_irecv_data::serialized_irecv_data(const communicator & comm,T & value)
```

AST · строки 25–26

```
26 Инициализирует — : m_ia(comm), m_value(value)
26 Пустое тело функции.
```

<a id="sym-1694810"></a>

## boost::mpi::detail::serialized_irecv_data::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 28 · function

```
void boost::mpi::detail::serialized_irecv_data::deserialize(status & stat)
```

AST · строки 28–32

```
30 Операция — m_ia >> m_value
31 Записывает в stat.m_count значение 1
```

<a id="sym-1694811"></a>

## boost::mpi::detail::serialized_irecv_data::serialized_irecv_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 42 · function

```
boost::mpi::detail::serialized_irecv_data::serialized_irecv_data(communicator const &,packed_iarchive & ia)
```

AST · строки 42–42

```
42 Инициализирует — : m_ia(ia)
42 Пустое тело функции.
```

<a id="sym-1694812"></a>

## boost::mpi::detail::serialized_irecv_data::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 44 · function

```
void boost::mpi::detail::serialized_irecv_data::deserialize(status &)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1694813"></a>

## boost::mpi::detail::serialized_array_irecv_data::serialized_array_irecv_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 57 · function

```
boost::mpi::detail::serialized_array_irecv_data::serialized_array_irecv_data(const communicator & comm,T * values,int n)
```

AST · строки 57–58

```
58 Инициализирует — : m_count(0), m_ia(comm), m_values(values), m_nb(n)
58 Пустое тело функции.
```

<a id="sym-1694814"></a>

## boost::mpi::detail::serialized_array_irecv_data::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 60 · prototype

```
void boost::mpi::detail::serialized_array_irecv_data::deserialize(status & stat)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694815)

<a id="sym-1694815"></a>

## boost::mpi::detail::serialized_array_irecv_data::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 69 · function

```
void boost::mpi::detail::serialized_array_irecv_data::deserialize(status & stat)
```

AST · строки 69–77

```
71 Объявляет — T* v = m_values;
72 Объявляет — T* end = m_values+m_nb;
73 Цикл с условием — while (v < end)
74   Операция — m_ia >> *v++
76 Записывает в stat.m_count значение m_nb
```

<a id="sym-1694816"></a>

## boost::mpi::detail::dynamic_array_irecv_data::dynamic_array_irecv_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 90 · function

```
boost::mpi::detail::dynamic_array_irecv_data::dynamic_array_irecv_data(std::vector<T,A> & values)
```

AST · строки 90–91

```
91 Инициализирует — : m_count(-1), m_values(values)
91 Пустое тело функции.
```

<a id="sym-1694817"></a>

## boost::mpi::detail::serialized_irecv_data::serialized_irecv_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 100 · function

```
boost::mpi::detail::serialized_irecv_data::serialized_irecv_data(const communicator & comm,skeleton_proxy<T> proxy)
```

AST · строки 100–101

```
101 Инициализирует — : m_isa(comm), m_ia(m_isa.get_skeleton()), m_proxy(proxy)
101 Пустое тело функции.
```

<a id="sym-1694818"></a>

## boost::mpi::detail::serialized_irecv_data::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 103 · function

```
void boost::mpi::detail::serialized_irecv_data::deserialize(status & stat)
```

AST · строки 103–107

```
105 Операция — m_isa >> m_proxy.object
106 Записывает в stat.m_count значение 1
```

<a id="sym-1694819"></a>

## boost::mpi::detail::serialized_irecv_data::serialized_irecv_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 121 · function

```
boost::mpi::detail::serialized_irecv_data::serialized_irecv_data(const communicator & comm,const skeleton_proxy<T> & proxy)
```

AST · строки 121–122

```
122 Инициализирует — : inherited(comm, proxy)
122 Пустое тело функции.
```

<a id="sym-1694820"></a>

## boost::mpi::request::probe_handler::probe_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 134 · function

```
boost::mpi::request::probe_handler::probe_handler(communicator const & comm,int source,int tag,I1 & i1)
```

AST · строки 134–138

```
135 Инициализирует — : Data(comm, i1), m_comm(comm), m_source(source), m_tag(tag)
138 Пустое тело функции.
```

<a id="sym-1694821"></a>

## boost::mpi::request::probe_handler::probe_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 141 · function

```
boost::mpi::request::probe_handler::probe_handler(communicator const & comm,int source,int tag,I1 & i1,I2 & i2)
```

AST · строки 141–145

```
142 Инициализирует — : Data(comm, i1, i2), m_comm(comm), m_source(source), m_tag(tag)
145 Пустое тело функции.
```

<a id="sym-1694822"></a>

## boost::mpi::request::probe_handler::active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 148 · function

```
bool boost::mpi::request::probe_handler::active() const
```

Результат определяет оператор != для левого операнда m_source и правого операнда MPI_PROC_NULL.

AST · строки 148–148

```
148 Возвращает m_source != MPI_PROC_NULL
```

<a id="sym-1694823"></a>

## boost::mpi::request::probe_handler::trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 149 · function

```
optional<MPI_Request &> boost::mpi::request::probe_handler::trivial()
```

AST · строки 149–149

```
149 Возвращает boost::none
```

<a id="sym-1694824"></a>

## boost::mpi::request::probe_handler::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 150 · function

```
void boost::mpi::request::probe_handler::cancel()
```

Выполняет присваивание m_source из MPI_PROC_NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–150

```
150 Записывает в m_source значение MPI_PROC_NULL
```

<a id="sym-1694825"></a>

## boost::mpi::request::probe_handler::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 152 · function

```
status boost::mpi::request::probe_handler::wait()
```

AST · строки 152–157

```
153 Объявляет — MPI_Message msg;
154 Объявляет — status stat;
155 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Mprobe, (m_source,m_tag,m_comm,&msg,&stat.m_status))
156 Возвращает unpack(msg, stat)
```

<a id="sym-1694826"></a>

## boost::mpi::request::probe_handler::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 159 · function

```
optional<status> boost::mpi::request::probe_handler::test()
```

AST · строки 159–169

```
160 Объявляет — status stat;
161 Объявляет — int flag = 0;
162 Объявляет — MPI_Message msg;
163 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Improbe, (m_source,m_tag,m_comm,&flag,&msg,&stat.m_status))
164 Если (flag)
165   Возвращает unpack(msg, stat)
166 Иначе
167   Возвращает optional<status>()
```

<a id="sym-1694827"></a>

## boost::mpi::request::probe_handler::unpack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 174 · function

```
status boost::mpi::request::probe_handler::unpack(MPI_Message & msg,status & stat)
```

AST · строки 174–184

```
175 Объявляет — int count;
176 Объявляет — MPI_Datatype datatype = this->Data::datatype();
177 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Get_count, (&stat.m_status, datatype, &count))
178 Вызывает this->Data::resize(count)
179 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Mrecv, (this->Data::buffer(), count, datatype, &msg, &stat.m_status))
180 Вызывает this->Data::deserialize()
181 Записывает в m_source значение MPI_PROC_NULL
182 Записывает в stat.m_count значение 1
183 Возвращает stat
```

<a id="sym-1694828"></a>

## boost::mpi::detail::dynamic_primitive_array_data::dynamic_primitive_array_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 195 · function

```
boost::mpi::detail::dynamic_primitive_array_data::dynamic_primitive_array_data(communicator const &,A & arr)
```

AST · строки 195–195

```
195 Инициализирует — : m_buffer(arr)
195 Пустое тело функции.
```

<a id="sym-1694829"></a>

## boost::mpi::detail::dynamic_primitive_array_data::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 197 · function

```
void * boost::mpi::detail::dynamic_primitive_array_data::buffer()
```

Возвращает результат m_buffer.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает m_buffer.data()
```

<a id="sym-1694830"></a>

## boost::mpi::detail::dynamic_primitive_array_data::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 198 · function

```
void boost::mpi::detail::dynamic_primitive_array_data::resize(std::size_t sz)
```

Передаёт управление m_buffer.resize с аргументами sz. Сам вызов записан как отдельная инструкция.

AST · строки 198–198

```
198 Вызывает m_buffer.resize(sz)
```

<a id="sym-1694831"></a>

## boost::mpi::detail::dynamic_primitive_array_data::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 199 · function

```
void boost::mpi::detail::dynamic_primitive_array_data::deserialize()
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-1694832"></a>

## boost::mpi::detail::dynamic_primitive_array_data::datatype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 200 · function

```
MPI_Datatype boost::mpi::detail::dynamic_primitive_array_data::datatype()
```

AST · строки 200–200

```
200 Возвращает get_mpi_datatype<typename A::value_type>()
```

<a id="sym-1694833"></a>

## boost::mpi::detail::serialized_data::serialized_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 207 · function

```
boost::mpi::detail::serialized_data::serialized_data(communicator const & comm,T & value)
```

AST · строки 207–207

```
207 Инициализирует — : m_archive(comm), m_value(value)
207 Пустое тело функции.
```

<a id="sym-1694834"></a>

## boost::mpi::detail::serialized_data::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 209 · function

```
void * boost::mpi::detail::serialized_data::buffer()
```

Возвращает результат m_archive.address без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает m_archive.address()
```

<a id="sym-1694835"></a>

## boost::mpi::detail::serialized_data::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 210 · function

```
void boost::mpi::detail::serialized_data::resize(std::size_t sz)
```

Передаёт управление m_archive.resize с аргументами sz. Сам вызов записан как отдельная инструкция.

AST · строки 210–210

```
210 Вызывает m_archive.resize(sz)
```

<a id="sym-1694836"></a>

## boost::mpi::detail::serialized_data::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 211 · function

```
void boost::mpi::detail::serialized_data::deserialize()
```

AST · строки 211–211

```
211 Операция — m_archive >> m_value
```

<a id="sym-1694837"></a>

## boost::mpi::detail::serialized_data::datatype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 212 · function

```
MPI_Datatype boost::mpi::detail::serialized_data::datatype()
```

AST · строки 212–212

```
212 Возвращает MPI_PACKED
```

<a id="sym-1694838"></a>

## boost::mpi::detail::serialized_data::serialized_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 220 · function

```
boost::mpi::detail::serialized_data::serialized_data(communicator const & comm,packed_iarchive & ar)
```

AST · строки 220–220

```
220 Инициализирует — : m_archive(ar)
220 Пустое тело функции.
```

<a id="sym-1694839"></a>

## boost::mpi::detail::serialized_data::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 222 · function

```
void * boost::mpi::detail::serialized_data::buffer()
```

Возвращает результат m_archive.address без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает m_archive.address()
```

<a id="sym-1694840"></a>

## boost::mpi::detail::serialized_data::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 223 · function

```
void boost::mpi::detail::serialized_data::resize(std::size_t sz)
```

Передаёт управление m_archive.resize с аргументами sz. Сам вызов записан как отдельная инструкция.

AST · строки 223–223

```
223 Вызывает m_archive.resize(sz)
```

<a id="sym-1694841"></a>

## boost::mpi::detail::serialized_data::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 224 · function

```
void boost::mpi::detail::serialized_data::deserialize()
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-1694842"></a>

## boost::mpi::detail::serialized_data::datatype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 225 · function

```
MPI_Datatype boost::mpi::detail::serialized_data::datatype()
```

AST · строки 225–225

```
225 Возвращает MPI_PACKED
```

<a id="sym-1694843"></a>

## boost::mpi::detail::serialized_data::serialized_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 232 · function

```
boost::mpi::detail::serialized_data::serialized_data(communicator const & comm,skeleton_proxy<T> skel)
```

AST · строки 232–234

```
233 Инициализирует — : m_proxy(skel), m_archive(comm)
234 Пустое тело функции.
```

<a id="sym-1694844"></a>

## boost::mpi::detail::serialized_data::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 236 · function

```
void * boost::mpi::detail::serialized_data::buffer()
```

AST · строки 236–236

```
236 Возвращает m_archive.get_skeleton().address()
```

<a id="sym-1694845"></a>

## boost::mpi::detail::serialized_data::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 237 · function

```
void boost::mpi::detail::serialized_data::resize(std::size_t sz)
```

AST · строки 237–237

```
237 Вызывает m_archive.get_skeleton().resize(sz)
```

<a id="sym-1694846"></a>

## boost::mpi::detail::serialized_data::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 238 · function

```
void boost::mpi::detail::serialized_data::deserialize()
```

AST · строки 238–238

```
238 Операция — m_archive >> m_proxy.object
```

<a id="sym-1694847"></a>

## boost::mpi::detail::serialized_data::datatype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 239 · function

```
MPI_Datatype boost::mpi::detail::serialized_data::datatype()
```

AST · строки 239–239

```
239 Возвращает MPI_PACKED
```

<a id="sym-1694848"></a>

## boost::mpi::detail::serialized_data::serialized_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 249 · function

```
boost::mpi::detail::serialized_data::serialized_data(communicator const & comm,skeleton_proxy<T> skel)
```

AST · строки 249–250

```
250 Инициализирует — : super(comm, skel)
250 Пустое тело функции.
```

<a id="sym-1694849"></a>

## boost::mpi::detail::serialized_array_data::serialized_array_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 255 · function

```
boost::mpi::detail::serialized_array_data::serialized_array_data(communicator const & comm,T * values,int nb)
```

AST · строки 255–256

```
256 Инициализирует — : m_archive(comm), m_values(values), m_nb(nb)
256 Пустое тело функции.
```

<a id="sym-1694850"></a>

## boost::mpi::detail::serialized_array_data::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 258 · function

```
void * boost::mpi::detail::serialized_array_data::buffer()
```

Возвращает результат m_archive.address без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает m_archive.address()
```

<a id="sym-1694851"></a>

## boost::mpi::detail::serialized_array_data::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 259 · function

```
void boost::mpi::detail::serialized_array_data::resize(std::size_t sz)
```

Передаёт управление m_archive.resize с аргументами sz. Сам вызов записан как отдельная инструкция.

AST · строки 259–259

```
259 Вызывает m_archive.resize(sz)
```

<a id="sym-1694852"></a>

## boost::mpi::detail::serialized_array_data::deserialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 260 · function

```
void boost::mpi::detail::serialized_array_data::deserialize()
```

AST · строки 260–266

```
261 Объявляет — T* end = m_values + m_nb;
262 Объявляет — T* v = m_values;
263 Цикл с условием — while (v != end)
264   Операция — m_archive >> *v++
```

<a id="sym-1694853"></a>

## boost::mpi::detail::serialized_array_data::datatype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 267 · function

```
MPI_Datatype boost::mpi::detail::serialized_array_data::datatype()
```

AST · строки 267–267

```
267 Возвращает MPI_PACKED
```

<a id="sym-1694854"></a>

## boost::mpi::request::legacy_handler::legacy_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 278 · prototype

```
boost::mpi::request::legacy_handler::legacy_handler(communicator const & comm,int source,int tag)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694887)

<a id="sym-1694855"></a>

## boost::mpi::request::legacy_handler::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 280 · function

```
void boost::mpi::request::legacy_handler::cancel()
```

AST · строки 280–286

```
281 Цикл — for (int i = 0; i < 2; ++i)
282   Если (m_requests[i] != MPI_REQUEST_NULL)
283     Вызывает BOOST_MPI_CHECK_RESULT(MPI_Cancel, (m_requests+i))
```

<a id="sym-1694856"></a>

## boost::mpi::request::legacy_handler::active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 288 · prototype

```
bool boost::mpi::request::legacy_handler::active() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1694857"></a>

## boost::mpi::request::legacy_handler::trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 289 · prototype

```
optional<MPI_Request &> boost::mpi::request::legacy_handler::trivial()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694858"></a>

## boost::mpi::request::legacy_serialized_handler::legacy_serialized_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 303 · function

```
boost::mpi::request::legacy_serialized_handler::legacy_serialized_handler(communicator const & comm,int source,int tag,T & value)
```

AST · строки 303–311

```
304 Инициализирует — : legacy_handler(comm, source, tag), extra(comm, value)
306 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Irecv, (&this->extra::m_count, 1, get_mpi_datatype(this->extra::m_count), source, tag, comm, m_requests+0))
```

<a id="sym-1694859"></a>

## boost::mpi::request::legacy_serialized_handler::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 313 · function

```
status boost::mpi::request::legacy_serialized_handler::wait()
```

AST · строки 313–333

```
314 Объявляет — status stat;
315 Если (m_requests[1] == MPI_REQUEST_NULL)
317   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Wait, (m_requests, &stat.m_status))
320   Вызывает this->extra::m_ia.resize(this->extra::m_count)
321   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Irecv, (this->extra::m_ia.address(), this->extra::m_ia.size(), MPI_PACKED, stat.source(), stat.tag(), MPI_Comm(m_comm), m_requests + 1))
328 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Wait, (m_requests + 1, &stat.m_status))
331 Вызывает this->deserialize(stat)
332 Возвращает stat
```

<a id="sym-1694860"></a>

## boost::mpi::request::legacy_serialized_handler::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 335 · function

```
optional<status> boost::mpi::request::legacy_serialized_handler::test()
```

AST · строки 335–362

```
336 Объявляет — status stat;
337 Объявляет — int flag = 0;
339 Если (m_requests[1] == MPI_REQUEST_NULL)
341   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Test, (m_requests, &flag, &stat.m_status))
343   Если (flag)
345     Вызывает this->extra::m_ia.resize(this->extra::m_count)
346     Вызывает BOOST_MPI_CHECK_RESULT(MPI_Irecv, (this->extra::m_ia.address(), this->extra::m_ia.size(),MPI_PACKED, stat.source(), stat.tag(), MPI_Comm(m_comm), m_requests + 1))
350   Иначе
351     Возвращает optional<status>()
355 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Test, (m_requests + 1, &flag, &stat.m_status))
357 Если (flag)
358   Вызывает this->deserialize(stat)
359   Возвращает stat
360 Иначе
361   Возвращает optional<status>()
```

<a id="sym-1694861"></a>

## boost::mpi::request::legacy_serialized_array_handler::legacy_serialized_array_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 372 · function

```
boost::mpi::request::legacy_serialized_array_handler::legacy_serialized_array_handler(communicator const & comm,int source,int tag,T * values,int n)
```

AST · строки 372–379

```
373 Инициализирует — : legacy_handler(comm, source, tag), extra(comm, values, n)
375 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Irecv, (&this->extra::m_count, 1, get_mpi_datatype(this->extra::m_count), source, tag, comm, m_requests+0))
```

<a id="sym-1694862"></a>

## boost::mpi::request::legacy_serialized_array_handler::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 381 · function

```
status boost::mpi::request::legacy_serialized_array_handler::wait()
```

AST · строки 381–401

```
382 Объявляет — status stat;
383 Если (m_requests[1] == MPI_REQUEST_NULL)
385   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Wait, (m_requests, &stat.m_status))
388   Вызывает this->extra::m_ia.resize(this->extra::m_count)
389   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Irecv, (this->extra::m_ia.address(), this->extra::m_ia.size(), MPI_PACKED, stat.source(), stat.tag(), MPI_Comm(m_comm), m_requests + 1))
396 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Wait, (m_requests + 1, &stat.m_status))
399 Вызывает this->deserialize(stat)
400 Возвращает stat
```

<a id="sym-1694863"></a>

## boost::mpi::request::legacy_serialized_array_handler::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 403 · function

```
optional<status> boost::mpi::request::legacy_serialized_array_handler::test()
```

AST · строки 403–430

```
404 Объявляет — status stat;
405 Объявляет — int flag = 0;
407 Если (m_requests[1] == MPI_REQUEST_NULL)
409   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Test, (m_requests, &flag, &stat.m_status))
411   Если (flag)
413     Вызывает this->extra::m_ia.resize(this->extra::m_count)
414     Вызывает BOOST_MPI_CHECK_RESULT(MPI_Irecv, (this->extra::m_ia.address(), this->extra::m_ia.size(),MPI_PACKED, stat.source(), stat.tag(), MPI_Comm(m_comm), m_requests + 1))
418   Иначе
419     Возвращает optional<status>()
423 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Test, (m_requests + 1, &flag, &stat.m_status))
425 Если (flag)
426   Вызывает this->deserialize(stat)
427   Возвращает stat
428 Иначе
429   Возвращает optional<status>()
```

<a id="sym-1694864"></a>

## boost::mpi::request::legacy_dynamic_primitive_array_handler::legacy_dynamic_primitive_array_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 441 · function

```
boost::mpi::request::legacy_dynamic_primitive_array_handler::legacy_dynamic_primitive_array_handler(communicator const & comm,int source,int tag,std::vector<T,A> & values)
```

AST · строки 441–448

```
442 Инициализирует — : legacy_handler(comm, source, tag), extra(values)
444 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Irecv, (&this->extra::m_count, 1, get_mpi_datatype(this->extra::m_count), source, tag, comm, m_requests+0))
```

<a id="sym-1694865"></a>

## boost::mpi::request::legacy_dynamic_primitive_array_handler::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 450 · function

```
status boost::mpi::request::legacy_dynamic_primitive_array_handler::wait()
```

AST · строки 450–467

```
451 Объявляет — status stat;
452 Если (m_requests[1] == MPI_REQUEST_NULL)
454   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Wait, (m_requests, &stat.m_status))
457   Вызывает this->extra::m_values.resize(this->extra::m_count)
458   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Irecv, (detail::c_data(this->extra::m_values), this->extra::m_values.size(), get_mpi_datatype<T>(), stat.source(), stat.tag(), MPI_Comm(m_comm), m_requests + 1))
464 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Wait, (m_requests + 1, &stat.m_status))
466 Возвращает stat
```

<a id="sym-1694866"></a>

## boost::mpi::request::legacy_dynamic_primitive_array_handler::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 469 · function

```
optional<status> boost::mpi::request::legacy_dynamic_primitive_array_handler::test()
```

AST · строки 469–495

```
470 Объявляет — status stat;
471 Объявляет — int flag = 0;
473 Если (m_requests[1] == MPI_REQUEST_NULL)
475   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Test, (m_requests, &flag, &stat.m_status))
477   Если (flag)
479     Вызывает this->extra::m_values.resize(this->extra::m_count)
480     Вызывает BOOST_MPI_CHECK_RESULT(MPI_Irecv, (detail::c_data(this->extra::m_values), this->extra::m_values.size(), get_mpi_datatype<T>(), stat.source(), stat.tag(), MPI_Comm(m_comm), m_requests + 1))
484   Иначе
485     Возвращает optional<status>()
489 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Test, (m_requests + 1, &flag, &stat.m_status))
491 Если (flag)
492   Возвращает stat
493 Иначе
494   Возвращает optional<status>()
```

<a id="sym-1694867"></a>

## boost::mpi::request::trivial_handler::trivial_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 501 · prototype

```
boost::mpi::request::trivial_handler::trivial_handler()
```

Вхождение вызова · строки 501–501

```
501 В теле другой функции вызывается trivial_handler(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1694868"></a>

## boost::mpi::request::trivial_handler::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 503 · prototype

```
status boost::mpi::request::trivial_handler::wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694869"></a>

## boost::mpi::request::trivial_handler::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 504 · prototype

```
optional<status> boost::mpi::request::trivial_handler::test()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694870"></a>

## boost::mpi::request::trivial_handler::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 505 · prototype

```
void boost::mpi::request::trivial_handler::cancel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694871"></a>

## boost::mpi::request::trivial_handler::active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 507 · prototype

```
bool boost::mpi::request::trivial_handler::active() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1694872"></a>

## boost::mpi::request::trivial_handler::trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 508 · prototype

```
optional<MPI_Request &> boost::mpi::request::trivial_handler::trivial()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694873"></a>

## boost::mpi::request::dynamic_handler::dynamic_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 516 · prototype

```
boost::mpi::request::dynamic_handler::dynamic_handler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694874"></a>

## boost::mpi::request::dynamic_handler::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 518 · prototype

```
status boost::mpi::request::dynamic_handler::wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694875"></a>

## boost::mpi::request::dynamic_handler::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 519 · prototype

```
optional<status> boost::mpi::request::dynamic_handler::test()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694876"></a>

## boost::mpi::request::dynamic_handler::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 520 · prototype

```
void boost::mpi::request::dynamic_handler::cancel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694877"></a>

## boost::mpi::request::dynamic_handler::active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 522 · prototype

```
bool boost::mpi::request::dynamic_handler::active() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1694878"></a>

## boost::mpi::request::dynamic_handler::trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 523 · prototype

```
optional<MPI_Request &> boost::mpi::request::dynamic_handler::trivial()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694879"></a>

## boost::mpi::request::make_serialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 531 · function

```
request boost::mpi::request::make_serialized(communicator const & comm,int source,int tag,T & value)
```

AST · строки 531–537

```
532 Ветка препроцессора — #if defined(BOOST_MPI_USE_IMPROBE)
533   Возвращает request(new probe_handler<detail::serialized_data<T> >(comm, source, tag, value))
534   Ветка препроцессора — #else
535     Возвращает request(new legacy_serialized_handler<T>(comm, source, tag, value))
```

<a id="sym-1694880"></a>

## boost::mpi::request::make_serialized_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 540 · function

```
request boost::mpi::request::make_serialized_array(communicator const & comm,int source,int tag,T * values,int n)
```

AST · строки 540–546

```
541 Ветка препроцессора — #if defined(BOOST_MPI_USE_IMPROBE)
542   Возвращает request(new probe_handler<detail::serialized_array_data<T> >(comm, source, tag, values, n))
543   Ветка препроцессора — #else
544     Возвращает request(new legacy_serialized_array_handler<T>(comm, source, tag, values, n))
```

<a id="sym-1694881"></a>

## boost::mpi::request::make_dynamic_primitive_array_recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 549 · function

```
request boost::mpi::request::make_dynamic_primitive_array_recv(communicator const & comm,int source,int tag,std::vector<T,A> & values)
```

AST · строки 549–556

```
551 Ветка препроцессора — #if defined(BOOST_MPI_USE_IMPROBE)
552   Возвращает request(new probe_handler<detail::dynamic_primitive_array_data<std::vector<T,A> > >(comm,source,tag,values))
553   Ветка препроцессора — #else
554     Возвращает request(new legacy_dynamic_primitive_array_handler<T,A>(comm, source, tag, values))
```

<a id="sym-1694882"></a>

## boost::mpi::request::make_trivial_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 560 · function

```
request boost::mpi::request::make_trivial_send(communicator const & comm,int dest,int tag,T const * values,int n)
```

AST · строки 560–567

```
561 Объявляет — trivial_handler* handler = new trivial_handler;
562 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Isend, (const_cast<T*>(values), n, get_mpi_datatype<T>(), dest, tag, comm, &handler->m_request))
566 Возвращает request(handler)
```

<a id="sym-1694883"></a>

## boost::mpi::request::make_trivial_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 571 · function

```
request boost::mpi::request::make_trivial_send(communicator const & comm,int dest,int tag,T const & value)
```

Возвращает результат make_trivial_send с аргументами comm, dest, tag, &value, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–573

```
572 Возвращает make_trivial_send(comm, dest, tag, &value, 1)
```

<a id="sym-1694884"></a>

## boost::mpi::request::make_trivial_recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 577 · function

```
request boost::mpi::request::make_trivial_recv(communicator const & comm,int dest,int tag,T * values,int n)
```

AST · строки 577–584

```
578 Объявляет — trivial_handler* handler = new trivial_handler;
579 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Irecv, (values, n, get_mpi_datatype<T>(), dest, tag, comm, &handler->m_request))
583 Возвращает request(handler)
```

<a id="sym-1694885"></a>

## boost::mpi::request::make_trivial_recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 588 · function

```
request boost::mpi::request::make_trivial_recv(communicator const & comm,int dest,int tag,T & value)
```

Возвращает результат make_trivial_recv с аргументами comm, dest, tag, &value, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–590

```
589 Возвращает make_trivial_recv(comm, dest, tag, &value, 1)
```

<a id="sym-1694886"></a>

## boost::mpi::request::make_dynamic_primitive_array_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 593 · function

```
request boost::mpi::request::make_dynamic_primitive_array_send(communicator const & comm,int dest,int tag,std::vector<T,A> const & values)
```

AST · строки 593–617

```
595 Ветка препроцессора — #if defined(BOOST_MPI_USE_IMPROBE)
596   Возвращает make_trivial_send(comm, dest, tag, values.data(), values.size())
597   Ветка препроцессора — #else
601     Объявляет — boost::shared_ptr<std::size_t> size(new std::size_t(values.size()));
602     Объявляет — dynamic_handler* handler = new dynamic_handler;
603     Объявляет — request req(handler);
604     Вызывает req.preserve(size)
606     Вызывает BOOST_MPI_CHECK_RESULT(MPI_Isend, (size.get(), 1, get_mpi_datatype(*size), dest, tag, comm, handler->m_requests+0))
610     Вызывает BOOST_MPI_CHECK_RESULT(MPI_Isend, (const_cast<T*>(values.data()), *size, get_mpi_datatype<T>(), dest, tag, comm, handler->m_requests+1))
614     Возвращает req
```

<a id="sym-1694887"></a>

## boost::mpi::request::legacy_handler::legacy_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/request_handlers.hpp, строка 620 · function

```
boost::mpi::request::legacy_handler::legacy_handler(communicator const & comm,int source,int tag)
```

Границы Ctags · строки 620–627

```
625 Записывает в m_requests[0] значение MPI_REQUEST_NULL
626 Записывает в m_requests[1] значение MPI_REQUEST_NULL
```

<a id="sym-1694888"></a>

## boost::mpi::text_skeleton_oarchive::text_skeleton_oarchive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/detail/text_skeleton_oarchive.hpp, строка 27 · function

```
boost::mpi::text_skeleton_oarchive::text_skeleton_oarchive(std::ostream & s,unsigned int flags=0)
```

AST · строки 27–30

```
28 Инициализирует — : detail::forward_skeleton_oarchive<text_skeleton_oarchive,boost::archive::text_oarchive>(skeleton_archive_) , skeleton_archive_(s,flags)
30 Пустое тело функции.
```

<a id="sym-1694889"></a>

## boost::mpi::threading::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 55 · prototype

```
std::ostream & boost::mpi::threading::operator <<(std::ostream & out,level l)
```

Комментарий исходника

```
Formated output for threading level.
```

<a id="sym-1694890"></a>

## boost::mpi::threading::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 58 · prototype

```
std::istream & boost::mpi::threading::operator >>(std::istream & in,level & l)
```

Комментарий исходника

```
Formated input for threading level.
```

<a id="sym-1694891"></a>

## boost::mpi::environment::environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 101 · prototype

```
boost::mpi::environment::environment(bool abort_on_exception=true)
```

Комментарий исходника

```
Initialize the MPI environment. 

 If the MPI environment has not already been initialized,
 initializes MPI with a call to @c MPI_Init. Since this
 constructor does not take command-line arguments (@c argc and @c
 argv), it is only available when the underlying MPI
 implementation supports calling @c MPI_Init with @c NULL
 arguments, indicated by the macro @c
 BOOST_MPI_HAS_NOARG_INITIALIZATION.

 @param abort_on_exception When true, this object will abort the
 program if it is destructed due to an uncaught exception.
```

<a id="sym-1694892"></a>

## boost::mpi::environment::environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 117 · prototype

```
boost::mpi::environment::environment(threading::level mt_level,bool abort_on_exception=true)
```

Комментарий исходника

```
Initialize the MPI environment. 

 If the MPI environment has not already been initialized,
 initializes MPI with a call to @c MPI_Init_thread. Since this
 constructor does not take command-line arguments (@c argc and @c
 argv), it is only available when the underlying MPI
 implementation supports calling @c MPI_Init with @c NULL
 arguments, indicated by the macro @c
 BOOST_MPI_HAS_NOARG_INITIALIZATION.

 @param mt_level the required level of threading support.

 @param abort_on_exception When true, this object will abort the
 program if it is destructed due to an uncaught exception.
```

<a id="sym-1694893"></a>

## boost::mpi::environment::environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 134 · prototype

```
boost::mpi::environment::environment(int & argc,char ** & argv,bool abort_on_exception=true)
```

Комментарий исходника

```
Initialize the MPI environment.

 If the MPI environment has not already been initialized,
 initializes MPI with a call to @c MPI_Init.

 @param argc The number of arguments provided in @p argv, as
 passed into the program's @c main function.

 @param argv The array of argument strings passed to the program
 via @c main.

 @param abort_on_exception When true, this object will abort the
 program if it is destructed due to an uncaught exception.
```

<a id="sym-1694894"></a>

## boost::mpi::environment::environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 152 · prototype

```
boost::mpi::environment::environment(int & argc,char ** & argv,threading::level mt_level,bool abort_on_exception=true)
```

Комментарий исходника

```
Initialize the MPI environment.

 If the MPI environment has not already been initialized,
 initializes MPI with a call to @c MPI_Init_thread.

 @param argc The number of arguments provided in @p argv, as
 passed into the program's @c main function.

 @param argv The array of argument strings passed to the program
 via @c main.

 @param mt_level the required level of threading support

 @param abort_on_exception When true, this object will abort the
 program if it is destructed due to an uncaught exception.
```

<a id="sym-1694895"></a>

## boost::mpi::environment::~environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 167 · prototype

```
boost::mpi::environment::~environment()
```

Комментарий исходника

```
Shuts down the MPI environment.

 If this @c environment object was used to initialize the MPI
 environment, and the MPI environment has not already been shut
 down (finalized), this destructor will shut down the MPI
 environment. Under normal circumstances, this only involves
 invoking @c MPI_Finalize. However, if destruction is the result
 of an uncaught exception and the @c abort_on_exception parameter
 of the constructor had the value @c true, this destructor will
 invoke @c MPI_Abort with @c MPI_COMM_WORLD to abort the entire
 MPI program with a result code of -1.
```

<a id="sym-1694896"></a>

## boost::mpi::environment::abort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 179 · prototype

```
void boost::mpi::environment::abort(int errcode)
```

Комментарий исходника

```
Abort all MPI processes.

 Aborts all MPI processes and returns to the environment. The
 precise behavior will be defined by the underlying MPI
 implementation. This is equivalent to a call to @c MPI_Abort
 with @c MPI_COMM_WORLD.

 @param errcode The error code to return to the environment.
 @returns Will not return.
```

<a id="sym-1694897"></a>

## boost::mpi::environment::initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 187 · prototype

```
bool boost::mpi::environment::initialized()
```

Комментарий исходника

```
Determine if the MPI environment has already been initialized.

 This routine is equivalent to a call to @c MPI_Initialized.

 @returns @c true if the MPI environment has been initialized.
```

<a id="sym-1694898"></a>

## boost::mpi::environment::finalized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 195 · prototype

```
bool boost::mpi::environment::finalized()
```

Комментарий исходника

```
Determine if the MPI environment has already been finalized.

 The routine is equivalent to a call to @c MPI_Finalized.

 @returns @c true if the MPI environment has been finalized.
```

<a id="sym-1694899"></a>

## boost::mpi::environment::max_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 207 · prototype

```
int boost::mpi::environment::max_tag()
```

Комментарий исходника

```
Retrieves the maximum tag value.

 Returns the maximum value that may be used for the @c tag
 parameter of send/receive operations. This value will be
 somewhat smaller than the value of @c MPI_TAG_UB, because the
 Boost.MPI implementation reserves some tags for collective
 operations.

 @returns the maximum tag value.
```

<a id="sym-1694900"></a>

## boost::mpi::environment::collectives_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 218 · prototype

```
int boost::mpi::environment::collectives_tag()
```

Комментарий исходника

```
The tag value used for collective operations.

 Returns the reserved tag value used by the Boost.MPI
 implementation for collective operations. Although users are not
 permitted to use this tag to send or receive messages, it may be
 useful when monitoring communication patterns.

@returns the tag value used for collective operations.
```

<a id="sym-1694901"></a>

## boost::mpi::environment::host_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 231 · prototype

```
optional<int> boost::mpi::environment::host_rank()
```

Комментарий исходника

```
Retrieves the rank of the host process, if one exists.

 If there is a host process, this routine returns the rank of
 that process. Otherwise, it returns an empty @c
 optional<int>. MPI does not define the meaning of a "host"
 process: consult the documentation for the MPI
 implementation. This routine examines the @c MPI_HOST attribute
 of @c MPI_COMM_WORLD.

 @returns The rank of the host process, if one exists.
```

<a id="sym-1694902"></a>

## boost::mpi::environment::io_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 247 · prototype

```
optional<int> boost::mpi::environment::io_rank()
```

Комментарий исходника

```
Retrieves the rank of a process that can perform input/output.

 This routine returns the rank of a process that can perform
 input/output via the standard C and C++ I/O facilities. If every
 process can perform I/O using the standard facilities, this
 routine will return @c any_source; if no process can perform
 I/O, this routine will return no value (an empty @c
 optional). This routine examines the @c MPI_IO attribute of @c
 MPI_COMM_WORLD.

 @returns the rank of the process that can perform I/O, @c
 any_source if every process can perform I/O, or no value if no
 process can perform I/O.
```

<a id="sym-1694903"></a>

## boost::mpi::environment::processor_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 258 · prototype

```
std::string boost::mpi::environment::processor_name()
```

Комментарий исходника

```
Retrieve the name of this processor.

 This routine returns the name of this processor. The actual form
 of the name is unspecified, but may be documented by the
 underlying MPI implementation. This routine is implemented as a
 call to @c MPI_Get_processor_name.

 @returns the name of this processor.
```

<a id="sym-1694904"></a>

## boost::mpi::environment::thread_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 262 · prototype

```
threading::level boost::mpi::environment::thread_level()
```

Комментарий исходника

```
Query the current level of thread support.
```

<a id="sym-1694905"></a>

## boost::mpi::environment::is_main_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 266 · prototype

```
bool boost::mpi::environment::is_main_thread()
```

Комментарий исходника

```
Are we in the main thread?
```

<a id="sym-1694906"></a>

## boost::mpi::environment::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 272 · prototype

```
std::pair<int,int> boost::mpi::environment::version()
```

Комментарий исходника

```
@brief MPI version.

Returns a pair with the version and sub-version number.
```

<a id="sym-1694907"></a>

## boost::mpi::environment::library_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/environment.hpp, строка 283 · prototype

```
std::string boost::mpi::environment::library_version()
```

Комментарий исходника

```
@brief MPI library implementation version string.

This routine returns a string with an additional library version
information. The actual form of this version string is unspecified,
but may be documented by the underlying MPI implementation.
This routine is implemented as a call to @c MPI_Get_library_version,
which is available from MPI-3. On older implementations the empty
string will be returned.
```

<a id="sym-1694908"></a>

## boost::mpi::error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/error_string.hpp, строка 22 · prototype

```
std::string boost::mpi::error_string(int err_code)
```

Комментарий исходника

```
@brief Convert a MPI error code to an error string.
```

<a id="sym-1694909"></a>

## boost::mpi::exception::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/exception.hpp, строка 46 · prototype

```
boost::mpi::exception::exception(const char * routine,int result_code)
```

Комментарий исходника

```
Build a new @c exception exception.

  @param routine The MPI routine in which the error
  occurred. This should be a pointer to a string constant: it
  will not be copied.

  @param result_code The result code returned from the MPI
  routine that aborted with an error.
```

<a id="sym-1694910"></a>

## boost::mpi::exception::~exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/exception.hpp, строка 48 · prototype

```
boost::mpi::exception::~exception()
```

Реализация для этой записи пока не установлена.

<a id="sym-1694911"></a>

## boost::mpi::exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/exception.hpp, строка 53 · function

```
const char * boost::mpi::exception::what() const
```

Возвращает результат this->message.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает this->message.c_str()
```

<a id="sym-1694912"></a>

## boost::mpi::exception::routine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/exception.hpp, строка 59 · function

```
const char * boost::mpi::exception::routine() const
```

AST · строки 59–59

```
59 Возвращает routine_
```

<a id="sym-1694913"></a>

## boost::mpi::exception::result_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/exception.hpp, строка 65 · function

```
int boost::mpi::exception::result_code() const
```

AST · строки 65–65

```
65 Возвращает result_code_
```

<a id="sym-1694914"></a>

## boost::mpi::exception::error_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/exception.hpp, строка 71 · function

```
int boost::mpi::exception::error_class() const
```

AST · строки 71–76

```
73 Объявляет — int result;
74 Вызывает MPI_Error_class(result_code_, &result)
75 Возвращает result
```

<a id="sym-1694915"></a>

## boost::mpi::graph_communicator::graph_communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 61 · function

```
boost::mpi::graph_communicator::graph_communicator(const shared_ptr<MPI_Comm> & comm_ptr)
```

AST · строки 61–69

```
63 Ветка препроцессора — #ifndef BOOST_DISABLE_ASSERTS
64   Объявляет — int status;
65   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Topo_test, ((MPI_Comm)*this, &status))
66   Вызывает BOOST_ASSERT(status == MPI_GRAPH)
68 Записывает в this->comm_ptr значение comm_ptr
```

<a id="sym-1694916"></a>

## boost::mpi::graph_communicator::graph_communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 99 · function

```
boost::mpi::graph_communicator::graph_communicator(const MPI_Comm & comm,comm_create_kind kind)
```

AST · строки 99–107

```
100 Инициализирует — : communicator(comm, kind)
102 Ветка препроцессора — #ifndef BOOST_DISABLE_ASSERTS
103   Объявляет — int status;
104   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Topo_test, ((MPI_Comm)*this, &status))
105   Вызывает BOOST_ASSERT(status == MPI_GRAPH)
```

<a id="sym-1694917"></a>

## boost::mpi::graph_communicator::graph_communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 133 · prototype

```
boost::mpi::graph_communicator::graph_communicator(const communicator & comm,const Graph & graph,bool reorder=false)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694920)

<a id="sym-1694918"></a>

## boost::mpi::graph_communicator::graph_communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 167 · prototype

```
boost::mpi::graph_communicator::graph_communicator(const communicator & comm,const Graph & graph,RankMap rank,bool reorder=false)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694921)

<a id="sym-1694919"></a>

## boost::mpi::graph_communicator::setup_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 179 · prototype

```
void boost::mpi::graph_communicator::setup_graph(const communicator & comm,const Graph & graph,RankMap rank,bool reorder)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694922)

<a id="sym-1694920"></a>

## boost::mpi::graph_communicator::graph_communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 188 · function

```
boost::mpi::graph_communicator::graph_communicator(const communicator & comm,const Graph & graph,bool reorder)
```

AST · строки 188–193

```
192 Вызывает this->setup_graph(comm, graph, get(vertex_index, graph), reorder)
```

<a id="sym-1694921"></a>

## boost::mpi::graph_communicator::graph_communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 196 · function

```
boost::mpi::graph_communicator::graph_communicator(const communicator & comm,const Graph & graph,RankMap rank,bool reorder)
```

Передаёт управление this->setup_graph с аргументами comm, graph, rank, reorder. Сам вызов записан как отдельная инструкция.

AST · строки 196–201

```
200 Вызывает this->setup_graph(comm, graph, rank, reorder)
```

<a id="sym-1694922"></a>

## boost::mpi::graph_communicator::setup_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 206 · function

```
void boost::mpi::graph_communicator::setup_graph(const communicator & comm,const Graph & graph,RankMap rank,bool reorder)
```

AST с фрагментами · строки 206–243

```
209 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
212 Объявляет — std::vector<vertex_descriptor> vertex_with_rank(num_vertices(graph));
213 Если (vertex_with_rank.empty())
214   Завершает вызов без значения
216 Вызывает BGL_FORALL_VERTICES_T(v, graph, Graph)
217 Записывает в vertex_with_rank[get(rank, v)] значение v
221 Объявляет — std::vector<int> indices(num_vertices(graph));
222 Объявляет — std::vector<int> edges;
223 Объявляет — int nvertices = indices.size();
224 Цикл — for (int vertex_index = 0; vertex_index < nvertices; ++vertex_index)
225   Объявляет — vertex_descriptor v = vertex_with_rank[vertex_index];
227   Вызывает BGL_FORALL_OUTEDGES_T(v, e, graph, Graph) edges.push_back(get(rank, target(e, graph)))
230   Записывает в indices[vertex_index] значение edges.size()
234 Объявляет — MPI_Comm newcomm;
235 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Graph_create, ((MPI_Comm)comm, nvertices, detail::c_data(indices), detail::c_data(edges), reorder, &newcomm))
242 Вызывает this->comm_ptr.reset(new MPI_Comm(newcomm), comm_free())
```

<a id="sym-1694923"></a>

## boost::mpi::detail::comm_out_edge_iterator::comm_out_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 263 · function

```
boost::mpi::detail::comm_out_edge_iterator::comm_out_edge_iterator()
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-1694924"></a>

## boost::mpi::detail::comm_out_edge_iterator::comm_out_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 265 · function

```
boost::mpi::detail::comm_out_edge_iterator::comm_out_edge_iterator(int source,shared_array<int> neighbors,int index)
```

AST · строки 265–266

```
266 Инициализирует — : edge(source, -1), neighbors(neighbors), index(index)
266 Пустое тело функции.
```

<a id="sym-1694925"></a>

## boost::mpi::detail::comm_out_edge_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 271 · function

```
const std::pair<int,int> & boost::mpi::detail::comm_out_edge_iterator::dereference() const
```

Границы Ctags · строки 271–275

```
273 Записывает в edge.second значение neighbors[index]
274 Возвращает edge
```

<a id="sym-1694926"></a>

## boost::mpi::detail::comm_out_edge_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 277 · function

```
bool boost::mpi::detail::comm_out_edge_iterator::equal(const comm_out_edge_iterator & other) const
```

AST · строки 277–281

```
279 Возвращает (edge.first == other.edge.first && index == other.index)
```

<a id="sym-1694927"></a>

## boost::mpi::detail::comm_out_edge_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 283 · function

```
void boost::mpi::detail::comm_out_edge_iterator::increment()
```

AST · строки 283–283

```
283 Операция — ++index
```

<a id="sym-1694928"></a>

## boost::mpi::detail::comm_out_edge_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 285 · function

```
void boost::mpi::detail::comm_out_edge_iterator::decrement()
```

AST · строки 285–285

```
285 Операция — --index
```

<a id="sym-1694929"></a>

## boost::mpi::detail::comm_out_edge_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 287 · function

```
void boost::mpi::detail::comm_out_edge_iterator::advance(int n)
```

AST · строки 287–287

```
287 Обновляет index операцией += с n
```

<a id="sym-1694930"></a>

## boost::mpi::detail::comm_out_edge_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 289 · function

```
int boost::mpi::detail::comm_out_edge_iterator::distance_to(const comm_out_edge_iterator & other) const
```

AST · строки 289–292

```
291 Возвращает other.index - index
```

<a id="sym-1694931"></a>

## boost::mpi::detail::comm_adj_iterator::comm_adj_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 313 · function

```
boost::mpi::detail::comm_adj_iterator::comm_adj_iterator()
```

AST · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-1694932"></a>

## boost::mpi::detail::comm_adj_iterator::comm_adj_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 315 · function

```
boost::mpi::detail::comm_adj_iterator::comm_adj_iterator(shared_array<int> neighbors,int index)
```

AST · строки 315–316

```
316 Инициализирует — : neighbors(neighbors), index(index)
316 Пустое тело функции.
```

<a id="sym-1694933"></a>

## boost::mpi::detail::comm_adj_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 321 · function

```
int boost::mpi::detail::comm_adj_iterator::dereference() const
```

Возвращает результат индексирования neighbors значением index. Проверка допустимости индекса внутри оператора [] зависит от типа neighbors.

AST · строки 321–321

```
321 Возвращает neighbors[index]
```

<a id="sym-1694934"></a>

## boost::mpi::detail::comm_adj_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 323 · function

```
bool boost::mpi::detail::comm_adj_iterator::equal(const comm_adj_iterator & other) const
```

AST · строки 323–327

```
325 Возвращает (neighbors == other.neighbors && index == other.index)
```

<a id="sym-1694935"></a>

## boost::mpi::detail::comm_adj_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 329 · function

```
void boost::mpi::detail::comm_adj_iterator::increment()
```

AST · строки 329–329

```
329 Операция — ++index
```

<a id="sym-1694936"></a>

## boost::mpi::detail::comm_adj_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 331 · function

```
void boost::mpi::detail::comm_adj_iterator::decrement()
```

AST · строки 331–331

```
331 Операция — --index
```

<a id="sym-1694937"></a>

## boost::mpi::detail::comm_adj_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 333 · function

```
void boost::mpi::detail::comm_adj_iterator::advance(int n)
```

AST · строки 333–333

```
333 Обновляет index операцией += с n
```

<a id="sym-1694938"></a>

## boost::mpi::detail::comm_adj_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 335 · function

```
int boost::mpi::detail::comm_adj_iterator::distance_to(const comm_adj_iterator & other) const
```

AST · строки 335–338

```
337 Возвращает other.index - index
```

<a id="sym-1694939"></a>

## boost::mpi::detail::comm_edge_iterator::comm_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 358 · function

```
boost::mpi::detail::comm_edge_iterator::comm_edge_iterator()
```

AST · строки 358–358

```
358 Пустое тело функции.
```

<a id="sym-1694940"></a>

## boost::mpi::detail::comm_edge_iterator::comm_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 361 · function

```
boost::mpi::detail::comm_edge_iterator::comm_edge_iterator(int nedges)
```

AST · строки 361–361

```
361 Инициализирует — : edge_index(nedges)
361 Пустое тело функции.
```

<a id="sym-1694941"></a>

## boost::mpi::detail::comm_edge_iterator::comm_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 363 · function

```
boost::mpi::detail::comm_edge_iterator::comm_edge_iterator(shared_array<int> indices,shared_array<int> edges)
```

AST · строки 363–365

```
364 Инициализирует — : indices(indices), edges(edges), edge_index(0), edge(0, 0)
365 Пустое тело функции.
```

<a id="sym-1694942"></a>

## boost::mpi::detail::comm_edge_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 370 · function

```
const std::pair<int,int> & boost::mpi::detail::comm_edge_iterator::dereference() const
```

Границы Ctags · строки 370–376

```
372 Цикл с условием — while (edge_index == indices[edge.first])
373   Операция — ++edge.first
374 Записывает в edge.second значение edges[edge_index]
375 Возвращает edge
```

<a id="sym-1694943"></a>

## boost::mpi::detail::comm_edge_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 378 · function

```
bool boost::mpi::detail::comm_edge_iterator::equal(const comm_edge_iterator & other) const
```

Результат определяет оператор == для левого операнда edge_index и правого операнда other.edge_index.

AST · строки 378–381

```
380 Возвращает edge_index == other.edge_index
```

<a id="sym-1694944"></a>

## boost::mpi::detail::comm_edge_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 383 · function

```
void boost::mpi::detail::comm_edge_iterator::increment()
```

AST · строки 383–386

```
385 Операция — ++edge_index
```

<a id="sym-1694945"></a>

## boost::mpi::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 402 · function

```
int boost::mpi::source(const std::pair<int,int> & edge,const graph_communicator &)
```

AST · строки 402–405

```
404 Возвращает edge.first
```

<a id="sym-1694946"></a>

## boost::mpi::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 411 · function

```
int boost::mpi::target(const std::pair<int,int> & edge,const graph_communicator &)
```

AST · строки 411–414

```
413 Возвращает edge.second
```

<a id="sym-1694947"></a>

## boost::mpi::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 422 · prototype

```
std::pair<detail::comm_out_edge_iterator,detail::comm_out_edge_iterator> boost::mpi::out_edges(int vertex,const graph_communicator & comm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694948"></a>

## boost::mpi::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 429 · prototype

```
int boost::mpi::out_degree(int vertex,const graph_communicator & comm)
```

Комментарий исходника

```
@brief Returns the out-degree of a vertex in the graph topology of
a communicator.
```

<a id="sym-1694949"></a>

## boost::mpi::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 438 · prototype

```
std::pair<detail::comm_adj_iterator,detail::comm_adj_iterator> boost::mpi::adjacent_vertices(int vertex,const graph_communicator & comm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694950"></a>

## boost::mpi::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 448 · function

```
std::pair<counting_iterator<int>,counting_iterator<int>> boost::mpi::vertices(const graph_communicator & comm)
```

AST · строки 448–452

```
450 Возвращает std::make_pair(counting_iterator<int>(0), counting_iterator<int>(comm.size()))
```

<a id="sym-1694951"></a>

## boost::mpi::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 459 · function

```
int boost::mpi::num_vertices(const graph_communicator & comm)
```

Возвращает результат comm.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–459

```
459 Возвращает comm.size()
```

<a id="sym-1694952"></a>

## boost::mpi::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 468 · prototype

```
std::pair<detail::comm_edge_iterator,detail::comm_edge_iterator> boost::mpi::edges(const graph_communicator & comm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694953"></a>

## boost::mpi::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 474 · prototype

```
int boost::mpi::num_edges(const graph_communicator & comm)
```

Комментарий исходника

```
@brief Returns the number of edges in the communicator's graph
topology.
```

<a id="sym-1694954"></a>

## boost::mpi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 485 · function

```
identity_property_map boost::mpi::get(vertex_index_t,const graph_communicator &)
```

Возвращает результат identity_property_map без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает identity_property_map()
```

<a id="sym-1694955"></a>

## boost::mpi::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 497 · function

```
int boost::mpi::get(vertex_index_t,const graph_communicator &,int vertex)
```

AST · строки 497–500

```
499 Возвращает vertex
```

<a id="sym-1694956"></a>

## boost::graph_traits::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/graph_communicator.hpp, строка 540 · function

```
vertex_descriptor boost::graph_traits::null_vertex()
```

AST · строки 540–540

```
540 Возвращает -1
```

<a id="sym-1694957"></a>

## boost::mpi::group::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 43 · function

```
boost::mpi::group::group()
```

AST · строки 43–43

```
43 Инициализирует — : group_ptr()
43 Пустое тело функции.
```

<a id="sym-1694958"></a>

## boost::mpi::group::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 62 · prototype

```
boost::mpi::group::group(const MPI_Group & in_group,bool adopt)
```

Комментарий исходника

```
@brief Constructs a group from an @c MPI_Group.

This routine allows one to construct a Boost.MPI @c group from a
C @c MPI_Group. The @c group object can (optionally) adopt the @c
MPI_Group, after which point the @c group object becomes
responsible for freeing the @c MPI_Group when the last copy of @c
group disappears.

@param in_group The @c MPI_Group used to construct this @c group.

@param adopt Whether the @c group should adopt the @c
MPI_Group. When true, the @c group object (or one of its copies)
will free the group (via @c MPI_Comm_free) when the last copy is
destroyed. Otherwise, the user is responsible for calling @c
MPI_Group_free.
```

<a id="sym-1694959"></a>

## boost::mpi::group::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 73 · prototype

```
optional<int> boost::mpi::group::rank() const
```

Комментарий исходника

```
@brief Determine the rank of the calling process in the group.

This routine is equivalent to @c MPI_Group_rank.

@returns The rank of the calling process in the group, which will
be a value in [0, size()). If the calling process is not in the
group, returns an empty value.
```

<a id="sym-1694960"></a>

## boost::mpi::group::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 82 · prototype

```
int boost::mpi::group::size() const
```

Комментарий исходника

```
@brief Determine the number of processes in the group.

This routine is equivalent to @c MPI_Group_size.

@returns The number of processes in the group.
```

<a id="sym-1694961"></a>

## boost::mpi::group::translate_ranks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 111 · prototype

```
OutputIterator boost::mpi::group::translate_ranks(InputIterator first,InputIterator last,const group & to_group,OutputIterator out)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694972)

Комментарий исходника

```
@brief Translates the ranks from one group into the ranks of the
same processes in another group.

This routine translates each of the integer rank values in the
iterator range @c [first, last) from the current group into rank
values of the corresponding processes in @p to_group. The
corresponding rank values are written via the output iterator @c
out. When there is no correspondence between a rank in the
current group and a rank in @c to_group, the value @c
MPI_UNDEFINED is written to the output iterator.

@param first Beginning of the iterator range of ranks in the
current group.

@param last Past the end of the iterator range of ranks in the
current group.

@param to_group The group that we are translating ranks to.

@param out The output iterator to which the translated ranks will
be written.

@returns the output iterator, which points one step past the last
rank written.
```

<a id="sym-1694962"></a>

## boost::mpi::group::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 119 · function

```
boost::mpi::group::operator bool() const
```

Границы Ctags · строки 119–119

```
119 Возвращает (bool)group_ptr
```

<a id="sym-1694963"></a>

## boost::mpi::group::operator MPI_Group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 129 · function

```
boost::mpi::group::operator MPI_Group() const
```

Границы Ctags · строки 129–135

```
131 Если (group_ptr)
132   Возвращает *group_ptr
133 Иначе
134   Возвращает MPI_GROUP_EMPTY
```

<a id="sym-1694964"></a>

## boost::mpi::group::include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 154 · prototype

```
group boost::mpi::group::include(InputIterator first,InputIterator last)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694974)

Комментарий исходника

```
@brief Creates a new group including a subset of the processes
 in the current group.

 This routine creates a new @c group which includes only those
 processes in the current group that are listed in the integer
 iterator range @c [first, last). Equivalent to @c
 MPI_Group_incl.

 @c first The beginning of the iterator range of ranks to include.

 @c last Past the end of the iterator range of ranks to include.

 @returns A new group containing those processes with ranks @c
 [first, last) in the current group.
```

<a id="sym-1694965"></a>

## boost::mpi::group::exclude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 174 · prototype

```
group boost::mpi::group::exclude(InputIterator first,InputIterator last)
```

[Разбор связанной реализации](symbols-1695.md#sym-1694976)

Комментарий исходника

```
@brief Creates a new group from all of the processes in the
 current group, exluding a specific subset of the processes.

 This routine creates a new @c group which includes all of the
 processes in the current group except those whose ranks are
 listed in the integer iterator range @c [first,
 last). Equivalent to @c MPI_Group_excl.

 @c first The beginning of the iterator range of ranks to exclude.

 @c last Past the end of the iterator range of ranks to exclude.

 @returns A new group containing all of the processes in the
 current group except those processes with ranks @c [first, last)
 in the current group.
```

<a id="sym-1694966"></a>

## boost::mpi::group::group_free::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 187 · function

```
void boost::mpi::group::group_free::operator ()(MPI_Group * comm) const
```

AST · строки 187–194

```
189 Объявляет — int finalized;
190 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Finalized, (&finalized))
191 Если (!finalized)
192   Вызывает BOOST_MPI_CHECK_RESULT(MPI_Group_free, (comm))
193 Операция — delete comm
```

<a id="sym-1694967"></a>

## boost::mpi::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 215 · prototype

```
BOOST_MPI_DECL bool boost::mpi::operator ==(const group & g1,const group & g2)
```

Комментарий исходника

```
@brief Determines whether two process groups are identical.

Equivalent to calling @c MPI_Group_compare and checking whether the
result is @c MPI_IDENT.

@returns True when the two process groups contain the same
processes in the same order.
```

<a id="sym-1694968"></a>

## boost::mpi::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 226 · function

```
bool boost::mpi::operator !=(const group & g1,const group & g2)
```

AST · строки 226–229

```
228 Возвращает !(g1 == g2)
```

<a id="sym-1694969"></a>

## boost::mpi::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 240 · prototype

```
BOOST_MPI_DECL group boost::mpi::operator |(const group & g1,const group & g2)
```

Комментарий исходника

```
@brief Computes the union of two process groups.

This routine returns a new @c group that contains all processes
that are either in group @c g1 or in group @c g2 (or both). The
processes that are in @c g1 will be first in the resulting group,
followed by the processes from @c g2 (but not also in @c
g1). Equivalent to @c MPI_Group_union.
```

<a id="sym-1694970"></a>

## boost::mpi::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 249 · prototype

```
BOOST_MPI_DECL group boost::mpi::operator &(const group & g1,const group & g2)
```

Комментарий исходника

```
@brief Computes the intersection of two process groups.

This routine returns a new @c group that contains all processes
that are in group @c g1 and in group @c g2, ordered in the same way
as @c g1. Equivalent to @c MPI_Group_intersection.
```

<a id="sym-1694971"></a>

## boost::mpi::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 258 · prototype

```
BOOST_MPI_DECL group boost::mpi::operator -(const group & g1,const group & g2)
```

Комментарий исходника

```
@brief Computes the difference between two process groups.

This routine returns a new @c group that contains all processes
that are in group @c g1 but not in group @c g2, ordered in the same way
as @c g1. Equivalent to @c MPI_Group_difference.
```

<a id="sym-1694972"></a>

## boost::mpi::group::translate_ranks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 265 · function

```
OutputIterator boost::mpi::group::translate_ranks(InputIterator first,InputIterator last,const group & to_group,OutputIterator out)
```

AST · строки 265–283

```
268 Объявляет — std::vector<int> in_array(first, last);
269 Если (in_array.empty())
270   Возвращает out
272 Объявляет — std::vector<int> out_array(in_array.size());
273 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Group_translate_ranks, ((MPI_Group)*this, in_array.size(), detail::c_data(in_array), (MPI_Group)to_group, detail::c_data(out_array)))
280 Цикл — for (std::vector<int>::size_type i = 0, n = out_array.size(); i < n; ++i)
281   Записывает в *out++ значение out_array[i]
282 Возвращает out
```

<a id="sym-1694973"></a>

## boost::mpi::group::translate_ranks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 293 · prototype

```
BOOST_MPI_DECL int * boost::mpi::group::translate_ranks(int * first,int * last,const group & to_group,int * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1694974"></a>

## boost::mpi::group::include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 296 · function

```
group boost::mpi::group::include(InputIterator first,InputIterator last)
```

AST · строки 296–306

```
298 Если (first == last)
299   Возвращает group()
301 Объявляет — std::vector<int> ranks(first, last);
302 Объявляет — MPI_Group result;
303 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Group_incl, ((MPI_Group)*this, ranks.size(), detail::c_data(ranks), &result))
305 Возвращает group(result, /*adopt=*/true)
```

<a id="sym-1694975"></a>

## boost::mpi::group::include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 315 · prototype

```
BOOST_MPI_DECL group boost::mpi::group::include(int * first,int * last)
```

Комментарий исходника

```
INTERNAL ONLY

Specialization of group::include that handles the one case where we
can avoid any memory allocation or copying before creating the
group.
```

<a id="sym-1694976"></a>

## boost::mpi::group::exclude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 318 · function

```
group boost::mpi::group::exclude(InputIterator first,InputIterator last)
```

AST · строки 318–328

```
320 Если (first == last)
321   Возвращает group()
323 Объявляет — std::vector<int> ranks(first, last);
324 Объявляет — MPI_Group result;
325 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Group_excl, ((MPI_Group)*this, ranks.size(), detail::c_data(ranks), &result))
327 Возвращает group(result, /*adopt=*/true)
```

<a id="sym-1694977"></a>

## boost::mpi::group::exclude

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/group.hpp, строка 337 · prototype

```
BOOST_MPI_DECL group boost::mpi::group::exclude(int * first,int * last)
```

Комментарий исходника

```
INTERNAL ONLY

Specialization of group::exclude that handles the one case where we
can avoid any memory allocation or copying before creating the
group.
```

<a id="sym-1694978"></a>

## boost::mpi::inplace_t::inplace_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/inplace.hpp, строка 28 · function

```
boost::mpi::inplace_t::inplace_t(T & inout)
```

AST · строки 28–28

```
28 Инициализирует — : buffer(inout)
28 Пустое тело функции.
```

<a id="sym-1694979"></a>

## boost::mpi::inplace_t::inplace_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/inplace.hpp, строка 34 · function

```
boost::mpi::inplace_t::inplace_t(T * inout)
```

AST · строки 34–34

```
34 Инициализирует — : buffer(inout)
34 Пустое тело функции.
```

<a id="sym-1694980"></a>

## boost::mpi::inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/inplace.hpp, строка 49 · function

```
inplace_t<T> boost::mpi::inplace(T & inout)
```

AST · строки 49–51

```
50 Возвращает inplace_t<T>(inout)
```

<a id="sym-1694981"></a>

## boost::mpi::inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/inplace.hpp, строка 57 · function

```
inplace_t<T * > boost::mpi::inplace(T * inout)
```

AST · строки 57–59

```
58 Возвращает inplace_t<T*>(inout)
```

<a id="sym-1694982"></a>

## boost::mpi::intercommunicator::intercommunicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/intercommunicator.hpp, строка 62 · function

```
boost::mpi::intercommunicator::intercommunicator(const shared_ptr<MPI_Comm> & cp)
```

Выполняет присваивание this->comm_ptr из cp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в this->comm_ptr значение cp
```

<a id="sym-1694983"></a>

## boost::mpi::intercommunicator::intercommunicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/intercommunicator.hpp, строка 95 · function

```
boost::mpi::intercommunicator::intercommunicator(const MPI_Comm & comm,comm_create_kind kind)
```

AST · строки 95–96

```
96 Инициализирует — : communicator(comm, kind)
96 Пустое тело функции.
```

<a id="sym-1694984"></a>

## boost::mpi::intercommunicator::intercommunicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/intercommunicator.hpp, строка 116 · prototype

```
boost::mpi::intercommunicator::intercommunicator(const communicator & local,int local_leader,const communicator & peer,int remote_leader)
```

Комментарий исходника

```
Constructs a new intercommunicator whose local group is @p local
and whose remote group is @p peer. The intercommunicator can then
be used to communicate between processes in the two groups. This
constructor is equivalent to a call to @c MPI_Intercomm_create.

@param local The intracommunicator containing all of the
processes that will go into the local group.

@param local_leader The rank within the @p local
intracommunicator that will serve as its leader.

@param peer The intracommunicator containing all of the processes
that will go into the remote group.

@param remote_leader The rank within the @p peer group that will
serve as its leader.
```

<a id="sym-1694985"></a>

## boost::mpi::intercommunicator::local_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/intercommunicator.hpp, строка 123 · function

```
int boost::mpi::intercommunicator::local_size() const
```

Возвращает результат this->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает this->size()
```

<a id="sym-1694986"></a>

## boost::mpi::intercommunicator::local_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/intercommunicator.hpp, строка 129 · prototype

```
boost::mpi::group boost::mpi::intercommunicator::local_group() const
```

Комментарий исходника

```
Returns the local group, containing all of the local processes in
this intercommunicator.
```

<a id="sym-1694987"></a>

## boost::mpi::intercommunicator::local_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/intercommunicator.hpp, строка 134 · function

```
int boost::mpi::intercommunicator::local_rank() const
```

Возвращает результат this->rank без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает this->rank()
```

<a id="sym-1694988"></a>

## boost::mpi::intercommunicator::remote_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/intercommunicator.hpp, строка 140 · prototype

```
int boost::mpi::intercommunicator::remote_size() const
```

Комментарий исходника

```
Returns the size of the remote group, i.e., the number of
processes that are part of the remote group.
```

<a id="sym-1694989"></a>

## boost::mpi::intercommunicator::remote_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/intercommunicator.hpp, строка 146 · prototype

```
boost::mpi::group boost::mpi::intercommunicator::remote_group() const
```

Комментарий исходника

```
Returns the remote group, containing all of the remote processes
in this intercommunicator.
```

<a id="sym-1694990"></a>

## boost::mpi::intercommunicator::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/intercommunicator.hpp, строка 160 · prototype

```
communicator boost::mpi::intercommunicator::merge(bool high) const
```

Комментарий исходника

```
Merge the local and remote groups in this intercommunicator into
a new intracommunicator containing the union of the processes in
both groups. This method is equivalent to @c MPI_Intercomm_merge.
 
@param high Whether the processes in this group should have the
higher rank numbers than the processes in the other group. Each
of the processes within a particular group shall have the same
"high" value.

@returns the new, merged intracommunicator
```

<a id="sym-1694991"></a>

## boost::mpi::wait_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/nonblocking.hpp, строка 48 · function

```
std::pair<status,ForwardIterator> boost::mpi::wait_any(ForwardIterator first,ForwardIterator last)
```

AST · строки 48–118

```
50 Объявляет — using std::advance;
52 Вызывает BOOST_ASSERT(first != last)
54 Операция — typedef typename std::iterator_traits<ForwardIterator>::difference_type difference_type;
57 Объявляет — bool all_trivial_requests = true;
58 Объявляет — difference_type n = 0;
59 Объявляет — ForwardIterator current = first;
60 Цикл с условием — while (true)
62   Если (current->active())
63     Объявляет — optional<status> result = current->test();
64     Если (bool(result))
65       Возвращает std::make_pair(*result, current)
75   Записывает в all_trivial_requests значение all_trivial_requests && current->trivial()
78   Операция — ++n
79   Если (++current == last)
83     Если (all_trivial_requests)
84       Объявляет — std::vector<MPI_Request> requests;
85       Вызывает requests.reserve(n)
86       Цикл — for (current = first; current != last; ++current)
87         Вызывает requests.push_back(*current->trivial())
91       Объявляет — int index;
92       Объявляет — status stat;
93       Вызывает BOOST_MPI_CHECK_RESULT(MPI_Waitany, (n, detail::c_data(requests), &index, &stat.m_status))
98       Если (index == MPI_UNDEFINED)
99         Вызывает boost::throw_exception(exception("MPI_Waitany", MPI_ERR_REQUEST))
102       Записывает в current значение first
103       Вызывает advance(current, index)
104       Записывает в *current->trivial() значение requests[index]
105       Возвращает std::make_pair(stat, current)
110     Записывает в n значение 0
111     Записывает в current значение first
112     Записывает в all_trivial_requests значение true
117 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1694992"></a>

## boost::mpi::test_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/nonblocking.hpp, строка 142 · function

```
optional<std::pair<status,ForwardIterator>> boost::mpi::test_any(ForwardIterator first,ForwardIterator last)
```

AST · строки 142–154

```
144 Цикл с условием — while (first != last)
146   Если (optional<status> result = first->test())
147     Возвращает std::make_pair(*result, first)
149   Операция — ++first
153 Возвращает optional<std::pair<status, ForwardIterator> >()
```

<a id="sym-1694993"></a>

## boost::mpi::wait_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/nonblocking.hpp, строка 180 · function

```
OutputIterator boost::mpi::wait_all(ForwardIterator first,ForwardIterator last,OutputIterator out)
```

AST · строки 180–245

```
182 Операция — typedef typename std::iterator_traits<ForwardIterator>::difference_type difference_type;
185 Объявляет — using std::distance;
187 Объявляет — difference_type num_outstanding_requests = distance(first, last);
189 Объявляет — std::vector<status> results(num_outstanding_requests);
190 Объявляет — std::vector<bool> completed(num_outstanding_requests);
192 Цикл с условием — while (num_outstanding_requests > 0)
193   Объявляет — bool all_trivial_requests = true;
194   Объявляет — difference_type idx = 0;
195   Цикл — for (ForwardIterator current = first; current != last; ++current, ++idx)
196     Если (!completed[idx])
197       Если (!current->active())
198         Записывает в completed[idx] значение true
199         Операция — --num_outstanding_requests
200       Иначе
200         Если (optional<status> stat = current->test())
202           Записывает в results[idx] значение *stat
203           Записывает в completed[idx] значение true
204           Операция — --num_outstanding_requests
205           Записывает в all_trivial_requests значение false
206         Иначе
210           Записывает в all_trivial_requests значение all_trivial_requests && current->trivial()
218   Если (all_trivial_requests && num_outstanding_requests == (difference_type)results.size())
220     Объявляет — std::vector<MPI_Request> requests;
221     Вызывает requests.reserve(num_outstanding_requests)
222     Цикл — for (ForwardIterator current = first; current != last; ++current)
223       Вызывает requests.push_back(*current->trivial())
226     Объявляет — std::vector<MPI_Status> stats(num_outstanding_requests);
227     Вызывает BOOST_MPI_CHECK_RESULT(MPI_Waitall, (num_outstanding_requests, detail::c_data(requests), detail::c_data(stats)))
231     Цикл — for (std::vector<MPI_Status>::iterator i = stats.begin(); i != stats.end(); ++i, ++out)
233       Объявляет — status stat;
234       Записывает в stat.m_status значение *i
235       Записывает в *out значение stat
238     Возвращает out
241   Записывает в all_trivial_requests значение false
244 Возвращает std::copy(results.begin(), results.end(), out)
```

<a id="sym-1694994"></a>

## boost::mpi::wait_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/nonblocking.hpp, строка 252 · function

```
void boost::mpi::wait_all(ForwardIterator first,ForwardIterator last)
```

AST · строки 252–305

```
254 Операция — typedef typename std::iterator_traits<ForwardIterator>::difference_type difference_type;
257 Объявляет — using std::distance;
259 Объявляет — difference_type num_outstanding_requests = distance(first, last);
261 Объявляет — std::vector<bool> completed(num_outstanding_requests, false);
263 Цикл с условием — while (num_outstanding_requests > 0)
264   Объявляет — bool all_trivial_requests = true;
266   Объявляет — difference_type idx = 0;
267   Цикл — for (ForwardIterator current = first; current != last; ++current, ++idx)
268     Если (!completed[idx])
269       Если (!current->active())
270         Записывает в completed[idx] значение true
271         Операция — --num_outstanding_requests
272       Иначе
272         Если (optional<status> stat = current->test())
274           Записывает в completed[idx] значение true
275           Операция — --num_outstanding_requests
276           Записывает в all_trivial_requests значение false
277         Иначе
281           Записывает в all_trivial_requests значение all_trivial_requests && current->trivial()
289   Если (all_trivial_requests && num_outstanding_requests == (difference_type)completed.size())
291     Объявляет — std::vector<MPI_Request> requests;
292     Вызывает requests.reserve(num_outstanding_requests)
293     Цикл — for (ForwardIterator current = first; current != last; ++current)
294       Вызывает requests.push_back(*current->trivial())
297     Вызывает BOOST_MPI_CHECK_RESULT(MPI_Waitall, (num_outstanding_requests, detail::c_data(requests), MPI_STATUSES_IGNORE))
302     Записывает в num_outstanding_requests значение 0
```

<a id="sym-1694995"></a>

## boost::mpi::test_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/nonblocking.hpp, строка 340 · function

```
optional<OutputIterator> boost::mpi::test_all(ForwardIterator first,ForwardIterator last,OutputIterator out)
```

AST · строки 340–366

```
342 Объявляет — std::vector<MPI_Request> requests;
343 Цикл — for (; first != last; ++first)
346   Если (!first->trivial())
347     Возвращает optional<OutputIterator>()
349   Вызывает requests.push_back(*first->trivial())
352 Объявляет — int flag = 0;
353 Объявляет — int n = requests.size();
354 Объявляет — std::vector<MPI_Status> stats(n);
355 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Testall, (n, detail::c_data(requests), &flag, detail::c_data(stats)))
356 Если (flag)
357   Цикл — for (int i = 0; i < n; ++i, ++out)
358     Объявляет — status stat;
359     Записывает в stat.m_status значение stats[i]
360     Записывает в *out значение stat
362   Возвращает out
363 Иначе
364   Возвращает optional<OutputIterator>()
```

<a id="sym-1694996"></a>

## boost::mpi::test_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/nonblocking.hpp, строка 373 · function

```
bool boost::mpi::test_all(ForwardIterator first,ForwardIterator last)
```

AST · строки 373–390

```
375 Объявляет — std::vector<MPI_Request> requests;
376 Цикл — for (; first != last; ++first)
379   Если (!first->trivial())
380     Возвращает false
382   Вызывает requests.push_back(*first->trivial())
385 Объявляет — int flag = 0;
386 Объявляет — int n = requests.size();
387 Вызывает BOOST_MPI_CHECK_RESULT(MPI_Testall, (n, detail::c_data(requests), &flag, MPI_STATUSES_IGNORE))
389 Возвращает flag != 0
```

<a id="sym-1694997"></a>

## boost::mpi::wait_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/nonblocking.hpp, строка 420 · function

```
std::pair<OutputIterator,BidirectionalIterator> boost::mpi::wait_some(BidirectionalIterator first,BidirectionalIterator last,OutputIterator out)
```

AST · строки 420–534

```
423 Объявляет — using std::advance;
425 Если (first == last)
426   Возвращает std::make_pair(out, first)
428 Операция — typedef typename std::iterator_traits<BidirectionalIterator>::difference_type difference_type;
431 Объявляет — bool all_trivial_requests = true;
432 Объявляет — difference_type n = 0;
433 Объявляет — BidirectionalIterator current = first;
434 Объявляет — BidirectionalIterator start_of_completed = last;
435 Цикл с условием — while (true)
437   Если (optional<status> result = current->test())
438     Объявляет — using std::iter_swap;
441     Записывает в *out++ значение *result
444     Операция — --start_of_completed
446     Если (current == start_of_completed)
451       Вызывает std::reverse(start_of_completed, last)
452       Возвращает std::make_pair(out, start_of_completed)
457     Вызывает iter_swap(current, start_of_completed)
459     Переходит к следующей итерации — continue;
465   Записывает в all_trivial_requests значение all_trivial_requests && current->trivial()
468   Операция — ++n
469   Если (++current == start_of_completed)
470     Если (start_of_completed != last)
474       Вызывает std::reverse(start_of_completed, last)
475       Возвращает std::make_pair(out, start_of_completed)
481     Если (all_trivial_requests)
482       Объявляет — std::vector<MPI_Request> requests;
483       Объявляет — std::vector<int> indices(n);
484       Объявляет — std::vector<MPI_Status> stats(n);
485       Вызывает requests.reserve(n)
486       Цикл — for (current = first; current != last; ++current)
487         Вызывает requests.push_back(*current->trivial())
490       Объявляет — int num_completed;
491       Вызывает BOOST_MPI_CHECK_RESULT(MPI_Waitsome, (n, detail::c_data(requests), &num_completed, detail::c_data(indices), detail::c_data(stats)))
497       Объявляет — int current_offset = 0;
498       Записывает в current значение first
499       Цикл — for (int index = 0; index < num_completed; ++index, ++out)
500         Объявляет — using std::iter_swap;
503         Вызывает advance(current, indices[index] - current_offset)
504         Записывает в current_offset значение indices[index]
507         Объявляет — status stat;
508         Записывает в stat.m_status значение stats[index]
509         Записывает в *out значение stat
513         Записывает в *current->trivial() значение requests[indices[index]]
514         Операция — --start_of_completed
515         Вызывает iter_swap(current, start_of_completed)
521       Вызывает std::reverse(start_of_completed, last)
522       Возвращает std::make_pair(out, start_of_completed)
527     Записывает в n значение 0
528     Записывает в current значение first
533 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1694998"></a>

## boost::mpi::wait_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/nonblocking.hpp, строка 541 · function

```
BidirectionalIterator boost::mpi::wait_some(BidirectionalIterator first,BidirectionalIterator last)
```

AST · строки 541–634

```
543 Объявляет — using std::advance;
545 Если (first == last)
546   Возвращает first
548 Операция — typedef typename std::iterator_traits<BidirectionalIterator>::difference_type difference_type;
551 Объявляет — bool all_trivial_requests = true;
552 Объявляет — difference_type n = 0;
553 Объявляет — BidirectionalIterator current = first;
554 Объявляет — BidirectionalIterator start_of_completed = last;
555 Цикл с условием — while (true)
557   Если (optional<status> result = current->test())
558     Объявляет — using std::iter_swap;
561     Операция — --start_of_completed
565     Если (current == start_of_completed)
566       Возвращает start_of_completed
570     Вызывает iter_swap(current, start_of_completed)
572     Переходит к следующей итерации — continue;
578   Записывает в all_trivial_requests значение all_trivial_requests && current->trivial()
581   Операция — ++n
582   Если (++current == start_of_completed)
584     Если (start_of_completed != last)
585       Возвращает start_of_completed
590     Если (all_trivial_requests)
591       Объявляет — std::vector<MPI_Request> requests;
592       Объявляет — std::vector<int> indices(n);
593       Вызывает requests.reserve(n)
594       Цикл — for (current = first; current != last; ++current)
595         Вызывает requests.push_back(*current->trivial())
598       Объявляет — int num_completed;
599       Вызывает BOOST_MPI_CHECK_RESULT(MPI_Waitsome, (n, detail::c_data(requests), &num_completed, detail::c_data(indices), MPI_STATUSES_IGNORE))
605       Объявляет — int current_offset = 0;
606       Записывает в current значение first
607       Цикл — for (int index = 0; index < num_completed; ++index)
608         Объявляет — using std::iter_swap;
611         Вызывает advance(current, indices[index] - current_offset)
612         Записывает в current_offset значение indices[index]
616         Записывает в *current->trivial() значение requests[indices[index]]
617         Операция — --start_of_completed
618         Вызывает iter_swap(current, start_of_completed)
622       Возвращает start_of_completed
627     Записывает в n значение 0
628     Записывает в current значение first
633 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1694999"></a>

## boost::mpi::test_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/nonblocking.hpp, строка 666 · function

```
std::pair<OutputIterator,BidirectionalIterator> boost::mpi::test_some(BidirectionalIterator first,BidirectionalIterator last,OutputIterator out)
```

AST · строки 666–697

```
669 Объявляет — BidirectionalIterator current = first;
670 Объявляет — BidirectionalIterator start_of_completed = last;
671 Цикл с условием — while (current != start_of_completed)
673   Если (optional<status> result = current->test())
674     Объявляет — using std::iter_swap;
677     Записывает в *out++ значение *result
680     Операция — --start_of_completed
684     Вызывает iter_swap(current, start_of_completed)
686     Переходит к следующей итерации — continue;
690   Операция — ++current
695 Вызывает std::reverse(start_of_completed, last)
696 Возвращает std::make_pair(out, start_of_completed)
```

<a id="sym-1695000"></a>

## boost::mpi::test_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/mpi/nonblocking.hpp, строка 704 · function

```
BidirectionalIterator boost::mpi::test_some(BidirectionalIterator first,BidirectionalIterator last)
```

AST · строки 704–728

```
706 Объявляет — BidirectionalIterator current = first;
707 Объявляет — BidirectionalIterator start_of_completed = last;
708 Цикл с условием — while (current != start_of_completed)
710   Если (optional<status> result = current->test())
711     Объявляет — using std::iter_swap;
714     Операция — --start_of_completed
718     Вызывает iter_swap(current, start_of_completed)
720     Переходит к следующей итерации — continue;
724   Операция — ++current
727 Возвращает start_of_completed
```

