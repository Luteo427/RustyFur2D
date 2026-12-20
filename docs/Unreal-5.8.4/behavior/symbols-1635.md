# Записи 1634001–1635000

[По модулям](README.md) · [Предыдущий том](symbols-1634.md) · [Следующий том](symbols-1636.md)

<a id="sym-1634001"></a>

## boost::contract::exception_::get_entry_inv_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 415 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler boost::contract::exception_::get_entry_inv_failure_locked()
```

AST · строки 415–419

```
417 Объявляет — boost::lock_guard<boost::mutex> lock(entry_inv_failure_mutex::ref());
418 Возвращает get_entry_inv_failure_unlocked()
```

<a id="sym-1634002"></a>

## boost::contract::exception_::entry_inv_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 422 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::entry_inv_failure_unlocked(from where)
```

AST · строки 422–424

```
423 Вызывает entry_inv_failure_handler::ref()(where)
```

<a id="sym-1634003"></a>

## boost::contract::exception_::entry_inv_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 427 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::entry_inv_failure_locked(from where)
```

AST · строки 427–430

```
428 Объявляет — boost::lock_guard<boost::mutex> lock(entry_inv_failure_mutex::ref());
429 Вызывает entry_inv_failure_unlocked(where)
```

<a id="sym-1634004"></a>

## boost::contract::exception_::set_exit_inv_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 447 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler const & boost::contract::exception_::set_exit_inv_failure_unlocked(from_failure_handler const & f)
```

Границы Ctags · строки 447–451

```
449 Записывает в exit_inv_failure_handler::ref() значение f
450 Возвращает f
```

<a id="sym-1634005"></a>

## boost::contract::exception_::set_exit_inv_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 454 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler const & boost::contract::exception_::set_exit_inv_failure_locked(from_failure_handler const & f)
```

Границы Ctags · строки 454–458

```
456 Объявляет — boost::lock_guard<boost::mutex> lock(exit_inv_failure_mutex::ref());
457 Возвращает set_exit_inv_failure_unlocked(f)
```

<a id="sym-1634006"></a>

## boost::contract::exception_::get_exit_inv_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 461 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler boost::contract::exception_::get_exit_inv_failure_unlocked()
```

Возвращает результат exit_inv_failure_handler::ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает exit_inv_failure_handler::ref()
```

<a id="sym-1634007"></a>

## boost::contract::exception_::get_exit_inv_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 467 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler boost::contract::exception_::get_exit_inv_failure_locked()
```

AST · строки 467–471

```
469 Объявляет — boost::lock_guard<boost::mutex> lock(exit_inv_failure_mutex::ref());
470 Возвращает get_exit_inv_failure_unlocked()
```

<a id="sym-1634008"></a>

## boost::contract::exception_::exit_inv_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 474 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::exit_inv_failure_unlocked(from where)
```

AST · строки 474–476

```
475 Вызывает exit_inv_failure_handler::ref()(where)
```

<a id="sym-1634009"></a>

## boost::contract::exception_::exit_inv_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 479 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::exit_inv_failure_locked(from where)
```

AST · строки 479–482

```
480 Объявляет — boost::lock_guard<boost::mutex> lock(exit_inv_failure_mutex::ref());
481 Вызывает exit_inv_failure_unlocked(where)
```

<a id="sym-1634010"></a>

## boost::contract::set_entry_invariant_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 485 · prototype

```
from_failure_handler const & boost::contract::set_entry_invariant_failure(from_failure_handler const & f)
```

[Разбор связанной реализации](symbols-1634.md#sym-1633877)

<a id="sym-1634011"></a>

## boost::contract::set_exit_invariant_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 488 · prototype

```
from_failure_handler const & boost::contract::set_exit_invariant_failure(from_failure_handler const & f)
```

[Разбор связанной реализации](symbols-1634.md#sym-1633880)

<a id="sym-1634012"></a>

## boost::contract::set_invariant_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 492 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler const & boost::contract::set_invariant_failure(from_failure_handler const & f)
```

Границы Ctags · строки 492–497

```
494 Вызывает set_entry_invariant_failure(f)
495 Вызывает set_exit_invariant_failure(f)
496 Возвращает f
```

<a id="sym-1634013"></a>

## boost::contract::detail::checking::init_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/detail/checking.hpp, строка 20 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::detail::checking::init_unlocked()
```

AST · строки 20–20

```
20 Записывает в flag::ref() значение true
```

<a id="sym-1634014"></a>

## boost::contract::detail::checking::init_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/detail/checking.hpp, строка 23 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::detail::checking::init_locked()
```

AST · строки 23–26

```
24 Объявляет — boost::lock_guard<boost::mutex> lock(mutex::ref());
25 Вызывает init_unlocked()
```

<a id="sym-1634015"></a>

## boost::contract::detail::checking::done_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/detail/checking.hpp, строка 29 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::detail::checking::done_unlocked()
```

AST · строки 29–29

```
29 Записывает в flag::ref() значение false
```

<a id="sym-1634016"></a>

## boost::contract::detail::checking::done_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/detail/checking.hpp, строка 32 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::detail::checking::done_locked()
```

AST · строки 32–35

```
33 Объявляет — boost::lock_guard<boost::mutex> lock(mutex::ref());
34 Вызывает done_unlocked()
```

<a id="sym-1634017"></a>

## boost::contract::detail::checking::already_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/detail/checking.hpp, строка 38 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE bool boost::contract::detail::checking::already_unlocked()
```

Возвращает результат flag::ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает flag::ref()
```

<a id="sym-1634018"></a>

## boost::contract::detail::checking::already_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/detail/checking.hpp, строка 41 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE bool boost::contract::detail::checking::already_locked()
```

AST · строки 41–44

```
42 Объявляет — boost::lock_guard<boost::mutex> lock(mutex::ref());
43 Возвращает already_unlocked()
```

<a id="sym-1634019"></a>

## boost::contract::null_old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/old.hpp, строка 19 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE old_value boost::contract::null_old()
```

Возвращает результат old_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает old_value()
```

<a id="sym-1634020"></a>

## boost::contract::make_old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/old.hpp, строка 22 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE old_pointer boost::contract::make_old(old_value const & old)
```

Возвращает результат old_pointer с аргументами 0, old. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–24

```
23 Возвращает old_pointer(0, old)
```

<a id="sym-1634021"></a>

## boost::contract::make_old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/old.hpp, строка 27 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE old_pointer boost::contract::make_old(virtual_ * v,old_value const & old)
```

Возвращает результат old_pointer с аргументами v, old. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–29

```
28 Возвращает old_pointer(v, old)
```

<a id="sym-1634022"></a>

## boost::contract::detail::none::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/none.hpp, строка 15 · function

```
none & boost::contract::detail::none::value()
```

Границы Ctags · строки 15–18

```
16 Объявляет — static none none_value;
17 Возвращает none_value
```

<a id="sym-1634023"></a>

## boost::contract::detail::constructor::constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/constructor.hpp, строка 34 · function

```
boost::contract::detail::constructor::constructor(C * obj)
```

AST · строки 34–35

```
34 Инициализирует — : cond_inv</* VR = */ none, C>( boost::contract::from_constructor, obj)
35 Пустое тело функции.
```

<a id="sym-1634024"></a>

## boost::contract::detail::constructor::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/constructor.hpp, строка 40 · function

```
void boost::contract::detail::constructor::init()
```

AST · строки 40–58

```
41 Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
42   Если (checking::already())
42     Завершает вызов без значения
45 Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_ENTRY_INVARIANTS
47   Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
48     Объявляет — checking k;
50   Вызывает this->check_entry_static_inv()
55 Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_OLDS
56   Вызывает this->copy_old()
```

<a id="sym-1634025"></a>

## boost::contract::detail::constructor::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/constructor.hpp, строка 65 · function

```
~constructor () boost::contract::detail::constructor::BOOST_NOEXCEPT_IF(false)
```

AST · строки 65–89

```
66 Вызывает this->assert_initialized()
67 Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
68   Если (checking::already())
68     Завершает вызов без значения
69   Объявляет — checking k;
74 Если (uncaught_exception())
75   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXIT_INVARIANTS
76     Вызывает this->check_exit_static_inv()
78   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXCEPTS
79     Вызывает this->check_except()
81 Иначе
82   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXIT_INVARIANTS
83     Вызывает this->check_exit_all_inv()
85   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_POSTCONDITIONS
86     Вызывает this->check_post(none())
```

<a id="sym-1634026"></a>

## boost::contract::detail::destructor::destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/destructor.hpp, строка 34 · function

```
boost::contract::detail::destructor::destructor(C * obj)
```

AST · строки 34–35

```
34 Инициализирует — : cond_inv</* VR = */ none, C>( boost::contract::from_destructor, obj)
35 Пустое тело функции.
```

<a id="sym-1634027"></a>

## boost::contract::detail::destructor::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/destructor.hpp, строка 40 · function

```
void boost::contract::detail::destructor::init()
```

AST · строки 40–58

```
41 Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
42   Если (checking::already())
42     Завершает вызов без значения
45 Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_ENTRY_INVARIANTS
47   Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
48     Объявляет — checking k;
51   Вызывает this->check_entry_all_inv()
55 Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_OLDS
56   Вызывает this->copy_old()
```

<a id="sym-1634028"></a>

## boost::contract::detail::destructor::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/destructor.hpp, строка 65 · function

```
~destructor () boost::contract::detail::destructor::BOOST_NOEXCEPT_IF(false)
```

AST · строки 65–96

```
66 Вызывает this->assert_initialized()
67 Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
68   Если (checking::already())
68     Завершает вызов без значения
69   Объявляет — checking k;
81 Если (uncaught_exception())
82   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXIT_INVARIANTS
83     Вызывает this->check_exit_all_inv()
85   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXCEPTS
86     Вызывает this->check_except()
88 Иначе
89   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXIT_INVARIANTS
90     Вызывает this->check_exit_static_inv()
92   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_POSTCONDITIONS
93     Вызывает this->check_post(none())
```

<a id="sym-1634029"></a>

## boost::contract::detail::function::function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/function.hpp, строка 31 · function

```
boost::contract::detail::function::function()
```

AST · строки 31–32

```
31 Инициализирует — : cond_post</* VR = */ none>( boost::contract::from_function)
32 Пустое тело функции.
```

<a id="sym-1634030"></a>

## boost::contract::detail::function::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/function.hpp, строка 37 · function

```
void boost::contract::detail::function::init()
```

AST · строки 37–54

```
38 Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
39   Если (checking::already())
39     Завершает вызов без значения
41 Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_PRECONDITIONS
43   Ветка препроцессора — #if !defined(BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION) && \
46     Объявляет — checking k;
48   Вызывает this->check_pre()
51 Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_OLDS
52   Вызывает this->copy_old()
```

<a id="sym-1634031"></a>

## boost::contract::detail::function::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/function.hpp, строка 60 · function

```
~function () boost::contract::detail::function::BOOST_NOEXCEPT_IF(false)
```

AST · строки 60–76

```
61 Вызывает this->assert_initialized()
62 Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
63   Если (checking::already())
63     Завершает вызов без значения
64   Объявляет — checking k;
67 Если (uncaught_exception())
68   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXCEPTS
69     Вызывает this->check_except()
71 Иначе
72   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_POSTCONDITIONS
73     Вызывает this->check_post(none())
```

<a id="sym-1634032"></a>

## boost::contract::detail::public_function::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/public_function.hpp, строка 73 · function

```
void boost::contract::detail::public_function::init()
```

AST с фрагментами · строки 73–127

```
74 Ветка препроцессора — #if !defined(BOOST_CONTRACT_NO_POSTCONDITIONS) || \
76   Вызывает this->init_subcontracted_old()
78 Если (!this->base_call())
79   Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
80     Если (checking::already())
80       Завершает вызов без значения
83   Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
84     Объявляет — checking k;
86   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_ENTRY_INVARIANTS
87     Вызывает this->check_subcontracted_entry_inv()
89   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_PRECONDITIONS
90     Ветка препроцессора — #ifndef \
91       Операция — BOOST_CONTRACT_PRECONDITIONS_DISABLE_NO_ASSERTION
92       Вызывает this->check_subcontracted_pre()
93       Фрагмент с неоднозначным синтаксисом — }
94       Ветка препроцессора — #else
95         Фрагмент с неоднозначным синтаксисом — }
96         Вызывает this->check_subcontracted_pre()
98     Ветка препроцессора — #else
100   Операция — #endif
101   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_OLDS
102     Вызывает this->copy_subcontracted_old()
104 Иначе
105   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_ENTRY_INVARIANTS
106     Вызывает this->check_subcontracted_entry_inv()
108   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_PRECONDITIONS
109     Вызывает this->check_subcontracted_pre()
111   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_OLDS
112     Вызывает this->copy_subcontracted_old()
114   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXIT_INVARIANTS
115     Вызывает this->check_subcontracted_exit_inv()
117   Если (uncaught_exception())
118     Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXCEPTS
119       Вызывает this->check_subcontracted_except()
121   Иначе
122     Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_POSTCONDITIONS
123       Вызывает this->check_subcontracted_post()
```

<a id="sym-1634033"></a>

## boost::contract::detail::public_function::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/public_function.hpp, строка 134 · function

```
~public_function () boost::contract::detail::public_function::BOOST_NOEXCEPT_IF(false)
```

AST · строки 134–155

```
135 Вызывает this->assert_initialized()
136 Если (!this->base_call())
137   Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
138     Если (checking::already())
138       Завершает вызов без значения
139     Объявляет — checking k;
142   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXIT_INVARIANTS
143     Вызывает this->check_subcontracted_exit_inv()
145   Если (uncaught_exception())
146     Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXCEPTS
147       Вызывает this->check_subcontracted_except()
149   Иначе
150     Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_POSTCONDITIONS
151       Вызывает this->check_subcontracted_post()
```

<a id="sym-1634034"></a>

## boost::contract::detail::static_public_function::static_public_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/static_public_function.hpp, строка 35 · function

```
boost::contract::detail::static_public_function::static_public_function()
```

AST · строки 35–36

```
35 Инициализирует — : cond_inv</* VR = */ none, C>( boost::contract::from_function, /* obj = */ 0)
36 Пустое тело функции.
```

<a id="sym-1634035"></a>

## boost::contract::detail::static_public_function::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/static_public_function.hpp, строка 42 · function

```
void boost::contract::detail::static_public_function::init()
```

AST с фрагментами · строки 42–71

```
43 Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
44   Если (checking::already())
44     Завершает вызов без значения
46 Ветка препроцессора — #if !defined(BOOST_CONTRACT_NO_ENTRY_INVARIANTS) || \
49   Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
50     Объявляет — checking k;
52   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_ENTRY_INVARIANTS
53     Вызывает this->check_entry_static_inv()
55   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_PRECONDITIONS
56     Ветка препроцессора — #ifndef \
57       Операция — BOOST_CONTRACT_PRECONDITIONS_DISABLE_NO_ASSERTION
58       Вызывает this->check_pre()
59       Фрагмент с неоднозначным синтаксисом — }
60       Ветка препроцессора — #else
61         Фрагмент с неоднозначным синтаксисом — }
62         Вызывает this->check_pre()
64     Ветка препроцессора — #else
67 Операция — #endif
68 Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_OLDS
69   Вызывает this->copy_old()
```

<a id="sym-1634036"></a>

## boost::contract::detail::static_public_function::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/operation/static_public_function.hpp, строка 78 · function

```
~static_public_function () boost::contract::detail::static_public_function::BOOST_NOEXCEPT_IF(false)
```

AST · строки 78–97

```
79 Вызывает this->assert_initialized()
80 Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
81   Если (checking::already())
81     Завершает вызов без значения
82   Объявляет — checking k;
85 Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXIT_INVARIANTS
86   Вызывает this->check_exit_static_inv()
88 Если (uncaught_exception())
89   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXCEPTS
90     Вызывает this->check_except()
92 Иначе
93   Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_POSTCONDITIONS
94     Вызывает this->check_post(none())
```

<a id="sym-1634037"></a>

## boost::contract::detail::static_local_var::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/static_local_var.hpp, строка 20 · function

```
T & boost::contract::detail::static_local_var::ref()
```

Границы Ctags · строки 20–23

```
21 Объявляет — static T data;
22 Возвращает data
```

<a id="sym-1634038"></a>

## boost::contract::detail::static_local_var_init::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/static_local_var.hpp, строка 32 · function

```
T & boost::contract::detail::static_local_var_init::ref()
```

Границы Ctags · строки 32–35

```
33 Объявляет — static T data = init;
34 Возвращает data
```

<a id="sym-1634039"></a>

## boost::contract::detail::optional_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/type_traits/optional.hpp, строка 33 · function

```
T & boost::contract::detail::optional_get(T & x)
```

Границы Ctags · строки 33–33

```
33 Возвращает x
```

<a id="sym-1634040"></a>

## boost::contract::detail::optional_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/type_traits/optional.hpp, строка 35 · function

```
T & boost::contract::detail::optional_get(boost::optional<T> & x)
```

Возвращает результат x.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35–35

```
35 Возвращает x.get()
```

<a id="sym-1634041"></a>

## boost::contract::detail::optional_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/type_traits/optional.hpp, строка 37 · function

```
T & boost::contract::detail::optional_get(boost::optional<T &> & x)
```

Возвращает результат x.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 37–37

```
37 Возвращает x.get()
```

<a id="sym-1634042"></a>

## boost::contract::function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/function.hpp, строка 75 · function

```
specify_precondition_old_postcondition_except<> boost::contract::function()
```

AST · строки 75–85

```
77 Ветка препроцессора — #if !defined(BOOST_CONTRACT_NO_FUNCTIONS) || \
80   Возвращает specify_precondition_old_postcondition_except<>( new boost::contract::detail::function())
82   Ветка препроцессора — #else
83     Возвращает specify_precondition_old_postcondition_except<>()
```

<a id="sym-1634043"></a>

## boost::contract::old_value_copy::old_value_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 212 · function

```
boost::contract::old_value_copy::old_value_copy(T const & old)
```

AST · строки 212–213

```
212 Инициализирует — : old_(old)
213 Пустое тело функции.
```

<a id="sym-1634044"></a>

## boost::contract::old_value_copy::old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 223 · function

```
T const & boost::contract::old_value_copy::old() const
```

Границы Ctags · строки 223–223

```
223 Возвращает old_
```

<a id="sym-1634045"></a>

## boost::contract::old_ptr::old_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 267 · function

```
boost::contract::old_ptr::old_ptr()
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-1634046"></a>

## boost::contract::old_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 283 · function

```
T const & boost::contract::old_ptr::operator *() const
```

Границы Ctags · строки 283–291

```
284 Вызывает BOOST_STATIC_ASSERT_MSG( boost::contract::is_old_value_copyable<T>::value, "old_ptr<T> requires T copyable (see is_old_value_copyable<T>), " "otherwise use old_ptr_if_copyable<T>" )
289 Вызывает BOOST_CONTRACT_DETAIL_DEBUG(typed_copy_)
290 Возвращает typed_copy_->old()
```

<a id="sym-1634047"></a>

## boost::contract::old_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 307 · function

```
T const * boost::contract::old_ptr::operator ->() const
```

AST · строки 307–315

```
308 Вызывает BOOST_STATIC_ASSERT_MSG( boost::contract::is_old_value_copyable<T>::value, "old_ptr<T> requires T copyble (see is_old_value_copyable<T>), " "otherwise use old_ptr_if_copyable<T>" )
313 Если (typed_copy_)
313   Возвращает &typed_copy_->old()
314 Возвращает 0
```

<a id="sym-1634048"></a>

## boost::contract::old_ptr::old_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 335 · function

```
boost::contract::old_ptr::old_ptr(boost::shared_ptr<old_value_copy<T>> old)
```

AST · строки 335–336

```
336 Инициализирует — : typed_copy_(old)
336 Пустое тело функции.
```

<a id="sym-1634049"></a>

## boost::contract::old_ptr_if_copyable::old_ptr_if_copyable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 385 · function

```
boost::contract::old_ptr_if_copyable::old_ptr_if_copyable()
```

AST · строки 385–385

```
385 Пустое тело функции.
```

<a id="sym-1634050"></a>

## boost::contract::old_ptr_if_copyable::old_ptr_if_copyable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 399 · function

```
boost::contract::old_ptr_if_copyable::old_ptr_if_copyable(old_ptr<T> const & other)
```

AST · строки 399–400

```
399 Инициализирует — : typed_copy_(other.typed_copy_)
400 Пустое тело функции.
```

<a id="sym-1634051"></a>

## boost::contract::old_ptr_if_copyable::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 416 · function

```
T const & boost::contract::old_ptr_if_copyable::operator *() const
```

Границы Ctags · строки 416–419

```
417 Вызывает BOOST_CONTRACT_DETAIL_DEBUG(typed_copy_)
418 Возвращает typed_copy_->old()
```

<a id="sym-1634052"></a>

## boost::contract::old_ptr_if_copyable::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 435 · function

```
T const * boost::contract::old_ptr_if_copyable::operator ->() const
```

AST · строки 435–438

```
436 Если (typed_copy_)
436   Возвращает &typed_copy_->old()
437 Возвращает 0
```

<a id="sym-1634053"></a>

## boost::contract::old_ptr_if_copyable::old_ptr_if_copyable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 458 · function

```
boost::contract::old_ptr_if_copyable::old_ptr_if_copyable(boost::shared_ptr<old_value_copy<T>> old)
```

AST · строки 458–459

```
459 Инициализирует — : typed_copy_(old)
459 Пустое тело функции.
```

<a id="sym-1634054"></a>

## boost::contract::old_value::old_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 501 · function

```
boost::contract::old_value::old_value(T const & old,typename boost::enable_if<boost::contract::is_old_value_copyable<T>>::type * =0)
```

Границы Ctags · строки 501–514

```
514 Пустое тело функции.
```

<a id="sym-1634055"></a>

## boost::contract::old_value::old_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 530 · function

```
boost::contract::old_value::old_value(T const & old,typename boost::disable_if<boost::contract::is_old_value_copyable<T>>::type * =0)
```

Границы Ctags · строки 530–538

```
538 Пустое тело функции.
```

<a id="sym-1634056"></a>

## boost::contract::old_value::old_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 542 · function

```
boost::contract::old_value::old_value()
```

AST · строки 542–542

```
542 Пустое тело функции.
```

<a id="sym-1634057"></a>

## boost::contract::old_pointer::operator old_ptr_if_copyable<T>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 576 · function

```
boost::contract::old_pointer::operator old_ptr_if_copyable<T>()
```

Границы Ctags · строки 576–578

```
577 Возвращает get<old_ptr_if_copyable<T> >()
```

<a id="sym-1634058"></a>

## boost::contract::old_pointer::operator old_ptr<T>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 593 · function

```
boost::contract::old_pointer::operator old_ptr<T>()
```

Границы Ctags · строки 593–595

```
594 Возвращает get<old_ptr<T> >()
```

<a id="sym-1634059"></a>

## boost::contract::old_pointer::old_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 600 · function

```
boost::contract::old_pointer::old_pointer(virtual_ * v,old_value const & old)
```

AST · строки 600–601

```
601 Инициализирует — : v_(v), untyped_copy_(old.untyped_copy_)
601 Пустое тело функции.
```

<a id="sym-1634060"></a>

## boost::contract::old_pointer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 607 · function

```
Ptr boost::contract::old_pointer::get()
```

AST с фрагментами · строки 607–663

```
608 Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_OLDS
609   Если (!boost::contract::is_old_value_copyable<typename Ptr::element_type>::value)
611     Вызывает BOOST_CONTRACT_DETAIL_DEBUG(!untyped_copy_)
612     Возвращает Ptr()
613     Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
614   Иначе
614     Если (!v_ && boost::contract::detail::checking::already())
615       Возвращает Ptr()
616       Операция — #endif
617     Иначе
617       Если (!v_)
618         Вызывает BOOST_CONTRACT_DETAIL_DEBUG(untyped_copy_)
619         Операция — typedef old_value_copy<typename Ptr::element_type> copied_type;
620         Объявляет — boost::shared_ptr<copied_type> typed_copy = // Un-erase type. boost::static_pointer_cast<copied_type>(untyped_copy_);
622         Вызывает BOOST_CONTRACT_DETAIL_DEBUG(typed_copy)
623         Возвращает Ptr(typed_copy)
624       Иначе
624         Если ( v_->action_ == boost::contract::virtual_::push_old_init_copy || v_->action_ == boost::contract::virtual_::push_old_ftor_copy )
628           Вызывает BOOST_CONTRACT_DETAIL_DEBUG(untyped_copy_)
629           Объявляет — std::queue<boost::shared_ptr<void> >& copies = v_->action_ == boost::contract::virtual_::push_old_ftor_copy ? v_->old_ftor_copies_ : v_->old_init_copies_ ;
635           Вызывает copies.push(untyped_copy_)
636           Возвращает Ptr()
637         Иначе
637           Если ( boost::contract::virtual_::pop_old_init_copy(v_->action_) || v_->action_ == boost::contract::virtual_::pop_old_ftor_copy )
642             Вызывает BOOST_CONTRACT_DETAIL_DEBUG(!untyped_copy_)
644             Объявляет — std::queue<boost::shared_ptr<void> >& copies = v_->action_ == boost::contract::virtual_::pop_old_ftor_copy ? v_->old_ftor_copies_ : v_->old_init_copies_ ;
650             Объявляет — boost::shared_ptr<void> untyped_copy = copies.front();
651             Вызывает BOOST_CONTRACT_DETAIL_DEBUG(untyped_copy)
652             Вызывает copies.pop()
654             Операция — typedef old_value_copy<typename Ptr::element_type> copied_type;
655             Объявляет — boost::shared_ptr<copied_type> typed_copy = // Un-erase type. boost::static_pointer_cast<copied_type>(untyped_copy);
657             Вызывает BOOST_CONTRACT_DETAIL_DEBUG(typed_copy)
658             Возвращает Ptr(typed_copy)
660   Вызывает BOOST_CONTRACT_DETAIL_DEBUG(!untyped_copy_)
662 Возвращает Ptr()
```

<a id="sym-1634061"></a>

## boost::contract::null_old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 690 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC old_value boost::contract::null_old()
```

Комментарий исходника

```
@cond */ BOOST_CONTRACT_DETAIL_DECLSPEC /** @endcond
```

<a id="sym-1634062"></a>

## boost::contract::make_old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 718 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC old_pointer boost::contract::make_old(old_value const & old)
```

Комментарий исходника

```
@cond */ BOOST_CONTRACT_DETAIL_DECLSPEC /** @endcond
```

<a id="sym-1634063"></a>

## boost::contract::make_old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 750 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC old_pointer boost::contract::make_old(virtual_ * v,old_value const & old)
```

Комментарий исходника

```
@cond */ BOOST_CONTRACT_DETAIL_DECLSPEC /** @endcond
```

<a id="sym-1634064"></a>

## boost::contract::copy_old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 766 · function

```
bool boost::contract::copy_old()
```

AST · строки 766–776

```
767 Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_OLDS
768   Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
769     Возвращает !boost::contract::detail::checking::already()
770     Ветка препроцессора — #else
771       Возвращает true
773   Ветка препроцессора — #else
774     Возвращает false
```

<a id="sym-1634065"></a>

## boost::contract::copy_old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 800 · function

```
bool boost::contract::copy_old(virtual_ * v)
```

AST · строки 800–810

```
801 Если (!v)
802   Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
803     Возвращает !boost::contract::detail::checking::already()
804     Ветка препроцессора — #else
805       Возвращает true
808 Возвращает v->action_ == boost::contract::virtual_::push_old_init_copy || v->action_ == boost::contract::virtual_::push_old_ftor_copy
```

<a id="sym-1634066"></a>

## boost::contract::copy_old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/old.hpp, строка 812 · function

```
bool boost::contract::copy_old(virtual_ * v)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 812–818

```
817 Возвращает false
```

<a id="sym-1634067"></a>

## boost::contract::public_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/public_function.hpp, строка 135 · function

```
specify_precondition_old_postcondition_except<> boost::contract::public_function()
```

AST · строки 135–142

```
136 Ветка препроцессора — #if BOOST_CONTRACT_PUBLIC_FUNCTIONS_IMPL_
137   Возвращает specify_precondition_old_postcondition_except<>( new boost::contract::detail::static_public_function<Class>())
139   Ветка препроцессора — #else
140     Возвращает specify_precondition_old_postcondition_except<>()
```

<a id="sym-1634068"></a>

## boost::contract::public_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/public_function.hpp, строка 217 · function

```
specify_precondition_old_postcondition_except<> boost::contract::public_function(Class * obj)
```

AST с фрагментами · строки 217–246

```
218 Ветка препроцессора — #if BOOST_CONTRACT_PUBLIC_FUNCTIONS_IMPL_
219   Возвращает specify_precondition_old_postcondition_except<>( new boost::contract::detail::public_function< boost::contract::detail::none, boost::contract::detail::none, boost::contract::detail::none, Class BOOST_CONTRACT_DETAIL_NO_TVARIADIC_COMMA( BOOST_CONTRACT_MAX_ARGS) BOOST_CONTRACT_DETAIL_NO_TVARIADIC_ENUM_Z(1, BOOST_CONTRACT_MAX_ARGS, boost::contract::detail::none ) >( static_cast<boost::contract::virtual_*>(0), obj, boost::contract::detail::none::value() BOOST_CONTRACT_DETAIL_NO_TVARIADIC_COMMA( BOOST_CONTRACT_MAX_ARGS) BOOST_CONTRACT_DETAIL_NO_TVARIADIC_ENUM_Z(1, BOOST_CONTRACT_MAX_ARGS, boost::contract::detail::none::value() ) ) )
243   Ветка препроцессора — #else
244     Возвращает specify_precondition_old_postcondition_except<>()
```

<a id="sym-1634069"></a>

## boost::contract::public_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/public_function.hpp, строка 387 · prototype

```
specify_precondition_old_postcondition_except<> boost::contract::public_function(virtual_ * v,Class * obj)
```

Комментарий исходника

```
Program contracts for void virtual public functions that do not override.

This is used to specify preconditions, postconditions, exception guarantees,
old value copies at body, and check class invariants for public functions
that are virtual, do not override, and return @c void:

@code
class u {
friend class boost::contract::access;

void invariant() const { // Optional (as for static and volatile).
BOOST_CONTRACT_ASSERT(...);
...
}

public:
void f(..., boost::contract::virtual_* v = 0) {
boost::contract::old_ptr<old_type> old_var;
boost::contract::check c = boost::contract::public_function(v, this)
.precondition([&] { // Optional.
BOOST_CONTRACT_ASSERT(...);
...
})
.old([&] { // Optional.
old_var = BOOST_CONTRACT_OLDOF(v, old_expr);
...
})
.postcondition([&] { // Optional.
BOOST_CONTRACT_ASSERT(...);
...
})
.except([&] { // Optional.
BOOST_CONTRACT_ASSERT(...);
...
})
;

... // Function body.
}

...
};
@endcode

A virtual public function should always call
@RefFunc{boost::contract::public_function} otherwise this library will not
be able to correctly use it for subcontracting.

@see @RefSect{tutorial.virtual_public_functions, Virtual Public Functions}

@param v    The trailing parameter of type
@RefClass{boost::contract::virtual_}<c>*</c> and default value
@c 0 from the enclosing virtual public function.
@param obj  The object @c this from the scope of the enclosing virtual
public function declaring the contract.
This object might be mutable, @c const, @c volatile, or
<c>const volatile</c> depending on the cv-qualifier of the
enclosing function (volatile public functions will check
volatile class invariants, see
@RefSect{extras.volatile_public_functions,
Volatile Public Functions}).

@tparam Class   The type of the class containing the virtual public function
declaring the contract.
(Usually this template parameter is automatically deduced by
C++ and it does not need to be explicitly specified by
programmers.)

@return The result of this function must be assigned to a variable of type
@RefClass{boost::contract::check} declared explicitly (i.e., without
using C++11 @c auto declarations) and locally just before the code
of the public function body (otherwise this library will generate a
run-time error, see
@RefMacro{BOOST_CONTRACT_ON_MISSING_CHECK_DECL}).
```

<a id="sym-1634070"></a>

## boost::contract::public_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/public_function.hpp, строка 491 · prototype

```
specify_precondition_old_postcondition_except<VirtualResult> boost::contract::public_function(virtual_ * v,VirtualResult & r,Class * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634071"></a>

## boost::contract::public_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/public_function.hpp, строка 706 · prototype

```
boost::contract::public_function(virtual_ * v,F f,Class * obj,Args &...args)
```

Комментарий исходника

```
Program contracts for void public functions overrides (virtual or not).

This is used to specify preconditions, postconditions, exception guarantees,
old value copies at body, and check class invariants for public function
overrides (virtual or not) that return @c void:

@code
class u
#define BASES private boost::contract::constructor_precondition<u>, \
public b, private w
: BASES
{
friend class boost::contract::access;

typedef BOOST_CONTRACT_BASE_TYPES(BASES) base_types;
#undef BASES

void invariant() const { // Optional (as for static and volatile).
BOOST_CONTRACT_ASSERT(...);
...
}

BOOST_CONTRACT_OVERRIDES(f)

public:
// Override from `b::f`.
void f(t_1 a_1, ..., t_n a_n, boost::contract::virtual_* v = 0) {
boost::contract::old_ptr<old_type> old_var;
boost::contract::check c = boost::contract::public_function<
override_f>(v, &u::f, this, a_1, ..., a_n)
.precondition([&] { // Optional.
BOOST_CONTRACT_ASSERT(...);
...
})
.old([&] { // Optional.
old_var = BOOST_CONTRACT_OLDOF(v, old_expr);
...
})
.postcondition([&] { // Optional.
BOOST_CONTRACT_ASSERT(...);
...
})
.except([&] { // Optional.
BOOST_CONTRACT_ASSERT(...);
...
})
;

... // Function body.
}

...
};
@endcode

A public function override should always call
@RefFunc{boost::contract::public_function} otherwise this library will not
be able to correctly use it for subcontracting.

@see    @RefSect{tutorial.public_function_overrides__subcontracting_,
Public Function Overrides}

@param v    The trailing parameter of type
@RefClass{boost::contract::virtual_}<c>*</c> and default value
@c 0 from the enclosing public function override.
@param f    A pointer to the enclosing public function override declaring
the contract (but see @RefSect{advanced.function_overloads,
Function Overloads}).
@param obj  The object @c this from the scope of the enclosing public
function override declaring the contract.
This object might be mutable, @c const, @c volatile, or
<c>const volatile</c> depending on the cv-qualifier of the
enclosing function (volatile public functions will check
volatile class invariants, see
@RefSect{extras.volatile_public_functions,
Volatile Public Functions}).
@param args All arguments passed to the enclosing public function override
declaring the contract (by reference and in the order they
appear in the enclosing function declaration), but excluding the
trailing argument @c v.

@tparam Override    The type trait <c>override_<i>function-name</i></c>
declared using the @RefMacro{BOOST_CONTRACT_OVERRIDE} or
related macros.
This template parameter must be explicitly specified
(because there is no function argument from which it can
be automatically deduced by C++).
@tparam F   The function pointer type of the enclosing public function
override declaring the contract.
(Usually this template parameter is automatically deduced by
C++ and it does not need to be explicitly specified by
programmers.)
@tparam Class   The type of the class containing the virtual public function
declaring the contract.
(Usually this template parameter is automatically deduced by
C++ and it does not need to be explicitly specified by
programmers.)
@tparam Args    The types of all parameters passed to the enclosing public
function override declaring the contract, but excluding the
trailing parameter type <c>boost::contract::virtual_*</c>.
On compilers that do not support variadic templates, this
library internally implements this function using
preprocessor meta-programming (in this case, the maximum
number of supported arguments is defined by
@RefMacro{BOOST_CONTRACT_MAX_ARGS}).
(Usually these template parameters are automatically deduced
by C++ and they do not need to be explicitly specified by
programmers.)

@return The result of this function must be assigned to a variable of type
@RefClass{boost::contract::check} declared explicitly (i.e., without
using C++11 @c auto declarations) and locally just before the code
of the public function body (otherwise this library will generate a
run-time error, see
@RefMacro{BOOST_CONTRACT_ON_MISSING_CHECK_DECL}).
```

<a id="sym-1634072"></a>

## boost::contract::public_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/public_function.hpp, строка 850 · prototype

```
specify_precondition_old_postcondition_except<VirtualResult> boost::contract::public_function(virtual_ * v,VirtualResult & r,F f,Class * obj,Args &...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634073"></a>

## boost::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 61 · function

```
boost::optional<TypeOut> boost::convert(TypeIn const & value_in,Converter const & converter)
```

AST · строки 61–66

```
63 Объявляет — auto result = optional<TypeOut>();
64 Вызывает boost::unwrap_ref(converter)(value_in, result)
65 Возвращает result
```

<a id="sym-1634074"></a>

## boost::cnv::detail::delayed_resolution::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 72 · function

```
optional<TypeOut> boost::cnv::detail::delayed_resolution::convert(TypeIn const & value_in)
```

AST · строки 72–75

```
74 Возвращает boost::convert<TypeOut>(value_in, Converter())
```

<a id="sym-1634075"></a>

## boost::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 91 · function

```
boost::optional<TypeOut> boost::convert(TypeIn const & value_in)
```

AST · строки 91–94

```
93 Возвращает cnv::detail::delayed_resolution<TypeOut, TypeIn>::convert(value_in)
```

<a id="sym-1634076"></a>

## boost::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 103 · function

```
TypeOut boost::convert(TypeIn const & value_in,Converter const & converter,boost::detail::throw_on_failure)
```

AST · строки 103–106

```
105 Возвращает convert<TypeOut>(value_in, converter).value()
```

<a id="sym-1634077"></a>

## boost::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 110 · function

```
std::enable_if<is_convertible<Fallback,TypeOut>::value,TypeOut>::type boost::convert(TypeIn const & value_in,Converter const & converter,Fallback const & fallback)
```

AST · строки 110–113

```
112 Возвращает convert<TypeOut>(value_in, converter).value_or(fallback)
```

<a id="sym-1634078"></a>

## boost::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 117 · function

```
std::enable_if<cnv::is_fun<Fallback,TypeOut>::value,TypeOut>::type boost::convert(TypeIn const & value_in,Converter const & converter,Fallback fallback)
```

AST · строки 117–120

```
119 Возвращает convert<TypeOut>(value_in, converter).value_or_eval(fallback)
```

<a id="sym-1634079"></a>

## boost::cnv::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 130 · function

```
boost::cnv::reference::reference(Converter const & cnv)
```

AST · строки 130–130

```
130 Инициализирует — : converter_(cnv)
130 Пустое тело функции.
```

<a id="sym-1634080"></a>

## boost::cnv::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 131 · function

```
boost::cnv::reference::reference(Converter && cnv)
```

AST · строки 131–131

```
131 Инициализирует — : converter_(std::move(cnv))
131 Пустое тело функции.
```

<a id="sym-1634081"></a>

## boost::cnv::reference::value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 134 · function

```
this_type & boost::cnv::reference::value_or(TypeOut const & fallback)
```

AST с фрагментами · строки 134–137

```
136 Возвращает (fallback_ = fallback, *this)
```

<a id="sym-1634082"></a>

## boost::cnv::reference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 140 · function

```
TypeOut boost::cnv::reference::operator ()(TypeIn const & value_in) const
```

AST · строки 140–144

```
142 Объявляет — auto result = convert<TypeOut>(value_in, converter_);
143 Возвращает result ? result.get() : fallback_.value()
```

<a id="sym-1634083"></a>

## boost::cnv::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 156 · function

```
boost::cnv::reference::reference(Converter const & cnv)
```

AST · строки 156–156

```
156 Инициализирует — : converter_(cnv)
156 Пустое тело функции.
```

<a id="sym-1634084"></a>

## boost::cnv::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 157 · function

```
boost::cnv::reference::reference(Converter && cnv)
```

AST · строки 157–157

```
157 Инициализирует — : converter_(std::move(cnv))
157 Пустое тело функции.
```

<a id="sym-1634085"></a>

## boost::cnv::reference::value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 160 · function

```
this_type & boost::cnv::reference::value_or(TypeOut const & fallback)
```

AST с фрагментами · строки 160–163

```
162 Возвращает (fallback_ = fallback, *this)
```

<a id="sym-1634086"></a>

## boost::cnv::reference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 167 · function

```
TypeOut boost::cnv::reference::operator ()(TypeIn const & value_in) const
```

AST · строки 167–171

```
169 Объявляет — auto result = convert<TypeOut>(value_in, converter_);
170 Возвращает result ? result.get() : fallback_.value()
```

<a id="sym-1634087"></a>

## boost::cnv::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 197 · function

```
reference<Converter,TypeOut,TypeIn> boost::cnv::apply(Converter const & cnv)
```

AST · строки 197–200

```
199 Возвращает cnv::reference<Converter, TypeOut, TypeIn>(cnv)
```

<a id="sym-1634088"></a>

## boost::cnv::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert.hpp, строка 203 · function

```
reference<Converter,TypeOut,void> boost::cnv::apply(Converter const & cnv)
```

AST · строки 203–206

```
205 Возвращает cnv::reference<Converter, TypeOut, void>(cnv)
```

<a id="sym-1634089"></a>

## boost::cnv::cnvbase::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 58 · function

```
void boost::cnv::cnvbase::operator ()(type_in const & in,boost::optional<type_out> & out) const
```

AST · строки 58–61

```
60 Операция — in >> out
```

<a id="sym-1634090"></a>

## boost::cnv::cnvbase::BOOST_CNV_TO_STRING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 64 · function

```
boost::cnv::cnvbase::BOOST_CNV_TO_STRING(int_type v,optional<string_type> & r) const
```

Передаёт управление to_str_ с аргументами v, r. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает to_str_(v, r)
```

<a id="sym-1634091"></a>

## boost::cnv::cnvbase::BOOST_CNV_TO_STRING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 65 · function

```
boost::cnv::cnvbase::BOOST_CNV_TO_STRING(uint_type v,optional<string_type> & r) const
```

Передаёт управление to_str_ с аргументами v, r. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает to_str_(v, r)
```

<a id="sym-1634092"></a>

## boost::cnv::cnvbase::BOOST_CNV_TO_STRING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 66 · function

```
boost::cnv::cnvbase::BOOST_CNV_TO_STRING(lint_type v,optional<string_type> & r) const
```

Передаёт управление to_str_ с аргументами v, r. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает to_str_(v, r)
```

<a id="sym-1634093"></a>

## boost::cnv::cnvbase::BOOST_CNV_TO_STRING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 67 · function

```
boost::cnv::cnvbase::BOOST_CNV_TO_STRING(llint_type v,optional<string_type> & r) const
```

Передаёт управление to_str_ с аргументами v, r. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает to_str_(v, r)
```

<a id="sym-1634094"></a>

## boost::cnv::cnvbase::BOOST_CNV_TO_STRING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 68 · function

```
boost::cnv::cnvbase::BOOST_CNV_TO_STRING(ulint_type v,optional<string_type> & r) const
```

Передаёт управление to_str_ с аргументами v, r. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает to_str_(v, r)
```

<a id="sym-1634095"></a>

## boost::cnv::cnvbase::BOOST_CNV_TO_STRING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 69 · function

```
boost::cnv::cnvbase::BOOST_CNV_TO_STRING(ullint_type v,optional<string_type> & r) const
```

Передаёт управление to_str_ с аргументами v, r. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает to_str_(v, r)
```

<a id="sym-1634096"></a>

## boost::cnv::cnvbase::BOOST_CNV_TO_STRING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 70 · function

```
boost::cnv::cnvbase::BOOST_CNV_TO_STRING(sint_type v,optional<string_type> & r) const
```

Передаёт управление to_str_ с аргументами v, r. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает to_str_(v, r)
```

<a id="sym-1634097"></a>

## boost::cnv::cnvbase::BOOST_CNV_TO_STRING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 71 · function

```
boost::cnv::cnvbase::BOOST_CNV_TO_STRING(usint_type v,optional<string_type> & r) const
```

Передаёт управление to_str_ с аргументами v, r. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает to_str_(v, r)
```

<a id="sym-1634098"></a>

## boost::cnv::cnvbase::BOOST_CNV_TO_STRING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 72 · function

```
boost::cnv::cnvbase::BOOST_CNV_TO_STRING(flt_type v,optional<string_type> & r) const
```

Передаёт управление to_str_ с аргументами v, r. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает to_str_(v, r)
```

<a id="sym-1634099"></a>

## boost::cnv::cnvbase::BOOST_CNV_TO_STRING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 73 · function

```
boost::cnv::cnvbase::BOOST_CNV_TO_STRING(dbl_type v,optional<string_type> & r) const
```

Передаёт управление to_str_ с аргументами v, r. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает to_str_(v, r)
```

<a id="sym-1634100"></a>

## boost::cnv::cnvbase::BOOST_CNV_TO_STRING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 74 · function

```
boost::cnv::cnvbase::BOOST_CNV_TO_STRING(ldbl_type v,optional<string_type> & r) const
```

Передаёт управление to_str_ с аргументами v, r. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает to_str_(v, r)
```

<a id="sym-1634101"></a>

## boost::cnv::cnvbase::BOOST_CNV_STRING_TO

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 76 · function

```
boost::cnv::cnvbase::BOOST_CNV_STRING_TO(string_type const & s,optional<int_type> & r) const
```

Передаёт управление str_to_ с аргументами s, r. Сам вызов записан как отдельная инструкция.

AST · строки 76–76

```
76 Вызывает str_to_(s, r)
```

<a id="sym-1634102"></a>

## boost::cnv::cnvbase::BOOST_CNV_STRING_TO

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 77 · function

```
boost::cnv::cnvbase::BOOST_CNV_STRING_TO(string_type const & s,optional<uint_type> & r) const
```

Передаёт управление str_to_ с аргументами s, r. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает str_to_(s, r)
```

<a id="sym-1634103"></a>

## boost::cnv::cnvbase::BOOST_CNV_STRING_TO

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 78 · function

```
boost::cnv::cnvbase::BOOST_CNV_STRING_TO(string_type const & s,optional<lint_type> & r) const
```

Передаёт управление str_to_ с аргументами s, r. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает str_to_(s, r)
```

<a id="sym-1634104"></a>

## boost::cnv::cnvbase::BOOST_CNV_STRING_TO

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 79 · function

```
boost::cnv::cnvbase::BOOST_CNV_STRING_TO(string_type const & s,optional<llint_type> & r) const
```

Передаёт управление str_to_ с аргументами s, r. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает str_to_(s, r)
```

<a id="sym-1634105"></a>

## boost::cnv::cnvbase::BOOST_CNV_STRING_TO

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 80 · function

```
boost::cnv::cnvbase::BOOST_CNV_STRING_TO(string_type const & s,optional<ulint_type> & r) const
```

Передаёт управление str_to_ с аргументами s, r. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает str_to_(s, r)
```

<a id="sym-1634106"></a>

## boost::cnv::cnvbase::BOOST_CNV_STRING_TO

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 81 · function

```
boost::cnv::cnvbase::BOOST_CNV_STRING_TO(string_type const & s,optional<ullint_type> & r) const
```

Передаёт управление str_to_ с аргументами s, r. Сам вызов записан как отдельная инструкция.

AST · строки 81–81

```
81 Вызывает str_to_(s, r)
```

<a id="sym-1634107"></a>

## boost::cnv::cnvbase::BOOST_CNV_STRING_TO

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 82 · function

```
boost::cnv::cnvbase::BOOST_CNV_STRING_TO(string_type const & s,optional<sint_type> & r) const
```

Передаёт управление str_to_ с аргументами s, r. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает str_to_(s, r)
```

<a id="sym-1634108"></a>

## boost::cnv::cnvbase::BOOST_CNV_STRING_TO

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 83 · function

```
boost::cnv::cnvbase::BOOST_CNV_STRING_TO(string_type const & s,optional<usint_type> & r) const
```

Передаёт управление str_to_ с аргументами s, r. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает str_to_(s, r)
```

<a id="sym-1634109"></a>

## boost::cnv::cnvbase::BOOST_CNV_STRING_TO

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 84 · function

```
boost::cnv::cnvbase::BOOST_CNV_STRING_TO(string_type const & s,optional<flt_type> & r) const
```

Передаёт управление str_to_ с аргументами s, r. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает str_to_(s, r)
```

<a id="sym-1634110"></a>

## boost::cnv::cnvbase::BOOST_CNV_STRING_TO

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 85 · function

```
boost::cnv::cnvbase::BOOST_CNV_STRING_TO(string_type const & s,optional<dbl_type> & r) const
```

Передаёт управление str_to_ с аргументами s, r. Сам вызов записан как отдельная инструкция.

AST · строки 85–85

```
85 Вызывает str_to_(s, r)
```

<a id="sym-1634111"></a>

## boost::cnv::cnvbase::BOOST_CNV_STRING_TO

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 86 · function

```
boost::cnv::cnvbase::BOOST_CNV_STRING_TO(string_type const & s,optional<ldbl_type> & r) const
```

Передаёт управление str_to_ с аргументами s, r. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает str_to_(s, r)
```

<a id="sym-1634112"></a>

## boost::cnv::cnvbase::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 90 · function

```
std::enable_if<boost::parameter::is_argument_pack<argument_pack>::value,derived_type &>::type boost::cnv::cnvbase::operator ()(argument_pack const & arg)
```

AST · строки 90–103

```
92 Вызывает BOOST_CNV_PARAM_TRY(base)
93 Вызывает BOOST_CNV_PARAM_TRY(adjust)
94 Вызывает BOOST_CNV_PARAM_TRY(precision)
95 Вызывает BOOST_CNV_PARAM_TRY(uppercase)
96 Вызывает BOOST_CNV_PARAM_TRY(skipws)
97 Вызывает BOOST_CNV_PARAM_TRY(width)
98 Вызывает BOOST_CNV_PARAM_TRY(fill)
99 Вызывает BOOST_CNV_PARAM_TRY(notation)
102 Возвращает this->dncast()
```

<a id="sym-1634113"></a>

## boost::cnv::cnvbase::cnvbase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 107 · prototype

```
boost::cnv::cnvbase::cnvbase()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1634114"></a>

## boost::cnv::cnvbase::str_to_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 111 · function

```
void boost::cnv::cnvbase::str_to_(string_type const & str,optional<out_type> & result_out) const
```

AST · строки 111–122

```
113 Объявляет — cnv::range<string_type const> range (str);
115 Если (skipws_)
116   Цикл — for (; !range.empty() && cnv::is_space(*range.begin()); ++range)
116     Операция — ;
118 Если (range.empty())
118   Завершает вызов без значения
119 Если (cnv::is_space(*range.begin()))
119   Завершает вызов без значения
121 Вызывает dncast().str_to(range, result_out)
```

<a id="sym-1634115"></a>

## boost::cnv::cnvbase::to_str_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 125 · function

```
void boost::cnv::cnvbase::to_str_(in_type value_in,optional<string_type> & result_out) const
```

AST · строки 125–162

```
127 Операция — using char_type = typename cnv::range<string_type>::value_type;
128 Операция — using range_type = cnv::range<char_type*>;
129 Операция — using buf_type = char_type[bufsize_];
131 Объявляет — buf_type buf;
132 Объявляет — range_type range = dncast().to_str(value_in, buf);
133 Объявляет — char_type* beg = range.begin();
134 Объявляет — char_type* end = range.end();
135 Объявляет — int str_size = end - beg;
137 Если (str_size <= 0)
138   Завершает вызов без значения
140 Если (uppercase_)
141   Цикл — for (char_type* p = beg; p < end; ++p)
141     Записывает в *p значение cnv::to_upper(*p)
143 Если (width_)
145   Объявляет — int num_fill = (std::max)(0, int(width_ - (end - beg)));
146   Объявляет — int num_left = adjust_ == cnv::adjust::left ? 0 : adjust_ == cnv::adjust::right ? num_fill : (num_fill / 2);
149   Объявляет — int num_right = num_fill - num_left;
150   Объявляет — bool move = (beg < buf + num_left) // No room for left fillers || (buf + bufsize_ < end + num_right);
152   Если (move)
154     Вызывает std::memmove(buf + num_left, beg, str_size * sizeof(char_type))
155     Записывает в beg значение buf + num_left
156     Записывает в end значение beg + str_size
158   Цикл — for (int k = 0; k < num_left; *(--beg) = fill_, ++k)
158     Операция — ;
159   Цикл — for (int k = 0; k < num_right; *(end++) = fill_, ++k)
159     Операция — ;
161 Записывает в result_out значение string_type(beg, end)
```

<a id="sym-1634116"></a>

## boost::cnv::cnvbase::dncast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 164 · function

```
derived_type const & boost::cnv::cnvbase::dncast() const
```

Границы Ctags · строки 164–164

```
164 Возвращает *static_cast<derived_type const*>(this)
```

<a id="sym-1634117"></a>

## boost::cnv::cnvbase::dncast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 165 · function

```
derived_type & boost::cnv::cnvbase::dncast()
```

Границы Ctags · строки 165–165

```
165 Возвращает *static_cast<derived_type*>(this)
```

<a id="sym-1634118"></a>

## boost::cnv::cnvbase::set_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 168 · function

```
void boost::cnv::cnvbase::set_(argument_pack const &,keyword_tag,mpl::false_)
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1634119"></a>

## boost::cnv::cnvbase::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 171 · function

```
boost::cnv::cnvbase::BOOST_CNV_PARAM_SET(base)
```

AST · строки 171–171

```
171 Записывает в base_ значение arg[cnv::parameter:: base]
```

<a id="sym-1634120"></a>

## boost::cnv::cnvbase::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 172 · function

```
boost::cnv::cnvbase::BOOST_CNV_PARAM_SET(adjust)
```

AST · строки 172–172

```
172 Записывает в adjust_ значение arg[cnv::parameter:: adjust]
```

<a id="sym-1634121"></a>

## boost::cnv::cnvbase::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 173 · function

```
boost::cnv::cnvbase::BOOST_CNV_PARAM_SET(precision)
```

AST · строки 173–173

```
173 Записывает в precision_ значение arg[cnv::parameter::precision]
```

<a id="sym-1634122"></a>

## boost::cnv::cnvbase::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 174 · function

```
boost::cnv::cnvbase::BOOST_CNV_PARAM_SET(uppercase)
```

AST · строки 174–174

```
174 Записывает в uppercase_ значение arg[cnv::parameter::uppercase]
```

<a id="sym-1634123"></a>

## boost::cnv::cnvbase::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 175 · function

```
boost::cnv::cnvbase::BOOST_CNV_PARAM_SET(skipws)
```

AST · строки 175–175

```
175 Записывает в skipws_ значение arg[cnv::parameter:: skipws]
```

<a id="sym-1634124"></a>

## boost::cnv::cnvbase::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 176 · function

```
boost::cnv::cnvbase::BOOST_CNV_PARAM_SET(width)
```

AST · строки 176–176

```
176 Записывает в width_ значение arg[cnv::parameter:: width]
```

<a id="sym-1634125"></a>

## boost::cnv::cnvbase::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 177 · function

```
boost::cnv::cnvbase::BOOST_CNV_PARAM_SET(fill)
```

AST · строки 177–177

```
177 Записывает в fill_ значение arg[cnv::parameter:: fill]
```

<a id="sym-1634126"></a>

## boost::cnv::cnvbase::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/base.hpp, строка 178 · function

```
boost::cnv::cnvbase::BOOST_CNV_PARAM_SET(notation)
```

AST · строки 178–178

```
178 Записывает в notation_ значение arg[cnv::parameter:: notation]
```

<a id="sym-1634127"></a>

## boost::cnv::charconv::to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/charconv.hpp, строка 36 · function

```
cnv::range<char * > boost::cnv::charconv::to_str(in_type value_in,char * buf) const
```

AST · строки 36–46

```
38 Объявляет — auto [ptr, err] = [&] { if constexpr (std::is_integral_v<in_type>) return std::to_chars(buf, buf + bufsize_, value_in, int(base_)); else return std::to_chars(buf, buf + bufsize_, value_in, chars_format(), precision_); }();
45 Возвращает cnv::range<char*>(buf, err == std::errc{} ? ptr : buf)
```

<a id="sym-1634128"></a>

## boost::cnv::charconv::to_str::__anon49dc7ae40102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/charconv.hpp, строка 39 · function

```
boost::cnv::charconv::to_str::__anon49dc7ae40102
```

Лямбда AST · строки 39–44

```
38 Захват лямбды — [&]
40 Если (std::is_integral_v<in_type>)
41   Возвращает std::to_chars(buf, buf + bufsize_, value_in, int(base_))
42 Иначе
43   Возвращает std::to_chars(buf, buf + bufsize_, value_in, chars_format(), precision_)
```

<a id="sym-1634129"></a>

## boost::cnv::charconv::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/charconv.hpp, строка 49 · function

```
void boost::cnv::charconv::str_to(cnv::range<string_type> range,optional<out_type> & result_out) const
```

AST · строки 49–64

```
51 Объявляет — out_type result = boost::make_default<out_type>();
52 Объявляет — auto [ptr, err] = [&] { char_cptr beg = &*range.begin(); char_cptr end = beg + range.size(); if constexpr (std::is_integral_v<out_type>) return std::from_chars(beg, end, result, int(base_)); else return std::from_chars(beg, end, result, chars_format()); }();
62 Если (err == std::errc{})
63   Записывает в result_out значение result
```

<a id="sym-1634130"></a>

## boost::cnv::charconv::str_to::__anon49dc7ae40202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/charconv.hpp, строка 53 · function

```
boost::cnv::charconv::str_to::__anon49dc7ae40202
```

Лямбда AST · строки 53–61

```
52 Захват лямбды — [&]
54 Объявляет — char_cptr beg = &*range.begin();
55 Объявляет — char_cptr end = beg + range.size();
57 Если (std::is_integral_v<out_type>)
58   Возвращает std::from_chars(beg, end, result, int(base_))
59 Иначе
60   Возвращает std::from_chars(beg, end, result, chars_format())
```

<a id="sym-1634131"></a>

## boost::cnv::charconv::chars_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/charconv.hpp, строка 65 · function

```
std::chars_format boost::cnv::charconv::chars_format() const
```

AST · строки 65–74

```
67 Объявляет — static constexpr std::chars_format format[] = { std::chars_format::fixed, std::chars_format::scientific, std::chars_format::hex };
73 Возвращает format[int(notation_)]
```

<a id="sym-1634132"></a>

## boost::cnv::is_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/char.hpp, строка 27 · prototype

```
bool boost::cnv::is_space(char_type)
```

[Разбор связанной реализации](symbols-1635.md#sym-1634134)

<a id="sym-1634133"></a>

## boost::cnv::to_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/char.hpp, строка 28 · prototype

```
char_type boost::cnv::to_upper(char_type)
```

[Разбор связанной реализации](symbols-1635.md#sym-1634137)

<a id="sym-1634134"></a>

## boost::cnv::is_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/char.hpp, строка 30 · function

```
bool boost::cnv::is_space(char_type c)
```

AST · строки 30–30

```
30 Возвращает bool(std::isspace(static_cast<uchar_type>(c)))
```

<a id="sym-1634135"></a>

## boost::cnv::is_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/char.hpp, строка 31 · function

```
bool boost::cnv::is_space(uchar_type c)
```

AST · строки 31–31

```
31 Возвращает bool(std::isspace(c))
```

<a id="sym-1634136"></a>

## boost::cnv::is_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/char.hpp, строка 32 · function

```
bool boost::cnv::is_space(wchar_type c)
```

AST · строки 32–32

```
32 Возвращает bool(std::iswspace(c))
```

<a id="sym-1634137"></a>

## boost::cnv::to_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/char.hpp, строка 33 · function

```
char_type boost::cnv::to_upper(char_type c)
```

AST · строки 33–33

```
33 Возвращает std::toupper(static_cast<uchar_type>(c))
```

<a id="sym-1634138"></a>

## boost::cnv::to_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/char.hpp, строка 34 · function

```
uchar_type boost::cnv::to_upper(uchar_type c)
```

Возвращает результат std::toupper с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает std::toupper(c)
```

<a id="sym-1634139"></a>

## boost::cnv::to_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/char.hpp, строка 35 · function

```
wchar_type boost::cnv::to_upper(wchar_type c)
```

Возвращает результат std::towupper с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает std::towupper(c)
```

<a id="sym-1634140"></a>

## boost::cnv::detail::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/is_callable.hpp, строка 21 · prototype

```
U const & boost::cnv::detail::operator ,(U const &,void_return_substitute)
```

Комментарий исходника

```
The overloaded comma operator only kicks in for U != void essentially short-circuiting
itself ineffective. Otherwise, when U=void, the standard op,() kicks in and returns
'void_return_substitute'.
```

<a id="sym-1634141"></a>

## boost::cnv::detail::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/is_callable.hpp, строка 22 · prototype

```
U & boost::cnv::detail::operator ,(U &,void_return_substitute)
```

Комментарий исходника

```
The overloaded comma operator only kicks in for U != void essentially short-circuiting
itself ineffective. Otherwise, when U=void, the standard op,() kicks in and returns
'void_return_substitute'.
```

<a id="sym-1634142"></a>

## boost::cnv::detail::redirect::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/is_callable.hpp, строка 30 · prototype

```
no_type boost::cnv::detail::redirect::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634143"></a>

## boost::cnv::detail::redirect::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/is_callable.hpp, строка 31 · prototype

```
yes_type boost::cnv::detail::redirect::test(return_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634144"></a>

## boost::cnv::detail::redirect::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/is_callable.hpp, строка 37 · prototype

```
yes_type boost::cnv::detail::redirect::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634145"></a>

## boost::cnv::detail::redirect::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/is_callable.hpp, строка 38 · prototype

```
no_type boost::cnv::detail::redirect::test(not_found)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634146"></a>

## boost::cnv::check_functor::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/is_fun.hpp, строка 20 · prototype

```
boost::cnv::check_functor::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1634147"></a>

## boost::cnv::is_fun::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/is_fun.hpp, строка 23 · prototype

```
boost::cnv::is_fun::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1634148"></a>

## boost::cnv::check_functor::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/is_fun.hpp, строка 28 · prototype

```
yes_type boost::cnv::check_functor::test(TypeOut const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634149"></a>

## boost::cnv::check_functor::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/is_fun.hpp, строка 29 · prototype

```
no_type boost::cnv::check_functor::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634150"></a>

## boost::cnv::is_fun::BOOST_DECLARE_HAS_MEMBER

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/is_fun.hpp, строка 37 · prototype

```
boost::cnv::is_fun::BOOST_DECLARE_HAS_MEMBER(has_funop,operator ())
```

[Одноимённые определения макроса](macros.md#macro-66)

<a id="sym-1634151"></a>

## boost::cnv::is_fun::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/is_fun.hpp, строка 39 · prototype

```
boost::cnv::is_fun::BOOST_STATIC_CONSTANT(bool,value=(check_functor<has_funop<Functor>::value,Functor,TypeOut>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1634152"></a>

## boost::cnv::is_fun::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/is_fun.hpp, строка 52 · prototype

```
boost::cnv::is_fun::BOOST_STATIC_CONSTANT(bool,value=(is_convertible<func_type,out_type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1634153"></a>

## boost::cnv::detail::is_range::BOOST_DECLARE_HAS_MEMBER

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 20 · prototype

```
boost::cnv::detail::is_range::BOOST_DECLARE_HAS_MEMBER(has_begin,begin)
```

[Одноимённые определения макроса](macros.md#macro-66)

<a id="sym-1634154"></a>

## boost::cnv::detail::is_range::BOOST_DECLARE_HAS_MEMBER

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 21 · prototype

```
boost::cnv::detail::is_range::BOOST_DECLARE_HAS_MEMBER(has_end,end)
```

[Одноимённые определения макроса](macros.md#macro-66)

<a id="sym-1634155"></a>

## boost::cnv::range_base::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 52 · function

```
iterator boost::cnv::range_base::begin()
```

AST · строки 52–52

```
52 Возвращает begin_
```

<a id="sym-1634156"></a>

## boost::cnv::range_base::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 53 · function

```
const_iterator boost::cnv::range_base::begin() const
```

AST · строки 53–53

```
53 Возвращает begin_
```

<a id="sym-1634157"></a>

## boost::cnv::range_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 54 · function

```
void boost::cnv::range_base::operator ++()
```

AST · строки 54–54

```
54 Операция — ++begin_
```

<a id="sym-1634158"></a>

## boost::cnv::range_base::range_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 59 · function

```
boost::cnv::range_base::range_base(iterator b,iterator e)
```

AST · строки 59–59

```
59 Инициализирует — : begin_(b), end_(e)
59 Пустое тело функции.
```

<a id="sym-1634159"></a>

## boost::cnv::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 74 · function

```
boost::cnv::range::range(T & r)
```

AST · строки 74–74

```
74 Инициализирует — : base_type(r.begin(), r.end())
74 Пустое тело функции.
```

<a id="sym-1634160"></a>

## boost::cnv::range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 76 · function

```
iterator boost::cnv::range::end()
```

AST · строки 76–76

```
76 Возвращает base_type::end_
```

<a id="sym-1634161"></a>

## boost::cnv::range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 77 · function

```
const_iterator boost::cnv::range::end() const
```

AST · строки 77–77

```
77 Возвращает base_type::end_
```

<a id="sym-1634162"></a>

## boost::cnv::range::sentry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 78 · function

```
sentry_type boost::cnv::range::sentry() const
```

AST · строки 78–78

```
78 Возвращает base_type::end_
```

<a id="sym-1634163"></a>

## boost::cnv::range::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 79 · function

```
std::size_t boost::cnv::range::size() const
```

AST · строки 79–79

```
79 Возвращает base_type::end_ - base_type::begin_
```

<a id="sym-1634164"></a>

## boost::cnv::range::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 80 · function

```
bool boost::cnv::range::empty() const
```

Результат определяет оператор == для левого операнда base_type::begin_ и правого операнда base_type::end_.

AST · строки 80–80

```
80 Возвращает base_type::begin_ == base_type::end_
```

<a id="sym-1634165"></a>

## boost::cnv::range::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 94 · function

```
bool boost::cnv::range::operator !=(iterator it,sentry_type)
```

AST · строки 94–94

```
94 Возвращает !!*it
```

<a id="sym-1634166"></a>

## boost::cnv::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 97 · function

```
boost::cnv::range::range(iterator b,iterator e=0)
```

AST · строки 97–97

```
97 Инициализирует — : base_type(b, e)
97 Пустое тело функции.
```

<a id="sym-1634167"></a>

## boost::cnv::range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 99 · function

```
iterator boost::cnv::range::end()
```

AST · строки 99–99

```
99 Возвращает base_type::end_ ? base_type::end_ : (base_type::end_ = base_type::begin_ + size())
```

<a id="sym-1634168"></a>

## boost::cnv::range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 100 · function

```
const_iterator boost::cnv::range::end() const
```

AST · строки 100–100

```
100 Возвращает base_type::end_ ? base_type::end_ : (base_type::end_ = base_type::begin_ + size())
```

<a id="sym-1634169"></a>

## boost::cnv::range::sentry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 101 · function

```
sentry_type boost::cnv::range::sentry() const
```

Возвращает результат sentry_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает sentry_type()
```

<a id="sym-1634170"></a>

## boost::cnv::range::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 102 · function

```
std::size_t boost::cnv::range::size() const
```

AST · строки 102–102

```
102 Возвращает std::char_traits<value_type>::length(base_type::begin_)
```

<a id="sym-1634171"></a>

## boost::cnv::range::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 103 · function

```
bool boost::cnv::range::empty() const
```

AST · строки 103–103

```
103 Возвращает !*base_type::begin_
```

<a id="sym-1634172"></a>

## boost::cnv::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 108 · function

```
boost::cnv::range::range(T * b,T * e=0)
```

AST · строки 108–108

```
108 Инициализирует — : range<T*>(b, e)
108 Пустое тело функции.
```

<a id="sym-1634173"></a>

## boost::cnv::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/detail/range.hpp, строка 113 · function

```
boost::cnv::range::range(T * b,T * e=0)
```

AST · строки 113–113

```
113 Инициализирует — : range<T*>(b, e)
113 Пустое тело функции.
```

<a id="sym-1634174"></a>

## boost::cnv::lexical_cast::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/lexical_cast.hpp, строка 25 · function

```
void boost::cnv::lexical_cast::operator ()(TypeIn const & value_in,boost::optional<TypeOut> & result_out) const
```

AST · строки 25–34

```
27 Защищённый блок — try
29   Записывает в result_out значение boost::lexical_cast<TypeOut>(value_in)
31   Обработчик исключения — catch (boost::bad_lexical_cast const&)
```

<a id="sym-1634175"></a>

## boost::cnv::printf::to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/printf.hpp, строка 26 · function

```
cnv::range<char * > boost::cnv::printf::to_str(in_type value_in,char * buf) const
```

AST · строки 26–33

```
28 Объявляет — char_cptr fmt = printf_format(pos<in_type>());
29 Объявляет — int num_chars = snprintf(buf, bufsize_, fmt, precision_, value_in);
30 Объявляет — bool success = num_chars < bufsize_;
32 Возвращает cnv::range<char*>(buf, success ? (buf + num_chars) : buf)
```

<a id="sym-1634176"></a>

## boost::cnv::printf::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/printf.hpp, строка 36 · function

```
void boost::cnv::printf::str_to(cnv::range<string_type> range,optional<out_type> & result_out) const
```

AST · строки 36–44

```
38 Объявляет — out_type result = boost::make_default<out_type>();
39 Объявляет — char_cptr fmt = sscanf_format(pos<out_type>());
40 Объявляет — int num_read = sscanf(&*range.begin(), fmt, &result);
42 Если (num_read == 1)
43   Записывает в result_out значение result
```

<a id="sym-1634177"></a>

## boost::cnv::printf::pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/printf.hpp, строка 48 · function

```
int boost::cnv::printf::pos() const
```

AST · строки 48–59

```
52 Операция — using types = boost::mpl::vector< double, float, int, unsigned int, short int, unsigned short int, long int, unsigned long int>;
55 Операция — using found = typename boost::mpl::find<types, Type>::type;
56 Операция — using pos = typename found::pos;
58 Возвращает pos::value
```

<a id="sym-1634178"></a>

## boost::cnv::printf::printf_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/printf.hpp, строка 60 · function

```
char_cptr boost::cnv::printf::printf_format(int type_pos) const
```

AST с фрагментами · строки 60–84

```
62 Объявляет — char_cptr BOOST_CONSTEXPR_OR_CONST d_fmt[3][8] = { { "%.*f", "%.*f", "%.*d", "%.*u", "%.*hd", "%.*hu", "%.*ld", "%.*lu" }, //C1. fxd { "%.*e", "%.*e", "%.*d", "%.*u", "%.*hd", "%.*hu", "%.*ld", "%.*lu" }, //C1. sci { "%.*a", "%.*a", "%.*d", "%.*u", "%.*hd", "%.*hu", "%.*ld", "%.*lu" } //C1. hex };
68 Объявляет — char_cptr BOOST_CONSTEXPR_OR_CONST x_fmt[3][8] = { { "%.*f", "%.*f", "%.*x", "%.*x", "%.*hx", "%.*hx", "%.*lx", "%.*lx" }, //C1. fxd { "%.*e", "%.*e", "%.*x", "%.*x", "%.*hx", "%.*hx", "%.*lx", "%.*lx" }, //C1. sci { "%.*a", "%.*a", "%.*x", "%.*x", "%.*hx", "%.*hx", "%.*lx", "%.*lx" } //C1. hex };
74 Объявляет — char_cptr BOOST_CONSTEXPR_OR_CONST o_fmt[3][8] = { { "%.*f", "%.*f", "%.*o", "%.*o", "%.*ho", "%.*ho", "%.*lo", "%.*lo" }, //C1. fxd { "%.*e", "%.*e", "%.*o", "%.*o", "%.*ho", "%.*ho", "%.*lo", "%.*lo" }, //C1. sci { "%.*a", "%.*a", "%.*o", "%.*o", "%.*ho", "%.*ho", "%.*lo", "%.*lo" } //C1. hex };
80 Возвращает base_ == base::dec ? d_fmt[int(notation_)][type_pos] : base_ == base::hex ? x_fmt[int(notation_)][type_pos] : base_ == base::oct ? o_fmt[int(notation_)][type_pos] : (BOOST_ASSERT(0), nullptr)
```

<a id="sym-1634179"></a>

## boost::cnv::printf::sscanf_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/printf.hpp, строка 85 · function

```
char_cptr boost::cnv::printf::sscanf_format(int type_pos) const
```

AST с фрагментами · строки 85–109

```
87 Объявляет — char_cptr BOOST_CONSTEXPR_OR_CONST d_fmt[3][8] = { { "%lf", "%f", "%d", "%u", "%hd", "%hu", "%ld", "%lu" }, //C1. fxd { "%le", "%e", "%d", "%u", "%hd", "%hu", "%ld", "%lu" }, //C1. sci { "%la", "%a", "%d", "%u", "%hd", "%hu", "%ld", "%lu" } //C1. hex };
93 Объявляет — char_cptr BOOST_CONSTEXPR_OR_CONST x_fmt[3][8] = { { "%lf", "%f", "%x", "%x", "%hx", "%hx", "%lx", "%lx" }, //C1. fxd { "%le", "%e", "%x", "%x", "%hx", "%hx", "%lx", "%lx" }, //C1. sci { "%la", "%a", "%x", "%x", "%hx", "%hx", "%lx", "%lx" } //C1. hex };
99 Объявляет — char_cptr BOOST_CONSTEXPR_OR_CONST o_fmt[3][8] = { { "%lf", "%f", "%o", "%o", "%ho", "%ho", "%lo", "%lo" }, //C1. fxd { "%le", "%e", "%o", "%o", "%ho", "%ho", "%lo", "%lo" }, //C1. sci { "%la", "%a", "%o", "%o", "%ho", "%ho", "%lo", "%lo" } //C1. hex };
105 Возвращает base_ == base::dec ? d_fmt[int(notation_)][type_pos] : base_ == base::hex ? x_fmt[int(notation_)][type_pos] : base_ == base::oct ? o_fmt[int(notation_)][type_pos] : (BOOST_ASSERT(0), nullptr)
```

<a id="sym-1634180"></a>

## boost::cnv::spirit::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/spirit.hpp, строка 24 · function

```
void boost::cnv::spirit::str_to(cnv::range<string_type> range,optional<out_type> & result_out) const
```

AST · строки 24–35

```
26 Операция — using parser = typename boost::spirit::traits::create_parser<out_type>::type;
28 Объявляет — auto beg = range.begin();
29 Объявляет — auto end = range.end();
30 Объявляет — auto result = out_type();
32 Если (boost::spirit::qi::parse(beg, end, parser(), result))
33   Если (beg == end)
34     Записывает в result_out значение result
```

<a id="sym-1634181"></a>

## boost::cnv::spirit::to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/spirit.hpp, строка 38 · function

```
cnv::range<char_type * > boost::cnv::spirit::to_str(in_type value_in,char_type * beg) const
```

AST · строки 38–46

```
40 Операция — using generator = typename boost::spirit::traits::create_generator<in_type>::type;
42 Объявляет — auto end = beg;
43 Объявляет — bool good = boost::spirit::karma::generate(end, generator(), value_in);
45 Возвращает cnv::range<char_type*>(beg, good ? end : beg)
```

<a id="sym-1634182"></a>

## boost::cnv::basic_stream::ibuffer_type::ibuffer_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 68 · function

```
boost::cnv::basic_stream::ibuffer_type::ibuffer_type(char_type const * beg,std::size_t sz)
```

AST · строки 68–73

```
70 Объявляет — char_type* b = const_cast<char_type*>(beg);
72 Вызывает buffer_type::setg(b, b, b + sz)
```

<a id="sym-1634183"></a>

## boost::cnv::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 82 · function

```
boost::cnv::basic_stream::basic_stream()
```

AST · строки 82–82

```
82 Инициализирует — : stream_(std::ios_base::in | std::ios_base::out)
82 Пустое тело функции.
```

<a id="sym-1634184"></a>

## boost::cnv::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 83 · function

```
boost::cnv::basic_stream::basic_stream(this_type && other)
```

AST · строки 83–83

```
83 Инициализирует — : stream_(std::move(other.stream_))
83 Пустое тело функции.
```

<a id="sym-1634185"></a>

## boost::cnv::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 85 · prototype

```
boost::cnv::basic_stream::basic_stream(this_type const &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1634186"></a>

## boost::cnv::basic_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 86 · prototype

```
this_type & boost::cnv::basic_stream::operator =(this_type const &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1634187"></a>

## boost::cnv::basic_stream::BOOST_CNV_STRING_ENABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 88 · function

```
boost::cnv::basic_stream::BOOST_CNV_STRING_ENABLE(type const & v,optional<string_type> & s) const
```

Передаёт управление to_str с аргументами v, s. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает to_str(v, s)
```

<a id="sym-1634188"></a>

## boost::cnv::basic_stream::BOOST_CNV_STRING_ENABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 89 · function

```
boost::cnv::basic_stream::BOOST_CNV_STRING_ENABLE(string_type const & s,optional<type> & r) const
```

AST · строки 89–89

```
89 Вызывает str_to(cnv::range<string_type const>(s), r)
```

<a id="sym-1634189"></a>

## boost::cnv::basic_stream::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 92 · function

```
void boost::cnv::basic_stream::operator ()(char_type const * s,optional<type> & r) const
```

AST · строки 92–92

```
92 Вызывает str_to(cnv::range< char_type const*>(s), r)
```

<a id="sym-1634190"></a>

## boost::cnv::basic_stream::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 93 · function

```
void boost::cnv::basic_stream::operator ()(stdstr_type const & s,optional<type> & r) const
```

AST · строки 93–93

```
93 Вызывает str_to(cnv::range<stdstr_type const>(s), r)
```

<a id="sym-1634191"></a>

## boost::cnv::basic_stream::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 98 · function

```
boost::disable_if<boost::parameter::is_argument_pack<manipulator>,this_type &>::type boost::cnv::basic_stream::operator ()(manipulator m)
```

AST · строки 98–98

```
98 Возвращает (this->stream_ << m, *this)
```

<a id="sym-1634192"></a>

## boost::cnv::basic_stream::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 100 · function

```
this_type & boost::cnv::basic_stream::operator () (manipulator_type m)
```

Границы Ctags · строки 100–100

```
100 Возвращает (m(stream_), *this)
```

<a id="sym-1634193"></a>

## boost::cnv::basic_stream::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 101 · function

```
this_type & boost::cnv::basic_stream::operator () (std::locale const & l)
```

Границы Ctags · строки 101–101

```
101 Возвращает (stream_.imbue(l), *this)
```

<a id="sym-1634194"></a>

## boost::cnv::basic_stream::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 105 · function

```
std::enable_if<boost::parameter::is_argument_pack<argument_pack>::value,this_type &>::type boost::cnv::basic_stream::operator ()(argument_pack const & arg)
```

AST · строки 105–117

```
107 Вызывает BOOST_CNV_PARAM_TRY(precision)
108 Вызывает BOOST_CNV_PARAM_TRY(width)
109 Вызывает BOOST_CNV_PARAM_TRY(fill)
110 Вызывает BOOST_CNV_PARAM_TRY(uppercase)
111 Вызывает BOOST_CNV_PARAM_TRY(skipws)
112 Вызывает BOOST_CNV_PARAM_TRY(adjust)
113 Вызывает BOOST_CNV_PARAM_TRY(base)
114 Вызывает BOOST_CNV_PARAM_TRY(notation)
116 Возвращает *this
```

<a id="sym-1634195"></a>

## boost::cnv::basic_stream::set_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 122 · function

```
void boost::cnv::basic_stream::set_(argument_pack const &,keyword_tag,mpl::false_)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1634196"></a>

## boost::cnv::basic_stream::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 124 · function

```
boost::cnv::basic_stream::BOOST_CNV_PARAM_SET(locale)
```

Передаёт управление stream_.imbue с аргументами arg[cnv::parameter::locale]. Сам вызов записан как отдельная инструкция.

AST · строки 124–124

```
124 Вызывает stream_.imbue(arg[cnv::parameter::locale])
```

<a id="sym-1634197"></a>

## boost::cnv::basic_stream::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 125 · function

```
boost::cnv::basic_stream::BOOST_CNV_PARAM_SET(precision)
```

Передаёт управление stream_.precision с аргументами arg[cnv::parameter::precision]. Сам вызов записан как отдельная инструкция.

AST · строки 125–125

```
125 Вызывает stream_.precision(arg[cnv::parameter::precision])
```

<a id="sym-1634198"></a>

## boost::cnv::basic_stream::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 126 · function

```
boost::cnv::basic_stream::BOOST_CNV_PARAM_SET(width)
```

Передаёт управление stream_.width с аргументами arg[cnv::parameter::width]. Сам вызов записан как отдельная инструкция.

AST · строки 126–126

```
126 Вызывает stream_.width(arg[cnv::parameter::width])
```

<a id="sym-1634199"></a>

## boost::cnv::basic_stream::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 127 · function

```
boost::cnv::basic_stream::BOOST_CNV_PARAM_SET(fill)
```

Передаёт управление stream_.fill с аргументами arg[cnv::parameter::fill]. Сам вызов записан как отдельная инструкция.

AST · строки 127–127

```
127 Вызывает stream_.fill(arg[cnv::parameter::fill])
```

<a id="sym-1634200"></a>

## boost::cnv::basic_stream::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 128 · function

```
boost::cnv::basic_stream::BOOST_CNV_PARAM_SET(uppercase)
```

AST · строки 128–132

```
130 Объявляет — bool uppercase = arg[cnv::parameter::uppercase];
131 Операция — uppercase ? (void) stream_.setf(std::ios::uppercase) : stream_.unsetf(std::ios::uppercase)
```

<a id="sym-1634201"></a>

## boost::cnv::basic_stream::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 133 · function

```
boost::cnv::basic_stream::BOOST_CNV_PARAM_SET(skipws)
```

AST · строки 133–137

```
135 Объявляет — bool skipws = arg[cnv::parameter::skipws];
136 Операция — skipws ? (void) stream_.setf(std::ios::skipws) : stream_.unsetf(std::ios::skipws)
```

<a id="sym-1634202"></a>

## boost::cnv::basic_stream::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 138 · function

```
boost::cnv::basic_stream::BOOST_CNV_PARAM_SET(adjust)
```

AST · строки 138–145

```
140 Объявляет — cnv::adjust adjust = arg[cnv::parameter::adjust];
142 Если (adjust == cnv::adjust:: left)
142   Вызывает stream_.setf(std::ios::adjustfield, std::ios:: left)
143 Иначе
143   Если (adjust == cnv::adjust::right)
143     Вызывает stream_.setf(std::ios::adjustfield, std::ios::right)
144   Иначе
144     Вызывает BOOST_ASSERT(!"Not implemented")
```

<a id="sym-1634203"></a>

## boost::cnv::basic_stream::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 146 · function

```
boost::cnv::basic_stream::BOOST_CNV_PARAM_SET(base)
```

AST · строки 146–154

```
148 Объявляет — cnv::base base = arg[cnv::parameter::base];
150 Если (base == cnv::base::dec)
150   Вызывает std::dec(stream_)
151 Иначе
151   Если (base == cnv::base::hex)
151     Вызывает std::hex(stream_)
152   Иначе
152     Если (base == cnv::base::oct)
152       Вызывает std::oct(stream_)
153     Иначе
153       Вызывает BOOST_ASSERT(!"Not implemented")
```

<a id="sym-1634204"></a>

## boost::cnv::basic_stream::BOOST_CNV_PARAM_SET

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 155 · function

```
boost::cnv::basic_stream::BOOST_CNV_PARAM_SET(notation)
```

AST · строки 155–163

```
157 Объявляет — cnv::notation notation = arg[cnv::parameter::notation];
159 Если (notation == cnv::notation:: fixed)
159   Вызывает std::fixed(stream_)
160 Иначе
160   Если (notation == cnv::notation::scientific)
160     Вызывает std::scientific(stream_)
161   Иначе
161     Если (notation == cnv::notation:: hex)
161       Вызывает std::hexfloat(stream_)
162     Иначе
162       Вызывает BOOST_ASSERT(!"Not implemented")
```

<a id="sym-1634205"></a>

## boost::cnv::basic_stream::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 165 · prototype

```
void boost::cnv::basic_stream::str_to(cnv::range<string_type>,optional<out_type> &) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 89](symbols-1635.md#sym-1634188) · [строка 92](symbols-1635.md#sym-1634189) · [строка 93](symbols-1635.md#sym-1634190)

<a id="sym-1634206"></a>

## boost::cnv::basic_stream::to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 166 · prototype

```
void boost::cnv::basic_stream::to_str(in_type const &,optional<string_type> &) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 88](symbols-1635.md#sym-1634187)

<a id="sym-1634207"></a>

## boost::cnv::basic_stream::to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 175 · function

```
void boost::cnv::basic_stream::to_str(in_type const & value_in,boost::optional<string_type> & string_out) const
```

Границы Ctags · строки 175–191

```
179 Вызывает stream_.clear()
180 Вызывает stream_.str(stdstr_type())
182 Если (!(stream_ << value_in).fail())
184   Объявляет — buffer_type* buf = stream_.rdbuf();
185   Объявляет — obuffer_type* obuf = reinterpret_cast<obuffer_type*>(buf);
186   Объявляет — char_type const* beg = obuf->pbase();
187   Объявляет — char_type const* end = obuf->pptr();
189   Записывает в string_out значение string_type(beg, end)
```

<a id="sym-1634208"></a>

## boost::cnv::basic_stream::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/stream.hpp, строка 197 · function

```
void boost::cnv::basic_stream::str_to(boost::cnv::range<string_type> string_in,boost::optional<out_type> & result_out) const
```

Границы Ctags · строки 197–218

```
201 Если (string_in.empty ())
201   Завершает вызов без значения
203 Объявляет — istream_type& istream = stream_;
204 Объявляет — buffer_type* oldbuf = istream.rdbuf();
205 Объявляет — char_type const* beg = &*string_in.begin();
206 Объявляет — std::size_t sz = string_in.end() - string_in.begin();
207 Объявляет — ibuffer_type newbuf (beg, sz);
209 Вызывает istream.rdbuf(&newbuf)
210 Вызывает istream.clear()
212 Операция — istream >> *(result_out = boost::make_default<out_type>())
214 Если (istream.fail() || newbuf.gptr() != newbuf.egptr()/*C03*/)
215   Записывает в result_out значение boost::none
217 Вызывает istream.rdbuf(oldbuf)
```

<a id="sym-1634209"></a>

## boost::cnv::strtol::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 30 · function

```
void boost::cnv::strtol::str_to(cnv::range<string_type> v,optional<int_type> & r) const
```

AST · строки 30–30

```
30 Вызывает str_to_i (v, r)
```

<a id="sym-1634210"></a>

## boost::cnv::strtol::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 31 · function

```
void boost::cnv::strtol::str_to(cnv::range<string_type> v,optional<sint_type> & r) const
```

AST · строки 31–31

```
31 Вызывает str_to_i (v, r)
```

<a id="sym-1634211"></a>

## boost::cnv::strtol::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 32 · function

```
void boost::cnv::strtol::str_to(cnv::range<string_type> v,optional<lint_type> & r) const
```

AST · строки 32–32

```
32 Вызывает str_to_i (v, r)
```

<a id="sym-1634212"></a>

## boost::cnv::strtol::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 33 · function

```
void boost::cnv::strtol::str_to(cnv::range<string_type> v,optional<llint_type> & r) const
```

AST · строки 33–33

```
33 Вызывает str_to_i (v, r)
```

<a id="sym-1634213"></a>

## boost::cnv::strtol::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 34 · function

```
void boost::cnv::strtol::str_to(cnv::range<string_type> v,optional<uint_type> & r) const
```

AST · строки 34–34

```
34 Вызывает str_to_i (v, r)
```

<a id="sym-1634214"></a>

## boost::cnv::strtol::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 35 · function

```
void boost::cnv::strtol::str_to(cnv::range<string_type> v,optional<usint_type> & r) const
```

AST · строки 35–35

```
35 Вызывает str_to_i (v, r)
```

<a id="sym-1634215"></a>

## boost::cnv::strtol::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 36 · function

```
void boost::cnv::strtol::str_to(cnv::range<string_type> v,optional<ulint_type> & r) const
```

AST · строки 36–36

```
36 Вызывает str_to_i (v, r)
```

<a id="sym-1634216"></a>

## boost::cnv::strtol::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 37 · function

```
void boost::cnv::strtol::str_to(cnv::range<string_type> v,optional<ullint_type> & r) const
```

AST · строки 37–37

```
37 Вызывает str_to_i (v, r)
```

<a id="sym-1634217"></a>

## boost::cnv::strtol::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 38 · function

```
void boost::cnv::strtol::str_to(cnv::range<string_type> v,optional<flt_type> & r) const
```

AST · строки 38–38

```
38 Вызывает str_to_d (v, r)
```

<a id="sym-1634218"></a>

## boost::cnv::strtol::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 39 · function

```
void boost::cnv::strtol::str_to(cnv::range<string_type> v,optional<dbl_type> & r) const
```

AST · строки 39–39

```
39 Вызывает str_to_d (v, r)
```

<a id="sym-1634219"></a>

## boost::cnv::strtol::str_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 40 · function

```
void boost::cnv::strtol::str_to(cnv::range<string_type> v,optional<ldbl_type> & r) const
```

AST · строки 40–40

```
40 Вызывает str_to_d (v, r)
```

<a id="sym-1634220"></a>

## boost::cnv::strtol::to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 42 · function

```
cnv::range<char_type * > boost::cnv::strtol::to_str(int_type v,char_type * buf) const
```

Возвращает результат i_to_str с аргументами v, buf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает i_to_str(v, buf)
```

<a id="sym-1634221"></a>

## boost::cnv::strtol::to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 43 · function

```
cnv::range<char_type * > boost::cnv::strtol::to_str(uint_type v,char_type * buf) const
```

Возвращает результат i_to_str с аргументами v, buf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает i_to_str(v, buf)
```

<a id="sym-1634222"></a>

## boost::cnv::strtol::to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 44 · function

```
cnv::range<char_type * > boost::cnv::strtol::to_str(lint_type v,char_type * buf) const
```

Возвращает результат i_to_str с аргументами v, buf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает i_to_str(v, buf)
```

<a id="sym-1634223"></a>

## boost::cnv::strtol::to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 45 · function

```
cnv::range<char_type * > boost::cnv::strtol::to_str(ulint_type v,char_type * buf) const
```

Возвращает результат i_to_str с аргументами v, buf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает i_to_str(v, buf)
```

<a id="sym-1634224"></a>

## boost::cnv::strtol::to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 46 · function

```
cnv::range<char_type * > boost::cnv::strtol::to_str(llint_type v,char_type * buf) const
```

Возвращает результат i_to_str с аргументами v, buf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает i_to_str(v, buf)
```

<a id="sym-1634225"></a>

## boost::cnv::strtol::to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 47 · function

```
cnv::range<char_type * > boost::cnv::strtol::to_str(ullint_type v,char_type * buf) const
```

Возвращает результат i_to_str с аргументами v, buf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает i_to_str(v, buf)
```

<a id="sym-1634226"></a>

## boost::cnv::strtol::to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 48 · prototype

```
cnv::range<char_type * > boost::cnv::strtol::to_str(dbl_type v,char_type * buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1634227"></a>

## boost::cnv::strtol::i_to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 50 · prototype

```
cnv::range<char_type * > boost::cnv::strtol::i_to_str(in_type,char_type *) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 42](symbols-1635.md#sym-1634220) · [строка 43](symbols-1635.md#sym-1634221) · [строка 44](symbols-1635.md#sym-1634222) · [строка 45](symbols-1635.md#sym-1634223)

<a id="sym-1634228"></a>

## boost::cnv::strtol::str_to_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 51 · prototype

```
void boost::cnv::strtol::str_to_i(cnv::range<string_type>,optional<out_type> &) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 30](symbols-1635.md#sym-1634209) · [строка 31](symbols-1635.md#sym-1634210) · [строка 32](symbols-1635.md#sym-1634211) · [строка 33](symbols-1635.md#sym-1634212)

<a id="sym-1634229"></a>

## boost::cnv::strtol::str_to_d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 52 · prototype

```
void boost::cnv::strtol::str_to_d(cnv::range<string_type>,optional<out_type> &) const
```

[Разбор связанной реализации](symbols-1635.md#sym-1634236)

<a id="sym-1634230"></a>

## boost::cnv::strtol::adjust_fraction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 54 · prototype

```
double boost::cnv::strtol::adjust_fraction(double,int)
```

[Разбор связанной реализации](symbols-1635.md#sym-1634233)

<a id="sym-1634231"></a>

## boost::cnv::strtol::get_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 55 · function

```
int boost::cnv::strtol::get_char(int v)
```

AST · строки 55–55

```
55 Возвращает (v < 10) ? (v += '0') : (v += 'A' - 10)
```

<a id="sym-1634232"></a>

## boost::cnv::strtol::i_to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 60 · function

```
boost::cnv::range<char_type * > boost::cnv::strtol::i_to_str(Type in_value,char_type * buf) const
```

Границы Ctags · строки 60–79

```
64 Операция — using unsigned_type = typename std::make_unsigned<Type>::type;
66 Объявляет — char_type* beg = buf + bufsize_ / 2;
67 Объявляет — char_type* end = beg;
68 Объявляет — bool const is_neg = std::is_signed<Type>::value && in_value < 0;
69 Объявляет — unsigned_type value = static_cast<unsigned_type>(is_neg ? -in_value : in_value);
70 Объявляет — int base = int(base_);
72 Если (base == 10)
72   Цикл — for (; value; *(--beg) = int(value % 10) + '0', value /= 10)
72     Операция — ;
73 Иначе
73   Цикл — for (; value; *(--beg) = get_char(value % base), value /= base)
73     Операция — ;
75 Если (beg == end)
75   Записывает в *(--beg) значение '0'
76 Если (is_neg)
76   Записывает в *(--beg) значение '-'
78 Возвращает cnv::range<char_type*>(beg, end)
```

<a id="sym-1634233"></a>

## boost::cnv::strtol::adjust_fraction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 83 · function

```
double boost::cnv::strtol::adjust_fraction(double fraction,int precision)
```

Границы Ctags · строки 83–105

```
97 Объявляет — int const tens[] = { 1, 10, 100, 1000, 10000, 100000, 1000000, 10000000 };
99 Цикл — for (int k = precision / 8; k; --k)
99   Обновляет fraction операцией *= с 100000000
101 Обновляет fraction операцией *= с tens[precision % 8]
104 Возвращает boost::math::round(fraction)
```

<a id="sym-1634234"></a>

## boost::cnv::strtol::to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 110 · function

```
boost::cnv::range<char_type * > boost::cnv::strtol::to_str(double value,char_type * buf) const
```

Границы Ctags с фрагментами · строки 110–142

```
112 Объявляет — char_type* beg = buf + bufsize_ / 2;
113 Объявляет — char_type* end = beg;
114 Объявляет — char_type* ipos = end - 1;
115 Объявляет — bool is_negative = (value < 0) ? (value = -value, true) : false;
116 Объявляет — double ipart = std::floor(value);
117 Объявляет — double fpart = adjust_fraction(value - ipart, precision_);
118 Объявляет — int precision = precision_;
119 Объявляет — int const base = 10;
121 Цикл — for (; 1 <= ipart; ipart /= base)
122   Записывает в *(--beg) значение get_char(int(ipart - std::floor(ipart / base) * base))
124 Если (beg == end)
124   Записывает в *(--beg) значение '0'
125 Если (precision)
125   Записывает в *(end++) значение '.'
127 Цикл — for (char_type* fpos = end += precision; precision; --precision, fpart /= base)
128   Записывает в *(--fpos) значение get_char(int(fpart - std::floor(fpart / base) * base))
130 Если (1 <= fpart)
132   Цикл — for (; beg <= ipos; --ipos)
133     Если (*ipos == '9')
133       Записывает в *ipos значение '0'
134     Иначе
134       Операция — ++*ipos
134       Выходит из ближайшего цикла или switch — break;
136   Если (ipos < beg)
137     Записывает в *(beg = ipos) значение '1'
139 Если (is_negative)
139   Записывает в *(--beg) значение '-'
141 Возвращает cnv::range<char_type*>(beg, end)
```

<a id="sym-1634235"></a>

## boost::cnv::strtol::str_to_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 146 · function

```
void boost::cnv::strtol::str_to_i(cnv::range<string_type> range,boost::optional<out_type> & result_out) const
```

Границы Ctags с фрагментами · строки 146–184

```
148 Операция — using uint_type = unsigned int;
149 Операция — using unsigned_type = typename std::make_unsigned<out_type>::type;
150 Операция — using range_type = cnv::range<string_type>;
151 Операция — using iterator = typename range_type::iterator;
153 Объявляет — iterator s = range.begin();
154 Объявляет — uint_type ch = *s;
155 Объявляет — bool is_negative = ch == '-' ? (ch = *++s, true) : ch == '+' ? (ch = *++s, false) : false;
156 Объявляет — bool is_unsigned = std::is_same<out_type, unsigned_type>::value;
157 Объявляет — uint_type base = uint_type(base_);
159 Если (is_negative && is_unsigned)
159   Завершает вызов без значения
160 Иначе
160   Если ((base == 0 || base == 16) && ch == '0' && (*++s == 'x' || *s == 'X'))
160     Операция — ++s, base = 16
161   Иначе
161     Если (base == 0)
161       Записывает в base значение ch == '0' ? (++s, 8) : 10
163 Объявляет — unsigned_type max = (std::numeric_limits<out_type>::max)();
164 Объявляет — unsigned_type umax = max + (is_negative ? 1 : 0);
165 Объявляет — unsigned_type cutoff = umax / base;
166 Объявляет — uint_type cutlim = umax % base;
167 Объявляет — unsigned_type result = 0;
169 Цикл — for (; s != range.sentry(); ++s)
171   Записывает в ch значение *s
173   Если (std::isdigit(ch))
173     Обновляет ch операцией -= с '0'
174   Иначе
174     Если (std::isalpha(ch))
174       Обновляет ch операцией -= с (std::isupper(ch) ? 'A' : 'a') - 10
175     Иначе
175       Завершает вызов без значения
177   Если (base <= ch || cutoff < result || (result == cutoff && cutlim < ch))
178     Завершает вызов без значения
180   Обновляет result операцией *= с base
181   Обновляет result операцией += с ch
183 Записывает в result_out значение is_negative ? -out_type(result) : out_type(result)
```

<a id="sym-1634236"></a>

## boost::cnv::strtol::str_to_d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/convert/strtol.hpp, строка 188 · function

```
void boost::cnv::strtol::str_to_d(cnv::range<string_type> range,optional<out_type> & result_out) const
```

Границы Ctags · строки 188–207

```
195 Операция — using range_type = cnv::range<string_type>;
196 Операция — using ch_type = typename range_type::value_type;
198 Объявляет — size_t const sz = 128;
199 Объявляет — ch_type str[sz] = {0};
199 Вызывает std::strncpy(str, &*range.begin(), (std::min)(sz - 1, range.size()))
200 Объявляет — char* cnv_end = 0;
201 Объявляет — ldbl_type result = strtold(str, &cnv_end);
202 Объявляет — bool good = result != -HUGE_VALL && result != HUGE_VALL && *cnv_end == 0;
203 Объявляет — out_type max = (std::numeric_limits<out_type>::max)();
205 Если (good && -max <= result && result <= max)
206   Записывает в result_out значение out_type(result)
```

<a id="sym-1634237"></a>

## boost::addressof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 38 · function

```
BOOST_CONSTEXPR T * boost::addressof(T & o)
```

Возвращает результат __builtin_addressof с аргументами o. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает __builtin_addressof(o)
```

<a id="sym-1634238"></a>

## boost::detail::addrof_ref::addrof_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 54 · function

```
BOOST_FORCEINLINE boost::detail::addrof_ref::addrof_ref(T & o)
```

Границы Ctags · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-1634239"></a>

## boost::detail::addrof_ref::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 56 · function

```
BOOST_FORCEINLINE boost::detail::addrof_ref::operator T&() const
```

AST · строки 56–58

```
57 Возвращает o_
```

<a id="sym-1634240"></a>

## boost::detail::addrof_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 60 · prototype

```
addrof_ref & boost::detail::addrof_ref::operator =(const addrof_ref &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634241"></a>

## boost::detail::addrof::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 66 · function

```
BOOST_FORCEINLINE T * boost::detail::addrof::get(T & o,long)
```

AST · строки 66–69

```
67 Возвращает reinterpret_cast<T*>(& const_cast<char&>(reinterpret_cast<const volatile char&>(o)))
```

<a id="sym-1634242"></a>

## boost::detail::addrof::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 70 · function

```
BOOST_FORCEINLINE T * boost::detail::addrof::get(T * p,int)
```

AST · строки 70–72

```
71 Возвращает p
```

<a id="sym-1634243"></a>

## boost::detail::addrof::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 87 · function

```
BOOST_FORCEINLINE type * boost::detail::addrof::get(type & o,int)
```

Применяет унарный оператор & к o и возвращает результат.

AST · строки 87–89

```
88 Возвращает &o
```

<a id="sym-1634244"></a>

## boost::detail::addrof::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 95 · function

```
BOOST_FORCEINLINE type * boost::detail::addrof::get(type & o,int)
```

Применяет унарный оператор & к o и возвращает результат.

AST · строки 95–97

```
96 Возвращает &o
```

<a id="sym-1634245"></a>

## boost::detail::addrof::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 103 · function

```
BOOST_FORCEINLINE type * boost::detail::addrof::get(type & o,int)
```

Применяет унарный оператор & к o и возвращает результат.

AST · строки 103–105

```
104 Возвращает &o
```

<a id="sym-1634246"></a>

## boost::detail::addrof::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 111 · function

```
BOOST_FORCEINLINE type * boost::detail::addrof::get(type & o,int)
```

Применяет унарный оператор & к o и возвращает результат.

AST · строки 111–113

```
112 Возвращает &o
```

<a id="sym-1634247"></a>

## boost::addressof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 126 · function

```
BOOST_FORCEINLINE T * boost::addressof(T & o)
```

AST с фрагментами · строки 126–134

```
128 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x610)) || \
130   Возвращает boost::detail::addrof<T>::get(o, 0)
131   Ветка препроцессора — #else
132     Возвращает boost::detail::addrof<T>::get(boost::detail::addrof_ref<T>(o), 0)
```

<a id="sym-1634248"></a>

## boost::addressof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 148 · function

```
BOOST_FORCEINLINE typename boost::detail::addrof_result<T[N]>::type boost::addressof(T (& o)[N])
```

Применяет унарный оператор & к o и возвращает результат.

Границы Ctags · строки 148–151

```
150 Возвращает &o
```

<a id="sym-1634249"></a>

## boost::__anone63bf1d30102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 158 · function

```
boost::__anone63bf1d30102
```

Тело лямбды · строки 158–160

```
159 Возвращает reinterpret_cast<T(*)[N]>(&o)
```

<a id="sym-1634250"></a>

## boost::__anone63bf1d30202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 165 · function

```
boost::__anone63bf1d30202
```

Тело лямбды · строки 165–167

```
166 Возвращает reinterpret_cast<const T(*)[N]>(&o)
```

<a id="sym-1634251"></a>

## boost::detail::addrof_declval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 173 · prototype

```
T boost::detail::addrof_declval()
```

Реализация для этой записи пока не установлена.

<a id="sym-1634252"></a>

## boost::detail::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 195 · prototype

```
addrof_addressable * boost::detail::operator &(addrof_addressable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634253"></a>

## boost::detail::addressof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 238 · function

```
BOOST_FORCEINLINE typename addrof_if<!addrof_is_constexpr<T>::value,T>::type boost::detail::addressof(T & o)
```

AST · строки 238–241

```
240 Возвращает addrof<T>::get(addrof_ref<T>(o), 0)
```

<a id="sym-1634254"></a>

## boost::detail::addressof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 246 · function

```
BOOST_FORCEINLINE typename addrof_if<addrof_is_constexpr<T>::value,T>::type boost::detail::addressof(T & o)
```

Применяет унарный оператор & к o и возвращает результат.

AST · строки 246–249

```
248 Возвращает &o
```

<a id="sym-1634255"></a>

## boost::addressof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 255 · function

```
BOOST_FORCEINLINE T * boost::addressof(T & o)
```

Возвращает результат boost::detail::addressof с аргументами o. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает boost::detail::addressof(o)
```

<a id="sym-1634256"></a>

## boost::addressof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/addressof.hpp, строка 269 · prototype

```
const T * boost::addressof(const T &&)
```

Явное объявление · строки 269–269

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1634257"></a>

## boost::alloc_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/alloc_construct.hpp, строка 20 · function

```
void boost::alloc_destroy(A & a,T * p)
```

Передаёт управление boost::allocator_destroy с аргументами a, p. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает boost::allocator_destroy(a, p)
```

<a id="sym-1634258"></a>

## boost::alloc_destroy_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/alloc_construct.hpp, строка 27 · function

```
void boost::alloc_destroy_n(A & a,T * p,std::size_t n)
```

Передаёт управление boost::allocator_destroy_n с аргументами a, p, n. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает boost::allocator_destroy_n(a, p, n)
```

<a id="sym-1634259"></a>

## boost::alloc_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/alloc_construct.hpp, строка 34 · function

```
void boost::alloc_construct(A & a,T * p)
```

Передаёт управление boost::allocator_construct с аргументами a, p. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает boost::allocator_construct(a, p)
```

<a id="sym-1634260"></a>

## boost::alloc_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/alloc_construct.hpp, строка 43 · function

```
void boost::alloc_construct(A & a,T * p,U && u,V &&...v)
```

AST · строки 43–47

```
45 Вызывает boost::allocator_construct(a, p, std::forward<U>(u), std::forward<V>(v)...)
```

<a id="sym-1634261"></a>

## boost::alloc_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/alloc_construct.hpp, строка 51 · function

```
void boost::alloc_construct(A & a,T * p,U && u)
```

AST · строки 51–54

```
53 Вызывает boost::allocator_construct(a, p, std::forward<U>(u))
```

<a id="sym-1634262"></a>

## boost::alloc_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/alloc_construct.hpp, строка 59 · function

```
void boost::alloc_construct(A & a,T * p,const U & u)
```

Передаёт управление boost::allocator_construct с аргументами a, p, u. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает boost::allocator_construct(a, p, u)
```

<a id="sym-1634263"></a>

## boost::alloc_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/alloc_construct.hpp, строка 66 · function

```
void boost::alloc_construct(A & a,T * p,U & u)
```

Передаёт управление boost::allocator_construct с аргументами a, p, u. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает boost::allocator_construct(a, p, u)
```

<a id="sym-1634264"></a>

## boost::alloc_construct_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/alloc_construct.hpp, строка 74 · function

```
void boost::alloc_construct_n(A & a,T * p,std::size_t n)
```

Передаёт управление boost::allocator_construct_n с аргументами a, p, n. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает boost::allocator_construct_n(a, p, n)
```

<a id="sym-1634265"></a>

## boost::alloc_construct_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/alloc_construct.hpp, строка 81 · function

```
void boost::alloc_construct_n(A & a,T * p,std::size_t n,const T * l,std::size_t m)
```

Передаёт управление boost::allocator_construct_n с аргументами a, p, n, l, m. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает boost::allocator_construct_n(a, p, n, l, m)
```

<a id="sym-1634266"></a>

## boost::alloc_construct_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/alloc_construct.hpp, строка 88 · function

```
void boost::alloc_construct_n(A & a,T * p,std::size_t n,I b)
```

Передаёт управление boost::allocator_construct_n с аргументами a, p, n, b. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает boost::allocator_construct_n(a, p, n, b)
```

<a id="sym-1634267"></a>

## boost::detail::alloc_bool::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 262 · function

```
boost::detail::alloc_bool::operator bool() const
```

Границы Ctags · строки 262–264

```
263 Возвращает V
```

<a id="sym-1634268"></a>

## boost::detail::alloc_bool::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 266 · function

```
bool boost::detail::alloc_bool::operator ()() const
```

AST · строки 266–268

```
267 Возвращает V
```

<a id="sym-1634269"></a>

## boost::allocator_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 373 · function

```
allocator_pointer<A>::type boost::allocator_allocate(A & a,typename allocator_size_type<A>::type n)
```

Возвращает результат a.allocate с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает a.allocate(n)
```

<a id="sym-1634270"></a>

## boost::allocator_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 380 · function

```
void boost::allocator_deallocate(A & a,typename allocator_pointer<A>::type p,typename allocator_size_type<A>::type n)
```

Передаёт управление a.deallocate с аргументами p, n. Сам вызов записан как отдельная инструкция.

AST · строки 380–384

```
383 Вызывает a.deallocate(p, n)
```

<a id="sym-1634271"></a>

## boost::allocator_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 389 · function

```
allocator_pointer<A>::type boost::allocator_allocate(A & a,typename allocator_size_type<A>::type n,typename allocator_const_void_pointer<A>::type h)
```

Возвращает результат a.allocate с аргументами n, h. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–393

```
392 Возвращает a.allocate(n, h)
```

<a id="sym-1634272"></a>

## boost::detail::alloc_has_allocate::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 405 · prototype

```
alloc_no<decltype(std::declval<O &> ().allocate (std::declval<typename boost::allocator_size_type<A>::type> (),std::declval<typename boost::allocator_const_void_pointer<A>::type> ())) > boost::detail::alloc_has_allocate::check(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634273"></a>

## boost::detail::alloc_has_allocate::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 411 · prototype

```
char boost::detail::alloc_has_allocate::check(long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634274"></a>

## boost::allocator_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 422 · function

```
std::enable_if<detail::alloc_has_allocate<A>::value,typename allocator_pointer<A>::type>::type boost::allocator_allocate(A & a,typename allocator_size_type<A>::type n,typename allocator_const_void_pointer<A>::type h)
```

Возвращает результат a.allocate с аргументами n, h. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–426

```
425 Возвращает a.allocate(n, h)
```

<a id="sym-1634275"></a>

## boost::allocator_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 431 · function

```
std::enable_if<!detail::alloc_has_allocate<A>::value,typename allocator_pointer<A>::type>::type boost::allocator_allocate(A & a,typename allocator_size_type<A>::type n,typename allocator_const_void_pointer<A>::type)
```

Возвращает результат a.allocate с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–435

```
434 Возвращает a.allocate(n)
```

<a id="sym-1634276"></a>

## boost::allocator_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 480 · function

```
detail::alloc_if<detail::alloc_has_construct<A>::value>::type boost::allocator_construct(A & a,T * p)
```

Передаёт управление a.construct с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 480–483

```
482 Вызывает a.construct(p)
```

<a id="sym-1634277"></a>

## boost::allocator_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 487 · function

```
detail::alloc_if<!detail::alloc_has_construct<A>::value>::type boost::allocator_construct(A &,T * p)
```

AST · строки 487–490

```
489 Операция — ::new((void*)p) T()
```

<a id="sym-1634278"></a>

## boost::allocator_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 496 · function

```
void boost::allocator_construct(A &,T * p,V && v,Args &&...args)
```

AST · строки 496–499

```
498 Операция — ::new((void*)p) T(std::forward<V>(v), std::forward<Args>(args)...)
```

<a id="sym-1634279"></a>

## boost::allocator_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 503 · function

```
void boost::allocator_construct(A &,T * p,V && v)
```

AST · строки 503–506

```
505 Операция — ::new((void*)p) T(std::forward<V>(v))
```

<a id="sym-1634280"></a>

## boost::allocator_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 511 · function

```
void boost::allocator_construct(A &,T * p,const V & v)
```

AST · строки 511–514

```
513 Операция — ::new((void*)p) T(v)
```

<a id="sym-1634281"></a>

## boost::allocator_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 518 · function

```
void boost::allocator_construct(A &,T * p,V & v)
```

AST · строки 518–521

```
520 Операция — ::new((void*)p) T(v)
```

<a id="sym-1634282"></a>

## boost::allocator_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 527 · function

```
std::enable_if<detail::alloc_has_construct<A,T,Args...>::value>::type boost::allocator_construct(A & a,T * p,Args &&...args)
```

AST · строки 527–530

```
529 Вызывает a.construct(p, std::forward<Args>(args)...)
```

<a id="sym-1634283"></a>

## boost::allocator_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 535 · function

```
std::enable_if<!detail::alloc_has_construct<A,T,Args...>::value>::type boost::allocator_construct(A &,T * p,Args &&...args)
```

AST · строки 535–538

```
537 Операция — ::new((void*)p) T(std::forward<Args>(args)...)
```

<a id="sym-1634284"></a>

## boost::allocator_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 573 · function

```
detail::alloc_if<detail::alloc_has_destroy<A,T>::value>::type boost::allocator_destroy(A & a,T * p)
```

Передаёт управление a.destroy с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 573–576

```
575 Вызывает a.destroy(p)
```

<a id="sym-1634285"></a>

## boost::allocator_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 580 · function

```
detail::alloc_if<!detail::alloc_has_destroy<A,T>::value>::type boost::allocator_destroy(A &,T * p)
```

AST · строки 580–584

```
582 Вызывает p->~T()
583 Операция — (void)p
```

<a id="sym-1634286"></a>

## boost::detail::alloc_has_max_size::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 598 · prototype

```
alloc_no<typename boost::allocator_size_type<O>::type (O::*)(),& O::max_size> boost::detail::alloc_has_max_size::check(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634287"></a>

## boost::detail::alloc_has_max_size::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 602 · prototype

```
alloc_no<typename boost::allocator_size_type<O>::type (O::*)()const,& O::max_size> boost::detail::alloc_has_max_size::check(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634288"></a>

## boost::detail::alloc_has_max_size::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 606 · prototype

```
alloc_no<typename boost::allocator_size_type<O>::type (*)(),& O::max_size> boost::detail::alloc_has_max_size::check(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634289"></a>

## boost::detail::alloc_has_max_size::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 609 · prototype

```
char boost::detail::alloc_has_max_size::check(long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634290"></a>

## boost::allocator_max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 634 · function

```
detail::alloc_if<detail::alloc_has_max_size<A>::value,typename allocator_size_type<A>::type>::type boost::allocator_max_size(const A & a)
```

Возвращает результат a.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает a.max_size()
```

<a id="sym-1634291"></a>

## boost::allocator_max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 642 · function

```
detail::alloc_if<!detail::alloc_has_max_size<A>::value,typename allocator_size_type<A>::type>::type boost::allocator_max_size(const A &)
```

AST · строки 642–647

```
644 Возвращает (std::numeric_limits<typename allocator_size_type<A>::type>::max)() / sizeof(typename allocator_value_type<A>::type)
```

<a id="sym-1634292"></a>

## boost::detail::alloc_has_soccc::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 656 · prototype

```
alloc_no<O (O::*)(),& O::select_on_container_copy_construction> boost::detail::alloc_has_soccc::check(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634293"></a>

## boost::detail::alloc_has_soccc::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 660 · prototype

```
alloc_no<O (O::*)()const,& O::select_on_container_copy_construction> boost::detail::alloc_has_soccc::check(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634294"></a>

## boost::detail::alloc_has_soccc::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 664 · prototype

```
alloc_no<O (*)(),& O::select_on_container_copy_construction> boost::detail::alloc_has_soccc::check(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634295"></a>

## boost::detail::alloc_has_soccc::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 667 · prototype

```
char boost::detail::alloc_has_soccc::check(long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634296"></a>

## boost::allocator_select_on_container_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 691 · function

```
detail::alloc_if<detail::alloc_has_soccc<A>::value,A>::type boost::allocator_select_on_container_copy_construction(const A & a)
```

Возвращает результат a.select_on_container_copy_construction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–694

```
693 Возвращает a.select_on_container_copy_construction()
```

<a id="sym-1634297"></a>

## boost::allocator_select_on_container_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 698 · function

```
detail::alloc_if<!detail::alloc_has_soccc<A>::value,A>::type boost::allocator_select_on_container_copy_construction(const A & a)
```

AST · строки 698–701

```
700 Возвращает a
```

<a id="sym-1634298"></a>

## boost::allocator_destroy_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 705 · function

```
void boost::allocator_destroy_n(A & a,T * p,std::size_t n)
```

AST · строки 705–710

```
707 Цикл с условием — while (n > 0)
708   Вызывает boost::allocator_destroy(a, p + --n)
```

<a id="sym-1634299"></a>

## boost::detail::alloc_destroyer::alloc_destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 717 · function

```
boost::detail::alloc_destroyer::alloc_destroyer(A & a,T * p)
```

AST · строки 717–718

```
718 Инициализирует — : a_(a), p_(p), n_(0)
718 Пустое тело функции.
```

<a id="sym-1634300"></a>

## boost::detail::alloc_destroyer::~alloc_destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 720 · function

```
boost::detail::alloc_destroyer::~alloc_destroyer()
```

Передаёт управление boost::allocator_destroy_n с аргументами a_, p_, n_. Сам вызов записан как отдельная инструкция.

AST · строки 720–722

```
721 Вызывает boost::allocator_destroy_n(a_, p_, n_)
```

<a id="sym-1634301"></a>

## boost::detail::alloc_destroyer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 724 · function

```
std::size_t & boost::detail::alloc_destroyer::size()
```

Границы Ctags · строки 724–726

```
725 Возвращает n_
```

<a id="sym-1634302"></a>

## boost::detail::alloc_destroyer::alloc_destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 729 · prototype

```
boost::detail::alloc_destroyer::alloc_destroyer(const alloc_destroyer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634303"></a>

## boost::detail::alloc_destroyer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 730 · prototype

```
alloc_destroyer & boost::detail::alloc_destroyer::operator =(const alloc_destroyer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634304"></a>

## boost::allocator_construct_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 741 · function

```
void boost::allocator_construct_n(A & a,T * p,std::size_t n)
```

AST · строки 741–748

```
743 Объявляет — detail::alloc_destroyer<A, T> d(a, p);
744 Цикл — for (std::size_t& i = d.size(); i < n; ++i)
745   Вызывает boost::allocator_construct(a, p + i)
747 Записывает в d.size() значение 0
```

<a id="sym-1634305"></a>

## boost::allocator_construct_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 752 · function

```
void boost::allocator_construct_n(A & a,T * p,std::size_t n,const T * l,std::size_t m)
```

AST · строки 752–759

```
754 Объявляет — detail::alloc_destroyer<A, T> d(a, p);
755 Цикл — for (std::size_t& i = d.size(); i < n; ++i)
756   Вызывает boost::allocator_construct(a, p + i, l[i % m])
758 Записывает в d.size() значение 0
```

<a id="sym-1634306"></a>

## boost::allocator_construct_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_access.hpp, строка 763 · function

```
void boost::allocator_construct_n(A & a,T * p,std::size_t n,I b)
```

AST · строки 763–770

```
765 Объявляет — detail::alloc_destroyer<A, T> d(a, p);
766 Цикл — for (std::size_t& i = d.size(); i < n; void(++i), void(++b))
767   Вызывает boost::allocator_construct(a, p + i, *b)
769 Записывает в d.size() значение 0
```

<a id="sym-1634307"></a>

## boost::allocator_traits::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_traits.hpp, строка 54 · function

```
pointer boost::allocator_traits::allocate(A & a,size_type n)
```

Возвращает результат boost::allocator_allocate с аргументами a, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–56

```
55 Возвращает boost::allocator_allocate(a, n)
```

<a id="sym-1634308"></a>

## boost::allocator_traits::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_traits.hpp, строка 58 · function

```
pointer boost::allocator_traits::allocate(A & a,size_type n,const_void_pointer h)
```

Возвращает результат boost::allocator_allocate с аргументами a, n, h. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает boost::allocator_allocate(a, n, h)
```

<a id="sym-1634309"></a>

## boost::allocator_traits::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_traits.hpp, строка 62 · function

```
void boost::allocator_traits::deallocate(A & a,pointer p,size_type n)
```

Возвращает результат boost::allocator_deallocate с аргументами a, p, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–64

```
63 Возвращает boost::allocator_deallocate(a, p, n)
```

<a id="sym-1634310"></a>

## boost::allocator_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_traits.hpp, строка 67 · function

```
void boost::allocator_traits::construct(A & a,T * p)
```

Передаёт управление boost::allocator_construct с аргументами a, p. Сам вызов записан как отдельная инструкция.

AST · строки 67–69

```
68 Вызывает boost::allocator_construct(a, p)
```

<a id="sym-1634311"></a>

## boost::allocator_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_traits.hpp, строка 74 · function

```
void boost::allocator_traits::construct(A & a,T * p,V && v,Args &&...args)
```

AST · строки 74–77

```
75 Вызывает boost::allocator_construct(a, p, std::forward<V>(v), std::forward<Args>(args)...)
```

<a id="sym-1634312"></a>

## boost::allocator_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_traits.hpp, строка 80 · function

```
void boost::allocator_traits::construct(A & a,T * p,V && v)
```

AST · строки 80–82

```
81 Вызывает boost::allocator_construct(a, p, std::forward<V>(v))
```

<a id="sym-1634313"></a>

## boost::allocator_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_traits.hpp, строка 86 · function

```
void boost::allocator_traits::construct(A & a,T * p,const V & v)
```

Передаёт управление boost::allocator_construct с аргументами a, p, v. Сам вызов записан как отдельная инструкция.

AST · строки 86–88

```
87 Вызывает boost::allocator_construct(a, p, v)
```

<a id="sym-1634314"></a>

## boost::allocator_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_traits.hpp, строка 91 · function

```
void boost::allocator_traits::construct(A & a,T * p,V & v)
```

Передаёт управление boost::allocator_construct с аргументами a, p, v. Сам вызов записан как отдельная инструкция.

AST · строки 91–93

```
92 Вызывает boost::allocator_construct(a, p, v)
```

<a id="sym-1634315"></a>

## boost::allocator_traits::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_traits.hpp, строка 97 · function

```
void boost::allocator_traits::destroy(A & a,T * p)
```

Передаёт управление boost::allocator_destroy с аргументами a, p. Сам вызов записан как отдельная инструкция.

AST · строки 97–99

```
98 Вызывает boost::allocator_destroy(a, p)
```

<a id="sym-1634316"></a>

## boost::allocator_traits::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_traits.hpp, строка 101 · function

```
size_type boost::allocator_traits::max_size(const A & a)
```

Возвращает результат boost::allocator_max_size с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает boost::allocator_max_size(a)
```

<a id="sym-1634317"></a>

## boost::allocator_traits::select_on_container_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/allocator_traits.hpp, строка 105 · function

```
A boost::allocator_traits::select_on_container_copy_construction(const A & a)
```

Возвращает результат boost::allocator_select_on_container_copy_construction с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–107

```
106 Возвращает boost::allocator_select_on_container_copy_construction(a)
```

<a id="sym-1634318"></a>

## boost::core::bit_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 73 · function

```
BOOST_CONSTEXPR To boost::core::bit_cast(From const & from)
```

Возвращает результат __builtin_bit_cast с аргументами  To, from . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–76

```
75 Возвращает __builtin_bit_cast( To, from )
```

<a id="sym-1634319"></a>

## boost::core::detail::countl_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 99 · function

```
BOOST_CONSTEXPR int boost::core::detail::countl_impl(unsigned char x)
```

Границы Ctags · строки 99–102

```
101 Возвращает x? __builtin_clz( x ) - ( std::numeric_limits<unsigned int>::digits - std::numeric_limits<unsigned char>::digits ): std::numeric_limits<unsigned char>::digits
```

<a id="sym-1634320"></a>

## boost::core::detail::countl_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 104 · function

```
BOOST_CONSTEXPR int boost::core::detail::countl_impl(unsigned short x)
```

Границы Ctags · строки 104–107

```
106 Возвращает x? __builtin_clz( x ) - ( std::numeric_limits<unsigned int>::digits - std::numeric_limits<unsigned short>::digits ): std::numeric_limits<unsigned short>::digits
```

<a id="sym-1634321"></a>

## boost::core::detail::countl_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 109 · function

```
BOOST_CONSTEXPR int boost::core::detail::countl_impl(unsigned int x)
```

Границы Ctags · строки 109–112

```
111 Возвращает x? __builtin_clz( x ): std::numeric_limits<unsigned int>::digits
```

<a id="sym-1634322"></a>

## boost::core::detail::countl_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 114 · function

```
BOOST_CONSTEXPR int boost::core::detail::countl_impl(unsigned long x)
```

Границы Ctags · строки 114–117

```
116 Возвращает x? __builtin_clzl( x ): std::numeric_limits<unsigned long>::digits
```

<a id="sym-1634323"></a>

## boost::core::detail::countl_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 119 · function

```
BOOST_CONSTEXPR int boost::core::detail::countl_impl(boost::ulong_long_type x)
```

Границы Ctags · строки 119–122

```
121 Возвращает x? __builtin_clzll( x ): std::numeric_limits<boost::ulong_long_type>::digits
```

<a id="sym-1634324"></a>

## boost::core::countl_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 127 · function

```
BOOST_CONSTEXPR int boost::core::countl_zero(T x)
```

Границы Ctags · строки 127–132

```
129 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
131 Возвращает boost::core::detail::countl_impl( x )
```

<a id="sym-1634325"></a>

## boost::core::detail::countl_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 141 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::detail::countl_impl(boost::uint32_t x)
```

Границы Ctags · строки 141–168

```
143 Если ( __builtin_is_constant_evaluated() )
145   Объявляет — constexpr unsigned char mod37[ 37 ] = { 32, 31, 6, 30, 9, 5, 0, 29, 16, 8, 2, 4, 21, 0, 19, 28, 25, 15, 0, 7, 10, 1, 17, 3, 22, 20, 26, 0, 11, 18, 23, 27, 12, 24, 13, 14, 0 };
147   Обновляет x операцией |= с x >> 1
148   Обновляет x операцией |= с x >> 2
149   Обновляет x операцией |= с x >> 4
150   Обновляет x операцией |= с x >> 8
151   Обновляет x операцией |= с x >> 16
153   Возвращает mod37[ x % 37 ]
155 Иначе
157   Объявляет — unsigned long r;
159   Если ( _BitScanReverse( &r, x ) )
161     Возвращает 31 - static_cast<int>( r )
163   Иначе
165     Возвращает 32
```

<a id="sym-1634326"></a>

## boost::core::detail::countl_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 170 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::detail::countl_impl(boost::uint8_t x)
```

Границы Ctags · строки 170–173

```
172 Возвращает boost::core::detail::countl_impl( static_cast<boost::uint32_t>( x ) ) - 24
```

<a id="sym-1634327"></a>

## boost::core::detail::countl_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 175 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::detail::countl_impl(boost::uint16_t x)
```

Границы Ctags · строки 175–178

```
177 Возвращает boost::core::detail::countl_impl( static_cast<boost::uint32_t>( x ) ) - 16
```

<a id="sym-1634328"></a>

## boost::core::detail::countl_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 235 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::detail::countl_impl(boost::uint64_t x)
```

Границы Ctags · строки 235–256

```
237 Если ( __builtin_is_constant_evaluated() )
239   Возвращает static_cast<boost::uint32_t>( x >> 32 ) != 0? boost::core::detail::countl_impl( static_cast<boost::uint32_t>( x >> 32 ) ): boost::core::detail::countl_impl( static_cast<boost::uint32_t>( x ) ) + 32
243 Иначе
245   Объявляет — unsigned long r;
247   Если ( _BitScanReverse64( &r, x ) )
249     Возвращает 63 - static_cast<int>( r )
251   Иначе
253     Возвращает 64
```

<a id="sym-1634329"></a>

## boost::core::detail::countl_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 260 · function

```
int boost::core::detail::countl_impl(boost::uint64_t x)
```

AST · строки 260–272

```
262 Объявляет — unsigned long r;
264 Если ( _BitScanReverse64( &r, x ) )
266   Возвращает 63 - static_cast<int>( r )
268 Иначе
270   Возвращает 64
```

<a id="sym-1634330"></a>

## boost::core::detail::countl_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 276 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::detail::countl_impl(boost::uint64_t x)
```

Границы Ctags · строки 276–281

```
278 Возвращает static_cast<boost::uint32_t>( x >> 32 ) != 0? boost::core::detail::countl_impl( static_cast<boost::uint32_t>( x >> 32 ) ): boost::core::detail::countl_impl( static_cast<boost::uint32_t>( x ) ) + 32
```

<a id="sym-1634331"></a>

## boost::core::detail::countl_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 285 · function

```
int boost::core::detail::countl_impl(boost::uint64_t x)
```

AST · строки 285–290

```
287 Возвращает static_cast<boost::uint32_t>( x >> 32 ) != 0? boost::core::detail::countl_impl( static_cast<boost::uint32_t>( x >> 32 ) ): boost::core::detail::countl_impl( static_cast<boost::uint32_t>( x ) ) + 32
```

<a id="sym-1634332"></a>

## boost::core::countl_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 297 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::countl_zero(T x)
```

Границы Ctags с фрагментами · строки 297–319

```
299 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
301 Вызывает BOOST_STATIC_ASSERT( sizeof(T) == sizeof(boost::uint8_t) || sizeof(T) == sizeof(boost::uint16_t) || sizeof(T) == sizeof(boost::uint32_t) || sizeof(T) == sizeof(boost::uint64_t) )
303 Вызывает BOOST_IF_CONSTEXPR ( sizeof(T) == sizeof(boost::uint8_t) )
305 Возвращает boost::core::detail::countl_impl( static_cast<boost::uint8_t>( x ) )
307 Объявляет — else BOOST_IF_CONSTEXPR ( sizeof(T) == sizeof(boost::uint16_t) )
309 Возвращает boost::core::detail::countl_impl( static_cast<boost::uint16_t>( x ) )
311 Объявляет — else BOOST_IF_CONSTEXPR ( sizeof(T) == sizeof(boost::uint32_t) )
313 Возвращает boost::core::detail::countl_impl( static_cast<boost::uint32_t>( x ) )
315 Операция — else { return boost::core::detail::countl_impl( static_cast<boost::uint64_t>( x ) ); }
```

<a id="sym-1634333"></a>

## boost::core::countl_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 324 · function

```
BOOST_CONSTEXPR int boost::core::countl_one(T x)
```

Границы Ctags · строки 324–329

```
326 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
328 Возвращает boost::core::countl_zero( static_cast<T>( ~x ) )
```

<a id="sym-1634334"></a>

## boost::core::detail::countr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 338 · function

```
BOOST_CONSTEXPR int boost::core::detail::countr_impl(unsigned char x)
```

Границы Ctags · строки 338–341

```
340 Возвращает x? __builtin_ctz( x ): std::numeric_limits<unsigned char>::digits
```

<a id="sym-1634335"></a>

## boost::core::detail::countr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 343 · function

```
BOOST_CONSTEXPR int boost::core::detail::countr_impl(unsigned short x)
```

Границы Ctags · строки 343–346

```
345 Возвращает x? __builtin_ctz( x ): std::numeric_limits<unsigned short>::digits
```

<a id="sym-1634336"></a>

## boost::core::detail::countr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 348 · function

```
BOOST_CONSTEXPR int boost::core::detail::countr_impl(unsigned int x)
```

Границы Ctags · строки 348–351

```
350 Возвращает x? __builtin_ctz( x ): std::numeric_limits<unsigned int>::digits
```

<a id="sym-1634337"></a>

## boost::core::detail::countr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 353 · function

```
BOOST_CONSTEXPR int boost::core::detail::countr_impl(unsigned long x)
```

Границы Ctags · строки 353–356

```
355 Возвращает x? __builtin_ctzl( x ): std::numeric_limits<unsigned long>::digits
```

<a id="sym-1634338"></a>

## boost::core::detail::countr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 358 · function

```
BOOST_CONSTEXPR int boost::core::detail::countr_impl(boost::ulong_long_type x)
```

Границы Ctags · строки 358–361

```
360 Возвращает x? __builtin_ctzll( x ): std::numeric_limits<boost::ulong_long_type>::digits
```

<a id="sym-1634339"></a>

## boost::core::countr_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 366 · function

```
BOOST_CONSTEXPR int boost::core::countr_zero(T x)
```

Границы Ctags · строки 366–371

```
368 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
370 Возвращает boost::core::detail::countr_impl( x )
```

<a id="sym-1634340"></a>

## boost::core::detail::countr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 380 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::detail::countr_impl(boost::uint32_t x)
```

Границы Ctags · строки 380–400

```
382 Если ( __builtin_is_constant_evaluated() )
384   Объявляет — constexpr unsigned char mod37[ 37 ] = { 32, 0, 1, 26, 2, 23, 27, 0, 3, 16, 24, 30, 28, 11, 0, 13, 4, 7, 17, 0, 25, 22, 31, 15, 29, 10, 12, 6, 0, 21, 14, 9, 5, 20, 8, 19, 18 };
385   Возвращает mod37[ ( -(boost::int32_t)x & x ) % 37 ]
387 Иначе
389   Объявляет — unsigned long r;
391   Если ( _BitScanForward( &r, x ) )
393     Возвращает static_cast<int>( r )
395   Иначе
397     Возвращает 32
```

<a id="sym-1634341"></a>

## boost::core::detail::countr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 402 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::detail::countr_impl(boost::uint8_t x)
```

Границы Ctags · строки 402–405

```
404 Возвращает boost::core::detail::countr_impl( static_cast<boost::uint32_t>( x ) | 0x100 )
```

<a id="sym-1634342"></a>

## boost::core::detail::countr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 407 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::detail::countr_impl(boost::uint16_t x)
```

Границы Ctags · строки 407–410

```
409 Возвращает boost::core::detail::countr_impl( static_cast<boost::uint32_t>( x ) | 0x10000 )
```

<a id="sym-1634343"></a>

## boost::core::detail::countr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 460 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::detail::countr_impl(boost::uint64_t x)
```

Границы Ctags · строки 460–481

```
462 Если ( __builtin_is_constant_evaluated() )
464   Возвращает static_cast<boost::uint32_t>( x ) != 0? boost::core::detail::countr_impl( static_cast<boost::uint32_t>( x ) ): boost::core::detail::countr_impl( static_cast<boost::uint32_t>( x >> 32 ) ) + 32
468 Иначе
470   Объявляет — unsigned long r;
472   Если ( _BitScanForward64( &r, x ) )
474     Возвращает static_cast<int>( r )
476   Иначе
478     Возвращает 64
```

<a id="sym-1634344"></a>

## boost::core::detail::countr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 485 · function

```
int boost::core::detail::countr_impl(boost::uint64_t x)
```

AST · строки 485–497

```
487 Объявляет — unsigned long r;
489 Если ( _BitScanForward64( &r, x ) )
491   Возвращает static_cast<int>( r )
493 Иначе
495   Возвращает 64
```

<a id="sym-1634345"></a>

## boost::core::detail::countr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 501 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::detail::countr_impl(boost::uint64_t x)
```

Границы Ctags · строки 501–506

```
503 Возвращает static_cast<boost::uint32_t>( x ) != 0? boost::core::detail::countr_impl( static_cast<boost::uint32_t>( x ) ): boost::core::detail::countr_impl( static_cast<boost::uint32_t>( x >> 32 ) ) + 32
```

<a id="sym-1634346"></a>

## boost::core::detail::countr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 510 · function

```
int boost::core::detail::countr_impl(boost::uint64_t x)
```

AST · строки 510–515

```
512 Возвращает static_cast<boost::uint32_t>( x ) != 0? boost::core::detail::countr_impl( static_cast<boost::uint32_t>( x ) ): boost::core::detail::countr_impl( static_cast<boost::uint32_t>( x >> 32 ) ) + 32
```

<a id="sym-1634347"></a>

## boost::core::countr_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 522 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::countr_zero(T x)
```

Границы Ctags с фрагментами · строки 522–544

```
524 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
526 Вызывает BOOST_STATIC_ASSERT( sizeof(T) == sizeof(boost::uint8_t) || sizeof(T) == sizeof(boost::uint16_t) || sizeof(T) == sizeof(boost::uint32_t) || sizeof(T) == sizeof(boost::uint64_t) )
528 Вызывает BOOST_IF_CONSTEXPR ( sizeof(T) == sizeof(boost::uint8_t) )
530 Возвращает boost::core::detail::countr_impl( static_cast<boost::uint8_t>( x ) )
532 Объявляет — else BOOST_IF_CONSTEXPR ( sizeof(T) == sizeof(boost::uint16_t) )
534 Возвращает boost::core::detail::countr_impl( static_cast<boost::uint16_t>( x ) )
536 Объявляет — else BOOST_IF_CONSTEXPR ( sizeof(T) == sizeof(boost::uint32_t) )
538 Возвращает boost::core::detail::countr_impl( static_cast<boost::uint32_t>( x ) )
540 Операция — else { return boost::core::detail::countr_impl( static_cast<boost::uint64_t>( x ) ); }
```

<a id="sym-1634348"></a>

## boost::core::countr_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 549 · function

```
BOOST_CONSTEXPR int boost::core::countr_one(T x)
```

Границы Ctags · строки 549–554

```
551 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
553 Возвращает boost::core::countr_zero( static_cast<T>( ~x ) )
```

<a id="sym-1634349"></a>

## boost::core::detail::popcount_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 569 · function

```
BOOST_CORE_POPCOUNT_CONSTEXPR int boost::core::detail::popcount_impl(unsigned char x)
```

Возвращает результат __builtin_popcount с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 569–572

```
571 Возвращает __builtin_popcount( x )
```

<a id="sym-1634350"></a>

## boost::core::detail::popcount_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 574 · function

```
BOOST_CORE_POPCOUNT_CONSTEXPR int boost::core::detail::popcount_impl(unsigned short x)
```

Возвращает результат __builtin_popcount с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 574–577

```
576 Возвращает __builtin_popcount( x )
```

<a id="sym-1634351"></a>

## boost::core::detail::popcount_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 579 · function

```
BOOST_CORE_POPCOUNT_CONSTEXPR int boost::core::detail::popcount_impl(unsigned int x)
```

Возвращает результат __builtin_popcount с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 579–582

```
581 Возвращает __builtin_popcount( x )
```

<a id="sym-1634352"></a>

## boost::core::detail::popcount_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 584 · function

```
BOOST_CORE_POPCOUNT_CONSTEXPR int boost::core::detail::popcount_impl(unsigned long x)
```

Возвращает результат __builtin_popcountl с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 584–587

```
586 Возвращает __builtin_popcountl( x )
```

<a id="sym-1634353"></a>

## boost::core::detail::popcount_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 589 · function

```
BOOST_CORE_POPCOUNT_CONSTEXPR int boost::core::detail::popcount_impl(boost::ulong_long_type x)
```

Возвращает результат __builtin_popcountll с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 589–592

```
591 Возвращает __builtin_popcountll( x )
```

<a id="sym-1634354"></a>

## boost::core::popcount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 599 · function

```
BOOST_CONSTEXPR int boost::core::popcount(T x)
```

Границы Ctags · строки 599–604

```
601 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
603 Возвращает boost::core::detail::popcount_impl( x )
```

<a id="sym-1634355"></a>

## boost::core::detail::popcount_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 611 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::detail::popcount_impl(boost::uint32_t x)
```

Границы Ctags · строки 611–618

```
613 Записывает в x значение x - ( ( x >> 1 ) & 0x55555555 )
614 Записывает в x значение ( x & 0x33333333 ) + ( ( x >> 2 ) & 0x33333333 )
615 Записывает в x значение ( x + ( x >> 4 ) ) & 0x0F0F0F0F
617 Возвращает static_cast<unsigned>( ( x * 0x01010101 ) >> 24 )
```

<a id="sym-1634356"></a>

## boost::core::detail::popcount_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 620 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::detail::popcount_impl(boost::uint64_t x)
```

Границы Ctags · строки 620–627

```
622 Записывает в x значение x - ( ( x >> 1 ) & 0x5555555555555555 )
623 Записывает в x значение ( x & 0x3333333333333333 ) + ( ( x >> 2 ) & 0x3333333333333333 )
624 Записывает в x значение ( x + ( x >> 4 ) ) & 0x0F0F0F0F0F0F0F0F
626 Возвращает static_cast<unsigned>( ( x * 0x0101010101010101 ) >> 56 )
```

<a id="sym-1634357"></a>

## boost::core::popcount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 632 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::popcount(T x)
```

Границы Ctags с фрагментами · строки 632–646

```
634 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
636 Вызывает BOOST_STATIC_ASSERT( sizeof(T) <= sizeof(boost::uint64_t) )
638 Вызывает BOOST_IF_CONSTEXPR ( sizeof(T) <= sizeof(boost::uint32_t) )
640 Возвращает boost::core::detail::popcount_impl( static_cast<boost::uint32_t>( x ) )
642 Операция — else { return boost::core::detail::popcount_impl( static_cast<boost::uint64_t>( x ) ); }
```

<a id="sym-1634358"></a>

## boost::core::rotl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 653 · function

```
BOOST_CXX14_CONSTEXPR T boost::core::rotl(T x,int s)
```

Границы Ctags · строки 653–659

```
655 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
657 Объявляет — unsigned const mask = std::numeric_limits<T>::digits - 1;
658 Возвращает static_cast<T>( x << (static_cast<unsigned>( s ) & mask) | x >> (static_cast<unsigned>( -s ) & mask) )
```

<a id="sym-1634359"></a>

## boost::core::rotr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 662 · function

```
BOOST_CXX14_CONSTEXPR T boost::core::rotr(T x,int s)
```

Границы Ctags · строки 662–668

```
664 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
666 Объявляет — unsigned const mask = std::numeric_limits<T>::digits - 1;
667 Возвращает static_cast<T>( x >> (static_cast<unsigned>( s ) & mask) | x << (static_cast<unsigned>( -s ) & mask) )
```

<a id="sym-1634360"></a>

## boost::core::has_single_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 673 · function

```
BOOST_CONSTEXPR bool boost::core::has_single_bit(T x)
```

Границы Ctags · строки 673–678

```
675 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
677 Возвращает x != 0 && ( x & ( x - 1 ) ) == 0
```

<a id="sym-1634361"></a>

## boost::core::bit_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 684 · function

```
BOOST_CONSTEXPR int boost::core::bit_width(T x)
```

Границы Ctags · строки 684–689

```
686 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
688 Возвращает std::numeric_limits<T>::digits - boost::core::countl_zero( x )
```

<a id="sym-1634362"></a>

## boost::core::bit_floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 692 · function

```
BOOST_CONSTEXPR T boost::core::bit_floor(T x)
```

Границы Ctags · строки 692–697

```
694 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
696 Возвращает x == 0? T(0): static_cast<T>( T(1) << ( boost::core::bit_width( x ) - 1 ) )
```

<a id="sym-1634363"></a>

## boost::core::detail::bit_ceil_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 702 · function

```
BOOST_CXX14_CONSTEXPR boost::uint32_t boost::core::detail::bit_ceil_impl(boost::uint32_t x)
```

Границы Ctags · строки 702–720

```
704 Если ( x == 0 )
706   Возвращает 0
709 Операция — --x
711 Обновляет x операцией |= с x >> 1
712 Обновляет x операцией |= с x >> 2
713 Обновляет x операцией |= с x >> 4
714 Обновляет x операцией |= с x >> 8
715 Обновляет x операцией |= с x >> 16
717 Операция — ++x
719 Возвращает x
```

<a id="sym-1634364"></a>

## boost::core::detail::bit_ceil_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 722 · function

```
BOOST_CXX14_CONSTEXPR boost::uint64_t boost::core::detail::bit_ceil_impl(boost::uint64_t x)
```

Границы Ctags · строки 722–741

```
724 Если ( x == 0 )
726   Возвращает 0
729 Операция — --x
731 Обновляет x операцией |= с x >> 1
732 Обновляет x операцией |= с x >> 2
733 Обновляет x операцией |= с x >> 4
734 Обновляет x операцией |= с x >> 8
735 Обновляет x операцией |= с x >> 16
736 Обновляет x операцией |= с x >> 32
738 Операция — ++x
740 Возвращает x
```

<a id="sym-1634365"></a>

## boost::core::bit_ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 746 · function

```
BOOST_CXX14_CONSTEXPR T boost::core::bit_ceil(T x)
```

Границы Ctags с фрагментами · строки 746–760

```
748 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed )
750 Вызывает BOOST_STATIC_ASSERT( sizeof(T) <= sizeof(boost::uint64_t) )
752 Вызывает BOOST_IF_CONSTEXPR ( sizeof(T) <= sizeof(boost::uint32_t) )
754 Возвращает static_cast<T>( boost::core::detail::bit_ceil_impl( static_cast<boost::uint32_t>( x ) ) )
756 Операция — else { return static_cast<T>( boost::core::detail::bit_ceil_impl( static_cast<boost::uint64_t>( x ) ) ); }
```

<a id="sym-1634366"></a>

## boost::core::detail::byteswap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 830 · function

```
BOOST_CONSTEXPR boost::uint8_t boost::core::detail::byteswap_impl(boost::uint8_t x)
```

Границы Ctags · строки 830–833

```
832 Возвращает x
```

<a id="sym-1634367"></a>

## boost::core::detail::byteswap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 837 · function

```
BOOST_CONSTEXPR boost::uint16_t boost::core::detail::byteswap_impl(boost::uint16_t x)
```

Возвращает результат __builtin_bswap16 с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 837–840

```
839 Возвращает __builtin_bswap16( x )
```

<a id="sym-1634368"></a>

## boost::core::detail::byteswap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 844 · function

```
BOOST_CONSTEXPR boost::uint16_t boost::core::detail::byteswap_impl(boost::uint16_t x)
```

Границы Ctags · строки 844–847

```
846 Возвращает static_cast<boost::uint16_t>( x << 8 | x >> 8 )
```

<a id="sym-1634369"></a>

## boost::core::detail::byteswap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 853 · function

```
BOOST_CXX14_CONSTEXPR boost::uint32_t boost::core::detail::byteswap_impl(boost::uint32_t x)
```

Возвращает результат __builtin_bswap32 с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 853–856

```
855 Возвращает __builtin_bswap32( x )
```

<a id="sym-1634370"></a>

## boost::core::detail::byteswap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 858 · function

```
BOOST_CXX14_CONSTEXPR boost::uint64_t boost::core::detail::byteswap_impl(boost::uint64_t x)
```

Возвращает результат __builtin_bswap64 с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 858–861

```
860 Возвращает __builtin_bswap64( x )
```

<a id="sym-1634371"></a>

## boost::core::detail::byteswap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 865 · function

```
BOOST_CXX14_CONSTEXPR boost::uint32_t boost::core::detail::byteswap_impl(boost::uint32_t x)
```

Границы Ctags · строки 865–876

```
867 Если ( __builtin_is_constant_evaluated() )
869   Объявляет — boost::uint32_t step16 = x << 16 | x >> 16;
870   Возвращает ((step16 << 8) & 0xff00ff00) | ((step16 >> 8) & 0x00ff00ff)
872 Иначе
874   Возвращает _byteswap_ulong( x )
```

<a id="sym-1634372"></a>

## boost::core::detail::byteswap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 878 · function

```
BOOST_CXX14_CONSTEXPR boost::uint64_t boost::core::detail::byteswap_impl(boost::uint64_t x)
```

Границы Ctags · строки 878–890

```
880 Если ( __builtin_is_constant_evaluated() )
882   Объявляет — boost::uint64_t step32 = x << 32 | x >> 32;
883   Объявляет — boost::uint64_t step16 = (step32 & 0x0000FFFF0000FFFFULL) << 16 | (step32 & 0xFFFF0000FFFF0000ULL) >> 16;
884   Возвращает (step16 & 0x00FF00FF00FF00FFULL) << 8 | (step16 & 0xFF00FF00FF00FF00ULL) >> 8
886 Иначе
888   Возвращает _byteswap_uint64( x )
```

<a id="sym-1634373"></a>

## boost::core::detail::byteswap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 894 · function

```
boost::uint32_t boost::core::detail::byteswap_impl(boost::uint32_t x)
```

Возвращает результат _byteswap_ulong с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 894–897

```
896 Возвращает _byteswap_ulong( x )
```

<a id="sym-1634374"></a>

## boost::core::detail::byteswap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 899 · function

```
boost::uint64_t boost::core::detail::byteswap_impl(boost::uint64_t x)
```

Возвращает результат _byteswap_uint64 с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 899–902

```
901 Возвращает _byteswap_uint64( x )
```

<a id="sym-1634375"></a>

## boost::core::detail::byteswap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 906 · function

```
BOOST_CXX14_CONSTEXPR boost::uint32_t boost::core::detail::byteswap_impl(boost::uint32_t x)
```

Границы Ctags · строки 906–910

```
908 Объявляет — boost::uint32_t step16 = x << 16 | x >> 16;
909 Возвращает ((step16 << 8) & 0xff00ff00) | ((step16 >> 8) & 0x00ff00ff)
```

<a id="sym-1634376"></a>

## boost::core::detail::byteswap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 912 · function

```
BOOST_CXX14_CONSTEXPR boost::uint64_t boost::core::detail::byteswap_impl(boost::uint64_t x)
```

Границы Ctags · строки 912–917

```
914 Объявляет — boost::uint64_t step32 = x << 32 | x >> 32;
915 Объявляет — boost::uint64_t step16 = (step32 & 0x0000FFFF0000FFFFULL) << 16 | (step32 & 0xFFFF0000FFFF0000ULL) >> 16;
916 Возвращает (step16 & 0x00FF00FF00FF00FFULL) << 8 | (step16 & 0xFF00FF00FF00FF00ULL) >> 8
```

<a id="sym-1634377"></a>

## boost::core::byteswap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/bit.hpp, строка 923 · function

```
BOOST_CXX14_CONSTEXPR T boost::core::byteswap(T x)
```

Границы Ctags с фрагментами · строки 923–945

```
925 Вызывает BOOST_STATIC_ASSERT( std::numeric_limits<T>::is_integer )
927 Вызывает BOOST_STATIC_ASSERT( sizeof(T) == sizeof(boost::uint8_t) || sizeof(T) == sizeof(boost::uint16_t) || sizeof(T) == sizeof(boost::uint32_t) || sizeof(T) == sizeof(boost::uint64_t) )
929 Вызывает BOOST_IF_CONSTEXPR ( sizeof(T) == sizeof(boost::uint8_t) )
931 Возвращает static_cast<T>( boost::core::detail::byteswap_impl( static_cast<boost::uint8_t>( x ) ) )
933 Объявляет — else BOOST_IF_CONSTEXPR ( sizeof(T) == sizeof(boost::uint16_t) )
935 Возвращает static_cast<T>( boost::core::detail::byteswap_impl( static_cast<boost::uint16_t>( x ) ) )
937 Объявляет — else BOOST_IF_CONSTEXPR ( sizeof(T) == sizeof(boost::uint32_t) )
939 Возвращает static_cast<T>( boost::core::detail::byteswap_impl( static_cast<boost::uint32_t>( x ) ) )
941 Операция — else { return static_cast<T>( boost::core::detail::byteswap_impl( static_cast<boost::uint64_t>( x ) ) ); }
```

<a id="sym-1634378"></a>

## boost::checked_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/checked_delete.hpp, строка 31 · function

```
void boost::checked_delete(T * x)
```

AST · строки 31–45

```
33 Ветка препроцессора — #if defined(__cpp_static_assert) && __cpp_static_assert >= 200410L
35   Операция — static_assert( sizeof(T) != 0, "Type must be complete" );
37   Ветка препроцессора — #else
39     Операция — typedef char type_must_be_complete[ sizeof(T) ];
40     Операция — (void) sizeof(type_must_be_complete)
44 Операция — delete x
```

<a id="sym-1634379"></a>

## boost::checked_array_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/checked_delete.hpp, строка 47 · function

```
void boost::checked_array_delete(T * x)
```

AST · строки 47–61

```
49 Ветка препроцессора — #if defined(__cpp_static_assert) && __cpp_static_assert >= 200410L
51   Операция — static_assert( sizeof(T) != 0, "Type must be complete" );
53   Ветка препроцессора — #else
55     Операция — typedef char type_must_be_complete[ sizeof(T) ];
56     Операция — (void) sizeof(type_must_be_complete)
60 Операция — delete [] x
```

<a id="sym-1634380"></a>

## boost::checked_deleters::checked_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/checked_delete.hpp, строка 72 · function

```
void boost::checked_deleters::checked_deleter::operator ()(T * x) const
```

Передаёт управление boost::checked_delete с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 72–76

```
75 Вызывает boost::checked_delete(x)
```

<a id="sym-1634381"></a>

## boost::checked_deleters::checked_array_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/checked_delete.hpp, строка 84 · function

```
void boost::checked_deleters::checked_array_deleter::operator ()(T * x) const
```

Передаёт управление boost::checked_array_delete с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает boost::checked_array_delete(x)
```

<a id="sym-1634382"></a>

## boost::core::isfinite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 43 · function

```
bool boost::core::isfinite(T x)
```

AST · строки 43–46

```
45 Возвращает x <= (std::numeric_limits<T>::max)() && x >= -(std::numeric_limits<T>::max)()
```

<a id="sym-1634383"></a>

## boost::core::isinf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 48 · function

```
bool boost::core::isinf(T x)
```

AST · строки 48–51

```
50 Возвращает x > (std::numeric_limits<T>::max)() || x < -(std::numeric_limits<T>::max)()
```

<a id="sym-1634384"></a>

## boost::core::isnan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 53 · function

```
bool boost::core::isnan(T x)
```

AST · строки 53–56

```
55 Возвращает !isfinite( x ) && !isinf( x )
```

<a id="sym-1634385"></a>

## boost::core::isnormal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 58 · function

```
bool boost::core::isnormal(T x)
```

AST · строки 58–61

```
60 Возвращает isfinite( x ) && ( x >= (std::numeric_limits<T>::min)() || x <= -(std::numeric_limits<T>::min)() )
```

<a id="sym-1634386"></a>

## boost::core::fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 63 · function

```
int boost::core::fpclassify(T x)
```

AST · строки 63–76

```
65 Если ( x == 0 )
65   Возвращает fp_zero
67 Если ( x < 0 )
67   Записывает в x значение -x
69 Если ( x > (std::numeric_limits<T>::max)() )
69   Возвращает fp_infinite
71 Если ( x >= (std::numeric_limits<T>::min)() )
71   Возвращает fp_normal
73 Если ( x < (std::numeric_limits<T>::min)() )
73   Возвращает fp_subnormal
75 Возвращает fp_nan
```

<a id="sym-1634387"></a>

## boost::core::signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 80 · function

```
bool boost::core::signbit(float x)
```

AST · строки 80–89

```
82 Объявляет — boost::int32_t y;
84 Вызывает BOOST_STATIC_ASSERT( sizeof( x ) == sizeof( y ) )
86 Вызывает std::memcpy( &y, &x, sizeof( y ) )
88 Возвращает y < 0
```

<a id="sym-1634388"></a>

## boost::core::signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 91 · function

```
bool boost::core::signbit(double x)
```

AST · строки 91–100

```
93 Объявляет — boost::int64_t y;
95 Вызывает BOOST_STATIC_ASSERT( sizeof( x ) == sizeof( y ) )
97 Вызывает std::memcpy( &y, &x, sizeof( y ) )
99 Возвращает y < 0
```

<a id="sym-1634389"></a>

## boost::core::signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 102 · function

```
bool boost::core::signbit(long double x)
```

AST · строки 102–105

```
104 Возвращает signbit( static_cast<double>( x ) )
```

<a id="sym-1634390"></a>

## boost::core::copysign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 107 · function

```
T boost::core::copysign(T x,T y)
```

AST · строки 107–110

```
109 Возвращает signbit( x ) == signbit( y )? x: -x
```

<a id="sym-1634391"></a>

## boost::core::copysign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 127 · function

```
T boost::core::copysign(T x,T y)
```

AST · строки 127–130

```
129 Возвращает static_cast<T>( _copysign( static_cast<double>( x ), static_cast<double>( y ) ) )
```

<a id="sym-1634392"></a>

## boost::core::isnan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 132 · function

```
bool boost::core::isnan(T x)
```

AST · строки 132–135

```
134 Возвращает _isnan( static_cast<double>( x ) ) != 0
```

<a id="sym-1634393"></a>

## boost::core::isfinite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 137 · function

```
bool boost::core::isfinite(T x)
```

AST · строки 137–140

```
139 Возвращает _finite( static_cast<double>( x ) ) != 0
```

<a id="sym-1634394"></a>

## boost::core::isinf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 142 · function

```
bool boost::core::isinf(T x)
```

AST · строки 142–145

```
144 Возвращает ( _fpclass( static_cast<double>( x ) ) & ( _FPCLASS_PINF | _FPCLASS_NINF ) ) != 0
```

<a id="sym-1634395"></a>

## boost::core::isnormal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 147 · function

```
bool boost::core::isnormal(float x)
```

AST · строки 147–153

```
150 Объявляет — unsigned y = reinterpret_cast< unsigned const& >( x );
151 Объявляет — unsigned exp = ( y >> 23 ) & 0xFF;
152 Возвращает exp != 0 && exp != 0xFF
```

<a id="sym-1634396"></a>

## boost::core::isnormal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 155 · function

```
bool boost::core::isnormal(double x)
```

AST · строки 155–158

```
157 Возвращает ( _fpclass( x ) & ( _FPCLASS_PN | _FPCLASS_NN ) ) != 0
```

<a id="sym-1634397"></a>

## boost::core::isnormal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 160 · function

```
bool boost::core::isnormal(long double x)
```

AST · строки 160–163

```
162 Возвращает boost::core::isnormal( static_cast<double>( x ) )
```

<a id="sym-1634398"></a>

## boost::core::signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 165 · function

```
bool boost::core::signbit(T x)
```

AST · строки 165–168

```
167 Возвращает _copysign( 1.0, static_cast<double>( x ) ) < 0.0
```

<a id="sym-1634399"></a>

## boost::core::fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 176 · function

```
int boost::core::fpclassify(float x)
```

AST · строки 176–199

```
178 Выбор ветви — switch( _fpclass( x ) )
180   Ветка _FPCLASS_SNAN
181   Ветка _FPCLASS_QNAN
183     Возвращает fp_nan
185   Ветка _FPCLASS_NINF
186   Ветка _FPCLASS_PINF
188     Возвращает fp_infinite
190   Ветка _FPCLASS_NZ
191   Ветка _FPCLASS_PZ
193     Возвращает fp_zero
195   Ветка default
197     Возвращает boost::core::isnormal( x )? fp_normal: fp_subnormal
```

<a id="sym-1634400"></a>

## boost::core::fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 201 · function

```
int boost::core::fpclassify(double x)
```

AST · строки 201–229

```
203 Выбор ветви — switch( _fpclass( x ) )
205   Ветка _FPCLASS_SNAN
206   Ветка _FPCLASS_QNAN
208     Возвращает fp_nan
210   Ветка _FPCLASS_NINF
211   Ветка _FPCLASS_PINF
213     Возвращает fp_infinite
215   Ветка _FPCLASS_NZ
216   Ветка _FPCLASS_PZ
218     Возвращает fp_zero
220   Ветка _FPCLASS_ND
221   Ветка _FPCLASS_PD
223     Возвращает fp_subnormal
225   Ветка default
227     Возвращает fp_normal
```

<a id="sym-1634401"></a>

## boost::core::fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/cmath.hpp, строка 231 · function

```
int boost::core::fpclassify(long double x)
```

AST · строки 231–234

```
233 Возвращает boost::core::fpclassify( static_cast<double>( x ) )
```

<a id="sym-1634402"></a>

## boost::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/data.hpp, строка 18 · function

```
auto boost::data(C & c)
```

Возвращает результат c.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает c.data()
```

<a id="sym-1634403"></a>

## boost::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/data.hpp, строка 25 · function

```
auto boost::data(const C & c)
```

Возвращает результат c.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает c.data()
```

<a id="sym-1634404"></a>

## boost::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/data.hpp, строка 32 · function

```
T * boost::data(T (& a)[N])
```

AST · строки 32–35

```
34 Возвращает a
```

<a id="sym-1634405"></a>

## boost::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/data.hpp, строка 39 · function

```
const T * boost::data(std::initializer_list<T> l)
```

Возвращает результат l.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает l.begin()
```

<a id="sym-1634406"></a>

## boost::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 17 · prototype

```
BOOST_NORETURN void boost::throw_exception(const std::exception &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 117](symbols-1610.md#sym-1609679) · [строка 275](symbols-1610.md#sym-1609730) · [строка 161](symbols-1610.md#sym-1609808) · [строка 96](symbols-1610.md#sym-1609811)

<a id="sym-1634407"></a>

## boost::default_::bool_constant::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 29 · function

```
boost::default_::bool_constant::operator bool() const
```

Границы Ctags · строки 29–31

```
30 Возвращает V
```

<a id="sym-1634408"></a>

## boost::default_::bool_constant::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 33 · function

```
bool boost::default_::bool_constant::operator ()() const
```

AST · строки 33–35

```
34 Возвращает V
```

<a id="sym-1634409"></a>

## boost::default_::default_allocator::default_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 74 · prototype

```
boost::default_::default_allocator::default_allocator()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1634410"></a>

## boost::default_::default_allocator::default_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 76 · function

```
BOOST_CONSTEXPR boost::default_::default_allocator::default_allocator()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1634411"></a>

## boost::default_::default_allocator::default_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 80 · function

```
BOOST_CONSTEXPR boost::default_::default_allocator::default_allocator(const default_allocator<U> &)
```

AST · строки 80–81

```
81 Пустое тело функции.
```

<a id="sym-1634412"></a>

## boost::default_::default_allocator::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 83 · function

```
BOOST_CONSTEXPR std::size_t boost::default_::default_allocator::max_size() const
```

Границы Ctags · строки 83–85

```
84 Возвращает static_cast<std::size_t>(-1) / (2 < sizeof(T) ? sizeof(T) : 2)
```

<a id="sym-1634413"></a>

## boost::default_::default_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 88 · function

```
T * boost::default_::default_allocator::allocate(std::size_t n)
```

AST · строки 88–93

```
89 Если (n > max_size())
90   Выбрасывает исключение — throw std::bad_alloc();
92 Возвращает static_cast<T*>(::operator new(sizeof(T) * n))
```

<a id="sym-1634414"></a>

## boost::default_::default_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 95 · function

```
void boost::default_::default_allocator::deallocate(T * p,std::size_t)
```

AST · строки 95–97

```
96 Вызывает ::operator delete(p)
```

<a id="sym-1634415"></a>

## boost::default_::default_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 99 · function

```
T * boost::default_::default_allocator::allocate(std::size_t n)
```

AST · строки 99–108

```
100 Если (n > max_size())
101   Вызывает boost::throw_exception(std::bad_alloc())
103 Объявляет — void* p = ::operator new(sizeof(T) * n, std::nothrow);
104 Если (!p)
105   Вызывает boost::throw_exception(std::bad_alloc())
107 Возвращает static_cast<T*>(p)
```

<a id="sym-1634416"></a>

## boost::default_::default_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 110 · function

```
void boost::default_::default_allocator::deallocate(T * p,std::size_t)
```

AST · строки 110–112

```
111 Вызывает ::operator delete(p, std::nothrow)
```

<a id="sym-1634417"></a>

## boost::default_::default_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 116 · function

```
T * boost::default_::default_allocator::allocate(std::size_t n,const void *)
```

Возвращает результат allocate с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–118

```
117 Возвращает allocate(n)
```

<a id="sym-1634418"></a>

## boost::default_::default_allocator::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 124 · function

```
void boost::default_::default_allocator::construct(U * p,const V & v)
```

AST · строки 124–126

```
125 Операция — ::new(p) U(v)
```

<a id="sym-1634419"></a>

## boost::default_::default_allocator::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 129 · function

```
void boost::default_::default_allocator::destroy(U * p)
```

AST · строки 129–132

```
130 Вызывает p->~U()
131 Операция — (void)p
```

<a id="sym-1634420"></a>

## boost::default_::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 138 · function

```
BOOST_CONSTEXPR bool boost::default_::operator ==(const default_allocator<T> &,const default_allocator<U> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 138–142

```
141 Возвращает true
```

<a id="sym-1634421"></a>

## boost::default_::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/default_allocator.hpp, строка 146 · function

```
BOOST_CONSTEXPR bool boost::default_::operator !=(const default_allocator<T> &,const default_allocator<U> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 146–150

```
149 Возвращает false
```

<a id="sym-1634422"></a>

## boost::core::demangle_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/demangle.hpp, строка 50 · prototype

```
char const * boost::core::demangle_alloc(char const * name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1635.md#sym-1634427) · [вариант 2](symbols-1635.md#sym-1634430)

<a id="sym-1634423"></a>

## boost::core::demangle_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/demangle.hpp, строка 51 · prototype

```
void boost::core::demangle_free(char const * name)
```

[Разбор связанной реализации](symbols-1635.md#sym-1634428)

<a id="sym-1634424"></a>

## boost::core::scoped_demangled_name::scoped_demangled_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/demangle.hpp, строка 59 · function

```
boost::core::scoped_demangled_name::scoped_demangled_name(char const * name)
```

AST · строки 59–62

```
59 Инициализирует — : m_p( demangle_alloc( name ) )
61 Пустое тело функции.
```

<a id="sym-1634425"></a>

## boost::core::scoped_demangled_name::~scoped_demangled_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/demangle.hpp, строка 64 · function

```
boost::core::scoped_demangled_name::~scoped_demangled_name()
```

Передаёт управление demangle_free с аргументами  m_p . Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает demangle_free( m_p )
```

<a id="sym-1634426"></a>

## boost::core::scoped_demangled_name::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/demangle.hpp, строка 69 · function

```
char const * boost::core::scoped_demangled_name::get() const
```

Границы Ctags · строки 69–72

```
71 Возвращает m_p
```

<a id="sym-1634427"></a>

## boost::core::demangle_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/demangle.hpp, строка 81 · function

```
char const * boost::core::demangle_alloc(char const * name)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CORE_DEMANGLE_HPP_INCLUDED
#if defined( BOOST_CORE_HAS_CXXABI_H )
```

AST · строки 81–86

```
83 Объявляет — int status = 0;
84 Объявляет — std::size_t size = 0;
85 Возвращает abi::__cxa_demangle( name, NULL, &size, &status )
```

<a id="sym-1634428"></a>

## boost::core::demangle_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/demangle.hpp, строка 88 · function

```
void boost::core::demangle_free(char const * name)
```

AST · строки 88–91

```
90 Вызывает std::free( const_cast< char* >( name ) )
```

<a id="sym-1634429"></a>

## boost::core::demangle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/demangle.hpp, строка 93 · function

```
std::string boost::core::demangle(char const * name)
```

AST · строки 93–100

```
95 Объявляет — scoped_demangled_name demangled_name( name );
96 Объявляет — char const * p = demangled_name.get();
97 Если ( !p )
98   Записывает в p значение name
99 Возвращает p
```

<a id="sym-1634430"></a>

## boost::core::demangle_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/demangle.hpp, строка 104 · function

```
char const * boost::core::demangle_alloc(char const * name)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_CORE_DEMANGLE_HPP_INCLUDED
#if defined( BOOST_CORE_HAS_CXXABI_H ) → #else
```

AST · строки 104–107

```
106 Возвращает name
```

<a id="sym-1634431"></a>

## boost::core::demangle_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/demangle.hpp, строка 109 · function

```
void boost::core::demangle_free(char const *)
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-1634432"></a>

## boost::core::demangle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/demangle.hpp, строка 113 · function

```
std::string boost::core::demangle(char const * name)
```

AST · строки 113–116

```
115 Возвращает name
```

<a id="sym-1634433"></a>

## boost::core::detail::is_same::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/is_same.hpp, строка 27 · prototype

```
boost::core::detail::is_same::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1634434"></a>

## boost::core::detail::is_same::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/is_same.hpp, строка 32 · prototype

```
boost::core::detail::is_same::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1634435"></a>

## boost::core::detail::lwt_unattended

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/lwt_unattended.hpp, строка 23 · function

```
void boost::core::detail::lwt_unattended()
```

AST · строки 23–60

```
25 Ветка препроцессора — #if defined(_MSC_VER) && (_MSC_VER > 1310)
28   Вызывает ::_set_abort_behavior( 0, _WRITE_ABORT_MSG | _CALL_REPORTFAULT )
30   Операция — # pragma warning(push)
31   Операция — # pragma warning(disable: 4996)
33   Ветка препроцессора — # if defined(__clang__)
34     Операция — # pragma clang diagnostic push
35     Операция — # pragma clang diagnostic ignored "-Wdeprecated-declarations"
38   Ветка препроцессора — #if !defined(WINAPI_FAMILY) || WINAPI_FAMILY == 100 /*WINAPI_FAMILY_DESKTOP_APP*/
41     Вызывает ::_seterrormode( /*SEM_NOGPFAULTERRORBOX*/ 0x0002 )
45   Ветка препроцессора — # if defined(__clang__)
46     Операция — # pragma clang diagnostic pop
49   Операция — # pragma warning(pop)
53 Ветка препроцессора — #if defined(_MSC_VER) && defined(_CPPLIB_VER) && defined(_DEBUG)
56   Вызывает _CrtSetReportMode( _CRT_ASSERT, _CRTDBG_MODE_FILE )
57   Вызывает _CrtSetReportFile( _CRT_ASSERT, _CRTDBG_FILE_STDERR )
```

<a id="sym-1634436"></a>

## boost::detail::minstd_rand::minstd_rand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/minstd_rand.hpp, строка 31 · function

```
boost::detail::minstd_rand::minstd_rand()
```

AST · строки 31–33

```
31 Инициализирует — : x_( 1 )
32 Пустое тело функции.
```

<a id="sym-1634437"></a>

## boost::detail::minstd_rand::minstd_rand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/minstd_rand.hpp, строка 35 · function

```
boost::detail::minstd_rand::minstd_rand(boost::uint_least32_t x)
```

AST · строки 35–41

```
35 Инициализирует — : x_( x % m )
37 Если ( x_ == 0 )
39   Записывает в x_ значение 1
```

<a id="sym-1634438"></a>

## boost::detail::minstd_rand::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/minstd_rand.hpp, строка 43 · function

```
boost::uint_least32_t boost::detail::minstd_rand::operator ()()
```

AST · строки 43–52

```
45 Объявляет — boost::uint_least64_t y = x_;
47 Записывает в y значение ( a * y ) % m
49 Записывает в x_ значение static_cast<boost::uint_least32_t>( y )
51 Возвращает x_
```

<a id="sym-1634439"></a>

## boost::core::sp_thread_pause

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/sp_thread_pause.hpp, строка 61 · function

```
BOOST_FORCEINLINE void boost::core::sp_thread_pause()
```

Передаёт управление BOOST_CORE_SP_PAUSE без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 61–64

```
63 Вызывает BOOST_CORE_SP_PAUSE()
```

<a id="sym-1634440"></a>

## boost::core::detail::sp_thread_sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/sp_thread_sleep.hpp, строка 39 · function

```
void boost::core::detail::sp_thread_sleep()
```

Передаёт управление Sleep с аргументами  1 . Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Sleep( 1 )
```

<a id="sym-1634441"></a>

## boost::core::sp_thread_sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/sp_thread_sleep.hpp, строка 68 · function

```
void boost::core::sp_thread_sleep()
```

AST · строки 68–94

```
70 Ветка препроцессора — #if defined(BOOST_HAS_PTHREADS) && !defined(__ANDROID__) && !defined(__OHOS__)
72   Объявляет — int oldst;
73   Вызывает pthread_setcancelstate( PTHREAD_CANCEL_DISABLE, &oldst )
78 Объявляет — struct timespec rqtp = { 0, 0 };
83 Записывает в rqtp.tv_sec значение 0
84 Записывает в rqtp.tv_nsec значение 1000
86 Вызывает nanosleep( &rqtp, 0 )
88 Ветка препроцессора — #if defined(BOOST_HAS_PTHREADS) && !defined(__ANDROID__) && !defined(__OHOS__)
90   Вызывает pthread_setcancelstate( oldst, &oldst )
```

<a id="sym-1634442"></a>

## boost::core::sp_thread_sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/sp_thread_sleep.hpp, строка 112 · function

```
void boost::core::sp_thread_sleep()
```

Передаёт управление sp_thread_yield без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает sp_thread_yield()
```

<a id="sym-1634443"></a>

## boost::core::detail::sp_thread_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/sp_thread_yield.hpp, строка 39 · function

```
void boost::core::detail::sp_thread_yield()
```

Передаёт управление SwitchToThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает SwitchToThread()
```

<a id="sym-1634444"></a>

## boost::core::sp_thread_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/sp_thread_yield.hpp, строка 69 · function

```
void boost::core::sp_thread_yield()
```

Передаёт управление sched_yield без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает sched_yield()
```

<a id="sym-1634445"></a>

## boost::core::sp_thread_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/sp_thread_yield.hpp, строка 90 · function

```
void boost::core::sp_thread_yield()
```

Передаёт управление sp_thread_pause без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает sp_thread_pause()
```

<a id="sym-1634446"></a>

## boost::core::detail::Sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/sp_win32_sleep.hpp, строка 39 · prototype

```
void BOOST_CORE_SP_STDCALL boost::core::detail::Sleep(unsigned int ms)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 41](symbols-1635.md#sym-1634440)

<a id="sym-1634447"></a>

## boost::core::detail::SwitchToThread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/sp_win32_sleep.hpp, строка 44 · prototype

```
int BOOST_CORE_SP_STDCALL boost::core::detail::SwitchToThread()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 41](symbols-1635.md#sym-1634443)

<a id="sym-1634448"></a>

## boost::detail::splitmix64::splitmix64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/splitmix64.hpp, строка 27 · function

```
boost::detail::splitmix64::splitmix64()
```

AST · строки 27–29

```
27 Инициализирует — : x_( 0 )
28 Пустое тело функции.
```

<a id="sym-1634449"></a>

## boost::detail::splitmix64::splitmix64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/splitmix64.hpp, строка 31 · function

```
boost::detail::splitmix64::splitmix64(boost::uint64_t seed)
```

AST · строки 31–33

```
31 Инициализирует — : x_( seed )
32 Пустое тело функции.
```

<a id="sym-1634450"></a>

## boost::detail::splitmix64::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/splitmix64.hpp, строка 35 · function

```
boost::uint64_t boost::detail::splitmix64::operator ()()
```

AST · строки 35–48

```
37 Обновляет x_ операцией += с ( boost::uint64_t(0x9e3779b9u) << 32 ) + 0x7f4a7c15u
39 Объявляет — boost::uint64_t z = x_;
41 Обновляет z операцией ^= с z >> 30
42 Обновляет z операцией *= с ( boost::uint64_t(0xbf58476du) << 32 ) + 0x1ce4e5b9u
43 Обновляет z операцией ^= с z >> 27
44 Обновляет z операцией *= с ( boost::uint64_t(0x94d049bbu) << 32 ) + 0x133111ebu
45 Обновляет z операцией ^= с z >> 31
47 Возвращает z
```

<a id="sym-1634451"></a>

## boost::core::detail::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 64 · function

```
BOOST_CXX14_CONSTEXPR std::size_t boost::core::detail::find_first_of(Ch const * p_,std::size_t n_,Ch const * s,std::size_t pos,std::size_t n)
```

Границы Ctags · строки 64–117

```
66 Операция — typedef typename sv_to_uchar<Ch>::type UCh;
68 Объявляет — unsigned char table[ 256 ] = {};
70 Объявляет — bool use_table = true;
72 Цикл — for( std::size_t j = 0; j < n; ++j )
74   Объявляет — UCh ch = static_cast<UCh>( s[ j ] );
76   Если ( ch >= 0 && ch < 256 )
78     Записывает в table[ ch ] значение 1
80   Иначе
82     Записывает в use_table значение false
83     Выходит из ближайшего цикла или switch — break;
87 Если ( use_table )
89   Цикл — for( std::size_t i = pos; i < n_; ++i )
91     Объявляет — UCh ch = static_cast<UCh>( p_[ i ] );
92     Если ( ch >= 0 && ch < 256 && table[ ch ] )
92       Возвращает i
95 Иначе
95   Если ( n >= 16 )
97     Цикл — for( std::size_t i = pos; i < n_; ++i )
99       Объявляет — Ch ch = p_[ i ];
100       Если ( std::char_traits<Ch>::find( s, n, ch ) != 0 )
100         Возвращает i
103   Иначе
105     Цикл — for( std::size_t i = pos; i < n_; ++i )
107       Объявляет — Ch ch = p_[ i ];
109       Цикл — for( std::size_t j = 0; j < n; ++j )
111         Если ( s[ j ] == ch )
111           Возвращает i
116 Возвращает static_cast<std::size_t>( -1 )
```

<a id="sym-1634452"></a>

## boost::core::detail::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 119 · function

```
BOOST_CXX14_CONSTEXPR std::size_t boost::core::detail::find_last_of(Ch const * p_,Ch const * s,std::size_t pos,std::size_t n)
```

Границы Ctags · строки 119–187

```
121 Операция — typedef typename sv_to_uchar<Ch>::type UCh;
123 Объявляет — unsigned char table[ 256 ] = {};
125 Объявляет — bool use_table = true;
127 Цикл — for( std::size_t j = 0; j < n; ++j )
129   Объявляет — UCh ch = static_cast<UCh>( s[ j ] );
131   Если ( ch >= 0 && ch < 256 )
133     Записывает в table[ ch ] значение 1
135   Иначе
137     Записывает в use_table значение false
138     Выходит из ближайшего цикла или switch — break;
142 Объявляет — std::size_t const npos = static_cast< std::size_t >( -1 );
144 Объявляет — std::size_t i = pos;
146 Если ( use_table )
148   Тело цикла — do
150     Объявляет — UCh ch = static_cast<UCh>( p_[ i ] );
152     Если ( ch >= 0 && ch < 256 && table[ ch ] )
152       Возвращает i
154     Операция — --i
148   Условие продолжения — ( i != npos )
158 Иначе
158   Если ( n >= 16 )
160     Тело цикла — do
162       Объявляет — Ch ch = p_[ i ];
164       Если ( std::char_traits<Ch>::find( s, n, ch ) != 0 )
164         Возвращает i
166       Операция — --i
160     Условие продолжения — ( i != npos )
170   Иначе
172     Тело цикла — do
174       Объявляет — Ch ch = p_[ i ];
176       Цикл — for( std::size_t j = 0; j < n; ++j )
178         Если ( s[ j ] == ch )
178           Возвращает i
181       Операция — --i
172     Условие продолжения — ( i != npos )
186 Возвращает npos
```

<a id="sym-1634453"></a>

## boost::core::detail::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 189 · function

```
BOOST_CXX14_CONSTEXPR std::size_t boost::core::detail::find_first_not_of(Ch const * p_,std::size_t n_,Ch const * s,std::size_t pos,std::size_t n)
```

Границы Ctags · строки 189–250

```
191 Операция — typedef typename sv_to_uchar<Ch>::type UCh;
193 Объявляет — unsigned char table[ 256 ] = {};
195 Объявляет — bool use_table = true;
197 Цикл — for( std::size_t j = 0; j < n; ++j )
199   Объявляет — UCh ch = static_cast<UCh>( s[ j ] );
201   Если ( ch >= 0 && ch < 256 )
203     Записывает в table[ ch ] значение 1
205   Иначе
207     Записывает в use_table значение false
208     Выходит из ближайшего цикла или switch — break;
212 Если ( use_table )
214   Цикл — for( std::size_t i = pos; i < n_; ++i )
216     Объявляет — UCh ch = static_cast<UCh>( p_[ i ] );
217     Если ( !( ch >= 0 && ch < 256 && table[ ch ] ) )
217       Возвращает i
220 Иначе
220   Если ( n >= 16 )
222     Цикл — for( std::size_t i = pos; i < n_; ++i )
224       Объявляет — Ch ch = p_[ i ];
225       Если ( std::char_traits<Ch>::find( s, n, ch ) == 0 )
225         Возвращает i
228   Иначе
230     Цикл — for( std::size_t i = pos; i < n_; ++i )
232       Объявляет — Ch ch = p_[ i ];
234       Объявляет — bool r = false;
236       Цикл — for( std::size_t j = 0; j < n; ++j )
238         Если ( s[ j ] == ch )
240           Записывает в r значение true
241           Выходит из ближайшего цикла или switch — break;
245       Если ( !r )
245         Возвращает i
249 Возвращает static_cast<std::size_t>( -1 )
```

<a id="sym-1634454"></a>

## boost::core::detail::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 252 · function

```
BOOST_CXX14_CONSTEXPR std::size_t boost::core::detail::find_last_not_of(Ch const * p_,Ch const * s,std::size_t pos,std::size_t n)
```

Границы Ctags · строки 252–328

```
254 Операция — typedef typename sv_to_uchar<Ch>::type UCh;
256 Объявляет — unsigned char table[ 256 ] = {};
258 Объявляет — bool use_table = true;
260 Цикл — for( std::size_t j = 0; j < n; ++j )
262   Объявляет — UCh ch = static_cast<UCh>( s[ j ] );
264   Если ( ch >= 0 && ch < 256 )
266     Записывает в table[ ch ] значение 1
268   Иначе
270     Записывает в use_table значение false
271     Выходит из ближайшего цикла или switch — break;
275 Объявляет — std::size_t const npos = static_cast< std::size_t >( -1 );
277 Объявляет — std::size_t i = pos;
279 Если ( use_table )
281   Тело цикла — do
283     Объявляет — UCh ch = static_cast<UCh>( p_[ i ] );
285     Если ( !( ch >= 0 && ch < 256 && table[ ch ] ) )
285       Возвращает i
287     Операция — --i
281   Условие продолжения — ( i != npos )
291 Иначе
291   Если ( n >= 16 )
293     Тело цикла — do
295       Объявляет — Ch ch = p_[ i ];
297       Если ( std::char_traits<Ch>::find( s, n, ch ) == 0 )
297         Возвращает i
299       Операция — --i
293     Условие продолжения — ( i != npos )
303   Иначе
305     Тело цикла — do
307       Объявляет — Ch ch = p_[ i ];
309       Объявляет — bool r = false;
311       Цикл — for( std::size_t j = 0; j < n; ++j )
313         Если ( s[ j ] == ch )
315           Записывает в r значение true
316           Выходит из ближайшего цикла или switch — break;
320       Если ( !r )
320         Возвращает i
322       Операция — --i
305     Условие продолжения — ( i != npos )
327 Возвращает npos
```

<a id="sym-1634455"></a>

## boost::core::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 368 · function

```
BOOST_CONSTEXPR boost::core::basic_string_view::basic_string_view()
```

Границы Ctags · строки 368–370

```
369 Пустое тело функции.
```

<a id="sym-1634456"></a>

## boost::core::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 372 · function

```
BOOST_CONSTEXPR boost::core::basic_string_view::basic_string_view(Ch const * str)
```

Границы Ctags · строки 372–374

```
373 Пустое тело функции.
```

<a id="sym-1634457"></a>

## boost::core::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 376 · function

```
BOOST_CONSTEXPR boost::core::basic_string_view::basic_string_view(Ch const * str,size_type len)
```

Границы Ctags · строки 376–378

```
377 Пустое тело функции.
```

<a id="sym-1634458"></a>

## boost::core::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 380 · function

```
BOOST_CXX14_CONSTEXPR boost::core::basic_string_view::basic_string_view(Ch const * first,End last,typename boost::enable_if<boost::core::detail::is_same<End,Ch const * >,int>::type=0)
```

Передаёт управление BOOST_ASSERT с аргументами  last - first >= 0 . Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 380–384

```
383 Вызывает BOOST_ASSERT( last - first >= 0 )
```

<a id="sym-1634459"></a>

## boost::core::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 386 · function

```
boost::core::basic_string_view::basic_string_view(std::basic_string<Ch,std::char_traits<Ch>,A> const & str)
```

AST · строки 386–388

```
386 Инициализирует — : p_( str.data() ), n_( str.size() )
387 Пустое тело функции.
```

<a id="sym-1634460"></a>

## boost::core::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 392 · function

```
BOOST_CONSTEXPR boost::core::basic_string_view::basic_string_view(std::basic_string_view<Ch,std::char_traits<Ch>> const & str)
```

Границы Ctags · строки 392–394

```
393 Пустое тело функции.
```

<a id="sym-1634461"></a>

## boost::core::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 398 · function

```
boost::core::basic_string_view::basic_string_view(boost::basic_string_view<Ch2,std::char_traits<Ch2>> const & str,typename boost::enable_if<boost::core::detail::is_same<Ch,Ch2>,int>::type=0)
```

AST · строки 398–401

```
399 Инициализирует — : p_( str.data() ), n_( str.size() )
400 Пустое тело функции.
```

<a id="sym-1634462"></a>

## boost::core::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 406 · prototype

```
boost::core::basic_string_view::basic_string_view(std::nullptr_t)
```

Явное объявление · строки 406–406

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1634463"></a>

## boost::core::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 412 · prototype

```
boost::core::basic_string_view::basic_string_view(std::nullptr_t)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 591](symbols-1635.md#sym-1634488)

<a id="sym-1634464"></a>

## boost::core::basic_string_view::operator std::basic_string<Ch,std::char_traits<Ch>,A>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 423 · function

```
boost::core::basic_string_view::operator std::basic_string<Ch,std::char_traits<Ch>,A>() const
```

Границы Ctags · строки 423–426

```
425 Возвращает std::basic_string<Ch, std::char_traits<Ch>, A>( data(), size() )
```

<a id="sym-1634465"></a>

## boost::core::basic_string_view::operator std::basic_string_view<Ch2>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 431 · function

```
boost::core::basic_string_view::operator std::basic_string_view<Ch2>() const
```

Границы Ctags · строки 431–434

```
433 Возвращает std::basic_string_view<Ch>( data(), size() )
```

<a id="sym-1634466"></a>

## boost::core::basic_string_view::operator boost::basic_string_view<Ch2,typename boost::enable_if<boost::core::detail::is_same<Ch2,Ch>,std::char_traits<Ch>>::type>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 438 · function

```
boost::core::basic_string_view::operator boost::basic_string_view<Ch2,typename boost::enable_if<boost::core::detail::is_same<Ch2,Ch>,std::char_traits<Ch>>::type>() const
```

Границы Ctags · строки 438–442

```
441 Возвращает boost::basic_string_view< Ch, std::char_traits<Ch> >( data(), size() )
```

<a id="sym-1634467"></a>

## boost::core::basic_string_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 446 · function

```
BOOST_CONSTEXPR const_iterator boost::core::basic_string_view::begin() const
```

AST · строки 446–449

```
448 Возвращает p_
```

<a id="sym-1634468"></a>

## boost::core::basic_string_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 451 · function

```
BOOST_CONSTEXPR const_iterator boost::core::basic_string_view::end() const
```

AST · строки 451–454

```
453 Возвращает p_ + n_
```

<a id="sym-1634469"></a>

## boost::core::basic_string_view::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 456 · function

```
BOOST_CONSTEXPR const_iterator boost::core::basic_string_view::cbegin() const
```

AST · строки 456–459

```
458 Возвращает p_
```

<a id="sym-1634470"></a>

## boost::core::basic_string_view::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 461 · function

```
BOOST_CONSTEXPR const_iterator boost::core::basic_string_view::cend() const
```

AST · строки 461–464

```
463 Возвращает p_ + n_
```

<a id="sym-1634471"></a>

## boost::core::basic_string_view::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 466 · function

```
BOOST_CONSTEXPR const_reverse_iterator boost::core::basic_string_view::rbegin() const
```

AST · строки 466–469

```
468 Возвращает const_reverse_iterator( end() )
```

<a id="sym-1634472"></a>

## boost::core::basic_string_view::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 471 · function

```
BOOST_CONSTEXPR const_reverse_iterator boost::core::basic_string_view::rend() const
```

AST · строки 471–474

```
473 Возвращает const_reverse_iterator( begin() )
```

<a id="sym-1634473"></a>

## boost::core::basic_string_view::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 476 · function

```
BOOST_CONSTEXPR const_reverse_iterator boost::core::basic_string_view::crbegin() const
```

AST · строки 476–479

```
478 Возвращает const_reverse_iterator( end() )
```

<a id="sym-1634474"></a>

## boost::core::basic_string_view::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 481 · function

```
BOOST_CONSTEXPR const_reverse_iterator boost::core::basic_string_view::crend() const
```

AST · строки 481–484

```
483 Возвращает const_reverse_iterator( begin() )
```

<a id="sym-1634475"></a>

## boost::core::basic_string_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 488 · function

```
BOOST_CONSTEXPR size_type boost::core::basic_string_view::size() const
```

Границы Ctags · строки 488–491

```
490 Возвращает n_
```

<a id="sym-1634476"></a>

## boost::core::basic_string_view::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 493 · function

```
BOOST_CONSTEXPR size_type boost::core::basic_string_view::length() const
```

Границы Ctags · строки 493–496

```
495 Возвращает n_
```

<a id="sym-1634477"></a>

## boost::core::basic_string_view::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 498 · function

```
BOOST_CONSTEXPR size_type boost::core::basic_string_view::max_size() const
```

Границы Ctags · строки 498–501

```
500 Возвращает npos / sizeof( Ch )
```

<a id="sym-1634478"></a>

## boost::core::basic_string_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 503 · function

```
BOOST_CONSTEXPR bool boost::core::basic_string_view::empty() const
```

Результат определяет оператор == для левого операнда n_ и правого операнда 0.

Границы Ctags · строки 503–506

```
505 Возвращает n_ == 0
```

<a id="sym-1634479"></a>

## boost::core::basic_string_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 510 · function

```
BOOST_CXX14_CONSTEXPR const_reference boost::core::basic_string_view::operator [](size_type pos) const
```

AST · строки 510–514

```
512 Вызывает BOOST_ASSERT( pos < size() )
513 Возвращает p_[ pos ]
```

<a id="sym-1634480"></a>

## boost::core::basic_string_view::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 516 · function

```
BOOST_CXX14_CONSTEXPR const_reference boost::core::basic_string_view::at(size_type pos) const
```

AST · строки 516–524

```
518 Если ( pos >= size() )
520   Вызывает boost::throw_exception( std::out_of_range( "basic_string_view::at" ), BOOST_CURRENT_LOCATION )
523 Возвращает p_[ pos ]
```

<a id="sym-1634481"></a>

## boost::core::basic_string_view::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 526 · function

```
BOOST_CXX14_CONSTEXPR const_reference boost::core::basic_string_view::front() const
```

AST · строки 526–530

```
528 Вызывает BOOST_ASSERT( !empty() )
529 Возвращает p_[ 0 ]
```

<a id="sym-1634482"></a>

## boost::core::basic_string_view::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 532 · function

```
BOOST_CXX14_CONSTEXPR const_reference boost::core::basic_string_view::back() const
```

AST · строки 532–536

```
534 Вызывает BOOST_ASSERT( !empty() )
535 Возвращает p_[ n_ - 1 ]
```

<a id="sym-1634483"></a>

## boost::core::basic_string_view::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 538 · function

```
BOOST_CONSTEXPR const_pointer boost::core::basic_string_view::data() const
```

AST · строки 538–541

```
540 Возвращает p_
```

<a id="sym-1634484"></a>

## boost::core::basic_string_view::remove_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 545 · function

```
BOOST_CXX14_CONSTEXPR void boost::core::basic_string_view::remove_prefix(size_type n)
```

Границы Ctags · строки 545–551

```
547 Вызывает BOOST_ASSERT( n <= size() )
549 Обновляет p_ операцией += с n
550 Обновляет n_ операцией -= с n
```

<a id="sym-1634485"></a>

## boost::core::basic_string_view::remove_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 553 · function

```
BOOST_CXX14_CONSTEXPR void boost::core::basic_string_view::remove_suffix(size_type n)
```

Границы Ctags · строки 553–558

```
555 Вызывает BOOST_ASSERT( n <= size() )
557 Обновляет n_ операцией -= с n
```

<a id="sym-1634486"></a>

## boost::core::basic_string_view::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 560 · function

```
BOOST_CXX14_CONSTEXPR void boost::core::basic_string_view::swap(basic_string_view & s)
```

Границы Ctags · строки 560–564

```
562 Вызывает std::swap( p_, s.p_ )
563 Вызывает std::swap( n_, s.n_ )
```

<a id="sym-1634487"></a>

## boost::core::basic_string_view::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 568 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::copy(Ch * s,size_type n,size_type pos=0) const
```

AST · строки 568–580

```
570 Если ( pos > size() )
572   Вызывает boost::throw_exception( std::out_of_range( "basic_string_view::copy" ), BOOST_CURRENT_LOCATION )
575 Объявляет — std::size_t rlen = (std::min)( n, size() - pos );
577 Вызывает traits_type::copy( s, data() + pos, rlen )
579 Возвращает rlen
```

<a id="sym-1634488"></a>

## boost::core::basic_string_view::substr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 582 · function

```
BOOST_CXX14_CONSTEXPR basic_string_view boost::core::basic_string_view::substr(size_type pos=0,size_type n=npos) const
```

AST · строки 582–592

```
584 Если ( pos > size() )
586   Вызывает boost::throw_exception( std::out_of_range( "basic_string_view::substr" ), BOOST_CURRENT_LOCATION )
589 Объявляет — std::size_t rlen = (std::min)( n, size() - pos );
591 Возвращает basic_string_view( data() + pos, rlen )
```

<a id="sym-1634489"></a>

## boost::core::basic_string_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 596 · function

```
BOOST_CXX14_CONSTEXPR int boost::core::basic_string_view::compare(basic_string_view str) const
```

Границы Ctags · строки 596–607

```
598 Объявляет — std::size_t rlen = (std::min)( size(), str.size() );
600 Объявляет — int cmp = traits_type::compare( data(), str.data(), rlen );
602 Если ( cmp != 0 )
602   Возвращает cmp
604 Если ( size() == str.size() )
604   Возвращает 0
606 Возвращает size() < str.size()? -1: +1
```

<a id="sym-1634490"></a>

## boost::core::basic_string_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 609 · function

```
BOOST_CONSTEXPR int boost::core::basic_string_view::compare(size_type pos1,size_type n1,basic_string_view str) const
```

AST · строки 609–612

```
611 Возвращает substr( pos1, n1 ).compare( str )
```

<a id="sym-1634491"></a>

## boost::core::basic_string_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 614 · function

```
BOOST_CONSTEXPR int boost::core::basic_string_view::compare(size_type pos1,size_type n1,basic_string_view str,size_type pos2,size_type n2) const
```

AST · строки 614–617

```
616 Возвращает substr( pos1, n1 ).compare( str.substr( pos2, n2 ) )
```

<a id="sym-1634492"></a>

## boost::core::basic_string_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 619 · function

```
BOOST_CONSTEXPR int boost::core::basic_string_view::compare(Ch const * s) const
```

Границы Ctags · строки 619–622

```
621 Возвращает compare( basic_string_view( s ) )
```

<a id="sym-1634493"></a>

## boost::core::basic_string_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 624 · function

```
BOOST_CONSTEXPR int boost::core::basic_string_view::compare(size_type pos1,size_type n1,Ch const * s) const
```

AST · строки 624–627

```
626 Возвращает substr( pos1, n1 ).compare( basic_string_view( s ) )
```

<a id="sym-1634494"></a>

## boost::core::basic_string_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 629 · function

```
BOOST_CONSTEXPR int boost::core::basic_string_view::compare(size_type pos1,size_type n1,Ch const * s,size_type n2) const
```

AST · строки 629–632

```
631 Возвращает substr( pos1, n1 ).compare( basic_string_view( s, n2 ) )
```

<a id="sym-1634495"></a>

## boost::core::basic_string_view::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 636 · function

```
BOOST_CONSTEXPR bool boost::core::basic_string_view::starts_with(basic_string_view x) const
```

Границы Ctags · строки 636–639

```
638 Возвращает size() >= x.size() && traits_type::compare( data(), x.data(), x.size() ) == 0
```

<a id="sym-1634496"></a>

## boost::core::basic_string_view::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 641 · function

```
BOOST_CONSTEXPR bool boost::core::basic_string_view::starts_with(Ch x) const
```

Границы Ctags · строки 641–644

```
643 Возвращает !empty() && front() == x
```

<a id="sym-1634497"></a>

## boost::core::basic_string_view::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 646 · function

```
BOOST_CONSTEXPR bool boost::core::basic_string_view::starts_with(Ch const * x) const
```

Границы Ctags · строки 646–649

```
648 Возвращает starts_with( basic_string_view( x ) )
```

<a id="sym-1634498"></a>

## boost::core::basic_string_view::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 653 · function

```
BOOST_CONSTEXPR bool boost::core::basic_string_view::ends_with(basic_string_view x) const
```

Границы Ctags · строки 653–656

```
655 Возвращает size() >= x.size() && traits_type::compare( data() + size() - x.size(), x.data(), x.size() ) == 0
```

<a id="sym-1634499"></a>

## boost::core::basic_string_view::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 658 · function

```
BOOST_CONSTEXPR bool boost::core::basic_string_view::ends_with(Ch x) const
```

Границы Ctags · строки 658–661

```
660 Возвращает !empty() && back() == x
```

<a id="sym-1634500"></a>

## boost::core::basic_string_view::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 663 · function

```
BOOST_CONSTEXPR bool boost::core::basic_string_view::ends_with(Ch const * x) const
```

Границы Ctags · строки 663–666

```
665 Возвращает ends_with( basic_string_view( x ) )
```

<a id="sym-1634501"></a>

## boost::core::basic_string_view::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 670 · function

```
BOOST_CONSTEXPR size_type boost::core::basic_string_view::find(basic_string_view str,size_type pos=0) const
```

Границы Ctags · строки 670–673

```
672 Возвращает find( str.data(), pos, str.size() )
```

<a id="sym-1634502"></a>

## boost::core::basic_string_view::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 675 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find(Ch c,size_type pos=0) const
```

Границы Ctags · строки 675–682

```
677 Если ( pos >= size() )
677   Возвращает npos
679 Объявляет — Ch const* r = traits_type::find( data() + pos, size() - pos, c );
681 Возвращает r? static_cast<size_type>( r - data() ): npos
```

<a id="sym-1634503"></a>

## boost::core::basic_string_view::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 684 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find(Ch const * s,size_type pos,size_type n) const
```

Границы Ctags · строки 684–706

```
686 Если ( n == 1 )
686   Возвращает find( s[0], pos )
688 Если ( pos + n > size() )
688   Возвращает npos
689 Если ( n == 0 )
689   Возвращает pos
691 Объявляет — Ch const* p = data() + pos;
692 Объявляет — Ch const* last = data() + size() - n + 1;
694 Цикл — for( ;; )
696   Записывает в p значение traits_type::find( p, static_cast<size_type>( last - p ), s[0] )
698   Если ( p == 0 )
698     Выходит из ближайшего цикла или switch — break;
700   Если ( traits_type::compare( p + 1, s + 1, n - 1 ) == 0 )
700     Возвращает static_cast<size_type>( p - data() )
702   Операция — ++p
705 Возвращает npos
```

<a id="sym-1634504"></a>

## boost::core::basic_string_view::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 708 · function

```
BOOST_CONSTEXPR size_type boost::core::basic_string_view::find(Ch const * s,size_type pos=0) const
```

Границы Ctags · строки 708–711

```
710 Возвращает find( s, pos, traits_type::length( s ) )
```

<a id="sym-1634505"></a>

## boost::core::basic_string_view::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 715 · function

```
BOOST_CONSTEXPR size_type boost::core::basic_string_view::rfind(basic_string_view str,size_type pos=npos) const
```

Границы Ctags · строки 715–718

```
717 Возвращает rfind( str.data(), pos, str.size() )
```

<a id="sym-1634506"></a>

## boost::core::basic_string_view::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 720 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::rfind(Ch c,size_type pos=npos) const
```

Границы Ctags · строки 720–742

```
722 Объявляет — size_type n = size();
724 Если ( n == 0 )
726   Возвращает npos
729 Если ( pos > n - 1 )
731   Записывает в pos значение n - 1
734 Тело цикла — do
736   Если ( p_[ pos ] == c )
736     Возвращает pos
737   Операция — --pos
734 Условие продолжения — ( pos != npos )
741 Возвращает npos
```

<a id="sym-1634507"></a>

## boost::core::basic_string_view::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 744 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::rfind(Ch const * s,size_type pos,size_type n) const
```

Границы Ctags · строки 744–767

```
746 Если ( n > size() )
746   Возвращает npos
748 Если ( pos > size() - n )
750   Записывает в pos значение size() - n
753 Если ( n == 0 )
753   Возвращает pos
755 Цикл — for( ;; )
757   Объявляет — size_type xpos = rfind( s[0], pos );
759   Если ( xpos == npos )
759     Возвращает npos
761   Если ( traits_type::compare( data() + xpos, s, n ) == 0 )
761     Возвращает xpos
763   Если ( xpos == 0 )
763     Возвращает npos
765   Записывает в pos значение xpos - 1
```

<a id="sym-1634508"></a>

## boost::core::basic_string_view::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 769 · function

```
BOOST_CONSTEXPR size_type boost::core::basic_string_view::rfind(Ch const * s,size_type pos=npos) const
```

Границы Ctags · строки 769–772

```
771 Возвращает rfind( s, pos, traits_type::length( s ) )
```

<a id="sym-1634509"></a>

## boost::core::basic_string_view::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 776 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_first_of(basic_string_view str,size_type pos=0) const
```

Границы Ctags · строки 776–779

```
778 Возвращает find_first_of( str.data(), pos, str.size() )
```

<a id="sym-1634510"></a>

## boost::core::basic_string_view::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 781 · function

```
BOOST_CONSTEXPR size_type boost::core::basic_string_view::find_first_of(Ch c,size_type pos=0) const
```

Возвращает результат find с аргументами  c, pos . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 781–784

```
783 Возвращает find( c, pos )
```

<a id="sym-1634511"></a>

## boost::core::basic_string_view::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 786 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_first_of(Ch const * s,size_type pos,size_type n) const
```

Границы Ctags · строки 786–792

```
788 Если ( n == 0 || pos >= size() )
788   Возвращает npos
789 Если ( n == 1 )
789   Возвращает find( s[0], pos )
791 Возвращает detail::find_first_of( data(), size(), s, pos, n )
```

<a id="sym-1634512"></a>

## boost::core::basic_string_view::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 794 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_first_of(Ch const * s,size_type pos=0) const
```

Границы Ctags · строки 794–797

```
796 Возвращает find_first_of( s, pos, traits_type::length( s ) )
```

<a id="sym-1634513"></a>

## boost::core::basic_string_view::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 801 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_last_of(basic_string_view str,size_type pos=npos) const
```

Границы Ctags · строки 801–804

```
803 Возвращает find_last_of( str.data(), pos, str.size() )
```

<a id="sym-1634514"></a>

## boost::core::basic_string_view::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 806 · function

```
BOOST_CONSTEXPR size_type boost::core::basic_string_view::find_last_of(Ch c,size_type pos=npos) const
```

Возвращает результат rfind с аргументами  c, pos . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 806–809

```
808 Возвращает rfind( c, pos )
```

<a id="sym-1634515"></a>

## boost::core::basic_string_view::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 811 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_last_of(Ch const * s,size_type pos,size_type n) const
```

Границы Ctags · строки 811–831

```
813 Если ( n == 1 )
815   Возвращает rfind( s[0], pos )
818 Объявляет — size_type m = size();
820 Если ( m == 0 )
822   Возвращает npos
825 Если ( pos > m - 1 )
827   Записывает в pos значение m - 1
830 Возвращает detail::find_last_of( data(), s, pos, n )
```

<a id="sym-1634516"></a>

## boost::core::basic_string_view::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 833 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_last_of(Ch const * s,size_type pos=npos) const
```

Границы Ctags · строки 833–836

```
835 Возвращает find_last_of( s, pos, traits_type::length( s ) )
```

<a id="sym-1634517"></a>

## boost::core::basic_string_view::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 840 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_first_not_of(basic_string_view str,size_type pos=0) const
```

Границы Ctags · строки 840–843

```
842 Возвращает find_first_not_of( str.data(), pos, str.size() )
```

<a id="sym-1634518"></a>

## boost::core::basic_string_view::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 845 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_first_not_of(Ch c,size_type pos=0) const
```

Границы Ctags · строки 845–853

```
847 Цикл — for( std::size_t i = pos; i < n_; ++i )
849   Если ( p_[ i ] != c )
849     Возвращает i
852 Возвращает npos
```

<a id="sym-1634519"></a>

## boost::core::basic_string_view::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 855 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_first_not_of(Ch const * s,size_type pos,size_type n) const
```

Границы Ctags · строки 855–861

```
857 Если ( pos >= size() )
857   Возвращает npos
858 Если ( n == 1 )
858   Возвращает find_first_not_of( s[0], pos )
860 Возвращает detail::find_first_not_of( data(), size(), s, pos, n )
```

<a id="sym-1634520"></a>

## boost::core::basic_string_view::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 863 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_first_not_of(Ch const * s,size_type pos=0) const
```

Границы Ctags · строки 863–866

```
865 Возвращает find_first_not_of( s, pos, traits_type::length( s ) )
```

<a id="sym-1634521"></a>

## boost::core::basic_string_view::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 870 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_last_not_of(basic_string_view str,size_type pos=npos) const
```

Границы Ctags · строки 870–873

```
872 Возвращает find_last_not_of( str.data(), pos, str.size() )
```

<a id="sym-1634522"></a>

## boost::core::basic_string_view::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 875 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_last_not_of(Ch c,size_type pos=npos) const
```

Границы Ctags · строки 875–897

```
877 Объявляет — size_type m = size();
879 Если ( m == 0 )
881   Возвращает npos
884 Если ( pos > m - 1 )
886   Записывает в pos значение m - 1
889 Тело цикла — do
891   Если ( p_[ pos ] != c )
891     Возвращает pos
892   Операция — --pos
889 Условие продолжения — ( pos != npos )
896 Возвращает npos
```

<a id="sym-1634523"></a>

## boost::core::basic_string_view::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 899 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_last_not_of(Ch const * s,size_type pos,size_type n) const
```

Границы Ctags · строки 899–919

```
901 Если ( n == 1 )
903   Возвращает find_last_not_of( s[0], pos )
906 Объявляет — size_type m = size();
908 Если ( m == 0 )
910   Возвращает npos
913 Если ( pos > m - 1 )
915   Записывает в pos значение m - 1
918 Возвращает detail::find_last_not_of( data(), s, pos, n )
```

<a id="sym-1634524"></a>

## boost::core::basic_string_view::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 921 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::core::basic_string_view::find_last_not_of(Ch const * s,size_type pos=npos) const
```

Границы Ctags · строки 921–924

```
923 Возвращает find_last_not_of( s, pos, traits_type::length( s ) )
```

<a id="sym-1634525"></a>

## boost::core::basic_string_view::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 928 · function

```
BOOST_CONSTEXPR bool boost::core::basic_string_view::contains(basic_string_view sv) const
```

Границы Ctags · строки 928–931

```
930 Возвращает find( sv ) != npos
```

<a id="sym-1634526"></a>

## boost::core::basic_string_view::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 933 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::basic_string_view::contains(Ch c) const
```

Границы Ctags · строки 933–951

```
935 Объявляет — Ch const* p = data();
936 Объявляет — size_type n = size();
938 Если ( n >= 16 )
940   Возвращает traits_type::find( p, n, c ) != 0
942 Иначе
944   Цикл — for( size_type i = 0; i < n; ++i )
946     Если ( p[ i ] == c )
946       Возвращает true
949   Возвращает false
```

<a id="sym-1634527"></a>

## boost::core::basic_string_view::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 953 · function

```
BOOST_CONSTEXPR bool boost::core::basic_string_view::contains(Ch const * s) const
```

Границы Ctags · строки 953–956

```
955 Возвращает find( s ) != npos
```

<a id="sym-1634528"></a>

## boost::core::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 960 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator ==(basic_string_view sv1,basic_string_view sv2)
```

Границы Ctags · строки 960–963

```
962 Возвращает sv1.size() == sv2.size() && traits_type::compare( sv1.data(), sv2.data(), sv1.size() ) == 0
```

<a id="sym-1634529"></a>

## boost::core::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 965 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator !=(basic_string_view sv1,basic_string_view sv2)
```

Границы Ctags · строки 965–968

```
967 Возвращает !( sv1 == sv2 )
```

<a id="sym-1634530"></a>

## boost::core::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 970 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <(basic_string_view sv1,basic_string_view sv2)
```

Границы Ctags · строки 970–973

```
972 Возвращает sv1.compare( sv2 ) < 0
```

<a id="sym-1634531"></a>

## boost::core::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 975 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <=(basic_string_view sv1,basic_string_view sv2)
```

Границы Ctags · строки 975–978

```
977 Возвращает sv1.compare( sv2 ) <= 0
```

<a id="sym-1634532"></a>

## boost::core::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 980 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >(basic_string_view sv1,basic_string_view sv2)
```

Границы Ctags · строки 980–983

```
982 Возвращает sv1.compare( sv2 ) > 0
```

<a id="sym-1634533"></a>

## boost::core::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 985 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >=(basic_string_view sv1,basic_string_view sv2)
```

Границы Ctags · строки 985–988

```
987 Возвращает sv1.compare( sv2 ) >= 0
```

<a id="sym-1634534"></a>

## boost::core::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 996 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator ==(basic_string_view sv1,std::basic_string_view<Ch> sv2)
```

Границы Ctags · строки 996–999

```
998 Возвращает sv1.size() == sv2.size() && traits_type::compare( sv1.data(), sv2.data(), sv1.size() ) == 0
```

<a id="sym-1634535"></a>

## boost::core::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1001 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator ==(std::basic_string_view<Ch> sv1,basic_string_view sv2)
```

Границы Ctags · строки 1001–1004

```
1003 Возвращает sv1.size() == sv2.size() && traits_type::compare( sv1.data(), sv2.data(), sv1.size() ) == 0
```

<a id="sym-1634536"></a>

## boost::core::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1006 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator !=(basic_string_view sv1,std::basic_string_view<Ch> sv2)
```

Границы Ctags · строки 1006–1009

```
1008 Возвращает !( sv1 == sv2 )
```

<a id="sym-1634537"></a>

## boost::core::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1011 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator !=(std::basic_string_view<Ch> sv1,basic_string_view sv2)
```

Границы Ctags · строки 1011–1014

```
1013 Возвращает !( sv1 == sv2 )
```

<a id="sym-1634538"></a>

## boost::core::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1016 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <(basic_string_view sv1,std::basic_string_view<Ch> sv2)
```

Границы Ctags · строки 1016–1019

```
1018 Возвращает sv1.compare( sv2 ) < 0
```

<a id="sym-1634539"></a>

## boost::core::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1021 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <(std::basic_string_view<Ch> sv1,basic_string_view sv2)
```

Границы Ctags · строки 1021–1024

```
1023 Возвращает sv1.compare( sv2 ) < 0
```

<a id="sym-1634540"></a>

## boost::core::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1026 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <=(basic_string_view sv1,std::basic_string_view<Ch> sv2)
```

Границы Ctags · строки 1026–1029

```
1028 Возвращает sv1.compare( sv2 ) <= 0
```

<a id="sym-1634541"></a>

## boost::core::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1031 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <=(std::basic_string_view<Ch> sv1,basic_string_view sv2)
```

Границы Ctags · строки 1031–1034

```
1033 Возвращает sv1.compare( sv2 ) <= 0
```

<a id="sym-1634542"></a>

## boost::core::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1036 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >(basic_string_view sv1,std::basic_string_view<Ch> sv2)
```

Границы Ctags · строки 1036–1039

```
1038 Возвращает sv1.compare( sv2 ) > 0
```

<a id="sym-1634543"></a>

## boost::core::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1041 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >(std::basic_string_view<Ch> sv1,basic_string_view sv2)
```

Границы Ctags · строки 1041–1044

```
1043 Возвращает sv1.compare( sv2 ) > 0
```

<a id="sym-1634544"></a>

## boost::core::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1046 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >=(basic_string_view sv1,std::basic_string_view<Ch> sv2)
```

Границы Ctags · строки 1046–1049

```
1048 Возвращает sv1.compare( sv2 ) >= 0
```

<a id="sym-1634545"></a>

## boost::core::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1051 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >=(std::basic_string_view<Ch> sv1,basic_string_view sv2)
```

Границы Ctags · строки 1051–1054

```
1053 Возвращает sv1.compare( sv2 ) >= 0
```

<a id="sym-1634546"></a>

## boost::core::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1058 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator ==(basic_string_view sv1,Ch const * sv2)
```

Границы Ctags · строки 1058–1061

```
1060 Возвращает sv1 == basic_string_view( sv2 )
```

<a id="sym-1634547"></a>

## boost::core::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1063 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator ==(Ch const * sv1,basic_string_view sv2)
```

Границы Ctags · строки 1063–1066

```
1065 Возвращает basic_string_view( sv1 ) == sv2
```

<a id="sym-1634548"></a>

## boost::core::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1068 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator !=(basic_string_view sv1,Ch const * sv2)
```

Границы Ctags · строки 1068–1071

```
1070 Возвращает !( sv1 == sv2 )
```

<a id="sym-1634549"></a>

## boost::core::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1073 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator !=(Ch const * sv1,basic_string_view sv2)
```

Границы Ctags · строки 1073–1076

```
1075 Возвращает !( sv1 == sv2 )
```

<a id="sym-1634550"></a>

## boost::core::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1078 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <(basic_string_view sv1,Ch const * sv2)
```

Границы Ctags · строки 1078–1081

```
1080 Возвращает sv1.compare( sv2 ) < 0
```

<a id="sym-1634551"></a>

## boost::core::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1083 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <(Ch const * sv1,basic_string_view sv2)
```

Границы Ctags · строки 1083–1086

```
1085 Возвращает sv2.compare( sv1 ) > 0
```

<a id="sym-1634552"></a>

## boost::core::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1088 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <=(basic_string_view sv1,Ch const * sv2)
```

Границы Ctags · строки 1088–1091

```
1090 Возвращает sv1.compare( sv2 ) <= 0
```

<a id="sym-1634553"></a>

## boost::core::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1093 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <=(Ch const * sv1,basic_string_view sv2)
```

Границы Ctags · строки 1093–1096

```
1095 Возвращает sv2.compare( sv1 ) >= 0
```

<a id="sym-1634554"></a>

## boost::core::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1098 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >(basic_string_view sv1,Ch const * sv2)
```

Границы Ctags · строки 1098–1101

```
1100 Возвращает sv1.compare( sv2 ) > 0
```

<a id="sym-1634555"></a>

## boost::core::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1103 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >(Ch const * sv1,basic_string_view sv2)
```

Границы Ctags · строки 1103–1106

```
1105 Возвращает sv2.compare( sv1 ) < 0
```

<a id="sym-1634556"></a>

## boost::core::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1108 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >=(basic_string_view sv1,Ch const * sv2)
```

Границы Ctags · строки 1108–1111

```
1110 Возвращает sv1.compare( sv2 ) >= 0
```

<a id="sym-1634557"></a>

## boost::core::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1113 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >=(Ch const * sv1,basic_string_view sv2)
```

Границы Ctags · строки 1113–1116

```
1115 Возвращает sv2.compare( sv1 ) <= 0
```

<a id="sym-1634558"></a>

## boost::core::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1120 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator ==(basic_string_view sv1,std::basic_string<Ch,std::char_traits<Ch>,A> const & sv2)
```

Границы Ctags · строки 1120–1123

```
1122 Возвращает sv1.size() == sv2.size() && traits_type::compare( sv1.data(), sv2.data(), sv1.size() ) == 0
```

<a id="sym-1634559"></a>

## boost::core::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1125 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator ==(std::basic_string<Ch,std::char_traits<Ch>,A> const & sv1,basic_string_view sv2)
```

Границы Ctags · строки 1125–1128

```
1127 Возвращает sv1.size() == sv2.size() && traits_type::compare( sv1.data(), sv2.data(), sv1.size() ) == 0
```

<a id="sym-1634560"></a>

## boost::core::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1130 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator !=(basic_string_view sv1,std::basic_string<Ch,std::char_traits<Ch>,A> const & sv2)
```

Границы Ctags · строки 1130–1133

```
1132 Возвращает !( sv1 == sv2 )
```

<a id="sym-1634561"></a>

## boost::core::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1135 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator !=(std::basic_string<Ch,std::char_traits<Ch>,A> const & sv1,basic_string_view sv2)
```

Границы Ctags · строки 1135–1138

```
1137 Возвращает !( sv1 == sv2 )
```

<a id="sym-1634562"></a>

## boost::core::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1140 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <(basic_string_view sv1,std::basic_string<Ch,std::char_traits<Ch>,A> const & sv2)
```

Границы Ctags · строки 1140–1143

```
1142 Возвращает sv1.compare( sv2 ) < 0
```

<a id="sym-1634563"></a>

## boost::core::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1145 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <(std::basic_string<Ch,std::char_traits<Ch>,A> const & sv1,basic_string_view sv2)
```

Границы Ctags · строки 1145–1148

```
1147 Возвращает sv2.compare( sv1 ) > 0
```

<a id="sym-1634564"></a>

## boost::core::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1150 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <=(basic_string_view sv1,std::basic_string<Ch,std::char_traits<Ch>,A> const & sv2)
```

Границы Ctags · строки 1150–1153

```
1152 Возвращает sv1.compare( sv2 ) <= 0
```

<a id="sym-1634565"></a>

## boost::core::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1155 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator <=(std::basic_string<Ch,std::char_traits<Ch>,A> const & sv1,basic_string_view sv2)
```

Границы Ctags · строки 1155–1158

```
1157 Возвращает sv2.compare( sv1 ) >= 0
```

<a id="sym-1634566"></a>

## boost::core::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1160 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >(basic_string_view sv1,std::basic_string<Ch,std::char_traits<Ch>,A> const & sv2)
```

Границы Ctags · строки 1160–1163

```
1162 Возвращает sv1.compare( sv2 ) > 0
```

<a id="sym-1634567"></a>

## boost::core::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1165 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >(std::basic_string<Ch,std::char_traits<Ch>,A> const & sv1,basic_string_view sv2)
```

Границы Ctags · строки 1165–1168

```
1167 Возвращает sv2.compare( sv1 ) < 0
```

<a id="sym-1634568"></a>

## boost::core::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1170 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >=(basic_string_view sv1,std::basic_string<Ch,std::char_traits<Ch>,A> const & sv2)
```

Границы Ctags · строки 1170–1173

```
1172 Возвращает sv1.compare( sv2 ) >= 0
```

<a id="sym-1634569"></a>

## boost::core::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1175 · function

```
BOOST_CXX14_CONSTEXPR bool boost::core::operator >=(std::basic_string<Ch,std::char_traits<Ch>,A> const & sv1,basic_string_view sv2)
```

Границы Ctags · строки 1175–1178

```
1177 Возвращает sv2.compare( sv1 ) <= 0
```

<a id="sym-1634570"></a>

## boost::core::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/detail/string_view.hpp, строка 1185 · function

```
std::basic_ostream<Ch> & boost::core::operator <<(std::basic_ostream<Ch> & os,basic_string_view<Ch> str)
```

Границы Ctags · строки 1185–1213

```
1187 Объявляет — Ch const* p = str.data();
1188 Объявляет — std::streamsize n = static_cast<std::streamsize>( str.size() );
1190 Объявляет — std::streamsize m = os.width();
1192 Если ( n >= m )
1194   Вызывает os.write( p, n )
1196 Иначе
1196   Если ( ( os.flags() & std::ios_base::adjustfield ) == std::ios_base::left )
1198     Вызывает os.write( p, n )
1200     Вызывает os.width( m - n )
1201     Операция — os << ""
1203   Иначе
1205     Вызывает os.width( m - n )
1206     Операция — os << ""
1208     Вызывает os.write( p, n )
1211 Вызывает os.width( 0 )
1212 Возвращает os
```

<a id="sym-1634571"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 57 · prototype

```
boost::empty_::empty_value::empty_value()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1634572"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 59 · function

```
BOOST_CONSTEXPR boost::empty_::empty_value::empty_value()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1634573"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 62 · function

```
BOOST_CONSTEXPR boost::empty_::empty_value::empty_value(boost::empty_init_t)
```

Границы Ctags · строки 62–63

```
63 Пустое тело функции.
```

<a id="sym-1634574"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 68 · function

```
BOOST_CONSTEXPR boost::empty_::empty_value::empty_value(boost::empty_init_t,U && value,Args &&...args)
```

Границы Ctags · строки 68–69

```
69 Пустое тело функции.
```

<a id="sym-1634575"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 72 · function

```
BOOST_CONSTEXPR boost::empty_::empty_value::empty_value(boost::empty_init_t,U && value)
```

Границы Ctags · строки 72–73

```
73 Пустое тело функции.
```

<a id="sym-1634576"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 77 · function

```
BOOST_CONSTEXPR boost::empty_::empty_value::empty_value(boost::empty_init_t,const U & value)
```

Границы Ctags · строки 77–78

```
78 Пустое тело функции.
```

<a id="sym-1634577"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 81 · function

```
BOOST_CONSTEXPR boost::empty_::empty_value::empty_value(boost::empty_init_t,U & value)
```

Границы Ctags · строки 81–82

```
82 Пустое тело функции.
```

<a id="sym-1634578"></a>

## boost::empty_::empty_value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 85 · function

```
BOOST_CONSTEXPR const T & boost::empty_::empty_value::get() const
```

Границы Ctags · строки 85–87

```
86 Возвращает value_
```

<a id="sym-1634579"></a>

## boost::empty_::empty_value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 89 · function

```
BOOST_CXX14_CONSTEXPR T & boost::empty_::empty_value::get()
```

Границы Ctags · строки 89–91

```
90 Возвращает value_
```

<a id="sym-1634580"></a>

## boost::empty_::detail::empty_value_base::empty_value_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 110 · prototype

```
boost::empty_::detail::empty_value_base::empty_value_base()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1634581"></a>

## boost::empty_::detail::empty_value_base::empty_value_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 118 · function

```
BOOST_CONSTEXPR boost::empty_::detail::empty_value_base::empty_value_base(U && value,Args &&...args)
```

Границы Ctags · строки 118–119

```
119 Пустое тело функции.
```

<a id="sym-1634582"></a>

## boost::empty_::detail::empty_value_base::empty_value_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 122 · function

```
BOOST_CONSTEXPR boost::empty_::detail::empty_value_base::empty_value_base(U && value)
```

Границы Ctags · строки 122–123

```
123 Пустое тело функции.
```

<a id="sym-1634583"></a>

## boost::empty_::detail::empty_value_base::empty_value_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 127 · function

```
BOOST_CONSTEXPR boost::empty_::detail::empty_value_base::empty_value_base(const U & value)
```

Границы Ctags · строки 127–128

```
128 Пустое тело функции.
```

<a id="sym-1634584"></a>

## boost::empty_::detail::empty_value_base::empty_value_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 131 · function

```
BOOST_CONSTEXPR boost::empty_::detail::empty_value_base::empty_value_base(U & value)
```

Границы Ctags · строки 131–132

```
132 Пустое тело функции.
```

<a id="sym-1634585"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 153 · prototype

```
boost::empty_::empty_value::empty_value()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1634586"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 155 · function

```
BOOST_CONSTEXPR boost::empty_::empty_value::empty_value()
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1634587"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 158 · function

```
BOOST_CONSTEXPR boost::empty_::empty_value::empty_value(boost::empty_init_t)
```

Границы Ctags · строки 158–159

```
159 Пустое тело функции.
```

<a id="sym-1634588"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 164 · function

```
BOOST_CONSTEXPR boost::empty_::empty_value::empty_value(boost::empty_init_t,U && value,Args &&...args)
```

Границы Ctags · строки 164–165

```
165 Пустое тело функции.
```

<a id="sym-1634589"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 168 · function

```
BOOST_CONSTEXPR boost::empty_::empty_value::empty_value(boost::empty_init_t,U && value)
```

Границы Ctags · строки 168–169

```
169 Пустое тело функции.
```

<a id="sym-1634590"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 173 · function

```
BOOST_CONSTEXPR boost::empty_::empty_value::empty_value(boost::empty_init_t,const U & value)
```

Границы Ctags · строки 173–174

```
174 Пустое тело функции.
```

<a id="sym-1634591"></a>

## boost::empty_::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 177 · function

```
BOOST_CONSTEXPR boost::empty_::empty_value::empty_value(boost::empty_init_t,U & value)
```

Границы Ctags · строки 177–178

```
178 Пустое тело функции.
```

<a id="sym-1634592"></a>

## boost::empty_::empty_value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 181 · function

```
BOOST_CONSTEXPR const T & boost::empty_::empty_value::get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 181–183

```
182 Возвращает *this
```

<a id="sym-1634593"></a>

## boost::empty_::empty_value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/empty_value.hpp, строка 185 · function

```
BOOST_CXX14_CONSTEXPR T & boost::empty_::empty_value::get()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 185–187

```
186 Возвращает *this
```

<a id="sym-1634594"></a>

## boost::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/exchange.hpp, строка 21 · function

```
T boost::exchange(T & t,const U & u)
```

AST · строки 21–26

```
23 Объявляет — T v = t;
24 Записывает в t значение u
25 Возвращает v
```

<a id="sym-1634595"></a>

## boost::detail::unspecified_bool::true_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/explicit_operator_bool.hpp, строка 98 · function

```
void boost::detail::unspecified_bool::true_value(OPERATORS_NOT_ALLOWED *)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1634596"></a>

## boost::fclose_deleter_ns::fclose_deleter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/fclose_deleter.hpp, строка 40 · function

```
void boost::fclose_deleter_ns::fclose_deleter::operator () (std::FILE * p) const
```

AST · строки 40–44

```
42 Если (BOOST_LIKELY(!!p))
43   Вызывает std::fclose(p)
```

<a id="sym-1634597"></a>

## boost::first_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/first_scalar.hpp, строка 31 · function

```
BOOST_CONSTEXPR T * boost::first_scalar(T * p)
```

AST · строки 31–34

```
33 Возвращает p
```

<a id="sym-1634598"></a>

## boost::first_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/first_scalar.hpp, строка 38 · function

```
BOOST_CONSTEXPR typename detail::make_scalar<T>::type * boost::first_scalar(T (* p)[N])
```

Границы Ctags · строки 38–41

```
40 Возвращает boost::first_scalar(&(*p)[0])
```

<a id="sym-1634599"></a>

## boost::core::functor_ns::functor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/functor.hpp, строка 29 · function

```
auto boost::core::functor_ns::functor::operator () (Args &&...args) const
```

AST · строки 29–32

```
31 Возвращает Function(static_cast< Args&& >(args)...)
```

<a id="sym-1634600"></a>

## boost::identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/identity.hpp, строка 23 · function

```
BOOST_CONSTEXPR T && boost::identity::operator ()(T && value) const
```

Границы Ctags · строки 23–25

```
24 Возвращает std::forward<T>(value)
```

<a id="sym-1634601"></a>

## boost::identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/identity.hpp, строка 28 · function

```
BOOST_CONSTEXPR const T & boost::identity::operator ()(const T & value) const
```

Границы Ctags · строки 28–30

```
29 Возвращает value
```

<a id="sym-1634602"></a>

## boost::identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/identity.hpp, строка 33 · function

```
BOOST_CONSTEXPR T & boost::identity::operator ()(T & value) const
```

Границы Ctags · строки 33–35

```
34 Возвращает value
```

<a id="sym-1634603"></a>

## boost::ignore_unused

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ignore_unused.hpp, строка 19 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::ignore_unused(Ts &&...)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-1634604"></a>

## boost::ignore_unused

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ignore_unused.hpp, строка 31 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::ignore_unused()
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-1634605"></a>

## boost_swap_impl::invoke_swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/invoke_swap.hpp, строка 58 · function

```
BOOST_GPU_ENABLED void boost_swap_impl::invoke_swap_impl(T & left,T & right)
```

Передаёт управление swap с аргументами left, right. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 58–61

```
60 Вызывает swap(left, right)
```

<a id="sym-1634606"></a>

## boost_swap_impl::invoke_swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/invoke_swap.hpp, строка 65 · function

```
BOOST_GPU_ENABLED void boost_swap_impl::invoke_swap_impl(T (& left)[N],T (& right)[N])
```

Границы Ctags · строки 65–72

```
68 Цикл — for (std::size_t i = 0; i < N; ++i)
70   Вызывает ::boost_swap_impl::invoke_swap_impl(left[i], right[i])
```

<a id="sym-1634607"></a>

## boost::core::invoke_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/invoke_swap.hpp, строка 82 · function

```
BOOST_GPU_ENABLED typename enable_if_c<!::boost_swap_impl::is_const<T>::value>::type boost::core::invoke_swap(T & left,T & right)
```

Границы Ctags · строки 82–86

```
85 Вызывает ::boost_swap_impl::invoke_swap_impl(left, right)
```

<a id="sym-1634608"></a>

## boost::core::launder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/launder.hpp, строка 45 · function

```
T * boost::core::launder(T * p)
```

Возвращает результат __builtin_launder с аргументами  p . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает __builtin_launder( p )
```

<a id="sym-1634609"></a>

## boost::detail::test_result::test_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 52 · function

```
boost::detail::test_result::test_result()
```

AST · строки 52–55

```
52 Инициализирует — : report_( false ), errors_( 0 )
54 Вызывает core::detail::lwt_unattended()
```

<a id="sym-1634610"></a>

## boost::detail::test_result::~test_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 57 · function

```
boost::detail::test_result::~test_result()
```

AST · строки 57–64

```
59 Если ( !report_ )
61   Операция — BOOST_LIGHTWEIGHT_TEST_OSTREAM << "main() should return report_errors()" << std::endl
62   Вызывает std::abort()
```

<a id="sym-1634611"></a>

## boost::detail::test_result::errors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 66 · function

```
int & boost::detail::test_result::errors()
```

Границы Ctags · строки 66–69

```
68 Возвращает errors_
```

<a id="sym-1634612"></a>

## boost::detail::test_result::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 71 · function

```
void boost::detail::test_result::done()
```

Выполняет присваивание report_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в report_ значение true
```

<a id="sym-1634613"></a>

## boost::detail::test_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 82 · function

```
test_result & boost::detail::test_results()
```

Границы Ctags · строки 82–86

```
84 Объявляет — static test_result instance;
85 Возвращает instance
```

<a id="sym-1634614"></a>

## boost::detail::test_errors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 88 · function

```
int & boost::detail::test_errors()
```

Границы Ctags · строки 88–91

```
90 Возвращает test_results().errors()
```

<a id="sym-1634615"></a>

## boost::detail::test_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 93 · function

```
bool boost::detail::test_impl(char const * expr,char const * file,int line,char const * function,bool v)
```

AST · строки 93–108

```
95 Если ( v )
97   Вызывает test_results()
98   Возвращает true
100 Иначе
102   Операция — BOOST_LIGHTWEIGHT_TEST_OSTREAM << file << "(" << line << "): test '" << expr << "' failed in function '" << function << "'" << std::endl
105   Операция — ++test_results().errors()
106   Возвращает false
```

<a id="sym-1634616"></a>

## boost::detail::error_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 110 · function

```
void boost::detail::error_impl(char const * msg,char const * file,int line,char const * function)
```

AST · строки 110–116

```
112 Операция — BOOST_LIGHTWEIGHT_TEST_OSTREAM << file << "(" << line << "): " << msg << " in function '" << function << "'" << std::endl
115 Операция — ++test_results().errors()
```

<a id="sym-1634617"></a>

## boost::detail::throw_failed_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 118 · function

```
void boost::detail::throw_failed_impl(const char * expr,char const * excep,char const * file,int line,char const * function)
```

AST · строки 118–124

```
120 Операция — BOOST_LIGHTWEIGHT_TEST_OSTREAM << file << "(" << line << "): expression '" << expr << "' did not throw exception '" << excep << "' in function '" << function << "'" << std::endl
123 Операция — ++test_results().errors()
```

<a id="sym-1634618"></a>

## boost::detail::no_throw_failed_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 126 · function

```
void boost::detail::no_throw_failed_impl(const char * expr,const char * file,int line,const char * function)
```

AST · строки 126–132

```
128 Операция — BOOST_LIGHTWEIGHT_TEST_OSTREAM << file << "(" << line << "): expression '" << expr << "' threw an exception in function '" << function << "'" << std::endl
131 Операция — ++test_results().errors()
```

<a id="sym-1634619"></a>

## boost::detail::no_throw_failed_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 134 · function

```
void boost::detail::no_throw_failed_impl(const char * expr,const char * what,const char * file,int line,const char * function)
```

AST · строки 134–140

```
136 Операция — BOOST_LIGHTWEIGHT_TEST_OSTREAM << file << "(" << line << "): expression '" << expr << "' threw an exception in function '" << function << "': " << what << std::endl
139 Операция — ++test_results().errors()
```

<a id="sym-1634620"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 160 · function

```
const T & boost::detail::test_output_impl(const T & v)
```

Границы Ctags · строки 160–160

```
160 Возвращает v
```

<a id="sym-1634621"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 161 · function

```
const void * boost::detail::test_output_impl(const char * v)
```

AST · строки 161–161

```
161 Возвращает v
```

<a id="sym-1634622"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 162 · function

```
const void * boost::detail::test_output_impl(const unsigned char * v)
```

AST · строки 162–162

```
162 Возвращает v
```

<a id="sym-1634623"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 163 · function

```
const void * boost::detail::test_output_impl(const signed char * v)
```

AST · строки 163–163

```
163 Возвращает v
```

<a id="sym-1634624"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 164 · function

```
const void * boost::detail::test_output_impl(char * v)
```

AST · строки 164–164

```
164 Возвращает v
```

<a id="sym-1634625"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 165 · function

```
const void * boost::detail::test_output_impl(unsigned char * v)
```

AST · строки 165–165

```
165 Возвращает v
```

<a id="sym-1634626"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 166 · function

```
const void * boost::detail::test_output_impl(signed char * v)
```

AST · строки 166–166

```
166 Возвращает v
```

<a id="sym-1634627"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 167 · function

```
const void * boost::detail::test_output_impl(T volatile * v)
```

AST · строки 167–167

```
167 Возвращает const_cast<T*>(v)
```

<a id="sym-1634628"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 170 · function

```
const void * boost::detail::test_output_impl(std::nullptr_t)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 170–170

```
170 Возвращает nullptr
```

<a id="sym-1634629"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 175 · function

```
int boost::detail::test_output_impl(signed char const & v)
```

AST · строки 175–175

```
175 Возвращает v
```

<a id="sym-1634630"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 176 · function

```
unsigned boost::detail::test_output_impl(unsigned char const & v)
```

AST · строки 176–176

```
176 Возвращает v
```

<a id="sym-1634631"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 184 · function

```
lwt_long_type<(static_cast<wchar_t> (-1)<static_cast<wchar_t> (0))>::type boost::detail::test_output_impl(wchar_t const & v)
```

AST · строки 184–184

```
184 Возвращает v
```

<a id="sym-1634632"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 187 · function

```
unsigned long boost::detail::test_output_impl(char16_t const & v)
```

AST · строки 187–187

```
187 Возвращает v
```

<a id="sym-1634633"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 191 · function

```
unsigned long boost::detail::test_output_impl(char32_t const & v)
```

AST · строки 191–191

```
191 Возвращает v
```

<a id="sym-1634634"></a>

## boost::detail::test_output_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 194 · function

```
std::string boost::detail::test_output_impl(char const & v)
```

AST · строки 194–211

```
196 Если ( std::isprint( static_cast<unsigned char>( v ) ) )
198   Возвращает std::string( 1, v )
200 Иначе
202   Объявляет — static const char char_table[16] = { '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F' };
203   Объявляет — char buffer[ 4 ];
204   Записывает в buffer[ 0 ] значение '\\'
205   Записывает в buffer[ 1 ] значение 'x'
206   Записывает в buffer[ 2 ] значение char_table[ (static_cast<unsigned char>( v ) >> 4u) & 0x0f ]
207   Записывает в buffer[ 3 ] значение char_table[ static_cast<unsigned char>( v ) & 0x0f ]
209   Возвращает std::string( buffer, 4u )
```

<a id="sym-1634635"></a>

## boost::detail::lw_test_eq::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 218 · function

```
bool boost::detail::lw_test_eq::operator ()(const T & t,const U & u) const
```

Результат определяет оператор == для левого операнда t и правого операнда u.

AST · строки 218–218

```
218 Возвращает t == u
```

<a id="sym-1634636"></a>

## boost::detail::lw_test_ne::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 224 · function

```
bool boost::detail::lw_test_ne::operator ()(const T & t,const U & u) const
```

Результат определяет оператор != для левого операнда t и правого операнда u.

AST · строки 224–224

```
224 Возвращает t != u
```

<a id="sym-1634637"></a>

## boost::detail::lw_test_lt::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 230 · function

```
bool boost::detail::lw_test_lt::operator ()(const T & t,const U & u) const
```

Результат определяет оператор < для левого операнда t и правого операнда u.

AST · строки 230–230

```
230 Возвращает t < u
```

<a id="sym-1634638"></a>

## boost::detail::lw_test_le::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 236 · function

```
bool boost::detail::lw_test_le::operator ()(const T & t,const U & u) const
```

Результат определяет оператор <= для левого операнда t и правого операнда u.

AST · строки 236–236

```
236 Возвращает t <= u
```

<a id="sym-1634639"></a>

## boost::detail::lw_test_gt::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 242 · function

```
bool boost::detail::lw_test_gt::operator ()(const T & t,const U & u) const
```

Результат определяет оператор > для левого операнда t и правого операнда u.

AST · строки 242–242

```
242 Возвращает t > u
```

<a id="sym-1634640"></a>

## boost::detail::lw_test_ge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 248 · function

```
bool boost::detail::lw_test_ge::operator ()(const T & t,const U & u) const
```

Результат определяет оператор >= для левого операнда t и правого операнда u.

AST · строки 248–248

```
248 Возвращает t >= u
```

<a id="sym-1634641"></a>

## boost::detail::lwt_predicate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 253 · function

```
char const * boost::detail::lwt_predicate_name(T const &)
```

AST · строки 253–256

```
255 Возвращает "~="
```

<a id="sym-1634642"></a>

## boost::detail::lwt_predicate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 258 · function

```
char const * boost::detail::lwt_predicate_name(lw_test_eq const &)
```

AST · строки 258–261

```
260 Возвращает "=="
```

<a id="sym-1634643"></a>

## boost::detail::lwt_predicate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 263 · function

```
char const * boost::detail::lwt_predicate_name(lw_test_ne const &)
```

AST · строки 263–266

```
265 Возвращает "!="
```

<a id="sym-1634644"></a>

## boost::detail::lwt_predicate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 268 · function

```
char const * boost::detail::lwt_predicate_name(lw_test_lt const &)
```

AST · строки 268–271

```
270 Возвращает "<"
```

<a id="sym-1634645"></a>

## boost::detail::lwt_predicate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 273 · function

```
char const * boost::detail::lwt_predicate_name(lw_test_le const &)
```

AST · строки 273–276

```
275 Возвращает "<="
```

<a id="sym-1634646"></a>

## boost::detail::lwt_predicate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 278 · function

```
char const * boost::detail::lwt_predicate_name(lw_test_gt const &)
```

AST · строки 278–281

```
280 Возвращает ">"
```

<a id="sym-1634647"></a>

## boost::detail::lwt_predicate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 283 · function

```
char const * boost::detail::lwt_predicate_name(lw_test_ge const &)
```

AST · строки 283–286

```
285 Возвращает ">="
```

<a id="sym-1634648"></a>

## boost::detail::test_with_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 291 · function

```
bool boost::detail::test_with_impl(BinaryPredicate pred,char const * expr1,char const * expr2,char const * file,int line,char const * function,T const & t,U const & u)
```

AST · строки 291–309

```
295 Если ( pred(t, u) )
297   Вызывает test_results()
298   Возвращает true
300 Иначе
302   Операция — BOOST_LIGHTWEIGHT_TEST_OSTREAM << file << "(" << line << "): test '" << expr1 << " " << lwt_predicate_name(pred) << " " << expr2 << "' ('" << test_output_impl(t) << "' " << lwt_predicate_name(pred) << " '" << test_output_impl(u) << "') failed in function '" << function << "'" << std::endl
306   Операция — ++test_results().errors()
307   Возвращает false
```

<a id="sym-1634649"></a>

## boost::detail::test_cstr_eq_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 311 · function

```
bool boost::detail::test_cstr_eq_impl(char const * expr1,char const * expr2,char const * file,int line,char const * function,char const * const t,char const * const u)
```

AST · строки 311–327

```
314 Если ( std::strcmp(t, u) == 0 )
316   Вызывает test_results()
317   Возвращает true
319 Иначе
321   Операция — BOOST_LIGHTWEIGHT_TEST_OSTREAM << file << "(" << line << "): test '" << expr1 << " == " << expr2 << "' ('" << t << "' == '" << u << "') failed in function '" << function << "'" << std::endl
324   Операция — ++test_results().errors()
325   Возвращает false
```

<a id="sym-1634650"></a>

## boost::detail::test_cstr_ne_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 329 · function

```
bool boost::detail::test_cstr_ne_impl(char const * expr1,char const * expr2,char const * file,int line,char const * function,char const * const t,char const * const u)
```

AST · строки 329–345

```
332 Если ( std::strcmp(t, u) != 0 )
334   Вызывает test_results()
335   Возвращает true
337 Иначе
339   Операция — BOOST_LIGHTWEIGHT_TEST_OSTREAM << file << "(" << line << "): test '" << expr1 << " != " << expr2 << "' ('" << t << "' != '" << u << "') failed in function '" << function << "'" << std::endl
342   Операция — ++test_results().errors()
343   Возвращает false
```

<a id="sym-1634651"></a>

## boost::detail::test_all_eq_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 348 · function

```
bool boost::detail::test_all_eq_impl(FormattedOutputFunction & output,char const * file,int line,char const * function,InputIterator1 first_begin,InputIterator1 first_end,InputIterator2 second_begin,InputIterator2 second_end)
```

AST · строки 348–415

```
353 Объявляет — InputIterator1 first_it = first_begin;
354 Объявляет — InputIterator2 second_it = second_begin;
355 Объявляет — typename std::iterator_traits<InputIterator1>::difference_type first_index = 0;
356 Объявляет — typename std::iterator_traits<InputIterator2>::difference_type second_index = 0;
357 Объявляет — std::size_t error_count = 0;
358 Объявляет — const std::size_t max_count = 8;
359 Тело цикла — do
361   Цикл с условием — while ((first_it != first_end) && (second_it != second_end) && (*first_it == *second_it))
363     Операция — ++first_it
364     Операция — ++second_it
365     Операция — ++first_index
366     Операция — ++second_index
368   Если ((first_it == first_end) || (second_it == second_end))
370     Выходит из ближайшего цикла или switch — break;
372   Если (error_count == 0)
374     Операция — output << file << "(" << line << "): Container contents differ in function '" << function << "':"
376   Иначе
376     Если (error_count >= max_count)
378       Операция — output << " ..."
379       Выходит из ближайшего цикла или switch — break;
381   Операция — output << " [" << first_index << "] '" << test_output_impl(*first_it) << "' != '" << test_output_impl(*second_it) << "'"
382   Операция — ++first_it
383   Операция — ++second_it
384   Операция — ++first_index
385   Операция — ++second_index
386   Операция — ++error_count
359 Условие продолжения — (first_it != first_end)
389 Обновляет first_index операцией += с std::distance(first_it, first_end)
390 Обновляет second_index операцией += с std::distance(second_it, second_end)
391 Если (first_index != second_index)
393   Если (error_count == 0)
395     Операция — output << file << "(" << line << "): Container sizes differ in function '" << function << "': size(" << first_index << ") != size(" << second_index << ")"
397   Иначе
399     Операция — output << " [*] size(" << first_index << ") != size(" << second_index << ")"
401   Операция — ++error_count
404 Если (error_count == 0)
406   Вызывает test_results()
407   Возвращает true
409 Иначе
411   Операция — output << std::endl
412   Операция — ++test_results().errors()
413   Возвращает false
```

<a id="sym-1634652"></a>

## boost::detail::test_all_with_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 418 · function

```
bool boost::detail::test_all_with_impl(FormattedOutputFunction & output,char const * file,int line,char const * function,InputIterator1 first_begin,InputIterator1 first_end,InputIterator2 second_begin,InputIterator2 second_end,BinaryPredicate predicate)
```

AST · строки 418–486

```
424 Объявляет — InputIterator1 first_it = first_begin;
425 Объявляет — InputIterator2 second_it = second_begin;
426 Объявляет — typename std::iterator_traits<InputIterator1>::difference_type first_index = 0;
427 Объявляет — typename std::iterator_traits<InputIterator2>::difference_type second_index = 0;
428 Объявляет — std::size_t error_count = 0;
429 Объявляет — const std::size_t max_count = 8;
430 Тело цикла — do
432   Цикл с условием — while ((first_it != first_end) && (second_it != second_end) && predicate(*first_it, *second_it))
434     Операция — ++first_it
435     Операция — ++second_it
436     Операция — ++first_index
437     Операция — ++second_index
439   Если ((first_it == first_end) || (second_it == second_end))
441     Выходит из ближайшего цикла или switch — break;
443   Если (error_count == 0)
445     Операция — output << file << "(" << line << "): Container contents differ in function '" << function << "':"
447   Иначе
447     Если (error_count >= max_count)
449       Операция — output << " ..."
450       Выходит из ближайшего цикла или switch — break;
452   Операция — output << " [" << first_index << "]"
453   Операция — ++first_it
454   Операция — ++second_it
455   Операция — ++first_index
456   Операция — ++second_index
457   Операция — ++error_count
430 Условие продолжения — (first_it != first_end)
460 Обновляет first_index операцией += с std::distance(first_it, first_end)
461 Обновляет second_index операцией += с std::distance(second_it, second_end)
462 Если (first_index != second_index)
464   Если (error_count == 0)
466     Операция — output << file << "(" << line << "): Container sizes differ in function '" << function << "': size(" << first_index << ") != size(" << second_index << ")"
468   Иначе
470     Операция — output << " [*] size(" << first_index << ") != size(" << second_index << ")"
472   Операция — ++error_count
475 Если (error_count == 0)
477   Вызывает test_results()
478   Возвращает true
480 Иначе
482   Операция — output << std::endl
483   Операция — ++test_results().errors()
484   Возвращает false
```

<a id="sym-1634653"></a>

## boost::report_errors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 500 · function

```
int boost::report_errors()
```

AST · строки 500–520

```
502 Объявляет — boost::detail::test_result& result = boost::detail::test_results();
503 Вызывает result.done()
505 Объявляет — int errors = result.errors();
507 Если ( errors == 0 )
509   Операция — BOOST_LIGHTWEIGHT_TEST_OSTREAM << "No errors detected." << std::endl
512 Иначе
514   Операция — BOOST_LIGHTWEIGHT_TEST_OSTREAM << errors << " error" << (errors == 1? "": "s") << " detected." << std::endl
519 Возвращает errors < 256? errors: 255
```

<a id="sym-1634654"></a>

## boost::core::lwt_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test.hpp, строка 525 · function

```
void boost::core::lwt_init()
```

Передаёт управление boost::detail::test_results без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 525–528

```
527 Вызывает boost::detail::test_results()
```

<a id="sym-1634655"></a>

## boost::detail::test_trait_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test_trait.hpp, строка 33 · function

```
void boost::detail::test_trait_impl(char const * trait,void (*)(T),bool expected,char const * file,int line,char const * function)
```

AST · строки 33–51

```
36 Если ( T::value == expected )
38   Вызывает test_results()
40 Иначе
42   Операция — BOOST_LIGHTWEIGHT_TEST_OSTREAM << file << "(" << line << "): predicate '" << trait << "' [" << boost::core::type_name<T>() << "]" << " test failed in function '" << function << "' (should have been " << ( expected? "true": "false" ) << ")" << std::endl
49   Операция — ++test_results().errors()
```

<a id="sym-1634656"></a>

## boost::detail::test_trait_same_impl_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test_trait.hpp, строка 53 · function

```
bool boost::detail::test_trait_same_impl_(T)
```

AST · строки 53–56

```
55 Возвращает T::value
```

<a id="sym-1634657"></a>

## boost::detail::test_trait_same_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/lightweight_test_trait.hpp, строка 58 · function

```
void boost::detail::test_trait_same_impl(char const * types,boost::core::detail::is_same<T1,T2> same,char const * file,int line,char const * function)
```

AST · строки 58–76

```
61 Если ( test_trait_same_impl_( same ) )
63   Вызывает test_results()
65 Иначе
67   Операция — BOOST_LIGHTWEIGHT_TEST_OSTREAM << file << "(" << line << "): test 'is_same<" << types << ">'" << " failed in function '" << function << "' ('" << boost::core::type_name<T1>() << "' != '" << boost::core::type_name<T2>() << "')" << std::endl
74   Операция — ++test_results().errors()
```

<a id="sym-1634658"></a>

## boost::make_span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/make_span.hpp, строка 17 · function

```
span<I> boost::make_span(I * f,std::size_t c)
```

AST · строки 17–20

```
19 Возвращает span<I>(f, c)
```

<a id="sym-1634659"></a>

## boost::make_span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/make_span.hpp, строка 24 · function

```
span<I> boost::make_span(I * f,I * l)
```

AST · строки 24–27

```
26 Возвращает span<I>(f, l)
```

<a id="sym-1634660"></a>

## boost::make_span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/make_span.hpp, строка 31 · function

```
span<T,N> boost::make_span(T (& a)[N])
```

AST · строки 31–34

```
33 Возвращает span<T, N>(a)
```

<a id="sym-1634661"></a>

## boost::make_span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/make_span.hpp, строка 38 · function

```
span<T,N> boost::make_span(std::array<T,N> & a)
```

AST · строки 38–41

```
40 Возвращает span<T, N>(a)
```

<a id="sym-1634662"></a>

## boost::make_span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/make_span.hpp, строка 45 · function

```
span<const T,N> boost::make_span(const std::array<T,N> & a)
```

AST · строки 45–48

```
47 Возвращает span<const T, N>(a)
```

<a id="sym-1634663"></a>

## boost::make_span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/make_span.hpp, строка 52 · function

```
span<typename detail::span_data<R>::type> boost::make_span(R && r)
```

AST · строки 52–55

```
54 Возвращает span<typename detail::span_data<R>::type>(std::forward<R>(r))
```

<a id="sym-1634664"></a>

## operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/memory_resource.hpp, строка 41 · function

```
void * operator new(std::size_t,void * p,boost::core::detail::placement_new_tag)
```

AST · строки 41–44

```
43 Возвращает p
```

<a id="sym-1634665"></a>

## operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/memory_resource.hpp, строка 46 · function

```
void operator delete(void *,void *,boost::core::detail::placement_new_tag)
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-1634666"></a>

## boost::core::memory_resource::~memory_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/memory_resource.hpp, строка 61 · function

```
boost::core::memory_resource::~memory_resource()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1634667"></a>

## boost::core::memory_resource::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/memory_resource.hpp, строка 69 · function

```
BOOST_ATTRIBUTE_NODISCARD void * boost::core::memory_resource::allocate(std::size_t bytes,std::size_t alignment=max_align)
```

AST · строки 69–75

```
74 Возвращает ::operator new( bytes, do_allocate( bytes, alignment ), core::detail::placement_new_tag() )
```

<a id="sym-1634668"></a>

## boost::core::memory_resource::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/memory_resource.hpp, строка 77 · function

```
void boost::core::memory_resource::deallocate(void * p,std::size_t bytes,std::size_t alignment=max_align)
```

Передаёт управление do_deallocate с аргументами  p, bytes, alignment . Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает do_deallocate( p, bytes, alignment )
```

<a id="sym-1634669"></a>

## boost::core::memory_resource::is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/memory_resource.hpp, строка 82 · function

```
bool boost::core::memory_resource::is_equal(memory_resource const & other) const
```

Возвращает результат do_is_equal с аргументами  other . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает do_is_equal( other )
```

<a id="sym-1634670"></a>

## boost::core::memory_resource::do_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/memory_resource.hpp, строка 89 · prototype

```
void * boost::core::memory_resource::do_allocate(std::size_t bytes,std::size_t alignment)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1634671"></a>

## boost::core::memory_resource::do_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/memory_resource.hpp, строка 90 · prototype

```
void boost::core::memory_resource::do_deallocate(void * p,std::size_t bytes,std::size_t alignment)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1634672"></a>

## boost::core::memory_resource::do_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/memory_resource.hpp, строка 92 · prototype

```
bool boost::core::memory_resource::do_is_equal(memory_resource const & other) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 84](symbols-1635.md#sym-1634669)

<a id="sym-1634673"></a>

## boost::core::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/memory_resource.hpp, строка 95 · function

```
bool boost::core::operator ==(memory_resource const & a,memory_resource const & b)
```

AST · строки 95–98

```
97 Возвращает &a == &b || a.is_equal( b )
```

<a id="sym-1634674"></a>

## boost::core::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/memory_resource.hpp, строка 100 · function

```
bool boost::core::operator !=(memory_resource const & a,memory_resource const & b)
```

AST · строки 100–103

```
102 Возвращает !( a == b )
```

<a id="sym-1634675"></a>

## boost::noinit_adaptor::noinit_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noinit_adaptor.hpp, строка 25 · function

```
boost::noinit_adaptor::noinit_adaptor()
```

AST · строки 25–26

```
26 Инициализирует — : A()
26 Пустое тело функции.
```

<a id="sym-1634676"></a>

## boost::noinit_adaptor::noinit_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noinit_adaptor.hpp, строка 30 · function

```
boost::noinit_adaptor::noinit_adaptor(U && u)
```

AST · строки 30–31

```
31 Инициализирует — : A(std::forward<U>(u))
31 Пустое тело функции.
```

<a id="sym-1634677"></a>

## boost::noinit_adaptor::noinit_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noinit_adaptor.hpp, строка 34 · function

```
boost::noinit_adaptor::noinit_adaptor(const U & u)
```

AST · строки 34–35

```
35 Инициализирует — : A(u)
35 Пустое тело функции.
```

<a id="sym-1634678"></a>

## boost::noinit_adaptor::noinit_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noinit_adaptor.hpp, строка 38 · function

```
boost::noinit_adaptor::noinit_adaptor(U & u)
```

AST · строки 38–39

```
39 Инициализирует — : A(u)
39 Пустое тело функции.
```

<a id="sym-1634679"></a>

## boost::noinit_adaptor::noinit_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noinit_adaptor.hpp, строка 43 · function

```
boost::noinit_adaptor::noinit_adaptor(const noinit_adaptor<U> & u)
```

AST · строки 43–44

```
44 Инициализирует — : A(static_cast<const A&>(u))
44 Пустое тело функции.
```

<a id="sym-1634680"></a>

## boost::noinit_adaptor::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noinit_adaptor.hpp, строка 47 · function

```
void boost::noinit_adaptor::construct(U * p)
```

AST · строки 47–49

```
48 Операция — ::new((void*)p) U
```

<a id="sym-1634681"></a>

## boost::noinit_adaptor::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noinit_adaptor.hpp, строка 53 · function

```
void boost::noinit_adaptor::construct(U * p,const V & v)
```

AST · строки 53–55

```
54 Операция — ::new((void*)p) U(v)
```

<a id="sym-1634682"></a>

## boost::noinit_adaptor::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noinit_adaptor.hpp, строка 59 · function

```
void boost::noinit_adaptor::destroy(U * p)
```

AST · строки 59–62

```
60 Вызывает p->~U()
61 Операция — (void)p
```

<a id="sym-1634683"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noinit_adaptor.hpp, строка 67 · function

```
bool boost::operator ==(const noinit_adaptor<T> & lhs,const noinit_adaptor<U> & rhs)
```

AST · строки 67–71

```
70 Возвращает static_cast<const T&>(lhs) == static_cast<const U&>(rhs)
```

<a id="sym-1634684"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noinit_adaptor.hpp, строка 75 · function

```
bool boost::operator !=(const noinit_adaptor<T> & lhs,const noinit_adaptor<U> & rhs)
```

AST · строки 75–79

```
78 Возвращает !(lhs == rhs)
```

<a id="sym-1634685"></a>

## boost::noinit_adapt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noinit_adaptor.hpp, строка 83 · function

```
noinit_adaptor<A> boost::noinit_adapt(const A & a)
```

AST · строки 83–86

```
85 Возвращает noinit_adaptor<A>(a)
```

<a id="sym-1634686"></a>

## boost::noncopyable_::noncopyable::noncopyable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noncopyable.hpp, строка 42 · prototype

```
BOOST_CONSTEXPR boost::noncopyable_::noncopyable::noncopyable()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1634687"></a>

## boost::noncopyable_::noncopyable::~noncopyable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noncopyable.hpp, строка 43 · prototype

```
boost::noncopyable_::noncopyable::~noncopyable()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1634688"></a>

## boost::noncopyable_::noncopyable::noncopyable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noncopyable.hpp, строка 49 · prototype

```
boost::noncopyable_::noncopyable::noncopyable(const noncopyable &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1634689"></a>

## boost::noncopyable_::noncopyable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noncopyable.hpp, строка 50 · prototype

```
noncopyable & boost::noncopyable_::noncopyable::operator =(const noncopyable &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1634690"></a>

## boost::noncopyable_::noncopyable::noncopyable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noncopyable.hpp, строка 53 · prototype

```
boost::noncopyable_::noncopyable::noncopyable(const noncopyable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634691"></a>

## boost::noncopyable_::noncopyable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/noncopyable.hpp, строка 54 · prototype

```
noncopyable & boost::noncopyable_::noncopyable::operator =(const noncopyable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634692"></a>

## boost::null_deleter_ns::null_deleter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/null_deleter.hpp, строка 42 · function

```
void boost::null_deleter_ns::null_deleter::operator () (T *) const
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1634693"></a>

## boost::serialization::nvp::nvp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/nvp.hpp, строка 20 · function

```
boost::serialization::nvp::nvp(const char * n,T & v)
```

AST · строки 20–22

```
21 Инициализирует — : n_(n) , v_(boost::addressof(v))
22 Пустое тело функции.
```

<a id="sym-1634694"></a>

## boost::serialization::nvp::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/nvp.hpp, строка 24 · function

```
const char * boost::serialization::nvp::name() const
```

Границы Ctags · строки 24–26

```
25 Возвращает n_
```

<a id="sym-1634695"></a>

## boost::serialization::nvp::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/nvp.hpp, строка 28 · function

```
T & boost::serialization::nvp::value() const
```

Границы Ctags · строки 28–30

```
29 Возвращает *v_
```

<a id="sym-1634696"></a>

## boost::serialization::nvp::const_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/nvp.hpp, строка 32 · function

```
const T & boost::serialization::nvp::const_value() const
```

Границы Ctags · строки 32–34

```
33 Возвращает *v_
```

<a id="sym-1634697"></a>

## boost::serialization::make_nvp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/nvp.hpp, строка 43 · function

```
const nvp<T> boost::serialization::make_nvp(const char * n,T & v)
```

AST · строки 43–46

```
45 Возвращает nvp<T>(n, v)
```

<a id="sym-1634698"></a>

## boost::pointer_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/pointer_in_range.hpp, строка 32 · function

```
BOOST_CONSTEXPR bool boost::pointer_in_range(const T * p,const T * b,const T * e)
```

AST · строки 32–45

```
34 Ветка препроцессора — #if defined(BOOST_CORE_DETAIL_HAS_IS_CONSTEVAL)
35   Если ( __builtin_is_constant_evaluated())
36     Цикл — for (; b != e; ++b)
37       Если (b == p)
38         Возвращает true
41     Возвращает false
44 Возвращает std::less_equal<const T*>()(b, p) && std::less<const T*>()(p, e)
```

<a id="sym-1634699"></a>

## boost::detail::ptr_to_expr::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/pointer_traits.hpp, строка 125 · prototype

```
E & boost::detail::ptr_to_expr::source()
```

Реализация для этой записи пока не установлена.

<a id="sym-1634700"></a>

## boost::detail::ptr_to_expr::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/pointer_traits.hpp, строка 128 · prototype

```
result<decltype(O::pointer_to (source ())) > boost::detail::ptr_to_expr::check(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634701"></a>

## boost::detail::ptr_to_expr::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/pointer_traits.hpp, строка 131 · prototype

```
char boost::detail::ptr_to_expr::check(long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634702"></a>

## boost::detail::ptr_to::pointer_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/pointer_traits.hpp, строка 178 · function

```
T boost::detail::ptr_to::pointer_to(E & v)
```

Возвращает результат T::pointer_to с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает T::pointer_to(v)
```

<a id="sym-1634703"></a>

## boost::detail::ptr_to::pointer_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/pointer_traits.hpp, строка 185 · function

```
T * boost::detail::ptr_to::pointer_to(T & v)
```

Возвращает результат boost::addressof с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–187

```
186 Возвращает boost::addressof(v)
```

<a id="sym-1634704"></a>

## boost::to_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/pointer_traits.hpp, строка 236 · function

```
BOOST_CONSTEXPR T * boost::to_address(T * v)
```

AST · строки 236–239

```
238 Возвращает v
```

<a id="sym-1634705"></a>

## boost::detail::ptr_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/pointer_traits.hpp, строка 246 · function

```
T * boost::detail::ptr_address(T * v,int)
```

AST · строки 246–249

```
248 Возвращает v
```

<a id="sym-1634706"></a>

## boost::detail::ptr_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/pointer_traits.hpp, строка 253 · function

```
auto boost::detail::ptr_address(const T & v,int)
```

AST · строки 253–257

```
256 Возвращает boost::pointer_traits<T>::to_address(v)
```

<a id="sym-1634707"></a>

## boost::detail::ptr_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/pointer_traits.hpp, строка 261 · function

```
auto boost::detail::ptr_address(const T & v,long)
```

AST с фрагментами · строки 261–264

```
263 Возвращает boost::detail::ptr_address(v.operator->(), 0)
```

<a id="sym-1634708"></a>

## boost::to_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/pointer_traits.hpp, строка 270 · function

```
auto boost::to_address(const T & v)
```

Возвращает результат boost::detail::ptr_address с аргументами v, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает boost::detail::ptr_address(v, 0)
```

<a id="sym-1634709"></a>

## boost::to_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/pointer_traits.hpp, строка 277 · function

```
pointer_traits<T>::element_type * boost::to_address(const T & v)
```

AST с фрагментами · строки 277–280

```
279 Возвращает boost::to_address(v.operator->())
```

<a id="sym-1634710"></a>

## _exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/quick_exit.hpp, строка 23 · prototype

```
_CRTIMP __cdecl __MINGW_NOTHROW void _exit(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634711"></a>

## quick_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/quick_exit.hpp, строка 29 · prototype

```
_Noreturn void quick_exit(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634712"></a>

## boost::quick_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/quick_exit.hpp, строка 36 · function

```
BOOST_NORETURN void boost::quick_exit(int code)
```

Границы Ctags · строки 36–55

```
38 Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER < 1900
40   Вызывает ::_exit( code )
42   Ветка препроцессора — #elif defined(__MINGW32__)
44     Вызывает ::_exit( code )
46     Ветка препроцессора — #elif defined(__APPLE__)
48       Вызывает ::_Exit( code )
50       Ветка препроцессора — #else
52         Вызывает ::quick_exit( code )
```

<a id="sym-1634713"></a>

## boost::detail::ref_convertible::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 56 · prototype

```
yes boost::detail::ref_convertible::f(T *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634714"></a>

## boost::detail::ref_convertible::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 57 · prototype

```
no boost::detail::ref_convertible::f(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634715"></a>

## boost::reference_wrapper::reference_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 95 · function

```
BOOST_FORCEINLINE boost::reference_wrapper::reference_wrapper(T & t)
```

Границы Ctags · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1634716"></a>

## boost::reference_wrapper::reference_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 99 · function

```
BOOST_FORCEINLINE boost::reference_wrapper::reference_wrapper(T & t,ref_workaround_tag)
```

Границы Ctags · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1634717"></a>

## boost::reference_wrapper::reference_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 122 · function

```
boost::reference_wrapper::reference_wrapper(reference_wrapper<Y> r)
```

AST · строки 122–124

```
122 Инициализирует — : t_( r.t_ )
123 Пустое тело функции.
```

<a id="sym-1634718"></a>

## boost::reference_wrapper::reference_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 126 · function

```
boost::reference_wrapper::reference_wrapper(reference_wrapper<Y> r,typename enable_if_c<boost::detail::ref_convertible<Y,T>::value,boost::detail::ref_empty>::type=boost::detail::ref_empty ())
```

AST · строки 126–130

```
128 Инициализирует — : t_( r.t_ )
129 Пустое тело функции.
```

<a id="sym-1634719"></a>

## boost::reference_wrapper::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 137 · function

```
BOOST_FORCEINLINE boost::reference_wrapper::operator T&() const
```

AST · строки 137–137

```
137 Возвращает *t_
```

<a id="sym-1634720"></a>

## boost::reference_wrapper::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 143 · function

```
BOOST_FORCEINLINE T & boost::reference_wrapper::get() const
```

Границы Ctags · строки 143–143

```
143 Возвращает *t_
```

<a id="sym-1634721"></a>

## boost::reference_wrapper::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 150 · function

```
BOOST_FORCEINLINE T * boost::reference_wrapper::get_pointer() const
```

AST · строки 150–150

```
150 Возвращает t_
```

<a id="sym-1634722"></a>

## boost::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 175 · function

```
BOOST_FORCEINLINE reference_wrapper<T> BOOST_REF_CONST boost::ref(T & t)
```

Границы Ctags с фрагментами · строки 175–186

```
177 Ветка препроцессора — #if defined( BOOST_MSVC ) && BOOST_WORKAROUND( BOOST_MSVC, == 1600 )
179   Возвращает reference_wrapper<T>( t, ref_workaround_tag() )
181   Ветка препроцессора — #else
183     Возвращает reference_wrapper<T>( t )
```

<a id="sym-1634723"></a>

## boost::cref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 194 · function

```
BOOST_FORCEINLINE reference_wrapper<T const> BOOST_REF_CONST boost::cref(T const & t)
```

Границы Ctags · строки 194–197

```
196 Возвращает reference_wrapper<T const>(t)
```

<a id="sym-1634724"></a>

## boost::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 218 · prototype

```
void boost::ref(T const &&)
```

Комментарий исходника

```
@remark Construction from a temporary object is disabled.
```

<a id="sym-1634725"></a>

## boost::cref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 223 · prototype

```
void boost::cref(T const &&)
```

Комментарий исходника

```
@remark Construction from a temporary object is disabled.
```

<a id="sym-1634726"></a>

## boost::is_reference_wrapper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 240 · prototype

```
boost::is_reference_wrapper::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1634727"></a>

## boost::is_reference_wrapper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 248 · prototype

```
boost::is_reference_wrapper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1634728"></a>

## boost::is_reference_wrapper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 255 · prototype

```
boost::is_reference_wrapper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1634729"></a>

## boost::is_reference_wrapper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 260 · prototype

```
boost::is_reference_wrapper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1634730"></a>

## boost::is_reference_wrapper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 265 · prototype

```
boost::is_reference_wrapper::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1634731"></a>

## boost::unwrap_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 325 · function

```
BOOST_FORCEINLINE typename unwrap_reference<T>::type & boost::unwrap_ref(T & t)
```

Границы Ctags · строки 325–328

```
327 Возвращает t
```

<a id="sym-1634732"></a>

## boost::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/ref.hpp, строка 335 · function

```
BOOST_FORCEINLINE T * boost::get_pointer(reference_wrapper<T> const & r)
```

Возвращает результат r.get_pointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает r.get_pointer()
```

<a id="sym-1634733"></a>

## boost::underlying_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/scoped_enum.hpp, строка 47 · function

```
BOOST_CONSTEXPR UnderlyingType boost::underlying_cast(EnumType v)
```

Возвращает результат v.get_underlying_value_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает v.get_underlying_value_()
```

<a id="sym-1634734"></a>

## boost::native_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/scoped_enum.hpp, строка 65 · function

```
BOOST_CONSTEXPR typename EnumType::enum_type boost::native_value(EnumType e)
```

Возвращает результат e.get_native_value_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 65–68

```
67 Возвращает e.get_native_value_()
```

<a id="sym-1634735"></a>

## boost::serialization::core_version_type::core_version_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/serialization.hpp, строка 40 · function

```
boost::serialization::core_version_type::core_version_type(unsigned int version)
```

AST · строки 40–40

```
40 Инициализирует — : version_( version )
40 Пустое тело функции.
```

<a id="sym-1634736"></a>

## boost::serialization::core_version_type::operator unsigned int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/serialization.hpp, строка 41 · function

```
boost::serialization::core_version_type::operator unsigned int() const
```

Границы Ctags · строки 41–41

```
41 Возвращает version_
```

<a id="sym-1634737"></a>

## boost::core::detail::load_or_save_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/serialization.hpp, строка 63 · function

```
void boost::core::detail::load_or_save_f::operator ()(A & a,T & t,unsigned int v) const
```

AST · строки 63–66

```
65 Вызывает save( a, t, serialization::core_version_type( v ) )
```

<a id="sym-1634738"></a>

## boost::core::detail::load_or_save_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/serialization.hpp, строка 71 · function

```
void boost::core::detail::load_or_save_f::operator ()(A & a,T & t,unsigned int v) const
```

AST · строки 71–74

```
73 Вызывает load( a, t, serialization::core_version_type( v ) )
```

<a id="sym-1634739"></a>

## boost::core::split_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/serialization.hpp, строка 79 · function

```
void boost::core::split_free(A & a,T & t,unsigned int v)
```

AST · строки 79–82

```
81 Вызывает detail::load_or_save_f< A::is_saving::value >()( a, t, v )
```

<a id="sym-1634740"></a>

## boost::core::detail::load_or_save_m::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/serialization.hpp, строка 93 · function

```
void boost::core::detail::load_or_save_m::operator ()(A & a,T const & t,unsigned int v) const
```

Передаёт управление Access::member_save с аргументами  a, t, v . Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает Access::member_save( a, t, v )
```

<a id="sym-1634741"></a>

## boost::core::detail::load_or_save_m::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/serialization.hpp, строка 101 · function

```
void boost::core::detail::load_or_save_m::operator ()(A & a,T & t,unsigned int v) const
```

Передаёт управление Access::member_load с аргументами  a, t, v . Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает Access::member_load( a, t, v )
```

<a id="sym-1634742"></a>

## boost::core::split_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/serialization.hpp, строка 109 · function

```
void boost::core::split_member(A & a,T & t,unsigned int v)
```

AST · строки 109–112

```
111 Вызывает detail::load_or_save_m< A::is_saving::value >()( a, t, v )
```

<a id="sym-1634743"></a>

## boost::core::load_construct_data_adl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/serialization.hpp, строка 116 · function

```
void boost::core::load_construct_data_adl(Ar & ar,T * t,unsigned int v)
```

AST · строки 116–119

```
118 Вызывает load_construct_data( ar, t, serialization::core_version_type( v ) )
```

<a id="sym-1634744"></a>

## boost::core::save_construct_data_adl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/serialization.hpp, строка 123 · function

```
void boost::core::save_construct_data_adl(Ar & ar,T const * t,unsigned int v)
```

AST · строки 123–126

```
125 Вызывает save_construct_data( ar, t, serialization::core_version_type( v ) )
```

<a id="sym-1634745"></a>

## boost::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/size.hpp, строка 17 · function

```
auto boost::size(const C & c)
```

Возвращает результат c.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает c.size()
```

<a id="sym-1634746"></a>

## boost::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/size.hpp, строка 24 · function

```
std::size_t boost::size(T (&)[N])
```

AST · строки 24–27

```
26 Возвращает N
```

<a id="sym-1634747"></a>

## boost::core::vsnprintf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/snprintf.hpp, строка 57 · function

```
int boost::core::vsnprintf(char * buf,std::size_t size,const char * format,std::va_list args)
```

Возвращает результат __mingw_vsnprintf с аргументами buf, size, format, args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает __mingw_vsnprintf(buf, size, format, args)
```

<a id="sym-1634748"></a>

## boost::core::vswprintf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/snprintf.hpp, строка 62 · function

```
int boost::core::vswprintf(wchar_t * buf,std::size_t size,const wchar_t * format,std::va_list args)
```

AST · строки 62–85

```
64 Ветка препроцессора — #if defined(__MINGW64_VERSION_MAJOR)
65   Объявляет — int res = __mingw_vsnwprintf(buf, size, format, args);
67   Если (static_cast< unsigned int >(res) >= size)
68     Записывает в res значение -1
69   Возвращает res
70   Ветка препроцессора — #else
72     Если (BOOST_UNLIKELY(size == 0u || size > static_cast< std::size_t >(INT_MAX)))
73       Возвращает -1
75     Объявляет — int res = _vsnwprintf(buf, size, format, args);
77     Если (static_cast< unsigned int >(res) >= size)
79       Записывает в buf[size - 1u] значение L'\0'
80       Записывает в res значение -1
83     Возвращает res
```

<a id="sym-1634749"></a>

## boost::core::snprintf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/snprintf.hpp, строка 140 · function

```
int boost::core::snprintf(char * buf,std::size_t size,const char * format,...)
```

AST · строки 140–147

```
142 Объявляет — std::va_list args;
143 Вызывает va_start(args, format)
144 Объявляет — int res = vsnprintf(buf, size, format, args);
145 Вызывает va_end(args)
146 Возвращает res
```

<a id="sym-1634750"></a>

## boost::core::swprintf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/snprintf.hpp, строка 149 · function

```
int boost::core::swprintf(wchar_t * buf,std::size_t size,const wchar_t * format,...)
```

AST · строки 149–156

```
151 Объявляет — std::va_list args;
152 Вызывает va_start(args, format)
153 Объявляет — int res = vswprintf(buf, size, format, args);
154 Вызывает va_end(args)
155 Возвращает res
```

<a id="sym-1634751"></a>

## boost::detail::span_store::span_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 132 · function

```
boost::detail::span_store::span_store(T * p_,std::size_t)
```

AST · строки 132–133

```
133 Инициализирует — : p(p_)
133 Пустое тело функции.
```

<a id="sym-1634752"></a>

## boost::detail::span_store::span_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 140 · function

```
boost::detail::span_store::span_store(T * p_,std::size_t n_)
```

AST · строки 140–142

```
141 Инициализирует — : p(p_) , n(n_)
142 Пустое тело функции.
```

<a id="sym-1634753"></a>

## boost::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 179 · function

```
boost::span::span()
```

AST · строки 179–180

```
180 Инициализирует — : s_(0, 0)
180 Пустое тело функции.
```

<a id="sym-1634754"></a>

## boost::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 185 · function

```
boost::span::span(I * f,size_type c)
```

AST · строки 185–186

```
186 Инициализирует — : s_(f, c)
186 Пустое тело функции.
```

<a id="sym-1634755"></a>

## boost::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 191 · function

```
boost::span::span(I * f,size_type c)
```

AST · строки 191–192

```
192 Инициализирует — : s_(f, c)
192 Пустое тело функции.
```

<a id="sym-1634756"></a>

## boost::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 197 · function

```
boost::span::span(I * f,L * l)
```

AST · строки 197–198

```
198 Инициализирует — : s_(f, l - f)
198 Пустое тело функции.
```

<a id="sym-1634757"></a>

## boost::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 203 · function

```
boost::span::span(I * f,L * l)
```

AST · строки 203–204

```
204 Инициализирует — : s_(f, l - f)
204 Пустое тело функции.
```

<a id="sym-1634758"></a>

## boost::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 209 · function

```
boost::span::span(typename std::enable_if<true,T>::type (& a)[N])
```

AST · строки 209–210

```
210 Инициализирует — : s_(a, N)
210 Пустое тело функции.
```

<a id="sym-1634759"></a>

## boost::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 215 · function

```
boost::span::span(std::array<U,N> & a)
```

AST · строки 215–216

```
216 Инициализирует — : s_(a.data(), N)
216 Пустое тело функции.
```

<a id="sym-1634760"></a>

## boost::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 221 · function

```
boost::span::span(const std::array<U,N> & a)
```

AST · строки 221–222

```
222 Инициализирует — : s_(a.data(), N)
222 Пустое тело функции.
```

<a id="sym-1634761"></a>

## boost::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 227 · function

```
boost::span::span(R && r)
```

AST · строки 227–229

```
229 Инициализирует — : s_(boost::data(r), r.size())
229 Пустое тело функции.
```

<a id="sym-1634762"></a>

## boost::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 234 · function

```
boost::span::span(R && r)
```

AST · строки 234–236

```
236 Инициализирует — : s_(boost::data(r), r.size())
236 Пустое тело функции.
```

<a id="sym-1634763"></a>

## boost::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 241 · function

```
boost::span::span(const span<U,N> & s)
```

AST · строки 241–242

```
242 Инициализирует — : s_(s.data(), s.size())
242 Пустое тело функции.
```

<a id="sym-1634764"></a>

## boost::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 247 · function

```
boost::span::span(const span<U,N> & s)
```

AST · строки 247–248

```
248 Инициализирует — : s_(s.data(), s.size())
248 Пустое тело функции.
```

<a id="sym-1634765"></a>

## boost::span::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 251 · function

```
span<T,C> boost::span::first() const
```

AST · строки 251–254

```
252 Операция — static_assert(C <= E, "Count <= Extent");
253 Возвращает span<T, C>(s_.p, C)
```

<a id="sym-1634766"></a>

## boost::span::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 257 · function

```
span<T,C> boost::span::last() const
```

AST · строки 257–260

```
258 Операция — static_assert(C <= E, "Count <= Extent");
259 Возвращает span<T, C>(s_.p + (s_.n - C), C)
```

<a id="sym-1634767"></a>

## boost::span::subspan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 264 · function

```
std::enable_if<C==dynamic_extent,span<T,detail::span_sub<E,O>::value>>::type boost::span::subspan() const
```

Границы Ctags · строки 264–267

```
265 Операция — static_assert(O <= E, "Offset <= Extent");
266 Возвращает span<T, detail::span_sub<E, O>::value>(s_.p + O, s_.n - O)
```

<a id="sym-1634768"></a>

## boost::span::subspan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 271 · function

```
std::enable_if<C!=dynamic_extent,span<T,C>>::type boost::span::subspan() const
```

Границы Ctags · строки 271–275

```
272 Операция — static_assert(O <= E && C <= E - O, "Offset <= Extent && Count <= Extent - Offset");
274 Возвращает span<T, C>(s_.p + O, C)
```

<a id="sym-1634769"></a>

## boost::span::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 277 · function

```
span<T,dynamic_extent> boost::span::first(size_type c) const
```

AST · строки 277–280

```
278 Возвращает BOOST_CORE_DETAIL_ASSERT(c <= size()), span<T, dynamic_extent>(s_.p, c)
```

<a id="sym-1634770"></a>

## boost::span::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 282 · function

```
span<T,dynamic_extent> boost::span::last(size_type c) const
```

AST · строки 282–285

```
283 Возвращает BOOST_CORE_DETAIL_ASSERT(c <= size()), span<T, dynamic_extent>(s_.p + (s_.n - c), c)
```

<a id="sym-1634771"></a>

## boost::span::subspan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 287 · function

```
span<T,dynamic_extent> boost::span::subspan(size_type o,size_type c=dynamic_extent) const
```

AST · строки 287–293

```
289 Возвращает BOOST_CORE_DETAIL_ASSERT(o <= size() && (c == dynamic_extent || c + o <= size())), span<T, dynamic_extent>(s_.p + o, c == dynamic_extent ? s_.n - o : c)
```

<a id="sym-1634772"></a>

## boost::span::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 295 · function

```
size_type boost::span::size() const
```

AST · строки 295–297

```
296 Возвращает s_.n
```

<a id="sym-1634773"></a>

## boost::span::size_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 299 · function

```
size_type boost::span::size_bytes() const
```

AST · строки 299–301

```
300 Возвращает s_.n * sizeof(T)
```

<a id="sym-1634774"></a>

## boost::span::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 303 · function

```
bool boost::span::empty() const
```

Результат определяет оператор == для левого операнда s_.n и правого операнда 0.

AST · строки 303–305

```
304 Возвращает s_.n == 0
```

<a id="sym-1634775"></a>

## boost::span::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 307 · function

```
reference boost::span::operator [](size_type i) const
```

AST · строки 307–309

```
308 Возвращает BOOST_CORE_DETAIL_ASSERT(i < size()), s_.p[i]
```

<a id="sym-1634776"></a>

## boost::span::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 311 · function

```
reference boost::span::front() const
```

AST · строки 311–313

```
312 Возвращает BOOST_CORE_DETAIL_ASSERT(!empty()), *s_.p
```

<a id="sym-1634777"></a>

## boost::span::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 315 · function

```
reference boost::span::back() const
```

AST · строки 315–317

```
316 Возвращает BOOST_CORE_DETAIL_ASSERT(!empty()), s_.p[s_.n - 1]
```

<a id="sym-1634778"></a>

## boost::span::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 319 · function

```
pointer boost::span::data() const
```

AST · строки 319–321

```
320 Возвращает s_.p
```

<a id="sym-1634779"></a>

## boost::span::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 323 · function

```
iterator boost::span::begin() const
```

AST · строки 323–325

```
324 Возвращает s_.p
```

<a id="sym-1634780"></a>

## boost::span::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 327 · function

```
iterator boost::span::end() const
```

AST · строки 327–329

```
328 Возвращает s_.p + s_.n
```

<a id="sym-1634781"></a>

## boost::span::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 331 · function

```
reverse_iterator boost::span::rbegin() const
```

Возвращает результат reverse_iterator с аргументами s_.p + s_.n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–333

```
332 Возвращает reverse_iterator(s_.p + s_.n)
```

<a id="sym-1634782"></a>

## boost::span::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 335 · function

```
reverse_iterator boost::span::rend() const
```

Возвращает результат reverse_iterator с аргументами s_.p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–337

```
336 Возвращает reverse_iterator(s_.p)
```

<a id="sym-1634783"></a>

## boost::span::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 339 · function

```
const_iterator boost::span::cbegin() const
```

AST · строки 339–341

```
340 Возвращает s_.p
```

<a id="sym-1634784"></a>

## boost::span::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 343 · function

```
const_iterator boost::span::cend() const
```

AST · строки 343–345

```
344 Возвращает s_.p + s_.n
```

<a id="sym-1634785"></a>

## boost::span::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 347 · function

```
const_reverse_iterator boost::span::crbegin() const
```

Возвращает результат const_reverse_iterator с аргументами s_.p + s_.n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–349

```
348 Возвращает const_reverse_iterator(s_.p + s_.n)
```

<a id="sym-1634786"></a>

## boost::span::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 351 · function

```
const_reverse_iterator boost::span::crend() const
```

Возвращает результат const_reverse_iterator с аргументами s_.p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–353

```
352 Возвращает const_reverse_iterator(s_.p)
```

<a id="sym-1634787"></a>

## boost::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 366 · prototype

```
boost::span(I *,L)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634788"></a>

## boost::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 369 · prototype

```
boost::span(T (&)[N])
```

Реализация для этой записи пока не установлена.

<a id="sym-1634789"></a>

## boost::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 372 · prototype

```
boost::span(std::array<T,N> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634790"></a>

## boost::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 375 · prototype

```
boost::span(const std::array<T,N> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634791"></a>

## boost::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 378 · prototype

```
boost::span(R &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634792"></a>

## boost::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 381 · prototype

```
boost::span(span<T,E>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634793"></a>

## boost::as_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 387 · function

```
span<const std::byte,detail::span_bytes<T,E>::value> boost::as_bytes(span<T,E> s)
```

AST · строки 387–392

```
389 Возвращает span<const std::byte, detail::span_bytes<T, E>::value>(reinterpret_cast<const std::byte*>(s.data()), s.size_bytes())
```

<a id="sym-1634794"></a>

## boost::as_writable_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/span.hpp, строка 397 · function

```
boost::as_writable_bytes(span<T,E> s)
```

AST · строки 397–401

```
399 Возвращает span<std::byte, detail::span_bytes<T, E>::value>(reinterpret_cast<std::byte*>(s.data()), s.size_bytes())
```

<a id="sym-1634795"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/swap.hpp, строка 34 · function

```
BOOST_GPU_ENABLED BOOST_DEPRECATED ("This function is deprecated, use boost::core::invoke_swap instead.")typename enable_if_c<!boost_swap_impl::is_const<T1>::value &&!boost_swap_impl::is_const<T2>::value>::type boost::swap(T1 & left,T2 & right)
```

Передаёт управление boost::core::invoke_swap с аргументами left, right. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает boost::core::invoke_swap(left, right)
```

<a id="sym-1634796"></a>

## boost::core::detail::tn_remove_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 46 · function

```
bool boost::core::detail::tn_remove_prefix(std::string & str,char const * prefix)
```

AST · строки 46–59

```
48 Объявляет — std::size_t n = std::strlen( prefix );
50 Если ( str.substr( 0, n ) == prefix )
52   Записывает в str значение str.substr( n )
53   Возвращает true
55 Иначе
57   Возвращает false
```

<a id="sym-1634797"></a>

## boost::core::detail::fix_typeid_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 65 · function

```
std::string boost::core::detail::fix_typeid_name(char const * n)
```

AST · строки 65–103

```
67 Объявляет — std::string r = boost::core::demangle( n );
69 Ветка препроцессора — #if defined(_MSC_VER)
71   Вызывает tn_remove_prefix( r, "class " )
72   Вызывает tn_remove_prefix( r, "struct " )
73   Вызывает tn_remove_prefix( r, "enum " )
79 Если ( tn_remove_prefix( r, "std::__1::" ) )
81   Записывает в r значение "std::" + r
86 Если ( tn_remove_prefix( r, "std::__cxx11::" ) )
88   Записывает в r значение "std::" + r
91 Ветка препроцессора — #if defined(BOOST_MSVC) && BOOST_MSVC == 1600
95   Если ( tn_remove_prefix( r, "std::tr1::" ) )
97     Записывает в r значение "std::" + r
102 Возвращает r
```

<a id="sym-1634798"></a>

## boost::core::detail::typeid_name_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 107 · function

```
std::string boost::core::detail::typeid_name_impl(int T::*,T (*)[1])
```

AST · строки 107–111

```
109 Объявляет — std::string r = fix_typeid_name( typeid(T[1]).name() );
110 Возвращает r.substr( 0, r.size() - 4 )
```

<a id="sym-1634799"></a>

## boost::core::detail::typeid_name_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 113 · function

```
std::string boost::core::detail::typeid_name_impl(...)
```

AST · строки 113–116

```
115 Возвращает fix_typeid_name( typeid(T).name() )
```

<a id="sym-1634800"></a>

## boost::core::detail::typeid_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 118 · function

```
std::string boost::core::detail::typeid_name()
```

AST · строки 118–121

```
120 Возвращает typeid_name_impl<T>( 0, 0 )
```

<a id="sym-1634801"></a>

## boost::core::detail::class_template_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 125 · function

```
std::string boost::core::detail::class_template_name()
```

AST · строки 125–137

```
127 Ветка препроцессора — #if defined(BOOST_GCC)
129   Объявляет — std::string r = typeid_name<T()>();
131   Ветка препроцессора — #else
133     Объявляет — std::string r = typeid_name<T*>();
136 Возвращает r.substr( 0, r.find( '<' ) )
```

<a id="sym-1634802"></a>

## boost::core::detail::sequence_template_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 139 · function

```
std::string boost::core::detail::sequence_template_name()
```

AST · строки 139–142

```
141 Возвращает detail::class_template_name<T>()
```

<a id="sym-1634803"></a>

## boost::core::detail::set_template_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 144 · function

```
std::string boost::core::detail::set_template_name()
```

AST · строки 144–147

```
146 Возвращает detail::class_template_name<T>()
```

<a id="sym-1634804"></a>

## boost::core::detail::map_template_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 149 · function

```
std::string boost::core::detail::map_template_name()
```

AST · строки 149–152

```
151 Возвращает detail::class_template_name<T>()
```

<a id="sym-1634805"></a>

## boost::core::detail::array_template_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 154 · function

```
std::string boost::core::detail::array_template_name()
```

AST · строки 154–157

```
156 Возвращает detail::class_template_name<T>()
```

<a id="sym-1634806"></a>

## boost::core::detail::typeid_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 161 · function

```
std::string boost::core::detail::typeid_name()
```

AST · строки 161–164

```
163 Возвращает "_Tp"
```

<a id="sym-1634807"></a>

## boost::core::detail::class_template_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 166 · function

```
std::string boost::core::detail::class_template_name()
```

AST · строки 166–169

```
168 Возвращает "_Tm"
```

<a id="sym-1634808"></a>

## boost::core::detail::sequence_template_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 171 · function

```
std::string boost::core::detail::sequence_template_name()
```

AST · строки 171–174

```
173 Возвращает "_Sq"
```

<a id="sym-1634809"></a>

## boost::core::detail::set_template_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 176 · function

```
std::string boost::core::detail::set_template_name()
```

AST · строки 176–179

```
178 Возвращает "_St"
```

<a id="sym-1634810"></a>

## boost::core::detail::map_template_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 181 · function

```
std::string boost::core::detail::map_template_name()
```

AST · строки 181–184

```
183 Возвращает "_Mp"
```

<a id="sym-1634811"></a>

## boost::core::detail::array_template_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 186 · function

```
std::string boost::core::detail::array_template_name()
```

AST · строки 186–189

```
188 Возвращает "_Ar"
```

<a id="sym-1634812"></a>

## boost::core::detail::tn_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 207 · function

```
std::string boost::core::detail::tn_to_string(std::size_t n)
```

AST · строки 207–213

```
209 Объявляет — char buffer[ 32 ];
210 Вызывает BOOST_CORE_DETAIL_SNPRINTF( buffer, "%lu", static_cast< unsigned long >( n ) )
212 Возвращает buffer
```

<a id="sym-1634813"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 225 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 225–228

```
227 Возвращает typeid_name<T>() + suffix
```

<a id="sym-1634814"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 235 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 235–238

```
237 Возвращает "bool" + suffix
```

<a id="sym-1634815"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 243 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 243–246

```
245 Возвращает "char" + suffix
```

<a id="sym-1634816"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 251 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 251–254

```
253 Возвращает "signed char" + suffix
```

<a id="sym-1634817"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 259 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 259–262

```
261 Возвращает "unsigned char" + suffix
```

<a id="sym-1634818"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 267 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 267–270

```
269 Возвращает "short" + suffix
```

<a id="sym-1634819"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 275 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 275–278

```
277 Возвращает "unsigned short" + suffix
```

<a id="sym-1634820"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 283 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 283–286

```
285 Возвращает "int" + suffix
```

<a id="sym-1634821"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 291 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 291–294

```
293 Возвращает "unsigned" + suffix
```

<a id="sym-1634822"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 299 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 299–302

```
301 Возвращает "long" + suffix
```

<a id="sym-1634823"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 307 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 307–310

```
309 Возвращает "unsigned long" + suffix
```

<a id="sym-1634824"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 315 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 315–318

```
317 Возвращает "long long" + suffix
```

<a id="sym-1634825"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 323 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 323–326

```
325 Возвращает "unsigned long long" + suffix
```

<a id="sym-1634826"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 333 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 333–336

```
335 Возвращает "__int128" + suffix
```

<a id="sym-1634827"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 341 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 341–344

```
343 Возвращает "unsigned __int128" + suffix
```

<a id="sym-1634828"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 353 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 353–356

```
355 Возвращает "wchar_t" + suffix
```

<a id="sym-1634829"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 365 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 365–368

```
367 Возвращает "char16_t" + suffix
```

<a id="sym-1634830"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 377 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 377–380

```
379 Возвращает "char32_t" + suffix
```

<a id="sym-1634831"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 389 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 389–392

```
391 Возвращает "char8_t" + suffix
```

<a id="sym-1634832"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 401 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 401–404

```
403 Возвращает "std::byte" + suffix
```

<a id="sym-1634833"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 413 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 413–416

```
415 Возвращает "float" + suffix
```

<a id="sym-1634834"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 421 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 421–424

```
423 Возвращает "double" + suffix
```

<a id="sym-1634835"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 429 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 429–432

```
431 Возвращает "long double" + suffix
```

<a id="sym-1634836"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 439 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 439–442

```
441 Возвращает "void" + suffix
```

<a id="sym-1634837"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 451 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 451–454

```
453 Возвращает "std::nullptr_t" + suffix
```

<a id="sym-1634838"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 463 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 463–466

```
465 Возвращает tn_holder<T>::type_name( " const" + suffix )
```

<a id="sym-1634839"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 471 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 471–474

```
473 Возвращает tn_holder<T>::type_name( " volatile" + suffix )
```

<a id="sym-1634840"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 479 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 479–482

```
481 Возвращает tn_holder<T>::type_name( " const volatile" + suffix )
```

<a id="sym-1634841"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 489 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 489–492

```
491 Возвращает tn_holder<T>::type_name( "&" + suffix )
```

<a id="sym-1634842"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 499 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 499–502

```
501 Возвращает tn_holder<T>::type_name( "&&" + suffix )
```

<a id="sym-1634843"></a>

## boost::core::detail::tn_add_each_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 513 · function

```
int boost::core::detail::tn_add_each_impl(std::string & st)
```

AST · строки 513–518

```
515 Если ( !st.empty() )
515   Обновляет st операцией += с ", "
516 Обновляет st операцией += с tn_holder<T>::type_name( "" )
517 Возвращает 0
```

<a id="sym-1634844"></a>

## boost::core::detail::tn_add_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 520 · function

```
std::string boost::core::detail::tn_add_each()
```

AST · строки 520–528

```
522 Объявляет — std::string st;
524 Операция — typedef int A[ sizeof...(T) + 1 ];
525 Операция — (void)A{ 0, tn_add_each_impl<T>( st )... }
527 Возвращает st
```

<a id="sym-1634845"></a>

## boost::core::detail::function_type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 530 · function

```
std::string boost::core::detail::function_type_name(tn_identity<R (A...)>,std::string const & trailer,std::string const & suffix)
```

AST · строки 530–554

```
532 Объявляет — std::string r = tn_holder<R>::type_name( "" );
534 Если ( !suffix.empty() )
536   Обновляет r операцией += с '('
538   Если ( suffix[ 0 ] == ' ' )
540     Обновляет r операцией += с suffix.substr( 1 )
542   Иначе
544     Обновляет r операцией += с suffix
547   Обновляет r операцией += с ')'
550 Обновляет r операцией += с '(' + tn_add_each<A...>() + ')'
551 Обновляет r операцией += с trailer
553 Возвращает r
```

<a id="sym-1634846"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 558 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 558–561

```
560 Возвращает detail::function_type_name( tn_identity<R(A...)>(), "", suffix )
```

<a id="sym-1634847"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 568 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 568–571

```
570 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const", suffix )
```

<a id="sym-1634848"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 576 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 576–579

```
578 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " volatile", suffix )
```

<a id="sym-1634849"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 584 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 584–587

```
586 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const volatile", suffix )
```

<a id="sym-1634850"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 596 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 596–599

```
598 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " &", suffix )
```

<a id="sym-1634851"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 604 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 604–607

```
606 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const &", suffix )
```

<a id="sym-1634852"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 612 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 612–615

```
614 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " volatile &", suffix )
```

<a id="sym-1634853"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 620 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 620–623

```
622 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const volatile &", suffix )
```

<a id="sym-1634854"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 628 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 628–631

```
630 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " &&", suffix )
```

<a id="sym-1634855"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 636 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 636–639

```
638 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const &&", suffix )
```

<a id="sym-1634856"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 644 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 644–647

```
646 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " volatile &&", suffix )
```

<a id="sym-1634857"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 652 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 652–655

```
654 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const volatile &&", suffix )
```

<a id="sym-1634858"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 664 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 664–667

```
666 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " noexcept", suffix )
```

<a id="sym-1634859"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 672 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 672–675

```
674 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const noexcept", suffix )
```

<a id="sym-1634860"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 680 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 680–683

```
682 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " volatile noexcept", suffix )
```

<a id="sym-1634861"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 688 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 688–691

```
690 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const volatile noexcept", suffix )
```

<a id="sym-1634862"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 696 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 696–699

```
698 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " & noexcept", suffix )
```

<a id="sym-1634863"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 704 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 704–707

```
706 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const & noexcept", suffix )
```

<a id="sym-1634864"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 712 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 712–715

```
714 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " volatile & noexcept", suffix )
```

<a id="sym-1634865"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 720 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 720–723

```
722 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const volatile & noexcept", suffix )
```

<a id="sym-1634866"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 728 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 728–731

```
730 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " && noexcept", suffix )
```

<a id="sym-1634867"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 736 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 736–739

```
738 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const && noexcept", suffix )
```

<a id="sym-1634868"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 744 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 744–747

```
746 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " volatile && noexcept", suffix )
```

<a id="sym-1634869"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 752 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 752–755

```
754 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const volatile && noexcept", suffix )
```

<a id="sym-1634870"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 766 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 766–769

```
768 Возвращает tn_holder<T>::type_name( "*" + suffix )
```

<a id="sym-1634871"></a>

## boost::core::detail::array_prefix_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 774 · function

```
std::pair<std::string,std::string> boost::core::detail::array_prefix_suffix(tn_identity<T>)
```

AST · строки 774–777

```
776 Возвращает std::pair<std::string, std::string>( tn_holder<T>::type_name( "" ), "" )
```

<a id="sym-1634872"></a>

## boost::core::detail::array_prefix_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 779 · function

```
std::pair<std::string,std::string> boost::core::detail::array_prefix_suffix(tn_identity<T[N]>)
```

AST · строки 779–786

```
781 Объявляет — std::pair<std::string, std::string> r = detail::array_prefix_suffix( tn_identity<T>() );
783 Записывает в r.second значение '[' + tn_to_string( N ) + ']' + r.second
785 Возвращает r
```

<a id="sym-1634873"></a>

## boost::core::detail::array_type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 788 · function

```
std::string boost::core::detail::array_type_name(tn_identity<T[]>,std::string const & suffix)
```

AST · строки 788–800

```
790 Объявляет — std::pair<std::string, std::string> r = detail::array_prefix_suffix( tn_identity<T>() );
792 Если ( suffix.empty() )
794   Возвращает r.first + "[]" + r.second
796 Иначе
798   Возвращает r.first + '(' + suffix + ")[]" + r.second
```

<a id="sym-1634874"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 804 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 804–807

```
806 Возвращает detail::array_type_name( tn_identity<T[]>(), suffix )
```

<a id="sym-1634875"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 812 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 812–815

```
814 Возвращает detail::array_type_name( tn_identity<T const[]>(), suffix )
```

<a id="sym-1634876"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 820 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 820–823

```
822 Возвращает detail::array_type_name( tn_identity<T volatile[]>(), suffix )
```

<a id="sym-1634877"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 828 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 828–831

```
830 Возвращает detail::array_type_name( tn_identity<T const volatile[]>(), suffix )
```

<a id="sym-1634878"></a>

## boost::core::detail::array_type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 834 · function

```
std::string boost::core::detail::array_type_name(tn_identity<T[N]>,std::string const & suffix)
```

AST · строки 834–846

```
836 Объявляет — std::pair<std::string, std::string> r = detail::array_prefix_suffix( tn_identity<T[N]>() );
838 Если ( suffix.empty() )
840   Возвращает r.first + r.second
842 Иначе
844   Возвращает r.first + '(' + suffix + ")" + r.second
```

<a id="sym-1634879"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 850 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 850–853

```
852 Возвращает detail::array_type_name( tn_identity<T[N]>(), suffix )
```

<a id="sym-1634880"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 858 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 858–861

```
860 Возвращает detail::array_type_name( tn_identity<T const[N]>(), suffix )
```

<a id="sym-1634881"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 866 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 866–869

```
868 Возвращает detail::array_type_name( tn_identity<T volatile[N]>(), suffix )
```

<a id="sym-1634882"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 874 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 874–877

```
876 Возвращает detail::array_type_name( tn_identity<T const volatile[N]>(), suffix )
```

<a id="sym-1634883"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 886 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 886–889

```
888 Возвращает tn_holder<R>::type_name( ' ' + tn_holder<T>::type_name( "" ) + "::*" + suffix )
```

<a id="sym-1634884"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 896 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 896–899

```
898 Возвращает detail::function_type_name( tn_identity<R(A...)>(), "", ' ' + tn_holder<T>::type_name( "" ) + "::*" + suffix )
```

<a id="sym-1634885"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 904 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 904–907

```
906 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const", ' ' + tn_holder<T>::type_name( "" ) + "::*" + suffix )
```

<a id="sym-1634886"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 912 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 912–915

```
914 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " volatile", ' ' + tn_holder<T>::type_name( "" ) + "::*" + suffix )
```

<a id="sym-1634887"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 920 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 920–923

```
922 Возвращает detail::function_type_name( tn_identity<R(A...)>(), " const volatile", ' ' + tn_holder<T>::type_name( "" ) + "::*" + suffix )
```

<a id="sym-1634888"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 934 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 934–938

```
936 Объявляет — std::string tn = sequence_template_name< L<Ch, std::char_traits<Ch>, std::allocator<Ch> > >();
937 Возвращает tn + '<' + tn_holder<Ch>::type_name( "" ) + '>' + suffix
```

<a id="sym-1634889"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 943 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 943–946

```
945 Возвращает "std::string" + suffix
```

<a id="sym-1634890"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 951 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 951–954

```
953 Возвращает "std::wstring" + suffix
```

<a id="sym-1634891"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 961 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 961–964

```
963 Возвращает "std::u16string" + suffix
```

<a id="sym-1634892"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 973 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 973–976

```
975 Возвращает "std::u32string" + suffix
```

<a id="sym-1634893"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 985 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 985–988

```
987 Возвращает "std::u8string" + suffix
```

<a id="sym-1634894"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 997 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 997–1001

```
999 Объявляет — std::string tn = sequence_template_name< L<Ch, std::char_traits<Ch> > >();
1000 Возвращает tn + '<' + tn_holder<Ch>::type_name( "" ) + '>' + suffix
```

<a id="sym-1634895"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1007 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 1007–1010

```
1009 Возвращает "std::ostream" + suffix
```

<a id="sym-1634896"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1017 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 1017–1020

```
1019 Возвращает "std::string_view" + suffix
```

<a id="sym-1634897"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1025 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 1025–1028

```
1027 Возвращает "std::wstring_view" + suffix
```

<a id="sym-1634898"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1035 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 1035–1038

```
1037 Возвращает "std::u16string_view" + suffix
```

<a id="sym-1634899"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1047 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 1047–1050

```
1049 Возвращает "std::u32string_view" + suffix
```

<a id="sym-1634900"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1059 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 1059–1062

```
1061 Возвращает "std::u8string_view" + suffix
```

<a id="sym-1634901"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1075 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 1075–1081

```
1077 Объявляет — std::string tn = detail::class_template_name< L<T...> >();
1078 Объявляет — std::string st = tn_add_each<T...>();
1080 Возвращает tn + '<' + st + '>' + suffix
```

<a id="sym-1634902"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1088 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 1088–1092

```
1090 Объявляет — std::string tn = detail::class_template_name< L<T1> >();
1091 Возвращает tn + '<' + tn_holder<T1>::type_name( "" ) + '>' + suffix
```

<a id="sym-1634903"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1097 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 1097–1101

```
1099 Объявляет — std::string tn = detail::class_template_name< L<T1, T2> >();
1100 Возвращает tn + '<' + tn_holder<T1>::type_name( "" ) + ", " + tn_holder<T2>::type_name( "" ) + '>' + suffix
```

<a id="sym-1634904"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1110 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 1110–1114

```
1112 Объявляет — std::string tn = detail::sequence_template_name< L<T, std::allocator<T> > >();
1113 Возвращает tn + '<' + tn_holder<T>::type_name( "" ) + '>' + suffix
```

<a id="sym-1634905"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1121 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST с фрагментами · строки 1121–1125

```
1123 Объявляет — std::string tn = detail::set_template_name< L<T, std::less<T>, std::allocator<T> > >();
1124 Возвращает tn + '<' + tn_holder<T>::type_name( "" ) + '>' + suffix
```

<a id="sym-1634906"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1132 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST с фрагментами · строки 1132–1136

```
1134 Объявляет — std::string tn = detail::map_template_name< L<T, U, std::less<T>, std::allocator<std::pair<T const, U> > > >();
1135 Возвращает tn + '<' + tn_holder<T>::type_name( "" ) + ", " + tn_holder<U>::type_name( "" ) + '>' + suffix
```

<a id="sym-1634907"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1145 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 1145–1149

```
1147 Объявляет — std::string tn = detail::set_template_name< L<T, std::hash<T>, std::equal_to<T>, std::allocator<T> > >();
1148 Возвращает tn + '<' + tn_holder<T>::type_name( "" ) + '>' + suffix
```

<a id="sym-1634908"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1156 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 1156–1160

```
1158 Объявляет — std::string tn = detail::map_template_name< L<T, U, std::hash<T>, std::equal_to<T>, std::allocator<std::pair<T const, U> > > >();
1159 Возвращает tn + '<' + tn_holder<T>::type_name( "" ) + ", " + tn_holder<U>::type_name( "" ) + '>' + suffix
```

<a id="sym-1634909"></a>

## boost::core::detail::tn_holder::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1169 · function

```
std::string boost::core::detail::tn_holder::type_name(std::string const & suffix)
```

AST · строки 1169–1173

```
1171 Объявляет — std::string tn = detail::array_template_name< L<T, N> >();
1172 Возвращает tn + '<' + tn_holder<T>::type_name( "" ) + ", " + tn_to_string( N ) + '>' + suffix
```

<a id="sym-1634910"></a>

## boost::core::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/type_name.hpp, строка 1178 · function

```
std::string boost::core::type_name()
```

AST · строки 1178–1181

```
1180 Возвращает core::detail::tn_holder<T>::type_name( "" )
```

<a id="sym-1634911"></a>

## boost::core::typeinfo::typeinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/typeinfo.hpp, строка 36 · prototype

```
boost::core::typeinfo::typeinfo(typeinfo const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634912"></a>

## boost::core::typeinfo::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/typeinfo.hpp, строка 37 · prototype

```
typeinfo & boost::core::typeinfo::operator =(typeinfo const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1634913"></a>

## boost::core::typeinfo::typeinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/typeinfo.hpp, строка 44 · function

```
boost::core::typeinfo::typeinfo(char const * name,void (* lib_id)())
```

AST · строки 44–46

```
44 Инициализирует — : name_( name ), lib_id_( lib_id )
45 Пустое тело функции.
```

<a id="sym-1634914"></a>

## boost::core::typeinfo::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/typeinfo.hpp, строка 48 · function

```
bool boost::core::typeinfo::operator ==(typeinfo const & rhs) const
```

AST · строки 48–59

```
50 Ветка препроцессора — #if ( defined(_WIN32) || defined(__CYGWIN__) ) && ( defined(__GNUC__) || defined(__clang__) ) && !defined(BOOST_DISABLE_CURRENT_FUNCTION)
52   Возвращает lib_id_ == rhs.lib_id_? this == &rhs: std::strcmp( name_, rhs.name_ ) == 0
54   Ветка препроцессора — #else
56     Возвращает this == &rhs
```

<a id="sym-1634915"></a>

## boost::core::typeinfo::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/typeinfo.hpp, строка 61 · function

```
bool boost::core::typeinfo::operator !=(typeinfo const & rhs) const
```

AST · строки 61–64

```
63 Возвращает !( *this == rhs )
```

<a id="sym-1634916"></a>

## boost::core::typeinfo::before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/typeinfo.hpp, строка 66 · function

```
bool boost::core::typeinfo::before(typeinfo const & rhs) const
```

AST · строки 66–77

```
68 Ветка препроцессора — #if ( defined(_WIN32) || defined(__CYGWIN__) ) && ( defined(__GNUC__) || defined(__clang__) ) && !defined(BOOST_DISABLE_CURRENT_FUNCTION)
70   Возвращает lib_id_ == rhs.lib_id_? std::less< typeinfo const* >()( this, &rhs ): std::strcmp( name_, rhs.name_ ) < 0
72   Ветка препроцессора — #else
74     Возвращает std::less< typeinfo const* >()( this, &rhs )
```

<a id="sym-1634917"></a>

## boost::core::typeinfo::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/typeinfo.hpp, строка 79 · function

```
char const * boost::core::typeinfo::name() const
```

AST · строки 79–82

```
81 Возвращает name_
```

<a id="sym-1634918"></a>

## boost::core::demangled_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/typeinfo.hpp, строка 85 · function

```
char const * boost::core::demangled_name(core::typeinfo const & ti)
```

Возвращает результат ti.name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает ti.name()
```

<a id="sym-1634919"></a>

## boost::detail::core_typeid_::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/typeinfo.hpp, строка 99 · function

```
char const * boost::detail::core_typeid_::name()
```

AST · строки 99–102

```
101 Возвращает BOOST_CURRENT_FUNCTION
```

<a id="sym-1634920"></a>

## boost::detail::core_typeid_lib_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/typeinfo.hpp, строка 105 · function

```
BOOST_SYMBOL_VISIBLE void boost::detail::core_typeid_lib_id()
```

AST · строки 105–107

```
106 Пустое тело функции.
```

<a id="sym-1634921"></a>

## boost::core::demangled_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/typeinfo.hpp, строка 154 · function

```
std::string boost::core::demangled_name(core::typeinfo const & ti)
```

AST · строки 154–157

```
156 Возвращает core::demangle( ti.name() )
```

<a id="sym-1634922"></a>

## __cxxabiv1::__cxa_get_globals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/uncaught_exceptions.hpp, строка 92 · prototype

```
__cxa_eh_globals * __cxxabiv1::__cxa_get_globals()
```

Реализация для этой записи пока не установлена.

<a id="sym-1634923"></a>

## __cxxabiv1::__cxa_get_globals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/uncaught_exceptions.hpp, строка 94 · prototype

```
__cxa_eh_globals * __cxxabiv1::__cxa_get_globals()
```

Реализация для этой записи пока не установлена.

<a id="sym-1634924"></a>

## boost::core::detail::_getptd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/uncaught_exceptions.hpp, строка 107 · prototype

```
void * boost::core::detail::_getptd()
```

Реализация для этой записи пока не установлена.

<a id="sym-1634925"></a>

## boost::core::uncaught_exceptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/uncaught_exceptions.hpp, строка 125 · function

```
unsigned int boost::core::uncaught_exceptions()
```

AST · строки 125–144

```
127 Ветка препроцессора — #if defined(BOOST_CORE_HAS_UNCAUGHT_EXCEPTIONS)
129   Возвращает static_cast< unsigned int >(std::uncaught_exceptions())
130   Ветка препроцессора — #elif defined(BOOST_CORE_HAS_CXA_GET_GLOBALS)
132     Объявляет — unsigned int count;
133     Вызывает std::memcpy(&count, reinterpret_cast< const unsigned char* >(::abi::__cxa_get_globals()) + sizeof(void*), sizeof(count))
134     Возвращает count
135     Ветка препроцессора — #elif defined(BOOST_CORE_HAS_GETPTD)
137       Объявляет — unsigned int count;
138       Вызывает std::memcpy(&count, static_cast< const unsigned char* >(boost::core::detail::_getptd()) + (sizeof(void*) == 8u ? 0x100 : 0x90), sizeof(count))
139       Возвращает count
140       Ветка препроцессора — #else
142         Возвращает static_cast< unsigned int >(std::uncaught_exception())
```

<a id="sym-1634926"></a>

## boost::core::verbose_terminate_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/core/verbose_terminate_handler.hpp, строка 27 · function

```
BOOST_NORETURN void boost::core::verbose_terminate_handler()
```

AST · строки 27–83

```
29 Вызывает std::set_terminate( 0 )
31 Ветка препроцессора — #if defined(BOOST_NO_EXCEPTIONS)
33   Вызывает std::fputs( "std::terminate called with exceptions disabled\n", stderr )
35   Ветка препроцессора — #else
37     Защищённый блок — try
39       Выбрасывает исключение — throw;
41       Обработчик исключения — catch( std::exception const& x )
43         Ветка препроцессора — #if defined(BOOST_NO_RTTI)
45           Объявляет — char const * typeid_name = "unknown (RTTI is disabled)";
47           Ветка препроцессора — #else
49             Объявляет — char const * typeid_name = typeid( x ).name();
51             Объявляет — boost::core::scoped_demangled_name typeid_demangled_name( typeid_name );
53             Если ( typeid_demangled_name.get() != 0 )
55               Записывает в typeid_name значение typeid_demangled_name.get()
60         Объявляет — boost::source_location loc = boost::get_throw_location( x );
62         Вызывает std::fprintf( stderr, "std::terminate called after throwing an exception:\n\n" "      type: %s\n" "    what(): %s\n" "  location: %s:%lu:%lu in function '%s'\n", typeid_name, x.what(), loc.file_name(), static_cast<unsigned long>( loc.line() ), static_cast<unsigned long>( loc.column() ), loc.function_name() )
74       Обработчик исключения — catch( ... )
76         Вызывает std::fputs( "std::terminate called after throwing an unknown exception\n", stderr )
81 Вызывает std::fflush( stdout )
82 Вызывает std::abort()
```

<a id="sym-1634927"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 61 · function

```
push_coroutine boost::coroutines::push_coroutine::push_coroutine(detail::synthesized_t::flag_t,impl_type & impl)
```

AST · строки 61–63

```
61 Инициализирует — : impl_( & impl)
63 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1634928"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 66 · function

```
boost::coroutines::push_coroutine::push_coroutine()
```

Границы Ctags · строки 66–68

```
68 Пустое тело функции.
```

<a id="sym-1634929"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 74 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(coroutine_fn,attributes const &=attributes ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635093) · [вариант 2](symbols-1636.md#sym-1635095) · [вариант 3](symbols-1636.md#sym-1635097)

<a id="sym-1634930"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 78 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(coroutine_fn,attributes const &,StackAllocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635094) · [вариант 2](symbols-1636.md#sym-1635096) · [вариант 3](symbols-1636.md#sym-1635098)

<a id="sym-1634931"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 83 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn),attributes const &=attributes ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635099) · [вариант 2](symbols-1636.md#sym-1635101) · [вариант 3](symbols-1636.md#sym-1635103) · [вариант 4](symbols-1636.md#sym-1635111) · [вариант 5](symbols-1636.md#sym-1635113) · [вариант 6](symbols-1636.md#sym-1635115)

<a id="sym-1634932"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 87 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn),attributes const &,StackAllocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635100) · [вариант 2](symbols-1636.md#sym-1635102) · [вариант 3](symbols-1636.md#sym-1635104) · [вариант 4](symbols-1636.md#sym-1635112) · [вариант 5](symbols-1636.md#sym-1635114) · [вариант 6](symbols-1636.md#sym-1635116)

<a id="sym-1634933"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 92 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(Fn fn,attributes const &=attributes ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635105) · [вариант 2](symbols-1636.md#sym-1635107) · [вариант 3](symbols-1636.md#sym-1635109)

<a id="sym-1634934"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 96 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(Fn fn,attributes const &,StackAllocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635106) · [вариант 2](symbols-1636.md#sym-1635108) · [вариант 3](symbols-1636.md#sym-1635110)

<a id="sym-1634935"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 101 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn),attributes const &=attributes ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635099) · [вариант 2](symbols-1636.md#sym-1635101) · [вариант 3](symbols-1636.md#sym-1635103) · [вариант 4](symbols-1636.md#sym-1635111) · [вариант 5](symbols-1636.md#sym-1635113) · [вариант 6](symbols-1636.md#sym-1635115)

<a id="sym-1634936"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 105 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn),attributes const &,StackAllocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635100) · [вариант 2](symbols-1636.md#sym-1635102) · [вариант 3](symbols-1636.md#sym-1635104) · [вариант 4](symbols-1636.md#sym-1635112) · [вариант 5](symbols-1636.md#sym-1635114) · [вариант 6](symbols-1636.md#sym-1635116)

<a id="sym-1634937"></a>

## boost::coroutines::push_coroutine::~push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 110 · function

```
boost::coroutines::push_coroutine::~push_coroutine()
```

AST · строки 110–117

```
112 Если ( 0 != impl_)
114   Вызывает impl_->destroy()
115   Записывает в impl_ значение 0
```

<a id="sym-1634938"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 119 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (push_coroutine)other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 119–121

```
121 Вызывает swap( other)
```

<a id="sym-1634939"></a>

## boost::coroutines::push_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 123 · function

```
push_coroutine & boost::coroutines::push_coroutine::operator =(BOOST_RV_REF (push_coroutine)other)
```

Границы Ctags · строки 123–128

```
125 Объявляет — push_coroutine tmp( boost::move( other) );
126 Вызывает swap( tmp)
127 Возвращает * this
```

<a id="sym-1634940"></a>

## boost::coroutines::push_coroutine::BOOST_EXPLICIT_OPERATOR_BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 130 · prototype

```
boost::coroutines::push_coroutine::BOOST_EXPLICIT_OPERATOR_BOOL()
```

[Одноимённые определения макроса](macros.md#macro-69)

<a id="sym-1634941"></a>

## boost::coroutines::push_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 132 · function

```
bool boost::coroutines::push_coroutine::operator !() const
```

AST · строки 132–133

```
133 Возвращает 0 == impl_ || impl_->is_complete()
```

<a id="sym-1634942"></a>

## boost::coroutines::push_coroutine::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 135 · function

```
void boost::coroutines::push_coroutine::swap(push_coroutine & other)
```

Передаёт управление std::swap с аргументами  impl_, other.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 135–136

```
136 Вызывает std::swap( impl_, other.impl_)
```

<a id="sym-1634943"></a>

## boost::coroutines::push_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 138 · function

```
push_coroutine & boost::coroutines::push_coroutine::operator ()(Arg arg)
```

Границы Ctags · строки 138–144

```
140 Вызывает BOOST_ASSERT( * this)
142 Вызывает impl_->push( arg)
143 Возвращает * this
```

<a id="sym-1634944"></a>

## boost::coroutines::push_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 158 · function

```
boost::coroutines::push_coroutine::iterator::iterator()
```

AST · строки 158–160

```
158 Инициализирует — : c_( 0)
160 Пустое тело функции.
```

<a id="sym-1634945"></a>

## boost::coroutines::push_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 162 · function

```
boost::coroutines::push_coroutine::iterator::iterator(push_coroutine<Arg> * c)
```

AST · строки 162–164

```
162 Инициализирует — : c_( c)
164 Пустое тело функции.
```

<a id="sym-1634946"></a>

## boost::coroutines::push_coroutine::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 166 · function

```
iterator & boost::coroutines::push_coroutine::iterator::operator =(Arg a)
```

Границы Ctags · строки 166–171

```
168 Вызывает BOOST_ASSERT( c_)
169 Если ( ! ( * c_)( a) )
169   Записывает в c_ значение 0
170 Возвращает * this
```

<a id="sym-1634947"></a>

## boost::coroutines::push_coroutine::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 173 · function

```
bool boost::coroutines::push_coroutine::iterator::operator ==(iterator const & other) const
```

Результат определяет оператор == для левого операнда other.c_ и правого операнда c_.

AST · строки 173–174

```
174 Возвращает other.c_ == c_
```

<a id="sym-1634948"></a>

## boost::coroutines::push_coroutine::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 176 · function

```
bool boost::coroutines::push_coroutine::iterator::operator !=(iterator const & other) const
```

Результат определяет оператор != для левого операнда other.c_ и правого операнда c_.

AST · строки 176–177

```
177 Возвращает other.c_ != c_
```

<a id="sym-1634949"></a>

## boost::coroutines::push_coroutine::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 179 · function

```
iterator & boost::coroutines::push_coroutine::iterator::operator *()
```

Границы Ctags · строки 179–180

```
180 Возвращает * this
```

<a id="sym-1634950"></a>

## boost::coroutines::push_coroutine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 182 · function

```
iterator & boost::coroutines::push_coroutine::iterator::operator ++()
```

Границы Ctags · строки 182–183

```
183 Возвращает * this
```

<a id="sym-1634951"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 206 · function

```
push_coroutine boost::coroutines::push_coroutine::push_coroutine(detail::synthesized_t::flag_t,impl_type & impl)
```

AST · строки 206–208

```
206 Инициализирует — : impl_( & impl)
208 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1634952"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 211 · function

```
boost::coroutines::push_coroutine::push_coroutine()
```

Границы Ctags · строки 211–213

```
213 Пустое тело функции.
```

<a id="sym-1634953"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 219 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(coroutine_fn,attributes const &=attributes ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635093) · [вариант 2](symbols-1636.md#sym-1635095) · [вариант 3](symbols-1636.md#sym-1635097)

<a id="sym-1634954"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 223 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(coroutine_fn,attributes const &,StackAllocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635094) · [вариант 2](symbols-1636.md#sym-1635096) · [вариант 3](symbols-1636.md#sym-1635098)

<a id="sym-1634955"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 228 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn),attributes const &=attributes ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635099) · [вариант 2](symbols-1636.md#sym-1635101) · [вариант 3](symbols-1636.md#sym-1635103) · [вариант 4](symbols-1636.md#sym-1635111) · [вариант 5](symbols-1636.md#sym-1635113) · [вариант 6](symbols-1636.md#sym-1635115)

<a id="sym-1634956"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 232 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn),attributes const &,StackAllocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635100) · [вариант 2](symbols-1636.md#sym-1635102) · [вариант 3](symbols-1636.md#sym-1635104) · [вариант 4](symbols-1636.md#sym-1635112) · [вариант 5](symbols-1636.md#sym-1635114) · [вариант 6](symbols-1636.md#sym-1635116)

<a id="sym-1634957"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 237 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(Fn,attributes const &=attributes ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635105) · [вариант 2](symbols-1636.md#sym-1635107) · [вариант 3](symbols-1636.md#sym-1635109)

<a id="sym-1634958"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 241 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(Fn,attributes const &,StackAllocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635106) · [вариант 2](symbols-1636.md#sym-1635108) · [вариант 3](symbols-1636.md#sym-1635110)

<a id="sym-1634959"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 246 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn),attributes const &=attributes ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635099) · [вариант 2](symbols-1636.md#sym-1635101) · [вариант 3](symbols-1636.md#sym-1635103) · [вариант 4](symbols-1636.md#sym-1635111) · [вариант 5](symbols-1636.md#sym-1635113) · [вариант 6](symbols-1636.md#sym-1635115)

<a id="sym-1634960"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 250 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn),attributes const &,StackAllocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635100) · [вариант 2](symbols-1636.md#sym-1635102) · [вариант 3](symbols-1636.md#sym-1635104) · [вариант 4](symbols-1636.md#sym-1635112) · [вариант 5](symbols-1636.md#sym-1635114) · [вариант 6](symbols-1636.md#sym-1635116)

<a id="sym-1634961"></a>

## boost::coroutines::push_coroutine::~push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 255 · function

```
boost::coroutines::push_coroutine::~push_coroutine()
```

AST · строки 255–262

```
257 Если ( 0 != impl_)
259   Вызывает impl_->destroy()
260   Записывает в impl_ значение 0
```

<a id="sym-1634962"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 264 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (push_coroutine)other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 264–266

```
266 Вызывает swap( other)
```

<a id="sym-1634963"></a>

## boost::coroutines::push_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 268 · function

```
push_coroutine & boost::coroutines::push_coroutine::operator =(BOOST_RV_REF (push_coroutine)other)
```

Границы Ctags · строки 268–273

```
270 Объявляет — push_coroutine tmp( boost::move( other) );
271 Вызывает swap( tmp)
272 Возвращает * this
```

<a id="sym-1634964"></a>

## boost::coroutines::push_coroutine::BOOST_EXPLICIT_OPERATOR_BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 275 · prototype

```
boost::coroutines::push_coroutine::BOOST_EXPLICIT_OPERATOR_BOOL()
```

[Одноимённые определения макроса](macros.md#macro-69)

<a id="sym-1634965"></a>

## boost::coroutines::push_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 277 · function

```
bool boost::coroutines::push_coroutine::operator !() const
```

AST · строки 277–278

```
278 Возвращает 0 == impl_ || impl_->is_complete()
```

<a id="sym-1634966"></a>

## boost::coroutines::push_coroutine::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 280 · function

```
void boost::coroutines::push_coroutine::swap(push_coroutine & other)
```

Передаёт управление std::swap с аргументами  impl_, other.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 280–281

```
281 Вызывает std::swap( impl_, other.impl_)
```

<a id="sym-1634967"></a>

## boost::coroutines::push_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 283 · function

```
push_coroutine & boost::coroutines::push_coroutine::operator ()(Arg & arg)
```

Границы Ctags · строки 283–289

```
285 Вызывает BOOST_ASSERT( * this)
287 Вызывает impl_->push( arg)
288 Возвращает * this
```

<a id="sym-1634968"></a>

## boost::coroutines::push_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 303 · function

```
boost::coroutines::push_coroutine::iterator::iterator()
```

AST · строки 303–305

```
303 Инициализирует — : c_( 0)
305 Пустое тело функции.
```

<a id="sym-1634969"></a>

## boost::coroutines::push_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 307 · function

```
boost::coroutines::push_coroutine::iterator::iterator(push_coroutine<Arg &> * c)
```

AST · строки 307–309

```
307 Инициализирует — : c_( c)
309 Пустое тело функции.
```

<a id="sym-1634970"></a>

## boost::coroutines::push_coroutine::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 311 · function

```
iterator & boost::coroutines::push_coroutine::iterator::operator =(Arg & a)
```

Границы Ctags · строки 311–316

```
313 Вызывает BOOST_ASSERT( c_)
314 Если ( ! ( * c_)( a) )
314   Записывает в c_ значение 0
315 Возвращает * this
```

<a id="sym-1634971"></a>

## boost::coroutines::push_coroutine::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 318 · function

```
bool boost::coroutines::push_coroutine::iterator::operator ==(iterator const & other) const
```

Результат определяет оператор == для левого операнда other.c_ и правого операнда c_.

AST · строки 318–319

```
319 Возвращает other.c_ == c_
```

<a id="sym-1634972"></a>

## boost::coroutines::push_coroutine::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 321 · function

```
bool boost::coroutines::push_coroutine::iterator::operator !=(iterator const & other) const
```

Результат определяет оператор != для левого операнда other.c_ и правого операнда c_.

AST · строки 321–322

```
322 Возвращает other.c_ != c_
```

<a id="sym-1634973"></a>

## boost::coroutines::push_coroutine::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 324 · function

```
iterator & boost::coroutines::push_coroutine::iterator::operator *()
```

Границы Ctags · строки 324–325

```
325 Возвращает * this
```

<a id="sym-1634974"></a>

## boost::coroutines::push_coroutine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 327 · function

```
iterator & boost::coroutines::push_coroutine::iterator::operator ++()
```

Границы Ctags · строки 327–328

```
328 Возвращает * this
```

<a id="sym-1634975"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 351 · function

```
push_coroutine boost::coroutines::push_coroutine::push_coroutine(detail::synthesized_t::flag_t,impl_type & impl)
```

AST · строки 351–353

```
351 Инициализирует — : impl_( & impl)
353 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1634976"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 356 · function

```
boost::coroutines::push_coroutine::push_coroutine()
```

Границы Ctags · строки 356–358

```
358 Пустое тело функции.
```

<a id="sym-1634977"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 364 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(coroutine_fn,attributes const &=attributes ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635093) · [вариант 2](symbols-1636.md#sym-1635095) · [вариант 3](symbols-1636.md#sym-1635097)

<a id="sym-1634978"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 368 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(coroutine_fn,attributes const &,StackAllocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635094) · [вариант 2](symbols-1636.md#sym-1635096) · [вариант 3](symbols-1636.md#sym-1635098)

<a id="sym-1634979"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 373 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn),attributes const &=attributes ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635099) · [вариант 2](symbols-1636.md#sym-1635101) · [вариант 3](symbols-1636.md#sym-1635103) · [вариант 4](symbols-1636.md#sym-1635111) · [вариант 5](symbols-1636.md#sym-1635113) · [вариант 6](symbols-1636.md#sym-1635115)

<a id="sym-1634980"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 377 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn),attributes const &,StackAllocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635100) · [вариант 2](symbols-1636.md#sym-1635102) · [вариант 3](symbols-1636.md#sym-1635104) · [вариант 4](symbols-1636.md#sym-1635112) · [вариант 5](symbols-1636.md#sym-1635114) · [вариант 6](symbols-1636.md#sym-1635116)

<a id="sym-1634981"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 382 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(Fn,attributes const &=attributes ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635105) · [вариант 2](symbols-1636.md#sym-1635107) · [вариант 3](symbols-1636.md#sym-1635109)

<a id="sym-1634982"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 386 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(Fn,attributes const &,StackAllocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635106) · [вариант 2](symbols-1636.md#sym-1635108) · [вариант 3](symbols-1636.md#sym-1635110)

<a id="sym-1634983"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 391 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn),attributes const &=attributes ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635099) · [вариант 2](symbols-1636.md#sym-1635101) · [вариант 3](symbols-1636.md#sym-1635103) · [вариант 4](symbols-1636.md#sym-1635111) · [вариант 5](symbols-1636.md#sym-1635113) · [вариант 6](symbols-1636.md#sym-1635115)

<a id="sym-1634984"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 395 · prototype

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn),attributes const &,StackAllocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635100) · [вариант 2](symbols-1636.md#sym-1635102) · [вариант 3](symbols-1636.md#sym-1635104) · [вариант 4](symbols-1636.md#sym-1635112) · [вариант 5](symbols-1636.md#sym-1635114) · [вариант 6](symbols-1636.md#sym-1635116)

<a id="sym-1634985"></a>

## boost::coroutines::push_coroutine::~push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 400 · function

```
boost::coroutines::push_coroutine::~push_coroutine()
```

AST · строки 400–407

```
402 Если ( 0 != impl_)
404   Вызывает impl_->destroy()
405   Записывает в impl_ значение 0
```

<a id="sym-1634986"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 409 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (push_coroutine)other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 409–411

```
411 Вызывает swap( other)
```

<a id="sym-1634987"></a>

## boost::coroutines::push_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 413 · function

```
push_coroutine & boost::coroutines::push_coroutine::operator =(BOOST_RV_REF (push_coroutine)other)
```

Границы Ctags · строки 413–418

```
415 Объявляет — push_coroutine tmp( boost::move( other) );
416 Вызывает swap( tmp)
417 Возвращает * this
```

<a id="sym-1634988"></a>

## boost::coroutines::push_coroutine::BOOST_EXPLICIT_OPERATOR_BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 420 · prototype

```
boost::coroutines::push_coroutine::BOOST_EXPLICIT_OPERATOR_BOOL()
```

[Одноимённые определения макроса](macros.md#macro-69)

<a id="sym-1634989"></a>

## boost::coroutines::push_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 422 · function

```
bool boost::coroutines::push_coroutine::operator !() const
```

AST · строки 422–423

```
423 Возвращает 0 == impl_ || impl_->is_complete()
```

<a id="sym-1634990"></a>

## boost::coroutines::push_coroutine::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 425 · function

```
void boost::coroutines::push_coroutine::swap(push_coroutine & other)
```

Передаёт управление std::swap с аргументами  impl_, other.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 425–426

```
426 Вызывает std::swap( impl_, other.impl_)
```

<a id="sym-1634991"></a>

## boost::coroutines::push_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 428 · function

```
push_coroutine & boost::coroutines::push_coroutine::operator ()()
```

Границы Ctags · строки 428–434

```
430 Вызывает BOOST_ASSERT( * this)
432 Вызывает impl_->push()
433 Возвращает * this
```

<a id="sym-1634992"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 459 · function

```
pull_coroutine boost::coroutines::pull_coroutine::pull_coroutine(detail::synthesized_t::flag_t,impl_type & impl)
```

AST · строки 459–461

```
459 Инициализирует — : impl_( & impl)
461 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1634993"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 464 · function

```
boost::coroutines::pull_coroutine::pull_coroutine()
```

Границы Ctags · строки 464–466

```
466 Пустое тело функции.
```

<a id="sym-1634994"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 472 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(coroutine_fn fn,attributes const & attrs=attributes ())
```

AST · строки 472–496

```
473 Инициализирует — : impl_( 0)
477 Объявляет — stack_context stack_ctx;
478 Объявляет — stack_allocator stack_alloc;
480 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
481 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
483 Операция — typedef detail::pull_coroutine_object< push_coroutine< R >, R, coroutine_fn, stack_allocator > object_t;
487 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
488 Вызывает BOOST_ASSERT( 0 != size)
489 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
490 Вызывает BOOST_ASSERT( 0 != sp)
492 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
494 Вызывает BOOST_ASSERT( impl_)
495 Вызывает impl_->pull()
```

<a id="sym-1634995"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 499 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(coroutine_fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 499–523

```
501 Инициализирует — : impl_( 0)
505 Объявляет — stack_context stack_ctx;
507 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
508 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
510 Операция — typedef detail::pull_coroutine_object< push_coroutine< R >, R, coroutine_fn, StackAllocator > object_t;
514 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
515 Вызывает BOOST_ASSERT( 0 != size)
516 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
517 Вызывает BOOST_ASSERT( 0 != sp)
519 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
521 Вызывает BOOST_ASSERT( impl_)
522 Вызывает impl_->pull()
```

<a id="sym-1634996"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 526 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs=attributes ())
```

AST · строки 526–550

```
527 Инициализирует — : impl_( 0)
531 Объявляет — stack_context stack_ctx;
532 Объявляет — stack_allocator stack_alloc;
534 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
535 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
537 Операция — typedef detail::pull_coroutine_object< push_coroutine< R >, R, Fn, stack_allocator > object_t;
541 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
542 Вызывает BOOST_ASSERT( 0 != size)
543 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
544 Вызывает BOOST_ASSERT( 0 != sp)
546 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
548 Вызывает BOOST_ASSERT( impl_)
549 Вызывает impl_->pull()
```

<a id="sym-1634997"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 553 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 553–577

```
555 Инициализирует — : impl_( 0)
559 Объявляет — stack_context stack_ctx;
561 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
562 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
564 Операция — typedef detail::pull_coroutine_object< push_coroutine< R >, R, Fn, StackAllocator > object_t;
568 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
569 Вызывает BOOST_ASSERT( 0 != size)
570 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
571 Вызывает BOOST_ASSERT( 0 != sp)
573 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
575 Вызывает BOOST_ASSERT( impl_)
576 Вызывает impl_->pull()
```

<a id="sym-1634998"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 580 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(Fn fn,attributes const & attrs=attributes ())
```

AST · строки 580–604

```
581 Инициализирует — : impl_( 0)
585 Объявляет — stack_context stack_ctx;
586 Объявляет — stack_allocator stack_alloc;
588 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
589 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
591 Операция — typedef detail::pull_coroutine_object< push_coroutine< R >, R, Fn, stack_allocator > object_t;
595 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
596 Вызывает BOOST_ASSERT( 0 != size)
597 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
598 Вызывает BOOST_ASSERT( 0 != sp)
600 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
602 Вызывает BOOST_ASSERT( impl_)
603 Вызывает impl_->pull()
```

<a id="sym-1634999"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 607 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(Fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 607–631

```
609 Инициализирует — : impl_( 0)
613 Объявляет — stack_context stack_ctx;
615 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
616 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
618 Операция — typedef detail::pull_coroutine_object< push_coroutine< R >, R, Fn, StackAllocator > object_t;
622 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
623 Вызывает BOOST_ASSERT( 0 != size)
624 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
625 Вызывает BOOST_ASSERT( 0 != sp)
627 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
629 Вызывает BOOST_ASSERT( impl_)
630 Вызывает impl_->pull()
```

<a id="sym-1635000"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 634 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs=attributes ())
```

AST · строки 634–658

```
635 Инициализирует — : impl_( 0)
639 Объявляет — stack_context stack_ctx;
640 Объявляет — stack_allocator stack_alloc;
642 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
643 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
645 Операция — typedef detail::pull_coroutine_object< push_coroutine< R >, R, Fn, stack_allocator > object_t;
649 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
650 Вызывает BOOST_ASSERT( 0 != size)
651 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
652 Вызывает BOOST_ASSERT( 0 != sp)
654 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
656 Вызывает BOOST_ASSERT( impl_)
657 Вызывает impl_->pull()
```

