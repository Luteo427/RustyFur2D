# Записи 1745001–1746000

[По модулям](README.md) · [Предыдущий том](symbols-1745.md) · [Следующий том](symbols-1747.md)

<a id="sym-1745001"></a>

## boost::signals2::detail::call_with_tuple_args::m_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/variadic_slot_invoker.hpp, строка 101 · function

```
R boost::signals2::detail::call_with_tuple_args::m_invoke(Func & func,unsigned_meta_array<indices...>,const BOOST_SIGNALS2_TUPLE<Args...> & args,typename boost::enable_if<boost::is_void<typename Func::result_type>>::type * =0) const
```

AST · строки 101–107

```
105 Вызывает func(BOOST_SIGNALS2_GET<indices>(args)...)
106 Возвращает R()
```

<a id="sym-1745002"></a>

## boost::signals2::detail::call_with_tuple_args::m_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/variadic_slot_invoker.hpp, строка 113 · function

```
R boost::signals2::detail::call_with_tuple_args::m_invoke(Func & func,unsigned_meta_array<>,const BOOST_SIGNALS2_TUPLE<> &,typename boost::enable_if<boost::is_void<typename Func::result_type>>::type * =0) const
```

AST · строки 113–119

```
117 Вызывает func()
118 Возвращает R()
```

<a id="sym-1745003"></a>

## boost::signals2::detail::variadic_slot_invoker::variadic_slot_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/variadic_slot_invoker.hpp, строка 128 · function

```
boost::signals2::detail::variadic_slot_invoker::variadic_slot_invoker(Args &...args)
```

AST · строки 128–129

```
128 Инициализирует — : _args(args...)
129 Пустое тело функции.
```

<a id="sym-1745004"></a>

## boost::signals2::detail::variadic_slot_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/variadic_slot_invoker.hpp, строка 131 · function

```
result_type boost::signals2::detail::variadic_slot_invoker::operator ()(const ConnectionBodyType & connectionBody) const
```

AST · строки 131–135

```
133 Возвращает call_with_tuple_args<result_type>()(connectionBody->slot().slot_function(), _args, mpl::size_t<sizeof...(Args)>())
```

<a id="sym-1745005"></a>

## boost::signals2::dummy_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/dummy_mutex.hpp, строка 21 · function

```
void boost::signals2::dummy_mutex::lock()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1745006"></a>

## boost::signals2::dummy_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/dummy_mutex.hpp, строка 22 · function

```
bool boost::signals2::dummy_mutex::try_lock()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1745007"></a>

## boost::signals2::dummy_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/dummy_mutex.hpp, строка 23 · function

```
void boost::signals2::dummy_mutex::unlock()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1745008"></a>

## boost::signals2::expired_slot::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/expired_slot.hpp, строка 23 · function

```
char const * boost::signals2::expired_slot::what() const
```

AST · строки 23–26

```
25 Возвращает "boost::signals2::expired_slot"
```

<a id="sym-1745009"></a>

## boost::signals2::no_slots_error::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/last_value.hpp, строка 29 · function

```
const char * boost::signals2::no_slots_error::what() const
```

AST · строки 29–29

```
29 Возвращает "boost::signals2::no_slots_error"
```

<a id="sym-1745010"></a>

## boost::signals2::last_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/last_value.hpp, строка 38 · function

```
T boost::signals2::last_value::operator ()(InputIterator first,InputIterator last) const
```

AST с фрагментами · строки 38–57

```
40 Если (first == last)
42   Вызывает boost::throw_exception(no_slots_error())
44 Объявляет — optional<T> value;
45 Цикл с условием — while (first != last)
47   Операция — BOOST_TRY { value = boost::move_if_not_lvalue_reference<T>(*first)
51 Вложенное определение — BOOST_CATCH(const expired_slot &) {}
52 Операция — BOOST_CATCH_END ++
```

<a id="sym-1745011"></a>

## boost::signals2::last_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/last_value.hpp, строка 65 · function

```
result_type boost::signals2::last_value::operator ()(InputIterator first,InputIterator last) const
```

AST с фрагментами · строки 65–78

```
67 Цикл с условием — while (first != last)
69   Операция — BOOST_TRY { *first
73 Вложенное определение — BOOST_CATCH(const expired_slot &) {}
74 Операция — BOOST_CATCH_END ++
```

<a id="sym-1745012"></a>

## boost::signals2::optional_last_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/optional_last_value.hpp, строка 29 · function

```
optional<T> boost::signals2::optional_last_value::operator ()(InputIterator first,InputIterator last) const
```

AST с фрагментами · строки 29–43

```
31 Объявляет — optional<T> value;
32 Цикл с условием — while (first != last)
34   Операция — BOOST_TRY { value = boost::move_if_not_lvalue_reference<T>(*first)
38 Вложенное определение — BOOST_CATCH(const expired_slot &) {}
39 Операция — BOOST_CATCH_END ++
```

<a id="sym-1745013"></a>

## boost::signals2::optional_last_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/optional_last_value.hpp, строка 52 · function

```
result_type boost::signals2::optional_last_value::operator ()(InputIterator first,InputIterator last) const
```

AST с фрагментами · строки 52–65

```
54 Цикл с условием — while (first != last)
56   Операция — BOOST_TRY { *first
60 Вложенное определение — BOOST_CATCH(const expired_slot &) {}
61 Операция — BOOST_CATCH_END ++
```

<a id="sym-1745014"></a>

## boost::signals2::detail::do_postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/postconstructible.hpp, строка 30 · prototype

```
void boost::signals2::detail::do_postconstruct(const boost::signals2::postconstructible_adl_barrier::postconstructible * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745015"></a>

## boost::signals2::postconstructible_adl_barrier::adl_postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/postconstructible.hpp, строка 40 · function

```
void boost::signals2::postconstructible_adl_barrier::adl_postconstruct(const shared_ptr<T> &,postconstructible * p)
```

Передаёт управление p->postconstruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает p->postconstruct()
```

<a id="sym-1745016"></a>

## boost::signals2::postconstructible_adl_barrier::postconstructible::postconstructible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/postconstructible.hpp, строка 45 · function

```
boost::signals2::postconstructible_adl_barrier::postconstructible::postconstructible()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1745017"></a>

## boost::signals2::postconstructible_adl_barrier::postconstructible::~postconstructible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/postconstructible.hpp, строка 46 · function

```
boost::signals2::postconstructible_adl_barrier::postconstructible::~postconstructible()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1745018"></a>

## boost::signals2::postconstructible_adl_barrier::postconstructible::postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/postconstructible.hpp, строка 47 · prototype

```
void boost::signals2::postconstructible_adl_barrier::postconstructible::postconstruct()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745019"></a>

## boost::signals2::predestructible_adl_barrier::predestructible::predestructible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/predestructible.hpp, строка 29 · function

```
boost::signals2::predestructible_adl_barrier::predestructible::predestructible()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1745020"></a>

## boost::signals2::predestructible_adl_barrier::adl_postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/predestructible.hpp, строка 32 · function

```
void boost::signals2::predestructible_adl_barrier::adl_postconstruct(const shared_ptr<T> &,...)
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-1745021"></a>

## boost::signals2::predestructible_adl_barrier::adl_predestruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/predestructible.hpp, строка 34 · function

```
void boost::signals2::predestructible_adl_barrier::adl_predestruct(predestructible * p)
```

Передаёт управление p->predestruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает p->predestruct()
```

<a id="sym-1745022"></a>

## boost::signals2::predestructible_adl_barrier::predestructible::~predestructible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/predestructible.hpp, строка 38 · function

```
boost::signals2::predestructible_adl_barrier::predestructible::~predestructible()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1745023"></a>

## boost::signals2::predestructible_adl_barrier::predestructible::predestruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/predestructible.hpp, строка 39 · prototype

```
void boost::signals2::predestructible_adl_barrier::predestructible::predestruct()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745024"></a>

## boost::signals2::signal::signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/preprocessed_signal.hpp, строка 52 · function

```
boost::signals2::signal::signal(const Combiner & combiner_arg=Combiner (),const GroupCompare & group_compare=GroupCompare ())
```

AST · строки 52–54

```
52 Инициализирует — : base_type(combiner_arg, group_compare)
54 Пустое тело функции.
```

<a id="sym-1745025"></a>

## boost::signals2::signal::signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/preprocessed_signal.hpp, строка 56 · function

```
boost::signals2::signal::signal(signal && other)
```

AST · строки 56–56

```
56 Инициализирует — : base_type(std::move(other))
56 Пустое тело функции.
```

<a id="sym-1745026"></a>

## boost::signals2::signal::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/preprocessed_signal.hpp, строка 57 · function

```
signal & boost::signals2::signal::operator =(signal && other)
```

Границы Ctags · строки 57–57

```
57 Вызывает base_type::operator=(std::move(other))
57 Возвращает *this
```

<a id="sym-1745027"></a>

## boost::signals2::slot::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/preprocessed_slot.hpp, строка 57 · function

```
boost::signals2::slot::slot(const F & f)
```

AST · строки 57–58

```
57 Инициализирует — : base_type(f)
58 Пустое тело функции.
```

<a id="sym-1745028"></a>

## boost::signals2::shared_connection_block::shared_connection_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/shared_connection_block.hpp, строка 25 · function

```
boost::signals2::shared_connection_block::shared_connection_block(const signals2::connection & conn=signals2::connection (),bool initially_blocked=true)
```

AST · строки 25–30

```
26 Инициализирует — : _weak_connection_body(conn._weak_connection_body)
29 Если (initially_blocked)
29   Вызывает block()
```

<a id="sym-1745029"></a>

## boost::signals2::shared_connection_block::block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/shared_connection_block.hpp, строка 31 · function

```
void boost::signals2::shared_connection_block::block()
```

AST · строки 31–43

```
33 Если (blocking())
33   Завершает вызов без значения
34 Объявляет — boost::shared_ptr<detail::connection_body_base> connection_body(_weak_connection_body.lock());
35 Если (connection_body == 0)
39   Вызывает _blocker.reset(static_cast<int*>(0))
40   Завершает вызов без значения
42 Записывает в _blocker значение connection_body->get_blocker()
```

<a id="sym-1745030"></a>

## boost::signals2::shared_connection_block::unblock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/shared_connection_block.hpp, строка 44 · function

```
void boost::signals2::shared_connection_block::unblock()
```

Передаёт управление _blocker.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает _blocker.reset()
```

<a id="sym-1745031"></a>

## boost::signals2::shared_connection_block::blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/shared_connection_block.hpp, строка 48 · function

```
bool boost::signals2::shared_connection_block::blocking() const
```

AST · строки 48–52

```
50 Объявляет — shared_ptr<void> empty;
51 Возвращает _blocker < empty || empty < _blocker
```

<a id="sym-1745032"></a>

## boost::signals2::shared_connection_block::connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/shared_connection_block.hpp, строка 53 · function

```
signals2::connection boost::signals2::shared_connection_block::connection() const
```

Возвращает результат signals2::connection с аргументами _weak_connection_body. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает signals2::connection(_weak_connection_body)
```

<a id="sym-1745033"></a>

## boost::signals2::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/signal.hpp, строка 53 · function

```
void boost::signals2::swap(signal<Signature,Combiner,Group,GroupCompare,SlotFunction,ExtendedSlotFunction,Mutex> & sig1,signal<Signature,Combiner,Group,GroupCompare,SlotFunction,ExtendedSlotFunction,Mutex> & sig2)
```

Передаёт управление sig1.swap с аргументами sig2. Сам вызов записан как отдельная инструкция.

AST · строки 53–58

```
57 Вызывает sig1.swap(sig2)
```

<a id="sym-1745034"></a>

## boost::signals2::signal_base::~signal_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/signal_base.hpp, строка 26 · function

```
boost::signals2::signal_base::~signal_base()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1745035"></a>

## boost::signals2::signal_base::lock_pimpl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/signal_base.hpp, строка 28 · prototype

```
shared_ptr<void> boost::signals2::signal_base::lock_pimpl() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745036"></a>

## boost::signals2::detail::lock_weak_ptr_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/slot_base.hpp, строка 41 · function

```
result_type boost::signals2::detail::lock_weak_ptr_visitor::operator ()(const WeakPtr & wp) const
```

Возвращает результат wp.lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает wp.lock()
```

<a id="sym-1745037"></a>

## boost::signals2::detail::lock_weak_ptr_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/slot_base.hpp, строка 47 · function

```
result_type boost::signals2::detail::lock_weak_ptr_visitor::operator ()(const weak_ptr<trackable_pointee> &) const
```

AST · строки 47–50

```
49 Возвращает boost::shared_ptr<void>()
```

<a id="sym-1745038"></a>

## boost::signals2::detail::expired_weak_ptr_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/slot_base.hpp, строка 57 · function

```
bool boost::signals2::detail::expired_weak_ptr_visitor::operator ()(const WeakPtr & wp) const
```

Возвращает результат wp.expired без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает wp.expired()
```

<a id="sym-1745039"></a>

## boost::signals2::slot_base::tracked_objects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/slot_base.hpp, строка 70 · function

```
const tracked_container_type & boost::signals2::slot_base::tracked_objects() const
```

Границы Ctags · строки 70–70

```
70 Возвращает _tracked_objects
```

<a id="sym-1745040"></a>

## boost::signals2::slot_base::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/slot_base.hpp, строка 71 · function

```
locked_container_type boost::signals2::slot_base::lock() const
```

AST · строки 71–84

```
73 Объявляет — locked_container_type locked_objects;
74 Объявляет — tracked_container_type::const_iterator it;
75 Цикл — for(it = tracked_objects().begin(); it != tracked_objects().end(); ++it)
77   Вызывает locked_objects.push_back(apply_visitor(detail::lock_weak_ptr_visitor(), *it))
78   Если (apply_visitor(detail::expired_weak_ptr_visitor(), *it))
80     Вызывает boost::throw_exception(expired_slot())
83 Возвращает locked_objects
```

<a id="sym-1745041"></a>

## boost::signals2::slot_base::expired

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/slot_base.hpp, строка 85 · function

```
bool boost::signals2::slot_base::expired() const
```

AST · строки 85–93

```
87 Объявляет — tracked_container_type::const_iterator it;
88 Цикл — for(it = tracked_objects().begin(); it != tracked_objects().end(); ++it)
90   Если (apply_visitor(detail::expired_weak_ptr_visitor(), *it))
90     Возвращает true
92 Возвращает false
```

<a id="sym-1745042"></a>

## boost::signals2::slot_base::track_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/slot_base.hpp, строка 97 · function

```
void boost::signals2::slot_base::track_signal(const signal_base & signal)
```

AST · строки 97–100

```
99 Вызывает _tracked_objects.push_back(signal.lock_pimpl())
```

<a id="sym-1745043"></a>

## boost::signals2::trackable::trackable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/trackable.hpp, строка 40 · function

```
boost::signals2::trackable::trackable()
```

AST · строки 40–40

```
40 Инициализирует — : _tracked_ptr(static_cast<detail::trackable_pointee*>(0))
40 Пустое тело функции.
```

<a id="sym-1745044"></a>

## boost::signals2::trackable::trackable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/trackable.hpp, строка 41 · function

```
boost::signals2::trackable::trackable(const trackable &)
```

AST · строки 41–41

```
41 Инициализирует — : _tracked_ptr(static_cast<detail::trackable_pointee*>(0))
41 Пустое тело функции.
```

<a id="sym-1745045"></a>

## boost::signals2::trackable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/trackable.hpp, строка 42 · function

```
trackable & boost::signals2::trackable::operator =(const trackable &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 42–45

```
44 Возвращает *this
```

<a id="sym-1745046"></a>

## boost::signals2::trackable::~trackable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/trackable.hpp, строка 46 · function

```
boost::signals2::trackable::~trackable()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1745047"></a>

## boost::signals2::trackable::get_weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/trackable.hpp, строка 49 · function

```
weak_ptr<detail::trackable_pointee> boost::signals2::trackable::get_weak_ptr() const
```

AST · строки 49–52

```
51 Возвращает _tracked_ptr
```

<a id="sym-1745048"></a>

## boost::detail::lsp_array_base::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_local_shared_array.hpp, строка 22 · function

```
void boost::detail::lsp_array_base::set(sp_counted_base * base)
```

AST · строки 22–24

```
23 Записывает в count_ значение shared_count(base)
```

<a id="sym-1745049"></a>

## boost::detail::lsp_array_base::local_cb_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_local_shared_array.hpp, строка 26 · function

```
void boost::detail::lsp_array_base::local_cb_destroy()
```

AST · строки 26–28

```
27 Вызывает shared_count().swap(count_)
```

<a id="sym-1745050"></a>

## boost::detail::lsp_array_base::local_cb_get_shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_local_shared_array.hpp, строка 30 · function

```
shared_count boost::detail::lsp_array_base::local_cb_get_shared_count() const
```

AST · строки 30–33

```
32 Возвращает count_
```

<a id="sym-1745051"></a>

## boost::detail::lsp_array_state::lsp_array_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_local_shared_array.hpp, строка 44 · function

```
boost::detail::lsp_array_state::lsp_array_state(const U & other,std::size_t size)
```

AST · строки 44–45

```
45 Инициализирует — : sp_array_state<A>(other, size)
45 Пустое тело функции.
```

<a id="sym-1745052"></a>

## boost::detail::lsp_array_state::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_local_shared_array.hpp, строка 47 · function

```
lsp_array_base & boost::detail::lsp_array_state::base()
```

Границы Ctags · строки 47–49

```
48 Возвращает base_
```

<a id="sym-1745053"></a>

## boost::detail::lsp_size_array_state::lsp_size_array_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_local_shared_array.hpp, строка 60 · function

```
boost::detail::lsp_size_array_state::lsp_size_array_state(const U & other,std::size_t size)
```

AST · строки 60–61

```
61 Инициализирует — : sp_size_array_state<A, N>(other, size)
61 Пустое тело функции.
```

<a id="sym-1745054"></a>

## boost::detail::lsp_size_array_state::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_local_shared_array.hpp, строка 63 · function

```
lsp_array_base & boost::detail::lsp_size_array_state::base()
```

Границы Ctags · строки 63–65

```
64 Возвращает base_
```

<a id="sym-1745055"></a>

## boost::allocate_local_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_local_shared_array.hpp, строка 76 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,local_shared_ptr<T>>::type boost::allocate_local_shared(const A & allocator,std::size_t count)
```

AST · строки 76–91

```
78 Операция — typedef typename detail::sp_array_element<T>::type element;
79 Операция — typedef typename allocator_rebind<A, element>::type other;
80 Операция — typedef detail::lsp_array_state<other> state;
81 Операция — typedef detail::sp_array_base<state> base;
82 Объявляет — detail::sp_array_result<other, base> result(allocator, count);
83 Объявляет — base* node = result.get();
84 Объявляет — element* start = detail::sp_array_start<element>(node);
85 Операция — ::new(static_cast<void*>(node)) base(allocator, start, count)
86 Объявляет — detail::lsp_array_base& local = node->state().base();
87 Вызывает local.set(node)
88 Вызывает result.release()
89 Возвращает local_shared_ptr<T>(detail::lsp_internal_constructor_tag(), start, &local)
```

<a id="sym-1745056"></a>

## boost::allocate_local_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_local_shared_array.hpp, строка 96 · function

```
std::enable_if<detail::sp_is_bounded_array<T>::value,local_shared_ptr<T>>::type boost::allocate_local_shared(const A & allocator)
```

AST · строки 96–114

```
98 Операция — enum { count = std::extent<T>::value }
101 Операция — typedef typename detail::sp_array_element<T>::type element;
102 Операция — typedef typename allocator_rebind<A, element>::type other;
103 Операция — typedef detail::lsp_size_array_state<other, count> state;
104 Операция — typedef detail::sp_array_base<state> base;
105 Объявляет — detail::sp_array_result<other, base> result(allocator, count);
106 Объявляет — base* node = result.get();
107 Объявляет — element* start = detail::sp_array_start<element>(node);
108 Операция — ::new(static_cast<void*>(node)) base(allocator, start, count)
109 Объявляет — detail::lsp_array_base& local = node->state().base();
110 Вызывает local.set(node)
111 Вызывает result.release()
112 Возвращает local_shared_ptr<T>(detail::lsp_internal_constructor_tag(), start, &local)
```

<a id="sym-1745057"></a>

## boost::allocate_local_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_local_shared_array.hpp, строка 119 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,local_shared_ptr<T>>::type boost::allocate_local_shared(const A & allocator,std::size_t count,const typename std::remove_extent<T>::type & value)
```

AST · строки 119–135

```
122 Операция — typedef typename detail::sp_array_element<T>::type element;
123 Операция — typedef typename allocator_rebind<A, element>::type other;
124 Операция — typedef detail::lsp_array_state<other> state;
125 Операция — typedef detail::sp_array_base<state> base;
126 Объявляет — detail::sp_array_result<other, base> result(allocator, count);
127 Объявляет — base* node = result.get();
128 Объявляет — element* start = detail::sp_array_start<element>(node);
129 Операция — ::new(static_cast<void*>(node)) base(allocator, start, count, value)
130 Объявляет — detail::lsp_array_base& local = node->state().base();
131 Вызывает local.set(node)
132 Вызывает result.release()
133 Возвращает local_shared_ptr<T>(detail::lsp_internal_constructor_tag(), start, &local)
```

<a id="sym-1745058"></a>

## boost::allocate_local_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_local_shared_array.hpp, строка 140 · function

```
std::enable_if<detail::sp_is_bounded_array<T>::value,local_shared_ptr<T>>::type boost::allocate_local_shared(const A & allocator,const typename std::remove_extent<T>::type & value)
```

AST · строки 140–159

```
143 Операция — enum { count = std::extent<T>::value }
146 Операция — typedef typename detail::sp_array_element<T>::type element;
147 Операция — typedef typename allocator_rebind<A, element>::type other;
148 Операция — typedef detail::lsp_size_array_state<other, count> state;
149 Операция — typedef detail::sp_array_base<state> base;
150 Объявляет — detail::sp_array_result<other, base> result(allocator, count);
151 Объявляет — base* node = result.get();
152 Объявляет — element* start = detail::sp_array_start<element>(node);
153 Операция — ::new(static_cast<void*>(node)) base(allocator, start, count, value)
154 Объявляет — detail::lsp_array_base& local = node->state().base();
155 Вызывает local.set(node)
156 Вызывает result.release()
157 Возвращает local_shared_ptr<T>(detail::lsp_internal_constructor_tag(), start, &local)
```

<a id="sym-1745059"></a>

## boost::allocate_local_shared_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_local_shared_array.hpp, строка 164 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,local_shared_ptr<T>>::type boost::allocate_local_shared_noinit(const A & allocator,std::size_t count)
```

AST · строки 164–168

```
166 Возвращает boost::allocate_local_shared<T>(boost::noinit_adapt(allocator), count)
```

<a id="sym-1745060"></a>

## boost::allocate_local_shared_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_local_shared_array.hpp, строка 173 · function

```
std::enable_if<detail::sp_is_bounded_array<T>::value,local_shared_ptr<T>>::type boost::allocate_local_shared_noinit(const A & allocator)
```

AST · строки 173–176

```
175 Возвращает boost::allocate_local_shared<T>(boost::noinit_adapt(allocator))
```

<a id="sym-1745061"></a>

## boost::detail::sp_objects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 57 · function

```
std::size_t boost::detail::sp_objects(std::size_t size)
```

AST · строки 57–60

```
59 Возвращает (size + sizeof(T) - 1) / sizeof(T)
```

<a id="sym-1745062"></a>

## boost::detail::sp_array_state::sp_array_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 68 · function

```
boost::detail::sp_array_state::sp_array_state(const U & _allocator,std::size_t _size)
```

AST · строки 68–70

```
69 Инициализирует — : allocator_(_allocator), size_(_size)
70 Пустое тело функции.
```

<a id="sym-1745063"></a>

## boost::detail::sp_array_state::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 72 · function

```
A & boost::detail::sp_array_state::allocator()
```

Границы Ctags · строки 72–74

```
73 Возвращает allocator_
```

<a id="sym-1745064"></a>

## boost::detail::sp_array_state::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 76 · function

```
std::size_t boost::detail::sp_array_state::size() const
```

AST · строки 76–78

```
77 Возвращает size_
```

<a id="sym-1745065"></a>

## boost::detail::sp_size_array_state::sp_size_array_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 91 · function

```
boost::detail::sp_size_array_state::sp_size_array_state(const U & _allocator,std::size_t)
```

AST · строки 91–92

```
92 Инициализирует — : allocator_(_allocator)
92 Пустое тело функции.
```

<a id="sym-1745066"></a>

## boost::detail::sp_size_array_state::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 94 · function

```
A & boost::detail::sp_size_array_state::allocator()
```

Границы Ctags · строки 94–96

```
95 Возвращает allocator_
```

<a id="sym-1745067"></a>

## boost::detail::sp_size_array_state::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 98 · function

```
std::size_t boost::detail::sp_size_array_state::size() const
```

AST · строки 98–100

```
99 Возвращает N
```

<a id="sym-1745068"></a>

## boost::detail::sp_array_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 123 · function

```
U * boost::detail::sp_array_start(T * base)
```

AST · строки 123–129

```
125 Операция — enum { size = sp_array_offset<T, U>::value }
128 Возвращает reinterpret_cast<U*>(reinterpret_cast<char*>(base) + size)
```

<a id="sym-1745069"></a>

## boost::detail::sp_array_creator::sp_array_creator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 144 · function

```
boost::detail::sp_array_creator::sp_array_creator(const U & other,std::size_t size)
```

AST · строки 144–146

```
145 Инициализирует — : other_(other), size_(sp_objects<type>(offset + sizeof(element) * size))
146 Пустое тело функции.
```

<a id="sym-1745070"></a>

## boost::detail::sp_array_creator::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 148 · function

```
T * boost::detail::sp_array_creator::create()
```

AST · строки 148–150

```
149 Возвращает reinterpret_cast<T*>(other_.allocate(size_))
```

<a id="sym-1745071"></a>

## boost::detail::sp_array_creator::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 152 · function

```
void boost::detail::sp_array_creator::destroy(T * base)
```

AST · строки 152–154

```
153 Вызывает other_.deallocate(reinterpret_cast<type*>(base), size_)
```

<a id="sym-1745072"></a>

## boost::detail::sp_array_base::sp_array_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 170 · function

```
boost::detail::sp_array_base::sp_array_base(const A & other,type * start,std::size_t size)
```

AST · строки 170–175

```
171 Инициализирует — : state_(other, size)
172 Вызывает boost::alloc_construct_n(state_.allocator(), boost::first_scalar(start), state_.size() * sp_array_count<type>::value)
```

<a id="sym-1745073"></a>

## boost::detail::sp_array_base::sp_array_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 178 · function

```
boost::detail::sp_array_base::sp_array_base(const A & other,type * start,std::size_t size,const U & list)
```

AST · строки 178–186

```
179 Инициализирует — : state_(other, size)
180 Операция — enum { count = sp_array_count<type>::value }
183 Вызывает boost::alloc_construct_n(state_.allocator(), boost::first_scalar(start), state_.size() * count, boost::first_scalar(&list), count)
```

<a id="sym-1745074"></a>

## boost::detail::sp_array_base::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 188 · function

```
T & boost::detail::sp_array_base::state()
```

Границы Ctags · строки 188–190

```
189 Возвращает state_
```

<a id="sym-1745075"></a>

## boost::detail::sp_array_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 192 · function

```
void boost::detail::sp_array_base::dispose()
```

AST · строки 192–196

```
193 Вызывает boost::alloc_destroy_n(state_.allocator(), boost::first_scalar(sp_array_start<type>(this)), state_.size() * sp_array_count<type>::value)
```

<a id="sym-1745076"></a>

## boost::detail::sp_array_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 198 · function

```
void boost::detail::sp_array_base::destroy()
```

AST · строки 198–203

```
199 Объявляет — sp_array_creator<allocator, sp_array_base> other(state_.allocator(), state_.size());
201 Вызывает this->~sp_array_base()
202 Вызывает other.destroy(this)
```

<a id="sym-1745077"></a>

## boost::detail::sp_array_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 205 · function

```
void * boost::detail::sp_array_base::get_deleter(const sp_typeinfo_ &)
```

AST · строки 205–207

```
206 Возвращает 0
```

<a id="sym-1745078"></a>

## boost::detail::sp_array_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 209 · function

```
void * boost::detail::sp_array_base::get_local_deleter(const sp_typeinfo_ &)
```

AST · строки 209–212

```
211 Возвращает 0
```

<a id="sym-1745079"></a>

## boost::detail::sp_array_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 214 · function

```
void * boost::detail::sp_array_base::get_untyped_deleter()
```

AST · строки 214–216

```
215 Возвращает 0
```

<a id="sym-1745080"></a>

## boost::detail::sp_array_result::sp_array_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 226 · function

```
boost::detail::sp_array_result::sp_array_result(const U & other,std::size_t size)
```

AST · строки 226–228

```
227 Инициализирует — : creator_(other, size), result_(creator_.create())
228 Пустое тело функции.
```

<a id="sym-1745081"></a>

## boost::detail::sp_array_result::~sp_array_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 230 · function

```
boost::detail::sp_array_result::~sp_array_result()
```

AST · строки 230–234

```
231 Если (result_)
232   Вызывает creator_.destroy(result_)
```

<a id="sym-1745082"></a>

## boost::detail::sp_array_result::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 236 · function

```
T * boost::detail::sp_array_result::get() const
```

AST · строки 236–238

```
237 Возвращает result_
```

<a id="sym-1745083"></a>

## boost::detail::sp_array_result::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 240 · function

```
void boost::detail::sp_array_result::release()
```

Выполняет присваивание result_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–242

```
241 Записывает в result_ значение 0
```

<a id="sym-1745084"></a>

## boost::detail::sp_array_result::sp_array_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 245 · prototype

```
boost::detail::sp_array_result::sp_array_result(const sp_array_result &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745085"></a>

## boost::detail::sp_array_result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 246 · prototype

```
sp_array_result & boost::detail::sp_array_result::operator =(const sp_array_result &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745086"></a>

## boost::allocate_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 256 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,shared_ptr<T>>::type boost::allocate_shared(const A & allocator,std::size_t count)
```

AST · строки 256–269

```
258 Операция — typedef typename detail::sp_array_element<T>::type element;
259 Операция — typedef typename allocator_rebind<A, element>::type other;
260 Операция — typedef detail::sp_array_state<other> state;
261 Операция — typedef detail::sp_array_base<state> base;
262 Объявляет — detail::sp_array_result<other, base> result(allocator, count);
263 Объявляет — base* node = result.get();
264 Объявляет — element* start = detail::sp_array_start<element>(node);
265 Операция — ::new(static_cast<void*>(node)) base(allocator, start, count)
266 Вызывает result.release()
267 Возвращает shared_ptr<T>(detail::sp_internal_constructor_tag(), start, detail::shared_count(static_cast<detail::sp_counted_base*>(node)))
```

<a id="sym-1745087"></a>

## boost::allocate_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 273 · function

```
std::enable_if<detail::sp_is_bounded_array<T>::value,shared_ptr<T>>::type boost::allocate_shared(const A & allocator)
```

AST · строки 273–289

```
275 Операция — enum { count = std::extent<T>::value }
278 Операция — typedef typename detail::sp_array_element<T>::type element;
279 Операция — typedef typename allocator_rebind<A, element>::type other;
280 Операция — typedef detail::sp_size_array_state<other, std::extent<T>::value> state;
281 Операция — typedef detail::sp_array_base<state> base;
282 Объявляет — detail::sp_array_result<other, base> result(allocator, count);
283 Объявляет — base* node = result.get();
284 Объявляет — element* start = detail::sp_array_start<element>(node);
285 Операция — ::new(static_cast<void*>(node)) base(allocator, start, count)
286 Вызывает result.release()
287 Возвращает shared_ptr<T>(detail::sp_internal_constructor_tag(), start, detail::shared_count(static_cast<detail::sp_counted_base*>(node)))
```

<a id="sym-1745088"></a>

## boost::allocate_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 293 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,shared_ptr<T>>::type boost::allocate_shared(const A & allocator,std::size_t count,const typename std::remove_extent<T>::type & value)
```

AST · строки 293–307

```
296 Операция — typedef typename detail::sp_array_element<T>::type element;
297 Операция — typedef typename allocator_rebind<A, element>::type other;
298 Операция — typedef detail::sp_array_state<other> state;
299 Операция — typedef detail::sp_array_base<state> base;
300 Объявляет — detail::sp_array_result<other, base> result(allocator, count);
301 Объявляет — base* node = result.get();
302 Объявляет — element* start = detail::sp_array_start<element>(node);
303 Операция — ::new(static_cast<void*>(node)) base(allocator, start, count, value)
304 Вызывает result.release()
305 Возвращает shared_ptr<T>(detail::sp_internal_constructor_tag(), start, detail::shared_count(static_cast<detail::sp_counted_base*>(node)))
```

<a id="sym-1745089"></a>

## boost::allocate_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 311 · function

```
std::enable_if<detail::sp_is_bounded_array<T>::value,shared_ptr<T>>::type boost::allocate_shared(const A & allocator,const typename std::remove_extent<T>::type & value)
```

AST · строки 311–328

```
314 Операция — enum { count = std::extent<T>::value }
317 Операция — typedef typename detail::sp_array_element<T>::type element;
318 Операция — typedef typename allocator_rebind<A, element>::type other;
319 Операция — typedef detail::sp_size_array_state<other, std::extent<T>::value> state;
320 Операция — typedef detail::sp_array_base<state> base;
321 Объявляет — detail::sp_array_result<other, base> result(allocator, count);
322 Объявляет — base* node = result.get();
323 Объявляет — element* start = detail::sp_array_start<element>(node);
324 Операция — ::new(static_cast<void*>(node)) base(allocator, start, count, value)
325 Вызывает result.release()
326 Возвращает shared_ptr<T>(detail::sp_internal_constructor_tag(), start, detail::shared_count(static_cast<detail::sp_counted_base*>(node)))
```

<a id="sym-1745090"></a>

## boost::allocate_shared_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 332 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,shared_ptr<T>>::type boost::allocate_shared_noinit(const A & allocator,std::size_t count)
```

AST · строки 332–335

```
334 Возвращает boost::allocate_shared<T>(boost::noinit_adapt(allocator), count)
```

<a id="sym-1745091"></a>

## boost::allocate_shared_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_shared_array.hpp, строка 339 · function

```
std::enable_if<detail::sp_is_bounded_array<T>::value,shared_ptr<T>>::type boost::allocate_shared_noinit(const A & allocator)
```

AST · строки 339–342

```
341 Возвращает boost::allocate_shared<T>(boost::noinit_adapt(allocator))
```

<a id="sym-1745092"></a>

## boost::detail::sp_alloc_ptr::sp_alloc_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 63 · function

```
boost::detail::sp_alloc_ptr::sp_alloc_ptr()
```

AST · строки 63–64

```
64 Инициализирует — : p_()
64 Пустое тело функции.
```

<a id="sym-1745093"></a>

## boost::detail::sp_alloc_ptr::sp_alloc_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 67 · function

```
boost::detail::sp_alloc_ptr::sp_alloc_ptr(T * p)
```

AST · строки 67–68

```
68 Инициализирует — : p_(const_cast<typename std::remove_cv<T>::type*>(p))
68 Пустое тело функции.
```

<a id="sym-1745094"></a>

## boost::detail::sp_alloc_ptr::sp_alloc_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 71 · function

```
boost::detail::sp_alloc_ptr::sp_alloc_ptr(std::size_t,P p)
```

AST · строки 71–72

```
72 Инициализирует — : p_(p)
72 Пустое тело функции.
```

<a id="sym-1745095"></a>

## boost::detail::sp_alloc_ptr::sp_alloc_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 74 · function

```
boost::detail::sp_alloc_ptr::sp_alloc_ptr(std::nullptr_t)
```

AST · строки 74–75

```
75 Инициализирует — : p_()
75 Пустое тело функции.
```

<a id="sym-1745096"></a>

## boost::detail::sp_alloc_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 77 · function

```
T & boost::detail::sp_alloc_ptr::operator *() const
```

Границы Ctags · строки 77–79

```
78 Возвращает *p_
```

<a id="sym-1745097"></a>

## boost::detail::sp_alloc_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 81 · function

```
T * boost::detail::sp_alloc_ptr::operator ->() const
```

Возвращает результат boost::to_address с аргументами p_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает boost::to_address(p_)
```

<a id="sym-1745098"></a>

## boost::detail::sp_alloc_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 85 · function

```
boost::detail::sp_alloc_ptr::operator bool() const
```

Границы Ctags · строки 85–87

```
86 Возвращает !!p_
```

<a id="sym-1745099"></a>

## boost::detail::sp_alloc_ptr::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 89 · function

```
bool boost::detail::sp_alloc_ptr::operator !() const
```

Возвращает результат применения оператора ! к p_.

AST · строки 89–91

```
90 Возвращает !p_
```

<a id="sym-1745100"></a>

## boost::detail::sp_alloc_ptr::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 93 · function

```
P boost::detail::sp_alloc_ptr::ptr() const
```

AST · строки 93–95

```
94 Возвращает p_
```

<a id="sym-1745101"></a>

## boost::detail::sp_alloc_ptr::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 97 · function

```
std::size_t boost::detail::sp_alloc_ptr::size()
```

AST · строки 97–99

```
98 Возвращает 1
```

<a id="sym-1745102"></a>

## boost::detail::sp_alloc_ptr::pointer_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 102 · function

```
sp_alloc_ptr boost::detail::sp_alloc_ptr::pointer_to(T & v)
```

AST · строки 102–106

```
103 Возвращает sp_alloc_ptr(1, std::pointer_traits<P>::pointer_to(const_cast<typename std::remove_cv<T>::type&>(v)))
```

<a id="sym-1745103"></a>

## boost::detail::sp_alloc_ptr::sp_alloc_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 118 · function

```
boost::detail::sp_alloc_ptr::sp_alloc_ptr()
```

AST · строки 118–119

```
119 Инициализирует — : p_()
119 Пустое тело функции.
```

<a id="sym-1745104"></a>

## boost::detail::sp_alloc_ptr::sp_alloc_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 121 · function

```
boost::detail::sp_alloc_ptr::sp_alloc_ptr(std::size_t n,P p)
```

AST · строки 121–123

```
122 Инициализирует — : p_(p) , n_(n)
123 Пустое тело функции.
```

<a id="sym-1745105"></a>

## boost::detail::sp_alloc_ptr::sp_alloc_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 125 · function

```
boost::detail::sp_alloc_ptr::sp_alloc_ptr(std::nullptr_t)
```

AST · строки 125–126

```
126 Инициализирует — : p_()
126 Пустое тело функции.
```

<a id="sym-1745106"></a>

## boost::detail::sp_alloc_ptr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 128 · function

```
T & boost::detail::sp_alloc_ptr::operator [](std::size_t i) const
```

Возвращает результат индексирования p_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа p_.

Границы Ctags · строки 128–130

```
129 Возвращает p_[i]
```

<a id="sym-1745107"></a>

## boost::detail::sp_alloc_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 132 · function

```
boost::detail::sp_alloc_ptr::operator bool() const
```

Границы Ctags · строки 132–134

```
133 Возвращает !!p_
```

<a id="sym-1745108"></a>

## boost::detail::sp_alloc_ptr::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 136 · function

```
bool boost::detail::sp_alloc_ptr::operator !() const
```

Возвращает результат применения оператора ! к p_.

AST · строки 136–138

```
137 Возвращает !p_
```

<a id="sym-1745109"></a>

## boost::detail::sp_alloc_ptr::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 140 · function

```
P boost::detail::sp_alloc_ptr::ptr() const
```

AST · строки 140–142

```
141 Возвращает p_
```

<a id="sym-1745110"></a>

## boost::detail::sp_alloc_ptr::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 144 · function

```
std::size_t boost::detail::sp_alloc_ptr::size() const
```

AST · строки 144–146

```
145 Возвращает n_
```

<a id="sym-1745111"></a>

## boost::detail::sp_alloc_ptr::pointer_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 149 · function

```
sp_alloc_ptr boost::detail::sp_alloc_ptr::pointer_to(T & v)
```

AST · строки 149–153

```
150 Возвращает sp_alloc_ptr(n_, std::pointer_traits<P>::pointer_to(const_cast<typename std::remove_cv<T>::type&>(v)))
```

<a id="sym-1745112"></a>

## boost::detail::sp_alloc_ptr::sp_alloc_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 166 · function

```
boost::detail::sp_alloc_ptr::sp_alloc_ptr()
```

AST · строки 166–167

```
167 Инициализирует — : p_()
167 Пустое тело функции.
```

<a id="sym-1745113"></a>

## boost::detail::sp_alloc_ptr::sp_alloc_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 169 · function

```
boost::detail::sp_alloc_ptr::sp_alloc_ptr(std::size_t,P p)
```

AST · строки 169–170

```
170 Инициализирует — : p_(p)
170 Пустое тело функции.
```

<a id="sym-1745114"></a>

## boost::detail::sp_alloc_ptr::sp_alloc_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 172 · function

```
boost::detail::sp_alloc_ptr::sp_alloc_ptr(std::nullptr_t)
```

AST · строки 172–173

```
173 Инициализирует — : p_()
173 Пустое тело функции.
```

<a id="sym-1745115"></a>

## boost::detail::sp_alloc_ptr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 175 · function

```
T & boost::detail::sp_alloc_ptr::operator [](std::size_t i) const
```

Возвращает результат индексирования p_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа p_.

Границы Ctags · строки 175–177

```
176 Возвращает p_[i]
```

<a id="sym-1745116"></a>

## boost::detail::sp_alloc_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 179 · function

```
boost::detail::sp_alloc_ptr::operator bool() const
```

Границы Ctags · строки 179–181

```
180 Возвращает !!p_
```

<a id="sym-1745117"></a>

## boost::detail::sp_alloc_ptr::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 183 · function

```
bool boost::detail::sp_alloc_ptr::operator !() const
```

Возвращает результат применения оператора ! к p_.

AST · строки 183–185

```
184 Возвращает !p_
```

<a id="sym-1745118"></a>

## boost::detail::sp_alloc_ptr::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 187 · function

```
P boost::detail::sp_alloc_ptr::ptr() const
```

AST · строки 187–189

```
188 Возвращает p_
```

<a id="sym-1745119"></a>

## boost::detail::sp_alloc_ptr::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 191 · function

```
std::size_t boost::detail::sp_alloc_ptr::size()
```

AST · строки 191–193

```
192 Возвращает N
```

<a id="sym-1745120"></a>

## boost::detail::sp_alloc_ptr::pointer_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 196 · function

```
sp_alloc_ptr boost::detail::sp_alloc_ptr::pointer_to(T & v)
```

AST · строки 196–200

```
197 Возвращает sp_alloc_ptr(N, std::pointer_traits<P>::pointer_to(const_cast<typename std::remove_cv<T>::type&>(v)))
```

<a id="sym-1745121"></a>

## boost::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 209 · function

```
bool boost::detail::operator ==(const sp_alloc_ptr<T,P> & lhs,const sp_alloc_ptr<T,P> & rhs)
```

AST · строки 209–212

```
211 Возвращает lhs.ptr() == rhs.ptr()
```

<a id="sym-1745122"></a>

## boost::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 216 · function

```
bool boost::detail::operator !=(const sp_alloc_ptr<T,P> & lhs,const sp_alloc_ptr<T,P> & rhs)
```

AST · строки 216–219

```
218 Возвращает !(lhs == rhs)
```

<a id="sym-1745123"></a>

## boost::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 223 · function

```
bool boost::detail::operator ==(const sp_alloc_ptr<T,P> & lhs,std::nullptr_t)
```

AST · строки 223–227

```
226 Возвращает !lhs.ptr()
```

<a id="sym-1745124"></a>

## boost::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 231 · function

```
bool boost::detail::operator ==(std::nullptr_t,const sp_alloc_ptr<T,P> & rhs)
```

AST · строки 231–235

```
234 Возвращает !rhs.ptr()
```

<a id="sym-1745125"></a>

## boost::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 239 · function

```
bool boost::detail::operator !=(const sp_alloc_ptr<T,P> & lhs,std::nullptr_t)
```

AST · строки 239–243

```
242 Возвращает !!lhs.ptr()
```

<a id="sym-1745126"></a>

## boost::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 247 · function

```
bool boost::detail::operator !=(std::nullptr_t,const sp_alloc_ptr<T,P> & rhs)
```

AST · строки 247–251

```
250 Возвращает !!rhs.ptr()
```

<a id="sym-1745127"></a>

## boost::detail::sp_alloc_clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 255 · function

```
void boost::detail::sp_alloc_clear(A & a,typename boost::allocator_pointer<A>::type p,std::size_t,std::false_type)
```

AST · строки 255–259

```
258 Вызывает boost::alloc_destroy(a, boost::to_address(p))
```

<a id="sym-1745128"></a>

## boost::detail::sp_alloc_clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 263 · function

```
void boost::detail::sp_alloc_clear(A & a,typename boost::allocator_pointer<A>::type p,std::size_t n,std::true_type)
```

AST · строки 263–273

```
266 Ветка препроцессора — #if defined(BOOST_MSVC) && BOOST_MSVC < 1800
267   Если (!p)
268     Завершает вызов без значения
271 Вызывает boost::alloc_destroy_n(a, boost::first_scalar(boost::to_address(p)), n * sp_alloc_size<typename A::value_type>::value)
```

<a id="sym-1745129"></a>

## boost::alloc_deleter::alloc_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 289 · function

```
boost::alloc_deleter::alloc_deleter(const allocator & a)
```

AST · строки 289–290

```
290 Инициализирует — : base(empty_init_t(), a)
290 Пустое тело функции.
```

<a id="sym-1745130"></a>

## boost::alloc_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 292 · function

```
void boost::alloc_deleter::operator ()(pointer p)
```

AST · строки 292–295

```
293 Вызывает detail::sp_alloc_clear(base::get(), p.ptr(), p.size(), std::is_array<T>())
294 Вызывает base::get().deallocate(p.ptr(), p.size())
```

<a id="sym-1745131"></a>

## boost::detail::sp_alloc_make::sp_alloc_make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 315 · function

```
boost::detail::sp_alloc_make::sp_alloc_make(const A & a,std::size_t n)
```

AST · строки 315–318

```
316 Инициализирует — : a_(a) , n_(n) , p_(a_.allocate(n))
318 Пустое тело функции.
```

<a id="sym-1745132"></a>

## boost::detail::sp_alloc_make::~sp_alloc_make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 320 · function

```
boost::detail::sp_alloc_make::~sp_alloc_make()
```

AST · строки 320–324

```
321 Если (p_)
322   Вызывает a_.deallocate(p_, n_)
```

<a id="sym-1745133"></a>

## boost::detail::sp_alloc_make::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 326 · function

```
allocator::value_type * boost::detail::sp_alloc_make::get() const
```

Возвращает результат boost::to_address с аргументами p_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–328

```
327 Возвращает boost::to_address(p_)
```

<a id="sym-1745134"></a>

## boost::detail::sp_alloc_make::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 330 · function

```
allocator & boost::detail::sp_alloc_make::state()
```

Границы Ctags · строки 330–332

```
331 Возвращает a_
```

<a id="sym-1745135"></a>

## boost::detail::sp_alloc_make::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 334 · function

```
type boost::detail::sp_alloc_make::release()
```

AST с фрагментами · строки 334–338

```
335 Объявляет — pointer p = p_;
336 Записывает в p_ значение pointer()
337 Возвращает type(typename deleter::pointer(n_, p), deleter(a_))
```

<a id="sym-1745136"></a>

## boost::allocate_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 353 · function

```
std::enable_if<!std::is_array<T>::value,std::unique_ptr<T,alloc_deleter<T,A>>>::type boost::allocate_unique(const A & alloc)
```

AST · строки 353–358

```
355 Объявляет — detail::sp_alloc_make<T, A> c(alloc, 1);
356 Вызывает boost::alloc_construct(c.state(), c.get())
357 Возвращает c.release()
```

<a id="sym-1745137"></a>

## boost::allocate_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 363 · function

```
std::enable_if<!std::is_array<T>::value,std::unique_ptr<T,alloc_deleter<T,A>>>::type boost::allocate_unique(const A & alloc,Args &&...args)
```

AST · строки 363–368

```
365 Объявляет — detail::sp_alloc_make<T, A> c(alloc, 1);
366 Вызывает boost::alloc_construct(c.state(), c.get(), std::forward<Args>(args)...)
367 Возвращает c.release()
```

<a id="sym-1745138"></a>

## boost::allocate_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 373 · function

```
std::enable_if<!std::is_array<T>::value,std::unique_ptr<T,alloc_deleter<T,A>>>::type boost::allocate_unique(const A & alloc,typename detail::sp_type_identity<T>::type && value)
```

AST · строки 373–378

```
375 Объявляет — detail::sp_alloc_make<T, A> c(alloc, 1);
376 Вызывает boost::alloc_construct(c.state(), c.get(), std::move(value))
377 Возвращает c.release()
```

<a id="sym-1745139"></a>

## boost::allocate_unique_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 383 · function

```
boost::allocate_unique_noinit(const A & alloc)
```

AST · строки 383–386

```
385 Возвращает boost::allocate_unique<T, noinit_adaptor<A> >(alloc)
```

<a id="sym-1745140"></a>

## boost::allocate_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 391 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,std::unique_ptr<T,alloc_deleter<T,A>>>::type boost::allocate_unique(const A & alloc,std::size_t size)
```

AST · строки 391–397

```
393 Объявляет — detail::sp_alloc_make<T, A> c(alloc, size);
394 Вызывает boost::alloc_construct_n(c.state(), boost::first_scalar(c.get()), size * detail::sp_alloc_size<T>::value)
396 Возвращает c.release()
```

<a id="sym-1745141"></a>

## boost::allocate_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 403 · function

```
boost::allocate_unique(const A & alloc)
```

AST · строки 403–409

```
405 Объявляет — detail::sp_alloc_make<T, A> c(alloc, std::extent<T>::value);
406 Вызывает boost::alloc_construct_n(c.state(), boost::first_scalar(c.get()), detail::sp_alloc_size<T>::value)
408 Возвращает c.release()
```

<a id="sym-1745142"></a>

## boost::allocate_unique_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 414 · function

```
boost::allocate_unique_noinit(const A & alloc,std::size_t size)
```

AST · строки 414–417

```
416 Возвращает boost::allocate_unique<T, noinit_adaptor<A> >(alloc, size)
```

<a id="sym-1745143"></a>

## boost::allocate_unique_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 423 · function

```
boost::allocate_unique_noinit(const A & alloc)
```

AST · строки 423–426

```
425 Возвращает boost::allocate_unique<T, noinit_adaptor<A> >(alloc)
```

<a id="sym-1745144"></a>

## boost::allocate_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 431 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,std::unique_ptr<T,alloc_deleter<T,A>>>::type boost::allocate_unique(const A & alloc,std::size_t size,const typename std::remove_extent<T>::type & value)
```

AST · строки 431–439

```
434 Объявляет — detail::sp_alloc_make<T, A> c(alloc, size);
435 Вызывает boost::alloc_construct_n(c.state(), boost::first_scalar(c.get()), size * detail::sp_alloc_size<T>::value, boost::first_scalar(&value), detail::sp_alloc_size<typename std::remove_extent<T>::type>::value)
438 Возвращает c.release()
```

<a id="sym-1745145"></a>

## boost::allocate_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 445 · function

```
boost::allocate_unique(const A & alloc,const typename std::remove_extent<T>::type & value)
```

AST · строки 445–453

```
448 Объявляет — detail::sp_alloc_make<T, A> c(alloc, std::extent<T>::value);
449 Вызывает boost::alloc_construct_n(c.state(), boost::first_scalar(c.get()), detail::sp_alloc_size<T>::value, boost::first_scalar(&value), detail::sp_alloc_size<typename std::remove_extent<T>::type>::value)
452 Возвращает c.release()
```

<a id="sym-1745146"></a>

## boost::get_allocator_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/allocate_unique.hpp, строка 458 · function

```
allocator_pointer<typename allocator_rebind<A,typename detail::sp_alloc_value<T>::type>::type>::type boost::get_allocator_pointer(const std::unique_ptr<T,alloc_deleter<U,A>> & p)
```

AST · строки 458–462

```
461 Возвращает p.get().ptr()
```

<a id="sym-1745147"></a>

## boost::atomic_shared_ptr::atomic_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 31 · prototype

```
boost::atomic_shared_ptr::atomic_shared_ptr(const atomic_shared_ptr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745148"></a>

## boost::atomic_shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 32 · prototype

```
atomic_shared_ptr & boost::atomic_shared_ptr::operator =(const atomic_shared_ptr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745149"></a>

## boost::atomic_shared_ptr::compare_exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 36 · function

```
bool boost::atomic_shared_ptr::compare_exchange(shared_ptr<T> & v,shared_ptr<T> w)
```

AST · строки 36–56

```
38 Вызывает l_.lock()
40 Если ( p_._internal_equiv( v ) )
42   Вызывает p_.swap( w )
44   Вызывает l_.unlock()
45   Возвращает true
47 Иначе
49   Объявляет — shared_ptr<T> tmp( p_ );
51   Вызывает l_.unlock()
53   Вызывает tmp.swap( v )
54   Возвращает false
```

<a id="sym-1745150"></a>

## boost::atomic_shared_ptr::atomic_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 60 · function

```
boost::atomic_shared_ptr::atomic_shared_ptr()
```

Границы Ctags · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1745151"></a>

## boost::atomic_shared_ptr::atomic_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 64 · function

```
boost::atomic_shared_ptr::atomic_shared_ptr(shared_ptr<T> p)
```

Границы Ctags · строки 64–67

```
66 Пустое тело функции.
```

<a id="sym-1745152"></a>

## boost::atomic_shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 69 · function

```
atomic_shared_ptr & boost::atomic_shared_ptr::operator =(shared_ptr<T> r)
```

Границы Ctags · строки 69–75

```
71 Объявляет — boost::detail::spinlock::scoped_lock lock( l_ );
72 Вызывает p_.swap( r )
74 Возвращает *this
```

<a id="sym-1745153"></a>

## boost::atomic_shared_ptr::is_lock_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 77 · function

```
bool boost::atomic_shared_ptr::is_lock_free() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–80

```
79 Возвращает false
```

<a id="sym-1745154"></a>

## boost::atomic_shared_ptr::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 82 · function

```
shared_ptr<T> boost::atomic_shared_ptr::load() const
```

AST · строки 82–86

```
84 Объявляет — boost::detail::spinlock::scoped_lock lock( l_ );
85 Возвращает p_
```

<a id="sym-1745155"></a>

## boost::atomic_shared_ptr::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 88 · function

```
shared_ptr<T> boost::atomic_shared_ptr::load(M) const
```

AST · строки 88–92

```
90 Объявляет — boost::detail::spinlock::scoped_lock lock( l_ );
91 Возвращает p_
```

<a id="sym-1745156"></a>

## boost::atomic_shared_ptr::operator shared_ptr<T>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 94 · function

```
boost::atomic_shared_ptr::operator shared_ptr<T>() const
```

Границы Ctags · строки 94–98

```
96 Объявляет — boost::detail::spinlock::scoped_lock lock( l_ );
97 Возвращает p_
```

<a id="sym-1745157"></a>

## boost::atomic_shared_ptr::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 100 · function

```
void boost::atomic_shared_ptr::store(shared_ptr<T> r)
```

AST · строки 100–104

```
102 Объявляет — boost::detail::spinlock::scoped_lock lock( l_ );
103 Вызывает p_.swap( r )
```

<a id="sym-1745158"></a>

## boost::atomic_shared_ptr::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 106 · function

```
void boost::atomic_shared_ptr::store(shared_ptr<T> r,M)
```

AST · строки 106–110

```
108 Объявляет — boost::detail::spinlock::scoped_lock lock( l_ );
109 Вызывает p_.swap( r )
```

<a id="sym-1745159"></a>

## boost::atomic_shared_ptr::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 112 · function

```
shared_ptr<T> boost::atomic_shared_ptr::exchange(shared_ptr<T> r)
```

AST · строки 112–120

```
115 Объявляет — boost::detail::spinlock::scoped_lock lock( l_ );
116 Вызывает p_.swap( r )
119 Возвращает std::move( r )
```

<a id="sym-1745160"></a>

## boost::atomic_shared_ptr::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 122 · function

```
shared_ptr<T> boost::atomic_shared_ptr::exchange(shared_ptr<T> r,M)
```

AST · строки 122–130

```
125 Объявляет — boost::detail::spinlock::scoped_lock lock( l_ );
126 Вызывает p_.swap( r )
129 Возвращает std::move( r )
```

<a id="sym-1745161"></a>

## boost::atomic_shared_ptr::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 132 · function

```
bool boost::atomic_shared_ptr::compare_exchange_weak(shared_ptr<T> & v,const shared_ptr<T> & w,M,M)
```

Возвращает результат compare_exchange с аргументами  v, w . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает compare_exchange( v, w )
```

<a id="sym-1745162"></a>

## boost::atomic_shared_ptr::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 137 · function

```
bool boost::atomic_shared_ptr::compare_exchange_weak(shared_ptr<T> & v,const shared_ptr<T> & w,M)
```

Возвращает результат compare_exchange с аргументами  v, w . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает compare_exchange( v, w )
```

<a id="sym-1745163"></a>

## boost::atomic_shared_ptr::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 142 · function

```
bool boost::atomic_shared_ptr::compare_exchange_weak(shared_ptr<T> & v,const shared_ptr<T> & w)
```

Возвращает результат compare_exchange с аргументами  v, w . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает compare_exchange( v, w )
```

<a id="sym-1745164"></a>

## boost::atomic_shared_ptr::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 147 · function

```
bool boost::atomic_shared_ptr::compare_exchange_strong(shared_ptr<T> & v,const shared_ptr<T> & w,M,M)
```

Возвращает результат compare_exchange с аргументами  v, w . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает compare_exchange( v, w )
```

<a id="sym-1745165"></a>

## boost::atomic_shared_ptr::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 152 · function

```
bool boost::atomic_shared_ptr::compare_exchange_strong(shared_ptr<T> & v,const shared_ptr<T> & w,M)
```

Возвращает результат compare_exchange с аргументами  v, w . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает compare_exchange( v, w )
```

<a id="sym-1745166"></a>

## boost::atomic_shared_ptr::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 157 · function

```
bool boost::atomic_shared_ptr::compare_exchange_strong(shared_ptr<T> & v,const shared_ptr<T> & w)
```

Возвращает результат compare_exchange с аргументами  v, w . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает compare_exchange( v, w )
```

<a id="sym-1745167"></a>

## boost::atomic_shared_ptr::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 162 · function

```
bool boost::atomic_shared_ptr::compare_exchange_weak(shared_ptr<T> & v,shared_ptr<T> && w,M,M)
```

AST · строки 162–165

```
164 Возвращает compare_exchange( v, std::move( w ) )
```

<a id="sym-1745168"></a>

## boost::atomic_shared_ptr::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 167 · function

```
bool boost::atomic_shared_ptr::compare_exchange_weak(shared_ptr<T> & v,shared_ptr<T> && w,M)
```

AST · строки 167–170

```
169 Возвращает compare_exchange( v, std::move( w ) )
```

<a id="sym-1745169"></a>

## boost::atomic_shared_ptr::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 172 · function

```
bool boost::atomic_shared_ptr::compare_exchange_weak(shared_ptr<T> & v,shared_ptr<T> && w)
```

AST · строки 172–175

```
174 Возвращает compare_exchange( v, std::move( w ) )
```

<a id="sym-1745170"></a>

## boost::atomic_shared_ptr::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 177 · function

```
bool boost::atomic_shared_ptr::compare_exchange_strong(shared_ptr<T> & v,shared_ptr<T> && w,M,M)
```

AST · строки 177–180

```
179 Возвращает compare_exchange( v, std::move( w ) )
```

<a id="sym-1745171"></a>

## boost::atomic_shared_ptr::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 182 · function

```
bool boost::atomic_shared_ptr::compare_exchange_strong(shared_ptr<T> & v,shared_ptr<T> && w,M)
```

AST · строки 182–185

```
184 Возвращает compare_exchange( v, std::move( w ) )
```

<a id="sym-1745172"></a>

## boost::atomic_shared_ptr::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/atomic_shared_ptr.hpp, строка 187 · function

```
bool boost::atomic_shared_ptr::compare_exchange_strong(shared_ptr<T> & v,shared_ptr<T> && w)
```

AST · строки 187–190

```
189 Возвращает compare_exchange( v, std::move( w ) )
```

<a id="sym-1745173"></a>

## boost::bad_weak_ptr::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/bad_weak_ptr.hpp, строка 36 · function

```
char const * boost::bad_weak_ptr::what() const
```

AST · строки 36–39

```
38 Возвращает "tr1::bad_weak_ptr"
```

<a id="sym-1745174"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc.hpp, строка 50 · function

```
boost::detail::atomic_count::atomic_count(long v)
```

AST · строки 50–50

```
50 Инициализирует — : value_( v )
50 Пустое тело функции.
```

<a id="sym-1745175"></a>

## boost::detail::atomic_count::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc.hpp, строка 52 · function

```
long boost::detail::atomic_count::operator ++()
```

AST · строки 52–55

```
54 Возвращает __exchange_and_add( &value_, +1 ) + 1
```

<a id="sym-1745176"></a>

## boost::detail::atomic_count::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc.hpp, строка 57 · function

```
long boost::detail::atomic_count::operator --()
```

AST · строки 57–60

```
59 Возвращает __exchange_and_add( &value_, -1 ) - 1
```

<a id="sym-1745177"></a>

## boost::detail::atomic_count::operator long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc.hpp, строка 62 · function

```
boost::detail::atomic_count::operator long() const
```

Возвращает результат __exchange_and_add с аргументами  &value_, 0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–65

```
64 Возвращает __exchange_and_add( &value_, 0 )
```

<a id="sym-1745178"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc.hpp, строка 69 · prototype

```
boost::detail::atomic_count::atomic_count(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745179"></a>

## boost::detail::atomic_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc.hpp, строка 70 · prototype

```
atomic_count & boost::detail::atomic_count::operator =(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745180"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc_atomic.hpp, строка 32 · function

```
boost::detail::atomic_count::atomic_count(long v)
```

AST · строки 32–34

```
32 Инициализирует — : value_( static_cast< boost::int_least32_t >( v ) )
33 Пустое тело функции.
```

<a id="sym-1745181"></a>

## boost::detail::atomic_count::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc_atomic.hpp, строка 36 · function

```
long boost::detail::atomic_count::operator ++()
```

Возвращает результат __atomic_add_fetch с аргументами  &value_, +1, __ATOMIC_ACQ_REL . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает __atomic_add_fetch( &value_, +1, __ATOMIC_ACQ_REL )
```

<a id="sym-1745182"></a>

## boost::detail::atomic_count::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc_atomic.hpp, строка 41 · function

```
long boost::detail::atomic_count::operator --()
```

Возвращает результат __atomic_add_fetch с аргументами  &value_, -1, __ATOMIC_ACQ_REL . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает __atomic_add_fetch( &value_, -1, __ATOMIC_ACQ_REL )
```

<a id="sym-1745183"></a>

## boost::detail::atomic_count::operator long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc_atomic.hpp, строка 46 · function

```
boost::detail::atomic_count::operator long() const
```

Возвращает результат __atomic_load_n с аргументами  &value_, __ATOMIC_ACQUIRE . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 46–49

```
48 Возвращает __atomic_load_n( &value_, __ATOMIC_ACQUIRE )
```

<a id="sym-1745184"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc_atomic.hpp, строка 53 · prototype

```
boost::detail::atomic_count::atomic_count(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745185"></a>

## boost::detail::atomic_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc_atomic.hpp, строка 54 · prototype

```
atomic_count & boost::detail::atomic_count::operator =(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745186"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc_x86.hpp, строка 37 · function

```
boost::detail::atomic_count::atomic_count(long v)
```

AST · строки 37–37

```
37 Инициализирует — : value_( static_cast< int >( v ) )
37 Пустое тело функции.
```

<a id="sym-1745187"></a>

## boost::detail::atomic_count::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc_x86.hpp, строка 39 · function

```
long boost::detail::atomic_count::operator ++()
```

AST · строки 39–42

```
41 Возвращает atomic_exchange_and_add( &value_, +1 ) + 1
```

<a id="sym-1745188"></a>

## boost::detail::atomic_count::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc_x86.hpp, строка 44 · function

```
long boost::detail::atomic_count::operator --()
```

AST · строки 44–47

```
46 Возвращает atomic_exchange_and_add( &value_, -1 ) - 1
```

<a id="sym-1745189"></a>

## boost::detail::atomic_count::operator long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc_x86.hpp, строка 49 · function

```
boost::detail::atomic_count::operator long() const
```

Возвращает результат atomic_exchange_and_add с аргументами  &value_, 0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–52

```
51 Возвращает atomic_exchange_and_add( &value_, 0 )
```

<a id="sym-1745190"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc_x86.hpp, строка 56 · prototype

```
boost::detail::atomic_count::atomic_count(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745191"></a>

## boost::detail::atomic_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc_x86.hpp, строка 57 · prototype

```
atomic_count & boost::detail::atomic_count::operator =(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745192"></a>

## boost::detail::atomic_count::atomic_exchange_and_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_gcc_x86.hpp, строка 63 · function

```
int boost::detail::atomic_count::atomic_exchange_and_add(int * pw,int dv)
```

AST · строки 63–81

```
69 Объявляет — int r;
71 Операция — __asm__ __volatile__ ( "lock\n\t" "xadd %1, %0": "+m"( *pw ), "=r"( r ): // outputs (%0, %1) "1"( dv ): // inputs (%2 == %1) "memory", "cc" // clobbers )
80 Возвращает r
```

<a id="sym-1745193"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_nt.hpp, строка 35 · function

```
boost::detail::atomic_count::atomic_count(long v)
```

AST · строки 35–37

```
35 Инициализирует — : value_( v )
36 Пустое тело функции.
```

<a id="sym-1745194"></a>

## boost::detail::atomic_count::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_nt.hpp, строка 39 · function

```
long boost::detail::atomic_count::operator ++()
```

AST · строки 39–42

```
41 Возвращает ++value_
```

<a id="sym-1745195"></a>

## boost::detail::atomic_count::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_nt.hpp, строка 44 · function

```
long boost::detail::atomic_count::operator --()
```

AST · строки 44–47

```
46 Возвращает --value_
```

<a id="sym-1745196"></a>

## boost::detail::atomic_count::operator long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_nt.hpp, строка 49 · function

```
boost::detail::atomic_count::operator long() const
```

Границы Ctags · строки 49–52

```
51 Возвращает value_
```

<a id="sym-1745197"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_nt.hpp, строка 56 · prototype

```
boost::detail::atomic_count::atomic_count(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745198"></a>

## boost::detail::atomic_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_nt.hpp, строка 57 · prototype

```
atomic_count & boost::detail::atomic_count::operator =(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745199"></a>

## boost::detail::atomic_count::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_pt.hpp, строка 46 · function

```
boost::detail::atomic_count::scoped_lock::scoped_lock(pthread_mutex_t & m)
```

AST · строки 46–49

```
46 Инициализирует — : m_(m)
48 Вызывает BOOST_VERIFY( pthread_mutex_lock( &m_ ) == 0 )
```

<a id="sym-1745200"></a>

## boost::detail::atomic_count::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_pt.hpp, строка 51 · function

```
boost::detail::atomic_count::scoped_lock::~scoped_lock()
```

AST · строки 51–54

```
53 Вызывает BOOST_VERIFY( pthread_mutex_unlock( &m_ ) == 0 )
```

<a id="sym-1745201"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_pt.hpp, строка 63 · function

```
boost::detail::atomic_count::atomic_count(long v)
```

AST · строки 63–66

```
63 Инициализирует — : value_(v)
65 Вызывает BOOST_VERIFY( pthread_mutex_init( &mutex_, 0 ) == 0 )
```

<a id="sym-1745202"></a>

## boost::detail::atomic_count::~atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_pt.hpp, строка 68 · function

```
boost::detail::atomic_count::~atomic_count()
```

AST · строки 68–71

```
70 Вызывает BOOST_VERIFY( pthread_mutex_destroy( &mutex_ ) == 0 )
```

<a id="sym-1745203"></a>

## boost::detail::atomic_count::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_pt.hpp, строка 73 · function

```
long boost::detail::atomic_count::operator ++()
```

AST · строки 73–77

```
75 Объявляет — scoped_lock lock(mutex_);
76 Возвращает ++value_
```

<a id="sym-1745204"></a>

## boost::detail::atomic_count::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_pt.hpp, строка 79 · function

```
long boost::detail::atomic_count::operator --()
```

AST · строки 79–83

```
81 Объявляет — scoped_lock lock(mutex_);
82 Возвращает --value_
```

<a id="sym-1745205"></a>

## boost::detail::atomic_count::operator long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_pt.hpp, строка 85 · function

```
boost::detail::atomic_count::operator long() const
```

Границы Ctags · строки 85–89

```
87 Объявляет — scoped_lock lock(mutex_);
88 Возвращает value_
```

<a id="sym-1745206"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_pt.hpp, строка 93 · prototype

```
boost::detail::atomic_count::atomic_count(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745207"></a>

## boost::detail::atomic_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_pt.hpp, строка 94 · prototype

```
atomic_count & boost::detail::atomic_count::operator =(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745208"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_spin.hpp, строка 35 · function

```
boost::detail::atomic_count::atomic_count(long v)
```

AST · строки 35–37

```
35 Инициализирует — : value_( v )
36 Пустое тело функции.
```

<a id="sym-1745209"></a>

## boost::detail::atomic_count::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_spin.hpp, строка 39 · function

```
long boost::detail::atomic_count::operator ++()
```

AST · строки 39–43

```
41 Объявляет — spinlock_pool<0>::scoped_lock lock( &value_ );
42 Возвращает ++value_
```

<a id="sym-1745210"></a>

## boost::detail::atomic_count::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_spin.hpp, строка 45 · function

```
long boost::detail::atomic_count::operator --()
```

AST · строки 45–49

```
47 Объявляет — spinlock_pool<0>::scoped_lock lock( &value_ );
48 Возвращает --value_
```

<a id="sym-1745211"></a>

## boost::detail::atomic_count::operator long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_spin.hpp, строка 51 · function

```
boost::detail::atomic_count::operator long() const
```

Границы Ctags · строки 51–55

```
53 Объявляет — spinlock_pool<0>::scoped_lock lock( &value_ );
54 Возвращает value_
```

<a id="sym-1745212"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_spin.hpp, строка 59 · prototype

```
boost::detail::atomic_count::atomic_count(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745213"></a>

## boost::detail::atomic_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_spin.hpp, строка 60 · prototype

```
atomic_count & boost::detail::atomic_count::operator =(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745214"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_std_atomic.hpp, строка 36 · function

```
boost::detail::atomic_count::atomic_count(long v)
```

AST · строки 36–38

```
36 Инициализирует — : value_( static_cast< std::int_least32_t >( v ) )
37 Пустое тело функции.
```

<a id="sym-1745215"></a>

## boost::detail::atomic_count::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_std_atomic.hpp, строка 40 · function

```
long boost::detail::atomic_count::operator ++()
```

AST · строки 40–43

```
42 Возвращает value_.fetch_add( 1, std::memory_order_acq_rel ) + 1
```

<a id="sym-1745216"></a>

## boost::detail::atomic_count::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_std_atomic.hpp, строка 45 · function

```
long boost::detail::atomic_count::operator --()
```

AST · строки 45–48

```
47 Возвращает value_.fetch_sub( 1, std::memory_order_acq_rel ) - 1
```

<a id="sym-1745217"></a>

## boost::detail::atomic_count::operator long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_std_atomic.hpp, строка 50 · function

```
boost::detail::atomic_count::operator long() const
```

Возвращает результат value_.load с аргументами  std::memory_order_acquire . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 50–53

```
52 Возвращает value_.load( std::memory_order_acquire )
```

<a id="sym-1745218"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_std_atomic.hpp, строка 57 · prototype

```
boost::detail::atomic_count::atomic_count(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745219"></a>

## boost::detail::atomic_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_std_atomic.hpp, строка 58 · prototype

```
atomic_count & boost::detail::atomic_count::operator =(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745220"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_sync.hpp, строка 41 · function

```
boost::detail::atomic_count::atomic_count(long v)
```

AST · строки 41–43

```
41 Инициализирует — : value_( static_cast< boost::int_least32_t >( v ) )
42 Пустое тело функции.
```

<a id="sym-1745221"></a>

## boost::detail::atomic_count::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_sync.hpp, строка 45 · function

```
long boost::detail::atomic_count::operator ++()
```

Возвращает результат __sync_add_and_fetch с аргументами  &value_, 1 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает __sync_add_and_fetch( &value_, 1 )
```

<a id="sym-1745222"></a>

## boost::detail::atomic_count::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_sync.hpp, строка 50 · function

```
long boost::detail::atomic_count::operator --()
```

Возвращает результат __sync_add_and_fetch с аргументами  &value_, -1 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает __sync_add_and_fetch( &value_, -1 )
```

<a id="sym-1745223"></a>

## boost::detail::atomic_count::operator long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_sync.hpp, строка 55 · function

```
boost::detail::atomic_count::operator long() const
```

Возвращает результат __sync_fetch_and_add с аргументами  &value_, 0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–58

```
57 Возвращает __sync_fetch_and_add( &value_, 0 )
```

<a id="sym-1745224"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_sync.hpp, строка 62 · prototype

```
boost::detail::atomic_count::atomic_count(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745225"></a>

## boost::detail::atomic_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_sync.hpp, строка 63 · prototype

```
atomic_count & boost::detail::atomic_count::operator =(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745226"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_win32.hpp, строка 39 · function

```
boost::detail::atomic_count::atomic_count(long v)
```

AST · строки 39–41

```
39 Инициализирует — : value_( v )
40 Пустое тело функции.
```

<a id="sym-1745227"></a>

## boost::detail::atomic_count::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_win32.hpp, строка 43 · function

```
long boost::detail::atomic_count::operator ++()
```

Возвращает результат BOOST_SP_INTERLOCKED_INCREMENT с аргументами  &value_ . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает BOOST_SP_INTERLOCKED_INCREMENT( &value_ )
```

<a id="sym-1745228"></a>

## boost::detail::atomic_count::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_win32.hpp, строка 48 · function

```
long boost::detail::atomic_count::operator --()
```

Возвращает результат BOOST_SP_INTERLOCKED_DECREMENT с аргументами  &value_ . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает BOOST_SP_INTERLOCKED_DECREMENT( &value_ )
```

<a id="sym-1745229"></a>

## boost::detail::atomic_count::operator long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_win32.hpp, строка 53 · function

```
boost::detail::atomic_count::operator long() const
```

Границы Ctags · строки 53–56

```
55 Возвращает static_cast<long const volatile &>( value_ )
```

<a id="sym-1745230"></a>

## boost::detail::atomic_count::atomic_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_win32.hpp, строка 60 · prototype

```
boost::detail::atomic_count::atomic_count(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745231"></a>

## boost::detail::atomic_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/atomic_count_win32.hpp, строка 61 · prototype

```
atomic_count & boost::detail::atomic_count::operator =(atomic_count const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745232"></a>

## boost::detail::lw_thread_create_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lightweight_thread.hpp, строка 40 · function

```
int boost::detail::lw_thread_create_(lw_thread_t * thread,const pthread_attr_t * attr,void * (* start_routine)(void *),void * arg)
```

AST · строки 40–43

```
42 Возвращает ::pthread_create( thread, attr, start_routine, arg )
```

<a id="sym-1745233"></a>

## boost::detail::lw_thread_join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lightweight_thread.hpp, строка 45 · function

```
void boost::detail::lw_thread_join(lw_thread_t th)
```

AST · строки 45–48

```
47 Вызывает ::pthread_join( th, 0 )
```

<a id="sym-1745234"></a>

## boost::detail::lw_thread_create_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lightweight_thread.hpp, строка 65 · function

```
int boost::detail::lw_thread_create_(lw_thread_t * thread,void const *,unsigned (__stdcall * start_routine)(void *),void * arg)
```

AST · строки 65–78

```
67 Объявляет — HANDLE h = (HANDLE)_beginthreadex( 0, 0, start_routine, arg, 0, 0 );
69 Если ( h != 0 )
71   Записывает в *thread значение h
72   Возвращает 0
74 Иначе
76   Возвращает EAGAIN
```

<a id="sym-1745235"></a>

## boost::detail::lw_thread_join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lightweight_thread.hpp, строка 80 · function

```
void boost::detail::lw_thread_join(lw_thread_t thread)
```

AST · строки 80–84

```
82 Вызывает ::WaitForSingleObject( thread, INFINITE )
83 Вызывает ::CloseHandle( thread )
```

<a id="sym-1745236"></a>

## boost::detail::lw_abstract_thread::~lw_abstract_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lightweight_thread.hpp, строка 101 · function

```
boost::detail::lw_abstract_thread::~lw_abstract_thread()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1745237"></a>

## boost::detail::lw_abstract_thread::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lightweight_thread.hpp, строка 102 · prototype

```
void boost::detail::lw_abstract_thread::run()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745238"></a>

## boost::detail::lw_thread_routine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lightweight_thread.hpp, строка 107 · function

```
void * boost::detail::lw_thread_routine(void * pv)
```

AST · строки 107–114

```
109 Объявляет — std::unique_ptr<lw_abstract_thread> pt( static_cast<lw_abstract_thread *>( pv ) );
111 Вызывает pt->run()
113 Возвращает 0
```

<a id="sym-1745239"></a>

## boost::detail::lw_thread_routine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lightweight_thread.hpp, строка 118 · function

```
unsigned __stdcall boost::detail::lw_thread_routine(void * pv)
```

AST · строки 118–125

```
120 Объявляет — std::unique_ptr<lw_abstract_thread> pt( static_cast<lw_abstract_thread *>( pv ) );
122 Вызывает pt->run()
124 Возвращает 0
```

<a id="sym-1745240"></a>

## boost::detail::lw_thread_impl::lw_thread_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lightweight_thread.hpp, строка 133 · function

```
boost::detail::lw_thread_impl::lw_thread_impl(F f)
```

AST · строки 133–135

```
133 Инициализирует — : f_( f )
134 Пустое тело функции.
```

<a id="sym-1745241"></a>

## boost::detail::lw_thread_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lightweight_thread.hpp, строка 137 · function

```
void boost::detail::lw_thread_impl::run()
```

Передаёт управление f_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает f_()
```

<a id="sym-1745242"></a>

## boost::detail::lw_thread_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lightweight_thread.hpp, строка 147 · function

```
int boost::detail::lw_thread_create(lw_thread_t & th,F f)
```

AST · строки 147–159

```
149 Объявляет — std::unique_ptr<lw_abstract_thread> p( new lw_thread_impl<F>( f ) );
151 Объявляет — int r = lw_thread_create_( &th, 0, lw_thread_routine, p.get() );
153 Если ( r == 0 )
155   Вызывает p.release()
158 Возвращает r
```

<a id="sym-1745243"></a>

## boost::detail::local_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 34 · prototype

```
local_counted_base & boost::detail::local_counted_base::operator =(local_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745244"></a>

## boost::detail::local_counted_base::local_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 45 · function

```
boost::detail::local_counted_base::local_counted_base()
```

AST · строки 45–47

```
45 Инициализирует — : local_use_count_( initial_ )
46 Пустое тело функции.
```

<a id="sym-1745245"></a>

## boost::detail::local_counted_base::local_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 49 · function

```
boost::detail::local_counted_base::local_counted_base(local_counted_base const &)
```

AST · строки 49–51

```
49 Инициализирует — : local_use_count_( initial_ )
50 Пустое тело функции.
```

<a id="sym-1745246"></a>

## boost::detail::local_counted_base::~local_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 53 · function

```
boost::detail::local_counted_base::~local_counted_base()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1745247"></a>

## boost::detail::local_counted_base::local_cb_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 57 · prototype

```
void boost::detail::local_counted_base::local_cb_destroy()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745248"></a>

## boost::detail::local_counted_base::local_cb_get_shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 59 · prototype

```
boost::detail::shared_count boost::detail::local_counted_base::local_cb_get_shared_count() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745249"></a>

## boost::detail::local_counted_base::add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 61 · function

```
void boost::detail::local_counted_base::add_ref()
```

AST · строки 61–74

```
63 Ветка препроцессора — #if !defined(__NVCC__)
64   Ветка препроцессора — #if defined( __has_builtin )
65     Ветка препроцессора — # if __has_builtin( __builtin_assume )
67       Вызывает __builtin_assume( local_use_count_ >= 1 )
73 Записывает в local_use_count_ значение static_cast<count_type>( local_use_count_ + 1 )
```

<a id="sym-1745250"></a>

## boost::detail::local_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 76 · function

```
void boost::detail::local_counted_base::release()
```

AST · строки 76–84

```
78 Записывает в local_use_count_ значение static_cast<count_type>( local_use_count_ - 1 )
80 Если ( local_use_count_ == 0 )
82   Вызывает local_cb_destroy()
```

<a id="sym-1745251"></a>

## boost::detail::local_counted_base::local_use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 86 · function

```
long boost::detail::local_counted_base::local_use_count() const
```

AST · строки 86–89

```
88 Возвращает local_use_count_
```

<a id="sym-1745252"></a>

## boost::detail::local_counted_impl::local_counted_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 96 · prototype

```
boost::detail::local_counted_impl::local_counted_impl(local_counted_impl const &)
```

Вхождение вызова · строки 96–96

```
96 В теле другой функции вызывается local_counted_impl( local_counted_impl const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745253"></a>

## boost::detail::local_counted_impl::local_counted_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 104 · function

```
boost::detail::local_counted_impl::local_counted_impl(shared_count const & pn)
```

AST · строки 104–106

```
104 Инициализирует — : pn_( pn )
105 Пустое тело функции.
```

<a id="sym-1745254"></a>

## boost::detail::local_counted_impl::local_counted_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 108 · function

```
boost::detail::local_counted_impl::local_counted_impl(shared_count && pn)
```

AST · строки 108–110

```
108 Инициализирует — : pn_( std::move(pn) )
109 Пустое тело функции.
```

<a id="sym-1745255"></a>

## boost::detail::local_counted_impl::local_cb_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 112 · function

```
void boost::detail::local_counted_impl::local_cb_destroy()
```

AST · строки 112–115

```
114 Операция — delete this
```

<a id="sym-1745256"></a>

## boost::detail::local_counted_impl::local_cb_get_shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 117 · function

```
boost::detail::shared_count boost::detail::local_counted_impl::local_cb_get_shared_count() const
```

AST · строки 117–120

```
119 Возвращает pn_
```

<a id="sym-1745257"></a>

## boost::detail::local_counted_impl_em::local_cb_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 129 · function

```
void boost::detail::local_counted_impl_em::local_cb_destroy()
```

AST · строки 129–132

```
131 Вызывает shared_count().swap( pn_ )
```

<a id="sym-1745258"></a>

## boost::detail::local_counted_impl_em::local_cb_get_shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_counted_base.hpp, строка 134 · function

```
boost::detail::shared_count boost::detail::local_counted_impl_em::local_cb_get_shared_count() const
```

AST · строки 134–137

```
136 Возвращает pn_
```

<a id="sym-1745259"></a>

## boost::detail::local_sp_deleter::local_sp_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_sp_deleter.hpp, строка 37 · function

```
boost::detail::local_sp_deleter::local_sp_deleter()
```

AST · строки 37–39

```
37 Инициализирует — : d_()
38 Пустое тело функции.
```

<a id="sym-1745260"></a>

## boost::detail::local_sp_deleter::local_sp_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_sp_deleter.hpp, строка 41 · function

```
boost::detail::local_sp_deleter::local_sp_deleter(D const & d)
```

AST · строки 41–43

```
41 Инициализирует — : d_( d )
42 Пустое тело функции.
```

<a id="sym-1745261"></a>

## boost::detail::local_sp_deleter::local_sp_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_sp_deleter.hpp, строка 45 · function

```
boost::detail::local_sp_deleter::local_sp_deleter(D && d)
```

AST · строки 45–47

```
45 Инициализирует — : d_( std::move(d) )
46 Пустое тело функции.
```

<a id="sym-1745262"></a>

## boost::detail::local_sp_deleter::deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_sp_deleter.hpp, строка 49 · function

```
D & boost::detail::local_sp_deleter::deleter()
```

Границы Ctags · строки 49–52

```
51 Возвращает d_
```

<a id="sym-1745263"></a>

## boost::detail::local_sp_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_sp_deleter.hpp, строка 54 · function

```
void boost::detail::local_sp_deleter::operator ()(Y * p)
```

Передаёт управление d_ с аргументами  p . Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает d_( p )
```

<a id="sym-1745264"></a>

## boost::detail::local_sp_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_sp_deleter.hpp, строка 59 · function

```
void boost::detail::local_sp_deleter::operator ()(std::nullptr_t p)
```

Передаёт управление d_ с аргументами  p . Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает d_( p )
```

<a id="sym-1745265"></a>

## boost::detail::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_sp_deleter.hpp, строка 69 · function

```
D * boost::detail::get_local_deleter(local_sp_deleter<D> * p)
```

AST · строки 69–72

```
71 Возвращает &p->deleter()
```

<a id="sym-1745266"></a>

## boost::detail::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/local_sp_deleter.hpp, строка 74 · function

```
void * boost::detail::get_local_deleter(local_sp_deleter<void> *)
```

AST · строки 74–77

```
76 Возвращает 0
```

<a id="sym-1745267"></a>

## boost::detail::lightweight_mutex::lightweight_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_pthreads.hpp, строка 35 · prototype

```
boost::detail::lightweight_mutex::lightweight_mutex(lightweight_mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745268"></a>

## boost::detail::lightweight_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_pthreads.hpp, строка 36 · prototype

```
lightweight_mutex & boost::detail::lightweight_mutex::operator =(lightweight_mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745269"></a>

## boost::detail::lightweight_mutex::lightweight_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_pthreads.hpp, строка 40 · function

```
boost::detail::lightweight_mutex::lightweight_mutex()
```

AST · строки 40–50

```
45 Ветка препроцессора — #if defined(__hpux) && defined(_DECTHREADS_)
46   Вызывает BOOST_VERIFY( pthread_mutex_init( &m_, pthread_mutexattr_default ) == 0 )
47   Ветка препроцессора — #else
48     Вызывает BOOST_VERIFY( pthread_mutex_init( &m_, 0 ) == 0 )
```

<a id="sym-1745270"></a>

## boost::detail::lightweight_mutex::~lightweight_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_pthreads.hpp, строка 52 · function

```
boost::detail::lightweight_mutex::~lightweight_mutex()
```

AST · строки 52–55

```
54 Вызывает BOOST_VERIFY( pthread_mutex_destroy( &m_ ) == 0 )
```

<a id="sym-1745271"></a>

## boost::detail::lightweight_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_pthreads.hpp, строка 66 · prototype

```
boost::detail::lightweight_mutex::scoped_lock::scoped_lock(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745272"></a>

## boost::detail::lightweight_mutex::scoped_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_pthreads.hpp, строка 67 · prototype

```
scoped_lock & boost::detail::lightweight_mutex::scoped_lock::operator =(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745273"></a>

## boost::detail::lightweight_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_pthreads.hpp, строка 71 · function

```
boost::detail::lightweight_mutex::scoped_lock::scoped_lock(lightweight_mutex & m)
```

AST · строки 71–74

```
71 Инициализирует — : m_(m.m_)
73 Вызывает BOOST_VERIFY( pthread_mutex_lock( &m_ ) == 0 )
```

<a id="sym-1745274"></a>

## boost::detail::lightweight_mutex::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_pthreads.hpp, строка 76 · function

```
boost::detail::lightweight_mutex::scoped_lock::~scoped_lock()
```

AST · строки 76–79

```
78 Вызывает BOOST_VERIFY( pthread_mutex_unlock( &m_ ) == 0 )
```

<a id="sym-1745275"></a>

## boost::detail::lightweight_mutex::lightweight_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_std_mutex.hpp, строка 23 · prototype

```
boost::detail::lightweight_mutex::lightweight_mutex(lightweight_mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745276"></a>

## boost::detail::lightweight_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_std_mutex.hpp, строка 24 · prototype

```
lightweight_mutex & boost::detail::lightweight_mutex::operator =(lightweight_mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745277"></a>

## boost::detail::lightweight_mutex::lightweight_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_std_mutex.hpp, строка 28 · function

```
boost::detail::lightweight_mutex::lightweight_mutex()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1745278"></a>

## boost::detail::lightweight_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_std_mutex.hpp, строка 41 · prototype

```
boost::detail::lightweight_mutex::scoped_lock::scoped_lock(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745279"></a>

## boost::detail::lightweight_mutex::scoped_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_std_mutex.hpp, строка 42 · prototype

```
scoped_lock & boost::detail::lightweight_mutex::scoped_lock::operator =(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745280"></a>

## boost::detail::lightweight_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_std_mutex.hpp, строка 46 · function

```
boost::detail::lightweight_mutex::scoped_lock::scoped_lock(lightweight_mutex & m)
```

AST · строки 46–49

```
46 Инициализирует — : m_( m.m_ )
48 Вызывает m_.lock()
```

<a id="sym-1745281"></a>

## boost::detail::lightweight_mutex::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_std_mutex.hpp, строка 51 · function

```
boost::detail::lightweight_mutex::scoped_lock::~scoped_lock()
```

Передаёт управление m_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает m_.unlock()
```

<a id="sym-1745282"></a>

## boost::detail::InitializeCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_win32_cs.hpp, строка 52 · prototype

```
void __stdcall boost::detail::InitializeCriticalSection(::_RTL_CRITICAL_SECTION *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 85](symbols-1746.md#sym-1745288)

<a id="sym-1745283"></a>

## boost::detail::EnterCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_win32_cs.hpp, строка 53 · prototype

```
void __stdcall boost::detail::EnterCriticalSection(::_RTL_CRITICAL_SECTION *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 109](symbols-1746.md#sym-1745292)

<a id="sym-1745284"></a>

## boost::detail::LeaveCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_win32_cs.hpp, строка 54 · prototype

```
void __stdcall boost::detail::LeaveCriticalSection(::_RTL_CRITICAL_SECTION *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 114](symbols-1746.md#sym-1745293)

<a id="sym-1745285"></a>

## boost::detail::DeleteCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_win32_cs.hpp, строка 55 · prototype

```
void __stdcall boost::detail::DeleteCriticalSection(::_RTL_CRITICAL_SECTION *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 90](symbols-1746.md#sym-1745289)

<a id="sym-1745286"></a>

## boost::detail::lightweight_mutex::lightweight_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_win32_cs.hpp, строка 78 · prototype

```
boost::detail::lightweight_mutex::lightweight_mutex(lightweight_mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745287"></a>

## boost::detail::lightweight_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_win32_cs.hpp, строка 79 · prototype

```
lightweight_mutex & boost::detail::lightweight_mutex::operator =(lightweight_mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745288"></a>

## boost::detail::lightweight_mutex::lightweight_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_win32_cs.hpp, строка 83 · function

```
boost::detail::lightweight_mutex::lightweight_mutex()
```

AST · строки 83–86

```
85 Вызывает boost::detail::InitializeCriticalSection(reinterpret_cast< rtl_critical_section* >(&cs_))
```

<a id="sym-1745289"></a>

## boost::detail::lightweight_mutex::~lightweight_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_win32_cs.hpp, строка 88 · function

```
boost::detail::lightweight_mutex::~lightweight_mutex()
```

AST · строки 88–91

```
90 Вызывает boost::detail::DeleteCriticalSection(reinterpret_cast< rtl_critical_section* >(&cs_))
```

<a id="sym-1745290"></a>

## boost::detail::lightweight_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_win32_cs.hpp, строка 102 · prototype

```
boost::detail::lightweight_mutex::scoped_lock::scoped_lock(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745291"></a>

## boost::detail::lightweight_mutex::scoped_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_win32_cs.hpp, строка 103 · prototype

```
scoped_lock & boost::detail::lightweight_mutex::scoped_lock::operator =(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745292"></a>

## boost::detail::lightweight_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_win32_cs.hpp, строка 107 · function

```
boost::detail::lightweight_mutex::scoped_lock::scoped_lock(lightweight_mutex & m)
```

AST · строки 107–110

```
107 Инициализирует — : m_(m)
109 Вызывает boost::detail::EnterCriticalSection(reinterpret_cast< rtl_critical_section* >(&m_.cs_))
```

<a id="sym-1745293"></a>

## boost::detail::lightweight_mutex::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/lwm_win32_cs.hpp, строка 112 · function

```
boost::detail::lightweight_mutex::scoped_lock::~scoped_lock()
```

AST · строки 112–115

```
114 Вызывает boost::detail::LeaveCriticalSection(reinterpret_cast< rtl_critical_section* >(&m_.cs_))
```

<a id="sym-1745294"></a>

## boost::detail::allocator_impl::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/quick_allocator.hpp, строка 74 · function

```
lightweight_mutex & boost::detail::allocator_impl::mutex()
```

Границы Ctags · строки 74–79

```
76 Объявляет — static freeblock< sizeof( lightweight_mutex ), std::alignment_of< lightweight_mutex >::value > fbm;
77 Объявляет — static lightweight_mutex * pm = new( &fbm ) lightweight_mutex;
78 Возвращает *pm
```

<a id="sym-1745295"></a>

## boost::detail::allocator_impl::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/quick_allocator.hpp, строка 89 · function

```
void * boost::detail::allocator_impl::alloc()
```

AST · строки 89–111

```
91 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
92   Объявляет — lightweight_mutex::scoped_lock lock( mutex() );
94 Если (block * x = free)
96   Записывает в free значение x->next
97   Возвращает x
99 Иначе
101   Если (last == items_per_page)
105     Записывает в page значение ::new block[items_per_page]
106     Записывает в last значение 0
109   Возвращает &page[last++]
```

<a id="sym-1745296"></a>

## boost::detail::allocator_impl::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/quick_allocator.hpp, строка 113 · function

```
void * boost::detail::allocator_impl::alloc(std::size_t n)
```

AST · строки 113–140

```
115 Если (n != size)
117   Возвращает ::operator new(n)
119 Иначе
121   Ветка препроцессора — #ifdef BOOST_HAS_THREADS
122     Объявляет — lightweight_mutex::scoped_lock lock( mutex() );
124   Если (block * x = free)
126     Записывает в free значение x->next
127     Возвращает x
129   Иначе
131     Если (last == items_per_page)
133       Записывает в page значение ::new block[items_per_page]
134       Записывает в last значение 0
137     Возвращает &page[last++]
```

<a id="sym-1745297"></a>

## boost::detail::allocator_impl::dealloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/quick_allocator.hpp, строка 142 · function

```
void boost::detail::allocator_impl::dealloc(void * pv)
```

AST · строки 142–153

```
144 Если (pv != 0)
146   Ветка препроцессора — #ifdef BOOST_HAS_THREADS
147     Объявляет — lightweight_mutex::scoped_lock lock( mutex() );
149   Объявляет — block * pb = static_cast<block *>(pv);
150   Записывает в pb->next значение free
151   Записывает в free значение pb
```

<a id="sym-1745298"></a>

## boost::detail::allocator_impl::dealloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/quick_allocator.hpp, строка 155 · function

```
void boost::detail::allocator_impl::dealloc(void * pv,std::size_t n)
```

AST · строки 155–170

```
157 Если (n != size)
159   Вызывает ::operator delete(pv)
161 Иначе
161   Если (pv != 0)
163     Ветка препроцессора — #ifdef BOOST_HAS_THREADS
164       Объявляет — lightweight_mutex::scoped_lock lock( mutex() );
166     Объявляет — block * pb = static_cast<block *>(pv);
167     Записывает в pb->next значение free
168     Записывает в free значение pb
```

<a id="sym-1745299"></a>

## boost::detail::sp_reference_wrapper::sp_reference_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 75 · function

```
boost::detail::sp_reference_wrapper::sp_reference_wrapper(T & t)
```

AST · строки 75–77

```
75 Инициализирует — : t_( boost::addressof( t ) )
76 Пустое тело функции.
```

<a id="sym-1745300"></a>

## boost::detail::sp_reference_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 79 · function

```
void boost::detail::sp_reference_wrapper::operator ()(Y * p) const
```

AST · строки 79–82

```
81 Вызывает (*t_)( p )
```

<a id="sym-1745301"></a>

## boost::detail::sp_hash_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 99 · function

```
std::size_t boost::detail::sp_hash_pointer(T * p)
```

AST · строки 99–105

```
101 Объявляет — boost::uintptr_t v = reinterpret_cast<boost::uintptr_t>( p );
104 Возвращает static_cast<std::size_t>( v + ( v >> 3 ) )
```

<a id="sym-1745302"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 123 · function

```
boost::detail::shared_count::shared_count()
```

Границы Ctags · строки 123–128

```
127 Пустое тело функции.
```

<a id="sym-1745303"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 130 · function

```
boost::detail::shared_count::shared_count(sp_counted_base * pi)
```

Границы Ctags · строки 130–135

```
134 Пустое тело функции.
```

<a id="sym-1745304"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 137 · function

```
boost::detail::shared_count::shared_count(Y * p)
```

AST · строки 137–165

```
137 Инициализирует — : pi_( 0 ) #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS) , id_(shared_count_id)
142 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
144   Защищённый блок — try
146     Записывает в pi_ значение new sp_counted_impl_p<Y>( p )
148     Обработчик исключения — catch(...)
150       Вызывает boost::checked_delete( p )
151       Выбрасывает исключение — throw;
154   Ветка препроцессора — #else
156     Записывает в pi_ значение new sp_counted_impl_p<Y>( p )
158     Если ( pi_ == 0 )
160       Вызывает boost::checked_delete( p )
161       Вызывает boost::throw_exception( std::bad_alloc() )
```

<a id="sym-1745305"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 167 · function

```
boost::detail::shared_count::shared_count(P p,D d)
```

Границы Ctags · строки 167–195

```
172 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
174   Защищённый блок — try
176     Записывает в pi_ значение new sp_counted_impl_pd<P, D>(p, d)
178     Обработчик исключения — catch(...)
180       Вызывает d(p)
181       Выбрасывает исключение — throw;
184   Ветка препроцессора — #else
186     Записывает в pi_ значение new sp_counted_impl_pd<P, D>(p, d)
188     Если (pi_ == 0)
190       Вызывает d(p)
191       Вызывает boost::throw_exception(std::bad_alloc())
```

<a id="sym-1745306"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 197 · function

```
boost::detail::shared_count::shared_count(P p,sp_inplace_tag<D>)
```

Границы Ctags · строки 197–225

```
202 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
204   Защищённый блок — try
206     Записывает в pi_ значение new sp_counted_impl_pd< P, D >( p )
208     Обработчик исключения — catch( ... )
210       Вызывает D::operator_fn( p )
211       Выбрасывает исключение — throw;
214   Ветка препроцессора — #else
216     Записывает в pi_ значение new sp_counted_impl_pd< P, D >( p )
218     Если ( pi_ == 0 )
220       Вызывает D::operator_fn( p )
221       Вызывает boost::throw_exception( std::bad_alloc() )
```

<a id="sym-1745307"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 227 · function

```
boost::detail::shared_count::shared_count(P p,D d,A a)
```

Границы Ctags · строки 227–272

```
232 Операция — typedef sp_counted_impl_pda<P, D, A> impl_type;
234 Операция — typedef typename std::allocator_traits<A>::template rebind_alloc< impl_type > A2;
236 Объявляет — A2 a2( a );
238 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
240   Защищённый блок — try
242     Записывает в pi_ значение a2.allocate( 1 )
243     Операция — ::new( static_cast< void* >( pi_ ) ) impl_type( p, d, a )
245     Обработчик исключения — catch(...)
247       Вызывает d( p )
249       Если ( pi_ != 0 )
251         Вызывает a2.deallocate( static_cast< impl_type* >( pi_ ), 1 )
254       Выбрасывает исключение — throw;
257   Ветка препроцессора — #else
259     Записывает в pi_ значение a2.allocate( 1 )
261     Если ( pi_ != 0 )
263       Операция — ::new( static_cast< void* >( pi_ ) ) impl_type( p, d, a )
265     Иначе
267       Вызывает d( p )
268       Вызывает boost::throw_exception( std::bad_alloc() )
```

<a id="sym-1745308"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 274 · function

```
boost::detail::shared_count::shared_count(P p,sp_inplace_tag<D>,A a)
```

Границы Ctags · строки 274–319

```
279 Операция — typedef sp_counted_impl_pda< P, D, A > impl_type;
281 Операция — typedef typename std::allocator_traits<A>::template rebind_alloc< impl_type > A2;
283 Объявляет — A2 a2( a );
285 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
287   Защищённый блок — try
289     Записывает в pi_ значение a2.allocate( 1 )
290     Операция — ::new( static_cast< void* >( pi_ ) ) impl_type( p, a )
292     Обработчик исключения — catch(...)
294       Вызывает D::operator_fn( p )
296       Если ( pi_ != 0 )
298         Вызывает a2.deallocate( static_cast< impl_type* >( pi_ ), 1 )
301       Выбрасывает исключение — throw;
304   Ветка препроцессора — #else
306     Записывает в pi_ значение a2.allocate( 1 )
308     Если ( pi_ != 0 )
310       Операция — ::new( static_cast< void* >( pi_ ) ) impl_type( p, a )
312     Иначе
314       Вызывает D::operator_fn( p )
315       Вызывает boost::throw_exception( std::bad_alloc() )
```

<a id="sym-1745309"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 326 · function

```
boost::detail::shared_count::shared_count(std::auto_ptr<Y> & r)
```

Границы Ctags · строки 326–341

```
331 Ветка препроцессора — #ifdef BOOST_NO_EXCEPTIONS
333   Если ( pi_ == 0 )
335     Вызывает boost::throw_exception(std::bad_alloc())
340 Вызывает r.release()
```

<a id="sym-1745310"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 346 · function

```
boost::detail::shared_count::shared_count(std::unique_ptr<Y,D> & r)
```

Границы Ctags · строки 346–366

```
351 Операция — typedef typename sp_convert_reference<D>::type D2;
353 Объявляет — D2 d2( static_cast<D&&>( r.get_deleter() ) );
354 Записывает в pi_ значение new sp_counted_impl_pd< typename std::unique_ptr<Y, D>::pointer, D2 >( r.get(), d2 )
356 Ветка препроцессора — #ifdef BOOST_NO_EXCEPTIONS
358   Если ( pi_ == 0 )
360     Вызывает boost::throw_exception( std::bad_alloc() )
365 Вызывает r.release()
```

<a id="sym-1745311"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 369 · function

```
boost::detail::shared_count::shared_count(boost::movelib::unique_ptr<Y,D> & r)
```

Границы Ctags · строки 369–389

```
374 Операция — typedef typename sp_convert_reference<D>::type D2;
376 Объявляет — D2 d2( r.get_deleter() );
377 Записывает в pi_ значение new sp_counted_impl_pd< typename boost::movelib::unique_ptr<Y, D>::pointer, D2 >( r.get(), d2 )
379 Ветка препроцессора — #ifdef BOOST_NO_EXCEPTIONS
381   Если ( pi_ == 0 )
383     Вызывает boost::throw_exception( std::bad_alloc() )
388 Вызывает r.release()
```

<a id="sym-1745312"></a>

## boost::detail::shared_count::~shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 391 · function

```
boost::detail::shared_count::~shared_count()
```

AST · строки 391–397

```
393 Если ( pi_ != 0 )
393   Вызывает pi_->release()
394 Ветка препроцессора — #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS)
395   Записывает в id_ значение 0
```

<a id="sym-1745313"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 399 · function

```
boost::detail::shared_count::shared_count(shared_count const & r)
```

Границы Ctags · строки 399–405

```
404 Если ( pi_ != 0 )
404   Вызывает pi_->add_ref_copy()
```

<a id="sym-1745314"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 407 · function

```
boost::detail::shared_count::shared_count(shared_count && r)
```

Выполняет присваивание r.pi_ из 0. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 407–413

```
412 Записывает в r.pi_ значение 0
```

<a id="sym-1745315"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 415 · prototype

```
boost::detail::shared_count::shared_count(weak_count const & r)
```

[Разбор связанной реализации](symbols-1746.md#sym-1745345)

<a id="sym-1745316"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 416 · prototype

```
boost::detail::shared_count::shared_count(weak_count const & r,sp_nothrow_tag)
```

[Разбор связанной реализации](symbols-1746.md#sym-1745346)

<a id="sym-1745317"></a>

## boost::detail::shared_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 418 · function

```
shared_count & boost::detail::shared_count::operator =(shared_count const & r)
```

Границы Ctags · строки 418–430

```
420 Объявляет — sp_counted_base * tmp = r.pi_;
422 Если ( tmp != pi_ )
424   Если ( tmp != 0 )
424     Вызывает tmp->add_ref_copy()
425   Если ( pi_ != 0 )
425     Вызывает pi_->release()
426   Записывает в pi_ значение tmp
429 Возвращает *this
```

<a id="sym-1745318"></a>

## boost::detail::shared_count::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 432 · function

```
void boost::detail::shared_count::swap(shared_count & r)
```

AST · строки 432–437

```
434 Объявляет — sp_counted_base * tmp = r.pi_;
435 Записывает в r.pi_ значение pi_
436 Записывает в pi_ значение tmp
```

<a id="sym-1745319"></a>

## boost::detail::shared_count::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 439 · function

```
long boost::detail::shared_count::use_count() const
```

AST · строки 439–442

```
441 Возвращает pi_ != 0? pi_->use_count(): 0
```

<a id="sym-1745320"></a>

## boost::detail::shared_count::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 444 · function

```
bool boost::detail::shared_count::unique() const
```

AST · строки 444–447

```
446 Возвращает use_count() == 1
```

<a id="sym-1745321"></a>

## boost::detail::shared_count::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 449 · function

```
bool boost::detail::shared_count::empty() const
```

Результат определяет оператор == для левого операнда pi_ и правого операнда 0.

AST · строки 449–452

```
451 Возвращает pi_ == 0
```

<a id="sym-1745322"></a>

## boost::detail::shared_count::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 454 · function

```
bool boost::detail::shared_count::operator ==(shared_count const & r) const
```

Результат определяет оператор == для левого операнда pi_ и правого операнда r.pi_.

AST · строки 454–457

```
456 Возвращает pi_ == r.pi_
```

<a id="sym-1745323"></a>

## boost::detail::shared_count::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 459 · prototype

```
bool boost::detail::shared_count::operator ==(weak_count const & r) const
```

[Разбор связанной реализации](symbols-1746.md#sym-1745347)

<a id="sym-1745324"></a>

## boost::detail::shared_count::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 461 · function

```
bool boost::detail::shared_count::operator <(shared_count const & r) const
```

AST · строки 461–464

```
463 Возвращает std::less<sp_counted_base *>()( pi_, r.pi_ )
```

<a id="sym-1745325"></a>

## boost::detail::shared_count::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 466 · prototype

```
bool boost::detail::shared_count::operator <(weak_count const & r) const
```

[Разбор связанной реализации](symbols-1746.md#sym-1745348)

<a id="sym-1745326"></a>

## boost::detail::shared_count::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 468 · function

```
void * boost::detail::shared_count::get_deleter(sp_typeinfo_ const & ti) const
```

AST · строки 468–471

```
470 Возвращает pi_? pi_->get_deleter( ti ): 0
```

<a id="sym-1745327"></a>

## boost::detail::shared_count::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 473 · function

```
void * boost::detail::shared_count::get_local_deleter(sp_typeinfo_ const & ti) const
```

AST · строки 473–476

```
475 Возвращает pi_? pi_->get_local_deleter( ti ): 0
```

<a id="sym-1745328"></a>

## boost::detail::shared_count::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 478 · function

```
void * boost::detail::shared_count::get_untyped_deleter() const
```

AST · строки 478–481

```
480 Возвращает pi_? pi_->get_untyped_deleter(): 0
```

<a id="sym-1745329"></a>

## boost::detail::shared_count::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 483 · function

```
std::size_t boost::detail::shared_count::hash_value() const
```

Возвращает результат sp_hash_pointer с аргументами  pi_ . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает sp_hash_pointer( pi_ )
```

<a id="sym-1745330"></a>

## boost::detail::weak_count::weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 504 · function

```
boost::detail::weak_count::weak_count()
```

Границы Ctags · строки 504–509

```
508 Пустое тело функции.
```

<a id="sym-1745331"></a>

## boost::detail::weak_count::weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 511 · function

```
boost::detail::weak_count::weak_count(shared_count const & r)
```

Границы Ctags · строки 511–517

```
516 Если (pi_ != 0)
516   Вызывает pi_->weak_add_ref()
```

<a id="sym-1745332"></a>

## boost::detail::weak_count::weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 519 · function

```
boost::detail::weak_count::weak_count(weak_count const & r)
```

Границы Ctags · строки 519–525

```
524 Если (pi_ != 0)
524   Вызывает pi_->weak_add_ref()
```

<a id="sym-1745333"></a>

## boost::detail::weak_count::weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 529 · function

```
boost::detail::weak_count::weak_count(weak_count && r)
```

Выполняет присваивание r.pi_ из 0. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 529–535

```
534 Записывает в r.pi_ значение 0
```

<a id="sym-1745334"></a>

## boost::detail::weak_count::~weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 537 · function

```
boost::detail::weak_count::~weak_count()
```

AST · строки 537–543

```
539 Если (pi_ != 0)
539   Вызывает pi_->weak_release()
540 Ветка препроцессора — #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS)
541   Записывает в id_ значение 0
```

<a id="sym-1745335"></a>

## boost::detail::weak_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 545 · function

```
weak_count & boost::detail::weak_count::operator =(shared_count const & r)
```

Границы Ctags · строки 545–557

```
547 Объявляет — sp_counted_base * tmp = r.pi_;
549 Если ( tmp != pi_ )
551   Если (tmp != 0)
551     Вызывает tmp->weak_add_ref()
552   Если (pi_ != 0)
552     Вызывает pi_->weak_release()
553   Записывает в pi_ значение tmp
556 Возвращает *this
```

<a id="sym-1745336"></a>

## boost::detail::weak_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 559 · function

```
weak_count & boost::detail::weak_count::operator =(weak_count const & r)
```

Границы Ctags · строки 559–571

```
561 Объявляет — sp_counted_base * tmp = r.pi_;
563 Если ( tmp != pi_ )
565   Если (tmp != 0)
565     Вызывает tmp->weak_add_ref()
566   Если (pi_ != 0)
566     Вызывает pi_->weak_release()
567   Записывает в pi_ значение tmp
570 Возвращает *this
```

<a id="sym-1745337"></a>

## boost::detail::weak_count::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 573 · function

```
void boost::detail::weak_count::swap(weak_count & r)
```

AST · строки 573–578

```
575 Объявляет — sp_counted_base * tmp = r.pi_;
576 Записывает в r.pi_ значение pi_
577 Записывает в pi_ значение tmp
```

<a id="sym-1745338"></a>

## boost::detail::weak_count::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 580 · function

```
long boost::detail::weak_count::use_count() const
```

AST · строки 580–583

```
582 Возвращает pi_ != 0? pi_->use_count(): 0
```

<a id="sym-1745339"></a>

## boost::detail::weak_count::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 585 · function

```
bool boost::detail::weak_count::empty() const
```

Результат определяет оператор == для левого операнда pi_ и правого операнда 0.

AST · строки 585–588

```
587 Возвращает pi_ == 0
```

<a id="sym-1745340"></a>

## boost::detail::weak_count::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 590 · function

```
bool boost::detail::weak_count::operator ==(weak_count const & r) const
```

Результат определяет оператор == для левого операнда pi_ и правого операнда r.pi_.

AST · строки 590–593

```
592 Возвращает pi_ == r.pi_
```

<a id="sym-1745341"></a>

## boost::detail::weak_count::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 595 · function

```
bool boost::detail::weak_count::operator ==(shared_count const & r) const
```

Результат определяет оператор == для левого операнда pi_ и правого операнда r.pi_.

AST · строки 595–598

```
597 Возвращает pi_ == r.pi_
```

<a id="sym-1745342"></a>

## boost::detail::weak_count::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 600 · function

```
bool boost::detail::weak_count::operator <(weak_count const & r) const
```

AST · строки 600–603

```
602 Возвращает std::less<sp_counted_base *>()( pi_, r.pi_ )
```

<a id="sym-1745343"></a>

## boost::detail::weak_count::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 605 · function

```
bool boost::detail::weak_count::operator <(shared_count const & r) const
```

AST · строки 605–608

```
607 Возвращает std::less<sp_counted_base *>()( pi_, r.pi_ )
```

<a id="sym-1745344"></a>

## boost::detail::weak_count::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 610 · function

```
std::size_t boost::detail::weak_count::hash_value() const
```

Возвращает результат sp_hash_pointer с аргументами  pi_ . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает sp_hash_pointer( pi_ )
```

<a id="sym-1745345"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 616 · function

```
boost::detail::shared_count::shared_count(weak_count const & r)
```

Границы Ctags · строки 616–625

```
621 Если ( pi_ == 0 || !pi_->add_ref_lock() )
623   Вызывает boost::throw_exception( boost::bad_weak_ptr() )
```

<a id="sym-1745346"></a>

## boost::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 627 · function

```
boost::detail::shared_count::shared_count(weak_count const & r,sp_nothrow_tag)
```

Границы Ctags · строки 627–636

```
632 Если ( pi_ != 0 && !pi_->add_ref_lock() )
634   Записывает в pi_ значение 0
```

<a id="sym-1745347"></a>

## boost::detail::shared_count::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 638 · function

```
bool boost::detail::shared_count::operator ==(weak_count const & r) const
```

Результат определяет оператор == для левого операнда pi_ и правого операнда r.pi_.

AST · строки 638–641

```
640 Возвращает pi_ == r.pi_
```

<a id="sym-1745348"></a>

## boost::detail::shared_count::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/shared_count.hpp, строка 643 · function

```
bool boost::detail::shared_count::operator <(weak_count const & r) const
```

AST · строки 643–646

```
645 Возвращает std::less<sp_counted_base *>()( pi_, r.pi_ )
```

<a id="sym-1745349"></a>

## boost::detail::sp_convertible::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_convertible.hpp, строка 32 · prototype

```
yes boost::detail::sp_convertible::f(T *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745350"></a>

## boost::detail::sp_convertible::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_convertible.hpp, строка 33 · prototype

```
no boost::detail::sp_convertible::f(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745351"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 38 · function

```
void boost::detail::atomic_increment(int * pw)
```

Передаёт управление _Asm_fetchadd с аргументами _FASZ_W, _SEM_REL, pw, +1, _LDHINT_NONE. Сам вызов записан как отдельная инструкция.

AST · строки 38–43

```
42 Вызывает _Asm_fetchadd(_FASZ_W, _SEM_REL, pw, +1, _LDHINT_NONE)
```

<a id="sym-1745352"></a>

## boost::detail::atomic_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 45 · function

```
int boost::detail::atomic_decrement(int * pw)
```

AST · строки 45–56

```
49 Объявляет — int r = static_cast<int>(_Asm_fetchadd(_FASZ_W, _SEM_REL, pw, -1, _LDHINT_NONE));
50 Если (1 == r)
52   Вызывает _Asm_mf()
55 Возвращает r - 1
```

<a id="sym-1745353"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 58 · function

```
int boost::detail::atomic_conditional_increment(int * pw)
```

AST · строки 58–83

```
63 Объявляет — int v = *pw;
65 Цикл — for (;;)
67   Если (0 == v)
69     Возвращает 0
72   Вызывает _Asm_mov_to_ar(_AREG_CCV, v, (_UP_CALL_FENCE | _UP_SYS_FENCE | _DOWN_CALL_FENCE | _DOWN_SYS_FENCE))
75   Объявляет — int r = static_cast<int>(_Asm_cmpxchg(_SZ_W, _SEM_ACQ, pw, v + 1, _LDHINT_NONE));
76   Если (r == v)
78     Возвращает r + 1
81   Записывает в v значение r
```

<a id="sym-1745354"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 89 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 89–89

```
89 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745355"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 90 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745356"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 97 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 97–99

```
97 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
98 Пустое тело функции.
```

<a id="sym-1745357"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 101 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-1745358"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 108 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745359"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 112 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 112–115

```
114 Операция — delete this
```

<a id="sym-1745360"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 117 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745361"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 118 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745362"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 119 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745363"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 121 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745364"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 126 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 126–129

```
128 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745365"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 131 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 131–138

```
133 Если ( atomic_decrement( &use_count_ ) == 0 )
135   Вызывает dispose()
136   Вызывает weak_release()
```

<a id="sym-1745366"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 140 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745367"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 145 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 145–151

```
147 Если ( atomic_decrement( &weak_count_ ) == 0 )
149   Вызывает destroy()
```

<a id="sym-1745368"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_acc_ia64.hpp, строка 153 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 153–156

```
155 Возвращает static_cast<int const volatile &>( use_count_ )
```

<a id="sym-1745369"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 41 · function

```
void boost::detail::atomic_increment(int32_t * pw)
```

Передаёт управление fetch_and_add с аргументами  pw, 1 . Сам вызов записан как отдельная инструкция.

AST · строки 41–46

```
45 Вызывает fetch_and_add( pw, 1 )
```

<a id="sym-1745370"></a>

## boost::detail::atomic_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 48 · function

```
int32_t boost::detail::atomic_decrement(int32_t * pw)
```

AST · строки 48–59

```
52 Объявляет — int32_t originalValue;
54 Вызывает __lwsync()
55 Записывает в originalValue значение fetch_and_add( pw, -1 )
56 Вызывает __isync()
58 Возвращает (originalValue - 1)
```

<a id="sym-1745371"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 61 · function

```
int32_t boost::detail::atomic_conditional_increment(int32_t * pw)
```

AST · строки 61–72

```
66 Объявляет — int32_t tmp = fetch_and_add( pw, 0 );
67 Цикл — for( ;; )
69   Если ( tmp == 0 )
69     Возвращает 0
70   Если ( compare_and_swap( pw, &tmp, tmp + 1 ) )
70     Возвращает (tmp + 1)
```

<a id="sym-1745372"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 78 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 78–78

```
78 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745373"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 79 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745374"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 86 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 86–88

```
86 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
87 Пустое тело функции.
```

<a id="sym-1745375"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 90 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-1745376"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 97 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745377"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 101 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 101–104

```
103 Операция — delete this
```

<a id="sym-1745378"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 106 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745379"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 107 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745380"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 108 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745381"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 110 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745382"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 115 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 115–118

```
117 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745383"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 120 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 120–127

```
122 Если ( atomic_decrement( &use_count_ ) == 0 )
124   Вызывает dispose()
125   Вызывает weak_release()
```

<a id="sym-1745384"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 129 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745385"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 134 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 134–140

```
136 Если ( atomic_decrement( &weak_count_ ) == 0 )
138   Вызывает destroy()
```

<a id="sym-1745386"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_aix.hpp, строка 142 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 142–145

```
144 Возвращает fetch_and_add( const_cast<int32_t*>(&use_count_), 0 )
```

<a id="sym-1745387"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 44 · function

```
void boost::detail::atomic_increment(register long * pw)
```

AST с фрагментами · строки 44–57

```
46 Объявляет — register int a;
48 Фрагмент с неоднозначным синтаксисом — asm
50 Операция — loop: lwarx a, 0, pw addi a, a, 1 stwcx. a, 0, pw bne- loop
```

<a id="sym-1745388"></a>

## boost::detail::atomic_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 59 · function

```
long boost::detail::atomic_decrement(register long * pw)
```

AST с фрагментами · строки 59–82

```
61 Объявляет — register int a;
63 Фрагмент с неоднозначным синтаксисом — asm
65 Ветка препроцессора — #if defined(__PPCZen__) || defined(__PPCe500__) || defined(__PPCe500v2__)
66   Фрагмент с неоднозначным синтаксисом — msync
67   Ветка препроцессора — #else
68   Фрагмент с неоднозначным синтаксисом — sync
71 Операция — loop: lwarx a, 0, pw addi a, a, -1 stwcx. a, 0, pw bne- loop isync } return a;
```

<a id="sym-1745389"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 84 · function

```
long boost::detail::atomic_conditional_increment(register long * pw)
```

AST с фрагментами · строки 84–105

```
86 Объявляет — register int a;
88 Фрагмент с неоднозначным синтаксисом — asm
90 Операция — loop: lwarx a, 0, pw cmpwi a, 0 beq store addi a, a, 1 store: stwcx. a, 0, pw bne- loop
104 Возвращает a
```

<a id="sym-1745390"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 111 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 111–111

```
111 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745391"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 112 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745392"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 119 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 119–121

```
119 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
120 Пустое тело функции.
```

<a id="sym-1745393"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 123 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-1745394"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 130 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745395"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 134 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 134–137

```
136 Операция — delete this
```

<a id="sym-1745396"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 139 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745397"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 140 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745398"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 141 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745399"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 143 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745400"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 148 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 148–151

```
150 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745401"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 153 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 153–160

```
155 Если ( atomic_decrement( &use_count_ ) == 0 )
157   Вызывает dispose()
158   Вызывает weak_release()
```

<a id="sym-1745402"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 162 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745403"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 167 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 167–173

```
169 Если ( atomic_decrement( &weak_count_ ) == 0 )
171   Вызывает destroy()
```

<a id="sym-1745404"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_cw_ppc.hpp, строка 175 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 175–178

```
177 Возвращает static_cast<long const volatile &>( use_count_ )
```

<a id="sym-1745405"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 33 · function

```
void boost::detail::atomic_increment(boost::uint_least32_t * pw)
```

Передаёт управление __atomic_fetch_add с аргументами  pw, 1, __ATOMIC_RELAXED . Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает __atomic_fetch_add( pw, 1, __ATOMIC_RELAXED )
```

<a id="sym-1745406"></a>

## boost::detail::atomic_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 38 · function

```
boost::uint_least32_t boost::detail::atomic_decrement(boost::uint_least32_t * pw)
```

Возвращает результат __atomic_fetch_sub с аргументами  pw, 1, __ATOMIC_ACQ_REL . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает __atomic_fetch_sub( pw, 1, __ATOMIC_ACQ_REL )
```

<a id="sym-1745407"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 43 · function

```
boost::uint_least32_t boost::detail::atomic_conditional_increment(boost::uint_least32_t * pw)
```

AST · строки 43–63

```
49 Объявляет — boost::uint_least32_t r = __atomic_load_n( pw, __ATOMIC_RELAXED );
51 Цикл — for( ;; )
53   Если ( r == 0 )
55     Возвращает r
58   Если ( __atomic_compare_exchange_n( pw, &r, r + 1, true, __ATOMIC_RELAXED, __ATOMIC_RELAXED ) )
60     Возвращает r
```

<a id="sym-1745408"></a>

## boost::detail::atomic_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 65 · function

```
boost::uint_least32_t boost::detail::atomic_load(boost::uint_least32_t const * pw)
```

Возвращает результат __atomic_load_n с аргументами  pw, __ATOMIC_ACQUIRE . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает __atomic_load_n( pw, __ATOMIC_ACQUIRE )
```

<a id="sym-1745409"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 74 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 74–74

```
74 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745410"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 75 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745411"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 82 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 82–84

```
82 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
83 Пустое тело функции.
```

<a id="sym-1745412"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 86 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-1745413"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 93 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745414"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 97 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 97–100

```
99 Операция — delete this
```

<a id="sym-1745415"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 102 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745416"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 103 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745417"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 104 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745418"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 106 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745419"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 111 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 111–114

```
113 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745420"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 116 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 116–123

```
118 Если ( atomic_decrement( &use_count_ ) == 1 )
120   Вызывает dispose()
121   Вызывает weak_release()
```

<a id="sym-1745421"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 125 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745422"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 130 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 130–136

```
132 Если ( atomic_decrement( &weak_count_ ) == 1 )
134   Вызывает destroy()
```

<a id="sym-1745423"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_atomic.hpp, строка 138 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 138–141

```
140 Возвращает static_cast<long>( atomic_load( &use_count_ ) )
```

<a id="sym-1745424"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 38 · function

```
void boost::detail::atomic_increment(int * pw)
```

AST · строки 38–50

```
42 Объявляет — int tmp;
47 Операция — __asm__ ("fetchadd4.rel %0=%1,1" : "=r"(tmp), "=m"(*pw) : "m"( *pw ))
```

<a id="sym-1745425"></a>

## boost::detail::atomic_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 52 · function

```
int boost::detail::atomic_decrement(int * pw)
```

AST · строки 52–66

```
56 Объявляет — int rv;
58 Операция — __asm__ ("     fetchadd4.rel %0=%1,-1 ;; \n" "     cmp.eq        p7,p0=1,%0 ;; \n" "(p7) ld4.acq       %0=%1    " : "=&r"(rv), "=m"(*pw) : "m"( *pw ) : "p7")
65 Возвращает rv
```

<a id="sym-1745426"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 68 · function

```
int boost::detail::atomic_conditional_increment(int * pw)
```

AST · строки 68–90

```
73 Объявляет — int rv, tmp, tmp2;
75 Операция — __asm__ ("0:   ld4          %0=%3           ;; \n" "     cmp.eq       p7,p0=0,%0        ;; \n" "(p7) br.cond.spnt 1f                \n" "     mov          ar.ccv=%0         \n" "     add          %1=1,%0           ;; \n" "     cmpxchg4.acq %2=%3,%1,ar.ccv ;; \n" "     cmp.ne       p7,p0=%0,%2       ;; \n" "(p7) br.cond.spnt 0b                \n" "     mov          %0=%1             ;; \n" "1:" : "=&r"(rv), "=&r"(tmp), "=&r"(tmp2), "=m"(*pw) : "m"( *pw ) : "ar.ccv", "p7")
89 Возвращает rv
```

<a id="sym-1745427"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 96 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 96–96

```
96 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745428"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 97 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745429"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 104 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 104–106

```
104 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
105 Пустое тело функции.
```

<a id="sym-1745430"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 108 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 108–110

```
109 Пустое тело функции.
```

<a id="sym-1745431"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 115 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745432"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 119 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 119–122

```
121 Операция — delete this
```

<a id="sym-1745433"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 124 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745434"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 125 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745435"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 126 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745436"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 128 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745437"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 133 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 133–136

```
135 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745438"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 138 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 138–145

```
140 Если ( atomic_decrement( &use_count_ ) == 0 )
142   Вызывает dispose()
143   Вызывает weak_release()
```

<a id="sym-1745439"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 147 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745440"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 152 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 152–158

```
154 Если ( atomic_decrement( &weak_count_ ) == 0 )
156   Вызывает destroy()
```

<a id="sym-1745441"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ia64.hpp, строка 160 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 160–163

```
162 Возвращает static_cast<int const volatile &>( use_count_ )
```

<a id="sym-1745442"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 42 · function

```
void boost::detail::atomic_increment(int * pw)
```

AST с фрагментами · строки 42–63

```
46 Объявляет — int tmp;
48 Операция — __asm__ __volatile__ ( "0:\n\t" ".set push\n\t" #if !defined(__mips_isa_rev) || (__mips_isa_rev < 6)
53 Фрагмент с неоднозначным синтаксисом — ".set mips2\n\t" #endif "ll %0, %1\n\t" "addiu %0, 1\n\t" "sc %0, %1\n\t" ".set pop\n\t" "beqz %0, 0b":
60 Операция — "=&r"( tmp ), "=m"( *pw ): "m"( *pw )
```

<a id="sym-1745443"></a>

## boost::detail::atomic_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 65 · function

```
int boost::detail::atomic_decrement(int * pw)
```

AST с фрагментами · строки 65–90

```
69 Объявляет — int rv, tmp;
71 Операция — __asm__ __volatile__ ( "0:\n\t" ".set push\n\t" #if !defined(__mips_isa_rev) || (__mips_isa_rev < 6)
76 Операция — ".set mips2\n\t" #endif "ll %1, %2\n\t" "addiu %0, %1, -1\n\t" "sc %0, %2\n\t" ".set pop\n\t" "beqz %0, 0b\n\t" "addiu %0, %1, -1": "=&r"( rv ), "=&r"( tmp ), "=m"( *pw ): "m"( *pw ): "memory
89 Возвращает rv
```

<a id="sym-1745444"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 92 · function

```
int boost::detail::atomic_conditional_increment(int * pw)
```

AST с фрагментами · строки 92–120

```
97 Объявляет — int rv, tmp;
99 Операция — __asm__ __volatile__ ( "0:\n\t" ".set push\n\t" #if !defined(__mips_isa_rev) || (__mips_isa_rev < 6)
104 Операция — ".set mips2\n\t" #endif "ll %0, %2\n\t" "beqz %0, 1f\n\t" "addiu %1, %0, 1\n\t" "sc %1, %2\n\t" ".set pop\n\t" "beqz %1, 0b\n\t" "addiu %0, %0, 1\n\t" "1:": "=&r"( rv ), "=&r"( tmp ), "=m"( *pw ): "m"( *pw ): "memory
119 Возвращает rv
```

<a id="sym-1745445"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 126 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 126–126

```
126 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745446"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 127 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745447"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 134 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 134–136

```
134 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
135 Пустое тело функции.
```

<a id="sym-1745448"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 138 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 138–140

```
139 Пустое тело функции.
```

<a id="sym-1745449"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 145 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745450"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 149 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 149–152

```
151 Операция — delete this
```

<a id="sym-1745451"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 154 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745452"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 155 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745453"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 156 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745454"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 158 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745455"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 163 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 163–166

```
165 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745456"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 168 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 168–175

```
170 Если ( atomic_decrement( &use_count_ ) == 0 )
172   Вызывает dispose()
173   Вызывает weak_release()
```

<a id="sym-1745457"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 177 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745458"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 182 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 182–188

```
184 Если ( atomic_decrement( &weak_count_ ) == 0 )
186   Вызывает destroy()
```

<a id="sym-1745459"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_mips.hpp, строка 190 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 190–193

```
192 Возвращает static_cast<int const volatile &>( use_count_ )
```

<a id="sym-1745460"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 46 · function

```
void boost::detail::atomic_increment(int * pw)
```

AST · строки 46–64

```
50 Объявляет — int tmp;
52 Операция — __asm__ ( "0:\n\t" "lwarx %1, 0, %2\n\t" "addi %1, %1, 1\n\t" "stwcx. %1, 0, %2\n\t" "bne- 0b": "=m"( *pw ), "=&b"( tmp ): "r"( pw ), "m"( *pw ): "cc" )
```

<a id="sym-1745461"></a>

## boost::detail::atomic_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 66 · function

```
int boost::detail::atomic_decrement(int * pw)
```

AST · строки 66–88

```
70 Объявляет — int rv;
72 Операция — __asm__ __volatile__ ( "sync\n\t" "0:\n\t" "lwarx %1, 0, %2\n\t" "addi %1, %1, -1\n\t" "stwcx. %1, 0, %2\n\t" "bne- 0b\n\t" "isync": "=m"( *pw ), "=&b"( rv ): "r"( pw ), "m"( *pw ): "memory", "cc" )
87 Возвращает rv
```

<a id="sym-1745462"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 90 · function

```
int boost::detail::atomic_conditional_increment(int * pw)
```

AST · строки 90–114

```
95 Объявляет — int rv;
97 Операция — __asm__ ( "0:\n\t" "lwarx %1, 0, %2\n\t" "cmpwi %1, 0\n\t" "beq 1f\n\t" "addi %1, %1, 1\n\t" "1:\n\t" "stwcx. %1, 0, %2\n\t" "bne- 0b": "=m"( *pw ), "=&b"( rv ): "r"( pw ), "m"( *pw ): "cc" )
113 Возвращает rv
```

<a id="sym-1745463"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 120 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 120–120

```
120 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745464"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 121 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745465"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 128 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 128–130

```
128 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
129 Пустое тело функции.
```

<a id="sym-1745466"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 132 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 132–134

```
133 Пустое тело функции.
```

<a id="sym-1745467"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 139 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745468"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 143 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 143–146

```
145 Операция — delete this
```

<a id="sym-1745469"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 148 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745470"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 149 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745471"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 150 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745472"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 152 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745473"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 157 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 157–160

```
159 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745474"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 162 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 162–169

```
164 Если ( atomic_decrement( &use_count_ ) == 0 )
166   Вызывает dispose()
167   Вызывает weak_release()
```

<a id="sym-1745475"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 171 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745476"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 176 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 176–182

```
178 Если ( atomic_decrement( &weak_count_ ) == 0 )
180   Вызывает destroy()
```

<a id="sym-1745477"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_ppc.hpp, строка 184 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 184–187

```
186 Возвращает static_cast<int const volatile &>( use_count_ )
```

<a id="sym-1745478"></a>

## boost::detail::compare_and_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 42 · function

```
int32_t boost::detail::compare_and_swap(int32_t * dest_,int32_t compare_,int32_t swap_)
```

AST · строки 42–50

```
44 Операция — __asm__ __volatile__( "cas [%1], %2, %0" : "+r" (swap_) : "r" (dest_), "r" (compare_) : "memory" )
49 Возвращает swap_
```

<a id="sym-1745479"></a>

## boost::detail::atomic_fetch_and_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 52 · function

```
int32_t boost::detail::atomic_fetch_and_add(int32_t * pw,int32_t dv)
```

AST · строки 52–67

```
58 Цикл — for( ;; )
60   Объявляет — int32_t r = *pw;
62   Если ( __builtin_expect((compare_and_swap(pw, r, r + dv) == r), 1) )
64     Возвращает r
```

<a id="sym-1745480"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 69 · function

```
void boost::detail::atomic_increment(int32_t * pw)
```

Передаёт управление atomic_fetch_and_add с аргументами  pw, 1 . Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает atomic_fetch_and_add( pw, 1 )
```

<a id="sym-1745481"></a>

## boost::detail::atomic_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 74 · function

```
int32_t boost::detail::atomic_decrement(int32_t * pw)
```

Возвращает результат atomic_fetch_and_add с аргументами  pw, -1 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает atomic_fetch_and_add( pw, -1 )
```

<a id="sym-1745482"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 79 · function

```
int32_t boost::detail::atomic_conditional_increment(int32_t * pw)
```

AST · строки 79–99

```
85 Цикл — for( ;; )
87   Объявляет — int32_t r = *pw;
89   Если ( r == 0 )
91     Возвращает r
94   Если ( __builtin_expect( ( compare_and_swap( pw, r, r + 1 ) == r ), 1 ) )
96     Возвращает r
```

<a id="sym-1745483"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 105 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 105–105

```
105 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745484"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 106 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745485"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 113 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 113–115

```
113 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
114 Пустое тело функции.
```

<a id="sym-1745486"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 117 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 117–119

```
118 Пустое тело функции.
```

<a id="sym-1745487"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 124 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745488"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 128 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 128–131

```
130 Операция — delete this
```

<a id="sym-1745489"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 133 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745490"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 134 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745491"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 135 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745492"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 137 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745493"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 142 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 142–145

```
144 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745494"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 147 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 147–154

```
149 Если ( atomic_decrement( &use_count_ ) == 1 )
151   Вызывает dispose()
152   Вызывает weak_release()
```

<a id="sym-1745495"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 156 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745496"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 161 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 161–167

```
163 Если ( atomic_decrement( &weak_count_ ) == 1 )
165   Вызывает destroy()
```

<a id="sym-1745497"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_sparc.hpp, строка 169 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 169–172

```
171 Возвращает const_cast< int32_t const volatile & >( use_count_ )
```

<a id="sym-1745498"></a>

## boost::detail::atomic_exchange_and_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 46 · function

```
int boost::detail::atomic_exchange_and_add(int * pw,int dv)
```

AST · строки 46–64

```
52 Объявляет — int r;
54 Операция — __asm__ __volatile__ ( "lock\n\t" "xadd %1, %0": "=m"( *pw ), "=r"( r ): // outputs (%0, %1) "m"( *pw ), "1"( dv ): // inputs (%2, %3 == %1) "memory", "cc" // clobbers )
63 Возвращает r
```

<a id="sym-1745499"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 66 · function

```
void boost::detail::atomic_increment(int * pw)
```

AST · строки 66–78

```
70 Операция — __asm__ ( "lock\n\t" "incl %0": "=m"( *pw ): // output (%0) "m"( *pw ): // input (%1) "cc" // clobbers )
```

<a id="sym-1745500"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 80 · function

```
int boost::detail::atomic_conditional_increment(int * pw)
```

AST · строки 80–106

```
86 Объявляет — int rv, tmp;
88 Операция — __asm__ ( "movl %0, %%eax\n\t" "0:\n\t" "test %%eax, %%eax\n\t" "je 1f\n\t" "movl %%eax, %2\n\t" "incl %2\n\t" "lock\n\t" "cmpxchgl %2, %0\n\t" "jne 0b\n\t" "1:": "=m"( *pw ), "=&a"( rv ), "=&r"( tmp ): // outputs (%0, %1, %2) "m"( *pw ): // input (%3) "cc" // clobbers )
105 Возвращает rv
```

<a id="sym-1745501"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 112 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 112–112

```
112 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745502"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 113 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745503"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 120 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 120–122

```
120 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
121 Пустое тело функции.
```

<a id="sym-1745504"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 124 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-1745505"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 131 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745506"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 135 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 135–138

```
137 Операция — delete this
```

<a id="sym-1745507"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 140 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745508"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 141 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745509"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 142 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745510"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 144 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745511"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 149 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 149–152

```
151 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745512"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 154 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 154–161

```
156 Если ( atomic_exchange_and_add( &use_count_, -1 ) == 1 )
158   Вызывает dispose()
159   Вызывает weak_release()
```

<a id="sym-1745513"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 163 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745514"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 168 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 168–174

```
170 Если ( atomic_exchange_and_add( &weak_count_, -1 ) == 1 )
172   Вызывает destroy()
```

<a id="sym-1745515"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_gcc_x86.hpp, строка 176 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 176–179

```
178 Возвращает static_cast<int const volatile &>( use_count_ )
```

<a id="sym-1745516"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 42 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 42–42

```
42 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745517"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 43 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745518"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 50 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 50–52

```
50 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
51 Пустое тело функции.
```

<a id="sym-1745519"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 54 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1745520"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 61 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745521"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 65 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 65–68

```
67 Операция — delete this
```

<a id="sym-1745522"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 70 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745523"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 71 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745524"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 72 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745525"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 74 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

AST · строки 74–77

```
76 Операция — ++use_count_
```

<a id="sym-1745526"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 79 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 79–84

```
81 Если ( use_count_ == 0 )
81   Возвращает false
82 Операция — ++use_count_
83 Возвращает true
```

<a id="sym-1745527"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 86 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 86–93

```
88 Если ( --use_count_ == 0 )
90   Вызывает dispose()
91   Вызывает weak_release()
```

<a id="sym-1745528"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 95 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

AST · строки 95–98

```
97 Операция — ++weak_count_
```

<a id="sym-1745529"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 100 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 100–106

```
102 Если ( --weak_count_ == 0 )
104   Вызывает destroy()
```

<a id="sym-1745530"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_nt.hpp, строка 108 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 108–111

```
110 Возвращает use_count_
```

<a id="sym-1745531"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 44 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 44–44

```
44 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745532"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 45 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745533"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 54 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 54–63

```
54 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
58 Ветка препроцессора — #if defined(__hpux) && defined(_DECTHREADS_)
59   Вызывает BOOST_VERIFY( pthread_mutex_init( &m_, pthread_mutexattr_default ) == 0 )
60   Ветка препроцессора — #else
61     Вызывает BOOST_VERIFY( pthread_mutex_init( &m_, 0 ) == 0 )
```

<a id="sym-1745534"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 65 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 65–68

```
67 Вызывает BOOST_VERIFY( pthread_mutex_destroy( &m_ ) == 0 )
```

<a id="sym-1745535"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 73 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745536"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 77 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 77–80

```
79 Операция — delete this
```

<a id="sym-1745537"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 82 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745538"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 83 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745539"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 84 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745540"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 86 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

AST · строки 86–91

```
88 Вызывает BOOST_VERIFY( pthread_mutex_lock( &m_ ) == 0 )
89 Операция — ++use_count_
90 Вызывает BOOST_VERIFY( pthread_mutex_unlock( &m_ ) == 0 )
```

<a id="sym-1745541"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 93 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 93–99

```
95 Вызывает BOOST_VERIFY( pthread_mutex_lock( &m_ ) == 0 )
96 Объявляет — bool r = use_count_ == 0? false: ( ++use_count_, true );
97 Вызывает BOOST_VERIFY( pthread_mutex_unlock( &m_ ) == 0 )
98 Возвращает r
```

<a id="sym-1745542"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 101 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 101–112

```
103 Вызывает BOOST_VERIFY( pthread_mutex_lock( &m_ ) == 0 )
104 Объявляет — boost::int_least32_t new_use_count = --use_count_;
105 Вызывает BOOST_VERIFY( pthread_mutex_unlock( &m_ ) == 0 )
107 Если ( new_use_count == 0 )
109   Вызывает dispose()
110   Вызывает weak_release()
```

<a id="sym-1745543"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 114 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

AST · строки 114–119

```
116 Вызывает BOOST_VERIFY( pthread_mutex_lock( &m_ ) == 0 )
117 Операция — ++weak_count_
118 Вызывает BOOST_VERIFY( pthread_mutex_unlock( &m_ ) == 0 )
```

<a id="sym-1745544"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 121 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 121–131

```
123 Вызывает BOOST_VERIFY( pthread_mutex_lock( &m_ ) == 0 )
124 Объявляет — boost::int_least32_t new_weak_count = --weak_count_;
125 Вызывает BOOST_VERIFY( pthread_mutex_unlock( &m_ ) == 0 )
127 Если ( new_weak_count == 0 )
129   Вызывает destroy()
```

<a id="sym-1745545"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_pt.hpp, строка 133 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 133–140

```
135 Вызывает BOOST_VERIFY( pthread_mutex_lock( &m_ ) == 0 )
136 Объявляет — boost::int_least32_t r = use_count_;
137 Вызывает BOOST_VERIFY( pthread_mutex_unlock( &m_ ) == 0 )
139 Возвращает r
```

<a id="sym-1745546"></a>

## boost::detail::compare_and_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 42 · function

```
uint32_t boost::detail::compare_and_swap(uint32_t * dest_,uint32_t compare_,uint32_t swap_)
```

Возвращает результат __builtin_cellAtomicCompareAndSwap32 с аргументами dest_,compare_,swap_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает __builtin_cellAtomicCompareAndSwap32(dest_,compare_,swap_)
```

<a id="sym-1745547"></a>

## boost::detail::atomic_fetch_and_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 47 · function

```
uint32_t boost::detail::atomic_fetch_and_add(uint32_t * pw,uint32_t dv)
```

AST · строки 47–62

```
53 Цикл — for( ;; )
55   Объявляет — uint32_t r = *pw;
57   Если ( __builtin_expect((compare_and_swap(pw, r, r + dv) == r), 1) )
59     Возвращает r
```

<a id="sym-1745548"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 64 · function

```
void boost::detail::atomic_increment(uint32_t * pw)
```

AST · строки 64–67

```
66 Операция — (void) __builtin_cellAtomicIncr32( pw )
```

<a id="sym-1745549"></a>

## boost::detail::atomic_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 69 · function

```
uint32_t boost::detail::atomic_decrement(uint32_t * pw)
```

Возвращает результат __builtin_cellAtomicDecr32 с аргументами  pw . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает __builtin_cellAtomicDecr32( pw )
```

<a id="sym-1745550"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 74 · function

```
uint32_t boost::detail::atomic_conditional_increment(uint32_t * pw)
```

AST · строки 74–94

```
80 Цикл — for( ;; )
82   Объявляет — uint32_t r = *pw;
84   Если ( r == 0 )
86     Возвращает r
89   Если ( __builtin_expect( ( compare_and_swap( pw, r, r + 1 ) == r ), 1 ) )
91     Возвращает r
```

<a id="sym-1745551"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 100 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 100–100

```
100 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745552"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 101 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745553"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 108 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 108–110

```
108 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
109 Пустое тело функции.
```

<a id="sym-1745554"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 112 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 112–114

```
113 Пустое тело функции.
```

<a id="sym-1745555"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 119 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745556"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 123 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 123–126

```
125 Операция — delete this
```

<a id="sym-1745557"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 128 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745558"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 129 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745559"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 130 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745560"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 132 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745561"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 137 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 137–140

```
139 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745562"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 142 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 142–149

```
144 Если ( atomic_decrement( &use_count_ ) == 1 )
146   Вызывает dispose()
147   Вызывает weak_release()
```

<a id="sym-1745563"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 151 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745564"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 156 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 156–162

```
158 Если ( atomic_decrement( &weak_count_ ) == 1 )
160   Вызывает destroy()
```

<a id="sym-1745565"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_snc_ps3.hpp, строка 164 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 164–167

```
166 Возвращает const_cast< uint32_t const volatile & >( use_count_ )
```

<a id="sym-1745566"></a>

## boost::detail::atomic_exchange_and_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 38 · function

```
int boost::detail::atomic_exchange_and_add(int * pw,int dv)
```

AST · строки 38–45

```
40 Объявляет — spinlock_pool<1>::scoped_lock lock( pw );
42 Объявляет — int r = *pw;
43 Обновляет *pw операцией += с dv
44 Возвращает r
```

<a id="sym-1745567"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 47 · function

```
void boost::detail::atomic_increment(int * pw)
```

AST · строки 47–51

```
49 Объявляет — spinlock_pool<1>::scoped_lock lock( pw );
50 Операция — ++*pw
```

<a id="sym-1745568"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 53 · function

```
int boost::detail::atomic_conditional_increment(int * pw)
```

AST · строки 53–60

```
55 Объявляет — spinlock_pool<1>::scoped_lock lock( pw );
57 Объявляет — int rv = *pw;
58 Если ( rv != 0 )
58   Операция — ++*pw
59 Возвращает rv
```

<a id="sym-1745569"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 66 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 66–66

```
66 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745570"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 67 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745571"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 74 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 74–76

```
74 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
75 Пустое тело функции.
```

<a id="sym-1745572"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 78 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1745573"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 85 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745574"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 89 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 89–92

```
91 Операция — delete this
```

<a id="sym-1745575"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 94 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745576"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 95 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745577"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 96 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745578"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 98 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745579"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 103 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 103–106

```
105 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745580"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 108 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 108–115

```
110 Если ( atomic_exchange_and_add( &use_count_, -1 ) == 1 )
112   Вызывает dispose()
113   Вызывает weak_release()
```

<a id="sym-1745581"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 117 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745582"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 122 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 122–128

```
124 Если ( atomic_exchange_and_add( &weak_count_, -1 ) == 1 )
126   Вызывает destroy()
```

<a id="sym-1745583"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_spin.hpp, строка 130 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 130–134

```
132 Объявляет — spinlock_pool<1>::scoped_lock lock( &use_count_ );
133 Возвращает use_count_
```

<a id="sym-1745584"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 36 · function

```
void boost::detail::atomic_increment(std::atomic_int_least32_t * pw)
```

Передаёт управление pw->fetch_add с аргументами  1, std::memory_order_relaxed . Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает pw->fetch_add( 1, std::memory_order_relaxed )
```

<a id="sym-1745585"></a>

## boost::detail::atomic_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 41 · function

```
std::int_least32_t boost::detail::atomic_decrement(std::atomic_int_least32_t * pw)
```

Возвращает результат pw->fetch_sub с аргументами  1, std::memory_order_acq_rel . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает pw->fetch_sub( 1, std::memory_order_acq_rel )
```

<a id="sym-1745586"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 46 · function

```
std::int_least32_t boost::detail::atomic_conditional_increment(std::atomic_int_least32_t * pw)
```

AST · строки 46–66

```
52 Объявляет — std::int_least32_t r = pw->load( std::memory_order_relaxed );
54 Цикл — for( ;; )
56   Если ( r == 0 )
58     Возвращает r
61   Если ( pw->compare_exchange_weak( r, r + 1, std::memory_order_relaxed, std::memory_order_relaxed ) )
63     Возвращает r
```

<a id="sym-1745587"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 72 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 72–72

```
72 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745588"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 73 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745589"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 80 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 80–82

```
80 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
81 Пустое тело функции.
```

<a id="sym-1745590"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 84 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-1745591"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 91 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745592"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 95 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 95–98

```
97 Операция — delete this
```

<a id="sym-1745593"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 100 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745594"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 101 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745595"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 102 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745596"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 104 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745597"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 109 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 109–112

```
111 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745598"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 114 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 114–121

```
116 Если ( atomic_decrement( &use_count_ ) == 1 )
118   Вызывает dispose()
119   Вызывает weak_release()
```

<a id="sym-1745599"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 123 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745600"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 128 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 128–134

```
130 Если ( atomic_decrement( &weak_count_ ) == 1 )
132   Вызывает destroy()
```

<a id="sym-1745601"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_std_atomic.hpp, строка 136 · function

```
long boost::detail::sp_counted_base::use_count() const
```

Возвращает результат use_count_.load с аргументами  std::memory_order_acquire . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает use_count_.load( std::memory_order_acquire )
```

<a id="sym-1745602"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 49 · function

```
void boost::detail::atomic_increment(sp_int32_t * pw)
```

Передаёт управление __sync_fetch_and_add с аргументами  pw, 1 . Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает __sync_fetch_and_add( pw, 1 )
```

<a id="sym-1745603"></a>

## boost::detail::atomic_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 54 · function

```
sp_int32_t boost::detail::atomic_decrement(sp_int32_t * pw)
```

Возвращает результат __sync_fetch_and_add с аргументами  pw, -1 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает __sync_fetch_and_add( pw, -1 )
```

<a id="sym-1745604"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 59 · function

```
sp_int32_t boost::detail::atomic_conditional_increment(sp_int32_t * pw)
```

AST · строки 59–85

```
65 Объявляет — sp_int32_t r = *pw;
67 Цикл — for( ;; )
69   Если ( r == 0 )
71     Возвращает r
74   Объявляет — sp_int32_t r2 = __sync_val_compare_and_swap( pw, r, r + 1 );
76   Если ( r2 == r )
78     Возвращает r
80   Иначе
82     Записывает в r значение r2
```

<a id="sym-1745605"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 91 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 91–91

```
91 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745606"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 92 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745607"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 99 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 99–101

```
99 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
100 Пустое тело функции.
```

<a id="sym-1745608"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 103 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 103–105

```
104 Пустое тело функции.
```

<a id="sym-1745609"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 110 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745610"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 114 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 114–117

```
116 Операция — delete this
```

<a id="sym-1745611"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 119 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745612"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 120 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745613"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 121 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745614"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 123 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745615"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 128 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 128–131

```
130 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745616"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 133 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 133–140

```
135 Если ( atomic_decrement( &use_count_ ) == 1 )
137   Вызывает dispose()
138   Вызывает weak_release()
```

<a id="sym-1745617"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 142 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745618"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 147 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 147–153

```
149 Если ( atomic_decrement( &weak_count_ ) == 1 )
151   Вызывает destroy()
```

<a id="sym-1745619"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_sync.hpp, строка 155 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 155–158

```
157 Возвращает const_cast< sp_int32_t const volatile & >( use_count_ )
```

<a id="sym-1745620"></a>

## BOOST_SP_OBSOLETE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 35 · prototype

```
BOOST_SP_OBSOLETE()
```

[Одноимённые определения макроса](macros.md#macro-142)

<a id="sym-1745621"></a>

## __isync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 38 · prototype

```
void __isync(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745622"></a>

## __fetch_and_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 39 · prototype

```
int __fetch_and_add(volatile int * addr,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745623"></a>

## __compare_and_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 40 · prototype

```
int __compare_and_swap(volatile int *,int *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745624"></a>

## boost::detail::atomic_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 48 · function

```
void boost::detail::atomic_increment(int * pw)
```

AST · строки 48–54

```
51 Вызывает __lwsync()
52 Вызывает __fetch_and_add(pw, 1)
53 Вызывает __isync()
```

<a id="sym-1745625"></a>

## boost::detail::atomic_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 56 · function

```
int boost::detail::atomic_decrement(int * pw)
```

AST · строки 56–64

```
59 Вызывает __lwsync()
60 Объявляет — int originalValue = __fetch_and_add(pw, -1);
61 Вызывает __isync()
63 Возвращает (originalValue - 1)
```

<a id="sym-1745626"></a>

## boost::detail::atomic_conditional_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 66 · function

```
int boost::detail::atomic_conditional_increment(int * pw)
```

AST · строки 66–82

```
71 Вызывает __lwsync()
72 Объявляет — int v = *const_cast<volatile int*>(pw);
73 Цикл — for (;;) // loop until state is known
76   Если (v == 0)
76     Возвращает 0
77   Если (__compare_and_swap(pw, &v, v + 1))
79     Вызывает __isync()
79     Возвращает (v + 1)
```

<a id="sym-1745627"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 88 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 88–88

```
88 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745628"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 89 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745629"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 97 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 97–99

```
97 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
98 Пустое тело функции.
```

<a id="sym-1745630"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 101 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-1745631"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 108 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745632"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 112 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 112–115

```
114 Операция — delete this
```

<a id="sym-1745633"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 117 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745634"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 118 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745635"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 119 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745636"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 121 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление atomic_increment с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает atomic_increment( &use_count_ )
```

<a id="sym-1745637"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 126 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 126–129

```
128 Возвращает atomic_conditional_increment( &use_count_ ) != 0
```

<a id="sym-1745638"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 131 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 131–138

```
133 Если ( atomic_decrement( &use_count_ ) == 0 )
135   Вызывает dispose()
136   Вызывает weak_release()
```

<a id="sym-1745639"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 140 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление atomic_increment с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает atomic_increment( &weak_count_ )
```

<a id="sym-1745640"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 145 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 145–151

```
147 Если ( atomic_decrement( &weak_count_ ) == 0 )
149   Вызывает destroy()
```

<a id="sym-1745641"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_vacpp_ppc.hpp, строка 153 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 153–156

```
155 Возвращает *const_cast<volatile int*>(&use_count_)
```

<a id="sym-1745642"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 49 · prototype

```
boost::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Вхождение вызова · строки 49–49

```
49 В теле другой функции вызывается sp_counted_base( sp_counted_base const & ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1745643"></a>

## boost::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 50 · prototype

```
sp_counted_base & boost::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745644"></a>

## boost::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 57 · function

```
boost::detail::sp_counted_base::sp_counted_base()
```

AST · строки 57–59

```
57 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
58 Пустое тело функции.
```

<a id="sym-1745645"></a>

## boost::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 61 · function

```
boost::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1745646"></a>

## boost::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 68 · prototype

```
void boost::detail::sp_counted_base::dispose()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745647"></a>

## boost::detail::sp_counted_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 72 · function

```
void boost::detail::sp_counted_base::destroy()
```

AST · строки 72–75

```
74 Операция — delete this
```

<a id="sym-1745648"></a>

## boost::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 77 · prototype

```
void * boost::detail::sp_counted_base::get_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745649"></a>

## boost::detail::sp_counted_base::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 78 · prototype

```
void * boost::detail::sp_counted_base::get_local_deleter(sp_typeinfo_ const & ti)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745650"></a>

## boost::detail::sp_counted_base::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 79 · prototype

```
void * boost::detail::sp_counted_base::get_untyped_deleter()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1745651"></a>

## boost::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 81 · function

```
void boost::detail::sp_counted_base::add_ref_copy()
```

Передаёт управление BOOST_SP_INTERLOCKED_INCREMENT с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает BOOST_SP_INTERLOCKED_INCREMENT( &use_count_ )
```

<a id="sym-1745652"></a>

## boost::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 86 · function

```
bool boost::detail::sp_counted_base::add_ref_lock()
```

AST · строки 86–95

```
88 Цикл — for( ;; )
90   Объявляет — long tmp = static_cast< long const volatile& >( use_count_ );
91   Если ( tmp == 0 )
91     Возвращает false
93   Если ( BOOST_SP_INTERLOCKED_COMPARE_EXCHANGE( &use_count_, tmp + 1, tmp ) == tmp )
93     Возвращает true
```

<a id="sym-1745653"></a>

## boost::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 97 · function

```
void boost::detail::sp_counted_base::release()
```

AST · строки 97–104

```
99 Если ( BOOST_SP_INTERLOCKED_DECREMENT( &use_count_ ) == 0 )
101   Вызывает dispose()
102   Вызывает weak_release()
```

<a id="sym-1745654"></a>

## boost::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 106 · function

```
void boost::detail::sp_counted_base::weak_add_ref()
```

Передаёт управление BOOST_SP_INTERLOCKED_INCREMENT с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает BOOST_SP_INTERLOCKED_INCREMENT( &weak_count_ )
```

<a id="sym-1745655"></a>

## boost::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 111 · function

```
void boost::detail::sp_counted_base::weak_release()
```

AST · строки 111–117

```
113 Если ( BOOST_SP_INTERLOCKED_DECREMENT( &weak_count_ ) == 0 )
115   Вызывает destroy()
```

<a id="sym-1745656"></a>

## boost::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_base_w32.hpp, строка 119 · function

```
long boost::detail::sp_counted_base::use_count() const
```

AST · строки 119–122

```
121 Возвращает static_cast<long const volatile &>( use_count_ )
```

<a id="sym-1745657"></a>

## boost::sp_scalar_constructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 43 · prototype

```
void boost::sp_scalar_constructor_hook(void * px,std::size_t size,void * pn)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 193](symbols-1745.md#sym-1744239) · [строка 80](symbols-1746.md#sym-1745663) · [строка 69](symbols-1747.md#sym-1746009) · [строка 78](symbols-1747.md#sym-1746010)

<a id="sym-1745658"></a>

## boost::sp_scalar_destructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 44 · prototype

```
void boost::sp_scalar_destructor_hook(void * px,std::size_t size,void * pn)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 207](symbols-1745.md#sym-1744242) · [строка 87](symbols-1746.md#sym-1745664) · [строка 87](symbols-1747.md#sym-1746011)

<a id="sym-1745659"></a>

## boost::detail::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 55 · function

```
D * boost::detail::get_local_deleter(D *)
```

AST · строки 55–58

```
57 Возвращает 0
```

<a id="sym-1745660"></a>

## boost::detail::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 60 · prototype

```
D * boost::detail::get_local_deleter(local_sp_deleter<D> * p)
```

[Разбор связанной реализации](symbols-1746.md#sym-1745265)

<a id="sym-1745661"></a>

## boost::detail::sp_counted_impl_p::sp_counted_impl_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 70 · prototype

```
boost::detail::sp_counted_impl_p::sp_counted_impl_p(sp_counted_impl_p const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745662"></a>

## boost::detail::sp_counted_impl_p::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 71 · prototype

```
sp_counted_impl_p & boost::detail::sp_counted_impl_p::operator =(sp_counted_impl_p const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745663"></a>

## boost::detail::sp_counted_impl_p::sp_counted_impl_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 77 · function

```
boost::detail::sp_counted_impl_p::sp_counted_impl_p(X * px)
```

AST · строки 77–82

```
77 Инициализирует — : px_( px )
79 Ветка препроцессора — #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS)
80   Вызывает boost::sp_scalar_constructor_hook( px, sizeof(X), this )
```

<a id="sym-1745664"></a>

## boost::detail::sp_counted_impl_p::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 84 · function

```
void boost::detail::sp_counted_impl_p::dispose()
```

AST · строки 84–90

```
86 Ветка препроцессора — #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS)
87   Вызывает boost::sp_scalar_destructor_hook( px_, sizeof(X), this )
89 Вызывает boost::checked_delete( px_ )
```

<a id="sym-1745665"></a>

## boost::detail::sp_counted_impl_p::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 92 · function

```
void * boost::detail::sp_counted_impl_p::get_deleter(sp_typeinfo_ const &)
```

AST · строки 92–95

```
94 Возвращает 0
```

<a id="sym-1745666"></a>

## boost::detail::sp_counted_impl_p::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 97 · function

```
void * boost::detail::sp_counted_impl_p::get_local_deleter(sp_typeinfo_ const &)
```

AST · строки 97–100

```
99 Возвращает 0
```

<a id="sym-1745667"></a>

## boost::detail::sp_counted_impl_p::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 102 · function

```
void * boost::detail::sp_counted_impl_p::get_untyped_deleter()
```

AST · строки 102–105

```
104 Возвращает 0
```

<a id="sym-1745668"></a>

## boost::detail::sp_counted_impl_p::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 109 · function

```
void * boost::detail::sp_counted_impl_p::operator new(std::size_t)
```

AST · строки 109–112

```
111 Возвращает std::allocator<this_type>().allocate( 1, static_cast<this_type *>(0) )
```

<a id="sym-1745669"></a>

## boost::detail::sp_counted_impl_p::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 114 · function

```
void boost::detail::sp_counted_impl_p::operator delete(void * p)
```

AST · строки 114–117

```
116 Вызывает std::allocator<this_type>().deallocate( static_cast<this_type *>(p), 1 )
```

<a id="sym-1745670"></a>

## boost::detail::sp_counted_impl_p::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 123 · function

```
void * boost::detail::sp_counted_impl_p::operator new(std::size_t)
```

AST · строки 123–126

```
125 Возвращает quick_allocator<this_type>::alloc()
```

<a id="sym-1745671"></a>

## boost::detail::sp_counted_impl_p::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 128 · function

```
void boost::detail::sp_counted_impl_p::operator delete(void * p)
```

AST · строки 128–131

```
130 Вызывает quick_allocator<this_type>::dealloc( p )
```

<a id="sym-1745672"></a>

## boost::detail::sp_counted_impl_pd::sp_counted_impl_pd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 143 · prototype

```
boost::detail::sp_counted_impl_pd::sp_counted_impl_pd(sp_counted_impl_pd const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745673"></a>

## boost::detail::sp_counted_impl_pd::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 144 · prototype

```
sp_counted_impl_pd & boost::detail::sp_counted_impl_pd::operator =(sp_counted_impl_pd const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745674"></a>

## boost::detail::sp_counted_impl_pd::sp_counted_impl_pd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 152 · function

```
boost::detail::sp_counted_impl_pd::sp_counted_impl_pd(P p,D & d)
```

AST · строки 152–154

```
152 Инициализирует — : ptr( p ), del( static_cast< D&& >( d ) )
153 Пустое тело функции.
```

<a id="sym-1745675"></a>

## boost::detail::sp_counted_impl_pd::sp_counted_impl_pd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 156 · function

```
boost::detail::sp_counted_impl_pd::sp_counted_impl_pd(P p)
```

AST · строки 156–158

```
156 Инициализирует — : ptr( p ), del()
157 Пустое тело функции.
```

<a id="sym-1745676"></a>

## boost::detail::sp_counted_impl_pd::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 160 · function

```
void boost::detail::sp_counted_impl_pd::dispose()
```

Передаёт управление del с аргументами  ptr . Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает del( ptr )
```

<a id="sym-1745677"></a>

## boost::detail::sp_counted_impl_pd::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 165 · function

```
void * boost::detail::sp_counted_impl_pd::get_deleter(sp_typeinfo_ const & ti)
```

AST · строки 165–168

```
167 Возвращает ti == BOOST_SP_TYPEID_(D)? &reinterpret_cast<char&>( del ): 0
```

<a id="sym-1745678"></a>

## boost::detail::sp_counted_impl_pd::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 170 · function

```
void * boost::detail::sp_counted_impl_pd::get_local_deleter(sp_typeinfo_ const & ti)
```

AST · строки 170–173

```
172 Возвращает ti == BOOST_SP_TYPEID_(D)? boost::detail::get_local_deleter( boost::addressof( del ) ): 0
```

<a id="sym-1745679"></a>

## boost::detail::sp_counted_impl_pd::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 175 · function

```
void * boost::detail::sp_counted_impl_pd::get_untyped_deleter()
```

AST · строки 175–178

```
177 Возвращает &reinterpret_cast<char&>( del )
```

<a id="sym-1745680"></a>

## boost::detail::sp_counted_impl_pd::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 182 · function

```
void * boost::detail::sp_counted_impl_pd::operator new(std::size_t)
```

AST · строки 182–185

```
184 Возвращает std::allocator<this_type>().allocate( 1, static_cast<this_type *>(0) )
```

<a id="sym-1745681"></a>

## boost::detail::sp_counted_impl_pd::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 187 · function

```
void boost::detail::sp_counted_impl_pd::operator delete(void * p)
```

AST · строки 187–190

```
189 Вызывает std::allocator<this_type>().deallocate( static_cast<this_type *>(p), 1 )
```

<a id="sym-1745682"></a>

## boost::detail::sp_counted_impl_pd::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 196 · function

```
void * boost::detail::sp_counted_impl_pd::operator new(std::size_t)
```

AST · строки 196–199

```
198 Возвращает quick_allocator<this_type>::alloc()
```

<a id="sym-1745683"></a>

## boost::detail::sp_counted_impl_pd::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 201 · function

```
void boost::detail::sp_counted_impl_pd::operator delete(void * p)
```

AST · строки 201–204

```
203 Вызывает quick_allocator<this_type>::dealloc( p )
```

<a id="sym-1745684"></a>

## boost::detail::sp_counted_impl_pda::sp_counted_impl_pda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 217 · prototype

```
boost::detail::sp_counted_impl_pda::sp_counted_impl_pda(sp_counted_impl_pda const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745685"></a>

## boost::detail::sp_counted_impl_pda::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 218 · prototype

```
sp_counted_impl_pda & boost::detail::sp_counted_impl_pda::operator =(sp_counted_impl_pda const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745686"></a>

## boost::detail::sp_counted_impl_pda::sp_counted_impl_pda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 226 · function

```
boost::detail::sp_counted_impl_pda::sp_counted_impl_pda(P p,D & d,A a)
```

AST · строки 226–228

```
226 Инициализирует — : p_( p ), d_( static_cast< D&& >( d ) ), a_( a )
227 Пустое тело функции.
```

<a id="sym-1745687"></a>

## boost::detail::sp_counted_impl_pda::sp_counted_impl_pda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 230 · function

```
boost::detail::sp_counted_impl_pda::sp_counted_impl_pda(P p,A a)
```

AST · строки 230–232

```
230 Инициализирует — : p_( p ), d_( a ), a_( a )
231 Пустое тело функции.
```

<a id="sym-1745688"></a>

## boost::detail::sp_counted_impl_pda::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 234 · function

```
void boost::detail::sp_counted_impl_pda::dispose()
```

Передаёт управление d_ с аргументами  p_ . Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает d_( p_ )
```

<a id="sym-1745689"></a>

## boost::detail::sp_counted_impl_pda::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 239 · function

```
void boost::detail::sp_counted_impl_pda::destroy()
```

AST · строки 239–248

```
241 Операция — typedef typename std::allocator_traits<A>::template rebind_alloc< this_type > A2;
243 Объявляет — A2 a2( a_ );
245 Вызывает this->~this_type()
247 Вызывает a2.deallocate( this, 1 )
```

<a id="sym-1745690"></a>

## boost::detail::sp_counted_impl_pda::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 250 · function

```
void * boost::detail::sp_counted_impl_pda::get_deleter(sp_typeinfo_ const & ti)
```

AST · строки 250–253

```
252 Возвращает ti == BOOST_SP_TYPEID_( D )? &reinterpret_cast<char&>( d_ ): 0
```

<a id="sym-1745691"></a>

## boost::detail::sp_counted_impl_pda::get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 255 · function

```
void * boost::detail::sp_counted_impl_pda::get_local_deleter(sp_typeinfo_ const & ti)
```

AST · строки 255–258

```
257 Возвращает ti == BOOST_SP_TYPEID_( D )? boost::detail::get_local_deleter( boost::addressof( d_ ) ): 0
```

<a id="sym-1745692"></a>

## boost::detail::sp_counted_impl_pda::get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_counted_impl.hpp, строка 260 · function

```
void * boost::detail::sp_counted_impl_pda::get_untyped_deleter()
```

AST · строки 260–263

```
262 Возвращает &reinterpret_cast<char&>( d_ )
```

<a id="sym-1745693"></a>

## _InterlockedIncrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 76 · prototype

```
long __cdecl _InterlockedIncrement(long volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745694"></a>

## _InterlockedDecrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 77 · prototype

```
long __cdecl _InterlockedDecrement(long volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745695"></a>

## _InterlockedCompareExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 78 · prototype

```
long __cdecl _InterlockedCompareExchange(long volatile *,long,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745696"></a>

## _InterlockedExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 79 · prototype

```
long __cdecl _InterlockedExchange(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745697"></a>

## _InterlockedExchangeAdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 80 · prototype

```
long __cdecl _InterlockedExchangeAdd(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745698"></a>

## InterlockedIncrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 92 · prototype

```
long __cdecl InterlockedIncrement(long *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745699"></a>

## InterlockedDecrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 93 · prototype

```
long __cdecl InterlockedDecrement(long *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745700"></a>

## InterlockedCompareExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 94 · prototype

```
long __cdecl InterlockedCompareExchange(long *,long,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745701"></a>

## InterlockedExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 95 · prototype

```
long __cdecl InterlockedExchange(long *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745702"></a>

## InterlockedExchangeAdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 96 · prototype

```
long __cdecl InterlockedExchangeAdd(long *,long)
```

[Одноимённые определения макроса](macros.md#macro-709)

<a id="sym-1745703"></a>

## _InterlockedIncrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 110 · prototype

```
long __CLRCALL_PURE_OR_CDECL _InterlockedIncrement(long volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745704"></a>

## _InterlockedDecrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 111 · prototype

```
long __CLRCALL_PURE_OR_CDECL _InterlockedDecrement(long volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745705"></a>

## _InterlockedCompareExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 112 · prototype

```
long __CLRCALL_PURE_OR_CDECL _InterlockedCompareExchange(long volatile *,long,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745706"></a>

## _InterlockedExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 113 · prototype

```
long __CLRCALL_PURE_OR_CDECL _InterlockedExchange(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745707"></a>

## _InterlockedExchangeAdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 114 · prototype

```
long __CLRCALL_PURE_OR_CDECL _InterlockedExchangeAdd(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745708"></a>

## _InterlockedIncrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 118 · prototype

```
long __cdecl _InterlockedIncrement(long volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745709"></a>

## _InterlockedDecrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 119 · prototype

```
long __cdecl _InterlockedDecrement(long volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745710"></a>

## _InterlockedCompareExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 120 · prototype

```
long __cdecl _InterlockedCompareExchange(long volatile *,long,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745711"></a>

## _InterlockedExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 121 · prototype

```
long __cdecl _InterlockedExchange(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745712"></a>

## _InterlockedExchangeAdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 122 · prototype

```
long __cdecl _InterlockedExchangeAdd(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745713"></a>

## boost::detail::InterlockedIncrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 151 · prototype

```
long __stdcall boost::detail::InterlockedIncrement(long volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745714"></a>

## boost::detail::InterlockedDecrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 152 · prototype

```
long __stdcall boost::detail::InterlockedDecrement(long volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745715"></a>

## boost::detail::InterlockedCompareExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 153 · prototype

```
long __stdcall boost::detail::InterlockedCompareExchange(long volatile *,long,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745716"></a>

## boost::detail::InterlockedExchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 154 · prototype

```
long __stdcall boost::detail::InterlockedExchange(long volatile *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745717"></a>

## boost::detail::InterlockedExchangeAdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/sp_interlocked.hpp, строка 155 · prototype

```
long __stdcall boost::detail::InterlockedExchangeAdd(long volatile *,long)
```

[Одноимённые определения макроса](macros.md#macro-709)

<a id="sym-1745718"></a>

## boost::detail::spinlock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_arm.hpp, строка 51 · function

```
bool boost::detail::spinlock::try_lock()
```

AST с фрагментами · строки 51–78

```
53 Объявляет — int r;
55 Ветка препроцессора — #ifdef BOOST_SP_ARM_HAS_LDREX
57   Операция — __asm__ __volatile__( "ldrex %0, [%2]; \n" "cmp %0, %1; \n" "strexne %0, %1, [%2]; \n" BOOST_SP_ARM_BARRIER : "=&r"( r ): // outputs "r"( 1 ), "r"( &v_ ): // inputs "memory", "cc" )
66   Ветка препроцессора — #else
68     Операция — __asm__ __volatile__( "swp %0, %1, [%2];\n" BOOST_SP_ARM_BARRIER : "=&r"( r ): // outputs "r"( 1 ), "r"( &v_ ): // inputs "memory", "cc" )
77 Возвращает r == 0
```

<a id="sym-1745719"></a>

## boost::detail::spinlock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_arm.hpp, строка 80 · function

```
void boost::detail::spinlock::lock()
```

AST · строки 80–86

```
82 Цикл — for( unsigned k = 0; !try_lock(); ++k )
84   Вызывает boost::detail::yield( k )
```

<a id="sym-1745720"></a>

## boost::detail::spinlock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_arm.hpp, строка 88 · function

```
void boost::detail::spinlock::unlock()
```

AST с фрагментами · строки 88–93

```
90 Операция — __asm__ __volatile__( BOOST_SP_ARM_BARRIER ::: "memory" )
91 Записывает в *const_cast< int volatile* >( &v_ ) значение 0
92 Операция — __asm__ __volatile__( BOOST_SP_ARM_BARRIER ::: "memory" )
```

<a id="sym-1745721"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_arm.hpp, строка 103 · prototype

```
boost::detail::spinlock::scoped_lock::scoped_lock(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745722"></a>

## boost::detail::spinlock::scoped_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_arm.hpp, строка 104 · prototype

```
scoped_lock & boost::detail::spinlock::scoped_lock::operator =(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745723"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_arm.hpp, строка 108 · function

```
boost::detail::spinlock::scoped_lock::scoped_lock(spinlock & sp)
```

AST · строки 108–111

```
108 Инициализирует — : sp_( sp )
110 Вызывает sp.lock()
```

<a id="sym-1745724"></a>

## boost::detail::spinlock::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_arm.hpp, строка 113 · function

```
boost::detail::spinlock::scoped_lock::~scoped_lock()
```

Передаёт управление sp_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает sp_.unlock()
```

<a id="sym-1745725"></a>

## boost::detail::spinlock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_atomic.hpp, строка 46 · function

```
bool boost::detail::spinlock::try_lock()
```

AST · строки 46–49

```
48 Возвращает __atomic_test_and_set( &v_, __ATOMIC_ACQUIRE ) == 0
```

<a id="sym-1745726"></a>

## boost::detail::spinlock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_atomic.hpp, строка 51 · function

```
void boost::detail::spinlock::lock()
```

AST · строки 51–57

```
53 Цикл — for( unsigned k = 0; !try_lock(); ++k )
55   Вызывает boost::detail::yield( k )
```

<a id="sym-1745727"></a>

## boost::detail::spinlock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_atomic.hpp, строка 59 · function

```
void boost::detail::spinlock::unlock()
```

Передаёт управление __atomic_clear с аргументами  &v_, __ATOMIC_RELEASE . Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает __atomic_clear( &v_, __ATOMIC_RELEASE )
```

<a id="sym-1745728"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_atomic.hpp, строка 72 · prototype

```
boost::detail::spinlock::scoped_lock::scoped_lock(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745729"></a>

## boost::detail::spinlock::scoped_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_atomic.hpp, строка 73 · prototype

```
scoped_lock & boost::detail::spinlock::scoped_lock::operator =(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745730"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_atomic.hpp, строка 77 · function

```
boost::detail::spinlock::scoped_lock::scoped_lock(spinlock & sp)
```

AST · строки 77–80

```
77 Инициализирует — : sp_( sp )
79 Вызывает sp.lock()
```

<a id="sym-1745731"></a>

## boost::detail::spinlock::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_gcc_atomic.hpp, строка 82 · function

```
boost::detail::spinlock::scoped_lock::~scoped_lock()
```

Передаёт управление sp_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает sp_.unlock()
```

<a id="sym-1745732"></a>

## boost::detail::spinlock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_nt.hpp, строка 41 · function

```
bool boost::detail::spinlock::try_lock()
```

AST · строки 41–52

```
43 Если ( locked_ )
45   Возвращает false
47 Иначе
49   Записывает в locked_ значение true
50   Возвращает true
```

<a id="sym-1745733"></a>

## boost::detail::spinlock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_nt.hpp, строка 54 · function

```
void boost::detail::spinlock::lock()
```

AST · строки 54–58

```
56 Вызывает BOOST_ASSERT( !locked_ )
57 Записывает в locked_ значение true
```

<a id="sym-1745734"></a>

## boost::detail::spinlock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_nt.hpp, строка 60 · function

```
void boost::detail::spinlock::unlock()
```

AST · строки 60–64

```
62 Вызывает BOOST_ASSERT( locked_ )
63 Записывает в locked_ значение false
```

<a id="sym-1745735"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_nt.hpp, строка 74 · prototype

```
boost::detail::spinlock::scoped_lock::scoped_lock(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745736"></a>

## boost::detail::spinlock::scoped_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_nt.hpp, строка 75 · prototype

```
scoped_lock & boost::detail::spinlock::scoped_lock::operator =(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745737"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_nt.hpp, строка 79 · function

```
boost::detail::spinlock::scoped_lock::scoped_lock(spinlock & sp)
```

AST · строки 79–82

```
79 Инициализирует — : sp_( sp )
81 Вызывает sp.lock()
```

<a id="sym-1745738"></a>

## boost::detail::spinlock::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_nt.hpp, строка 84 · function

```
boost::detail::spinlock::scoped_lock::~scoped_lock()
```

Передаёт управление sp_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает sp_.unlock()
```

<a id="sym-1745739"></a>

## boost::detail::spinlock_pool::spinlock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_pool.hpp, строка 42 · function

```
spinlock & boost::detail::spinlock_pool::spinlock_for(void const * pv)
```

Границы Ctags · строки 42–50

```
44 Ветка препроцессора — #if defined(__VMS) && __INITIAL_POINTER_SIZE == 64
45   Объявляет — std::size_t i = reinterpret_cast< unsigned long long >( pv ) % 41;
46   Ветка препроцессора — #else
47     Объявляет — std::size_t i = reinterpret_cast< std::size_t >( pv ) % 41;
49 Возвращает pool_[ i ]
```

<a id="sym-1745740"></a>

## boost::detail::spinlock_pool::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_pool.hpp, строка 58 · prototype

```
boost::detail::spinlock_pool::scoped_lock::scoped_lock(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745741"></a>

## boost::detail::spinlock_pool::scoped_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_pool.hpp, строка 59 · prototype

```
scoped_lock & boost::detail::spinlock_pool::scoped_lock::operator =(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745742"></a>

## boost::detail::spinlock_pool::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_pool.hpp, строка 63 · function

```
boost::detail::spinlock_pool::scoped_lock::scoped_lock(void const * pv)
```

AST · строки 63–66

```
63 Инициализирует — : sp_( spinlock_for( pv ) )
65 Вызывает sp_.lock()
```

<a id="sym-1745743"></a>

## boost::detail::spinlock_pool::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_pool.hpp, строка 68 · function

```
boost::detail::spinlock_pool::scoped_lock::~scoped_lock()
```

Передаёт управление sp_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает sp_.unlock()
```

<a id="sym-1745744"></a>

## boost::detail::spinlock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_pt.hpp, строка 41 · function

```
bool boost::detail::spinlock::try_lock()
```

AST · строки 41–44

```
43 Возвращает pthread_mutex_trylock( &v_ ) == 0
```

<a id="sym-1745745"></a>

## boost::detail::spinlock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_pt.hpp, строка 46 · function

```
void boost::detail::spinlock::lock()
```

Передаёт управление pthread_mutex_lock с аргументами  &v_ . Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает pthread_mutex_lock( &v_ )
```

<a id="sym-1745746"></a>

## boost::detail::spinlock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_pt.hpp, строка 51 · function

```
void boost::detail::spinlock::unlock()
```

Передаёт управление pthread_mutex_unlock с аргументами  &v_ . Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает pthread_mutex_unlock( &v_ )
```

<a id="sym-1745747"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_pt.hpp, строка 64 · prototype

```
boost::detail::spinlock::scoped_lock::scoped_lock(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745748"></a>

## boost::detail::spinlock::scoped_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_pt.hpp, строка 65 · prototype

```
scoped_lock & boost::detail::spinlock::scoped_lock::operator =(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745749"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_pt.hpp, строка 69 · function

```
boost::detail::spinlock::scoped_lock::scoped_lock(spinlock & sp)
```

AST · строки 69–72

```
69 Инициализирует — : sp_( sp )
71 Вызывает sp.lock()
```

<a id="sym-1745750"></a>

## boost::detail::spinlock::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_pt.hpp, строка 74 · function

```
boost::detail::spinlock::scoped_lock::~scoped_lock()
```

Передаёт управление sp_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает sp_.unlock()
```

<a id="sym-1745751"></a>

## boost::detail::spinlock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_std_atomic.hpp, строка 42 · function

```
bool boost::detail::spinlock::try_lock()
```

AST · строки 42–45

```
44 Возвращает !v_.test_and_set( std::memory_order_acquire )
```

<a id="sym-1745752"></a>

## boost::detail::spinlock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_std_atomic.hpp, строка 47 · function

```
void boost::detail::spinlock::lock()
```

AST · строки 47–53

```
49 Цикл — for( unsigned k = 0; !try_lock(); ++k )
51   Вызывает boost::detail::yield( k )
```

<a id="sym-1745753"></a>

## boost::detail::spinlock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_std_atomic.hpp, строка 55 · function

```
void boost::detail::spinlock::unlock()
```

AST · строки 55–58

```
57 Вызывает v_ .clear( std::memory_order_release )
```

<a id="sym-1745754"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_std_atomic.hpp, строка 68 · prototype

```
boost::detail::spinlock::scoped_lock::scoped_lock(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745755"></a>

## boost::detail::spinlock::scoped_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_std_atomic.hpp, строка 69 · prototype

```
scoped_lock & boost::detail::spinlock::scoped_lock::operator =(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745756"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_std_atomic.hpp, строка 73 · function

```
boost::detail::spinlock::scoped_lock::scoped_lock(spinlock & sp)
```

AST · строки 73–76

```
73 Инициализирует — : sp_( sp )
75 Вызывает sp.lock()
```

<a id="sym-1745757"></a>

## boost::detail::spinlock::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_std_atomic.hpp, строка 78 · function

```
boost::detail::spinlock::scoped_lock::~scoped_lock()
```

Передаёт управление sp_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает sp_.unlock()
```

<a id="sym-1745758"></a>

## boost::detail::spinlock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_sync.hpp, строка 45 · function

```
bool boost::detail::spinlock::try_lock()
```

AST · строки 45–49

```
47 Объявляет — int r = __sync_lock_test_and_set( &v_, 1 );
48 Возвращает r == 0
```

<a id="sym-1745759"></a>

## boost::detail::spinlock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_sync.hpp, строка 51 · function

```
void boost::detail::spinlock::lock()
```

AST · строки 51–57

```
53 Цикл — for( unsigned k = 0; !try_lock(); ++k )
55   Вызывает boost::detail::yield( k )
```

<a id="sym-1745760"></a>

## boost::detail::spinlock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_sync.hpp, строка 59 · function

```
void boost::detail::spinlock::unlock()
```

Передаёт управление __sync_lock_release с аргументами  &v_ . Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает __sync_lock_release( &v_ )
```

<a id="sym-1745761"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_sync.hpp, строка 72 · prototype

```
boost::detail::spinlock::scoped_lock::scoped_lock(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745762"></a>

## boost::detail::spinlock::scoped_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_sync.hpp, строка 73 · prototype

```
scoped_lock & boost::detail::spinlock::scoped_lock::operator =(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745763"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_sync.hpp, строка 77 · function

```
boost::detail::spinlock::scoped_lock::scoped_lock(spinlock & sp)
```

AST · строки 77–80

```
77 Инициализирует — : sp_( sp )
79 Вызывает sp.lock()
```

<a id="sym-1745764"></a>

## boost::detail::spinlock::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_sync.hpp, строка 82 · function

```
boost::detail::spinlock::scoped_lock::~scoped_lock()
```

Передаёт управление sp_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает sp_.unlock()
```

<a id="sym-1745765"></a>

## boost::detail::spinlock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_w32.hpp, строка 67 · function

```
bool boost::detail::spinlock::try_lock()
```

AST с фрагментами · строки 67–74

```
69 Объявляет — long r = BOOST_SP_INTERLOCKED_EXCHANGE( &v_, 1 );
71 Объявляет — BOOST_COMPILER_FENCE return r == 0;
```

<a id="sym-1745766"></a>

## boost::detail::spinlock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_w32.hpp, строка 76 · function

```
void boost::detail::spinlock::lock()
```

AST · строки 76–82

```
78 Цикл — for( unsigned k = 0; !try_lock(); ++k )
80   Вызывает boost::detail::yield( k )
```

<a id="sym-1745767"></a>

## boost::detail::spinlock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_w32.hpp, строка 84 · function

```
void boost::detail::spinlock::unlock()
```

AST · строки 84–88

```
86 Операция — BOOST_COMPILER_FENCE *const_cast< long volatile* >( &v_ ) = 0
```

<a id="sym-1745768"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_w32.hpp, строка 98 · prototype

```
boost::detail::spinlock::scoped_lock::scoped_lock(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745769"></a>

## boost::detail::spinlock::scoped_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_w32.hpp, строка 99 · prototype

```
scoped_lock & boost::detail::spinlock::scoped_lock::operator =(scoped_lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745770"></a>

## boost::detail::spinlock::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_w32.hpp, строка 103 · function

```
boost::detail::spinlock::scoped_lock::scoped_lock(spinlock & sp)
```

AST · строки 103–106

```
103 Инициализирует — : sp_( sp )
105 Вызывает sp.lock()
```

<a id="sym-1745771"></a>

## boost::detail::spinlock::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/spinlock_w32.hpp, строка 108 · function

```
boost::detail::spinlock::scoped_lock::~scoped_lock()
```

Передаёт управление sp_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает sp_.unlock()
```

<a id="sym-1745772"></a>

## boost::detail::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/detail/yield_k.hpp, строка 30 · function

```
void boost::detail::yield(unsigned k)
```

AST · строки 30–43

```
35 Если ( k & 1 )
37   Вызывает boost::core::sp_thread_sleep()
39 Иначе
41   Вызывает boost::core::sp_thread_pause()
```

<a id="sym-1745773"></a>

## boost::shared_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from.hpp, строка 28 · function

```
shared_ptr<T> boost::shared_from(T * p)
```

AST · строки 28–31

```
30 Возвращает shared_ptr<T>( p->enable_shared_from_this<enable_shared_from>::shared_from_this(), p )
```

<a id="sym-1745774"></a>

## boost::weak_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from.hpp, строка 33 · function

```
weak_ptr<T> boost::weak_from(T * p)
```

AST · строки 33–36

```
35 Возвращает weak_ptr<T>( p->enable_shared_from_this<enable_shared_from>::weak_from_this(), p )
```

<a id="sym-1745775"></a>

## boost::shared_from_raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 23 · prototype

```
boost::shared_ptr<T> boost::shared_from_raw(T *)
```

[Разбор связанной реализации](symbols-1746.md#sym-1745789)

<a id="sym-1745776"></a>

## boost::weak_from_raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 24 · prototype

```
boost::weak_ptr<T> boost::weak_from_raw(T *)
```

[Разбор связанной реализации](symbols-1746.md#sym-1745790)

<a id="sym-1745777"></a>

## boost::detail::sp_enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 28 · prototype

```
void boost::detail::sp_enable_shared_from_this(boost::shared_ptr<X> * ppx,Y const * py,boost::enable_shared_from_raw const * pe)
```

[Разбор связанной реализации](symbols-1746.md#sym-1745791)

<a id="sym-1745778"></a>

## boost::enable_shared_from_raw::enable_shared_from_raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 36 · function

```
boost::enable_shared_from_raw::enable_shared_from_raw()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1745779"></a>

## boost::enable_shared_from_raw::enable_shared_from_raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 40 · function

```
boost::enable_shared_from_raw::enable_shared_from_raw(enable_shared_from_raw const &)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1745780"></a>

## boost::enable_shared_from_raw::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 44 · function

```
enable_shared_from_raw & boost::enable_shared_from_raw::operator =(enable_shared_from_raw const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 44–47

```
46 Возвращает *this
```

<a id="sym-1745781"></a>

## boost::enable_shared_from_raw::~enable_shared_from_raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 49 · function

```
boost::enable_shared_from_raw::~enable_shared_from_raw()
```

AST · строки 49–52

```
51 Вызывает BOOST_ASSERT( shared_this_.use_count() <= 1 )
```

<a id="sym-1745782"></a>

## boost::enable_shared_from_raw::init_if_expired

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 56 · function

```
void boost::enable_shared_from_raw::init_if_expired() const
```

AST · строки 56–63

```
58 Если ( weak_this_.expired() )
60   Вызывает shared_this_.reset( static_cast<void*>(0), detail::esft2_deleter_wrapper() )
61   Записывает в weak_this_ значение shared_this_
```

<a id="sym-1745783"></a>

## boost::enable_shared_from_raw::init_if_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 65 · function

```
void boost::enable_shared_from_raw::init_if_empty() const
```

AST · строки 65–72

```
67 Если ( weak_this_._empty() )
69   Вызывает shared_this_.reset( static_cast<void*>(0), detail::esft2_deleter_wrapper() )
70   Записывает в weak_this_ значение shared_this_
```

<a id="sym-1745784"></a>

## boost::enable_shared_from_raw::shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 81 · function

```
shared_ptr<void const volatile> boost::enable_shared_from_raw::shared_from_this() const
```

AST · строки 81–85

```
83 Вызывает init_if_expired()
84 Возвращает shared_ptr<void const volatile>( weak_this_ )
```

<a id="sym-1745785"></a>

## boost::enable_shared_from_raw::shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 87 · function

```
shared_ptr<void const volatile> boost::enable_shared_from_raw::shared_from_this() const
```

AST · строки 87–90

```
89 Возвращает const_cast< enable_shared_from_raw const * >( this )->shared_from_this()
```

<a id="sym-1745786"></a>

## boost::enable_shared_from_raw::weak_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 92 · function

```
weak_ptr<void const volatile> boost::enable_shared_from_raw::weak_from_this() const
```

AST · строки 92–96

```
94 Вызывает init_if_empty()
95 Возвращает weak_this_
```

<a id="sym-1745787"></a>

## boost::enable_shared_from_raw::weak_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 98 · function

```
weak_ptr<void const volatile> boost::enable_shared_from_raw::weak_from_this() const
```

AST · строки 98–101

```
100 Возвращает const_cast< enable_shared_from_raw const * >( this )->weak_from_this()
```

<a id="sym-1745788"></a>

## boost::enable_shared_from_raw::_internal_accept_owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 104 · function

```
void boost::enable_shared_from_raw::_internal_accept_owner(shared_ptr<X> * ppx,Y *) const
```

AST · строки 104–124

```
106 Вызывает BOOST_ASSERT( ppx != 0 )
108 Если ( weak_this_.expired() )
110   Записывает в weak_this_ значение *ppx
112 Иначе
112   Если ( shared_this_.use_count() != 0 )
114     Вызывает BOOST_ASSERT( ppx->unique() )
116     Объявляет — detail::esft2_deleter_wrapper * pd = boost::get_deleter<detail::esft2_deleter_wrapper>( shared_this_ );
117     Вызывает BOOST_ASSERT( pd != 0 )
119     Вызывает pd->set_deleter( *ppx )
121     Вызывает ppx->reset( shared_this_, ppx->get() )
122     Вызывает shared_this_.reset()
```

<a id="sym-1745789"></a>

## boost::shared_from_raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 134 · function

```
boost::shared_ptr<T> boost::shared_from_raw(T * p)
```

AST · строки 134–138

```
136 Вызывает BOOST_ASSERT(p != 0)
137 Возвращает boost::shared_ptr<T>(p->enable_shared_from_raw::shared_from_this(), p)
```

<a id="sym-1745790"></a>

## boost::weak_from_raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 141 · function

```
boost::weak_ptr<T> boost::weak_from_raw(T * p)
```

AST · строки 141–146

```
143 Вызывает BOOST_ASSERT(p != 0)
144 Объявляет — boost::weak_ptr<T> result(p->enable_shared_from_raw::weak_from_this(), p);
145 Возвращает result
```

<a id="sym-1745791"></a>

## boost::detail::sp_enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_raw.hpp, строка 150 · function

```
void boost::detail::sp_enable_shared_from_this(boost::shared_ptr<X> * ppx,Y const * py,boost::enable_shared_from_raw const * pe)
```

AST · строки 150–156

```
152 Если ( pe != 0 )
154   Вызывает pe->_internal_accept_owner( ppx, const_cast< Y* >( py ) )
```

<a id="sym-1745792"></a>

## boost::enable_shared_from_this::enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_this.hpp, строка 27 · function

```
boost::enable_shared_from_this::enable_shared_from_this()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1745793"></a>

## boost::enable_shared_from_this::enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_this.hpp, строка 31 · function

```
boost::enable_shared_from_this::enable_shared_from_this(enable_shared_from_this const &)
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1745794"></a>

## boost::enable_shared_from_this::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_this.hpp, строка 35 · function

```
enable_shared_from_this & boost::enable_shared_from_this::operator =(enable_shared_from_this const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 35–38

```
37 Возвращает *this
```

<a id="sym-1745795"></a>

## boost::enable_shared_from_this::~enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_this.hpp, строка 40 · function

```
boost::enable_shared_from_this::~enable_shared_from_this()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1745796"></a>

## boost::enable_shared_from_this::shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_this.hpp, строка 46 · function

```
shared_ptr<T> boost::enable_shared_from_this::shared_from_this()
```

AST · строки 46–51

```
48 Объявляет — shared_ptr<T> p( weak_this_ );
49 Вызывает BOOST_ASSERT( p.get() == this )
50 Возвращает p
```

<a id="sym-1745797"></a>

## boost::enable_shared_from_this::shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_this.hpp, строка 53 · function

```
shared_ptr<T const> boost::enable_shared_from_this::shared_from_this() const
```

AST · строки 53–58

```
55 Объявляет — shared_ptr<T const> p( weak_this_ );
56 Вызывает BOOST_ASSERT( p.get() == this )
57 Возвращает p
```

<a id="sym-1745798"></a>

## boost::enable_shared_from_this::weak_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_this.hpp, строка 60 · function

```
weak_ptr<T> boost::enable_shared_from_this::weak_from_this()
```

AST · строки 60–63

```
62 Возвращает weak_this_
```

<a id="sym-1745799"></a>

## boost::enable_shared_from_this::weak_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_this.hpp, строка 65 · function

```
weak_ptr<T const> boost::enable_shared_from_this::weak_from_this() const
```

AST · строки 65–68

```
67 Возвращает weak_this_
```

<a id="sym-1745800"></a>

## boost::enable_shared_from_this::_internal_accept_owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/enable_shared_from_this.hpp, строка 73 · function

```
void boost::enable_shared_from_this::_internal_accept_owner(shared_ptr<X> const * ppx,Y * py) const
```

AST · строки 73–79

```
75 Если ( weak_this_.expired() )
77   Записывает в weak_this_ значение shared_ptr<T>( *ppx, py )
```

<a id="sym-1745801"></a>

## boost::intrusive_ptr::intrusive_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 52 · function

```
boost::intrusive_ptr::intrusive_ptr()
```

AST · строки 52–54

```
52 Инициализирует — : px( 0 )
53 Пустое тело функции.
```

<a id="sym-1745802"></a>

## boost::intrusive_ptr::intrusive_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 56 · function

```
boost::intrusive_ptr::intrusive_ptr(T * p,bool add_ref=true)
```

AST · строки 56–59

```
56 Инициализирует — : px( p )
58 Если ( px != 0 && add_ref )
58   Вызывает intrusive_ptr_add_ref( px )
```

<a id="sym-1745803"></a>

## boost::intrusive_ptr::intrusive_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 62 · function

```
boost::intrusive_ptr::intrusive_ptr(intrusive_ptr<U> const & rhs,typename boost::detail::sp_enable_if_convertible<U,T>::type=boost::detail::sp_empty ())
```

AST · строки 62–66

```
63 Инициализирует — : px( rhs.get() )
65 Если ( px != 0 )
65   Вызывает intrusive_ptr_add_ref( px )
```

<a id="sym-1745804"></a>

## boost::intrusive_ptr::intrusive_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 68 · function

```
boost::intrusive_ptr::intrusive_ptr(intrusive_ptr const & rhs)
```

AST · строки 68–71

```
68 Инициализирует — : px( rhs.px )
70 Если ( px != 0 )
70   Вызывает intrusive_ptr_add_ref( px )
```

<a id="sym-1745805"></a>

## boost::intrusive_ptr::~intrusive_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 73 · function

```
boost::intrusive_ptr::~intrusive_ptr()
```

AST · строки 73–76

```
75 Если ( px != 0 )
75   Вызывает intrusive_ptr_release( px )
```

<a id="sym-1745806"></a>

## boost::intrusive_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 78 · function

```
intrusive_ptr & boost::intrusive_ptr::operator =(intrusive_ptr<U> const & rhs)
```

Границы Ctags · строки 78–82

```
80 Вызывает this_type(rhs).swap(*this)
81 Возвращает *this
```

<a id="sym-1745807"></a>

## boost::intrusive_ptr::intrusive_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 86 · function

```
boost::intrusive_ptr::intrusive_ptr(intrusive_ptr && rhs)
```

AST · строки 86–89

```
86 Инициализирует — : px( rhs.px )
88 Записывает в rhs.px значение 0
```

<a id="sym-1745808"></a>

## boost::intrusive_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 91 · function

```
intrusive_ptr & boost::intrusive_ptr::operator =(intrusive_ptr && rhs)
```

Границы Ctags · строки 91–95

```
93 Вызывает this_type( static_cast< intrusive_ptr && >( rhs ) ).swap(*this)
94 Возвращает *this
```

<a id="sym-1745809"></a>

## boost::intrusive_ptr::intrusive_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 100 · function

```
boost::intrusive_ptr::intrusive_ptr(intrusive_ptr<U> && rhs,typename boost::detail::sp_enable_if_convertible<U,T>::type=boost::detail::sp_empty ())
```

AST · строки 100–104

```
101 Инициализирует — : px( rhs.px )
103 Записывает в rhs.px значение 0
```

<a id="sym-1745810"></a>

## boost::intrusive_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 107 · function

```
intrusive_ptr & boost::intrusive_ptr::operator =(intrusive_ptr<U> && rhs)
```

Границы Ctags · строки 107–111

```
109 Вызывает this_type( static_cast< intrusive_ptr<U> && >( rhs ) ).swap(*this)
110 Возвращает *this
```

<a id="sym-1745811"></a>

## boost::intrusive_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 113 · function

```
intrusive_ptr & boost::intrusive_ptr::operator =(intrusive_ptr const & rhs)
```

Границы Ctags · строки 113–117

```
115 Вызывает this_type(rhs).swap(*this)
116 Возвращает *this
```

<a id="sym-1745812"></a>

## boost::intrusive_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 119 · function

```
intrusive_ptr & boost::intrusive_ptr::operator =(T * rhs)
```

Границы Ctags · строки 119–123

```
121 Вызывает this_type(rhs).swap(*this)
122 Возвращает *this
```

<a id="sym-1745813"></a>

## boost::intrusive_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 125 · function

```
void boost::intrusive_ptr::reset()
```

AST · строки 125–128

```
127 Вызывает this_type().swap( *this )
```

<a id="sym-1745814"></a>

## boost::intrusive_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 130 · function

```
void boost::intrusive_ptr::reset(T * rhs)
```

AST · строки 130–133

```
132 Вызывает this_type( rhs ).swap( *this )
```

<a id="sym-1745815"></a>

## boost::intrusive_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 135 · function

```
void boost::intrusive_ptr::reset(T * rhs,bool add_ref)
```

AST · строки 135–138

```
137 Вызывает this_type( rhs, add_ref ).swap( *this )
```

<a id="sym-1745816"></a>

## boost::intrusive_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 140 · function

```
T * boost::intrusive_ptr::get() const
```

AST · строки 140–143

```
142 Возвращает px
```

<a id="sym-1745817"></a>

## boost::intrusive_ptr::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 145 · function

```
T * boost::intrusive_ptr::detach()
```

AST · строки 145–150

```
147 Объявляет — T * ret = px;
148 Записывает в px значение 0
149 Возвращает ret
```

<a id="sym-1745818"></a>

## boost::intrusive_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 152 · function

```
T & boost::intrusive_ptr::operator *() const
```

Границы Ctags · строки 152–156

```
154 Вызывает BOOST_ASSERT( px != 0 )
155 Возвращает *px
```

<a id="sym-1745819"></a>

## boost::intrusive_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 158 · function

```
T * boost::intrusive_ptr::operator ->() const
```

Границы Ctags · строки 158–162

```
160 Вызывает BOOST_ASSERT( px != 0 )
161 Возвращает px
```

<a id="sym-1745820"></a>

## boost::intrusive_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 164 · function

```
boost::intrusive_ptr::operator bool() const
```

Результат определяет оператор != для левого операнда px и правого операнда 0.

Границы Ctags · строки 164–167

```
166 Возвращает px != 0
```

<a id="sym-1745821"></a>

## boost::intrusive_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 169 · function

```
void boost::intrusive_ptr::swap(intrusive_ptr & rhs)
```

AST · строки 169–174

```
171 Объявляет — T * tmp = px;
172 Записывает в px значение rhs.px
173 Записывает в rhs.px значение tmp
```

<a id="sym-1745822"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 181 · function

```
bool boost::operator ==(intrusive_ptr<T> const & a,intrusive_ptr<U> const & b)
```

AST · строки 181–184

```
183 Возвращает a.get() == b.get()
```

<a id="sym-1745823"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 186 · function

```
bool boost::operator !=(intrusive_ptr<T> const & a,intrusive_ptr<U> const & b)
```

AST · строки 186–189

```
188 Возвращает a.get() != b.get()
```

<a id="sym-1745824"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 191 · function

```
bool boost::operator ==(intrusive_ptr<T> const & a,U * b)
```

AST · строки 191–194

```
193 Возвращает a.get() == b
```

<a id="sym-1745825"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 196 · function

```
bool boost::operator !=(intrusive_ptr<T> const & a,U * b)
```

AST · строки 196–199

```
198 Возвращает a.get() != b
```

<a id="sym-1745826"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 201 · function

```
bool boost::operator ==(T * a,intrusive_ptr<U> const & b)
```

AST · строки 201–204

```
203 Возвращает a == b.get()
```

<a id="sym-1745827"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 206 · function

```
bool boost::operator !=(T * a,intrusive_ptr<U> const & b)
```

AST · строки 206–209

```
208 Возвращает a != b.get()
```

<a id="sym-1745828"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 211 · function

```
bool boost::operator ==(intrusive_ptr<T> const & p,std::nullptr_t)
```

AST · строки 211–214

```
213 Возвращает p.get() == 0
```

<a id="sym-1745829"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 216 · function

```
bool boost::operator ==(std::nullptr_t,intrusive_ptr<T> const & p)
```

AST · строки 216–219

```
218 Возвращает p.get() == 0
```

<a id="sym-1745830"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 221 · function

```
bool boost::operator !=(intrusive_ptr<T> const & p,std::nullptr_t)
```

AST · строки 221–224

```
223 Возвращает p.get() != 0
```

<a id="sym-1745831"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 226 · function

```
bool boost::operator !=(std::nullptr_t,intrusive_ptr<T> const & p)
```

AST · строки 226–229

```
228 Возвращает p.get() != 0
```

<a id="sym-1745832"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 231 · function

```
bool boost::operator <(intrusive_ptr<T> const & a,intrusive_ptr<T> const & b)
```

AST · строки 231–234

```
233 Возвращает std::less<T *>()(a.get(), b.get())
```

<a id="sym-1745833"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 236 · function

```
void boost::swap(intrusive_ptr<T> & lhs,intrusive_ptr<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает lhs.swap(rhs)
```

<a id="sym-1745834"></a>

## boost::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 243 · function

```
T * boost::get_pointer(intrusive_ptr<T> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает p.get()
```

<a id="sym-1745835"></a>

## boost::static_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 250 · function

```
intrusive_ptr<T> boost::static_pointer_cast(intrusive_ptr<U> const & p)
```

AST · строки 250–253

```
252 Возвращает static_cast<T *>(p.get())
```

<a id="sym-1745836"></a>

## boost::const_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 255 · function

```
intrusive_ptr<T> boost::const_pointer_cast(intrusive_ptr<U> const & p)
```

AST · строки 255–258

```
257 Возвращает const_cast<T *>(p.get())
```

<a id="sym-1745837"></a>

## boost::dynamic_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 260 · function

```
intrusive_ptr<T> boost::dynamic_pointer_cast(intrusive_ptr<U> const & p)
```

AST · строки 260–263

```
262 Возвращает dynamic_cast<T *>(p.get())
```

<a id="sym-1745838"></a>

## boost::static_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 265 · function

```
intrusive_ptr<T> boost::static_pointer_cast(intrusive_ptr<U> && p)
```

AST · строки 265–268

```
267 Возвращает intrusive_ptr<T>( static_cast<T*>( p.detach() ), false )
```

<a id="sym-1745839"></a>

## boost::const_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 270 · function

```
intrusive_ptr<T> boost::const_pointer_cast(intrusive_ptr<U> && p)
```

AST · строки 270–273

```
272 Возвращает intrusive_ptr<T>( const_cast<T*>( p.detach() ), false )
```

<a id="sym-1745840"></a>

## boost::dynamic_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 275 · function

```
intrusive_ptr<T> boost::dynamic_pointer_cast(intrusive_ptr<U> && p)
```

AST · строки 275–284

```
277 Объявляет — T * p2 = dynamic_cast<T*>( p.get() );
279 Объявляет — intrusive_ptr<T> r( p2, false );
281 Если ( p2 )
281   Вызывает p.detach()
283 Возвращает r
```

<a id="sym-1745841"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 288 · function

```
std::basic_ostream<E,T> & boost::operator <<(std::basic_ostream<E,T> & os,intrusive_ptr<Y> const & p)
```

Границы Ctags · строки 288–292

```
290 Операция — os << p.get()
291 Возвращает os
```

<a id="sym-1745842"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 298 · function

```
std::size_t boost::hash_value(boost::intrusive_ptr<T> const & p)
```

AST · строки 298–301

```
300 Возвращает boost::hash< T* >()( p.get() )
```

<a id="sym-1745843"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ptr.hpp, строка 312 · function

```
std::size_t std::hash::operator ()(::boost::intrusive_ptr<T> const & p) const
```

AST · строки 312–315

```
314 Возвращает std::hash< T* >()( p.get() )
```

<a id="sym-1745844"></a>

## boost::sp_adl_block::thread_unsafe_counter::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 48 · function

```
unsigned int boost::sp_adl_block::thread_unsafe_counter::load(unsigned int const & counter)
```

AST · строки 48–51

```
50 Возвращает counter
```

<a id="sym-1745845"></a>

## boost::sp_adl_block::thread_unsafe_counter::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 53 · function

```
void boost::sp_adl_block::thread_unsafe_counter::increment(unsigned int & counter)
```

AST · строки 53–56

```
55 Операция — ++counter
```

<a id="sym-1745846"></a>

## boost::sp_adl_block::thread_unsafe_counter::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 58 · function

```
unsigned int boost::sp_adl_block::thread_unsafe_counter::decrement(unsigned int & counter)
```

AST · строки 58–61

```
60 Возвращает --counter
```

<a id="sym-1745847"></a>

## boost::sp_adl_block::thread_safe_counter::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 74 · function

```
unsigned int boost::sp_adl_block::thread_safe_counter::load(boost::detail::atomic_count const & counter)
```

AST · строки 74–77

```
76 Возвращает static_cast< unsigned int >(static_cast< long >(counter))
```

<a id="sym-1745848"></a>

## boost::sp_adl_block::thread_safe_counter::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 79 · function

```
void boost::sp_adl_block::thread_safe_counter::increment(boost::detail::atomic_count & counter)
```

AST · строки 79–82

```
81 Операция — ++counter
```

<a id="sym-1745849"></a>

## boost::sp_adl_block::thread_safe_counter::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 84 · function

```
unsigned int boost::sp_adl_block::thread_safe_counter::decrement(boost::detail::atomic_count & counter)
```

AST · строки 84–87

```
86 Возвращает static_cast< unsigned int >(--counter)
```

<a id="sym-1745850"></a>

## boost::sp_adl_block::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 94 · prototype

```
void boost::sp_adl_block::intrusive_ptr_add_ref(const intrusive_ref_counter<DerivedT,CounterPolicyT> * p)
```

[Разбор связанной реализации](symbols-1746.md#sym-1745856)

<a id="sym-1745851"></a>

## boost::sp_adl_block::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 96 · prototype

```
void boost::sp_adl_block::intrusive_ptr_release(const intrusive_ref_counter<DerivedT,CounterPolicyT> * p)
```

[Разбор связанной реализации](symbols-1746.md#sym-1745857)

<a id="sym-1745852"></a>

## boost::sp_adl_block::intrusive_ref_counter::intrusive_ref_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 124 · function

```
boost::sp_adl_block::intrusive_ref_counter::intrusive_ref_counter()
```

AST · строки 124–126

```
124 Инициализирует — : m_ref_counter(0)
125 Пустое тело функции.
```

<a id="sym-1745853"></a>

## boost::sp_adl_block::intrusive_ref_counter::intrusive_ref_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 133 · function

```
boost::sp_adl_block::intrusive_ref_counter::intrusive_ref_counter(intrusive_ref_counter const &)
```

AST · строки 133–135

```
133 Инициализирует — : m_ref_counter(0)
134 Пустое тело функции.
```

<a id="sym-1745854"></a>

## boost::sp_adl_block::intrusive_ref_counter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 142 · function

```
intrusive_ref_counter & boost::sp_adl_block::intrusive_ref_counter::operator =(intrusive_ref_counter const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 142–142

```
142 Возвращает *this
```

<a id="sym-1745855"></a>

## boost::sp_adl_block::intrusive_ref_counter::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 147 · function

```
unsigned int boost::sp_adl_block::intrusive_ref_counter::use_count() const
```

Возвращает результат CounterPolicyT::load с аргументами m_ref_counter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает CounterPolicyT::load(m_ref_counter)
```

<a id="sym-1745856"></a>

## boost::sp_adl_block::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 163 · function

```
void boost::sp_adl_block::intrusive_ptr_add_ref(const intrusive_ref_counter<DerivedT,CounterPolicyT> * p)
```

Передаёт управление CounterPolicyT::increment с аргументами p->m_ref_counter. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает CounterPolicyT::increment(p->m_ref_counter)
```

<a id="sym-1745857"></a>

## boost::sp_adl_block::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/intrusive_ref_counter.hpp, строка 169 · function

```
void boost::sp_adl_block::intrusive_ptr_release(const intrusive_ref_counter<DerivedT,CounterPolicyT> * p)
```

AST · строки 169–173

```
171 Если (CounterPolicyT::decrement(p->m_ref_counter) == 0)
172   Операция — delete static_cast< const DerivedT* >(p)
```

<a id="sym-1745858"></a>

## boost::detail::lsp_pointer_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 26 · function

```
void boost::detail::lsp_pointer_construct(boost::local_shared_ptr<E> *,Y * p,boost::detail::local_counted_base * & pn)
```

AST · строки 26–39

```
28 Вызывает boost::detail::sp_assert_convertible< Y, E >()
30 Операция — typedef boost::detail::local_sp_deleter< boost::checked_deleter<Y> > D;
32 Объявляет — boost::shared_ptr<E> p2( p, D() );
34 Объявляет — D * pd = static_cast< D * >( p2._internal_get_untyped_deleter() );
36 Записывает в pd->pn_ значение p2._internal_count()
38 Записывает в pn значение pd
```

<a id="sym-1745859"></a>

## boost::detail::lsp_pointer_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 41 · function

```
void boost::detail::lsp_pointer_construct(boost::local_shared_ptr<E[]> *,Y * p,boost::detail::local_counted_base * & pn)
```

AST · строки 41–54

```
43 Вызывает boost::detail::sp_assert_convertible< Y[], E[] >()
45 Операция — typedef boost::detail::local_sp_deleter< boost::checked_array_deleter<E> > D;
47 Объявляет — boost::shared_ptr<E[]> p2( p, D() );
49 Объявляет — D * pd = static_cast< D * >( p2._internal_get_untyped_deleter() );
51 Записывает в pd->pn_ значение p2._internal_count()
53 Записывает в pn значение pd
```

<a id="sym-1745860"></a>

## boost::detail::lsp_pointer_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 56 · function

```
void boost::detail::lsp_pointer_construct(boost::local_shared_ptr<E[N]> *,Y * p,boost::detail::local_counted_base * & pn)
```

AST · строки 56–69

```
58 Вызывает boost::detail::sp_assert_convertible< Y[N], E[N] >()
60 Операция — typedef boost::detail::local_sp_deleter< boost::checked_array_deleter<E> > D;
62 Объявляет — boost::shared_ptr<E[N]> p2( p, D() );
64 Объявляет — D * pd = static_cast< D * >( p2._internal_get_untyped_deleter() );
66 Записывает в pd->pn_ значение p2._internal_count()
68 Записывает в pn значение pd
```

<a id="sym-1745861"></a>

## boost::detail::lsp_deleter_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 71 · function

```
void boost::detail::lsp_deleter_construct(boost::local_shared_ptr<E> *,P p,D const & d,boost::detail::local_counted_base * & pn)
```

AST · строки 71–82

```
73 Операция — typedef boost::detail::local_sp_deleter<D> D2;
75 Объявляет — boost::shared_ptr<E> p2( p, D2( d ) );
77 Объявляет — D2 * pd = static_cast< D2 * >( p2._internal_get_untyped_deleter() );
79 Записывает в pd->pn_ значение p2._internal_count()
81 Записывает в pn значение pd
```

<a id="sym-1745862"></a>

## boost::detail::lsp_allocator_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 84 · function

```
void boost::detail::lsp_allocator_construct(boost::local_shared_ptr<E> *,P p,D const & d,A const & a,boost::detail::local_counted_base * & pn)
```

AST · строки 84–95

```
86 Операция — typedef boost::detail::local_sp_deleter<D> D2;
88 Объявляет — boost::shared_ptr<E> p2( p, D2( d ), a );
90 Объявляет — D2 * pd = static_cast< D2 * >( p2._internal_get_untyped_deleter() );
92 Записывает в pd->pn_ значение p2._internal_count()
94 Записывает в pn значение pd
```

<a id="sym-1745863"></a>

## boost::local_shared_ptr::~local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 131 · function

```
boost::local_shared_ptr::~local_shared_ptr()
```

AST · строки 131–137

```
133 Если ( pn )
135   Вызывает pn->release()
```

<a id="sym-1745864"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 141 · function

```
boost::local_shared_ptr::local_shared_ptr()
```

AST · строки 141–143

```
141 Инициализирует — : px( 0 ), pn( 0 )
142 Пустое тело функции.
```

<a id="sym-1745865"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 145 · function

```
boost::local_shared_ptr::local_shared_ptr(std::nullptr_t)
```

AST · строки 145–147

```
145 Инициализирует — : px( 0 ), pn( 0 )
146 Пустое тело функции.
```

<a id="sym-1745866"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 150 · function

```
boost::local_shared_ptr::local_shared_ptr(boost::detail::lsp_internal_constructor_tag,element_type * px_,boost::detail::local_counted_base * pn_)
```

AST · строки 150–152

```
150 Инициализирует — : px( px_ ), pn( pn_ )
151 Пустое тело функции.
```

<a id="sym-1745867"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 155 · function

```
boost::local_shared_ptr::local_shared_ptr(Y * p)
```

AST · строки 155–158

```
155 Инициализирует — : px( p ), pn( 0 )
157 Вызывает boost::detail::lsp_pointer_construct( this, p, pn )
```

<a id="sym-1745868"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 160 · function

```
boost::local_shared_ptr::local_shared_ptr(Y * p,D d)
```

AST · строки 160–163

```
160 Инициализирует — : px( p ), pn( 0 )
162 Вызывает boost::detail::lsp_deleter_construct( this, p, d, pn )
```

<a id="sym-1745869"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 165 · function

```
boost::local_shared_ptr::local_shared_ptr(std::nullptr_t p,D d)
```

AST · строки 165–168

```
165 Инициализирует — : px( p ), pn( 0 )
167 Вызывает boost::detail::lsp_deleter_construct( this, p, d, pn )
```

<a id="sym-1745870"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 170 · function

```
boost::local_shared_ptr::local_shared_ptr(Y * p,D d,A a)
```

AST · строки 170–173

```
170 Инициализирует — : px( p ), pn( 0 )
172 Вызывает boost::detail::lsp_allocator_construct( this, p, d, a, pn )
```

<a id="sym-1745871"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 175 · function

```
boost::local_shared_ptr::local_shared_ptr(std::nullptr_t p,D d,A a)
```

AST · строки 175–178

```
175 Инициализирует — : px( p ), pn( 0 )
177 Вызывает boost::detail::lsp_allocator_construct( this, p, d, a, pn )
```

<a id="sym-1745872"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 182 · function

```
boost::local_shared_ptr::local_shared_ptr(shared_ptr<Y> const & r,typename boost::detail::sp_enable_if_convertible<Y,T>::type=boost::detail::sp_empty ())
```

AST · строки 182–192

```
184 Инициализирует — : px( r.get() ), pn( 0 )
186 Вызывает boost::detail::sp_assert_convertible< Y, T >()
188 Если ( r.use_count() != 0 )
190   Записывает в pn значение new boost::detail::local_counted_impl( r._internal_count() )
```

<a id="sym-1745873"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 194 · function

```
boost::local_shared_ptr::local_shared_ptr(shared_ptr<Y> && r,typename boost::detail::sp_enable_if_convertible<Y,T>::type=boost::detail::sp_empty ())
```

AST · строки 194–205

```
196 Инициализирует — : px( r.get() ), pn( 0 )
198 Вызывает boost::detail::sp_assert_convertible< Y, T >()
200 Если ( r.use_count() != 0 )
202   Записывает в pn значение new boost::detail::local_counted_impl( r._internal_count() )
203   Вызывает r.reset()
```

<a id="sym-1745874"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 210 · function

```
boost::local_shared_ptr::local_shared_ptr(std::unique_ptr<Y,D> && r,typename boost::detail::sp_enable_if_convertible<Y,T>::type=boost::detail::sp_empty ())
```

AST · строки 210–220

```
212 Инициализирует — : px( r.get() ), pn( 0 )
214 Вызывает boost::detail::sp_assert_convertible< Y, T >()
216 Если ( px )
218   Записывает в pn значение new boost::detail::local_counted_impl( shared_ptr<T>( std::move(r) )._internal_count() )
```

<a id="sym-1745875"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 223 · prototype

```
boost::local_shared_ptr::local_shared_ptr(boost::movelib::unique_ptr<Y,D> r)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 295](symbols-1746.md#sym-1745882) · [строка 301](symbols-1746.md#sym-1745883) · [строка 307](symbols-1746.md#sym-1745884) · [строка 314](symbols-1746.md#sym-1745885)

<a id="sym-1745876"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 231 · function

```
boost::local_shared_ptr::local_shared_ptr(local_shared_ptr const & r)
```

AST · строки 231–237

```
231 Инициализирует — : px( r.px ), pn( r.pn )
233 Если ( pn )
235   Вызывает pn->add_ref()
```

<a id="sym-1745877"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 241 · function

```
boost::local_shared_ptr::local_shared_ptr(local_shared_ptr && r)
```

AST · строки 241–245

```
241 Инициализирует — : px( r.px ), pn( r.pn )
243 Записывает в r.px значение 0
244 Записывает в r.pn значение 0
```

<a id="sym-1745878"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 249 · function

```
boost::local_shared_ptr::local_shared_ptr(local_shared_ptr<Y> const & r,typename boost::detail::sp_enable_if_convertible<Y,T>::type=boost::detail::sp_empty ())
```

AST · строки 249–259

```
251 Инициализирует — : px( r.px ), pn( r.pn )
253 Вызывает boost::detail::sp_assert_convertible< Y, T >()
255 Если ( pn )
257   Вызывает pn->add_ref()
```

<a id="sym-1745879"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 263 · function

```
boost::local_shared_ptr::local_shared_ptr(local_shared_ptr<Y> && r,typename boost::detail::sp_enable_if_convertible<Y,T>::type=boost::detail::sp_empty ())
```

AST · строки 263–271

```
265 Инициализирует — : px( r.px ), pn( r.pn )
267 Вызывает boost::detail::sp_assert_convertible< Y, T >()
269 Записывает в r.px значение 0
270 Записывает в r.pn значение 0
```

<a id="sym-1745880"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 276 · function

```
boost::local_shared_ptr::local_shared_ptr(local_shared_ptr<Y> const & r,element_type * p)
```

AST · строки 276–282

```
276 Инициализирует — : px( p ), pn( r.pn )
278 Если ( pn )
280   Вызывает pn->add_ref()
```

<a id="sym-1745881"></a>

## boost::local_shared_ptr::local_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 285 · function

```
boost::local_shared_ptr::local_shared_ptr(local_shared_ptr<Y> && r,element_type * p)
```

AST · строки 285–289

```
285 Инициализирует — : px( p ), pn( r.pn )
287 Записывает в r.px значение 0
288 Записывает в r.pn значение 0
```

<a id="sym-1745882"></a>

## boost::local_shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 293 · function

```
local_shared_ptr & boost::local_shared_ptr::operator =(local_shared_ptr const & r)
```

Границы Ctags · строки 293–297

```
295 Вызывает local_shared_ptr( r ).swap( *this )
296 Возвращает *this
```

<a id="sym-1745883"></a>

## boost::local_shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 299 · function

```
local_shared_ptr & boost::local_shared_ptr::operator =(local_shared_ptr<Y> const & r)
```

Границы Ctags · строки 299–303

```
301 Вызывает local_shared_ptr( r ).swap( *this )
302 Возвращает *this
```

<a id="sym-1745884"></a>

## boost::local_shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 305 · function

```
local_shared_ptr & boost::local_shared_ptr::operator =(local_shared_ptr && r)
```

Границы Ctags · строки 305–309

```
307 Вызывает local_shared_ptr( std::move( r ) ).swap( *this )
308 Возвращает *this
```

<a id="sym-1745885"></a>

## boost::local_shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 312 · function

```
local_shared_ptr & boost::local_shared_ptr::operator =(local_shared_ptr<Y> && r)
```

Границы Ctags · строки 312–316

```
314 Вызывает local_shared_ptr( std::move( r ) ).swap( *this )
315 Возвращает *this
```

<a id="sym-1745886"></a>

## boost::local_shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 318 · function

```
local_shared_ptr & boost::local_shared_ptr::operator =(std::nullptr_t)
```

Границы Ctags · строки 318–322

```
320 Вызывает local_shared_ptr().swap(*this)
321 Возвращает *this
```

<a id="sym-1745887"></a>

## boost::local_shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 325 · function

```
local_shared_ptr & boost::local_shared_ptr::operator =(std::unique_ptr<Y,D> && r)
```

Границы Ctags · строки 325–329

```
327 Вызывает local_shared_ptr( std::move(r) ).swap( *this )
328 Возвращает *this
```

<a id="sym-1745888"></a>

## boost::local_shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 332 · prototype

```
local_shared_ptr & boost::local_shared_ptr::operator =(boost::movelib::unique_ptr<Y,D> r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745889"></a>

## boost::local_shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 336 · function

```
void boost::local_shared_ptr::reset()
```

AST · строки 336–339

```
338 Вызывает local_shared_ptr().swap( *this )
```

<a id="sym-1745890"></a>

## boost::local_shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 341 · function

```
void boost::local_shared_ptr::reset(Y * p)
```

AST · строки 341–344

```
343 Вызывает local_shared_ptr( p ).swap( *this )
```

<a id="sym-1745891"></a>

## boost::local_shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 346 · function

```
void boost::local_shared_ptr::reset(Y * p,D d)
```

AST · строки 346–349

```
348 Вызывает local_shared_ptr( p, d ).swap( *this )
```

<a id="sym-1745892"></a>

## boost::local_shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 351 · function

```
void boost::local_shared_ptr::reset(Y * p,D d,A a)
```

AST · строки 351–354

```
353 Вызывает local_shared_ptr( p, d, a ).swap( *this )
```

<a id="sym-1745893"></a>

## boost::local_shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 356 · function

```
void boost::local_shared_ptr::reset(local_shared_ptr<Y> const & r,element_type * p)
```

AST · строки 356–359

```
358 Вызывает local_shared_ptr( r, p ).swap( *this )
```

<a id="sym-1745894"></a>

## boost::local_shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 361 · function

```
void boost::local_shared_ptr::reset(local_shared_ptr<Y> && r,element_type * p)
```

AST · строки 361–364

```
363 Вызывает local_shared_ptr( std::move( r ), p ).swap( *this )
```

<a id="sym-1745895"></a>

## boost::local_shared_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 368 · function

```
boost::detail::sp_dereference<T>::type boost::local_shared_ptr::operator *() const
```

AST · строки 368–371

```
370 Возвращает *px
```

<a id="sym-1745896"></a>

## boost::local_shared_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 373 · function

```
boost::detail::sp_member_access<T>::type boost::local_shared_ptr::operator ->() const
```

AST · строки 373–376

```
375 Возвращает px
```

<a id="sym-1745897"></a>

## boost::local_shared_ptr::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 378 · function

```
boost::detail::sp_array_access<T>::type boost::local_shared_ptr::operator [] (std::ptrdiff_t i) const
```

AST · строки 378–384

```
380 Вызывает BOOST_ASSERT( px != 0 )
381 Вызывает BOOST_ASSERT( i >= 0 && ( i < boost::detail::sp_extent< T >::value || boost::detail::sp_extent< T >::value == 0 ) )
383 Возвращает static_cast< typename boost::detail::sp_array_access< T >::type >( px[ i ] )
```

<a id="sym-1745898"></a>

## boost::local_shared_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 386 · function

```
element_type * boost::local_shared_ptr::get() const
```

AST · строки 386–389

```
388 Возвращает px
```

<a id="sym-1745899"></a>

## boost::local_shared_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 391 · function

```
boost::local_shared_ptr::operator bool() const
```

Результат определяет оператор != для левого операнда px и правого операнда 0.

Границы Ctags · строки 391–394

```
393 Возвращает px != 0
```

<a id="sym-1745900"></a>

## boost::local_shared_ptr::local_use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 396 · function

```
long boost::local_shared_ptr::local_use_count() const
```

AST · строки 396–399

```
398 Возвращает pn? pn->local_use_count(): 0
```

<a id="sym-1745901"></a>

## boost::local_shared_ptr::operator shared_ptr<Y>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 403 · function

```
boost::local_shared_ptr::operator shared_ptr<Y>() const
```

Границы Ctags · строки 403–415

```
405 Вызывает boost::detail::sp_assert_convertible<T, Y>()
407 Если ( pn )
409   Возвращает shared_ptr<Y>( boost::detail::sp_internal_constructor_tag(), px, pn->local_cb_get_shared_count() )
411 Иначе
413   Возвращает shared_ptr<Y>()
```

<a id="sym-1745902"></a>

## boost::local_shared_ptr::operator weak_ptr<Y>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 417 · function

```
boost::local_shared_ptr::operator weak_ptr<Y>() const
```

Границы Ctags · строки 417–429

```
419 Вызывает boost::detail::sp_assert_convertible<T, Y>()
421 Если ( pn )
423   Возвращает shared_ptr<Y>( boost::detail::sp_internal_constructor_tag(), px, pn->local_cb_get_shared_count() )
425 Иначе
427   Возвращает weak_ptr<Y>()
```

<a id="sym-1745903"></a>

## boost::local_shared_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 433 · function

```
void boost::local_shared_ptr::swap(local_shared_ptr & r)
```

AST · строки 433–437

```
435 Вызывает std::swap( px, r.px )
436 Вызывает std::swap( pn, r.pn )
```

<a id="sym-1745904"></a>

## boost::local_shared_ptr::owner_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 441 · function

```
bool boost::local_shared_ptr::owner_before(local_shared_ptr<Y> const & r) const
```

AST · строки 441–444

```
443 Возвращает std::less< boost::detail::local_counted_base* >()( pn, r.pn )
```

<a id="sym-1745905"></a>

## boost::local_shared_ptr::owner_equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 448 · function

```
bool boost::local_shared_ptr::owner_equals(local_shared_ptr<Y> const & r) const
```

Результат определяет оператор == для левого операнда pn и правого операнда r.pn.

AST · строки 448–451

```
450 Возвращает pn == r.pn
```

<a id="sym-1745906"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 454 · function

```
bool boost::operator ==(local_shared_ptr<T> const & a,local_shared_ptr<U> const & b)
```

AST · строки 454–457

```
456 Возвращает a.get() == b.get()
```

<a id="sym-1745907"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 459 · function

```
bool boost::operator !=(local_shared_ptr<T> const & a,local_shared_ptr<U> const & b)
```

AST · строки 459–462

```
461 Возвращает a.get() != b.get()
```

<a id="sym-1745908"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 464 · function

```
bool boost::operator ==(local_shared_ptr<T> const & p,std::nullptr_t)
```

AST · строки 464–467

```
466 Возвращает p.get() == 0
```

<a id="sym-1745909"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 469 · function

```
bool boost::operator ==(std::nullptr_t,local_shared_ptr<T> const & p)
```

AST · строки 469–472

```
471 Возвращает p.get() == 0
```

<a id="sym-1745910"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 474 · function

```
bool boost::operator !=(local_shared_ptr<T> const & p,std::nullptr_t)
```

AST · строки 474–477

```
476 Возвращает p.get() != 0
```

<a id="sym-1745911"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 479 · function

```
bool boost::operator !=(std::nullptr_t,local_shared_ptr<T> const & p)
```

AST · строки 479–482

```
481 Возвращает p.get() != 0
```

<a id="sym-1745912"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 484 · function

```
bool boost::operator ==(local_shared_ptr<T> const & a,shared_ptr<U> const & b)
```

AST · строки 484–487

```
486 Возвращает a.get() == b.get()
```

<a id="sym-1745913"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 489 · function

```
bool boost::operator !=(local_shared_ptr<T> const & a,shared_ptr<U> const & b)
```

AST · строки 489–492

```
491 Возвращает a.get() != b.get()
```

<a id="sym-1745914"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 494 · function

```
bool boost::operator ==(shared_ptr<T> const & a,local_shared_ptr<U> const & b)
```

AST · строки 494–497

```
496 Возвращает a.get() == b.get()
```

<a id="sym-1745915"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 499 · function

```
bool boost::operator !=(shared_ptr<T> const & a,local_shared_ptr<U> const & b)
```

AST · строки 499–502

```
501 Возвращает a.get() != b.get()
```

<a id="sym-1745916"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 504 · function

```
bool boost::operator <(local_shared_ptr<T> const & a,local_shared_ptr<U> const & b)
```

Возвращает результат a.owner_before с аргументами  b . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает a.owner_before( b )
```

<a id="sym-1745917"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 509 · function

```
void boost::swap(local_shared_ptr<T> & a,local_shared_ptr<T> & b)
```

Передаёт управление a.swap с аргументами  b . Сам вызов записан как отдельная инструкция.

AST · строки 509–512

```
511 Вызывает a.swap( b )
```

<a id="sym-1745918"></a>

## boost::static_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 514 · function

```
local_shared_ptr<T> boost::static_pointer_cast(local_shared_ptr<U> const & r)
```

AST · строки 514–522

```
516 Операция — (void) static_cast< T* >( static_cast< U* >( 0 ) )
518 Операция — typedef typename local_shared_ptr<T>::element_type E;
520 Объявляет — E * p = static_cast< E* >( r.get() );
521 Возвращает local_shared_ptr<T>( r, p )
```

<a id="sym-1745919"></a>

## boost::const_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 524 · function

```
local_shared_ptr<T> boost::const_pointer_cast(local_shared_ptr<U> const & r)
```

AST · строки 524–532

```
526 Операция — (void) const_cast< T* >( static_cast< U* >( 0 ) )
528 Операция — typedef typename local_shared_ptr<T>::element_type E;
530 Объявляет — E * p = const_cast< E* >( r.get() );
531 Возвращает local_shared_ptr<T>( r, p )
```

<a id="sym-1745920"></a>

## boost::dynamic_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 534 · function

```
local_shared_ptr<T> boost::dynamic_pointer_cast(local_shared_ptr<U> const & r)
```

AST · строки 534–542

```
536 Операция — (void) dynamic_cast< T* >( static_cast< U* >( 0 ) )
538 Операция — typedef typename local_shared_ptr<T>::element_type E;
540 Объявляет — E * p = dynamic_cast< E* >( r.get() );
541 Возвращает p? local_shared_ptr<T>( r, p ): local_shared_ptr<T>()
```

<a id="sym-1745921"></a>

## boost::reinterpret_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 544 · function

```
local_shared_ptr<T> boost::reinterpret_pointer_cast(local_shared_ptr<U> const & r)
```

AST · строки 544–552

```
546 Операция — (void) reinterpret_cast< T* >( static_cast< U* >( 0 ) )
548 Операция — typedef typename local_shared_ptr<T>::element_type E;
550 Объявляет — E * p = reinterpret_cast< E* >( r.get() );
551 Возвращает local_shared_ptr<T>( r, p )
```

<a id="sym-1745922"></a>

## boost::static_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 554 · function

```
local_shared_ptr<T> boost::static_pointer_cast(local_shared_ptr<U> && r)
```

AST · строки 554–562

```
556 Операция — (void) static_cast< T* >( static_cast< U* >( 0 ) )
558 Операция — typedef typename local_shared_ptr<T>::element_type E;
560 Объявляет — E * p = static_cast< E* >( r.get() );
561 Возвращает local_shared_ptr<T>( std::move(r), p )
```

<a id="sym-1745923"></a>

## boost::const_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 564 · function

```
local_shared_ptr<T> boost::const_pointer_cast(local_shared_ptr<U> && r)
```

AST · строки 564–572

```
566 Операция — (void) const_cast< T* >( static_cast< U* >( 0 ) )
568 Операция — typedef typename local_shared_ptr<T>::element_type E;
570 Объявляет — E * p = const_cast< E* >( r.get() );
571 Возвращает local_shared_ptr<T>( std::move(r), p )
```

<a id="sym-1745924"></a>

## boost::dynamic_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 574 · function

```
local_shared_ptr<T> boost::dynamic_pointer_cast(local_shared_ptr<U> && r)
```

AST · строки 574–582

```
576 Операция — (void) dynamic_cast< T* >( static_cast< U* >( 0 ) )
578 Операция — typedef typename local_shared_ptr<T>::element_type E;
580 Объявляет — E * p = dynamic_cast< E* >( r.get() );
581 Возвращает p? local_shared_ptr<T>( std::move(r), p ): local_shared_ptr<T>()
```

<a id="sym-1745925"></a>

## boost::reinterpret_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 584 · function

```
local_shared_ptr<T> boost::reinterpret_pointer_cast(local_shared_ptr<U> && r)
```

AST · строки 584–592

```
586 Операция — (void) reinterpret_cast< T* >( static_cast< U* >( 0 ) )
588 Операция — typedef typename local_shared_ptr<T>::element_type E;
590 Объявляет — E * p = reinterpret_cast< E* >( r.get() );
591 Возвращает local_shared_ptr<T>( std::move(r), p )
```

<a id="sym-1745926"></a>

## boost::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 596 · function

```
local_shared_ptr<T>::element_type * boost::get_pointer(local_shared_ptr<T> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 596–599

```
598 Возвращает p.get()
```

<a id="sym-1745927"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 603 · function

```
std::basic_ostream<E,T> & boost::operator <<(std::basic_ostream<E,T> & os,local_shared_ptr<Y> const & p)
```

Границы Ctags · строки 603–607

```
605 Операция — os << p.get()
606 Возвращает os
```

<a id="sym-1745928"></a>

## boost::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 611 · function

```
D * boost::get_deleter(local_shared_ptr<T> const & p)
```

AST · строки 611–614

```
613 Возвращает get_deleter<D>( shared_ptr<T>( p ) )
```

<a id="sym-1745929"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 620 · function

```
std::size_t boost::hash_value(local_shared_ptr<T> const & p)
```

AST · строки 620–623

```
622 Возвращает boost::hash< typename local_shared_ptr<T>::element_type* >()( p.get() )
```

<a id="sym-1745930"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/local_shared_ptr.hpp, строка 634 · function

```
std::size_t std::hash::operator ()(::boost::local_shared_ptr<T> const & p) const
```

AST · строки 634–637

```
636 Возвращает std::hash< typename ::boost::local_shared_ptr<T>::element_type* >()( p.get() )
```

<a id="sym-1745931"></a>

## boost::make_local_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_array.hpp, строка 22 · function

```
std::enable_if<detail::sp_is_bounded_array<T>::value,local_shared_ptr<T>>::type boost::make_local_shared()
```

AST · строки 22–26

```
24 Возвращает boost::allocate_local_shared<T>(boost::default_allocator<typename detail::sp_array_element<T>::type>())
```

<a id="sym-1745932"></a>

## boost::make_local_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_array.hpp, строка 31 · function

```
std::enable_if<detail::sp_is_bounded_array<T>::value,local_shared_ptr<T>>::type boost::make_local_shared(const typename std::remove_extent<T>::type & value)
```

AST · строки 31–35

```
33 Возвращает boost::allocate_local_shared<T>(boost::default_allocator<typename detail::sp_array_element<T>::type>(), value)
```

<a id="sym-1745933"></a>

## boost::make_local_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_array.hpp, строка 40 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,local_shared_ptr<T>>::type boost::make_local_shared(std::size_t size)
```

AST · строки 40–44

```
42 Возвращает boost::allocate_local_shared<T>(boost::default_allocator<typename detail::sp_array_element<T>::type>(), size)
```

<a id="sym-1745934"></a>

## boost::make_local_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_array.hpp, строка 49 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,local_shared_ptr<T>>::type boost::make_local_shared(std::size_t size,const typename std::remove_extent<T>::type & value)
```

AST · строки 49–54

```
52 Возвращает boost::allocate_local_shared<T>(boost::default_allocator<typename detail::sp_array_element<T>::type>(), size, value)
```

<a id="sym-1745935"></a>

## boost::make_local_shared_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_array.hpp, строка 59 · function

```
std::enable_if<detail::sp_is_bounded_array<T>::value,local_shared_ptr<T>>::type boost::make_local_shared_noinit()
```

AST · строки 59–63

```
61 Возвращает boost::allocate_local_shared_noinit<T>(boost:: default_allocator<typename detail::sp_array_element<T>::type>())
```

<a id="sym-1745936"></a>

## boost::make_local_shared_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_array.hpp, строка 68 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,local_shared_ptr<T>>::type boost::make_local_shared_noinit(std::size_t size)
```

AST · строки 68–72

```
70 Возвращает boost::allocate_local_shared_noinit<T>(boost:: default_allocator<typename detail::sp_array_element<T>::type>(), size)
```

<a id="sym-1745937"></a>

## boost::detail::lsp_ms_deleter::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_object.hpp, строка 56 · function

```
void boost::detail::lsp_ms_deleter::destroy()
```

AST · строки 56–66

```
58 Если ( initialized_ )
60   Объявляет — T * p = reinterpret_cast< T* >( storage_.data_ );
62   Вызывает std::allocator_traits<A>::destroy( a_, p )
64   Записывает в initialized_ значение false
```

<a id="sym-1745938"></a>

## boost::detail::lsp_ms_deleter::lsp_ms_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_object.hpp, строка 70 · function

```
boost::detail::lsp_ms_deleter::lsp_ms_deleter(A const & a)
```

AST · строки 70–72

```
70 Инициализирует — : a_( a ), initialized_( false )
71 Пустое тело функции.
```

<a id="sym-1745939"></a>

## boost::detail::lsp_ms_deleter::lsp_ms_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_object.hpp, строка 75 · function

```
boost::detail::lsp_ms_deleter::lsp_ms_deleter(lsp_ms_deleter const & r)
```

AST · строки 75–77

```
75 Инициализирует — : a_( r.a_), initialized_( false )
76 Пустое тело функции.
```

<a id="sym-1745940"></a>

## boost::detail::lsp_ms_deleter::~lsp_ms_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_object.hpp, строка 79 · function

```
boost::detail::lsp_ms_deleter::~lsp_ms_deleter()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает destroy()
```

<a id="sym-1745941"></a>

## boost::detail::lsp_ms_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_object.hpp, строка 84 · function

```
void boost::detail::lsp_ms_deleter::operator ()(T *)
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает destroy()
```

<a id="sym-1745942"></a>

## boost::detail::lsp_ms_deleter::operator_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_object.hpp, строка 89 · function

```
void boost::detail::lsp_ms_deleter::operator_fn(T *)
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-1745943"></a>

## boost::detail::lsp_ms_deleter::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_object.hpp, строка 93 · function

```
void * boost::detail::lsp_ms_deleter::address()
```

AST · строки 93–96

```
95 Возвращает storage_.data_
```

<a id="sym-1745944"></a>

## boost::detail::lsp_ms_deleter::set_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_object.hpp, строка 98 · function

```
void boost::detail::lsp_ms_deleter::set_initialized()
```

Выполняет присваивание initialized_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в initialized_ значение true
```

<a id="sym-1745945"></a>

## boost::allocate_local_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_object.hpp, строка 106 · function

```
boost::detail::lsp_if_not_array<T>::type boost::allocate_local_shared(A const & a,Args &&...args)
```

AST · строки 106–129

```
108 Операция — typedef typename std::allocator_traits<A>::template rebind_alloc<T> A2;
110 Объявляет — A2 a2( a );
112 Операция — typedef boost::detail::lsp_ms_deleter<T, A2> D;
114 Объявляет — boost::shared_ptr<T> pt( static_cast< T* >( 0 ), boost::detail::sp_inplace_tag<D>(), a2 );
116 Объявляет — D * pd = static_cast< D* >( pt._internal_get_untyped_deleter() );
117 Объявляет — void * pv = pd->address();
119 Вызывает std::allocator_traits<A2>::construct( a2, static_cast< T* >( pv ), std::forward<Args>( args )... )
121 Вызывает pd->set_initialized()
123 Объявляет — T * pt2 = static_cast< T* >( pv );
124 Вызывает boost::detail::sp_enable_shared_from_this( &pt, pt2, pt2 )
126 Записывает в pd->pn_ значение pt._internal_count()
128 Возвращает boost::local_shared_ptr<T>( boost::detail::lsp_internal_constructor_tag(), pt2, pd )
```

<a id="sym-1745946"></a>

## boost::allocate_local_shared_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_object.hpp, строка 131 · function

```
boost::detail::lsp_if_not_array<T>::type boost::allocate_local_shared_noinit(A const & a)
```

AST · строки 131–154

```
133 Операция — typedef typename std::allocator_traits<A>::template rebind_alloc<T> A2;
135 Объявляет — A2 a2( a );
137 Операция — typedef boost::detail::lsp_ms_deleter< T, std::allocator<T> > D;
139 Объявляет — boost::shared_ptr<T> pt( static_cast< T* >( 0 ), boost::detail::sp_inplace_tag<D>(), a2 );
141 Объявляет — D * pd = static_cast< D* >( pt._internal_get_untyped_deleter() );
142 Объявляет — void * pv = pd->address();
144 Операция — ::new( pv ) T
146 Вызывает pd->set_initialized()
148 Объявляет — T * pt2 = static_cast< T* >( pv );
149 Вызывает boost::detail::sp_enable_shared_from_this( &pt, pt2, pt2 )
151 Записывает в pd->pn_ значение pt._internal_count()
153 Возвращает boost::local_shared_ptr<T>( boost::detail::lsp_internal_constructor_tag(), pt2, pd )
```

<a id="sym-1745947"></a>

## boost::make_local_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_object.hpp, строка 156 · function

```
boost::detail::lsp_if_not_array<T>::type boost::make_local_shared(Args &&...args)
```

AST · строки 156–160

```
158 Операция — typedef typename std::remove_const<T>::type T2;
159 Возвращает boost::allocate_local_shared<T2>( std::allocator<T2>(), std::forward<Args>(args)... )
```

<a id="sym-1745948"></a>

## boost::make_local_shared_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_local_shared_object.hpp, строка 162 · function

```
boost::detail::lsp_if_not_array<T>::type boost::make_local_shared_noinit()
```

AST · строки 162–166

```
164 Операция — typedef typename std::remove_const<T>::type T2;
165 Возвращает boost::allocate_shared_noinit<T2>( std::allocator<T2>() )
```

<a id="sym-1745949"></a>

## boost::make_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_array.hpp, строка 20 · function

```
std::enable_if<detail::sp_is_bounded_array<T>::value,shared_ptr<T>>::type boost::make_shared()
```

AST · строки 20–24

```
22 Возвращает boost::allocate_shared<T>(boost::default_allocator<typename detail::sp_array_element<T>::type>())
```

<a id="sym-1745950"></a>

## boost::make_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_array.hpp, строка 28 · function

```
std::enable_if<detail::sp_is_bounded_array<T>::value,shared_ptr<T>>::type boost::make_shared(const typename std::remove_extent<T>::type & value)
```

AST · строки 28–32

```
30 Возвращает boost::allocate_shared<T>(boost::default_allocator<typename detail::sp_array_element<T>::type>(), value)
```

<a id="sym-1745951"></a>

## boost::make_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_array.hpp, строка 36 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,shared_ptr<T>>::type boost::make_shared(std::size_t size)
```

AST · строки 36–40

```
38 Возвращает boost::allocate_shared<T>(boost::default_allocator<typename detail::sp_array_element<T>::type>(), size)
```

<a id="sym-1745952"></a>

## boost::make_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_array.hpp, строка 44 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,shared_ptr<T>>::type boost::make_shared(std::size_t size,const typename std::remove_extent<T>::type & value)
```

AST · строки 44–48

```
46 Возвращает boost::allocate_shared<T>(boost::default_allocator<typename detail::sp_array_element<T>::type>(), size, value)
```

<a id="sym-1745953"></a>

## boost::make_shared_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_array.hpp, строка 52 · function

```
std::enable_if<detail::sp_is_bounded_array<T>::value,shared_ptr<T>>::type boost::make_shared_noinit()
```

AST · строки 52–56

```
54 Возвращает boost::allocate_shared_noinit<T>(boost::default_allocator<typename detail::sp_array_element<T>::type>())
```

<a id="sym-1745954"></a>

## boost::make_shared_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_array.hpp, строка 60 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,shared_ptr<T>>::type boost::make_shared_noinit(std::size_t size)
```

AST · строки 60–64

```
62 Возвращает boost::allocate_shared_noinit<T>(boost::default_allocator<typename detail::sp_array_element<T>::type>(), size)
```

<a id="sym-1745955"></a>

## boost::detail::sp_ms_deleter::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 47 · function

```
void boost::detail::sp_ms_deleter::destroy()
```

AST · строки 47–65

```
49 Если ( initialized_ )
51   Ветка препроцессора — #if defined( __GNUC__ )
54     Объявляет — T * p = reinterpret_cast< T* >( storage_.data_ );
55     Вызывает p->~T()
57     Ветка препроцессора — #else
59       Вызывает reinterpret_cast< T* >( storage_.data_ )->~T()
63   Записывает в initialized_ значение false
```

<a id="sym-1745956"></a>

## boost::detail::sp_ms_deleter::sp_ms_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 69 · function

```
boost::detail::sp_ms_deleter::sp_ms_deleter()
```

AST · строки 69–71

```
69 Инициализирует — : initialized_( false )
70 Пустое тело функции.
```

<a id="sym-1745957"></a>

## boost::detail::sp_ms_deleter::sp_ms_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 73 · function

```
boost::detail::sp_ms_deleter::sp_ms_deleter(A const &)
```

AST · строки 73–75

```
73 Инициализирует — : initialized_( false )
74 Пустое тело функции.
```

<a id="sym-1745958"></a>

## boost::detail::sp_ms_deleter::sp_ms_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 78 · function

```
boost::detail::sp_ms_deleter::sp_ms_deleter(sp_ms_deleter const &)
```

AST · строки 78–80

```
78 Инициализирует — : initialized_( false )
79 Пустое тело функции.
```

<a id="sym-1745959"></a>

## boost::detail::sp_ms_deleter::~sp_ms_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 82 · function

```
boost::detail::sp_ms_deleter::~sp_ms_deleter()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает destroy()
```

<a id="sym-1745960"></a>

## boost::detail::sp_ms_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 87 · function

```
void boost::detail::sp_ms_deleter::operator ()(T *)
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает destroy()
```

<a id="sym-1745961"></a>

## boost::detail::sp_ms_deleter::operator_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 92 · function

```
void boost::detail::sp_ms_deleter::operator_fn(T *)
```

AST · строки 92–94

```
93 Пустое тело функции.
```

<a id="sym-1745962"></a>

## boost::detail::sp_ms_deleter::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 96 · function

```
void * boost::detail::sp_ms_deleter::address()
```

AST · строки 96–99

```
98 Возвращает storage_.data_
```

<a id="sym-1745963"></a>

## boost::detail::sp_ms_deleter::set_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 101 · function

```
void boost::detail::sp_ms_deleter::set_initialized()
```

Выполняет присваивание initialized_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в initialized_ значение true
```

<a id="sym-1745964"></a>

## boost::detail::sp_as_deleter::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 119 · function

```
void boost::detail::sp_as_deleter::destroy()
```

AST · строки 119–129

```
121 Если ( initialized_ )
123   Объявляет — T * p = reinterpret_cast< T* >( storage_.data_ );
125   Вызывает std::allocator_traits<A>::destroy( a_, p )
127   Записывает в initialized_ значение false
```

<a id="sym-1745965"></a>

## boost::detail::sp_as_deleter::sp_as_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 133 · function

```
boost::detail::sp_as_deleter::sp_as_deleter(A const & a)
```

AST · строки 133–135

```
133 Инициализирует — : a_( a ), initialized_( false )
134 Пустое тело функции.
```

<a id="sym-1745966"></a>

## boost::detail::sp_as_deleter::sp_as_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 138 · function

```
boost::detail::sp_as_deleter::sp_as_deleter(sp_as_deleter const & r)
```

AST · строки 138–140

```
138 Инициализирует — : a_( r.a_), initialized_( false )
139 Пустое тело функции.
```

<a id="sym-1745967"></a>

## boost::detail::sp_as_deleter::~sp_as_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 142 · function

```
boost::detail::sp_as_deleter::~sp_as_deleter()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает destroy()
```

<a id="sym-1745968"></a>

## boost::detail::sp_as_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 147 · function

```
void boost::detail::sp_as_deleter::operator ()(T *)
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает destroy()
```

<a id="sym-1745969"></a>

## boost::detail::sp_as_deleter::operator_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 152 · function

```
void boost::detail::sp_as_deleter::operator_fn(T *)
```

AST · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-1745970"></a>

## boost::detail::sp_as_deleter::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 156 · function

```
void * boost::detail::sp_as_deleter::address()
```

AST · строки 156–159

```
158 Возвращает storage_.data_
```

<a id="sym-1745971"></a>

## boost::detail::sp_as_deleter::set_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 161 · function

```
void boost::detail::sp_as_deleter::set_initialized()
```

Выполняет присваивание initialized_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–164

```
163 Записывает в initialized_ значение true
```

<a id="sym-1745972"></a>

## boost::make_shared_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 186 · function

```
boost::detail::sp_if_not_array<T>::type boost::make_shared_noinit()
```

AST · строки 186–201

```
188 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), BOOST_SP_MSD( T ) );
190 Объявляет — boost::detail::sp_ms_deleter< T > * pd = static_cast<boost::detail::sp_ms_deleter< T > *>( pt._internal_get_untyped_deleter() );
192 Объявляет — void * pv = pd->address();
194 Операция — ::new( pv ) T
195 Вызывает pd->set_initialized()
197 Объявляет — T * pt2 = static_cast< T* >( pv );
199 Вызывает boost::detail::sp_enable_shared_from_this( &pt, pt2, pt2 )
200 Возвращает boost::shared_ptr< T >( pt, pt2 )
```

<a id="sym-1745973"></a>

## boost::allocate_shared_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 203 · function

```
boost::detail::sp_if_not_array<T>::type boost::allocate_shared_noinit(A const & a)
```

AST · строки 203–218

```
205 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), BOOST_SP_MSD( T ), a );
207 Объявляет — boost::detail::sp_ms_deleter< T > * pd = static_cast<boost::detail::sp_ms_deleter< T > *>( pt._internal_get_untyped_deleter() );
209 Объявляет — void * pv = pd->address();
211 Операция — ::new( pv ) T
212 Вызывает pd->set_initialized()
214 Объявляет — T * pt2 = static_cast< T* >( pv );
216 Вызывает boost::detail::sp_enable_shared_from_this( &pt, pt2, pt2 )
217 Возвращает boost::shared_ptr< T >( pt, pt2 )
```

<a id="sym-1745974"></a>

## boost::make_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 222 · function

```
boost::detail::sp_if_not_array<T>::type boost::make_shared(Args &&...args)
```

AST · строки 222–237

```
224 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), BOOST_SP_MSD( T ) );
226 Объявляет — boost::detail::sp_ms_deleter< T > * pd = static_cast<boost::detail::sp_ms_deleter< T > *>( pt._internal_get_untyped_deleter() );
228 Объявляет — void * pv = pd->address();
230 Операция — ::new( pv ) T( std::forward<Args>( args )... )
231 Вызывает pd->set_initialized()
233 Объявляет — T * pt2 = static_cast< T* >( pv );
235 Вызывает boost::detail::sp_enable_shared_from_this( &pt, pt2, pt2 )
236 Возвращает boost::shared_ptr< T >( pt, pt2 )
```

<a id="sym-1745975"></a>

## boost::allocate_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_shared_object.hpp, строка 239 · function

```
boost::detail::sp_if_not_array<T>::type boost::allocate_shared(A const & a,Args &&...args)
```

AST · строки 239–259

```
241 Операция — typedef typename std::allocator_traits<A>::template rebind_alloc<T> A2;
242 Объявляет — A2 a2( a );
244 Операция — typedef boost::detail::sp_as_deleter< T, A2 > D;
246 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), boost::detail::sp_inplace_tag<D>(), a2 );
248 Объявляет — D * pd = static_cast< D* >( pt._internal_get_untyped_deleter() );
249 Объявляет — void * pv = pd->address();
251 Вызывает std::allocator_traits<A2>::construct( a2, static_cast< T* >( pv ), std::forward<Args>( args )... )
253 Вызывает pd->set_initialized()
255 Объявляет — T * pt2 = static_cast< T* >( pv );
257 Вызывает boost::detail::sp_enable_shared_from_this( &pt, pt2, pt2 )
258 Возвращает boost::shared_ptr< T >( pt, pt2 )
```

<a id="sym-1745976"></a>

## boost::make_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_unique.hpp, строка 20 · function

```
std::enable_if<!std::is_array<T>::value,std::unique_ptr<T>>::type boost::make_unique()
```

AST · строки 20–23

```
22 Возвращает std::unique_ptr<T>(new T())
```

<a id="sym-1745977"></a>

## boost::make_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_unique.hpp, строка 27 · function

```
std::enable_if<!std::is_array<T>::value,std::unique_ptr<T>>::type boost::make_unique(Args &&...args)
```

AST · строки 27–30

```
29 Возвращает std::unique_ptr<T>(new T(std::forward<Args>(args)...))
```

<a id="sym-1745978"></a>

## boost::make_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_unique.hpp, строка 34 · function

```
std::enable_if<!std::is_array<T>::value,std::unique_ptr<T>>::type boost::make_unique(typename std::remove_reference<T>::type && value)
```

AST · строки 34–37

```
36 Возвращает std::unique_ptr<T>(new T(std::move(value)))
```

<a id="sym-1745979"></a>

## boost::make_unique_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_unique.hpp, строка 41 · function

```
std::enable_if<!std::is_array<T>::value,std::unique_ptr<T>>::type boost::make_unique_noinit()
```

AST · строки 41–44

```
43 Возвращает std::unique_ptr<T>(new T)
```

<a id="sym-1745980"></a>

## boost::make_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_unique.hpp, строка 49 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,std::unique_ptr<T>>::type boost::make_unique(std::size_t size)
```

AST · строки 49–52

```
51 Возвращает std::unique_ptr<T>(new typename std::remove_extent<T>::type[size]())
```

<a id="sym-1745981"></a>

## boost::make_unique_noinit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/make_unique.hpp, строка 57 · function

```
std::enable_if<detail::sp_is_unbounded_array<T>::value,std::unique_ptr<T>>::type boost::make_unique_noinit(std::size_t size)
```

AST · строки 57–60

```
59 Возвращает std::unique_ptr<T>(new typename std::remove_extent<T>::type[size])
```

<a id="sym-1745982"></a>

## boost::owner_equal_to::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/owner_equal_to.hpp, строка 17 · function

```
bool boost::owner_equal_to::operator ()(U const & u,V const & v) const
```

Возвращает результат u.owner_equals с аргументами  v . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает u.owner_equals( v )
```

<a id="sym-1745983"></a>

## boost::owner_hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/owner_hash.hpp, строка 18 · function

```
std::size_t boost::owner_hash::operator ()(T const & t) const
```

Возвращает результат t.owner_hash_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает t.owner_hash_value()
```

<a id="sym-1745984"></a>

## boost::owner_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/owner_less.hpp, строка 26 · function

```
bool boost::owner_less::operator ()(U const & u,V const & v) const
```

Возвращает результат u.owner_before с аргументами  v . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает u.owner_before( v )
```

<a id="sym-1745985"></a>

## boost::sp_array_constructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 29 · prototype

```
void boost::sp_array_constructor_hook(void * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 198](symbols-1745.md#sym-1744240) · [строка 59](symbols-1746.md#sym-1745991)

<a id="sym-1745986"></a>

## boost::sp_array_destructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 30 · prototype

```
void boost::sp_array_destructor_hook(void * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 212](symbols-1745.md#sym-1744243) · [строка 66](symbols-1746.md#sym-1745992)

<a id="sym-1745987"></a>

## boost::scoped_array::scoped_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 44 · prototype

```
boost::scoped_array::scoped_array(scoped_array const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745988"></a>

## boost::scoped_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 45 · prototype

```
scoped_array & boost::scoped_array::operator =(scoped_array const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1745989"></a>

## boost::scoped_array::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 49 · prototype

```
void boost::scoped_array::operator ==(scoped_array const &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1745990"></a>

## boost::scoped_array::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 50 · prototype

```
void boost::scoped_array::operator !=(scoped_array const &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1745991"></a>

## boost::scoped_array::scoped_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 56 · function

```
boost::scoped_array::scoped_array(T * p=0)
```

AST · строки 56–61

```
56 Инициализирует — : px( p )
58 Ветка препроцессора — #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS)
59   Вызывает boost::sp_array_constructor_hook( px )
```

<a id="sym-1745992"></a>

## boost::scoped_array::~scoped_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 63 · function

```
boost::scoped_array::~scoped_array()
```

AST · строки 63–69

```
65 Ветка препроцессора — #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS)
66   Вызывает boost::sp_array_destructor_hook( px )
68 Вызывает boost::checked_array_delete( px )
```

<a id="sym-1745993"></a>

## boost::scoped_array::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 71 · function

```
void boost::scoped_array::reset(T * p=0)
```

Границы Ctags · строки 71–75

```
73 Вызывает BOOST_ASSERT( p == 0 || p != px )
74 Вызывает this_type(p).swap(*this)
```

<a id="sym-1745994"></a>

## boost::scoped_array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 77 · function

```
T & boost::scoped_array::operator [](std::ptrdiff_t i) const
```

Границы Ctags · строки 77–82

```
79 Вызывает BOOST_ASSERT( px != 0 )
80 Вызывает BOOST_ASSERT( i >= 0 )
81 Возвращает px[i]
```

<a id="sym-1745995"></a>

## boost::scoped_array::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 84 · function

```
T * boost::scoped_array::get() const
```

AST · строки 84–87

```
86 Возвращает px
```

<a id="sym-1745996"></a>

## boost::scoped_array::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 89 · function

```
boost::scoped_array::operator bool() const
```

Результат определяет оператор != для левого операнда px и правого операнда 0.

Границы Ctags · строки 89–92

```
91 Возвращает px != 0
```

<a id="sym-1745997"></a>

## boost::scoped_array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 94 · function

```
void boost::scoped_array::swap(scoped_array & b)
```

AST · строки 94–99

```
96 Объявляет — T * tmp = b.px;
97 Записывает в b.px значение px
98 Записывает в px значение tmp
```

<a id="sym-1745998"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 102 · function

```
bool boost::operator ==(scoped_array<T> const & p,std::nullptr_t)
```

AST · строки 102–105

```
104 Возвращает p.get() == 0
```

<a id="sym-1745999"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 107 · function

```
bool boost::operator ==(std::nullptr_t,scoped_array<T> const & p)
```

AST · строки 107–110

```
109 Возвращает p.get() == 0
```

<a id="sym-1746000"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 112 · function

```
bool boost::operator !=(scoped_array<T> const & p,std::nullptr_t)
```

AST · строки 112–115

```
114 Возвращает p.get() != 0
```

