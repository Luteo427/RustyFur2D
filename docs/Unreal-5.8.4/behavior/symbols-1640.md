# Записи 1639001–1640000

[По модулям](README.md) · [Предыдущий том](symbols-1639.md) · [Следующий том](symbols-1641.md)

<a id="sym-1639001"></a>

## boost::fibers::scheduler::attach_dispatcher_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 148 · prototype

```
void boost::fibers::scheduler::attach_dispatcher_context(intrusive_ptr<context>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639002"></a>

## boost::fibers::scheduler::attach_worker_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 150 · prototype

```
void boost::fibers::scheduler::attach_worker_context(context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639003"></a>

## boost::fibers::scheduler::detach_worker_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 152 · prototype

```
void boost::fibers::scheduler::detach_worker_context(context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639004"></a>

## boost::fibers::detail::polymorphic_stack_allocator_base::polymorphic_stack_allocator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 16 · prototype

```
boost::fibers::detail::polymorphic_stack_allocator_base::polymorphic_stack_allocator_base()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639005"></a>

## boost::fibers::detail::polymorphic_stack_allocator_base::~polymorphic_stack_allocator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 18 · prototype

```
boost::fibers::detail::polymorphic_stack_allocator_base::~polymorphic_stack_allocator_base()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639006"></a>

## boost::fibers::detail::polymorphic_stack_allocator_base::polymorphic_stack_allocator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 20 · prototype

```
boost::fibers::detail::polymorphic_stack_allocator_base::polymorphic_stack_allocator_base(const polymorphic_stack_allocator_base &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1639007"></a>

## boost::fibers::detail::polymorphic_stack_allocator_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 21 · prototype

```
polymorphic_stack_allocator_base & boost::fibers::detail::polymorphic_stack_allocator_base::operator =(const polymorphic_stack_allocator_base &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1639008"></a>

## boost::fibers::detail::polymorphic_stack_allocator_base::polymorphic_stack_allocator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 23 · prototype

```
boost::fibers::detail::polymorphic_stack_allocator_base::polymorphic_stack_allocator_base(polymorphic_stack_allocator_base &&)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1639009"></a>

## boost::fibers::detail::polymorphic_stack_allocator_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 24 · prototype

```
polymorphic_stack_allocator_base & boost::fibers::detail::polymorphic_stack_allocator_base::operator =(polymorphic_stack_allocator_base &&)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1639010"></a>

## boost::fibers::detail::polymorphic_stack_allocator_base::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 26 · prototype

```
boost::context::stack_context boost::fibers::detail::polymorphic_stack_allocator_base::allocate()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1639011"></a>

## boost::fibers::detail::polymorphic_stack_allocator_base::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 28 · prototype

```
void boost::fibers::detail::polymorphic_stack_allocator_base::deallocate(boost::context::stack_context & sctx)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1639012"></a>

## boost::fibers::detail::polymorphic_stack_allocator_impl::polymorphic_stack_allocator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 35 · function

```
boost::fibers::detail::polymorphic_stack_allocator_impl::polymorphic_stack_allocator_impl(Args &&...args)
```

AST · строки 35–37

```
36 Инициализирует — :_allocator(std::forward< Args >( args) ... )
37 Пустое тело функции.
```

<a id="sym-1639013"></a>

## boost::fibers::detail::polymorphic_stack_allocator_impl::~polymorphic_stack_allocator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 39 · prototype

```
boost::fibers::detail::polymorphic_stack_allocator_impl::~polymorphic_stack_allocator_impl()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639014"></a>

## boost::fibers::detail::polymorphic_stack_allocator_impl::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 41 · function

```
boost::context::stack_context boost::fibers::detail::polymorphic_stack_allocator_impl::allocate()
```

Возвращает результат _allocator.allocate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает _allocator.allocate()
```

<a id="sym-1639015"></a>

## boost::fibers::detail::polymorphic_stack_allocator_impl::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 46 · function

```
void boost::fibers::detail::polymorphic_stack_allocator_impl::deallocate(boost::context::stack_context & sctx)
```

Передаёт управление _allocator.deallocate с аргументами sctx. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает _allocator.deallocate(sctx)
```

<a id="sym-1639016"></a>

## boost::fibers::stack_allocator_wrapper::stack_allocator_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 58 · function

```
boost::fibers::stack_allocator_wrapper::stack_allocator_wrapper(std::unique_ptr<detail::polymorphic_stack_allocator_base> allocator)
```

AST · строки 58–60

```
59 Инициализирует — :_allocator(std::move(allocator))
60 Пустое тело функции.
```

<a id="sym-1639017"></a>

## boost::fibers::stack_allocator_wrapper::~stack_allocator_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 62 · prototype

```
boost::fibers::stack_allocator_wrapper::~stack_allocator_wrapper()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639018"></a>

## boost::fibers::stack_allocator_wrapper::stack_allocator_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 64 · prototype

```
boost::fibers::stack_allocator_wrapper::stack_allocator_wrapper(const stack_allocator_wrapper &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1639019"></a>

## boost::fibers::stack_allocator_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 65 · prototype

```
stack_allocator_wrapper & boost::fibers::stack_allocator_wrapper::operator =(const stack_allocator_wrapper &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1639020"></a>

## boost::fibers::stack_allocator_wrapper::stack_allocator_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 67 · prototype

```
boost::fibers::stack_allocator_wrapper::stack_allocator_wrapper(stack_allocator_wrapper &&)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639021"></a>

## boost::fibers::stack_allocator_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 68 · prototype

```
stack_allocator_wrapper & boost::fibers::stack_allocator_wrapper::operator =(stack_allocator_wrapper &&)
```

Явное объявление · строки 68–68

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1639022"></a>

## boost::fibers::stack_allocator_wrapper::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 70 · function

```
boost::context::stack_context boost::fibers::stack_allocator_wrapper::allocate()
```

Возвращает результат _allocator->allocate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает _allocator->allocate()
```

<a id="sym-1639023"></a>

## boost::fibers::stack_allocator_wrapper::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 75 · function

```
void boost::fibers::stack_allocator_wrapper::deallocate(boost::context::stack_context & sctx)
```

Передаёт управление _allocator->deallocate с аргументами sctx. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает _allocator->deallocate(sctx)
```

<a id="sym-1639024"></a>

## boost::fibers::make_stack_allocator_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/stack_allocator_wrapper.hpp, строка 85 · function

```
stack_allocator_wrapper boost::fibers::make_stack_allocator_wrapper(Args &&...args)
```

AST · строки 85–90

```
87 Возвращает stack_allocator_wrapper( std::unique_ptr<detail::polymorphic_stack_allocator_base>( new detail::polymorphic_stack_allocator_impl<StackAllocator>(std::forward< Args >( args) ... )))
```

<a id="sym-1639025"></a>

## boost::fibers::timed_mutex::try_lock_until_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/timed_mutex.hpp, строка 43 · prototype

```
bool boost::fibers::timed_mutex::try_lock_until_(std::chrono::steady_clock::time_point const & timeout_time)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 63](symbols-1640.md#sym-1639032) · [строка 68](symbols-1640.md#sym-1639033)

<a id="sym-1639026"></a>

## boost::fibers::timed_mutex::timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/timed_mutex.hpp, строка 46 · prototype

```
boost::fibers::timed_mutex::timed_mutex()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639027"></a>

## boost::fibers::timed_mutex::~timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/timed_mutex.hpp, строка 48 · function

```
boost::fibers::timed_mutex::~timed_mutex()
```

AST · строки 48–51

```
49 Вызывает BOOST_ASSERT( nullptr == owner_)
50 Вызывает BOOST_ASSERT( wait_queue_.empty() )
```

<a id="sym-1639028"></a>

## boost::fibers::timed_mutex::timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/timed_mutex.hpp, строка 53 · prototype

```
boost::fibers::timed_mutex::timed_mutex(timed_mutex const &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1639029"></a>

## boost::fibers::timed_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/timed_mutex.hpp, строка 54 · prototype

```
timed_mutex & boost::fibers::timed_mutex::operator =(timed_mutex const &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1639030"></a>

## boost::fibers::timed_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/timed_mutex.hpp, строка 56 · prototype

```
void boost::fibers::timed_mutex::lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639031"></a>

## boost::fibers::timed_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/timed_mutex.hpp, строка 58 · prototype

```
bool boost::fibers::timed_mutex::try_lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639032"></a>

## boost::fibers::timed_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/timed_mutex.hpp, строка 61 · function

```
bool boost::fibers::timed_mutex::try_lock_until(std::chrono::time_point<Clock,Duration> const & timeout_time_)
```

AST · строки 61–64

```
62 Объявляет — std::chrono::steady_clock::time_point timeout_time = detail::convert( timeout_time_);
63 Возвращает try_lock_until_( timeout_time)
```

<a id="sym-1639033"></a>

## boost::fibers::timed_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/timed_mutex.hpp, строка 67 · function

```
bool boost::fibers::timed_mutex::try_lock_for(std::chrono::duration<Rep,Period> const & timeout_duration)
```

AST · строки 67–69

```
68 Возвращает try_lock_until_( std::chrono::steady_clock::now() + timeout_duration)
```

<a id="sym-1639034"></a>

## boost::fibers::timed_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/timed_mutex.hpp, строка 71 · prototype

```
void boost::fibers::timed_mutex::unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639035"></a>

## boost::fibers::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/type.hpp, строка 54 · function

```
type boost::fibers::operator &(type l,type r)
```

AST · строки 54–57

```
55 Возвращает static_cast< type >( static_cast< unsigned int >( l) & static_cast< unsigned int >( r) )
```

<a id="sym-1639036"></a>

## boost::fibers::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/type.hpp, строка 61 · function

```
type boost::fibers::operator |(type l,type r)
```

AST · строки 61–64

```
62 Возвращает static_cast< type >( static_cast< unsigned int >( l) | static_cast< unsigned int >( r) )
```

<a id="sym-1639037"></a>

## boost::fibers::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/type.hpp, строка 68 · function

```
type boost::fibers::operator ^(type l,type r)
```

AST · строки 68–71

```
69 Возвращает static_cast< type >( static_cast< unsigned int >( l) ^ static_cast< unsigned int >( r) )
```

<a id="sym-1639038"></a>

## boost::fibers::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/type.hpp, строка 75 · function

```
type boost::fibers::operator ~(type l)
```

AST · строки 75–77

```
76 Возвращает static_cast< type >( ~static_cast< unsigned int >( l) )
```

<a id="sym-1639039"></a>

## boost::fibers::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/type.hpp, строка 81 · function

```
type & boost::fibers::operator &=(type & l,type r)
```

AST · строки 81–84

```
82 Записывает в l значение l & r
83 Возвращает l
```

<a id="sym-1639040"></a>

## boost::fibers::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/type.hpp, строка 88 · function

```
type & boost::fibers::operator |=(type & l,type r)
```

AST · строки 88–91

```
89 Записывает в l значение l | r
90 Возвращает l
```

<a id="sym-1639041"></a>

## boost::fibers::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/type.hpp, строка 95 · function

```
type & boost::fibers::operator ^=(type & l,type r)
```

AST · строки 95–98

```
96 Записывает в l значение l ^ r
97 Возвращает l
```

<a id="sym-1639042"></a>

## boost::fibers::unbuffered_channel::slot::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 47 · function

```
boost::fibers::unbuffered_channel::slot::slot(value_type const & value_,waker && w)
```

AST · строки 47–50

```
47 Инициализирует — : value{ value_ }, w{ std::move(w) }
49 Пустое тело функции.
```

<a id="sym-1639043"></a>

## boost::fibers::unbuffered_channel::slot::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 52 · function

```
boost::fibers::unbuffered_channel::slot::slot(value_type && value_,waker && w)
```

AST · строки 52–55

```
52 Инициализирует — : value{ std::move( value_) }, w{ std::move(w) }
54 Пустое тело функции.
```

<a id="sym-1639044"></a>

## boost::fibers::unbuffered_channel::is_empty_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 68 · function

```
bool boost::fibers::unbuffered_channel::is_empty_()
```

AST · строки 68–70

```
69 Возвращает nullptr == slot_.load( std::memory_order_acquire)
```

<a id="sym-1639045"></a>

## boost::fibers::unbuffered_channel::try_push_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 72 · function

```
bool boost::fibers::unbuffered_channel::try_push_(slot * own_slot)
```

AST · строки 72–83

```
73 Цикл — for (;;)
74   Объявляет — slot * s = slot_.load( std::memory_order_acquire);
75   Если ( nullptr == s)
76     Если ( ! slot_.compare_exchange_strong( s, own_slot, std::memory_order_acq_rel) )
77       Переходит к следующей итерации — continue;
79     Возвращает true
81   Возвращает false
```

<a id="sym-1639046"></a>

## boost::fibers::unbuffered_channel::try_pop_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 85 · function

```
slot * boost::fibers::unbuffered_channel::try_pop_()
```

AST · строки 85–95

```
86 Объявляет — slot * nil_slot = nullptr;
87 Цикл — for (;;)
88   Объявляет — slot * s = slot_.load( std::memory_order_acquire);
89   Если ( nullptr != s)
90     Если ( ! slot_.compare_exchange_strong( s, nil_slot, std::memory_order_acq_rel) )
91       Переходит к следующей итерации — continue;
93   Возвращает s
```

<a id="sym-1639047"></a>

## boost::fibers::unbuffered_channel::unbuffered_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 98 · prototype

```
boost::fibers::unbuffered_channel::unbuffered_channel()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639048"></a>

## boost::fibers::unbuffered_channel::~unbuffered_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 100 · function

```
boost::fibers::unbuffered_channel::~unbuffered_channel()
```

Передаёт управление close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–102

```
101 Вызывает close()
```

<a id="sym-1639049"></a>

## boost::fibers::unbuffered_channel::unbuffered_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 104 · prototype

```
boost::fibers::unbuffered_channel::unbuffered_channel(unbuffered_channel const &)
```

Явное объявление · строки 104–104

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1639050"></a>

## boost::fibers::unbuffered_channel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 105 · prototype

```
unbuffered_channel & boost::fibers::unbuffered_channel::operator =(unbuffered_channel const &)
```

Явное объявление · строки 105–105

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1639051"></a>

## boost::fibers::unbuffered_channel::is_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 107 · function

```
bool boost::fibers::unbuffered_channel::is_closed() const
```

Возвращает результат closed_.load с аргументами  std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–109

```
108 Возвращает closed_.load( std::memory_order_acquire)
```

<a id="sym-1639052"></a>

## boost::fibers::unbuffered_channel::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 111 · function

```
void boost::fibers::unbuffered_channel::close()
```

AST · строки 111–126

```
113 Если ( ! closed_.exchange( true, std::memory_order_acquire) )
115   Объявляет — slot * s = slot_.load( std::memory_order_acquire);
116   Если ( nullptr != s)
118     Вызывает s->w.wake()
120   Объявляет — detail::spinlock_lock lk1{ splk_producers_ };
121   Вызывает waiting_producers_.notify_all()
123   Объявляет — detail::spinlock_lock lk2{ splk_consumers_ };
124   Вызывает waiting_consumers_.notify_all()
```

<a id="sym-1639053"></a>

## boost::fibers::unbuffered_channel::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 128 · function

```
channel_op_status boost::fibers::unbuffered_channel::push(value_type const & value)
```

AST · строки 128–160

```
129 Объявляет — context * active_ctx = context::active();
130 Объявляет — slot s{ value, {} };
131 Цикл — for (;;)
132   Если ( BOOST_UNLIKELY( is_closed() ) )
133     Возвращает channel_op_status::closed
135   Записывает в s.w значение active_ctx->create_waker()
136   Если ( try_push_( & s) )
137     Объявляет — detail::spinlock_lock lk{ splk_consumers_ };
138     Вызывает waiting_consumers_.notify_one()
140     Вызывает active_ctx->suspend( lk)
142     Если ( BOOST_UNLIKELY( is_closed() ) )
144       Возвращает channel_op_status::closed
147     Возвращает channel_op_status::success
149   Объявляет — detail::spinlock_lock lk{ splk_producers_ };
150   Если ( BOOST_UNLIKELY( is_closed() ) )
151     Возвращает channel_op_status::closed
153   Если ( is_empty_() )
154     Переходит к следующей итерации — continue;
157   Вызывает waiting_producers_.suspend_and_wait( lk, active_ctx)
```

<a id="sym-1639054"></a>

## boost::fibers::unbuffered_channel::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 162 · function

```
channel_op_status boost::fibers::unbuffered_channel::push(value_type && value)
```

AST · строки 162–193

```
163 Объявляет — context * active_ctx = context::active();
164 Объявляет — slot s{ std::move( value), {} };
165 Цикл — for (;;)
166   Если ( BOOST_UNLIKELY( is_closed() ) )
167     Возвращает channel_op_status::closed
169   Записывает в s.w значение active_ctx->create_waker()
170   Если ( try_push_( & s) )
171     Объявляет — detail::spinlock_lock lk{ splk_consumers_ };
172     Вызывает waiting_consumers_.notify_one()
174     Вызывает active_ctx->suspend( lk)
176     Если ( BOOST_UNLIKELY( is_closed() ) )
178       Возвращает channel_op_status::closed
181     Возвращает channel_op_status::success
183   Объявляет — detail::spinlock_lock lk{ splk_producers_ };
184   Если ( BOOST_UNLIKELY( is_closed() ) )
185     Возвращает channel_op_status::closed
187   Если ( is_empty_() )
188     Переходит к следующей итерации — continue;
190   Вызывает waiting_producers_.suspend_and_wait( lk, active_ctx)
```

<a id="sym-1639055"></a>

## boost::fibers::unbuffered_channel::push_wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 196 · function

```
channel_op_status boost::fibers::unbuffered_channel::push_wait_for(value_type const & value,std::chrono::duration<Rep,Period> const & timeout_duration)
```

AST · строки 196–200

```
198 Возвращает push_wait_until( value, std::chrono::steady_clock::now() + timeout_duration)
```

<a id="sym-1639056"></a>

## boost::fibers::unbuffered_channel::push_wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 203 · function

```
channel_op_status boost::fibers::unbuffered_channel::push_wait_for(value_type && value,std::chrono::duration<Rep,Period> const & timeout_duration)
```

AST · строки 203–207

```
205 Возвращает push_wait_until( std::forward< value_type >( value), std::chrono::steady_clock::now() + timeout_duration)
```

<a id="sym-1639057"></a>

## boost::fibers::unbuffered_channel::push_wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 210 · function

```
channel_op_status boost::fibers::unbuffered_channel::push_wait_until(value_type const & value,std::chrono::time_point<Clock,Duration> const & timeout_time_)
```

AST · строки 210–253

```
212 Объявляет — context * active_ctx = context::active();
213 Объявляет — slot s{ value, {} };
214 Объявляет — std::chrono::steady_clock::time_point timeout_time = detail::convert( timeout_time_);
215 Цикл — for (;;)
216   Если ( BOOST_UNLIKELY( is_closed() ) )
217     Возвращает channel_op_status::closed
219   Записывает в s.w значение active_ctx->create_waker()
220   Если ( try_push_( & s) )
221     Объявляет — detail::spinlock_lock lk{ splk_consumers_ };
222     Вызывает waiting_consumers_.notify_one()
224     Если ( ! active_ctx->wait_until(timeout_time, lk, waker(s.w)))
226       Объявляет — slot * nil_slot = nullptr, * own_slot = & s;
227       Вызывает slot_.compare_exchange_strong( own_slot, nil_slot, std::memory_order_acq_rel)
229       Возвращает channel_op_status::timeout
232     Если ( BOOST_UNLIKELY( is_closed() ) )
234       Возвращает channel_op_status::closed
237     Возвращает channel_op_status::success
239   Объявляет — detail::spinlock_lock lk{ splk_producers_ };
240   Если ( BOOST_UNLIKELY( is_closed() ) )
241     Возвращает channel_op_status::closed
243   Если ( is_empty_() )
244     Переходит к следующей итерации — continue;
247   Если (! waiting_producers_.suspend_and_wait_until( lk, active_ctx, timeout_time))
249     Возвращает channel_op_status::timeout
```

<a id="sym-1639058"></a>

## boost::fibers::unbuffered_channel::push_wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 256 · function

```
channel_op_status boost::fibers::unbuffered_channel::push_wait_until(value_type && value,std::chrono::time_point<Clock,Duration> const & timeout_time_)
```

AST · строки 256–298

```
258 Объявляет — context * active_ctx = context::active();
259 Объявляет — slot s{ std::move( value), {} };
260 Объявляет — std::chrono::steady_clock::time_point timeout_time = detail::convert( timeout_time_);
261 Цикл — for (;;)
262   Если ( BOOST_UNLIKELY( is_closed() ) )
263     Возвращает channel_op_status::closed
265   Записывает в s.w значение active_ctx->create_waker()
266   Если ( try_push_( & s) )
267     Объявляет — detail::spinlock_lock lk{ splk_consumers_ };
268     Вызывает waiting_consumers_.notify_one()
270     Если ( ! active_ctx->wait_until(timeout_time, lk, waker(s.w)))
272       Объявляет — slot * nil_slot = nullptr, * own_slot = & s;
273       Вызывает slot_.compare_exchange_strong( own_slot, nil_slot, std::memory_order_acq_rel)
275       Возвращает channel_op_status::timeout
278     Если ( BOOST_UNLIKELY( is_closed() ) )
280       Возвращает channel_op_status::closed
283     Возвращает channel_op_status::success
285   Объявляет — detail::spinlock_lock lk{ splk_producers_ };
286   Если ( BOOST_UNLIKELY( is_closed() ) )
287     Возвращает channel_op_status::closed
289   Если ( is_empty_() )
290     Переходит к следующей итерации — continue;
292   Если (! waiting_producers_.suspend_and_wait_until( lk, active_ctx, timeout_time))
294     Возвращает channel_op_status::timeout
```

<a id="sym-1639059"></a>

## boost::fibers::unbuffered_channel::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 300 · function

```
channel_op_status boost::fibers::unbuffered_channel::pop(value_type & value)
```

AST · строки 300–324

```
301 Объявляет — context * active_ctx = context::active();
302 Объявляет — slot * s = nullptr;
303 Цикл — for (;;)
304   Если ( nullptr != ( s = try_pop_() ) )
306     Объявляет — detail::spinlock_lock lk{ splk_producers_ };
307     Вызывает waiting_producers_.notify_one()
309     Записывает в value значение std::move( s->value)
311     Вызывает s->w.wake()
312     Возвращает channel_op_status::success
314   Объявляет — detail::spinlock_lock lk{ splk_consumers_ };
315   Если ( BOOST_UNLIKELY( is_closed() ) )
316     Возвращает channel_op_status::closed
318   Если ( ! is_empty_() )
319     Переходит к следующей итерации — continue;
321   Вызывает waiting_consumers_.suspend_and_wait( lk, active_ctx)
```

<a id="sym-1639060"></a>

## boost::fibers::unbuffered_channel::value_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 326 · function

```
value_type boost::fibers::unbuffered_channel::value_pop()
```

AST · строки 326–353

```
327 Объявляет — context * active_ctx = context::active();
328 Объявляет — slot * s = nullptr;
329 Цикл — for (;;)
330   Если ( nullptr != ( s = try_pop_() ) )
332     Объявляет — detail::spinlock_lock lk{ splk_producers_ };
333     Вызывает waiting_producers_.notify_one()
336     Объявляет — value_type value = std::move( s->value);
338     Вызывает s->w.wake()
339     Возвращает std::move( value)
341   Объявляет — detail::spinlock_lock lk{ splk_consumers_ };
342   Если ( BOOST_UNLIKELY( is_closed() ) )
343     Выбрасывает исключение — throw fiber_error{ std::make_error_code( std::errc::operation_not_permitted), "boost fiber: channel is closed" };
347   Если ( ! is_empty_() )
348     Переходит к следующей итерации — continue;
350   Вызывает waiting_consumers_.suspend_and_wait( lk, active_ctx)
```

<a id="sym-1639061"></a>

## boost::fibers::unbuffered_channel::pop_wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 356 · function

```
channel_op_status boost::fibers::unbuffered_channel::pop_wait_for(value_type & value,std::chrono::duration<Rep,Period> const & timeout_duration)
```

AST · строки 356–360

```
358 Возвращает pop_wait_until( value, std::chrono::steady_clock::now() + timeout_duration)
```

<a id="sym-1639062"></a>

## boost::fibers::unbuffered_channel::pop_wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 363 · function

```
channel_op_status boost::fibers::unbuffered_channel::pop_wait_until(value_type & value,std::chrono::time_point<Clock,Duration> const & timeout_time_)
```

AST · строки 363–391

```
365 Объявляет — context * active_ctx = context::active();
366 Объявляет — slot * s = nullptr;
367 Объявляет — std::chrono::steady_clock::time_point timeout_time = detail::convert( timeout_time_);
368 Цикл — for (;;)
369   Если ( nullptr != ( s = try_pop_() ) )
371     Объявляет — detail::spinlock_lock lk{ splk_producers_ };
372     Вызывает waiting_producers_.notify_one()
375     Записывает в value значение std::move( s->value)
377     Вызывает s->w.wake()
378     Возвращает channel_op_status::success
380   Объявляет — detail::spinlock_lock lk{ splk_consumers_ };
381   Если ( BOOST_UNLIKELY( is_closed() ) )
382     Возвращает channel_op_status::closed
384   Если ( ! is_empty_() )
385     Переходит к следующей итерации — continue;
387   Если ( ! waiting_consumers_.suspend_and_wait_until( lk, active_ctx, timeout_time))
388     Возвращает channel_op_status::timeout
```

<a id="sym-1639063"></a>

## boost::fibers::unbuffered_channel::iterator::increment_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 400 · function

```
void boost::fibers::unbuffered_channel::iterator::increment_(bool initial=false)
```

AST · строки 400–410

```
401 Вызывает BOOST_ASSERT( nullptr != chan_)
402 Защищённый блок — try
403   Если ( ! initial)
404     Вызывает reinterpret_cast< value_type * >( std::addressof( storage_) )->~value_type()
406   Операция — ::new ( static_cast< void * >( std::addressof( storage_) ) ) value_type{ chan_->value_pop() }
407   Обработчик исключения — catch ( fiber_error const&)
408     Записывает в chan_ значение nullptr
```

<a id="sym-1639064"></a>

## boost::fibers::unbuffered_channel::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 421 · prototype

```
boost::fibers::unbuffered_channel::iterator::iterator()
```

Явное объявление · строки 421–421

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639065"></a>

## boost::fibers::unbuffered_channel::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 423 · function

```
boost::fibers::unbuffered_channel::iterator::iterator(unbuffered_channel<T> * chan)
```

AST · строки 423–426

```
423 Инициализирует — : chan_{ chan }
425 Вызывает increment_( true)
```

<a id="sym-1639066"></a>

## boost::fibers::unbuffered_channel::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 428 · function

```
boost::fibers::unbuffered_channel::iterator::iterator(iterator const & other)
```

AST · строки 428–430

```
428 Инициализирует — : chan_{ other.chan_ }
429 Пустое тело функции.
```

<a id="sym-1639067"></a>

## boost::fibers::unbuffered_channel::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 432 · function

```
iterator & boost::fibers::unbuffered_channel::iterator::operator =(iterator const & other)
```

Границы Ctags · строки 432–436

```
433 Если ( this == & other)
433   Возвращает * this
434 Записывает в chan_ значение other.chan_
435 Возвращает * this
```

<a id="sym-1639068"></a>

## boost::fibers::unbuffered_channel::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 438 · function

```
bool boost::fibers::unbuffered_channel::iterator::operator ==(iterator const & other) const
```

Результат определяет оператор == для левого операнда other.chan_ и правого операнда chan_.

AST · строки 438–440

```
439 Возвращает other.chan_ == chan_
```

<a id="sym-1639069"></a>

## boost::fibers::unbuffered_channel::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 442 · function

```
bool boost::fibers::unbuffered_channel::iterator::operator !=(iterator const & other) const
```

Результат определяет оператор != для левого операнда other.chan_ и правого операнда chan_.

AST · строки 442–444

```
443 Возвращает other.chan_ != chan_
```

<a id="sym-1639070"></a>

## boost::fibers::unbuffered_channel::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 446 · function

```
iterator & boost::fibers::unbuffered_channel::iterator::operator ++()
```

Границы Ctags · строки 446–450

```
447 Вызывает reinterpret_cast< value_type * >( std::addressof( storage_) )->~value_type()
448 Вызывает increment_()
449 Возвращает * this
```

<a id="sym-1639071"></a>

## boost::fibers::unbuffered_channel::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 452 · prototype

```
const iterator boost::fibers::unbuffered_channel::iterator::operator ++(int)
```

Явное объявление · строки 452–452

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1639072"></a>

## boost::fibers::unbuffered_channel::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 454 · function

```
reference_t boost::fibers::unbuffered_channel::iterator::operator *()
```

AST · строки 454–456

```
455 Возвращает * reinterpret_cast< value_type * >( std::addressof( storage_) )
```

<a id="sym-1639073"></a>

## boost::fibers::unbuffered_channel::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 458 · function

```
pointer_t boost::fibers::unbuffered_channel::iterator::operator ->()
```

AST · строки 458–460

```
459 Возвращает reinterpret_cast< value_type * >( std::addressof( storage_) )
```

<a id="sym-1639074"></a>

## boost::fibers::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 468 · function

```
unbuffered_channel<T>::iterator boost::fibers::begin(unbuffered_channel<T> & chan)
```

AST с фрагментами · строки 468–470

```
469 Возвращает typename unbuffered_channel< T >::iterator( & chan)
```

<a id="sym-1639075"></a>

## boost::fibers::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/unbuffered_channel.hpp, строка 474 · function

```
unbuffered_channel<T>::iterator boost::fibers::end(unbuffered_channel<T> &)
```

AST с фрагментами · строки 474–476

```
475 Возвращает typename unbuffered_channel< T >::iterator()
```

<a id="sym-1639076"></a>

## boost::fibers::waker::waker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/waker.hpp, строка 31 · prototype

```
boost::fibers::waker::waker()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639077"></a>

## boost::fibers::waker::waker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/waker.hpp, строка 33 · function

```
boost::fibers::waker::waker(context * ctx,const size_t epoch)
```

AST · строки 33–36

```
34 Инициализирует — : ctx_{ ctx } , epoch_{ epoch }
36 Пустое тело функции.
```

<a id="sym-1639078"></a>

## boost::fibers::waker::wake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/waker.hpp, строка 38 · prototype

```
bool boost::fibers::waker::wake() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639079"></a>

## boost::fibers::waker_with_hook::waker_with_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/waker.hpp, строка 44 · function

```
boost::fibers::waker_with_hook::waker_with_hook(waker && w)
```

AST · строки 44–46

```
45 Инициализирует — : waker{ std::move(w) }
46 Пустое тело функции.
```

<a id="sym-1639080"></a>

## boost::fibers::waker_with_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/waker.hpp, строка 48 · function

```
bool boost::fibers::waker_with_hook::is_linked() const
```

Возвращает результат waker_queue_hook_.is_linked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–50

```
49 Возвращает waker_queue_hook_.is_linked()
```

<a id="sym-1639081"></a>

## boost::fibers::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/waker.hpp, строка 53 · function

```
bool boost::fibers::operator ==(waker const & lhs,waker const & rhs)
```

AST · строки 53–55

```
54 Возвращает & lhs == & rhs
```

<a id="sym-1639082"></a>

## boost::fibers::wait_queue::suspend_and_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/waker.hpp, строка 76 · prototype

```
void boost::fibers::wait_queue::suspend_and_wait(detail::spinlock_lock &,context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639083"></a>

## boost::fibers::wait_queue::suspend_and_wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/waker.hpp, строка 77 · prototype

```
bool boost::fibers::wait_queue::suspend_and_wait_until(detail::spinlock_lock &,context *,std::chrono::steady_clock::time_point const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639084"></a>

## boost::fibers::wait_queue::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/waker.hpp, строка 80 · prototype

```
void boost::fibers::wait_queue::notify_one()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639085"></a>

## boost::fibers::wait_queue::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/waker.hpp, строка 81 · prototype

```
void boost::fibers::wait_queue::notify_all()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639086"></a>

## boost::fibers::wait_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/waker.hpp, строка 83 · prototype

```
bool boost::fibers::wait_queue::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639087"></a>

## boost::filesystem::fopen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/cstdio.hpp, строка 32 · function

```
std::FILE * boost::filesystem::fopen(filesystem::path const & p,const char * mode)
```

AST · строки 32–71

```
34 Ветка препроцессора — #if defined(__CYGWIN__) || (defined(__MINGW32__) && !defined(__MINGW64_VERSION_MAJOR) && defined(__STRICT_ANSI__))
36   Возвращает std::fopen(p.string().c_str(), mode)
37   Ветка препроцессора — #else
39     Объявляет — struct small_array { wchar_t buf[128u]; wchar_t* p; small_array() noexcept : p(buf) {} ~small_array() noexcept { if (BOOST_UNLIKELY(p != buf)) std::free(p); } } wmode;
52     Объявляет — std::size_t wmode_len = std::mbstowcs(wmode.p, mode, sizeof(wmode.buf) / sizeof(wchar_t));
53     Если (BOOST_UNLIKELY(wmode_len >= (sizeof(wmode.buf) / sizeof(wchar_t))))
55       Записывает в wmode_len значение std::mbstowcs(nullptr, mode, 0u)
57       Если (BOOST_UNLIKELY(wmode_len >= (static_cast< std::size_t >(-1) / sizeof(wchar_t))))
58         Возвращает nullptr
60       Записывает в wmode.p значение static_cast< wchar_t* >(std::malloc((wmode_len + 1u) * sizeof(wchar_t)))
61       Если (BOOST_UNLIKELY(!wmode.p))
62         Возвращает nullptr
64       Объявляет — std::size_t wmode_len2 = std::mbstowcs(wmode.p, mode, wmode_len + 1u);
65       Если (BOOST_UNLIKELY(wmode_len2 > wmode_len))
66         Возвращает nullptr
69     Возвращает ::_wfopen(p.c_str(), wmode.p)
```

<a id="sym-1639088"></a>

## boost::filesystem::codecvt_error_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 50 · prototype

```
BOOST_FILESYSTEM_DECL system::error_category const & boost::filesystem::codecvt_error_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639089"></a>

## boost::filesystem::detail::path_traits::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 405 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_traits::convert(const char * from,const char * from_end,std::wstring & to,const codecvt_type * cvt=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639090"></a>

## boost::filesystem::detail::path_traits::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 409 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_traits::convert(const wchar_t * from,const wchar_t * from_end,std::string & to,const codecvt_type * cvt=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639091"></a>

## boost::filesystem::detail::path_traits::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 415 · prototype

```
Callback::result_type boost::filesystem::detail::path_traits::dispatch(Source const & source,Callback cb,const codecvt_type * cvt=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639092"></a>

## boost::filesystem::detail::path_traits::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 418 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch(const char * source,Callback cb,const codecvt_type * cvt,ntcts_type_tag)
```

AST · строки 418–421

```
420 Возвращает cb(source, source + std::strlen(source), cvt)
```

<a id="sym-1639093"></a>

## boost::filesystem::detail::path_traits::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 424 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch(const wchar_t * source,Callback cb,const codecvt_type * cvt,ntcts_type_tag)
```

AST · строки 424–427

```
426 Возвращает cb(source, source + std::wcslen(source), cvt)
```

<a id="sym-1639094"></a>

## boost::filesystem::detail::path_traits::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 430 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch(Source const & source,Callback cb,const codecvt_type * cvt,string_class_tag)
```

AST · строки 430–433

```
432 Возвращает cb(source.data(), source.data() + source.size(), cvt)
```

<a id="sym-1639095"></a>

## boost::filesystem::detail::path_traits::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 436 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch(Source const & source,Callback cb,const codecvt_type * cvt,range_type_tag)
```

AST · строки 436–440

```
438 Объявляет — std::basic_string< typename Source::value_type > src(source.begin(), source.end());
439 Возвращает cb(src.data(), src.data() + src.size(), cvt)
```

<a id="sym-1639096"></a>

## boost::filesystem::detail::path_traits::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 445 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch(std::vector<char> const & source,Callback cb,const codecvt_type * cvt,range_type_tag)
```

AST · строки 445–454

```
447 Объявляет — const char* data = nullptr, *data_end = nullptr;
448 Если (!source.empty())
450   Записывает в data значение &source[0]
451   Записывает в data_end значение data + source.size()
453 Возвращает cb(data, data_end, cvt)
```

<a id="sym-1639097"></a>

## boost::filesystem::detail::path_traits::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 457 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch(std::vector<wchar_t> const & source,Callback cb,const codecvt_type * cvt,range_type_tag)
```

AST · строки 457–466

```
459 Объявляет — const wchar_t* data = nullptr, *data_end = nullptr;
460 Если (!source.empty())
462   Записывает в data значение &source[0]
463   Записывает в data_end значение data + source.size()
465 Возвращает cb(data, data_end, cvt)
```

<a id="sym-1639098"></a>

## boost::filesystem::detail::path_traits::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 472 · prototype

```
Callback::result_type boost::filesystem::detail::path_traits::dispatch(directory_entry const & de,Callback cb,const codecvt_type * cvt,directory_entry_tag)
```

Комментарий исходника

```
Defined in directory.hpp to avoid circular header dependencies
```

<a id="sym-1639099"></a>

## boost::filesystem::detail::path_traits::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 475 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch(Source const & source,Callback cb,const codecvt_type * cvt)
```

AST с фрагментами · строки 475–479

```
477 Возвращает path_traits::dispatch(source, cb, cvt, typename path_traits::path_source_traits< typename std::remove_cv< Source >::type >::tag_type())
```

<a id="sym-1639100"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 489 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639101"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 490 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible(const wchar_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639102"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 491 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible(std::string const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639103"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 492 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible(std::wstring const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639104"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 493 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible(boost::container::basic_string<char,std::char_traits<char>,void> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639105"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 494 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible(boost::container::basic_string<wchar_t,std::char_traits<wchar_t>,void> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639106"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 496 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible(std::string_view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639107"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 497 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible(std::wstring_view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639108"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 499 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible(boost::basic_string_view<char,std::char_traits<char>> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639109"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 500 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible(boost::basic_string_view<wchar_t,std::char_traits<wchar_t>> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639110"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 501 · prototype

```
no_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible(std::nullptr_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639111"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 502 · prototype

```
no_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_impl::check_convertible(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639112"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 544 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_std_string_view_impl::check_convertible(std::string_view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639113"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 545 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_std_string_view_impl::check_convertible(std::wstring_view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639114"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 546 · prototype

```
no_type boost::filesystem::detail::path_traits::is_convertible_to_std_string_view_impl::check_convertible(std::nullptr_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639115"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 547 · prototype

```
no_type boost::filesystem::detail::path_traits::is_convertible_to_std_string_view_impl::check_convertible(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639116"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 562 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639117"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 563 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible(const wchar_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639118"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 564 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible(std::string const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639119"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 565 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible(std::wstring const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639120"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 566 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible(boost::container::basic_string<char,std::char_traits<char>,void> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639121"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 567 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible(boost::container::basic_string<wchar_t,std::char_traits<wchar_t>,void> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639122"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 568 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible(boost::basic_string_view<char,std::char_traits<char>> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639123"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 569 · prototype

```
yes_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible(boost::basic_string_view<wchar_t,std::char_traits<wchar_t>> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639124"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 570 · prototype

```
no_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible(std::nullptr_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639125"></a>

## boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 571 · prototype

```
no_type boost::filesystem::detail::path_traits::is_convertible_to_path_source_non_std_string_view_impl::check_convertible(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639126"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 616 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch_convertible_impl(const char * source,Callback cb,const codecvt_type * cvt)
```

AST · строки 616–620

```
618 Операция — typedef typename path_traits::make_dependent< const char*, Source >::type source_t;
619 Возвращает path_traits::dispatch(static_cast< source_t >(source), cb, cvt)
```

<a id="sym-1639127"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 623 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch_convertible_impl(const wchar_t * source,Callback cb,const codecvt_type * cvt)
```

AST · строки 623–627

```
625 Операция — typedef typename path_traits::make_dependent< const wchar_t*, Source >::type source_t;
626 Возвращает path_traits::dispatch(static_cast< source_t >(source), cb, cvt)
```

<a id="sym-1639128"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 630 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch_convertible_impl(std::string const & source,Callback cb,const codecvt_type * cvt)
```

AST · строки 630–634

```
632 Операция — typedef typename path_traits::make_dependent< std::string, Source >::type source_t;
633 Возвращает path_traits::dispatch(static_cast< source_t const& >(source), cb, cvt)
```

<a id="sym-1639129"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 637 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch_convertible_impl(std::wstring const & source,Callback cb,const codecvt_type * cvt)
```

AST · строки 637–641

```
639 Операция — typedef typename path_traits::make_dependent< std::wstring, Source >::type source_t;
640 Возвращает path_traits::dispatch(static_cast< source_t const& >(source), cb, cvt)
```

<a id="sym-1639130"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 644 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch_convertible_impl(boost::container::basic_string<char,std::char_traits<char>,void> const & source,Callback cb,const codecvt_type * cvt)
```

AST · строки 644–653

```
651 Операция — typedef typename path_traits::make_dependent< boost::container::basic_string< char, std::char_traits< char >, void >, Source >::type source_t;
652 Возвращает path_traits::dispatch(static_cast< source_t const& >(source), cb, cvt)
```

<a id="sym-1639131"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 656 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch_convertible_impl(boost::container::basic_string<wchar_t,std::char_traits<wchar_t>,void> const & source,Callback cb,const codecvt_type * cvt)
```

AST · строки 656–665

```
663 Операция — typedef typename path_traits::make_dependent< boost::container::basic_string< wchar_t, std::char_traits< wchar_t >, void >, Source >::type source_t;
664 Возвращает path_traits::dispatch(static_cast< source_t const& >(source), cb, cvt)
```

<a id="sym-1639132"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 668 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch_convertible_impl(boost::basic_string_view<char,std::char_traits<char>> const & source,Callback cb,const codecvt_type * cvt)
```

AST · строки 668–677

```
675 Операция — typedef typename path_traits::make_dependent< boost::basic_string_view< char, std::char_traits< char > >, Source >::type source_t;
676 Возвращает path_traits::dispatch(static_cast< source_t const& >(source), cb, cvt)
```

<a id="sym-1639133"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 680 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch_convertible_impl(boost::basic_string_view<wchar_t,std::char_traits<wchar_t>> const & source,Callback cb,const codecvt_type * cvt)
```

AST · строки 680–689

```
687 Операция — typedef typename path_traits::make_dependent< boost::basic_string_view< wchar_t, std::char_traits< wchar_t > >, Source >::type source_t;
688 Возвращает path_traits::dispatch(static_cast< source_t const& >(source), cb, cvt)
```

<a id="sym-1639134"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 696 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch_convertible_impl(std::string_view const & source,Callback cb,const codecvt_type * cvt)
```

AST · строки 696–700

```
698 Операция — typedef typename path_traits::make_dependent< std::string_view, Source >::type source_t;
699 Возвращает path_traits::dispatch(static_cast< source_t const& >(source), cb, cvt)
```

<a id="sym-1639135"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 703 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch_convertible_impl(std::wstring_view const & source,Callback cb,const codecvt_type * cvt)
```

AST · строки 703–707

```
705 Операция — typedef typename path_traits::make_dependent< std::wstring_view, Source >::type source_t;
706 Возвращает path_traits::dispatch(static_cast< source_t const& >(source), cb, cvt)
```

<a id="sym-1639136"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 712 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch_convertible(Source const & source,Callback cb,const codecvt_type * cvt=nullptr)
```

AST · строки 712–716

```
714 Операция — typedef typename std::remove_cv< Source >::type source_t;
715 Возвращает path_traits::dispatch_convertible_impl< source_t >(source, cb, cvt)
```

<a id="sym-1639137"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible_sv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 721 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch_convertible_sv_impl(std::string_view const & source,Callback cb,const codecvt_type * cvt)
```

AST · строки 721–725

```
723 Операция — typedef typename path_traits::make_dependent< std::string_view, Source >::type source_t;
724 Возвращает path_traits::dispatch(static_cast< source_t const& >(source), cb, cvt)
```

<a id="sym-1639138"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible_sv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 728 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch_convertible_sv_impl(std::wstring_view const & source,Callback cb,const codecvt_type * cvt)
```

AST · строки 728–732

```
730 Операция — typedef typename path_traits::make_dependent< std::wstring_view, Source >::type source_t;
731 Возвращает path_traits::dispatch(static_cast< source_t const& >(source), cb, cvt)
```

<a id="sym-1639139"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 738 · function

```
BOOST_FORCEINLINE typename std::enable_if<!check_is_convertible_to_std_string_view<typename std::remove_cv<Source>::type>::value,typename Callback::result_type>::type boost::filesystem::detail::path_traits::dispatch_convertible(Source const & source,Callback cb,const codecvt_type * cvt=nullptr)
```

AST · строки 738–742

```
740 Операция — typedef typename std::remove_cv< Source >::type source_t;
741 Возвращает path_traits::dispatch_convertible_impl< source_t >(source, cb, cvt)
```

<a id="sym-1639140"></a>

## boost::filesystem::detail::path_traits::dispatch_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/detail/path_traits.hpp, строка 748 · function

```
BOOST_FORCEINLINE typename std::enable_if<check_is_convertible_to_std_string_view<typename std::remove_cv<Source>::type>::value,typename Callback::result_type>::type boost::filesystem::detail::path_traits::dispatch_convertible(Source const & source,Callback cb,const codecvt_type * cvt=nullptr)
```

AST · строки 748–752

```
750 Операция — typedef typename std::remove_cv< Source >::type source_t;
751 Возвращает path_traits::dispatch_convertible_sv_impl< source_t >(source, cb, cvt)
```

<a id="sym-1639141"></a>

## boost::filesystem::detail::directory_iterator_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 64 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::directory_iterator_construct(directory_iterator & it,path const & p,directory_options opts,directory_iterator_params * params,system::error_code * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639142"></a>

## boost::filesystem::detail::directory_iterator_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 65 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::directory_iterator_increment(directory_iterator & it,system::error_code * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639143"></a>

## boost::filesystem::detail::recursive_directory_iterator_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 69 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::recursive_directory_iterator_construct(recursive_directory_iterator & it,path const & dir_path,directory_options opts,system::error_code * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639144"></a>

## boost::filesystem::detail::recursive_directory_iterator_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 70 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::recursive_directory_iterator_increment(recursive_directory_iterator & it,system::error_code * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639145"></a>

## boost::filesystem::detail::recursive_directory_iterator_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 71 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::recursive_directory_iterator_pop(recursive_directory_iterator & it,system::error_code * ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639146"></a>

## boost::filesystem::directory_entry::directory_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 95 · function

```
boost::filesystem::directory_entry::directory_entry()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1639147"></a>

## boost::filesystem::directory_entry::directory_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 97 · prototype

```
boost::filesystem::directory_entry::directory_entry(boost::filesystem::path const & p)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639206)

<a id="sym-1639148"></a>

## boost::filesystem::directory_entry::directory_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 100 · function

```
boost::filesystem::directory_entry::directory_entry(boost::filesystem::path const & p,system::error_code & ec)
```

AST · строки 100–106

```
100 Инициализирует — : m_path(p)
103 Вызывает refresh_impl(&ec)
104 Если (ec)
105   Вызывает m_path.clear()
```

<a id="sym-1639149"></a>

## boost::filesystem::directory_entry::directory_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 108 · function

```
boost::filesystem::directory_entry::directory_entry(boost::filesystem::path const & p,file_status st,file_status symlink_st=file_status ())
```

AST · строки 108–111

```
108 Инициализирует — : m_path(p), m_status(st), m_symlink_status(symlink_st)
110 Пустое тело функции.
```

<a id="sym-1639150"></a>

## boost::filesystem::directory_entry::directory_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 114 · function

```
boost::filesystem::directory_entry::directory_entry(directory_entry const & rhs)
```

AST · строки 114–117

```
114 Инициализирует — : m_path(rhs.m_path), m_status(rhs.m_status), m_symlink_status(rhs.m_symlink_status)
116 Пустое тело функции.
```

<a id="sym-1639151"></a>

## boost::filesystem::directory_entry::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 119 · function

```
directory_entry & boost::filesystem::directory_entry::operator =(directory_entry const & rhs)
```

Границы Ctags · строки 119–125

```
121 Записывает в m_path значение rhs.m_path
122 Записывает в m_status значение rhs.m_status
123 Записывает в m_symlink_status значение rhs.m_symlink_status
124 Возвращает *this
```

<a id="sym-1639152"></a>

## boost::filesystem::directory_entry::directory_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 127 · function

```
boost::filesystem::directory_entry::directory_entry(directory_entry && rhs)
```

AST · строки 127–132

```
127 Инициализирует — : m_path(static_cast< boost::filesystem::path&& >(rhs.m_path)), m_status(static_cast< file_status&& >(rhs.m_status)), m_symlink_status(static_cast< file_status&& >(rhs.m_symlink_status))
131 Пустое тело функции.
```

<a id="sym-1639153"></a>

## boost::filesystem::directory_entry::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 134 · function

```
directory_entry & boost::filesystem::directory_entry::operator =(directory_entry && rhs)
```

Границы Ctags · строки 134–140

```
136 Записывает в m_path значение static_cast< boost::filesystem::path&& >(rhs.m_path)
137 Записывает в m_status значение static_cast< file_status&& >(rhs.m_status)
138 Записывает в m_symlink_status значение static_cast< file_status&& >(rhs.m_symlink_status)
139 Возвращает *this
```

<a id="sym-1639154"></a>

## boost::filesystem::directory_entry::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 142 · prototype

```
void boost::filesystem::directory_entry::assign(boost::filesystem::path && p)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639207)

<a id="sym-1639155"></a>

## boost::filesystem::directory_entry::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 145 · function

```
void boost::filesystem::directory_entry::assign(boost::filesystem::path && p,system::error_code & ec)
```

AST · строки 145–149

```
147 Записывает в m_path значение static_cast< boost::filesystem::path&& >(p)
148 Вызывает refresh_impl(&ec)
```

<a id="sym-1639156"></a>

## boost::filesystem::directory_entry::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 151 · function

```
void boost::filesystem::directory_entry::assign(boost::filesystem::path && p,file_status st,file_status symlink_st=file_status ())
```

AST · строки 151–154

```
153 Вызывает assign_with_status(static_cast< boost::filesystem::path&& >(p), st, symlink_st)
```

<a id="sym-1639157"></a>

## boost::filesystem::directory_entry::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 157 · prototype

```
void boost::filesystem::directory_entry::assign(boost::filesystem::path const & p)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639208)

<a id="sym-1639158"></a>

## boost::filesystem::directory_entry::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 160 · function

```
void boost::filesystem::directory_entry::assign(boost::filesystem::path const & p,system::error_code & ec)
```

AST · строки 160–164

```
162 Записывает в m_path значение p
163 Вызывает refresh_impl(&ec)
```

<a id="sym-1639159"></a>

## boost::filesystem::directory_entry::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 166 · function

```
void boost::filesystem::directory_entry::assign(boost::filesystem::path const & p,file_status st,file_status symlink_st=file_status ())
```

Передаёт управление assign_with_status с аргументами p, st, symlink_st. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает assign_with_status(p, st, symlink_st)
```

<a id="sym-1639160"></a>

## boost::filesystem::directory_entry::replace_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 172 · prototype

```
void boost::filesystem::directory_entry::replace_filename(boost::filesystem::path const & p)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639209)

<a id="sym-1639161"></a>

## boost::filesystem::directory_entry::replace_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 175 · function

```
void boost::filesystem::directory_entry::replace_filename(boost::filesystem::path const & p,system::error_code & ec)
```

AST · строки 175–179

```
177 Вызывает m_path.replace_filename(p)
178 Вызывает refresh_impl(&ec)
```

<a id="sym-1639162"></a>

## boost::filesystem::directory_entry::replace_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 181 · function

```
void boost::filesystem::directory_entry::replace_filename(boost::filesystem::path const & p,file_status st,file_status symlink_st=file_status ())
```

Передаёт управление replace_filename_with_status с аргументами p, st, symlink_st. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает replace_filename_with_status(p, st, symlink_st)
```

<a id="sym-1639163"></a>

## boost::filesystem::directory_entry::replace_leaf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 187 · function

```
BOOST_FILESYSTEM_DETAIL_DEPRECATED ("Use directory_entry::replace_filename() instead")void boost::filesystem::directory_entry::replace_leaf(boost::filesystem::path const & p,file_status st,file_status symlink_st)
```

Передаёт управление replace_filename_with_status с аргументами p, st, symlink_st. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает replace_filename_with_status(p, st, symlink_st)
```

<a id="sym-1639164"></a>

## boost::filesystem::directory_entry::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 193 · function

```
boost::filesystem::path const & boost::filesystem::directory_entry::path() const
```

Границы Ctags · строки 193–193

```
193 Возвращает m_path
```

<a id="sym-1639165"></a>

## boost::filesystem::directory_entry::operator boost::filesystem::path const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 194 · function

```
boost::filesystem::directory_entry::operator boost::filesystem::path const&() const
```

Границы Ctags · строки 194–194

```
194 Возвращает m_path
```

<a id="sym-1639166"></a>

## boost::filesystem::directory_entry::refresh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 196 · function

```
void boost::filesystem::directory_entry::refresh()
```

Передаёт управление refresh_impl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–196

```
196 Вызывает refresh_impl()
```

<a id="sym-1639167"></a>

## boost::filesystem::directory_entry::refresh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 197 · function

```
void boost::filesystem::directory_entry::refresh(system::error_code & ec)
```

Передаёт управление refresh_impl с аргументами &ec. Сам вызов записан как отдельная инструкция.

AST · строки 197–197

```
197 Вызывает refresh_impl(&ec)
```

<a id="sym-1639168"></a>

## boost::filesystem::directory_entry::status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 199 · function

```
file_status boost::filesystem::directory_entry::status() const
```

AST · строки 199–204

```
201 Если (!filesystem::status_known(m_status))
202   Вызывает refresh_impl()
203 Возвращает m_status
```

<a id="sym-1639169"></a>

## boost::filesystem::directory_entry::status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 206 · function

```
file_status boost::filesystem::directory_entry::status(system::error_code & ec) const
```

AST · строки 206–213

```
208 Вызывает ec.clear()
210 Если (!filesystem::status_known(m_status))
211   Вызывает refresh_impl(&ec)
212 Возвращает m_status
```

<a id="sym-1639170"></a>

## boost::filesystem::directory_entry::symlink_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 215 · function

```
file_status boost::filesystem::directory_entry::symlink_status() const
```

AST · строки 215–220

```
217 Если (!filesystem::status_known(m_symlink_status))
218   Вызывает refresh_impl()
219 Возвращает m_symlink_status
```

<a id="sym-1639171"></a>

## boost::filesystem::directory_entry::symlink_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 222 · function

```
file_status boost::filesystem::directory_entry::symlink_status(system::error_code & ec) const
```

AST · строки 222–229

```
224 Вызывает ec.clear()
226 Если (!filesystem::status_known(m_symlink_status))
227   Вызывает refresh_impl(&ec)
228 Возвращает m_symlink_status
```

<a id="sym-1639172"></a>

## boost::filesystem::directory_entry::file_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 231 · function

```
filesystem::file_type boost::filesystem::directory_entry::file_type() const
```

AST · строки 231–236

```
233 Если (!filesystem::type_present(m_status))
234   Вызывает refresh_impl()
235 Возвращает m_status.type()
```

<a id="sym-1639173"></a>

## boost::filesystem::directory_entry::file_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 238 · function

```
filesystem::file_type boost::filesystem::directory_entry::file_type(system::error_code & ec) const
```

AST · строки 238–245

```
240 Вызывает ec.clear()
242 Если (!filesystem::type_present(m_status))
243   Вызывает refresh_impl(&ec)
244 Возвращает m_status.type()
```

<a id="sym-1639174"></a>

## boost::filesystem::directory_entry::symlink_file_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 247 · function

```
filesystem::file_type boost::filesystem::directory_entry::symlink_file_type() const
```

AST · строки 247–252

```
249 Если (!filesystem::type_present(m_symlink_status))
250   Вызывает refresh_impl()
251 Возвращает m_symlink_status.type()
```

<a id="sym-1639175"></a>

## boost::filesystem::directory_entry::symlink_file_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 254 · function

```
filesystem::file_type boost::filesystem::directory_entry::symlink_file_type(system::error_code & ec) const
```

AST · строки 254–261

```
256 Вызывает ec.clear()
258 Если (!filesystem::type_present(m_symlink_status))
259   Вызывает refresh_impl(&ec)
260 Возвращает m_symlink_status.type()
```

<a id="sym-1639176"></a>

## boost::filesystem::directory_entry::exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 263 · function

```
bool boost::filesystem::directory_entry::exists() const
```

AST · строки 263–267

```
265 Объявляет — filesystem::file_type ft = this->file_type();
266 Возвращает ft != filesystem::status_error && ft != filesystem::file_not_found
```

<a id="sym-1639177"></a>

## boost::filesystem::directory_entry::exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 269 · function

```
bool boost::filesystem::directory_entry::exists(system::error_code & ec) const
```

AST · строки 269–273

```
271 Объявляет — filesystem::file_type ft = this->file_type(ec);
272 Возвращает ft != filesystem::status_error && ft != filesystem::file_not_found
```

<a id="sym-1639178"></a>

## boost::filesystem::directory_entry::is_regular_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 275 · function

```
bool boost::filesystem::directory_entry::is_regular_file() const
```

AST · строки 275–278

```
277 Возвращает this->file_type() == filesystem::regular_file
```

<a id="sym-1639179"></a>

## boost::filesystem::directory_entry::is_regular_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 280 · function

```
bool boost::filesystem::directory_entry::is_regular_file(system::error_code & ec) const
```

AST · строки 280–283

```
282 Возвращает this->file_type(ec) == filesystem::regular_file
```

<a id="sym-1639180"></a>

## boost::filesystem::directory_entry::is_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 285 · function

```
bool boost::filesystem::directory_entry::is_directory() const
```

AST · строки 285–288

```
287 Возвращает this->file_type() == filesystem::directory_file
```

<a id="sym-1639181"></a>

## boost::filesystem::directory_entry::is_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 290 · function

```
bool boost::filesystem::directory_entry::is_directory(system::error_code & ec) const
```

AST · строки 290–293

```
292 Возвращает this->file_type(ec) == filesystem::directory_file
```

<a id="sym-1639182"></a>

## boost::filesystem::directory_entry::is_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 295 · function

```
bool boost::filesystem::directory_entry::is_symlink() const
```

AST · строки 295–298

```
297 Возвращает this->symlink_file_type() == filesystem::symlink_file
```

<a id="sym-1639183"></a>

## boost::filesystem::directory_entry::is_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 300 · function

```
bool boost::filesystem::directory_entry::is_symlink(system::error_code & ec) const
```

AST · строки 300–303

```
302 Возвращает this->symlink_file_type(ec) == filesystem::symlink_file
```

<a id="sym-1639184"></a>

## boost::filesystem::directory_entry::is_block_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 305 · function

```
bool boost::filesystem::directory_entry::is_block_file() const
```

AST · строки 305–308

```
307 Возвращает this->file_type() == filesystem::block_file
```

<a id="sym-1639185"></a>

## boost::filesystem::directory_entry::is_block_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 310 · function

```
bool boost::filesystem::directory_entry::is_block_file(system::error_code & ec) const
```

AST · строки 310–313

```
312 Возвращает this->file_type(ec) == filesystem::block_file
```

<a id="sym-1639186"></a>

## boost::filesystem::directory_entry::is_character_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 315 · function

```
bool boost::filesystem::directory_entry::is_character_file() const
```

AST · строки 315–318

```
317 Возвращает this->file_type() == filesystem::character_file
```

<a id="sym-1639187"></a>

## boost::filesystem::directory_entry::is_character_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 320 · function

```
bool boost::filesystem::directory_entry::is_character_file(system::error_code & ec) const
```

AST · строки 320–323

```
322 Возвращает this->file_type(ec) == filesystem::character_file
```

<a id="sym-1639188"></a>

## boost::filesystem::directory_entry::is_fifo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 325 · function

```
bool boost::filesystem::directory_entry::is_fifo() const
```

AST · строки 325–328

```
327 Возвращает this->file_type() == filesystem::fifo_file
```

<a id="sym-1639189"></a>

## boost::filesystem::directory_entry::is_fifo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 330 · function

```
bool boost::filesystem::directory_entry::is_fifo(system::error_code & ec) const
```

AST · строки 330–333

```
332 Возвращает this->file_type(ec) == filesystem::fifo_file
```

<a id="sym-1639190"></a>

## boost::filesystem::directory_entry::is_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 335 · function

```
bool boost::filesystem::directory_entry::is_socket() const
```

AST · строки 335–338

```
337 Возвращает this->file_type() == filesystem::socket_file
```

<a id="sym-1639191"></a>

## boost::filesystem::directory_entry::is_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 340 · function

```
bool boost::filesystem::directory_entry::is_socket(system::error_code & ec) const
```

AST · строки 340–343

```
342 Возвращает this->file_type(ec) == filesystem::socket_file
```

<a id="sym-1639192"></a>

## boost::filesystem::directory_entry::is_reparse_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 345 · function

```
bool boost::filesystem::directory_entry::is_reparse_file() const
```

AST · строки 345–348

```
347 Возвращает this->symlink_file_type() == filesystem::reparse_file
```

<a id="sym-1639193"></a>

## boost::filesystem::directory_entry::is_reparse_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 350 · function

```
bool boost::filesystem::directory_entry::is_reparse_file(system::error_code & ec) const
```

AST · строки 350–353

```
352 Возвращает this->symlink_file_type(ec) == filesystem::reparse_file
```

<a id="sym-1639194"></a>

## boost::filesystem::directory_entry::is_other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 355 · function

```
bool boost::filesystem::directory_entry::is_other() const
```

AST · строки 355–360

```
357 Объявляет — filesystem::file_type ft = this->file_type();
358 Возвращает ft != filesystem::status_error && ft != filesystem::file_not_found && ft != filesystem::regular_file && ft != filesystem::directory_file
```

<a id="sym-1639195"></a>

## boost::filesystem::directory_entry::is_other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 362 · function

```
bool boost::filesystem::directory_entry::is_other(system::error_code & ec) const
```

AST · строки 362–367

```
364 Объявляет — filesystem::file_type ft = this->file_type(ec);
365 Возвращает ft != filesystem::status_error && ft != filesystem::file_not_found && ft != filesystem::regular_file && ft != filesystem::directory_file
```

<a id="sym-1639196"></a>

## boost::filesystem::directory_entry::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 369 · function

```
bool boost::filesystem::directory_entry::operator ==(directory_entry const & rhs) const
```

Результат определяет оператор == для левого операнда m_path и правого операнда rhs.m_path.

AST · строки 369–369

```
369 Возвращает m_path == rhs.m_path
```

<a id="sym-1639197"></a>

## boost::filesystem::directory_entry::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 370 · function

```
bool boost::filesystem::directory_entry::operator !=(directory_entry const & rhs) const
```

Результат определяет оператор != для левого операнда m_path и правого операнда rhs.m_path.

AST · строки 370–370

```
370 Возвращает m_path != rhs.m_path
```

<a id="sym-1639198"></a>

## boost::filesystem::directory_entry::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 371 · function

```
bool boost::filesystem::directory_entry::operator <(directory_entry const & rhs) const
```

Результат определяет оператор < для левого операнда m_path и правого операнда rhs.m_path.

AST · строки 371–371

```
371 Возвращает m_path < rhs.m_path
```

<a id="sym-1639199"></a>

## boost::filesystem::directory_entry::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 372 · function

```
bool boost::filesystem::directory_entry::operator <=(directory_entry const & rhs) const
```

Результат определяет оператор <= для левого операнда m_path и правого операнда rhs.m_path.

AST · строки 372–372

```
372 Возвращает m_path <= rhs.m_path
```

<a id="sym-1639200"></a>

## boost::filesystem::directory_entry::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 373 · function

```
bool boost::filesystem::directory_entry::operator >(directory_entry const & rhs) const
```

Результат определяет оператор > для левого операнда m_path и правого операнда rhs.m_path.

AST · строки 373–373

```
373 Возвращает m_path > rhs.m_path
```

<a id="sym-1639201"></a>

## boost::filesystem::directory_entry::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 374 · function

```
bool boost::filesystem::directory_entry::operator >=(directory_entry const & rhs) const
```

Результат определяет оператор >= для левого операнда m_path и правого операнда rhs.m_path.

AST · строки 374–374

```
374 Возвращает m_path >= rhs.m_path
```

<a id="sym-1639202"></a>

## boost::filesystem::directory_entry::refresh_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 377 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::directory_entry::refresh_impl(system::error_code * ec=nullptr) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 103](symbols-1640.md#sym-1639148) · [строка 148](symbols-1640.md#sym-1639155) · [строка 163](symbols-1640.md#sym-1639158) · [строка 178](symbols-1640.md#sym-1639161)

<a id="sym-1639203"></a>

## boost::filesystem::directory_entry::assign_with_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 379 · function

```
void boost::filesystem::directory_entry::assign_with_status(boost::filesystem::path && p,file_status st,file_status symlink_st)
```

AST · строки 379–384

```
381 Записывает в m_path значение static_cast< boost::filesystem::path&& >(p)
382 Записывает в m_status значение static_cast< file_status&& >(st)
383 Записывает в m_symlink_status значение static_cast< file_status&& >(symlink_st)
```

<a id="sym-1639204"></a>

## boost::filesystem::directory_entry::assign_with_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 386 · function

```
void boost::filesystem::directory_entry::assign_with_status(boost::filesystem::path const & p,file_status st,file_status symlink_st)
```

AST · строки 386–391

```
388 Записывает в m_path значение p
389 Записывает в m_status значение static_cast< file_status&& >(st)
390 Записывает в m_symlink_status значение static_cast< file_status&& >(symlink_st)
```

<a id="sym-1639205"></a>

## boost::filesystem::directory_entry::replace_filename_with_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 393 · function

```
void boost::filesystem::directory_entry::replace_filename_with_status(boost::filesystem::path const & p,file_status st,file_status symlink_st)
```

AST · строки 393–398

```
395 Вызывает m_path.replace_filename(p)
396 Записывает в m_status значение static_cast< file_status&& >(st)
397 Записывает в m_symlink_status значение static_cast< file_status&& >(symlink_st)
```

<a id="sym-1639206"></a>

## boost::filesystem::directory_entry::directory_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 408 · function

```
boost::filesystem::directory_entry::directory_entry(boost::filesystem::path const & p)
```

AST · строки 408–414

```
408 Инициализирует — : m_path(p)
411 Ветка препроцессора — #if BOOST_FILESYSTEM_VERSION >= 4
412   Вызывает refresh_impl()
```

<a id="sym-1639207"></a>

## boost::filesystem::directory_entry::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 416 · function

```
void boost::filesystem::directory_entry::assign(boost::filesystem::path && p)
```

AST · строки 416–425

```
418 Записывает в m_path значение static_cast< boost::filesystem::path&& >(p)
419 Ветка препроцессора — #if BOOST_FILESYSTEM_VERSION >= 4
420   Вызывает refresh_impl()
421   Ветка препроцессора — #else
422     Записывает в m_status значение file_status()
423     Записывает в m_symlink_status значение file_status()
```

<a id="sym-1639208"></a>

## boost::filesystem::directory_entry::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 427 · function

```
void boost::filesystem::directory_entry::assign(boost::filesystem::path const & p)
```

AST · строки 427–436

```
429 Записывает в m_path значение p
430 Ветка препроцессора — #if BOOST_FILESYSTEM_VERSION >= 4
431   Вызывает refresh_impl()
432   Ветка препроцессора — #else
433     Записывает в m_status значение file_status()
434     Записывает в m_symlink_status значение file_status()
```

<a id="sym-1639209"></a>

## boost::filesystem::directory_entry::replace_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 438 · function

```
void boost::filesystem::directory_entry::replace_filename(boost::filesystem::path const & p)
```

AST · строки 438–447

```
440 Вызывает m_path.replace_filename(p)
441 Ветка препроцессора — #if BOOST_FILESYSTEM_VERSION >= 4
442   Вызывает refresh_impl()
443   Ветка препроцессора — #else
444     Записывает в m_status значение file_status()
445     Записывает в m_symlink_status значение file_status()
```

<a id="sym-1639210"></a>

## boost::filesystem::detail::path_traits::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 456 · function

```
BOOST_FORCEINLINE typename Callback::result_type boost::filesystem::detail::path_traits::dispatch(directory_entry const & de,Callback cb,const codecvt_type * cvt,directory_entry_tag)
```

AST · строки 456–460

```
458 Объявляет — boost::filesystem::path::string_type const& source = de.path().native();
459 Возвращает cb(source.data(), source.data() + source.size(), cvt)
```

<a id="sym-1639211"></a>

## boost::filesystem::status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 477 · function

```
file_status boost::filesystem::status(directory_entry const & e)
```

Возвращает результат e.status без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает e.status()
```

<a id="sym-1639212"></a>

## boost::filesystem::status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 482 · function

```
file_status boost::filesystem::status(directory_entry const & e,system::error_code & ec)
```

Возвращает результат e.status с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает e.status(ec)
```

<a id="sym-1639213"></a>

## boost::filesystem::symlink_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 487 · function

```
file_status boost::filesystem::symlink_status(directory_entry const & e)
```

Возвращает результат e.symlink_status без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–490

```
489 Возвращает e.symlink_status()
```

<a id="sym-1639214"></a>

## boost::filesystem::symlink_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 492 · function

```
file_status boost::filesystem::symlink_status(directory_entry const & e,system::error_code & ec)
```

Возвращает результат e.symlink_status с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает e.symlink_status(ec)
```

<a id="sym-1639215"></a>

## boost::filesystem::type_present

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 497 · function

```
bool boost::filesystem::type_present(directory_entry const & e)
```

AST · строки 497–500

```
499 Возвращает e.file_type() != filesystem::status_error
```

<a id="sym-1639216"></a>

## boost::filesystem::type_present

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 502 · function

```
bool boost::filesystem::type_present(directory_entry const & e,system::error_code & ec)
```

AST · строки 502–505

```
504 Возвращает e.file_type(ec) != filesystem::status_error
```

<a id="sym-1639217"></a>

## boost::filesystem::status_known

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 507 · function

```
bool boost::filesystem::status_known(directory_entry const & e)
```

AST · строки 507–510

```
509 Возвращает filesystem::status_known(e.status())
```

<a id="sym-1639218"></a>

## boost::filesystem::status_known

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 512 · function

```
bool boost::filesystem::status_known(directory_entry const & e,system::error_code & ec)
```

AST · строки 512–515

```
514 Возвращает filesystem::status_known(e.status(ec))
```

<a id="sym-1639219"></a>

## boost::filesystem::exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 517 · function

```
bool boost::filesystem::exists(directory_entry const & e)
```

Возвращает результат e.exists без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает e.exists()
```

<a id="sym-1639220"></a>

## boost::filesystem::exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 522 · function

```
bool boost::filesystem::exists(directory_entry const & e,system::error_code & ec)
```

Возвращает результат e.exists с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает e.exists(ec)
```

<a id="sym-1639221"></a>

## boost::filesystem::is_regular_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 527 · function

```
bool boost::filesystem::is_regular_file(directory_entry const & e)
```

Возвращает результат e.is_regular_file без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает e.is_regular_file()
```

<a id="sym-1639222"></a>

## boost::filesystem::is_regular_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 532 · function

```
bool boost::filesystem::is_regular_file(directory_entry const & e,system::error_code & ec)
```

Возвращает результат e.is_regular_file с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает e.is_regular_file(ec)
```

<a id="sym-1639223"></a>

## boost::filesystem::is_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 537 · function

```
bool boost::filesystem::is_directory(directory_entry const & e)
```

Возвращает результат e.is_directory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает e.is_directory()
```

<a id="sym-1639224"></a>

## boost::filesystem::is_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 542 · function

```
bool boost::filesystem::is_directory(directory_entry const & e,system::error_code & ec)
```

Возвращает результат e.is_directory с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает e.is_directory(ec)
```

<a id="sym-1639225"></a>

## boost::filesystem::is_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 547 · function

```
bool boost::filesystem::is_symlink(directory_entry const & e)
```

Возвращает результат e.is_symlink без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает e.is_symlink()
```

<a id="sym-1639226"></a>

## boost::filesystem::is_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 552 · function

```
bool boost::filesystem::is_symlink(directory_entry const & e,system::error_code & ec)
```

Возвращает результат e.is_symlink с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает e.is_symlink(ec)
```

<a id="sym-1639227"></a>

## boost::filesystem::is_block_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 557 · function

```
bool boost::filesystem::is_block_file(directory_entry const & e)
```

Возвращает результат e.is_block_file без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает e.is_block_file()
```

<a id="sym-1639228"></a>

## boost::filesystem::is_block_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 562 · function

```
bool boost::filesystem::is_block_file(directory_entry const & e,system::error_code & ec)
```

Возвращает результат e.is_block_file с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает e.is_block_file(ec)
```

<a id="sym-1639229"></a>

## boost::filesystem::is_character_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 567 · function

```
bool boost::filesystem::is_character_file(directory_entry const & e)
```

Возвращает результат e.is_character_file без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает e.is_character_file()
```

<a id="sym-1639230"></a>

## boost::filesystem::is_character_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 572 · function

```
bool boost::filesystem::is_character_file(directory_entry const & e,system::error_code & ec)
```

Возвращает результат e.is_character_file с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает e.is_character_file(ec)
```

<a id="sym-1639231"></a>

## boost::filesystem::is_fifo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 577 · function

```
bool boost::filesystem::is_fifo(directory_entry const & e)
```

Возвращает результат e.is_fifo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает e.is_fifo()
```

<a id="sym-1639232"></a>

## boost::filesystem::is_fifo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 582 · function

```
bool boost::filesystem::is_fifo(directory_entry const & e,system::error_code & ec)
```

Возвращает результат e.is_fifo с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает e.is_fifo(ec)
```

<a id="sym-1639233"></a>

## boost::filesystem::is_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 587 · function

```
bool boost::filesystem::is_socket(directory_entry const & e)
```

Возвращает результат e.is_socket без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает e.is_socket()
```

<a id="sym-1639234"></a>

## boost::filesystem::is_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 592 · function

```
bool boost::filesystem::is_socket(directory_entry const & e,system::error_code & ec)
```

Возвращает результат e.is_socket с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает e.is_socket(ec)
```

<a id="sym-1639235"></a>

## boost::filesystem::is_reparse_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 597 · function

```
bool boost::filesystem::is_reparse_file(directory_entry const & e)
```

Возвращает результат e.is_reparse_file без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает e.is_reparse_file()
```

<a id="sym-1639236"></a>

## boost::filesystem::is_reparse_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 602 · function

```
bool boost::filesystem::is_reparse_file(directory_entry const & e,system::error_code & ec)
```

Возвращает результат e.is_reparse_file с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–605

```
604 Возвращает e.is_reparse_file(ec)
```

<a id="sym-1639237"></a>

## boost::filesystem::is_other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 607 · function

```
bool boost::filesystem::is_other(directory_entry const & e)
```

Возвращает результат e.is_other без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–610

```
609 Возвращает e.is_other()
```

<a id="sym-1639238"></a>

## boost::filesystem::is_other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 612 · function

```
bool boost::filesystem::is_other(directory_entry const & e,system::error_code & ec)
```

Возвращает результат e.is_other с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–615

```
614 Возвращает e.is_other(ec)
```

<a id="sym-1639239"></a>

## boost::filesystem::detail::dir_itr_imp::dir_itr_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 636 · function

```
boost::filesystem::detail::dir_itr_imp::dir_itr_imp()
```

Границы Ctags · строки 636–644

```
643 Пустое тело функции.
```

<a id="sym-1639240"></a>

## boost::filesystem::detail::dir_itr_imp::~dir_itr_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 645 · prototype

```
BOOST_FILESYSTEM_DECL boost::filesystem::detail::dir_itr_imp::~dir_itr_imp()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639241"></a>

## boost::filesystem::detail::dir_itr_imp::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 647 · prototype

```
BOOST_FILESYSTEM_DECL void * boost::filesystem::detail::dir_itr_imp::operator new(std::size_t class_size,std::size_t extra_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639242"></a>

## boost::filesystem::detail::dir_itr_imp::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 648 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::dir_itr_imp::operator delete(void * p,std::size_t extra_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639243"></a>

## boost::filesystem::detail::dir_itr_imp::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 649 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::dir_itr_imp::operator delete(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639244"></a>

## boost::filesystem::directory_iterator::directory_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 675 · function

```
boost::filesystem::directory_iterator::directory_iterator()
```

AST · строки 675–675

```
675 Пустое тело функции.
```

<a id="sym-1639245"></a>

## boost::filesystem::directory_iterator::directory_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 679 · function

```
boost::filesystem::directory_iterator::directory_iterator(path const & p,directory_options opts=directory_options::none)
```

Передаёт управление detail::directory_iterator_construct с аргументами *this, p, opts, nullptr, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 679–682

```
681 Вызывает detail::directory_iterator_construct(*this, p, opts, nullptr, nullptr)
```

<a id="sym-1639246"></a>

## boost::filesystem::directory_iterator::directory_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 684 · function

```
boost::filesystem::directory_iterator::directory_iterator(path const & p,system::error_code & ec)
```

Передаёт управление detail::directory_iterator_construct с аргументами *this, p, directory_options::none, nullptr, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 684–687

```
686 Вызывает detail::directory_iterator_construct(*this, p, directory_options::none, nullptr, &ec)
```

<a id="sym-1639247"></a>

## boost::filesystem::directory_iterator::directory_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 689 · function

```
boost::filesystem::directory_iterator::directory_iterator(path const & p,directory_options opts,system::error_code & ec)
```

Передаёт управление detail::directory_iterator_construct с аргументами *this, p, opts, nullptr, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 689–692

```
691 Вызывает detail::directory_iterator_construct(*this, p, opts, nullptr, &ec)
```

<a id="sym-1639248"></a>

## boost::filesystem::directory_iterator::directory_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 694 · prototype

```
boost::filesystem::directory_iterator::directory_iterator(directory_iterator const &)
```

Явное объявление · строки 694–694

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639249"></a>

## boost::filesystem::directory_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 695 · prototype

```
directory_iterator & boost::filesystem::directory_iterator::operator =(directory_iterator const &)
```

Явное объявление · строки 695–695

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1639250"></a>

## boost::filesystem::directory_iterator::directory_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 697 · function

```
boost::filesystem::directory_iterator::directory_iterator(directory_iterator && that)
```

AST · строки 697–700

```
697 Инициализирует — : m_imp(static_cast< boost::intrusive_ptr< detail::dir_itr_imp >&& >(that.m_imp))
699 Пустое тело функции.
```

<a id="sym-1639251"></a>

## boost::filesystem::directory_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 702 · function

```
directory_iterator & boost::filesystem::directory_iterator::operator =(directory_iterator && that)
```

Границы Ctags · строки 702–706

```
704 Записывает в m_imp значение static_cast< boost::intrusive_ptr< detail::dir_itr_imp >&& >(that.m_imp)
705 Возвращает *this
```

<a id="sym-1639252"></a>

## boost::filesystem::directory_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 708 · function

```
directory_iterator & boost::filesystem::directory_iterator::increment(system::error_code & ec)
```

Границы Ctags · строки 708–712

```
710 Вызывает detail::directory_iterator_increment(*this, &ec)
711 Возвращает *this
```

<a id="sym-1639253"></a>

## boost::filesystem::directory_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 719 · function

```
boost::iterator_facade<directory_iterator,directory_entry,boost::single_pass_traversal_tag>::reference boost::filesystem::directory_iterator::dereference() const
```

AST · строки 719–723

```
721 Вызывает BOOST_ASSERT_MSG(!is_end(), "attempt to dereference end directory iterator")
722 Возвращает m_imp->dir_entry
```

<a id="sym-1639254"></a>

## boost::filesystem::directory_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 725 · function

```
void boost::filesystem::directory_iterator::increment()
```

Передаёт управление detail::directory_iterator_increment с аргументами *this, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 725–725

```
725 Вызывает detail::directory_iterator_increment(*this, nullptr)
```

<a id="sym-1639255"></a>

## boost::filesystem::directory_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 727 · function

```
bool boost::filesystem::directory_iterator::equal(directory_iterator const & rhs) const
```

AST · строки 727–730

```
729 Возвращает m_imp == rhs.m_imp || (is_end() && rhs.is_end())
```

<a id="sym-1639256"></a>

## boost::filesystem::directory_iterator::is_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 732 · function

```
bool boost::filesystem::directory_iterator::is_end() const
```

AST · строки 732–737

```
736 Возвращает !m_imp || !m_imp->handle
```

<a id="sym-1639257"></a>

## boost::filesystem::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 750 · function

```
directory_iterator const & boost::filesystem::begin(directory_iterator const & iter)
```

Границы Ctags · строки 750–753

```
752 Возвращает iter
```

<a id="sym-1639258"></a>

## boost::filesystem::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 755 · function

```
directory_iterator boost::filesystem::end(directory_iterator const &)
```

Возвращает результат directory_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–758

```
757 Возвращает directory_iterator()
```

<a id="sym-1639259"></a>

## boost::filesystem::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 761 · function

```
directory_iterator const & boost::filesystem::cbegin(directory_iterator const & iter)
```

Границы Ctags · строки 761–764

```
763 Возвращает iter
```

<a id="sym-1639260"></a>

## boost::filesystem::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 766 · function

```
directory_iterator boost::filesystem::cend(directory_iterator const &)
```

Возвращает результат directory_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 766–769

```
768 Возвращает directory_iterator()
```

<a id="sym-1639261"></a>

## boost::filesystem::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 773 · function

```
directory_iterator & boost::filesystem::range_begin(directory_iterator & iter)
```

Границы Ctags · строки 773–776

```
775 Возвращает iter
```

<a id="sym-1639262"></a>

## boost::filesystem::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 778 · function

```
directory_iterator boost::filesystem::range_begin(directory_iterator const & iter)
```

AST · строки 778–781

```
780 Возвращает iter
```

<a id="sym-1639263"></a>

## boost::filesystem::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 783 · function

```
directory_iterator boost::filesystem::range_end(directory_iterator &)
```

Возвращает результат directory_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–786

```
785 Возвращает directory_iterator()
```

<a id="sym-1639264"></a>

## boost::filesystem::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 788 · function

```
directory_iterator boost::filesystem::range_end(directory_iterator const &)
```

Возвращает результат directory_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 788–791

```
790 Возвращает directory_iterator()
```

<a id="sym-1639265"></a>

## boost::filesystem::detail::recur_dir_itr_imp::recur_dir_itr_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 831 · function

```
boost::filesystem::detail::recur_dir_itr_imp::recur_dir_itr_imp(directory_options opts)
```

AST · строки 831–831

```
831 Инициализирует — : m_options(opts)
831 Пустое тело функции.
```

<a id="sym-1639266"></a>

## boost::filesystem::recursive_directory_iterator::recursive_directory_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 856 · function

```
boost::filesystem::recursive_directory_iterator::recursive_directory_iterator()
```

AST · строки 856–856

```
856 Пустое тело функции.
```

<a id="sym-1639267"></a>

## boost::filesystem::recursive_directory_iterator::recursive_directory_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 858 · function

```
boost::filesystem::recursive_directory_iterator::recursive_directory_iterator(path const & dir_path)
```

Передаёт управление detail::recursive_directory_iterator_construct с аргументами *this, dir_path, directory_options::none, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 858–861

```
860 Вызывает detail::recursive_directory_iterator_construct(*this, dir_path, directory_options::none, nullptr)
```

<a id="sym-1639268"></a>

## boost::filesystem::recursive_directory_iterator::recursive_directory_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 863 · function

```
boost::filesystem::recursive_directory_iterator::recursive_directory_iterator(path const & dir_path,system::error_code & ec)
```

Передаёт управление detail::recursive_directory_iterator_construct с аргументами *this, dir_path, directory_options::none, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 863–866

```
865 Вызывает detail::recursive_directory_iterator_construct(*this, dir_path, directory_options::none, &ec)
```

<a id="sym-1639269"></a>

## boost::filesystem::recursive_directory_iterator::recursive_directory_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 868 · function

```
boost::filesystem::recursive_directory_iterator::recursive_directory_iterator(path const & dir_path,directory_options opts)
```

Передаёт управление detail::recursive_directory_iterator_construct с аргументами *this, dir_path, opts, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 868–871

```
870 Вызывает detail::recursive_directory_iterator_construct(*this, dir_path, opts, nullptr)
```

<a id="sym-1639270"></a>

## boost::filesystem::recursive_directory_iterator::recursive_directory_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 873 · function

```
boost::filesystem::recursive_directory_iterator::recursive_directory_iterator(path const & dir_path,directory_options opts,system::error_code & ec)
```

Передаёт управление detail::recursive_directory_iterator_construct с аргументами *this, dir_path, opts, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 873–876

```
875 Вызывает detail::recursive_directory_iterator_construct(*this, dir_path, opts, &ec)
```

<a id="sym-1639271"></a>

## boost::filesystem::recursive_directory_iterator::recursive_directory_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 878 · prototype

```
boost::filesystem::recursive_directory_iterator::recursive_directory_iterator(recursive_directory_iterator const &)
```

Явное объявление · строки 878–878

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639272"></a>

## boost::filesystem::recursive_directory_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 879 · prototype

```
recursive_directory_iterator & boost::filesystem::recursive_directory_iterator::operator =(recursive_directory_iterator const &)
```

Явное объявление · строки 879–879

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1639273"></a>

## boost::filesystem::recursive_directory_iterator::recursive_directory_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 881 · function

```
boost::filesystem::recursive_directory_iterator::recursive_directory_iterator(recursive_directory_iterator && that)
```

AST · строки 881–884

```
881 Инициализирует — : m_imp(static_cast< boost::intrusive_ptr< detail::recur_dir_itr_imp >&& >(that.m_imp))
883 Пустое тело функции.
```

<a id="sym-1639274"></a>

## boost::filesystem::recursive_directory_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 886 · function

```
recursive_directory_iterator & boost::filesystem::recursive_directory_iterator::operator =(recursive_directory_iterator && that)
```

Границы Ctags · строки 886–890

```
888 Записывает в m_imp значение static_cast< boost::intrusive_ptr< detail::recur_dir_itr_imp >&& >(that.m_imp)
889 Возвращает *this
```

<a id="sym-1639275"></a>

## boost::filesystem::recursive_directory_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 892 · function

```
recursive_directory_iterator & boost::filesystem::recursive_directory_iterator::increment(system::error_code & ec)
```

Границы Ctags · строки 892–896

```
894 Вызывает detail::recursive_directory_iterator_increment(*this, &ec)
895 Возвращает *this
```

<a id="sym-1639276"></a>

## boost::filesystem::recursive_directory_iterator::depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 898 · function

```
int boost::filesystem::recursive_directory_iterator::depth() const
```

AST · строки 898–902

```
900 Вызывает BOOST_ASSERT_MSG(!is_end(), "depth() on end recursive_directory_iterator")
901 Возвращает static_cast< int >(m_imp->m_stack.size() - 1u)
```

<a id="sym-1639277"></a>

## boost::filesystem::recursive_directory_iterator::recursion_pending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 904 · function

```
bool boost::filesystem::recursive_directory_iterator::recursion_pending() const
```

AST · строки 904–908

```
906 Вызывает BOOST_ASSERT_MSG(!is_end(), "recursion_pending() on end recursive_directory_iterator")
907 Возвращает (m_imp->m_options & directory_options::_detail_no_push) == directory_options::none
```

<a id="sym-1639278"></a>

## boost::filesystem::recursive_directory_iterator::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 910 · function

```
void boost::filesystem::recursive_directory_iterator::pop()
```

Передаёт управление detail::recursive_directory_iterator_pop с аргументами *this, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 910–913

```
912 Вызывает detail::recursive_directory_iterator_pop(*this, nullptr)
```

<a id="sym-1639279"></a>

## boost::filesystem::recursive_directory_iterator::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 915 · function

```
void boost::filesystem::recursive_directory_iterator::pop(system::error_code & ec)
```

Передаёт управление detail::recursive_directory_iterator_pop с аргументами *this, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 915–918

```
917 Вызывает detail::recursive_directory_iterator_pop(*this, &ec)
```

<a id="sym-1639280"></a>

## boost::filesystem::recursive_directory_iterator::disable_recursion_pending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 920 · function

```
void boost::filesystem::recursive_directory_iterator::disable_recursion_pending(bool value=true)
```

AST · строки 920–927

```
922 Вызывает BOOST_ASSERT_MSG(!is_end(), "disable_recursion_pending() on end recursive_directory_iterator")
923 Если (value)
924   Обновляет m_imp->m_options операцией |= с directory_options::_detail_no_push
925 Иначе
926   Обновляет m_imp->m_options операцией &= с ~directory_options::_detail_no_push
```

<a id="sym-1639281"></a>

## boost::filesystem::recursive_directory_iterator::status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 929 · function

```
file_status boost::filesystem::recursive_directory_iterator::status() const
```

AST · строки 929–933

```
931 Вызывает BOOST_ASSERT_MSG(!is_end(), "status() on end recursive_directory_iterator")
932 Возвращает m_imp->m_stack.back()->status()
```

<a id="sym-1639282"></a>

## boost::filesystem::recursive_directory_iterator::symlink_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 935 · function

```
file_status boost::filesystem::recursive_directory_iterator::symlink_status() const
```

AST · строки 935–939

```
937 Вызывает BOOST_ASSERT_MSG(!is_end(), "symlink_status() on end recursive_directory_iterator")
938 Возвращает m_imp->m_stack.back()->symlink_status()
```

<a id="sym-1639283"></a>

## boost::filesystem::recursive_directory_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 946 · function

```
boost::iterator_facade<recursive_directory_iterator,directory_entry,boost::single_pass_traversal_tag>::reference boost::filesystem::recursive_directory_iterator::dereference() const
```

AST · строки 946–950

```
948 Вызывает BOOST_ASSERT_MSG(!is_end(), "dereference of end recursive_directory_iterator")
949 Возвращает *m_imp->m_stack.back()
```

<a id="sym-1639284"></a>

## boost::filesystem::recursive_directory_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 952 · function

```
void boost::filesystem::recursive_directory_iterator::increment()
```

Передаёт управление detail::recursive_directory_iterator_increment с аргументами *this, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 952–952

```
952 Вызывает detail::recursive_directory_iterator_increment(*this, nullptr)
```

<a id="sym-1639285"></a>

## boost::filesystem::recursive_directory_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 954 · function

```
bool boost::filesystem::recursive_directory_iterator::equal(recursive_directory_iterator const & rhs) const
```

AST · строки 954–957

```
956 Возвращает m_imp == rhs.m_imp || (is_end() && rhs.is_end())
```

<a id="sym-1639286"></a>

## boost::filesystem::recursive_directory_iterator::is_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 959 · function

```
bool boost::filesystem::recursive_directory_iterator::is_end() const
```

AST · строки 959–964

```
963 Возвращает !m_imp || m_imp->m_stack.empty()
```

<a id="sym-1639287"></a>

## boost::filesystem::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 977 · function

```
recursive_directory_iterator const & boost::filesystem::begin(recursive_directory_iterator const & iter)
```

Границы Ctags · строки 977–980

```
979 Возвращает iter
```

<a id="sym-1639288"></a>

## boost::filesystem::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 982 · function

```
recursive_directory_iterator boost::filesystem::end(recursive_directory_iterator const &)
```

Возвращает результат recursive_directory_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 982–985

```
984 Возвращает recursive_directory_iterator()
```

<a id="sym-1639289"></a>

## boost::filesystem::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 988 · function

```
recursive_directory_iterator const & boost::filesystem::cbegin(recursive_directory_iterator const & iter)
```

Границы Ctags · строки 988–991

```
990 Возвращает iter
```

<a id="sym-1639290"></a>

## boost::filesystem::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 993 · function

```
recursive_directory_iterator boost::filesystem::cend(recursive_directory_iterator const &)
```

Возвращает результат recursive_directory_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 993–996

```
995 Возвращает recursive_directory_iterator()
```

<a id="sym-1639291"></a>

## boost::filesystem::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 1000 · function

```
recursive_directory_iterator & boost::filesystem::range_begin(recursive_directory_iterator & iter)
```

Границы Ctags · строки 1000–1003

```
1002 Возвращает iter
```

<a id="sym-1639292"></a>

## boost::filesystem::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 1005 · function

```
recursive_directory_iterator boost::filesystem::range_begin(recursive_directory_iterator const & iter)
```

AST · строки 1005–1008

```
1007 Возвращает iter
```

<a id="sym-1639293"></a>

## boost::filesystem::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 1010 · function

```
recursive_directory_iterator boost::filesystem::range_end(recursive_directory_iterator &)
```

Возвращает результат recursive_directory_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1010–1013

```
1012 Возвращает recursive_directory_iterator()
```

<a id="sym-1639294"></a>

## boost::filesystem::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/directory.hpp, строка 1015 · function

```
recursive_directory_iterator boost::filesystem::range_end(recursive_directory_iterator const &)
```

Возвращает результат recursive_directory_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1015–1018

```
1017 Возвращает recursive_directory_iterator()
```

<a id="sym-1639295"></a>

## boost::filesystem::filesystem_error::filesystem_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 40 · prototype

```
BOOST_FILESYSTEM_DECL boost::filesystem::filesystem_error::filesystem_error(const char * what_arg,system::error_code ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639296"></a>

## boost::filesystem::filesystem_error::filesystem_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 41 · prototype

```
BOOST_FILESYSTEM_DECL boost::filesystem::filesystem_error::filesystem_error(std::string const & what_arg,system::error_code ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639297"></a>

## boost::filesystem::filesystem_error::filesystem_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 42 · prototype

```
BOOST_FILESYSTEM_DECL boost::filesystem::filesystem_error::filesystem_error(const char * what_arg,path const & path1_arg,system::error_code ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639298"></a>

## boost::filesystem::filesystem_error::filesystem_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 43 · prototype

```
BOOST_FILESYSTEM_DECL boost::filesystem::filesystem_error::filesystem_error(std::string const & what_arg,path const & path1_arg,system::error_code ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639299"></a>

## boost::filesystem::filesystem_error::filesystem_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 44 · prototype

```
BOOST_FILESYSTEM_DECL boost::filesystem::filesystem_error::filesystem_error(const char * what_arg,path const & path1_arg,path const & path2_arg,system::error_code ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639300"></a>

## boost::filesystem::filesystem_error::filesystem_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 45 · prototype

```
BOOST_FILESYSTEM_DECL boost::filesystem::filesystem_error::filesystem_error(std::string const & what_arg,path const & path1_arg,path const & path2_arg,system::error_code ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639301"></a>

## boost::filesystem::filesystem_error::filesystem_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 47 · prototype

```
BOOST_FILESYSTEM_DECL boost::filesystem::filesystem_error::filesystem_error(filesystem_error const & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639302"></a>

## boost::filesystem::filesystem_error::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 48 · prototype

```
BOOST_FILESYSTEM_DECL filesystem_error & boost::filesystem::filesystem_error::operator =(filesystem_error const & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639303"></a>

## boost::filesystem::filesystem_error::~filesystem_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 50 · prototype

```
BOOST_FILESYSTEM_DECL boost::filesystem::filesystem_error::~filesystem_error()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639304"></a>

## boost::filesystem::filesystem_error::path1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 52 · function

```
path const & boost::filesystem::filesystem_error::path1() const
```

Границы Ctags · строки 52–55

```
54 Возвращает m_imp_ptr.get() ? m_imp_ptr->m_path1 : get_empty_path()
```

<a id="sym-1639305"></a>

## boost::filesystem::filesystem_error::path2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 56 · function

```
path const & boost::filesystem::filesystem_error::path2() const
```

Границы Ctags · строки 56–59

```
58 Возвращает m_imp_ptr.get() ? m_imp_ptr->m_path2 : get_empty_path()
```

<a id="sym-1639306"></a>

## boost::filesystem::filesystem_error::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 61 · prototype

```
BOOST_FILESYSTEM_DECL const char * boost::filesystem::filesystem_error::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639307"></a>

## boost::filesystem::filesystem_error::get_empty_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 64 · prototype

```
BOOST_FILESYSTEM_DECL path const & boost::filesystem::filesystem_error::get_empty_path()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639308"></a>

## boost::filesystem::filesystem_error::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 74 · prototype

```
boost::filesystem::filesystem_error::impl::impl()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639309"></a>

## boost::filesystem::filesystem_error::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 75 · function

```
boost::filesystem::filesystem_error::impl::impl(path const & path1)
```

AST · строки 75–78

```
75 Инициализирует — : m_path1(path1)
77 Пустое тело функции.
```

<a id="sym-1639310"></a>

## boost::filesystem::filesystem_error::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/exception.hpp, строка 79 · function

```
boost::filesystem::filesystem_error::impl::impl(path const & path1,path const & path2)
```

AST · строки 79–82

```
79 Инициализирует — : m_path1(path1), m_path2(path2)
81 Пустое тело функции.
```

<a id="sym-1639311"></a>

## boost::filesystem::file_status::file_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 119 · function

```
BOOST_CONSTEXPR boost::filesystem::file_status::file_status()
```

Границы Ctags · строки 119–123

```
122 Пустое тело функции.
```

<a id="sym-1639312"></a>

## boost::filesystem::file_status::file_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 124 · function

```
BOOST_CONSTEXPR boost::filesystem::file_status::file_status(file_type v)
```

AST · строки 124–128

```
124 Инициализирует — : m_value(v), m_perms(perms_not_known)
127 Пустое тело функции.
```

<a id="sym-1639313"></a>

## boost::filesystem::file_status::file_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 129 · function

```
BOOST_CONSTEXPR boost::filesystem::file_status::file_status(file_type v,perms prms)
```

Границы Ctags · строки 129–133

```
132 Пустое тело функции.
```

<a id="sym-1639314"></a>

## boost::filesystem::file_status::file_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 135 · function

```
BOOST_CONSTEXPR boost::filesystem::file_status::file_status(file_status const & rhs)
```

Границы Ctags · строки 135–139

```
138 Пустое тело функции.
```

<a id="sym-1639315"></a>

## boost::filesystem::file_status::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 140 · function

```
BOOST_CXX14_CONSTEXPR file_status & boost::filesystem::file_status::operator =(file_status const & rhs)
```

Границы Ctags · строки 140–145

```
142 Записывает в m_value значение rhs.m_value
143 Записывает в m_perms значение rhs.m_perms
144 Возвращает *this
```

<a id="sym-1639316"></a>

## boost::filesystem::file_status::file_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 148 · function

```
BOOST_CONSTEXPR boost::filesystem::file_status::file_status(file_status && rhs)
```

Границы Ctags · строки 148–152

```
151 Пустое тело функции.
```

<a id="sym-1639317"></a>

## boost::filesystem::file_status::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 153 · function

```
BOOST_CXX14_CONSTEXPR file_status & boost::filesystem::file_status::operator =(file_status && rhs)
```

Границы Ctags · строки 153–158

```
155 Записывает в m_value значение static_cast< file_type&& >(rhs.m_value)
156 Записывает в m_perms значение static_cast< perms&& >(rhs.m_perms)
157 Возвращает *this
```

<a id="sym-1639318"></a>

## boost::filesystem::file_status::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 161 · function

```
BOOST_CONSTEXPR file_type boost::filesystem::file_status::type() const
```

AST · строки 161–161

```
161 Возвращает m_value
```

<a id="sym-1639319"></a>

## boost::filesystem::file_status::permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 162 · function

```
BOOST_CONSTEXPR perms boost::filesystem::file_status::permissions() const
```

AST · строки 162–162

```
162 Возвращает m_perms
```

<a id="sym-1639320"></a>

## boost::filesystem::file_status::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 165 · function

```
BOOST_CXX14_CONSTEXPR void boost::filesystem::file_status::type(file_type v)
```

Выполняет присваивание m_value из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–165

```
165 Записывает в m_value значение v
```

<a id="sym-1639321"></a>

## boost::filesystem::file_status::permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 166 · function

```
BOOST_CXX14_CONSTEXPR void boost::filesystem::file_status::permissions(perms prms)
```

Выполняет присваивание m_perms из prms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–166

```
166 Записывает в m_perms значение prms
```

<a id="sym-1639322"></a>

## boost::filesystem::file_status::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 168 · function

```
BOOST_CONSTEXPR bool boost::filesystem::file_status::operator ==(file_status const & rhs) const
```

AST · строки 168–171

```
170 Возвращает type() == rhs.type() && permissions() == rhs.permissions()
```

<a id="sym-1639323"></a>

## boost::filesystem::file_status::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 172 · function

```
BOOST_CONSTEXPR bool boost::filesystem::file_status::operator !=(file_status const & rhs) const
```

AST · строки 172–175

```
174 Возвращает !(*this == rhs)
```

<a id="sym-1639324"></a>

## boost::filesystem::type_present

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 182 · function

```
BOOST_CONSTEXPR bool boost::filesystem::type_present(file_status f)
```

AST · строки 182–185

```
184 Возвращает f.type() != filesystem::status_error
```

<a id="sym-1639325"></a>

## boost::filesystem::permissions_present

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 187 · function

```
BOOST_CONSTEXPR bool boost::filesystem::permissions_present(file_status f)
```

AST · строки 187–190

```
189 Возвращает f.permissions() != filesystem::perms_not_known
```

<a id="sym-1639326"></a>

## boost::filesystem::status_known

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 192 · function

```
BOOST_CONSTEXPR bool boost::filesystem::status_known(file_status f)
```

AST · строки 192–195

```
194 Возвращает filesystem::type_present(f) && filesystem::permissions_present(f)
```

<a id="sym-1639327"></a>

## boost::filesystem::exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 197 · function

```
BOOST_CONSTEXPR bool boost::filesystem::exists(file_status f)
```

AST · строки 197–200

```
199 Возвращает f.type() != filesystem::status_error && f.type() != filesystem::file_not_found
```

<a id="sym-1639328"></a>

## boost::filesystem::is_regular_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 202 · function

```
BOOST_CONSTEXPR bool boost::filesystem::is_regular_file(file_status f)
```

AST · строки 202–205

```
204 Возвращает f.type() == filesystem::regular_file
```

<a id="sym-1639329"></a>

## boost::filesystem::is_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 207 · function

```
BOOST_CONSTEXPR bool boost::filesystem::is_directory(file_status f)
```

AST · строки 207–210

```
209 Возвращает f.type() == filesystem::directory_file
```

<a id="sym-1639330"></a>

## boost::filesystem::is_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 212 · function

```
BOOST_CONSTEXPR bool boost::filesystem::is_symlink(file_status f)
```

AST · строки 212–215

```
214 Возвращает f.type() == filesystem::symlink_file
```

<a id="sym-1639331"></a>

## boost::filesystem::is_block_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 217 · function

```
BOOST_CONSTEXPR bool boost::filesystem::is_block_file(file_status f)
```

AST · строки 217–220

```
219 Возвращает f.type() == filesystem::block_file
```

<a id="sym-1639332"></a>

## boost::filesystem::is_character_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 222 · function

```
BOOST_CONSTEXPR bool boost::filesystem::is_character_file(file_status f)
```

AST · строки 222–225

```
224 Возвращает f.type() == filesystem::character_file
```

<a id="sym-1639333"></a>

## boost::filesystem::is_fifo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 227 · function

```
BOOST_CONSTEXPR bool boost::filesystem::is_fifo(file_status f)
```

AST · строки 227–230

```
229 Возвращает f.type() == filesystem::fifo_file
```

<a id="sym-1639334"></a>

## boost::filesystem::is_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 232 · function

```
BOOST_CONSTEXPR bool boost::filesystem::is_socket(file_status f)
```

AST · строки 232–235

```
234 Возвращает f.type() == filesystem::socket_file
```

<a id="sym-1639335"></a>

## boost::filesystem::is_reparse_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 237 · function

```
BOOST_CONSTEXPR bool boost::filesystem::is_reparse_file(file_status f)
```

AST · строки 237–240

```
239 Возвращает f.type() == filesystem::reparse_file
```

<a id="sym-1639336"></a>

## boost::filesystem::is_other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/file_status.hpp, строка 242 · function

```
BOOST_CONSTEXPR bool boost::filesystem::is_other(file_status f)
```

AST · строки 242–245

```
244 Возвращает filesystem::exists(f) && !filesystem::is_regular_file(f) && !filesystem::is_directory(f) && !filesystem::is_symlink(f)
```

<a id="sym-1639337"></a>

## boost::filesystem::basic_filebuf::basic_filebuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 70 · prototype

```
boost::filesystem::basic_filebuf::basic_filebuf()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639338"></a>

## boost::filesystem::basic_filebuf::basic_filebuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 73 · prototype

```
boost::filesystem::basic_filebuf::basic_filebuf(basic_filebuf &&)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639339"></a>

## boost::filesystem::basic_filebuf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 74 · prototype

```
basic_filebuf & boost::filesystem::basic_filebuf::operator =(basic_filebuf &&)
```

Явное объявление · строки 74–74

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1639340"></a>

## boost::filesystem::basic_filebuf::basic_filebuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 77 · prototype

```
boost::filesystem::basic_filebuf::basic_filebuf(basic_filebuf const &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1639341"></a>

## boost::filesystem::basic_filebuf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 78 · prototype

```
basic_filebuf const & boost::filesystem::basic_filebuf::operator =(basic_filebuf const &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1639342"></a>

## boost::filesystem::basic_filebuf::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 81 · function

```
basic_filebuf * boost::filesystem::basic_filebuf::open(path const & p,std::ios_base::openmode mode)
```

AST · строки 81–84

```
83 Возвращает base_type::open(BOOST_FILESYSTEM_C_STR(p), mode) ? this : nullptr
```

<a id="sym-1639343"></a>

## boost::filesystem::basic_ifstream::basic_ifstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 99 · prototype

```
boost::filesystem::basic_ifstream::basic_ifstream()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639344"></a>

## boost::filesystem::basic_ifstream::basic_ifstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 104 · function

```
boost::filesystem::basic_ifstream::basic_ifstream(path const & p)
```

AST · строки 104–105

```
104 Инициализирует — : base_type(BOOST_FILESYSTEM_C_STR(p), std::ios_base::in)
105 Пустое тело функции.
```

<a id="sym-1639345"></a>

## boost::filesystem::basic_ifstream::basic_ifstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 107 · function

```
boost::filesystem::basic_ifstream::basic_ifstream(path const & p,std::ios_base::openmode mode)
```

AST · строки 107–108

```
107 Инициализирует — : base_type(BOOST_FILESYSTEM_C_STR(p), mode)
108 Пустое тело функции.
```

<a id="sym-1639346"></a>

## boost::filesystem::basic_ifstream::basic_ifstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 111 · function

```
boost::filesystem::basic_ifstream::basic_ifstream(basic_ifstream && that)
```

AST · строки 111–112

```
111 Инициализирует — : base_type(static_cast< base_type&& >(that))
112 Пустое тело функции.
```

<a id="sym-1639347"></a>

## boost::filesystem::basic_ifstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 114 · function

```
basic_ifstream & boost::filesystem::basic_ifstream::operator =(basic_ifstream && that)
```

Границы Ctags · строки 114–118

```
116 Записывает в *static_cast< base_type* >(this) значение static_cast< base_type&& >(that)
117 Возвращает *this
```

<a id="sym-1639348"></a>

## boost::filesystem::basic_ifstream::basic_ifstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 121 · prototype

```
boost::filesystem::basic_ifstream::basic_ifstream(basic_ifstream const &)
```

Явное объявление · строки 121–121

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1639349"></a>

## boost::filesystem::basic_ifstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 122 · prototype

```
basic_ifstream const & boost::filesystem::basic_ifstream::operator =(basic_ifstream const &)
```

Явное объявление · строки 122–122

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1639350"></a>

## boost::filesystem::basic_ifstream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 125 · function

```
void boost::filesystem::basic_ifstream::open(path const & p)
```

AST · строки 125–128

```
127 Вызывает base_type::open(BOOST_FILESYSTEM_C_STR(p), std::ios_base::in)
```

<a id="sym-1639351"></a>

## boost::filesystem::basic_ifstream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 130 · function

```
void boost::filesystem::basic_ifstream::open(path const & p,std::ios_base::openmode mode)
```

AST · строки 130–133

```
132 Вызывает base_type::open(BOOST_FILESYSTEM_C_STR(p), mode)
```

<a id="sym-1639352"></a>

## boost::filesystem::basic_ofstream::basic_ofstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 148 · prototype

```
boost::filesystem::basic_ofstream::basic_ofstream()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639353"></a>

## boost::filesystem::basic_ofstream::basic_ofstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 153 · function

```
boost::filesystem::basic_ofstream::basic_ofstream(path const & p)
```

AST · строки 153–154

```
153 Инициализирует — : base_type(BOOST_FILESYSTEM_C_STR(p), std::ios_base::out)
154 Пустое тело функции.
```

<a id="sym-1639354"></a>

## boost::filesystem::basic_ofstream::basic_ofstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 156 · function

```
boost::filesystem::basic_ofstream::basic_ofstream(path const & p,std::ios_base::openmode mode)
```

AST · строки 156–157

```
156 Инициализирует — : base_type(BOOST_FILESYSTEM_C_STR(p), mode)
157 Пустое тело функции.
```

<a id="sym-1639355"></a>

## boost::filesystem::basic_ofstream::basic_ofstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 160 · function

```
boost::filesystem::basic_ofstream::basic_ofstream(basic_ofstream && that)
```

AST · строки 160–161

```
160 Инициализирует — : base_type(static_cast< base_type&& >(that))
161 Пустое тело функции.
```

<a id="sym-1639356"></a>

## boost::filesystem::basic_ofstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 163 · function

```
basic_ofstream & boost::filesystem::basic_ofstream::operator =(basic_ofstream && that)
```

Границы Ctags · строки 163–167

```
165 Записывает в *static_cast< base_type* >(this) значение static_cast< base_type&& >(that)
166 Возвращает *this
```

<a id="sym-1639357"></a>

## boost::filesystem::basic_ofstream::basic_ofstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 170 · prototype

```
boost::filesystem::basic_ofstream::basic_ofstream(basic_ofstream const &)
```

Явное объявление · строки 170–170

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1639358"></a>

## boost::filesystem::basic_ofstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 171 · prototype

```
basic_ofstream const & boost::filesystem::basic_ofstream::operator =(basic_ofstream const &)
```

Явное объявление · строки 171–171

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1639359"></a>

## boost::filesystem::basic_ofstream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 174 · function

```
void boost::filesystem::basic_ofstream::open(path const & p)
```

AST · строки 174–177

```
176 Вызывает base_type::open(BOOST_FILESYSTEM_C_STR(p), std::ios_base::out)
```

<a id="sym-1639360"></a>

## boost::filesystem::basic_ofstream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 179 · function

```
void boost::filesystem::basic_ofstream::open(path const & p,std::ios_base::openmode mode)
```

AST · строки 179–182

```
181 Вызывает base_type::open(BOOST_FILESYSTEM_C_STR(p), mode)
```

<a id="sym-1639361"></a>

## boost::filesystem::basic_fstream::basic_fstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 197 · prototype

```
boost::filesystem::basic_fstream::basic_fstream()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1639362"></a>

## boost::filesystem::basic_fstream::basic_fstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 202 · function

```
boost::filesystem::basic_fstream::basic_fstream(path const & p)
```

AST · строки 202–203

```
202 Инициализирует — : base_type(BOOST_FILESYSTEM_C_STR(p), std::ios_base::in | std::ios_base::out)
203 Пустое тело функции.
```

<a id="sym-1639363"></a>

## boost::filesystem::basic_fstream::basic_fstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 205 · function

```
boost::filesystem::basic_fstream::basic_fstream(path const & p,std::ios_base::openmode mode)
```

AST · строки 205–206

```
205 Инициализирует — : base_type(BOOST_FILESYSTEM_C_STR(p), mode)
206 Пустое тело функции.
```

<a id="sym-1639364"></a>

## boost::filesystem::basic_fstream::basic_fstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 209 · function

```
boost::filesystem::basic_fstream::basic_fstream(basic_fstream && that)
```

AST · строки 209–210

```
209 Инициализирует — : base_type(static_cast< base_type&& >(that))
210 Пустое тело функции.
```

<a id="sym-1639365"></a>

## boost::filesystem::basic_fstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 212 · function

```
basic_fstream & boost::filesystem::basic_fstream::operator =(basic_fstream && that)
```

Границы Ctags · строки 212–216

```
214 Записывает в *static_cast< base_type* >(this) значение static_cast< base_type&& >(that)
215 Возвращает *this
```

<a id="sym-1639366"></a>

## boost::filesystem::basic_fstream::basic_fstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 219 · prototype

```
boost::filesystem::basic_fstream::basic_fstream(basic_fstream const &)
```

Явное объявление · строки 219–219

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1639367"></a>

## boost::filesystem::basic_fstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 220 · prototype

```
basic_fstream const & boost::filesystem::basic_fstream::operator =(basic_fstream const &)
```

Явное объявление · строки 220–220

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1639368"></a>

## boost::filesystem::basic_fstream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 223 · function

```
void boost::filesystem::basic_fstream::open(path const & p)
```

AST · строки 223–226

```
225 Вызывает base_type::open(BOOST_FILESYSTEM_C_STR(p), std::ios_base::in | std::ios_base::out)
```

<a id="sym-1639369"></a>

## boost::filesystem::basic_fstream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/fstream.hpp, строка 228 · function

```
void boost::filesystem::basic_fstream::open(path const & p,std::ios_base::openmode mode)
```

AST · строки 228–231

```
230 Вызывает base_type::open(BOOST_FILESYSTEM_C_STR(p), mode)
```

<a id="sym-1639370"></a>

## boost::filesystem::detail::absolute_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 75 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::absolute_v3(path const & p,path const & base,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639371"></a>

## boost::filesystem::detail::absolute_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 77 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::absolute_v4(path const & p,path const & base,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639372"></a>

## boost::filesystem::detail::status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 79 · prototype

```
BOOST_FILESYSTEM_DECL file_status boost::filesystem::detail::status(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639373"></a>

## boost::filesystem::detail::symlink_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 81 · prototype

```
BOOST_FILESYSTEM_DECL file_status boost::filesystem::detail::symlink_status(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639374"></a>

## boost::filesystem::detail::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 83 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::detail::is_empty(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639375"></a>

## boost::filesystem::detail::initial_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 85 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::initial_path(system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639376"></a>

## boost::filesystem::detail::canonical_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 87 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::canonical_v3(path const & p,path const & base,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639377"></a>

## boost::filesystem::detail::canonical_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 89 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::canonical_v4(path const & p,path const & base,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639378"></a>

## boost::filesystem::detail::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 91 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::copy(path const & from,path const & to,copy_options options,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639379"></a>

## boost::filesystem::detail::copy_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 93 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::detail::copy_file(path const & from,path const & to,copy_options options,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639380"></a>

## boost::filesystem::detail::copy_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 95 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::copy_symlink(path const & existing_symlink,path const & new_symlink,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639381"></a>

## boost::filesystem::detail::create_directories

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 97 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::detail::create_directories(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639382"></a>

## boost::filesystem::detail::create_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 99 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::detail::create_directory(path const & p,const path * existing,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639383"></a>

## boost::filesystem::detail::create_directory_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 101 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::create_directory_symlink(path const & to,path const & from,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639384"></a>

## boost::filesystem::detail::create_hard_link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 103 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::create_hard_link(path const & to,path const & from,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639385"></a>

## boost::filesystem::detail::create_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 105 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::create_symlink(path const & to,path const & from,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639386"></a>

## boost::filesystem::detail::current_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 107 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::current_path(system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639387"></a>

## boost::filesystem::detail::current_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 109 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::current_path(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639388"></a>

## boost::filesystem::detail::equivalent_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 111 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::detail::equivalent_v3(path const & p1,path const & p2,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639389"></a>

## boost::filesystem::detail::equivalent_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 113 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::detail::equivalent_v4(path const & p1,path const & p2,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639390"></a>

## boost::filesystem::detail::file_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 115 · prototype

```
BOOST_FILESYSTEM_DECL boost::uintmax_t boost::filesystem::detail::file_size(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639391"></a>

## boost::filesystem::detail::hard_link_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 117 · prototype

```
BOOST_FILESYSTEM_DECL boost::uintmax_t boost::filesystem::detail::hard_link_count(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639392"></a>

## boost::filesystem::detail::creation_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 119 · prototype

```
BOOST_FILESYSTEM_DECL std::time_t boost::filesystem::detail::creation_time(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639393"></a>

## boost::filesystem::detail::last_write_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 121 · prototype

```
BOOST_FILESYSTEM_DECL std::time_t boost::filesystem::detail::last_write_time(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639394"></a>

## boost::filesystem::detail::last_write_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 123 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::last_write_time(path const & p,const std::time_t new_time,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639395"></a>

## boost::filesystem::detail::permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 125 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::permissions(path const & p,perms prms,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639396"></a>

## boost::filesystem::detail::read_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 127 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::read_symlink(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639397"></a>

## boost::filesystem::detail::relative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 129 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::relative(path const & p,path const & base,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639398"></a>

## boost::filesystem::detail::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 131 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::detail::remove(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639399"></a>

## boost::filesystem::detail::remove_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 133 · prototype

```
BOOST_FILESYSTEM_DECL boost::uintmax_t boost::filesystem::detail::remove_all(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639400"></a>

## boost::filesystem::detail::rename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 135 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::rename(path const & old_p,path const & new_p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639401"></a>

## boost::filesystem::detail::resize_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 137 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::resize_file(path const & p,uintmax_t size,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639402"></a>

## boost::filesystem::detail::space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 139 · prototype

```
BOOST_FILESYSTEM_DECL space_info boost::filesystem::detail::space(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639403"></a>

## boost::filesystem::detail::system_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 141 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::system_complete(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639404"></a>

## boost::filesystem::detail::temp_directory_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 143 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::temp_directory_path(system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639405"></a>

## boost::filesystem::detail::unique_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 145 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::unique_path(path const & p,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639406"></a>

## boost::filesystem::detail::weakly_canonical_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 147 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::weakly_canonical_v3(path const & p,path const & base,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639407"></a>

## boost::filesystem::detail::weakly_canonical_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 149 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::weakly_canonical_v4(path const & p,path const & base,system::error_code * ec=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639408"></a>

## boost::filesystem::status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 159 · function

```
file_status boost::filesystem::status(path const & p)
```

Возвращает результат detail::status с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает detail::status(p)
```

<a id="sym-1639409"></a>

## boost::filesystem::status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 164 · function

```
file_status boost::filesystem::status(path const & p,system::error_code & ec)
```

Возвращает результат detail::status с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает detail::status(p, &ec)
```

<a id="sym-1639410"></a>

## boost::filesystem::symlink_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 169 · function

```
file_status boost::filesystem::symlink_status(path const & p)
```

Возвращает результат detail::symlink_status с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает detail::symlink_status(p)
```

<a id="sym-1639411"></a>

## boost::filesystem::symlink_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 174 · function

```
file_status boost::filesystem::symlink_status(path const & p,system::error_code & ec)
```

Возвращает результат detail::symlink_status с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает detail::symlink_status(p, &ec)
```

<a id="sym-1639412"></a>

## boost::filesystem::exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 179 · function

```
bool boost::filesystem::exists(path const & p)
```

AST · строки 179–182

```
181 Возвращает filesystem::exists(detail::status(p))
```

<a id="sym-1639413"></a>

## boost::filesystem::exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 184 · function

```
bool boost::filesystem::exists(path const & p,system::error_code & ec)
```

AST · строки 184–187

```
186 Возвращает filesystem::exists(detail::status(p, &ec))
```

<a id="sym-1639414"></a>

## boost::filesystem::is_regular_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 189 · function

```
bool boost::filesystem::is_regular_file(path const & p)
```

AST · строки 189–192

```
191 Возвращает filesystem::is_regular_file(detail::status(p))
```

<a id="sym-1639415"></a>

## boost::filesystem::is_regular_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 194 · function

```
bool boost::filesystem::is_regular_file(path const & p,system::error_code & ec)
```

AST · строки 194–197

```
196 Возвращает filesystem::is_regular_file(detail::status(p, &ec))
```

<a id="sym-1639416"></a>

## boost::filesystem::is_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 199 · function

```
bool boost::filesystem::is_directory(path const & p)
```

AST · строки 199–202

```
201 Возвращает filesystem::is_directory(detail::status(p))
```

<a id="sym-1639417"></a>

## boost::filesystem::is_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 204 · function

```
bool boost::filesystem::is_directory(path const & p,system::error_code & ec)
```

AST · строки 204–207

```
206 Возвращает filesystem::is_directory(detail::status(p, &ec))
```

<a id="sym-1639418"></a>

## boost::filesystem::is_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 209 · function

```
bool boost::filesystem::is_symlink(path const & p)
```

AST · строки 209–212

```
211 Возвращает filesystem::is_symlink(detail::symlink_status(p))
```

<a id="sym-1639419"></a>

## boost::filesystem::is_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 214 · function

```
bool boost::filesystem::is_symlink(path const & p,system::error_code & ec)
```

AST · строки 214–217

```
216 Возвращает filesystem::is_symlink(detail::symlink_status(p, &ec))
```

<a id="sym-1639420"></a>

## boost::filesystem::is_block_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 219 · function

```
bool boost::filesystem::is_block_file(path const & p)
```

AST · строки 219–222

```
221 Возвращает filesystem::is_block_file(detail::status(p))
```

<a id="sym-1639421"></a>

## boost::filesystem::is_block_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 224 · function

```
bool boost::filesystem::is_block_file(path const & p,system::error_code & ec)
```

AST · строки 224–227

```
226 Возвращает filesystem::is_block_file(detail::status(p, &ec))
```

<a id="sym-1639422"></a>

## boost::filesystem::is_character_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 229 · function

```
bool boost::filesystem::is_character_file(path const & p)
```

AST · строки 229–232

```
231 Возвращает filesystem::is_character_file(detail::status(p))
```

<a id="sym-1639423"></a>

## boost::filesystem::is_character_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 234 · function

```
bool boost::filesystem::is_character_file(path const & p,system::error_code & ec)
```

AST · строки 234–237

```
236 Возвращает filesystem::is_character_file(detail::status(p, &ec))
```

<a id="sym-1639424"></a>

## boost::filesystem::is_fifo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 239 · function

```
bool boost::filesystem::is_fifo(path const & p)
```

AST · строки 239–242

```
241 Возвращает filesystem::is_fifo(detail::status(p))
```

<a id="sym-1639425"></a>

## boost::filesystem::is_fifo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 244 · function

```
bool boost::filesystem::is_fifo(path const & p,system::error_code & ec)
```

AST · строки 244–247

```
246 Возвращает filesystem::is_fifo(detail::status(p, &ec))
```

<a id="sym-1639426"></a>

## boost::filesystem::is_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 249 · function

```
bool boost::filesystem::is_socket(path const & p)
```

AST · строки 249–252

```
251 Возвращает filesystem::is_socket(detail::status(p))
```

<a id="sym-1639427"></a>

## boost::filesystem::is_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 254 · function

```
bool boost::filesystem::is_socket(path const & p,system::error_code & ec)
```

AST · строки 254–257

```
256 Возвращает filesystem::is_socket(detail::status(p, &ec))
```

<a id="sym-1639428"></a>

## boost::filesystem::is_reparse_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 259 · function

```
bool boost::filesystem::is_reparse_file(path const & p)
```

AST · строки 259–262

```
261 Возвращает filesystem::is_reparse_file(detail::symlink_status(p))
```

<a id="sym-1639429"></a>

## boost::filesystem::is_reparse_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 264 · function

```
bool boost::filesystem::is_reparse_file(path const & p,system::error_code & ec)
```

AST · строки 264–267

```
266 Возвращает filesystem::is_reparse_file(detail::symlink_status(p, &ec))
```

<a id="sym-1639430"></a>

## boost::filesystem::is_other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 269 · function

```
bool boost::filesystem::is_other(path const & p)
```

AST · строки 269–272

```
271 Возвращает filesystem::is_other(detail::status(p))
```

<a id="sym-1639431"></a>

## boost::filesystem::is_other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 274 · function

```
bool boost::filesystem::is_other(path const & p,system::error_code & ec)
```

AST · строки 274–277

```
276 Возвращает filesystem::is_other(detail::status(p, &ec))
```

<a id="sym-1639432"></a>

## boost::filesystem::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 279 · function

```
bool boost::filesystem::is_empty(path const & p)
```

Возвращает результат detail::is_empty с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает detail::is_empty(p)
```

<a id="sym-1639433"></a>

## boost::filesystem::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 284 · function

```
bool boost::filesystem::is_empty(path const & p,system::error_code & ec)
```

Возвращает результат detail::is_empty с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает detail::is_empty(p, &ec)
```

<a id="sym-1639434"></a>

## boost::filesystem::initial_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 295 · function

```
path boost::filesystem::initial_path()
```

Возвращает результат detail::initial_path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает detail::initial_path()
```

<a id="sym-1639435"></a>

## boost::filesystem::initial_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 300 · function

```
path boost::filesystem::initial_path(system::error_code & ec)
```

Возвращает результат detail::initial_path с аргументами &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает detail::initial_path(&ec)
```

<a id="sym-1639436"></a>

## boost::filesystem::initial_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 306 · function

```
path boost::filesystem::initial_path()
```

Возвращает результат initial_path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает initial_path()
```

<a id="sym-1639437"></a>

## boost::filesystem::initial_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 311 · function

```
path boost::filesystem::initial_path(system::error_code & ec)
```

Возвращает результат detail::initial_path с аргументами &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает detail::initial_path(&ec)
```

<a id="sym-1639438"></a>

## boost::filesystem::current_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 316 · function

```
path boost::filesystem::current_path()
```

Возвращает результат detail::current_path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает detail::current_path()
```

<a id="sym-1639439"></a>

## boost::filesystem::current_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 321 · function

```
path boost::filesystem::current_path(system::error_code & ec)
```

Возвращает результат detail::current_path с аргументами &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает detail::current_path(&ec)
```

<a id="sym-1639440"></a>

## boost::filesystem::current_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 326 · function

```
void boost::filesystem::current_path(path const & p)
```

Передаёт управление detail::current_path с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает detail::current_path(p)
```

<a id="sym-1639441"></a>

## boost::filesystem::current_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 331 · function

```
void boost::filesystem::current_path(path const & p,system::error_code & ec)
```

Передаёт управление detail::current_path с аргументами p, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает detail::current_path(p, &ec)
```

<a id="sym-1639442"></a>

## boost::filesystem::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 336 · function

```
void boost::filesystem::copy(path const & from,path const & to)
```

Передаёт управление detail::copy с аргументами from, to, copy_options::none. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает detail::copy(from, to, copy_options::none)
```

<a id="sym-1639443"></a>

## boost::filesystem::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 341 · function

```
void boost::filesystem::copy(path const & from,path const & to,system::error_code & ec)
```

Передаёт управление detail::copy с аргументами from, to, copy_options::none, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает detail::copy(from, to, copy_options::none, &ec)
```

<a id="sym-1639444"></a>

## boost::filesystem::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 346 · function

```
void boost::filesystem::copy(path const & from,path const & to,copy_options options)
```

Передаёт управление detail::copy с аргументами from, to, options. Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает detail::copy(from, to, options)
```

<a id="sym-1639445"></a>

## boost::filesystem::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 351 · function

```
void boost::filesystem::copy(path const & from,path const & to,copy_options options,system::error_code & ec)
```

Передаёт управление detail::copy с аргументами from, to, options, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает detail::copy(from, to, options, &ec)
```

<a id="sym-1639446"></a>

## boost::filesystem::copy_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 356 · function

```
bool boost::filesystem::copy_file(path const & from,path const & to)
```

Возвращает результат detail::copy_file с аргументами from, to, copy_options::none. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает detail::copy_file(from, to, copy_options::none)
```

<a id="sym-1639447"></a>

## boost::filesystem::copy_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 361 · function

```
bool boost::filesystem::copy_file(path const & from,path const & to,system::error_code & ec)
```

Возвращает результат detail::copy_file с аргументами from, to, copy_options::none, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает detail::copy_file(from, to, copy_options::none, &ec)
```

<a id="sym-1639448"></a>

## boost::filesystem::copy_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 366 · function

```
bool boost::filesystem::copy_file(path const & from,path const & to,copy_options options)
```

Возвращает результат detail::copy_file с аргументами from, to, options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает detail::copy_file(from, to, options)
```

<a id="sym-1639449"></a>

## boost::filesystem::copy_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 371 · function

```
bool boost::filesystem::copy_file(path const & from,path const & to,copy_options options,system::error_code & ec)
```

Возвращает результат detail::copy_file с аргументами from, to, options, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает detail::copy_file(from, to, options, &ec)
```

<a id="sym-1639450"></a>

## boost::filesystem::copy_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 376 · function

```
void boost::filesystem::copy_symlink(path const & existing_symlink,path const & new_symlink)
```

Передаёт управление detail::copy_symlink с аргументами existing_symlink, new_symlink. Сам вызов записан как отдельная инструкция.

AST · строки 376–379

```
378 Вызывает detail::copy_symlink(existing_symlink, new_symlink)
```

<a id="sym-1639451"></a>

## boost::filesystem::copy_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 381 · function

```
void boost::filesystem::copy_symlink(path const & existing_symlink,path const & new_symlink,system::error_code & ec)
```

Передаёт управление detail::copy_symlink с аргументами existing_symlink, new_symlink, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 381–384

```
383 Вызывает detail::copy_symlink(existing_symlink, new_symlink, &ec)
```

<a id="sym-1639452"></a>

## boost::filesystem::create_directories

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 386 · function

```
bool boost::filesystem::create_directories(path const & p)
```

Возвращает результат detail::create_directories с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает detail::create_directories(p)
```

<a id="sym-1639453"></a>

## boost::filesystem::create_directories

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 391 · function

```
bool boost::filesystem::create_directories(path const & p,system::error_code & ec)
```

Возвращает результат detail::create_directories с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает detail::create_directories(p, &ec)
```

<a id="sym-1639454"></a>

## boost::filesystem::create_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 396 · function

```
bool boost::filesystem::create_directory(path const & p)
```

Возвращает результат detail::create_directory с аргументами p, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает detail::create_directory(p, nullptr)
```

<a id="sym-1639455"></a>

## boost::filesystem::create_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 401 · function

```
bool boost::filesystem::create_directory(path const & p,system::error_code & ec)
```

Возвращает результат detail::create_directory с аргументами p, nullptr, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает detail::create_directory(p, nullptr, &ec)
```

<a id="sym-1639456"></a>

## boost::filesystem::create_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 406 · function

```
bool boost::filesystem::create_directory(path const & p,path const & existing)
```

Возвращает результат detail::create_directory с аргументами p, &existing. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает detail::create_directory(p, &existing)
```

<a id="sym-1639457"></a>

## boost::filesystem::create_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 411 · function

```
bool boost::filesystem::create_directory(path const & p,path const & existing,system::error_code & ec)
```

Возвращает результат detail::create_directory с аргументами p, &existing, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает detail::create_directory(p, &existing, &ec)
```

<a id="sym-1639458"></a>

## boost::filesystem::create_directory_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 416 · function

```
void boost::filesystem::create_directory_symlink(path const & to,path const & from)
```

Передаёт управление detail::create_directory_symlink с аргументами to, from. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает detail::create_directory_symlink(to, from)
```

<a id="sym-1639459"></a>

## boost::filesystem::create_directory_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 421 · function

```
void boost::filesystem::create_directory_symlink(path const & to,path const & from,system::error_code & ec)
```

Передаёт управление detail::create_directory_symlink с аргументами to, from, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 421–424

```
423 Вызывает detail::create_directory_symlink(to, from, &ec)
```

<a id="sym-1639460"></a>

## boost::filesystem::create_hard_link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 426 · function

```
void boost::filesystem::create_hard_link(path const & to,path const & new_hard_link)
```

Передаёт управление detail::create_hard_link с аргументами to, new_hard_link. Сам вызов записан как отдельная инструкция.

AST · строки 426–429

```
428 Вызывает detail::create_hard_link(to, new_hard_link)
```

<a id="sym-1639461"></a>

## boost::filesystem::create_hard_link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 431 · function

```
void boost::filesystem::create_hard_link(path const & to,path const & new_hard_link,system::error_code & ec)
```

Передаёт управление detail::create_hard_link с аргументами to, new_hard_link, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 431–434

```
433 Вызывает detail::create_hard_link(to, new_hard_link, &ec)
```

<a id="sym-1639462"></a>

## boost::filesystem::create_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 436 · function

```
void boost::filesystem::create_symlink(path const & to,path const & new_symlink)
```

Передаёт управление detail::create_symlink с аргументами to, new_symlink. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает detail::create_symlink(to, new_symlink)
```

<a id="sym-1639463"></a>

## boost::filesystem::create_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 441 · function

```
void boost::filesystem::create_symlink(path const & to,path const & new_symlink,system::error_code & ec)
```

Передаёт управление detail::create_symlink с аргументами to, new_symlink, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 441–444

```
443 Вызывает detail::create_symlink(to, new_symlink, &ec)
```

<a id="sym-1639464"></a>

## boost::filesystem::file_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 446 · function

```
boost::uintmax_t boost::filesystem::file_size(path const & p)
```

Возвращает результат detail::file_size с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает detail::file_size(p)
```

<a id="sym-1639465"></a>

## boost::filesystem::file_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 451 · function

```
boost::uintmax_t boost::filesystem::file_size(path const & p,system::error_code & ec)
```

Возвращает результат detail::file_size с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает detail::file_size(p, &ec)
```

<a id="sym-1639466"></a>

## boost::filesystem::hard_link_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 456 · function

```
boost::uintmax_t boost::filesystem::hard_link_count(path const & p)
```

Возвращает результат detail::hard_link_count с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает detail::hard_link_count(p)
```

<a id="sym-1639467"></a>

## boost::filesystem::hard_link_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 461 · function

```
boost::uintmax_t boost::filesystem::hard_link_count(path const & p,system::error_code & ec)
```

Возвращает результат detail::hard_link_count с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает detail::hard_link_count(p, &ec)
```

<a id="sym-1639468"></a>

## boost::filesystem::creation_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 466 · function

```
std::time_t boost::filesystem::creation_time(path const & p)
```

Возвращает результат detail::creation_time с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–469

```
468 Возвращает detail::creation_time(p)
```

<a id="sym-1639469"></a>

## boost::filesystem::creation_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 471 · function

```
std::time_t boost::filesystem::creation_time(path const & p,system::error_code & ec)
```

Возвращает результат detail::creation_time с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает detail::creation_time(p, &ec)
```

<a id="sym-1639470"></a>

## boost::filesystem::last_write_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 476 · function

```
std::time_t boost::filesystem::last_write_time(path const & p)
```

Возвращает результат detail::last_write_time с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает detail::last_write_time(p)
```

<a id="sym-1639471"></a>

## boost::filesystem::last_write_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 481 · function

```
std::time_t boost::filesystem::last_write_time(path const & p,system::error_code & ec)
```

Возвращает результат detail::last_write_time с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает detail::last_write_time(p, &ec)
```

<a id="sym-1639472"></a>

## boost::filesystem::last_write_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 486 · function

```
void boost::filesystem::last_write_time(path const & p,const std::time_t new_time)
```

Передаёт управление detail::last_write_time с аргументами p, new_time. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает detail::last_write_time(p, new_time)
```

<a id="sym-1639473"></a>

## boost::filesystem::last_write_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 491 · function

```
void boost::filesystem::last_write_time(path const & p,const std::time_t new_time,system::error_code & ec)
```

Передаёт управление detail::last_write_time с аргументами p, new_time, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 491–494

```
493 Вызывает detail::last_write_time(p, new_time, &ec)
```

<a id="sym-1639474"></a>

## boost::filesystem::permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 496 · function

```
void boost::filesystem::permissions(path const & p,perms prms)
```

Передаёт управление detail::permissions с аргументами p, prms. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает detail::permissions(p, prms)
```

<a id="sym-1639475"></a>

## boost::filesystem::permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 501 · function

```
void boost::filesystem::permissions(path const & p,perms prms,system::error_code & ec)
```

Передаёт управление detail::permissions с аргументами p, prms, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает detail::permissions(p, prms, &ec)
```

<a id="sym-1639476"></a>

## boost::filesystem::read_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 506 · function

```
path boost::filesystem::read_symlink(path const & p)
```

Возвращает результат detail::read_symlink с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает detail::read_symlink(p)
```

<a id="sym-1639477"></a>

## boost::filesystem::read_symlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 511 · function

```
path boost::filesystem::read_symlink(path const & p,system::error_code & ec)
```

Возвращает результат detail::read_symlink с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–514

```
513 Возвращает detail::read_symlink(p, &ec)
```

<a id="sym-1639478"></a>

## boost::filesystem::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 516 · function

```
bool boost::filesystem::remove(path const & p)
```

Возвращает результат detail::remove с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает detail::remove(p)
```

<a id="sym-1639479"></a>

## boost::filesystem::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 521 · function

```
bool boost::filesystem::remove(path const & p,system::error_code & ec)
```

Возвращает результат detail::remove с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает detail::remove(p, &ec)
```

<a id="sym-1639480"></a>

## boost::filesystem::remove_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 526 · function

```
boost::uintmax_t boost::filesystem::remove_all(path const & p)
```

Возвращает результат detail::remove_all с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–529

```
528 Возвращает detail::remove_all(p)
```

<a id="sym-1639481"></a>

## boost::filesystem::remove_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 531 · function

```
boost::uintmax_t boost::filesystem::remove_all(path const & p,system::error_code & ec)
```

Возвращает результат detail::remove_all с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–534

```
533 Возвращает detail::remove_all(p, &ec)
```

<a id="sym-1639482"></a>

## boost::filesystem::rename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 536 · function

```
void boost::filesystem::rename(path const & old_p,path const & new_p)
```

Передаёт управление detail::rename с аргументами old_p, new_p. Сам вызов записан как отдельная инструкция.

AST · строки 536–539

```
538 Вызывает detail::rename(old_p, new_p)
```

<a id="sym-1639483"></a>

## boost::filesystem::rename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 541 · function

```
void boost::filesystem::rename(path const & old_p,path const & new_p,system::error_code & ec)
```

Передаёт управление detail::rename с аргументами old_p, new_p, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 541–544

```
543 Вызывает detail::rename(old_p, new_p, &ec)
```

<a id="sym-1639484"></a>

## boost::filesystem::resize_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 547 · function

```
void boost::filesystem::resize_file(path const & p,uintmax_t size)
```

Передаёт управление detail::resize_file с аргументами p, size. Сам вызов записан как отдельная инструкция.

AST · строки 547–550

```
549 Вызывает detail::resize_file(p, size)
```

<a id="sym-1639485"></a>

## boost::filesystem::resize_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 552 · function

```
void boost::filesystem::resize_file(path const & p,uintmax_t size,system::error_code & ec)
```

Передаёт управление detail::resize_file с аргументами p, size, &ec. Сам вызов записан как отдельная инструкция.

AST · строки 552–555

```
554 Вызывает detail::resize_file(p, size, &ec)
```

<a id="sym-1639486"></a>

## boost::filesystem::relative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 557 · function

```
path boost::filesystem::relative(path const & p,path const & base=current_path ())
```

Возвращает результат detail::relative с аргументами p, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает detail::relative(p, base)
```

<a id="sym-1639487"></a>

## boost::filesystem::relative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 562 · function

```
path boost::filesystem::relative(path const & p,system::error_code & ec)
```

AST · строки 562–568

```
564 Объявляет — path base = current_path(ec);
565 Если (ec)
566   Возвращает path()
567 Возвращает detail::relative(p, base, &ec)
```

<a id="sym-1639488"></a>

## boost::filesystem::relative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 570 · function

```
path boost::filesystem::relative(path const & p,path const & base,system::error_code & ec)
```

Возвращает результат detail::relative с аргументами p, base, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает detail::relative(p, base, &ec)
```

<a id="sym-1639489"></a>

## boost::filesystem::space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 575 · function

```
space_info boost::filesystem::space(path const & p)
```

Возвращает результат detail::space с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает detail::space(p)
```

<a id="sym-1639490"></a>

## boost::filesystem::space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 580 · function

```
space_info boost::filesystem::space(path const & p,system::error_code & ec)
```

Возвращает результат detail::space с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–583

```
582 Возвращает detail::space(p, &ec)
```

<a id="sym-1639491"></a>

## boost::filesystem::system_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 585 · function

```
path boost::filesystem::system_complete(path const & p)
```

Возвращает результат detail::system_complete с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает detail::system_complete(p)
```

<a id="sym-1639492"></a>

## boost::filesystem::system_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 590 · function

```
path boost::filesystem::system_complete(path const & p,system::error_code & ec)
```

Возвращает результат detail::system_complete с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает detail::system_complete(p, &ec)
```

<a id="sym-1639493"></a>

## boost::filesystem::temp_directory_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 595 · function

```
path boost::filesystem::temp_directory_path()
```

Возвращает результат detail::temp_directory_path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–598

```
597 Возвращает detail::temp_directory_path()
```

<a id="sym-1639494"></a>

## boost::filesystem::temp_directory_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 600 · function

```
path boost::filesystem::temp_directory_path(system::error_code & ec)
```

Возвращает результат detail::temp_directory_path с аргументами &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает detail::temp_directory_path(&ec)
```

<a id="sym-1639495"></a>

## boost::filesystem::unique_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 605 · function

```
path boost::filesystem::unique_path(path const & p=L"%%%%-%%%%-%%%%-%%%%")
```

Возвращает результат detail::unique_path с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 605–614

```
613 Возвращает detail::unique_path(p)
```

<a id="sym-1639496"></a>

## boost::filesystem::unique_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 616 · function

```
path boost::filesystem::unique_path(system::error_code & ec)
```

AST с фрагментами · строки 616–627

```
618 Фрагмент с неоднозначным синтаксисом — return detail::unique_path (
620 Ветка препроцессора — #if defined(BOOST_WINDOWS_API)
621   Операция — L"%%%%-%%%%-%%%%-%%%%", #else "%%%%-%%%%-%%%%-%%%%", #endif &ec
```

<a id="sym-1639497"></a>

## boost::filesystem::unique_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 629 · function

```
path boost::filesystem::unique_path(path const & p,system::error_code & ec)
```

Возвращает результат detail::unique_path с аргументами p, &ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–632

```
631 Возвращает detail::unique_path(p, &ec)
```

<a id="sym-1639498"></a>

## boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::absolute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 636 · function

```
path boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::absolute(path const & p,path const & base=current_path ())
```

AST · строки 636–639

```
638 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::absolute)(p, base)
```

<a id="sym-1639499"></a>

## boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::absolute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 641 · function

```
path boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::absolute(path const & p,system::error_code & ec)
```

AST · строки 641–647

```
643 Объявляет — path base = current_path(ec);
644 Если (ec)
645   Возвращает path()
646 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::absolute)(p, base, &ec)
```

<a id="sym-1639500"></a>

## boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::absolute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 649 · function

```
path boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::absolute(path const & p,path const & base,system::error_code & ec)
```

AST · строки 649–652

```
651 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::absolute)(p, base, &ec)
```

<a id="sym-1639501"></a>

## boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::canonical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 654 · function

```
path boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::canonical(path const & p,path const & base=current_path ())
```

AST · строки 654–657

```
656 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::canonical)(p, base)
```

<a id="sym-1639502"></a>

## boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::canonical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 659 · function

```
path boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::canonical(path const & p,system::error_code & ec)
```

AST · строки 659–665

```
661 Объявляет — path base = current_path(ec);
662 Если (ec)
663   Возвращает path()
664 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::canonical)(p, base, &ec)
```

<a id="sym-1639503"></a>

## boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::canonical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 667 · function

```
path boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::canonical(path const & p,path const & base,system::error_code & ec)
```

AST · строки 667–670

```
669 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::canonical)(p, base, &ec)
```

<a id="sym-1639504"></a>

## boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 672 · function

```
bool boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::equivalent(path const & p1,path const & p2)
```

AST · строки 672–675

```
674 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::equivalent)(p1, p2)
```

<a id="sym-1639505"></a>

## boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 677 · function

```
bool boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::equivalent(path const & p1,path const & p2,system::error_code & ec)
```

AST · строки 677–680

```
679 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::equivalent)(p1, p2, &ec)
```

<a id="sym-1639506"></a>

## boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::weakly_canonical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 682 · function

```
path boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::weakly_canonical(path const & p,path const & base=current_path ())
```

AST · строки 682–685

```
684 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::weakly_canonical)(p, base)
```

<a id="sym-1639507"></a>

## boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::weakly_canonical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 687 · function

```
path boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::weakly_canonical(path const & p,system::error_code & ec)
```

AST · строки 687–693

```
689 Объявляет — path base = current_path(ec);
690 Если (ec)
691   Возвращает path()
692 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::weakly_canonical)(p, base, &ec)
```

<a id="sym-1639508"></a>

## boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::weakly_canonical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 695 · function

```
path boost::filesystem::BOOST_FILESYSTEM_VERSION_NAMESPACE::weakly_canonical(path const & p,path const & base,system::error_code & ec)
```

AST · строки 695–698

```
697 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::weakly_canonical)(p, base, &ec)
```

<a id="sym-1639509"></a>

## boost::filesystem::detail::possible_large_file_size_support

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/operations.hpp, строка 715 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::detail::possible_large_file_size_support()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639510"></a>

## boost::filesystem::detail::path_algorithms::has_filename_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 89 · prototype

```
bool boost::filesystem::detail::path_algorithms::has_filename_v3(path const & p)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639732)

<a id="sym-1639511"></a>

## boost::filesystem::detail::path_algorithms::has_filename_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 90 · prototype

```
bool boost::filesystem::detail::path_algorithms::has_filename_v4(path const & p)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639733)

<a id="sym-1639512"></a>

## boost::filesystem::detail::path_algorithms::filename_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 91 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::path_algorithms::filename_v3(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639513"></a>

## boost::filesystem::detail::path_algorithms::filename_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 92 · prototype

```
path boost::filesystem::detail::path_algorithms::filename_v4(path const & p)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639734)

<a id="sym-1639514"></a>

## boost::filesystem::detail::path_algorithms::stem_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 94 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::path_algorithms::stem_v3(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639515"></a>

## boost::filesystem::detail::path_algorithms::stem_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 95 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::path_algorithms::stem_v4(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639516"></a>

## boost::filesystem::detail::path_algorithms::extension_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 96 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::path_algorithms::extension_v3(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639517"></a>

## boost::filesystem::detail::path_algorithms::extension_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 97 · prototype

```
path boost::filesystem::detail::path_algorithms::extension_v4(path const & p)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639735)

<a id="sym-1639518"></a>

## boost::filesystem::detail::path_algorithms::remove_filename_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 99 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_algorithms::remove_filename_v3(path & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639519"></a>

## boost::filesystem::detail::path_algorithms::remove_filename_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 100 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_algorithms::remove_filename_v4(path & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639520"></a>

## boost::filesystem::detail::path_algorithms::replace_extension_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 102 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_algorithms::replace_extension_v3(path & p,path const & new_extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639521"></a>

## boost::filesystem::detail::path_algorithms::replace_extension_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 103 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_algorithms::replace_extension_v4(path & p,path const & new_extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639522"></a>

## boost::filesystem::detail::path_algorithms::lexically_normal_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 105 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::path_algorithms::lexically_normal_v3(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639523"></a>

## boost::filesystem::detail::path_algorithms::lexically_normal_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 106 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::path_algorithms::lexically_normal_v4(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639524"></a>

## boost::filesystem::detail::path_algorithms::generic_path_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 108 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::path_algorithms::generic_path_v3(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639525"></a>

## boost::filesystem::detail::path_algorithms::generic_path_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 109 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::detail::path_algorithms::generic_path_v4(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639526"></a>

## boost::filesystem::detail::path_algorithms::make_preferred_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 112 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_algorithms::make_preferred_v3(path & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639527"></a>

## boost::filesystem::detail::path_algorithms::make_preferred_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 113 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_algorithms::make_preferred_v4(path & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639528"></a>

## boost::filesystem::detail::path_algorithms::compare_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 116 · prototype

```
BOOST_FILESYSTEM_DECL int boost::filesystem::detail::path_algorithms::compare_v3(path const & left,path const & right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639529"></a>

## boost::filesystem::detail::path_algorithms::compare_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 117 · prototype

```
BOOST_FILESYSTEM_DECL int boost::filesystem::detail::path_algorithms::compare_v4(path const & left,path const & right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639530"></a>

## boost::filesystem::detail::path_algorithms::append_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 119 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_algorithms::append_v3(path & p,const value_type * b,const value_type * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639531"></a>

## boost::filesystem::detail::path_algorithms::append_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 120 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_algorithms::append_v4(path & p,const value_type * b,const value_type * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639532"></a>

## boost::filesystem::detail::path_algorithms::append_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 121 · prototype

```
void boost::filesystem::detail::path_algorithms::append_v4(path & left,path const & right)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639736)

<a id="sym-1639533"></a>

## boost::filesystem::detail::path_algorithms::append_separator_if_needed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 125 · prototype

```
BOOST_FILESYSTEM_DECL string_type::size_type boost::filesystem::detail::path_algorithms::append_separator_if_needed(path & p)
```

Комментарий исходника

```
Returns: If separator is to be appended, m_pathname.size() before append. Otherwise 0.
Note: An append is never performed if size()==0, so a returned 0 is unambiguous.
```

<a id="sym-1639534"></a>

## boost::filesystem::detail::path_algorithms::erase_redundant_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 126 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_algorithms::erase_redundant_separator(path & p,string_type::size_type sep_pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639535"></a>

## boost::filesystem::detail::path_algorithms::find_root_name_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 128 · prototype

```
BOOST_FILESYSTEM_DECL string_type::size_type boost::filesystem::detail::path_algorithms::find_root_name_size(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639536"></a>

## boost::filesystem::detail::path_algorithms::find_root_path_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 129 · prototype

```
BOOST_FILESYSTEM_DECL string_type::size_type boost::filesystem::detail::path_algorithms::find_root_path_size(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639537"></a>

## boost::filesystem::detail::path_algorithms::find_root_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 130 · prototype

```
BOOST_FILESYSTEM_DECL substring boost::filesystem::detail::path_algorithms::find_root_directory(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639538"></a>

## boost::filesystem::detail::path_algorithms::find_relative_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 131 · prototype

```
BOOST_FILESYSTEM_DECL substring boost::filesystem::detail::path_algorithms::find_relative_path(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639539"></a>

## boost::filesystem::detail::path_algorithms::find_parent_path_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 132 · prototype

```
BOOST_FILESYSTEM_DECL string_type::size_type boost::filesystem::detail::path_algorithms::find_parent_path_size(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639540"></a>

## boost::filesystem::detail::path_algorithms::find_filename_v4_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 133 · prototype

```
BOOST_FILESYSTEM_DECL string_type::size_type boost::filesystem::detail::path_algorithms::find_filename_v4_size(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639541"></a>

## boost::filesystem::detail::path_algorithms::find_extension_v4_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 134 · prototype

```
BOOST_FILESYSTEM_DECL string_type::size_type boost::filesystem::detail::path_algorithms::find_extension_v4_size(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639542"></a>

## boost::filesystem::detail::path_algorithms::lex_compare_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 136 · prototype

```
BOOST_FILESYSTEM_DECL int boost::filesystem::detail::path_algorithms::lex_compare_v3(path_detail::path_iterator first1,path_detail::path_iterator const & last1,path_detail::path_iterator first2,path_detail::path_iterator const & last2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639543"></a>

## boost::filesystem::detail::path_algorithms::lex_compare_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 141 · prototype

```
BOOST_FILESYSTEM_DECL int boost::filesystem::detail::path_algorithms::lex_compare_v4(path_detail::path_iterator first1,path_detail::path_iterator const & last1,path_detail::path_iterator first2,path_detail::path_iterator const & last2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639544"></a>

## boost::filesystem::detail::path_algorithms::increment_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 147 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_algorithms::increment_v3(path_detail::path_iterator & it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639545"></a>

## boost::filesystem::detail::path_algorithms::increment_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 148 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_algorithms::increment_v4(path_detail::path_iterator & it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639546"></a>

## boost::filesystem::detail::path_algorithms::decrement_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 149 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_algorithms::decrement_v3(path_detail::path_iterator & it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639547"></a>

## boost::filesystem::detail::path_algorithms::decrement_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 150 · prototype

```
BOOST_FILESYSTEM_DECL void boost::filesystem::detail::path_algorithms::decrement_v4(path_detail::path_iterator & it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639548"></a>

## boost::filesystem::path::assign_op::assign_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 247 · function

```
boost::filesystem::path::assign_op::assign_op(path & self)
```

AST · строки 247–247

```
247 Инициализирует — : m_self(self)
247 Пустое тело функции.
```

<a id="sym-1639549"></a>

## boost::filesystem::path::assign_op::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 249 · function

```
result_type boost::filesystem::path::assign_op::operator () (const value_type * source,const value_type * source_end,const codecvt_type * =nullptr) const
```

Передаёт управление m_self.m_pathname.assign с аргументами source, source_end. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает m_self.m_pathname.assign(source, source_end)
```

<a id="sym-1639550"></a>

## boost::filesystem::path::assign_op::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 255 · function

```
result_type boost::filesystem::path::assign_op::operator () (const OtherChar * source,const OtherChar * source_end,const codecvt_type * cvt=nullptr) const
```

AST · строки 255–259

```
257 Вызывает m_self.m_pathname.clear()
258 Вызывает detail::path_traits::convert(source, source_end, m_self.m_pathname, cvt)
```

<a id="sym-1639551"></a>

## boost::filesystem::path::concat_op::concat_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 271 · function

```
boost::filesystem::path::concat_op::concat_op(path & self)
```

AST · строки 271–271

```
271 Инициализирует — : m_self(self)
271 Пустое тело функции.
```

<a id="sym-1639552"></a>

## boost::filesystem::path::concat_op::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 273 · function

```
result_type boost::filesystem::path::concat_op::operator () (const value_type * source,const value_type * source_end,const codecvt_type * =nullptr) const
```

Передаёт управление m_self.m_pathname.append с аргументами source, source_end. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает m_self.m_pathname.append(source, source_end)
```

<a id="sym-1639553"></a>

## boost::filesystem::path::concat_op::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 279 · function

```
result_type boost::filesystem::path::concat_op::operator () (const OtherChar * source,const OtherChar * source_end,const codecvt_type * cvt=nullptr) const
```

Передаёт управление detail::path_traits::convert с аргументами source, source_end, m_self.m_pathname, cvt. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает detail::path_traits::convert(source, source_end, m_self.m_pathname, cvt)
```

<a id="sym-1639554"></a>

## boost::filesystem::path::append_op::append_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 294 · function

```
boost::filesystem::path::append_op::append_op(path & self)
```

AST · строки 294–294

```
294 Инициализирует — : m_self(self)
294 Пустое тело функции.
```

<a id="sym-1639555"></a>

## boost::filesystem::path::append_op::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 296 · function

```
BOOST_FORCEINLINE result_type boost::filesystem::path::append_op::operator () (const value_type * source,const value_type * source_end,const codecvt_type * =nullptr) const
```

Передаёт управление m_self.append с аргументами source, source_end. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает m_self.append(source, source_end)
```

<a id="sym-1639556"></a>

## boost::filesystem::path::append_op::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 302 · function

```
BOOST_FORCEINLINE result_type boost::filesystem::path::append_op::operator () (const OtherChar * source,const OtherChar * source_end,const codecvt_type * cvt=nullptr) const
```

AST · строки 302–307

```
304 Объявляет — string_type src;
305 Вызывает detail::path_traits::convert(source, source_end, src, cvt)
306 Вызывает m_self.append(src.data(), src.data() + src.size())
```

<a id="sym-1639557"></a>

## boost::filesystem::path::compare_op::compare_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 319 · function

```
boost::filesystem::path::compare_op::compare_op(path const & self)
```

AST · строки 319–319

```
319 Инициализирует — : m_self(self)
319 Пустое тело функции.
```

<a id="sym-1639558"></a>

## boost::filesystem::path::compare_op::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 321 · prototype

```
result_type boost::filesystem::path::compare_op::operator () (const value_type * source,const value_type * source_end,const codecvt_type * =nullptr) const
```

[Разбор связанной реализации](symbols-1640.md#sym-1639737)

<a id="sym-1639559"></a>

## boost::filesystem::path::compare_op::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 324 · prototype

```
result_type boost::filesystem::path::compare_op::operator () (const OtherChar * source,const OtherChar * source_end,const codecvt_type * cvt=nullptr) const
```

[Разбор связанной реализации](symbols-1640.md#sym-1639738)

<a id="sym-1639560"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 336 · function

```
boost::filesystem::path::path()
```

AST · строки 336–336

```
336 Пустое тело функции.
```

<a id="sym-1639561"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 337 · function

```
boost::filesystem::path::path(path const & p)
```

AST · строки 337–337

```
337 Инициализирует — : m_pathname(p.m_pathname)
337 Пустое тело функции.
```

<a id="sym-1639562"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 338 · function

```
boost::filesystem::path::path(path const & p,codecvt_type const &)
```

AST · строки 338–338

```
338 Инициализирует — : m_pathname(p.m_pathname)
338 Пустое тело функции.
```

<a id="sym-1639563"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 340 · function

```
boost::filesystem::path::path(const value_type * s)
```

AST · строки 340–340

```
340 Инициализирует — : m_pathname(s)
340 Пустое тело функции.
```

<a id="sym-1639564"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 341 · function

```
boost::filesystem::path::path(const value_type * s,codecvt_type const &)
```

AST · строки 341–341

```
341 Инициализирует — : m_pathname(s)
341 Пустое тело функции.
```

<a id="sym-1639565"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 342 · function

```
boost::filesystem::path::path(string_type const & s)
```

AST · строки 342–342

```
342 Инициализирует — : m_pathname(s)
342 Пустое тело функции.
```

<a id="sym-1639566"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 343 · function

```
boost::filesystem::path::path(string_type const & s,codecvt_type const &)
```

AST · строки 343–343

```
343 Инициализирует — : m_pathname(s)
343 Пустое тело функции.
```

<a id="sym-1639567"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 345 · function

```
boost::filesystem::path::path(std::basic_string_view<value_type> const & s)
```

AST · строки 345–345

```
345 Инициализирует — : m_pathname(s)
345 Пустое тело функции.
```

<a id="sym-1639568"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 346 · function

```
boost::filesystem::path::path(std::basic_string_view<value_type> const & s,codecvt_type const &)
```

AST · строки 346–346

```
346 Инициализирует — : m_pathname(s)
346 Пустое тело функции.
```

<a id="sym-1639569"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 358 · function

```
boost::filesystem::path::path(Source const & source)
```

Передаёт управление assign с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает assign(source)
```

<a id="sym-1639570"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 372 · function

```
boost::filesystem::path::path(Source const & source,codecvt_type const & cvt)
```

Передаёт управление assign с аргументами source, cvt. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает assign(source, cvt)
```

<a id="sym-1639571"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 377 · function

```
boost::filesystem::path::path(path && p)
```

AST · строки 377–379

```
377 Инициализирует — : m_pathname(static_cast< string_type&& >(p.m_pathname))
378 Пустое тело функции.
```

<a id="sym-1639572"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 380 · function

```
boost::filesystem::path::path(path && p,codecvt_type const &)
```

AST · строки 380–382

```
380 Инициализирует — : m_pathname(static_cast< string_type&& >(p.m_pathname))
381 Пустое тело функции.
```

<a id="sym-1639573"></a>

## boost::filesystem::path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 383 · function

```
path & boost::filesystem::path::operator =(path && p)
```

Границы Ctags · строки 383–387

```
385 Записывает в m_pathname значение static_cast< string_type&& >(p.m_pathname)
386 Возвращает *this
```

<a id="sym-1639574"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 388 · function

```
path & boost::filesystem::path::assign(path && p)
```

Границы Ctags · строки 388–392

```
390 Записывает в m_pathname значение static_cast< string_type&& >(p.m_pathname)
391 Возвращает *this
```

<a id="sym-1639575"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 393 · function

```
path & boost::filesystem::path::assign(path && p,codecvt_type const &)
```

Границы Ctags · строки 393–397

```
395 Записывает в m_pathname значение static_cast< string_type&& >(p.m_pathname)
396 Возвращает *this
```

<a id="sym-1639576"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 399 · function

```
boost::filesystem::path::path(string_type && s)
```

AST · строки 399–401

```
399 Инициализирует — : m_pathname(static_cast< string_type&& >(s))
400 Пустое тело функции.
```

<a id="sym-1639577"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 402 · function

```
boost::filesystem::path::path(string_type && s,codecvt_type const &)
```

AST · строки 402–404

```
402 Инициализирует — : m_pathname(static_cast< string_type&& >(s))
403 Пустое тело функции.
```

<a id="sym-1639578"></a>

## boost::filesystem::path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 405 · function

```
path & boost::filesystem::path::operator =(string_type && p)
```

Границы Ctags · строки 405–409

```
407 Записывает в m_pathname значение static_cast< string_type&& >(p)
408 Возвращает *this
```

<a id="sym-1639579"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 410 · function

```
path & boost::filesystem::path::assign(string_type && p)
```

Границы Ctags · строки 410–414

```
412 Записывает в m_pathname значение static_cast< string_type&& >(p)
413 Возвращает *this
```

<a id="sym-1639580"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 415 · function

```
path & boost::filesystem::path::assign(string_type && p,codecvt_type const &)
```

Границы Ctags · строки 415–419

```
417 Записывает в m_pathname значение static_cast< string_type&& >(p)
418 Возвращает *this
```

<a id="sym-1639581"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 421 · function

```
boost::filesystem::path::path(const value_type * begin,const value_type * end)
```

AST · строки 421–421

```
421 Инициализирует — : m_pathname(begin, end)
421 Пустое тело функции.
```

<a id="sym-1639582"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 422 · function

```
boost::filesystem::path::path(const value_type * begin,const value_type * end,codecvt_type const &)
```

AST · строки 422–422

```
422 Инициализирует — : m_pathname(begin, end)
422 Пустое тело функции.
```

<a id="sym-1639583"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 433 · function

```
boost::filesystem::path::path(InputIterator begin,InputIterator end)
```

AST · строки 433–441

```
435 Если (begin != end)
437   Операция — typedef std::basic_string< typename std::iterator_traits< InputIterator >::value_type > source_t;
438   Объявляет — source_t source(begin, end);
439   Вызывает assign(static_cast< source_t&& >(source))
```

<a id="sym-1639584"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 452 · function

```
boost::filesystem::path::path(InputIterator begin,InputIterator end,codecvt_type const & cvt)
```

AST · строки 452–460

```
454 Если (begin != end)
456   Операция — typedef std::basic_string< typename std::iterator_traits< InputIterator >::value_type > source_t;
457   Объявляет — source_t source(begin, end);
458   Вызывает assign(static_cast< source_t&& >(source), cvt)
```

<a id="sym-1639585"></a>

## boost::filesystem::path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 462 · prototype

```
boost::filesystem::path::path(std::nullptr_t)
```

Явное объявление · строки 462–462

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1639586"></a>

## boost::filesystem::path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 463 · prototype

```
path & boost::filesystem::path::operator =(std::nullptr_t)
```

Явное объявление · строки 463–463

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1639587"></a>

## boost::filesystem::path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 469 · prototype

```
path & boost::filesystem::path::operator =(path const & p)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639739)

Комментарий исходника

```
We need to explicitly define copy assignment as otherwise it will be implicitly defined as deleted because there is move assignment
```

<a id="sym-1639588"></a>

## boost::filesystem::path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 478 · function

```
boost::filesystem::path::operator =(Source const & source)
```

Возвращает результат assign с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–481

```
480 Возвращает assign(source)
```

<a id="sym-1639589"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 483 · function

```
path & boost::filesystem::path::assign(path const & p)
```

Границы Ctags · строки 483–487

```
485 Записывает в m_pathname значение p.m_pathname
486 Возвращает *this
```

<a id="sym-1639590"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 493 · function

```
std::enable_if<detail::path_traits::is_path_source<typename std::remove_cv<Source>::type>::value,path &>::type boost::filesystem::path::assign(Source const & source)
```

AST · строки 493–497

```
495 Вызывает detail::path_traits::dispatch(source, assign_op(*this))
496 Возвращает *this
```

<a id="sym-1639591"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 506 · function

```
boost::filesystem::path::assign(Source const & source)
```

AST · строки 506–510

```
508 Вызывает detail::path_traits::dispatch_convertible(source, assign_op(*this))
509 Возвращает *this
```

<a id="sym-1639592"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 512 · function

```
path & boost::filesystem::path::assign(path const & p,codecvt_type const &)
```

Границы Ctags · строки 512–516

```
514 Записывает в m_pathname значение p.m_pathname
515 Возвращает *this
```

<a id="sym-1639593"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 522 · function

```
std::enable_if<detail::path_traits::is_path_source<typename std::remove_cv<Source>::type>::value,path &>::type boost::filesystem::path::assign(Source const & source,codecvt_type const & cvt)
```

AST · строки 522–526

```
524 Вызывает detail::path_traits::dispatch(source, assign_op(*this), &cvt)
525 Возвращает *this
```

<a id="sym-1639594"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 535 · function

```
boost::filesystem::path::assign(Source const & source,codecvt_type const & cvt)
```

AST · строки 535–539

```
537 Вызывает detail::path_traits::dispatch_convertible(source, assign_op(*this), &cvt)
538 Возвращает *this
```

<a id="sym-1639595"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 541 · function

```
path & boost::filesystem::path::assign(const value_type * begin,const value_type * end)
```

Границы Ctags · строки 541–545

```
543 Вызывает m_pathname.assign(begin, end)
544 Возвращает *this
```

<a id="sym-1639596"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 554 · function

```
boost::filesystem::path::assign(InputIterator begin,InputIterator end)
```

AST · строки 554–564

```
556 Вызывает m_pathname.clear()
557 Если (begin != end)
559   Операция — typedef std::basic_string< typename std::iterator_traits< InputIterator >::value_type > source_t;
560   Объявляет — source_t source(begin, end);
561   Вызывает assign(static_cast< source_t&& >(source))
563 Возвращает *this
```

<a id="sym-1639597"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 566 · function

```
path & boost::filesystem::path::assign(const value_type * begin,const value_type * end,codecvt_type const &)
```

Границы Ctags · строки 566–570

```
568 Вызывает m_pathname.assign(begin, end)
569 Возвращает *this
```

<a id="sym-1639598"></a>

## boost::filesystem::path::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 579 · function

```
boost::filesystem::path::assign(InputIterator begin,InputIterator end,codecvt_type const & cvt)
```

AST · строки 579–589

```
581 Вызывает m_pathname.clear()
582 Если (begin != end)
584   Операция — typedef std::basic_string< typename std::iterator_traits< InputIterator >::value_type > source_t;
585   Объявляет — source_t source(begin, end);
586   Вызывает assign(static_cast< source_t&& >(source), cvt)
588 Возвращает *this
```

<a id="sym-1639599"></a>

## boost::filesystem::path::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 593 · prototype

```
path & boost::filesystem::path::operator +=(path const & p)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639740)

<a id="sym-1639600"></a>

## boost::filesystem::path::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 599 · function

```
std::enable_if<detail::path_traits::is_convertible_to_path_source<typename std::remove_cv<Source>::type>::value,path &>::type boost::filesystem::path::operator +=(Source const & source)
```

Возвращает результат concat с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает concat(source)
```

<a id="sym-1639601"></a>

## boost::filesystem::path::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 604 · function

```
path & boost::filesystem::path::operator +=(value_type c)
```

Границы Ctags · строки 604–608

```
606 Вызывает m_pathname.push_back(c)
607 Возвращает *this
```

<a id="sym-1639602"></a>

## boost::filesystem::path::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 614 · function

```
std::enable_if<detail::path_traits::is_path_char_type<CharT>::value,path &>::type boost::filesystem::path::operator +=(CharT c)
```

AST · строки 614–621

```
616 Объявляет — CharT tmp[2];
617 Записывает в tmp[0] значение c
618 Записывает в tmp[1] значение static_cast< CharT >(0)
619 Вызывает concat_op(*this)(tmp, tmp + 1)
620 Возвращает *this
```

<a id="sym-1639603"></a>

## boost::filesystem::path::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 623 · function

```
path & boost::filesystem::path::concat(path const & p)
```

Границы Ctags · строки 623–627

```
625 Вызывает m_pathname.append(p.m_pathname)
626 Возвращает *this
```

<a id="sym-1639604"></a>

## boost::filesystem::path::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 633 · function

```
std::enable_if<detail::path_traits::is_path_source<typename std::remove_cv<Source>::type>::value,path &>::type boost::filesystem::path::concat(Source const & source)
```

AST · строки 633–637

```
635 Вызывает detail::path_traits::dispatch(source, concat_op(*this))
636 Возвращает *this
```

<a id="sym-1639605"></a>

## boost::filesystem::path::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 646 · function

```
boost::filesystem::path::concat(Source const & source)
```

AST · строки 646–650

```
648 Вызывает detail::path_traits::dispatch_convertible(source, concat_op(*this))
649 Возвращает *this
```

<a id="sym-1639606"></a>

## boost::filesystem::path::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 652 · function

```
path & boost::filesystem::path::concat(path const & p,codecvt_type const &)
```

Границы Ctags · строки 652–656

```
654 Вызывает m_pathname.append(p.m_pathname)
655 Возвращает *this
```

<a id="sym-1639607"></a>

## boost::filesystem::path::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 662 · function

```
std::enable_if<detail::path_traits::is_path_source<typename std::remove_cv<Source>::type>::value,path &>::type boost::filesystem::path::concat(Source const & source,codecvt_type const & cvt)
```

AST · строки 662–666

```
664 Вызывает detail::path_traits::dispatch(source, concat_op(*this), &cvt)
665 Возвращает *this
```

<a id="sym-1639608"></a>

## boost::filesystem::path::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 675 · function

```
boost::filesystem::path::concat(Source const & source,codecvt_type const & cvt)
```

AST · строки 675–679

```
677 Вызывает detail::path_traits::dispatch_convertible(source, concat_op(*this), &cvt)
678 Возвращает *this
```

<a id="sym-1639609"></a>

## boost::filesystem::path::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 681 · function

```
path & boost::filesystem::path::concat(const value_type * begin,const value_type * end)
```

Границы Ctags · строки 681–685

```
683 Вызывает m_pathname.append(begin, end)
684 Возвращает *this
```

<a id="sym-1639610"></a>

## boost::filesystem::path::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 694 · function

```
boost::filesystem::path::concat(InputIterator begin,InputIterator end)
```

AST · строки 694–702

```
696 Если (begin != end)
698   Объявляет — std::basic_string< typename std::iterator_traits< InputIterator >::value_type > source(begin, end);
699   Вызывает detail::path_traits::dispatch(source, concat_op(*this))
701 Возвращает *this
```

<a id="sym-1639611"></a>

## boost::filesystem::path::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 704 · function

```
path & boost::filesystem::path::concat(const value_type * begin,const value_type * end,codecvt_type const &)
```

Границы Ctags · строки 704–708

```
706 Вызывает m_pathname.append(begin, end)
707 Возвращает *this
```

<a id="sym-1639612"></a>

## boost::filesystem::path::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 717 · function

```
boost::filesystem::path::concat(InputIterator begin,InputIterator end,codecvt_type const & cvt)
```

AST · строки 717–725

```
719 Если (begin != end)
721   Объявляет — std::basic_string< typename std::iterator_traits< InputIterator >::value_type > source(begin, end);
722   Вызывает detail::path_traits::dispatch(source, concat_op(*this), &cvt)
724 Возвращает *this
```

<a id="sym-1639613"></a>

## boost::filesystem::path::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 732 · prototype

```
path & boost::filesystem::path::operator /=(path const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639614"></a>

## boost::filesystem::path::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 738 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::path_traits::is_convertible_to_path_source<typename std::remove_cv<Source>::type>::value,path &>::type boost::filesystem::path::operator /=(Source const & source)
```

Возвращает результат append с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–741

```
740 Возвращает append(source)
```

<a id="sym-1639615"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 743 · prototype

```
path & boost::filesystem::path::append(path const & p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 740](symbols-1640.md#sym-1639614) · [строка 1509](symbols-1640.md#sym-1639741)

<a id="sym-1639616"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 749 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::path_traits::is_path_source<typename std::remove_cv<Source>::type>::value,path &>::type boost::filesystem::path::append(Source const & source)
```

AST · строки 749–753

```
751 Вызывает detail::path_traits::dispatch(source, append_op(*this))
752 Возвращает *this
```

<a id="sym-1639617"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 762 · function

```
boost::filesystem::path::append(Source const & source)
```

AST · строки 762–766

```
764 Вызывает detail::path_traits::dispatch_convertible(source, append_op(*this))
765 Возвращает *this
```

<a id="sym-1639618"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 768 · prototype

```
path & boost::filesystem::path::append(path const & p,codecvt_type const &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 740](symbols-1640.md#sym-1639614) · [строка 1509](symbols-1640.md#sym-1639741)

<a id="sym-1639619"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 774 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::path_traits::is_path_source<typename std::remove_cv<Source>::type>::value,path &>::type boost::filesystem::path::append(Source const & source,codecvt_type const & cvt)
```

AST · строки 774–778

```
776 Вызывает detail::path_traits::dispatch(source, append_op(*this), &cvt)
777 Возвращает *this
```

<a id="sym-1639620"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 787 · function

```
boost::filesystem::path::append(Source const & source,codecvt_type const & cvt)
```

AST · строки 787–791

```
789 Вызывает detail::path_traits::dispatch_convertible(source, append_op(*this), &cvt)
790 Возвращает *this
```

<a id="sym-1639621"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 793 · prototype

```
path & boost::filesystem::path::append(const value_type * begin,const value_type * end)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 740](symbols-1640.md#sym-1639614) · [строка 1509](symbols-1640.md#sym-1639741)

<a id="sym-1639622"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 802 · function

```
boost::filesystem::path::append(InputIterator begin,InputIterator end)
```

AST · строки 802–807

```
804 Объявляет — std::basic_string< typename std::iterator_traits< InputIterator >::value_type > source(begin, end);
805 Вызывает detail::path_traits::dispatch(source, append_op(*this))
806 Возвращает *this
```

<a id="sym-1639623"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 809 · prototype

```
path & boost::filesystem::path::append(const value_type * begin,const value_type * end,codecvt_type const &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 740](symbols-1640.md#sym-1639614) · [строка 1509](symbols-1640.md#sym-1639741)

<a id="sym-1639624"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 818 · function

```
boost::filesystem::path::append(InputIterator begin,InputIterator end,const codecvt_type & cvt)
```

AST · строки 818–823

```
820 Объявляет — std::basic_string< typename std::iterator_traits< InputIterator >::value_type > source(begin, end);
821 Вызывает detail::path_traits::dispatch(source, append_op(*this), &cvt)
822 Возвращает *this
```

<a id="sym-1639625"></a>

## boost::filesystem::path::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 827 · function

```
void boost::filesystem::path::clear()
```

Передаёт управление m_pathname.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 827–827

```
827 Вызывает m_pathname.clear()
```

<a id="sym-1639626"></a>

## boost::filesystem::path::make_preferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 828 · prototype

```
path & boost::filesystem::path::make_preferred()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639627"></a>

## boost::filesystem::path::remove_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 829 · prototype

```
path & boost::filesystem::path::remove_filename()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639628"></a>

## boost::filesystem::path::remove_filename_and_trailing_separators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 830 · prototype

```
BOOST_FILESYSTEM_DECL path & boost::filesystem::path::remove_filename_and_trailing_separators()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639629"></a>

## boost::filesystem::path::remove_trailing_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 831 · prototype

```
BOOST_FILESYSTEM_DECL path & boost::filesystem::path::remove_trailing_separator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639630"></a>

## boost::filesystem::path::replace_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 832 · prototype

```
BOOST_FILESYSTEM_DECL path & boost::filesystem::path::replace_filename(path const & replacement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639631"></a>

## boost::filesystem::path::replace_extension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 833 · prototype

```
path & boost::filesystem::path::replace_extension(path const & new_extension=path ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1639632"></a>

## boost::filesystem::path::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 835 · function

```
void boost::filesystem::path::swap(path & rhs)
```

Передаёт управление m_pathname.swap с аргументами rhs.m_pathname. Сам вызов записан как отдельная инструкция.

AST · строки 835–835

```
835 Вызывает m_pathname.swap(rhs.m_pathname)
```

<a id="sym-1639633"></a>

## boost::filesystem::path::native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 858 · function

```
string_type const & boost::filesystem::path::native() const
```

Границы Ctags · строки 858–858

```
858 Возвращает m_pathname
```

<a id="sym-1639634"></a>

## boost::filesystem::path::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 859 · function

```
const value_type * boost::filesystem::path::c_str() const
```

Возвращает результат m_pathname.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–859

```
859 Возвращает m_pathname.c_str()
```

<a id="sym-1639635"></a>

## boost::filesystem::path::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 860 · function

```
string_type::size_type boost::filesystem::path::size() const
```

Возвращает результат m_pathname.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 860–860

```
860 Возвращает m_pathname.size()
```

<a id="sym-1639636"></a>

## boost::filesystem::path::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 863 · prototype

```
String boost::filesystem::path::string() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639637"></a>

## boost::filesystem::path::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 866 · prototype

```
String boost::filesystem::path::string(codecvt_type const & cvt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639638"></a>

## boost::filesystem::path::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 869 · function

```
std::string boost::filesystem::path::string() const
```

AST · строки 869–875

```
871 Объявляет — std::string tmp;
872 Если (!m_pathname.empty())
873   Вызывает detail::path_traits::convert(m_pathname.data(), m_pathname.data() + m_pathname.size(), tmp)
874 Возвращает tmp
```

<a id="sym-1639639"></a>

## boost::filesystem::path::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 876 · function

```
std::string boost::filesystem::path::string(codecvt_type const & cvt) const
```

AST · строки 876–882

```
878 Объявляет — std::string tmp;
879 Если (!m_pathname.empty())
880   Вызывает detail::path_traits::convert(m_pathname.data(), m_pathname.data() + m_pathname.size(), tmp, &cvt)
881 Возвращает tmp
```

<a id="sym-1639640"></a>

## boost::filesystem::path::wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 885 · function

```
std::wstring const & boost::filesystem::path::wstring() const
```

Границы Ctags · строки 885–885

```
885 Возвращает m_pathname
```

<a id="sym-1639641"></a>

## boost::filesystem::path::wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 886 · function

```
std::wstring const & boost::filesystem::path::wstring(codecvt_type const &) const
```

Границы Ctags · строки 886–886

```
886 Возвращает m_pathname
```

<a id="sym-1639642"></a>

## boost::filesystem::path::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 889 · function

```
std::string const & boost::filesystem::path::string() const
```

Границы Ctags · строки 889–889

```
889 Возвращает m_pathname
```

<a id="sym-1639643"></a>

## boost::filesystem::path::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 890 · function

```
std::string const & boost::filesystem::path::string(codecvt_type const &) const
```

Границы Ctags · строки 890–890

```
890 Возвращает m_pathname
```

<a id="sym-1639644"></a>

## boost::filesystem::path::wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 892 · function

```
std::wstring boost::filesystem::path::wstring() const
```

AST · строки 892–898

```
894 Объявляет — std::wstring tmp;
895 Если (!m_pathname.empty())
896   Вызывает detail::path_traits::convert(m_pathname.data(), m_pathname.data() + m_pathname.size(), tmp)
897 Возвращает tmp
```

<a id="sym-1639645"></a>

## boost::filesystem::path::wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 899 · function

```
std::wstring boost::filesystem::path::wstring(codecvt_type const & cvt) const
```

AST · строки 899–905

```
901 Объявляет — std::wstring tmp;
902 Если (!m_pathname.empty())
903   Вызывает detail::path_traits::convert(m_pathname.data(), m_pathname.data() + m_pathname.size(), tmp, &cvt)
904 Возвращает tmp
```

<a id="sym-1639646"></a>

## boost::filesystem::path::generic_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 913 · prototype

```
path boost::filesystem::path::generic_path() const
```

Комментарий исходника

```
Experimental generic function returning generic formatted path (i.e. separators
are forward slashes). Motivation: simpler than a family of generic_*string
functions.
```

<a id="sym-1639647"></a>

## boost::filesystem::path::generic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 916 · prototype

```
String boost::filesystem::path::generic_string() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639648"></a>

## boost::filesystem::path::generic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 919 · prototype

```
String boost::filesystem::path::generic_string(codecvt_type const & cvt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639649"></a>

## boost::filesystem::path::generic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 921 · function

```
std::string boost::filesystem::path::generic_string() const
```

AST · строки 921–921

```
921 Возвращает generic_path().string()
```

<a id="sym-1639650"></a>

## boost::filesystem::path::generic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 922 · function

```
std::string boost::filesystem::path::generic_string(codecvt_type const & cvt) const
```

AST · строки 922–922

```
922 Возвращает generic_path().string(cvt)
```

<a id="sym-1639651"></a>

## boost::filesystem::path::generic_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 923 · function

```
std::wstring boost::filesystem::path::generic_wstring() const
```

AST · строки 923–923

```
923 Возвращает generic_path().wstring()
```

<a id="sym-1639652"></a>

## boost::filesystem::path::generic_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 924 · function

```
std::wstring boost::filesystem::path::generic_wstring(codecvt_type const & cvt) const
```

AST · строки 924–924

```
924 Возвращает generic_path().wstring(cvt)
```

<a id="sym-1639653"></a>

## boost::filesystem::path::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 928 · prototype

```
int boost::filesystem::path::compare(path const & p) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639654"></a>

## boost::filesystem::path::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 934 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::path_traits::is_path_source<typename std::remove_cv<Source>::type>::value,int>::type boost::filesystem::path::compare(Source const & source) const
```

AST · строки 934–937

```
936 Возвращает detail::path_traits::dispatch(source, compare_op(*this))
```

<a id="sym-1639655"></a>

## boost::filesystem::path::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 946 · function

```
boost::filesystem::path::compare(Source const & source) const
```

AST · строки 946–949

```
948 Возвращает detail::path_traits::dispatch_convertible(source, compare_op(*this))
```

<a id="sym-1639656"></a>

## boost::filesystem::path::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 955 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::path_traits::is_path_source<typename std::remove_cv<Source>::type>::value,int>::type boost::filesystem::path::compare(Source const & source,codecvt_type const & cvt) const
```

AST · строки 955–958

```
957 Возвращает detail::path_traits::dispatch(source, compare_op(*this), &cvt)
```

<a id="sym-1639657"></a>

## boost::filesystem::path::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 967 · function

```
boost::filesystem::path::compare(Source const & source,codecvt_type const & cvt) const
```

AST · строки 967–970

```
969 Возвращает detail::path_traits::dispatch_convertible(source, compare_op(*this), &cvt)
```

<a id="sym-1639658"></a>

## boost::filesystem::path::root_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 974 · function

```
path boost::filesystem::path::root_path() const
```

AST · строки 974–974

```
974 Возвращает path(m_pathname.c_str(), m_pathname.c_str() + detail::path_algorithms::find_root_path_size(*this))
```

<a id="sym-1639659"></a>

## boost::filesystem::path::root_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 976 · function

```
path boost::filesystem::path::root_name() const
```

AST · строки 976–976

```
976 Возвращает path(m_pathname.c_str(), m_pathname.c_str() + detail::path_algorithms::find_root_name_size(*this))
```

<a id="sym-1639660"></a>

## boost::filesystem::path::root_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 979 · function

```
path boost::filesystem::path::root_directory() const
```

AST · строки 979–984

```
981 Объявляет — detail::path_algorithms::substring root_dir = detail::path_algorithms::find_root_directory(*this);
982 Объявляет — const value_type* p = m_pathname.c_str() + root_dir.pos;
983 Возвращает path(p, p + root_dir.size)
```

<a id="sym-1639661"></a>

## boost::filesystem::path::relative_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 986 · function

```
path boost::filesystem::path::relative_path() const
```

AST · строки 986–991

```
988 Объявляет — detail::path_algorithms::substring rel_path = detail::path_algorithms::find_relative_path(*this);
989 Объявляет — const value_type* p = m_pathname.c_str() + rel_path.pos;
990 Возвращает path(p, p + rel_path.size)
```

<a id="sym-1639662"></a>

## boost::filesystem::path::parent_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 993 · function

```
path boost::filesystem::path::parent_path() const
```

AST · строки 993–993

```
993 Возвращает path(m_pathname.c_str(), m_pathname.c_str() + detail::path_algorithms::find_parent_path_size(*this))
```

<a id="sym-1639663"></a>

## boost::filesystem::path::filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 995 · prototype

```
path boost::filesystem::path::filename() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639664"></a>

## boost::filesystem::path::stem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 996 · prototype

```
path boost::filesystem::path::stem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639665"></a>

## boost::filesystem::path::extension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 997 · prototype

```
path boost::filesystem::path::extension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639666"></a>

## boost::filesystem::path::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1001 · function

```
bool boost::filesystem::path::empty() const
```

Возвращает результат m_pathname.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1001–1001

```
1001 Возвращает m_pathname.empty()
```

<a id="sym-1639667"></a>

## boost::filesystem::path::filename_is_dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1002 · prototype

```
bool boost::filesystem::path::filename_is_dot() const
```

[Разбор связанной реализации](symbols-1640.md#sym-1639745)

<a id="sym-1639668"></a>

## boost::filesystem::path::filename_is_dot_dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1003 · prototype

```
bool boost::filesystem::path::filename_is_dot_dot() const
```

[Разбор связанной реализации](symbols-1640.md#sym-1639746)

<a id="sym-1639669"></a>

## boost::filesystem::path::has_root_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1004 · function

```
bool boost::filesystem::path::has_root_path() const
```

AST · строки 1004–1004

```
1004 Возвращает detail::path_algorithms::find_root_path_size(*this) > 0
```

<a id="sym-1639670"></a>

## boost::filesystem::path::has_root_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1005 · function

```
bool boost::filesystem::path::has_root_name() const
```

AST · строки 1005–1005

```
1005 Возвращает detail::path_algorithms::find_root_name_size(*this) > 0
```

<a id="sym-1639671"></a>

## boost::filesystem::path::has_root_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1006 · function

```
bool boost::filesystem::path::has_root_directory() const
```

AST · строки 1006–1006

```
1006 Возвращает detail::path_algorithms::find_root_directory(*this).size > 0
```

<a id="sym-1639672"></a>

## boost::filesystem::path::has_relative_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1007 · function

```
bool boost::filesystem::path::has_relative_path() const
```

AST · строки 1007–1007

```
1007 Возвращает detail::path_algorithms::find_relative_path(*this).size > 0
```

<a id="sym-1639673"></a>

## boost::filesystem::path::has_parent_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1008 · function

```
bool boost::filesystem::path::has_parent_path() const
```

AST · строки 1008–1008

```
1008 Возвращает detail::path_algorithms::find_parent_path_size(*this) > 0
```

<a id="sym-1639674"></a>

## boost::filesystem::path::has_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1009 · prototype

```
bool boost::filesystem::path::has_filename() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639675"></a>

## boost::filesystem::path::has_stem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1010 · function

```
bool boost::filesystem::path::has_stem() const
```

AST · строки 1010–1010

```
1010 Возвращает !stem().empty()
```

<a id="sym-1639676"></a>

## boost::filesystem::path::has_extension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1011 · function

```
bool boost::filesystem::path::has_extension() const
```

AST · строки 1011–1011

```
1011 Возвращает !extension().empty()
```

<a id="sym-1639677"></a>

## boost::filesystem::path::is_relative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1012 · function

```
bool boost::filesystem::path::is_relative() const
```

AST · строки 1012–1012

```
1012 Возвращает !is_absolute()
```

<a id="sym-1639678"></a>

## boost::filesystem::path::is_absolute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1013 · function

```
bool boost::filesystem::path::is_absolute() const
```

AST · строки 1013–1020

```
1015 Ветка препроцессора — #if defined(BOOST_WINDOWS_API)
1016   Возвращает has_root_name() && has_root_directory()
1017   Ветка препроцессора — #else
1018     Возвращает has_root_directory()
```

<a id="sym-1639679"></a>

## boost::filesystem::path::lexically_normal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1024 · prototype

```
path boost::filesystem::path::lexically_normal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639680"></a>

## boost::filesystem::path::lexically_relative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1025 · prototype

```
BOOST_FILESYSTEM_DECL path boost::filesystem::path::lexically_relative(path const & base) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639681"></a>

## boost::filesystem::path::lexically_proximate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1026 · prototype

```
path boost::filesystem::path::lexically_proximate(path const & base) const
```

[Разбор связанной реализации](symbols-1640.md#sym-1639742)

<a id="sym-1639682"></a>

## boost::filesystem::path::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1030 · prototype

```
BOOST_FILESYSTEM_DECL iterator boost::filesystem::path::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639683"></a>

## boost::filesystem::path::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1031 · prototype

```
BOOST_FILESYSTEM_DECL iterator boost::filesystem::path::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639684"></a>

## boost::filesystem::path::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1032 · prototype

```
reverse_iterator boost::filesystem::path::rbegin() const
```

[Разбор связанной реализации](symbols-1640.md#sym-1639743)

<a id="sym-1639685"></a>

## boost::filesystem::path::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1033 · prototype

```
reverse_iterator boost::filesystem::path::rend() const
```

[Разбор связанной реализации](symbols-1640.md#sym-1639744)

<a id="sym-1639686"></a>

## boost::filesystem::path::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1037 · prototype

```
BOOST_FILESYSTEM_DECL std::locale boost::filesystem::path::imbue(std::locale const & loc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 23](symbols-1706.md#sym-1705991)

<a id="sym-1639687"></a>

## boost::filesystem::path::codecvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1038 · prototype

```
BOOST_FILESYSTEM_DECL codecvt_type const & boost::filesystem::path::codecvt()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639688"></a>

## boost::filesystem::detail::dot_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1057 · prototype

```
BOOST_FILESYSTEM_DECL path const & boost::filesystem::detail::dot_path()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639689"></a>

## boost::filesystem::detail::dot_dot_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1058 · prototype

```
BOOST_FILESYSTEM_DECL path const & boost::filesystem::detail::dot_dot_path()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639690"></a>

## boost::filesystem::path_detail::path_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1080 · function

```
path const & boost::filesystem::path_detail::path_iterator::dereference() const
```

Границы Ctags · строки 1080–1080

```
1080 Возвращает m_element
```

<a id="sym-1639691"></a>

## boost::filesystem::path_detail::path_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1082 · function

```
bool boost::filesystem::path_detail::path_iterator::equal(path_iterator const & rhs) const
```

AST · строки 1082–1085

```
1084 Возвращает m_path_ptr == rhs.m_path_ptr && m_pos == rhs.m_pos
```

<a id="sym-1639692"></a>

## boost::filesystem::path_detail::path_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1087 · prototype

```
void boost::filesystem::path_detail::path_iterator::increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639693"></a>

## boost::filesystem::path_detail::path_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1088 · prototype

```
void boost::filesystem::path_detail::path_iterator::decrement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1639694"></a>

## boost::filesystem::path_detail::path_reverse_iterator::path_reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1115 · function

```
boost::filesystem::path_detail::path_reverse_iterator::path_reverse_iterator(path_iterator itr)
```

AST · строки 1115–1120

```
1115 Инициализирует — : m_itr(itr)
1118 Если (itr != itr.m_path_ptr->begin())
1119   Записывает в m_element значение *--itr
```

<a id="sym-1639695"></a>

## boost::filesystem::path_detail::path_reverse_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1126 · function

```
path const & boost::filesystem::path_detail::path_reverse_iterator::dereference() const
```

Границы Ctags · строки 1126–1126

```
1126 Возвращает m_element
```

<a id="sym-1639696"></a>

## boost::filesystem::path_detail::path_reverse_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1127 · function

```
bool boost::filesystem::path_detail::path_reverse_iterator::equal(path_reverse_iterator const & rhs) const
```

Результат определяет оператор == для левого операнда m_itr и правого операнда rhs.m_itr.

AST · строки 1127–1127

```
1127 Возвращает m_itr == rhs.m_itr
```

<a id="sym-1639697"></a>

## boost::filesystem::path_detail::path_reverse_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1129 · function

```
void boost::filesystem::path_detail::path_reverse_iterator::increment()
```

AST · строки 1129–1137

```
1131 Операция — --m_itr
1132 Если (m_itr != m_itr.m_path_ptr->begin())
1134   Объявляет — path_iterator tmp = m_itr;
1135   Записывает в m_element значение *--tmp
```

<a id="sym-1639698"></a>

## boost::filesystem::path_detail::path_reverse_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1139 · function

```
void boost::filesystem::path_detail::path_reverse_iterator::decrement()
```

AST · строки 1139–1143

```
1141 Записывает в m_element значение *m_itr
1142 Операция — ++m_itr
```

<a id="sym-1639699"></a>

## boost::filesystem::path_detail::lexicographical_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1152 · prototype

```
bool boost::filesystem::path_detail::lexicographical_compare(path_iterator first1,path_iterator const & last1,path_iterator first2,path_iterator const & last2)
```

Комментарий исходника

```
std::lexicographical_compare would infinitely recurse because path iterators
yield paths, so provide a path aware version
```

<a id="sym-1639700"></a>

## boost::filesystem::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1164 · function

```
BOOST_FORCEINLINE bool boost::filesystem::operator ==(path const & lhs,path const & rhs)
```

AST · строки 1164–1167

```
1166 Возвращает lhs.compare(rhs) == 0
```

<a id="sym-1639701"></a>

## boost::filesystem::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1176 · function

```
boost::filesystem::operator ==(Path const & lhs,Source const & rhs)
```

AST · строки 1176–1179

```
1178 Возвращает lhs.compare(rhs) == 0
```

<a id="sym-1639702"></a>

## boost::filesystem::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1188 · function

```
boost::filesystem::operator ==(Source const & lhs,Path const & rhs)
```

AST · строки 1188–1191

```
1190 Возвращает rhs.compare(lhs) == 0
```

<a id="sym-1639703"></a>

## boost::filesystem::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1193 · function

```
BOOST_FORCEINLINE bool boost::filesystem::operator !=(path const & lhs,path const & rhs)
```

AST · строки 1193–1196

```
1195 Возвращает lhs.compare(rhs) != 0
```

<a id="sym-1639704"></a>

## boost::filesystem::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1205 · function

```
boost::filesystem::operator !=(Path const & lhs,Source const & rhs)
```

AST · строки 1205–1208

```
1207 Возвращает lhs.compare(rhs) != 0
```

<a id="sym-1639705"></a>

## boost::filesystem::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1217 · function

```
boost::filesystem::operator !=(Source const & lhs,Path const & rhs)
```

AST · строки 1217–1220

```
1219 Возвращает rhs.compare(lhs) != 0
```

<a id="sym-1639706"></a>

## boost::filesystem::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1222 · function

```
BOOST_FORCEINLINE bool boost::filesystem::operator <(path const & lhs,path const & rhs)
```

AST · строки 1222–1225

```
1224 Возвращает lhs.compare(rhs) < 0
```

<a id="sym-1639707"></a>

## boost::filesystem::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1234 · function

```
boost::filesystem::operator <(Path const & lhs,Source const & rhs)
```

AST · строки 1234–1237

```
1236 Возвращает lhs.compare(rhs) < 0
```

<a id="sym-1639708"></a>

## boost::filesystem::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1246 · function

```
boost::filesystem::operator <(Source const & lhs,Path const & rhs)
```

AST · строки 1246–1249

```
1248 Возвращает rhs.compare(lhs) > 0
```

<a id="sym-1639709"></a>

## boost::filesystem::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1251 · function

```
BOOST_FORCEINLINE bool boost::filesystem::operator <=(path const & lhs,path const & rhs)
```

AST · строки 1251–1254

```
1253 Возвращает lhs.compare(rhs) <= 0
```

<a id="sym-1639710"></a>

## boost::filesystem::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1263 · function

```
boost::filesystem::operator <=(Path const & lhs,Source const & rhs)
```

AST · строки 1263–1266

```
1265 Возвращает lhs.compare(rhs) <= 0
```

<a id="sym-1639711"></a>

## boost::filesystem::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1275 · function

```
boost::filesystem::operator <=(Source const & lhs,Path const & rhs)
```

AST · строки 1275–1278

```
1277 Возвращает rhs.compare(lhs) >= 0
```

<a id="sym-1639712"></a>

## boost::filesystem::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1280 · function

```
BOOST_FORCEINLINE bool boost::filesystem::operator >(path const & lhs,path const & rhs)
```

AST · строки 1280–1283

```
1282 Возвращает lhs.compare(rhs) > 0
```

<a id="sym-1639713"></a>

## boost::filesystem::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1292 · function

```
boost::filesystem::operator >(Path const & lhs,Source const & rhs)
```

AST · строки 1292–1295

```
1294 Возвращает lhs.compare(rhs) > 0
```

<a id="sym-1639714"></a>

## boost::filesystem::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1304 · function

```
boost::filesystem::operator >(Source const & lhs,Path const & rhs)
```

AST · строки 1304–1307

```
1306 Возвращает rhs.compare(lhs) < 0
```

<a id="sym-1639715"></a>

## boost::filesystem::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1309 · function

```
BOOST_FORCEINLINE bool boost::filesystem::operator >=(path const & lhs,path const & rhs)
```

AST · строки 1309–1312

```
1311 Возвращает lhs.compare(rhs) >= 0
```

<a id="sym-1639716"></a>

## boost::filesystem::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1321 · function

```
boost::filesystem::operator >=(Path const & lhs,Source const & rhs)
```

AST · строки 1321–1324

```
1323 Возвращает lhs.compare(rhs) >= 0
```

<a id="sym-1639717"></a>

## boost::filesystem::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1333 · function

```
boost::filesystem::operator >=(Source const & lhs,Path const & rhs)
```

AST · строки 1333–1336

```
1335 Возвращает rhs.compare(lhs) <= 0
```

<a id="sym-1639718"></a>

## boost::filesystem::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1344 · function

```
std::enable_if<std::is_same<Path,path>::value,std::size_t>::type boost::filesystem::hash_value(Path const & p)
```

AST · строки 1344–1354

```
1346 Ветка препроцессора — #ifdef BOOST_WINDOWS_API
1347   Объявляет — std::size_t seed = 0u;
1348   Цикл — for (typename Path::value_type const* it = p.c_str(); *it; ++it)
1349     Вызывает hash_combine(seed, *it == L'/' ? L'\\' : *it)
1350   Возвращает seed
1351   Ветка препроцессора — #else // BOOST_POSIX_API
1352     Возвращает hash_range(p.native().begin(), p.native().end())
```

<a id="sym-1639719"></a>

## boost::filesystem::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1356 · function

```
void boost::filesystem::swap(path & lhs,path & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1356–1359

```
1358 Вызывает lhs.swap(rhs)
```

<a id="sym-1639720"></a>

## boost::filesystem::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1361 · function

```
BOOST_FORCEINLINE path boost::filesystem::operator /(path lhs,path const & rhs)
```

AST · строки 1361–1365

```
1363 Вызывает lhs.append(rhs)
1364 Возвращает lhs
```

<a id="sym-1639721"></a>

## boost::filesystem::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1371 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::path_traits::is_convertible_to_path_source<typename std::remove_cv<Source>::type>::value,path>::type boost::filesystem::operator /(path lhs,Source const & rhs)
```

AST · строки 1371–1375

```
1373 Вызывает lhs.append(rhs)
1374 Возвращает lhs
```

<a id="sym-1639722"></a>

## boost::filesystem::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1383 · function

```
std::basic_ostream<Char,Traits> & boost::filesystem::operator <<(std::basic_ostream<Char,Traits> & os,path const & p)
```

AST · строки 1383–1386

```
1385 Возвращает os << boost::io::quoted(p.template string< std::basic_string< Char > >(), static_cast< Char >('&'))
```

<a id="sym-1639723"></a>

## boost::filesystem::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1390 · function

```
std::basic_istream<Char,Traits> & boost::filesystem::operator >>(std::basic_istream<Char,Traits> & is,path & p)
```

AST · строки 1390–1396

```
1392 Объявляет — std::basic_string< Char > str;
1393 Операция — is >> boost::io::quoted(str, static_cast< Char >('&'))
1394 Записывает в p значение str
1395 Возвращает is
```

<a id="sym-1639724"></a>

## boost::filesystem::portable_posix_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1403 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::portable_posix_name(std::string const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639725"></a>

## boost::filesystem::windows_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1404 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::windows_name(std::string const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639726"></a>

## boost::filesystem::portable_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1405 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::portable_name(std::string const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639727"></a>

## boost::filesystem::portable_directory_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1406 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::portable_directory_name(std::string const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639728"></a>

## boost::filesystem::portable_file_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1407 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::portable_file_name(std::string const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639729"></a>

## boost::filesystem::native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1408 · prototype

```
BOOST_FILESYSTEM_DECL bool boost::filesystem::native(std::string const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639730"></a>

## boost::filesystem::detail::is_directory_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1416 · function

```
bool boost::filesystem::detail::is_directory_separator(path::value_type c)
```

AST с фрагментами · строки 1416–1423

```
1418 Возвращает c == path::separator
1419 Ветка препроцессора — #ifdef BOOST_WINDOWS_API
1422 Операция — ;
```

<a id="sym-1639731"></a>

## boost::filesystem::detail::is_element_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1425 · function

```
bool boost::filesystem::detail::is_element_separator(path::value_type c)
```

AST с фрагментами · строки 1425–1432

```
1427 Возвращает c == path::separator
1428 Ветка препроцессора — #ifdef BOOST_WINDOWS_API
1431 Операция — ;
```

<a id="sym-1639732"></a>

## boost::filesystem::detail::path_algorithms::has_filename_v3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1442 · function

```
bool boost::filesystem::detail::path_algorithms::has_filename_v3(path const & p)
```

AST · строки 1442–1445

```
1444 Возвращает !p.m_pathname.empty()
```

<a id="sym-1639733"></a>

## boost::filesystem::detail::path_algorithms::has_filename_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1447 · function

```
bool boost::filesystem::detail::path_algorithms::has_filename_v4(path const & p)
```

AST · строки 1447–1450

```
1449 Возвращает path_algorithms::find_filename_v4_size(p) > 0
```

<a id="sym-1639734"></a>

## boost::filesystem::detail::path_algorithms::filename_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1452 · function

```
path boost::filesystem::detail::path_algorithms::filename_v4(path const & p)
```

AST · строки 1452–1458

```
1454 Объявляет — string_type::size_type filename_size = path_algorithms::find_filename_v4_size(p);
1455 Объявляет — string_type::size_type pos = p.m_pathname.size() - filename_size;
1456 Объявляет — const value_type* ptr = p.m_pathname.c_str() + pos;
1457 Возвращает path(ptr, ptr + filename_size)
```

<a id="sym-1639735"></a>

## boost::filesystem::detail::path_algorithms::extension_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1460 · function

```
path boost::filesystem::detail::path_algorithms::extension_v4(path const & p)
```

AST · строки 1460–1466

```
1462 Объявляет — string_type::size_type extension_size = path_algorithms::find_extension_v4_size(p);
1463 Объявляет — string_type::size_type pos = p.m_pathname.size() - extension_size;
1464 Объявляет — const value_type* ptr = p.m_pathname.c_str() + pos;
1465 Возвращает path(ptr, ptr + extension_size)
```

<a id="sym-1639736"></a>

## boost::filesystem::detail::path_algorithms::append_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1468 · function

```
void boost::filesystem::detail::path_algorithms::append_v4(path & left,path const & right)
```

AST · строки 1468–1471

```
1470 Вызывает path_algorithms::append_v4(left, right.m_pathname.c_str(), right.m_pathname.c_str() + right.m_pathname.size())
```

<a id="sym-1639737"></a>

## boost::filesystem::path::compare_op::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1482 · function

```
BOOST_FORCEINLINE path::compare_op::result_type boost::filesystem::path::compare_op::operator () (const value_type * source,const value_type * source_end,const codecvt_type *) const
```

Границы Ctags · строки 1482–1487

```
1484 Объявляет — path src;
1485 Вызывает src.m_pathname.assign(source, source_end)
1486 Возвращает m_self.compare(src)
```

<a id="sym-1639738"></a>

## boost::filesystem::path::compare_op::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1490 · function

```
BOOST_FORCEINLINE path::compare_op::result_type boost::filesystem::path::compare_op::operator () (const OtherChar * source,const OtherChar * source_end,const codecvt_type * cvt) const
```

Границы Ctags · строки 1490–1495

```
1492 Объявляет — path src;
1493 Вызывает detail::path_traits::convert(source, source_end, src.m_pathname, cvt)
1494 Возвращает m_self.compare(src)
```

<a id="sym-1639739"></a>

## boost::filesystem::path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1497 · function

```
path & boost::filesystem::path::operator =(path const & p)
```

Возвращает результат assign с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1497–1500

```
1499 Возвращает assign(p)
```

<a id="sym-1639740"></a>

## boost::filesystem::path::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1502 · function

```
path & boost::filesystem::path::operator +=(path const & p)
```

Возвращает результат concat с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1502–1505

```
1504 Возвращает concat(p)
```

<a id="sym-1639741"></a>

## boost::filesystem::path::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1507 · function

```
BOOST_FORCEINLINE path & boost::filesystem::path::operator /=(path const & p)
```

Возвращает результат append с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1507–1510

```
1509 Возвращает append(p)
```

<a id="sym-1639742"></a>

## boost::filesystem::path::lexically_proximate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1512 · function

```
path boost::filesystem::path::lexically_proximate(path const & base) const
```

AST · строки 1512–1516

```
1514 Объявляет — path tmp(lexically_relative(base));
1515 Возвращает tmp.empty() ? *this : tmp
```

<a id="sym-1639743"></a>

## boost::filesystem::path::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1518 · function

```
path::reverse_iterator boost::filesystem::path::rbegin() const
```

AST · строки 1518–1521

```
1520 Возвращает reverse_iterator(end())
```

<a id="sym-1639744"></a>

## boost::filesystem::path::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1523 · function

```
path::reverse_iterator boost::filesystem::path::rend() const
```

AST · строки 1523–1526

```
1525 Возвращает reverse_iterator(begin())
```

<a id="sym-1639745"></a>

## boost::filesystem::path::filename_is_dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1528 · function

```
bool boost::filesystem::path::filename_is_dot() const
```

AST · строки 1528–1534

```
1532 Объявляет — path p(filename());
1533 Возвращает p.size() == 1 && *p.c_str() == dot
```

<a id="sym-1639746"></a>

## boost::filesystem::path::filename_is_dot_dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1536 · function

```
bool boost::filesystem::path::filename_is_dot_dot() const
```

AST · строки 1536–1541

```
1538 Возвращает size() >= 2 && m_pathname[size() - 1] == dot && m_pathname[size() - 2] == dot && (m_pathname.size() == 2 || detail::is_element_separator(m_pathname[size() - 3]))
```

<a id="sym-1639747"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1550 · function

```
BOOST_FORCEINLINE path & boost::filesystem::path::append(path const & p)
```

Границы Ctags · строки 1550–1554

```
1552 Вызывает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::append)(*this, p.m_pathname.data(), p.m_pathname.data() + p.m_pathname.size())
1553 Возвращает *this
```

<a id="sym-1639748"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1556 · function

```
BOOST_FORCEINLINE path & boost::filesystem::path::append(path const & p,codecvt_type const &)
```

Границы Ctags · строки 1556–1560

```
1558 Вызывает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::append)(*this, p.m_pathname.data(), p.m_pathname.data() + p.m_pathname.size())
1559 Возвращает *this
```

<a id="sym-1639749"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1562 · function

```
BOOST_FORCEINLINE path & boost::filesystem::path::append(const value_type * begin,const value_type * end)
```

Границы Ctags · строки 1562–1566

```
1564 Вызывает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::append)(*this, begin, end)
1565 Возвращает *this
```

<a id="sym-1639750"></a>

## boost::filesystem::path::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1568 · function

```
BOOST_FORCEINLINE path & boost::filesystem::path::append(const value_type * begin,const value_type * end,codecvt_type const &)
```

Границы Ctags · строки 1568–1572

```
1570 Вызывает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::append)(*this, begin, end)
1571 Возвращает *this
```

<a id="sym-1639751"></a>

## boost::filesystem::path::remove_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1574 · function

```
BOOST_FORCEINLINE path & boost::filesystem::path::remove_filename()
```

Границы Ctags · строки 1574–1578

```
1576 Вызывает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::remove_filename)(*this)
1577 Возвращает *this
```

<a id="sym-1639752"></a>

## boost::filesystem::path::replace_extension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1580 · function

```
BOOST_FORCEINLINE path & boost::filesystem::path::replace_extension(path const & new_extension)
```

Границы Ctags · строки 1580–1584

```
1582 Вызывает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::replace_extension)(*this, new_extension)
1583 Возвращает *this
```

<a id="sym-1639753"></a>

## boost::filesystem::path::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1586 · function

```
BOOST_FORCEINLINE int boost::filesystem::path::compare(path const & p) const
```

AST · строки 1586–1589

```
1588 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::compare)(*this, p)
```

<a id="sym-1639754"></a>

## boost::filesystem::path::filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1591 · function

```
BOOST_FORCEINLINE path boost::filesystem::path::filename() const
```

AST · строки 1591–1594

```
1593 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::filename)(*this)
```

<a id="sym-1639755"></a>

## boost::filesystem::path::stem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1596 · function

```
BOOST_FORCEINLINE path boost::filesystem::path::stem() const
```

AST · строки 1596–1599

```
1598 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::stem)(*this)
```

<a id="sym-1639756"></a>

## boost::filesystem::path::extension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1601 · function

```
BOOST_FORCEINLINE path boost::filesystem::path::extension() const
```

AST · строки 1601–1604

```
1603 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::extension)(*this)
```

<a id="sym-1639757"></a>

## boost::filesystem::path::has_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1606 · function

```
BOOST_FORCEINLINE bool boost::filesystem::path::has_filename() const
```

AST · строки 1606–1609

```
1608 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::has_filename)(*this)
```

<a id="sym-1639758"></a>

## boost::filesystem::path::lexically_normal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1611 · function

```
BOOST_FORCEINLINE path boost::filesystem::path::lexically_normal() const
```

AST · строки 1611–1614

```
1613 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::lexically_normal)(*this)
```

<a id="sym-1639759"></a>

## boost::filesystem::path::generic_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1616 · function

```
BOOST_FORCEINLINE path boost::filesystem::path::generic_path() const
```

AST · строки 1616–1619

```
1618 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::generic_path)(*this)
```

<a id="sym-1639760"></a>

## boost::filesystem::path::make_preferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1621 · function

```
BOOST_FORCEINLINE path & boost::filesystem::path::make_preferred()
```

Границы Ctags · строки 1621–1628

```
1624 Ветка препроцессора — #if defined(BOOST_WINDOWS_API)
1625   Вызывает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::make_preferred)(*this)
1627 Возвращает *this
```

<a id="sym-1639761"></a>

## boost::filesystem::path_detail::path_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1632 · function

```
BOOST_FORCEINLINE void boost::filesystem::path_detail::path_iterator::increment()
```

AST · строки 1632–1635

```
1634 Вызывает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::increment)(*this)
```

<a id="sym-1639762"></a>

## boost::filesystem::path_detail::path_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1637 · function

```
BOOST_FORCEINLINE void boost::filesystem::path_detail::path_iterator::decrement()
```

AST · строки 1637–1640

```
1639 Вызывает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::decrement)(*this)
```

<a id="sym-1639763"></a>

## boost::filesystem::path_detail::lexicographical_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1642 · function

```
BOOST_FORCEINLINE bool boost::filesystem::path_detail::lexicographical_compare(path_iterator first1,path_iterator const & last1,path_iterator first2,path_iterator const & last2)
```

AST · строки 1642–1645

```
1644 Возвращает BOOST_FILESYSTEM_VERSIONED_SYM(detail::path_algorithms::lex_compare)(first1, last1, first2, last2) < 0
```

<a id="sym-1639764"></a>

## boost::filesystem::path::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1656 · function

```
std::string boost::filesystem::path::string() const
```

Возвращает результат string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1656–1659

```
1658 Возвращает string()
```

<a id="sym-1639765"></a>

## boost::filesystem::path::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1662 · function

```
std::wstring boost::filesystem::path::string() const
```

Возвращает результат wstring без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1662–1665

```
1664 Возвращает wstring()
```

<a id="sym-1639766"></a>

## boost::filesystem::path::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1668 · function

```
std::string boost::filesystem::path::string(codecvt_type const & cvt) const
```

Возвращает результат string с аргументами cvt. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1668–1671

```
1670 Возвращает string(cvt)
```

<a id="sym-1639767"></a>

## boost::filesystem::path::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1674 · function

```
std::wstring boost::filesystem::path::string(codecvt_type const & cvt) const
```

Возвращает результат wstring с аргументами cvt. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1674–1677

```
1676 Возвращает wstring(cvt)
```

<a id="sym-1639768"></a>

## boost::filesystem::path::generic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1680 · function

```
std::string boost::filesystem::path::generic_string() const
```

Возвращает результат generic_string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1680–1683

```
1682 Возвращает generic_string()
```

<a id="sym-1639769"></a>

## boost::filesystem::path::generic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1686 · function

```
std::wstring boost::filesystem::path::generic_string() const
```

Возвращает результат generic_wstring без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1686–1689

```
1688 Возвращает generic_wstring()
```

<a id="sym-1639770"></a>

## boost::filesystem::path::generic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1692 · function

```
std::string boost::filesystem::path::generic_string(codecvt_type const & cvt) const
```

Возвращает результат generic_string с аргументами cvt. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1692–1695

```
1694 Возвращает generic_string(cvt)
```

<a id="sym-1639771"></a>

## boost::filesystem::path::generic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/filesystem/path.hpp, строка 1698 · function

```
std::wstring boost::filesystem::path::generic_string(codecvt_type const & cvt) const
```

Возвращает результат generic_wstring с аргументами cvt. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1698–1701

```
1700 Возвращает generic_wstring(cvt)
```

<a id="sym-1639772"></a>

## boost::flyweights::assoc_container_factory_class::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/assoc_container_factory.hpp, строка 59 · function

```
handle_type boost::flyweights::assoc_container_factory_class::insert(const entry_type & x)
```

AST · строки 59–62

```
61 Возвращает cont.insert(x).first
```

<a id="sym-1639773"></a>

## boost::flyweights::assoc_container_factory_class::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/assoc_container_factory.hpp, строка 65 · function

```
handle_type boost::flyweights::assoc_container_factory_class::insert(entry_type && x)
```

AST · строки 65–68

```
67 Возвращает cont.insert(std::move(x)).first
```

<a id="sym-1639774"></a>

## boost::flyweights::assoc_container_factory_class::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/assoc_container_factory.hpp, строка 71 · function

```
void boost::flyweights::assoc_container_factory_class::erase(handle_type h)
```

Передаёт управление cont.erase с аргументами h. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает cont.erase(h)
```

<a id="sym-1639775"></a>

## boost::flyweights::assoc_container_factory_class::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/assoc_container_factory.hpp, строка 76 · function

```
const entry_type & boost::flyweights::assoc_container_factory_class::entry(handle_type h)
```

Границы Ctags · строки 76–76

```
76 Возвращает *h
```

<a id="sym-1639776"></a>

## boost::flyweights::concurrent_factory_detail::refcounted_entry::refcounted_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 43 · function

```
boost::flyweights::concurrent_factory_detail::refcounted_entry::refcounted_entry(Entry && x)
```

AST · строки 43–43

```
43 Инициализирует — :Entry{std::move(x)}
43 Пустое тело функции.
```

<a id="sym-1639777"></a>

## boost::flyweights::concurrent_factory_detail::refcounted_entry::refcounted_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 44 · function

```
boost::flyweights::concurrent_factory_detail::refcounted_entry::refcounted_entry(refcounted_entry && x)
```

AST · строки 44–45

```
44 Инициализирует — : Entry{std::move(static_cast<Entry&>(x))}
45 Пустое тело функции.
```

<a id="sym-1639778"></a>

## boost::flyweights::concurrent_factory_detail::refcounted_entry::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 47 · function

```
long boost::flyweights::concurrent_factory_detail::refcounted_entry::count() const
```

AST · строки 47–47

```
47 Возвращает ref
```

<a id="sym-1639779"></a>

## boost::flyweights::concurrent_factory_detail::refcounted_entry::add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 48 · function

```
void boost::flyweights::concurrent_factory_detail::refcounted_entry::add_ref() const
```

AST · строки 48–48

```
48 Операция — ++ref
```

<a id="sym-1639780"></a>

## boost::flyweights::concurrent_factory_detail::refcounted_entry::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 49 · function

```
void boost::flyweights::concurrent_factory_detail::refcounted_entry::release() const
```

AST · строки 49–49

```
49 Операция — --ref
```

<a id="sym-1639781"></a>

## boost::flyweights::concurrent_factory_detail::refcounted_handle::refcounted_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 59 · function

```
boost::flyweights::concurrent_factory_detail::refcounted_handle::refcounted_handle(const refcounted_handle & x)
```

AST · строки 59–59

```
59 Инициализирует — :p{x.p}
59 Вызывает p->add_ref()
```

<a id="sym-1639782"></a>

## boost::flyweights::concurrent_factory_detail::refcounted_handle::~refcounted_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 60 · function

```
boost::flyweights::concurrent_factory_detail::refcounted_handle::~refcounted_handle()
```

Передаёт управление p->release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает p->release()
```

<a id="sym-1639783"></a>

## boost::flyweights::concurrent_factory_detail::refcounted_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 62 · function

```
refcounted_handle & boost::flyweights::concurrent_factory_detail::refcounted_handle::operator =(refcounted_handle x)
```

Границы Ctags · строки 62–66

```
64 Вызывает boost::core::invoke_swap(p,x.p)
65 Возвращает *this
```

<a id="sym-1639784"></a>

## boost::flyweights::concurrent_factory_detail::refcounted_handle::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 68 · function

```
const RefcountedEntry & boost::flyweights::concurrent_factory_detail::refcounted_handle::get() const
```

Границы Ctags · строки 68–68

```
68 Возвращает *p
```

<a id="sym-1639785"></a>

## boost::flyweights::concurrent_factory_detail::refcounted_handle::refcounted_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 74 · function

```
boost::flyweights::concurrent_factory_detail::refcounted_handle::refcounted_handle(const RefcountedEntry * p_)
```

AST · строки 74–81

```
74 Инициализирует — :p{p_}
79 Вызывает BOOST_ASSERT(p!=nullptr)
80 Вызывает BOOST_ASSERT(p->count()>0)
```

<a id="sym-1639786"></a>

## boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::__anonb1e397bc0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 116 · function

```
boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::__anonb1e397bc0102
```

Лямбда AST · строки 116–130

```
116 Захват лямбды — [this]
121 Объявляет — constexpr auto gc_time=std::chrono::seconds(1);
123 Цикл — for(;;)
125   Объявляет — std::unique_lock<std::mutex> lk{m};
126   Если (cv.wait_for(lk,gc_time,[&]{return stop;}))
126     Завершает вызов без значения
128   Вызывает cont.erase_if([&](const entry_type& x){return !x.count();})
```

<a id="sym-1639787"></a>

## boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::__anonb1e397bc0102::__anonb1e397bc0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 126 · function

```
boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::__anonb1e397bc0102::__anonb1e397bc0202
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [&]
126 Возвращает stop
```

<a id="sym-1639788"></a>

## boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::__anonb1e397bc0102::__anonb1e397bc0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 128 · function

```
boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::__anonb1e397bc0102::__anonb1e397bc0302(const entry_type& x)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [&]
128 Возвращает !x.count()
```

<a id="sym-1639789"></a>

## boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::concurrent_factory_class_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 116 · function

```
boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::concurrent_factory_class_impl()
```

AST · строки 116–131

```
116 Инициализирует — :gc{[this]{ /* Garbage collector. Traverses the container every gc_time and lockedly * erases entries without any external reference. */ constexpr auto gc_time=std::chrono::seconds(1); for(;;){ { std::unique_lock<std::mutex> lk{m}; if(cv.wait_for(lk,gc_time,[&]{return stop;}))return; } cont.erase_if([&](const entry_type& x){return !x.count();}); } }}
131 Пустое тело функции.
```

<a id="sym-1639790"></a>

## boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::~concurrent_factory_class_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 133 · function

```
boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::~concurrent_factory_class_impl()
```

AST · строки 133–143

```
138 Объявляет — std::unique_lock<std::mutex> lk{m};
139 Записывает в stop значение true
141 Вызывает cv.notify_one()
142 Вызывает gc.join()
```

<a id="sym-1639791"></a>

## boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 152 · function

```
handle_type boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::insert_and_visit(Entry && x,F f)
```

AST · строки 152–163

```
154 Объявляет — const entry_type* p=nullptr;
155 Объявляет — auto g=[&p,&f](const entry_type& x){ f(static_cast<const Entry&>(x)); x.add_ref(); p=std::addressof(x); };
161 Вызывает cont.insert_and_visit(entry_type{std::move(x)},g,g)
162 Возвращает {p}
```

<a id="sym-1639792"></a>

## boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::insert_and_visit::__anonb1e397bc0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 155 · function

```
boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::insert_and_visit::__anonb1e397bc0402(const entry_type& x)
```

Лямбда AST · строки 155–159

```
155 Захват лямбды — [&p,&f]
156 Вызывает f(static_cast<const Entry&>(x))
157 Вызывает x.add_ref()
158 Записывает в p значение std::addressof(x)
```

<a id="sym-1639793"></a>

## boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 165 · function

```
void boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::erase(handle_type)
```

AST · строки 165–168

```
166 Пустое тело функции.
```

<a id="sym-1639794"></a>

## boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 170 · function

```
const Entry & boost::flyweights::concurrent_factory_detail::concurrent_factory_class_impl::entry(handle_type h)
```

Возвращает результат h.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 170–170

```
170 Возвращает h.get()
```

<a id="sym-1639795"></a>

## boost::flyweights::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/concurrent_factory.hpp, строка 219 · function

```
concurrent_factory_class<Entry,Key,Hash,Pred,Allocator>::handle_type boost::flyweights::insert_and_visit(concurrent_factory_class<Entry,Key,Hash,Pred,Allocator> & fac,Entry && x,F f)
```

AST · строки 219–223

```
222 Возвращает fac.insert_and_visit(std::move(x),f)
```

<a id="sym-1639796"></a>

## boost::flyweights::detail::archive_constructed::archive_constructed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/archive_constructed.hpp, строка 35 · function

```
boost::flyweights::detail::archive_constructed::archive_constructed(Archive & ar,const unsigned int version)
```

AST с фрагментами · строки 35–46

```
37 Вызывает core::load_construct_data_adl(ar,&get(),version)
38 Операция — BOOST_TRY{ ar>>get()
```

<a id="sym-1639797"></a>

## boost::flyweights::detail::archive_constructed::archive_constructed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/archive_constructed.hpp, строка 49 · function

```
boost::flyweights::detail::archive_constructed::archive_constructed(const char * name,Archive & ar,const unsigned int version)
```

AST с фрагментами · строки 49–60

```
51 Вызывает core::load_construct_data_adl(ar,&get(),version)
52 Операция — BOOST_TRY{ ar>>serialization::make_nvp(name,get())
```

<a id="sym-1639798"></a>

## boost::flyweights::detail::archive_constructed::~archive_constructed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/archive_constructed.hpp, строка 62 · function

```
boost::flyweights::detail::archive_constructed::~archive_constructed()
```

AST · строки 62–65

```
64 Вызывает (&get())->~T()
```

<a id="sym-1639799"></a>

## boost::flyweights::detail::archive_constructed::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/archive_constructed.hpp, строка 67 · function

```
T & boost::flyweights::detail::archive_constructed::get()
```

Границы Ctags · строки 67–67

```
67 Возвращает *static_cast<T*>(static_cast<void*>(&space))
```

<a id="sym-1639800"></a>

## boost::flyweights::detail::default_value_policy::rep_type::rep_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/default_value_policy.hpp, строка 47 · function

```
boost::flyweights::detail::default_value_policy::rep_type::rep_type()
```

AST · строки 47–47

```
47 Инициализирует — :x()
47 Пустое тело функции.
```

<a id="sym-1639801"></a>

## boost::flyweights::detail::default_value_policy::rep_type::BOOST_FLYWEIGHT_PERFECT_FWD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/default_value_policy.hpp, строка 53 · function

```
boost::flyweights::detail::default_value_policy::rep_type::BOOST_FLYWEIGHT_PERFECT_FWD(explicit rep_type,BOOST_FLYWEIGHT_PERFECT_FWD_CTR_BODY)
```

Границы Ctags · строки 53–59

```
59 Пустое тело функции.
```

<a id="sym-1639802"></a>

## boost::flyweights::detail::default_value_policy::rep_type::rep_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/default_value_policy.hpp, строка 62 · function

```
boost::flyweights::detail::default_value_policy::rep_type::rep_type(rep_type && r)
```

AST · строки 62–62

```
62 Инициализирует — :x(std::move(r.x))
62 Пустое тело функции.
```

<a id="sym-1639803"></a>

## boost::flyweights::detail::default_value_policy::rep_type::operator const value_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/default_value_policy.hpp, строка 65 · function

```
boost::flyweights::detail::default_value_policy::rep_type::operator const value_type&() const
```

Границы Ctags · строки 65–65

```
65 Возвращает x
```

<a id="sym-1639804"></a>

## boost::flyweights::detail::default_value_policy::key_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/default_value_policy.hpp, строка 70 · function

```
void boost::flyweights::detail::default_value_policy::key_construct_value(const rep_type &)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1639805"></a>

## boost::flyweights::detail::default_value_policy::copy_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/default_value_policy.hpp, строка 71 · function

```
void boost::flyweights::detail::default_value_policy::copy_construct_value(const rep_type &,const value_type &)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1639806"></a>

## boost::flyweights::detail::default_value_policy::move_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/default_value_policy.hpp, строка 74 · function

```
void boost::flyweights::detail::default_value_policy::move_construct_value(const rep_type &,value_type &&)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1639807"></a>

## boost::flyweights::detail::flyweight_core_tracking_helper::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 62 · function

```
const entry_type & boost::flyweights::detail::flyweight_core_tracking_helper::entry(const handle_type & h)
```

Возвращает результат core::entry с аргументами h. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–65

```
64 Возвращает core::entry(h)
```

<a id="sym-1639808"></a>

## boost::flyweights::detail::flyweight_core_tracking_helper::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 68 · function

```
void boost::flyweights::detail::flyweight_core_tracking_helper::erase(const handle_type & h,Checker chk)
```

AST · строки 68–74

```
70 Операция — typedef typename core::lock_type lock_type;
71 Вызывает core::init()
72 Объявляет — lock_type lock(core::mutex());
72 Операция — (void)lock
73 Если (chk(h))
73   Вызывает core::factory().erase(h)
```

<a id="sym-1639809"></a>

## boost::flyweights::detail::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 84 · function

```
Factory::handle_type boost::flyweights::detail::insert_and_visit(Factory & fac,const Entry & x,F f)
```

AST с фрагментами · строки 84–98

```
86 Операция — typedef typename Factory::handle_type handle_type;
88 Объявляет — handle_type h(fac.insert(x));
89 Операция — BOOST_TRY{ f(fac.entry(h))
```

<a id="sym-1639810"></a>

## boost::flyweights::detail::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 103 · function

```
Factory::handle_type boost::flyweights::detail::insert_and_visit(Factory & fac,Entry && x,F f)
```

AST с фрагментами · строки 103–117

```
105 Операция — typedef typename Factory::handle_type handle_type;
107 Объявляет — handle_type h(fac.insert(std::forward<Entry>(x)));
108 Операция — BOOST_TRY{ f(fac.entry(h))
```

<a id="sym-1639811"></a>

## boost::flyweights::detail::flyweight_core::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 153 · function

```
bool boost::flyweights::detail::flyweight_core::init()
```

AST · строки 153–163

```
155 Если (static_initializer)
155   Возвращает true
156 Иначе
157   Объявляет — holder_arg& a=holder_type::get();
158   Записывает в static_factory_ptr значение &a.factory
159   Записывает в static_mutex_ptr значение &a.mutex
160   Записывает в static_initializer значение (static_factory_ptr!=0)
161   Возвращает static_initializer
```

<a id="sym-1639812"></a>

## boost::flyweights::detail::flyweight_core::BOOST_FLYWEIGHT_PERFECT_FWD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 172 · function

```
boost::flyweights::detail::flyweight_core::BOOST_FLYWEIGHT_PERFECT_FWD(static handle_type insert,BOOST_FLYWEIGHT_PERFECT_FWD_INSERT_BODY)
```

Возвращает результат insert_value с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 172–178

```
178 Возвращает insert_value(x)
```

<a id="sym-1639813"></a>

## boost::flyweights::detail::flyweight_core::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 179 · function

```
handle_type boost::flyweights::detail::flyweight_core::insert(value_type & x)
```

Возвращает результат insert_value с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает insert_value(x)
```

<a id="sym-1639814"></a>

## boost::flyweights::detail::flyweight_core::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 182 · function

```
handle_type boost::flyweights::detail::flyweight_core::insert(const value_type && x)
```

Возвращает результат insert_value с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает insert_value(x)
```

<a id="sym-1639815"></a>

## boost::flyweights::detail::flyweight_core::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 183 · function

```
handle_type boost::flyweights::detail::flyweight_core::insert(value_type && x)
```

AST · строки 183–183

```
183 Возвращает insert_value(std::move(x))
```

<a id="sym-1639816"></a>

## boost::flyweights::detail::flyweight_core::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 186 · function

```
const entry_type & boost::flyweights::detail::flyweight_core::entry(const base_handle_type & h)
```

Границы Ctags · строки 186–189

```
188 Возвращает factory().entry(h)
```

<a id="sym-1639817"></a>

## boost::flyweights::detail::flyweight_core::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 191 · function

```
const value_type & boost::flyweights::detail::flyweight_core::value(const handle_type & h)
```

Границы Ctags · строки 191–194

```
193 Возвращает static_cast<const rep_type&>(entry(h))
```

<a id="sym-1639818"></a>

## boost::flyweights::detail::flyweight_core::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 196 · function

```
const key_type & boost::flyweights::detail::flyweight_core::key(const handle_type & h)
```

Границы Ctags · строки 196–201

```
200 Возвращает static_cast<const rep_type&>(entry(h))
```

<a id="sym-1639819"></a>

## boost::flyweights::detail::flyweight_core::factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 203 · function

```
factory_type & boost::flyweights::detail::flyweight_core::factory()
```

Границы Ctags · строки 203–206

```
205 Возвращает *static_factory_ptr
```

<a id="sym-1639820"></a>

## boost::flyweights::detail::flyweight_core::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 208 · function

```
mutex_type & boost::flyweights::detail::flyweight_core::mutex()
```

Границы Ctags · строки 208–211

```
210 Возвращает *static_mutex_ptr
```

<a id="sym-1639821"></a>

## boost::flyweights::detail::flyweight_core::key_construct_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 228 · function

```
void boost::flyweights::detail::flyweight_core::key_construct_value::operator ()(const entry_type & e) const
```

AST · строки 228–231

```
230 Вызывает ValuePolicy::key_construct_value(static_cast<const rep_type&>(e))
```

<a id="sym-1639822"></a>

## boost::flyweights::detail::flyweight_core::copy_construct_value::copy_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 236 · function

```
boost::flyweights::detail::flyweight_core::copy_construct_value::copy_construct_value(const value_type & x_)
```

AST · строки 236–236

```
236 Инициализирует — :x(x_)
236 Пустое тело функции.
```

<a id="sym-1639823"></a>

## boost::flyweights::detail::flyweight_core::copy_construct_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 238 · function

```
void boost::flyweights::detail::flyweight_core::copy_construct_value::operator ()(const entry_type & e) const
```

AST · строки 238–241

```
240 Вызывает ValuePolicy::copy_construct_value(static_cast<const rep_type&>(e),x)
```

<a id="sym-1639824"></a>

## boost::flyweights::detail::flyweight_core::move_construct_value::move_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 249 · function

```
boost::flyweights::detail::flyweight_core::move_construct_value::move_construct_value(value_type && x_)
```

AST · строки 249–249

```
249 Инициализирует — :x(x_)
249 Пустое тело функции.
```

<a id="sym-1639825"></a>

## boost::flyweights::detail::flyweight_core::move_construct_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 251 · function

```
void boost::flyweights::detail::flyweight_core::move_construct_value::operator ()(const entry_type & e) const
```

AST · строки 251–255

```
253 Вызывает ValuePolicy::move_construct_value( static_cast<const rep_type&>(e),std::move(x))
```

<a id="sym-1639826"></a>

## boost::flyweights::detail::flyweight_core::insert_rep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 261 · function

```
handle_type boost::flyweights::detail::flyweight_core::insert_rep(const rep_type & x)
```

AST · строки 261–274

```
263 Вызывает init()
264 Объявляет — entry_type e(x);
265 Объявляет — lock_type lock(mutex());
265 Операция — (void)lock
267 Ветка препроцессора — #if !defined(BOOST_NO_CXX11_RVALUE_REFERENCES)
268   Возвращает static_cast<handle_type>( insert_and_visit(factory(),std::move(e),key_construct_value()))
270   Ветка препроцессора — #else
271     Возвращает static_cast<handle_type>( insert_and_visit(factory(),e,key_construct_value()))
```

<a id="sym-1639827"></a>

## boost::flyweights::detail::flyweight_core::insert_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 276 · function

```
handle_type boost::flyweights::detail::flyweight_core::insert_value(const value_type & x)
```

AST · строки 276–289

```
278 Вызывает init()
279 Объявляет — entry_type e((rep_type(x)));
280 Объявляет — lock_type lock(mutex());
280 Операция — (void)lock
282 Ветка препроцессора — #if !defined(BOOST_NO_CXX11_RVALUE_REFERENCES)
283   Возвращает static_cast<handle_type>( insert_and_visit(factory(),std::move(e),copy_construct_value(x)))
285   Ветка препроцессора — #else
286     Возвращает static_cast<handle_type>( insert_and_visit(factory(),e,copy_construct_value(x)))
```

<a id="sym-1639828"></a>

## boost::flyweights::detail::flyweight_core::insert_rep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 292 · function

```
handle_type boost::flyweights::detail::flyweight_core::insert_rep(rep_type && x)
```

AST · строки 292–300

```
294 Вызывает init()
295 Объявляет — entry_type e(std::move(x));
296 Объявляет — lock_type lock(mutex());
296 Операция — (void)lock
298 Возвращает static_cast<handle_type>( insert_and_visit(factory(),std::move(e),key_construct_value()))
```

<a id="sym-1639829"></a>

## boost::flyweights::detail::flyweight_core::insert_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/flyweight_core.hpp, строка 302 · function

```
handle_type boost::flyweights::detail::flyweight_core::insert_value(value_type && x)
```

AST · строки 302–311

```
304 Вызывает init()
305 Объявляет — entry_type e(rep_type(std::move(x)));
306 Объявляет — lock_type lock(mutex());
306 Операция — (void)lock
308 Возвращает static_cast<handle_type>( insert_and_visit( factory(),std::move(e),move_construct_value(std::move(x))))
```

<a id="sym-1639830"></a>

## boost::flyweights::detail::recursive_lightweight_mutex::recursive_lightweight_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/recursive_lw_mutex.hpp, строка 39 · function

```
boost::flyweights::detail::recursive_lightweight_mutex::recursive_lightweight_mutex()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1639831"></a>

## boost::flyweights::detail::recursive_lightweight_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/recursive_lw_mutex.hpp, строка 46 · function

```
boost::flyweights::detail::recursive_lightweight_mutex::scoped_lock::scoped_lock(recursive_lightweight_mutex & m)
```

AST · строки 46–46

```
46 Инициализирует — :m_(m.m_)
46 Вызывает m_.lock()
```

<a id="sym-1639832"></a>

## boost::flyweights::detail::recursive_lightweight_mutex::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/recursive_lw_mutex.hpp, строка 47 · function

```
boost::flyweights::detail::recursive_lightweight_mutex::scoped_lock::~scoped_lock()
```

Передаёт управление m_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает m_.unlock()
```

<a id="sym-1639833"></a>

## boost::flyweights::detail::recursive_lightweight_mutex::recursive_lightweight_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/recursive_lw_mutex.hpp, строка 77 · function

```
boost::flyweights::detail::recursive_lightweight_mutex::recursive_lightweight_mutex()
```

AST · строки 77–84

```
79 Объявляет — pthread_mutexattr_t attr;
80 Вызывает BOOST_VERIFY(pthread_mutexattr_init(&attr)==0)
81 Вызывает BOOST_VERIFY(pthread_mutexattr_settype(&attr,PTHREAD_MUTEX_RECURSIVE)==0)
82 Вызывает BOOST_VERIFY(pthread_mutex_init(&m_,&attr)==0)
83 Вызывает BOOST_VERIFY(pthread_mutexattr_destroy(&attr)==0)
```

<a id="sym-1639834"></a>

## boost::flyweights::detail::recursive_lightweight_mutex::~recursive_lightweight_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/recursive_lw_mutex.hpp, строка 86 · function

```
boost::flyweights::detail::recursive_lightweight_mutex::~recursive_lightweight_mutex()
```

Передаёт управление pthread_mutex_destroy с аргументами &m_. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает pthread_mutex_destroy(&m_)
```

<a id="sym-1639835"></a>

## boost::flyweights::detail::recursive_lightweight_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/recursive_lw_mutex.hpp, строка 93 · function

```
boost::flyweights::detail::recursive_lightweight_mutex::scoped_lock::scoped_lock(recursive_lightweight_mutex & m)
```

AST · строки 93–96

```
93 Инициализирует — :m_(m.m_)
95 Вызывает BOOST_VERIFY(pthread_mutex_lock(&m_)==0)
```

<a id="sym-1639836"></a>

## boost::flyweights::detail::recursive_lightweight_mutex::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/recursive_lw_mutex.hpp, строка 98 · function

```
boost::flyweights::detail::recursive_lightweight_mutex::scoped_lock::~scoped_lock()
```

AST · строки 98–98

```
98 Вызывает BOOST_VERIFY(pthread_mutex_unlock(&m_)==0)
```

<a id="sym-1639837"></a>

## boost::flyweights::detail::flyweight_value_address::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/serialization_helper.hpp, строка 41 · function

```
result_type boost::flyweights::detail::flyweight_value_address::operator ()(const Flyweight & x) const
```

AST · строки 41–41

```
41 Возвращает &x.get()
```

<a id="sym-1639838"></a>

## boost::flyweights::detail::save_helper::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/serialization_helper.hpp, строка 59 · function

```
size_type boost::flyweights::detail::save_helper::size() const
```

Возвращает результат t.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает t.size()
```

<a id="sym-1639839"></a>

## boost::flyweights::detail::save_helper::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/serialization_helper.hpp, строка 61 · function

```
size_type boost::flyweights::detail::save_helper::find(const Flyweight & x) const
```

AST · строки 61–65

```
63 Возвращает multi_index::project<0>(t,multi_index::get<1>(t).find(&x.get())) -t.begin()
```

<a id="sym-1639840"></a>

## boost::flyweights::detail::save_helper::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/serialization_helper.hpp, строка 67 · function

```
void boost::flyweights::detail::save_helper::push_back(const Flyweight & x)
```

Передаёт управление t.push_back с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает t.push_back(x)
```

<a id="sym-1639841"></a>

## boost::flyweights::detail::load_helper::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/serialization_helper.hpp, строка 82 · function

```
size_type boost::flyweights::detail::load_helper::size() const
```

Возвращает результат t.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает t.size()
```

<a id="sym-1639842"></a>

## boost::flyweights::detail::load_helper::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/serialization_helper.hpp, строка 84 · function

```
Flyweight boost::flyweights::detail::load_helper::operator [](size_type n) const
```

Возвращает результат индексирования t значением n. Проверка допустимости индекса внутри оператора [] зависит от типа t.

AST · строки 84–84

```
84 Возвращает t[n]
```

<a id="sym-1639843"></a>

## boost::flyweights::detail::load_helper::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/detail/serialization_helper.hpp, строка 86 · function

```
void boost::flyweights::detail::load_helper::push_back(const Flyweight & x)
```

Передаёт управление t.push_back с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает t.push_back(x)
```

<a id="sym-1639844"></a>

## boost::flyweights::flyweight::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 181 · function

```
bool boost::flyweights::flyweight::init()
```

Возвращает результат core::init без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает core::init()
```

<a id="sym-1639845"></a>

## boost::flyweights::flyweight::initializer::initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 186 · function

```
boost::flyweights::flyweight::initializer::initializer()
```

AST · строки 186–186

```
186 Инициализирует — :b(init())
186 Пустое тело функции.
```

<a id="sym-1639846"></a>

## boost::flyweights::flyweight::flyweight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 193 · function

```
boost::flyweights::flyweight::flyweight()
```

AST · строки 193–193

```
193 Инициализирует — :h(core::insert())
193 Пустое тело функции.
```

<a id="sym-1639847"></a>

## boost::flyweights::flyweight::BOOST_FLYWEIGHT_PERFECT_FWD_WITH_ARGS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 198 · function

```
boost::flyweights::flyweight::BOOST_FLYWEIGHT_PERFECT_FWD_WITH_ARGS(explicit flyweight,BOOST_FLYWEIGHT_PERFECT_FWD_CTR_BODY)
```

Границы Ctags · строки 198–210

```
210 Пустое тело функции.
```

<a id="sym-1639848"></a>

## boost::flyweights::flyweight::flyweight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 213 · function

```
boost::flyweights::flyweight::flyweight(const flyweight & x)
```

AST · строки 213–213

```
213 Инициализирует — :h(x.h)
213 Пустое тело функции.
```

<a id="sym-1639849"></a>

## boost::flyweights::flyweight::flyweight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 214 · function

```
boost::flyweights::flyweight::flyweight(flyweight & x)
```

AST · строки 214–214

```
214 Инициализирует — :h(x.h)
214 Пустое тело функции.
```

<a id="sym-1639850"></a>

## boost::flyweights::flyweight::flyweight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 217 · function

```
boost::flyweights::flyweight::flyweight(const flyweight && x)
```

AST · строки 217–217

```
217 Инициализирует — :h(x.h)
217 Пустое тело функции.
```

<a id="sym-1639851"></a>

## boost::flyweights::flyweight::flyweight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 218 · function

```
boost::flyweights::flyweight::flyweight(flyweight && x)
```

AST · строки 218–218

```
218 Инициализирует — :h(x.h)
218 Пустое тело функции.
```

<a id="sym-1639852"></a>

## boost::flyweights::flyweight::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 225 · function

```
boost::enable_if<boost::is_convertible<std::initializer_list<V>,key_type>,flyweight &>::type boost::flyweights::flyweight::operator =(std::initializer_list<V> list)
```

AST · строки 225–228

```
227 Возвращает operator=(flyweight(list))
```

<a id="sym-1639853"></a>

## boost::flyweights::flyweight::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 231 · function

```
flyweight & boost::flyweights::flyweight::operator =(const flyweight & x)
```

Границы Ctags · строки 231–231

```
231 Записывает в h значение x.h
231 Возвращает *this
```

<a id="sym-1639854"></a>

## boost::flyweights::flyweight::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 232 · function

```
flyweight & boost::flyweights::flyweight::operator =(const value_type & x)
```

Границы Ctags · строки 232–232

```
232 Возвращает operator=(flyweight(x))
```

<a id="sym-1639855"></a>

## boost::flyweights::flyweight::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 235 · function

```
flyweight & boost::flyweights::flyweight::operator =(value_type && x)
```

Границы Ctags · строки 235–238

```
237 Возвращает operator=(flyweight(std::move(x)))
```

<a id="sym-1639856"></a>

## boost::flyweights::flyweight::get_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 243 · function

```
const key_type & boost::flyweights::flyweight::get_key() const
```

Возвращает результат core::key с аргументами h. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 243–247

```
246 Возвращает core::key(h)
```

<a id="sym-1639857"></a>

## boost::flyweights::flyweight::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 249 · function

```
const value_type & boost::flyweights::flyweight::get() const
```

Возвращает результат core::value с аргументами h. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 249–249

```
249 Возвращает core::value(h)
```

<a id="sym-1639858"></a>

## boost::flyweights::flyweight::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 250 · function

```
const value_type & boost::flyweights::flyweight::operator *() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 250–250

```
250 Возвращает get()
```

<a id="sym-1639859"></a>

## boost::flyweights::flyweight::operator const value_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 251 · function

```
boost::flyweights::flyweight::operator const value_type&() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 251–251

```
251 Возвращает get()
```

<a id="sym-1639860"></a>

## boost::flyweights::flyweight::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 252 · function

```
const value_type * boost::flyweights::flyweight::operator ->() const
```

AST · строки 252–253

```
253 Возвращает boost::addressof(get())
```

<a id="sym-1639861"></a>

## boost::flyweights::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 257 · function

```
bool boost::flyweights::operator ==(const flyweight & x,const flyweight & y)
```

Границы Ctags с фрагментами · строки 257–269

```
259 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC,<1930)
264   Возвращает boost::addressof(core::value(x.h))==boost::addressof(core::value(y.h))
266   Ветка препроцессора — #else
267     Возвращает boost::addressof(x.get())==boost::addressof(y.get())
```

<a id="sym-1639862"></a>

## boost::flyweights::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 271 · function

```
bool boost::flyweights::operator !=(const flyweight & x,const flyweight & y)
```

Границы Ctags · строки 271–274

```
273 Возвращает !(x==y)
```

<a id="sym-1639863"></a>

## boost::flyweights::flyweight::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 278 · function

```
void boost::flyweights::flyweight::swap(flyweight & x)
```

Передаёт управление boost::core::invoke_swap с аргументами h,x.h. Сам вызов записан как отдельная инструкция.

AST · строки 278–278

```
278 Вызывает boost::core::invoke_swap(h,x.h)
```

<a id="sym-1639864"></a>

## boost::flyweights::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 298 · function

```
bool boost::flyweights::operator ==(const flyweight<T1,BOOST_FLYWEIGHT_TEMPL_ARGS (1)> & x,const flyweight<T2,BOOST_FLYWEIGHT_TEMPL_ARGS (2)> & y)
```

AST · строки 298–303

```
302 Возвращает x.get()==y.get()
```

<a id="sym-1639865"></a>

## boost::flyweights::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 309 · function

```
bool boost::flyweights::operator <(const flyweight<T1,BOOST_FLYWEIGHT_TEMPL_ARGS (1)> & x,const flyweight<T2,BOOST_FLYWEIGHT_TEMPL_ARGS (2)> & y)
```

AST · строки 309–314

```
313 Возвращает x.get()<y.get()
```

<a id="sym-1639866"></a>

## boost::flyweights::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 321 · function

```
bool boost::flyweights::operator ==(const flyweight<T1,BOOST_FLYWEIGHT_TEMPL_ARGS (1)> & x,const T2 & y)
```

AST · строки 321–325

```
324 Возвращает x.get()==y
```

<a id="sym-1639867"></a>

## boost::flyweights::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 331 · function

```
bool boost::flyweights::operator ==(const T1 & x,const flyweight<T2,BOOST_FLYWEIGHT_TEMPL_ARGS (2)> & y)
```

AST · строки 331–335

```
334 Возвращает x==y.get()
```

<a id="sym-1639868"></a>

## boost::flyweights::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 341 · function

```
bool boost::flyweights::operator <(const flyweight<T1,BOOST_FLYWEIGHT_TEMPL_ARGS (1)> & x,const T2 & y)
```

AST · строки 341–345

```
344 Возвращает x.get()<y
```

<a id="sym-1639869"></a>

## boost::flyweights::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 351 · function

```
bool boost::flyweights::operator <(const T1 & x,const flyweight<T2,BOOST_FLYWEIGHT_TEMPL_ARGS (2)> & y)
```

AST · строки 351–355

```
354 Возвращает x<y.get()
```

<a id="sym-1639870"></a>

## boost::flyweights::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 420 · function

```
boost::flyweights::swap(flyweight<T,BOOST_FLYWEIGHT_TEMPL_ARGS (_)> & x,flyweight<T,BOOST_FLYWEIGHT_TEMPL_ARGS (_)> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 420–425

```
424 Вызывает x.swap(y)
```

<a id="sym-1639871"></a>

## boost::flyweights::BOOST_TEMPLATED_STREAM

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight.hpp, строка 444 · function

```
boost::flyweights::BOOST_TEMPLATED_STREAM(istream,ElemType,Traits)
```

Границы Ctags · строки 444–457

```
448 Операция — typedef typename flyweight< T,BOOST_FLYWEIGHT_TEMPL_ARGS(_) >::value_type value_type;
453 Объявляет — value_type t(x.get());
454 Операция — in>>t
455 Записывает в x значение t
456 Возвращает in
```

<a id="sym-1639872"></a>

## boost::flyweights::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight_fwd.hpp, строка 52 · prototype

```
bool boost::flyweights::operator ==(const flyweight<T1,BOOST_FLYWEIGHT_TEMPL_ARGS (1)> & x,const flyweight<T2,BOOST_FLYWEIGHT_TEMPL_ARGS (2)> & y)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639864)

<a id="sym-1639873"></a>

## boost::flyweights::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight_fwd.hpp, строка 60 · prototype

```
bool boost::flyweights::operator <(const flyweight<T1,BOOST_FLYWEIGHT_TEMPL_ARGS (1)> & x,const flyweight<T2,BOOST_FLYWEIGHT_TEMPL_ARGS (2)> & y)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639865)

<a id="sym-1639874"></a>

## boost::flyweights::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight_fwd.hpp, строка 69 · prototype

```
bool boost::flyweights::operator ==(const flyweight<T1,BOOST_FLYWEIGHT_TEMPL_ARGS (1)> & x,const T2 & y)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639866)

<a id="sym-1639875"></a>

## boost::flyweights::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight_fwd.hpp, строка 76 · prototype

```
bool boost::flyweights::operator ==(const T1 & x,const flyweight<T2,BOOST_FLYWEIGHT_TEMPL_ARGS (2)> & y)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639867)

<a id="sym-1639876"></a>

## boost::flyweights::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight_fwd.hpp, строка 83 · prototype

```
bool boost::flyweights::operator <(const flyweight<T1,BOOST_FLYWEIGHT_TEMPL_ARGS (1)> & x,const T2 & y)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639868)

<a id="sym-1639877"></a>

## boost::flyweights::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight_fwd.hpp, строка 90 · prototype

```
bool boost::flyweights::operator <(const T1 & x,const flyweight<T2,BOOST_FLYWEIGHT_TEMPL_ARGS (2)> & y)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639869)

<a id="sym-1639878"></a>

## boost::flyweights::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight_fwd.hpp, строка 140 · prototype

```
boost::flyweights::swap(flyweight<T,BOOST_FLYWEIGHT_TEMPL_ARGS (_)> & x,flyweight<T,BOOST_FLYWEIGHT_TEMPL_ARGS (_)> & y)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639870)

<a id="sym-1639879"></a>

## boost::flyweights::BOOST_TEMPLATED_STREAM

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight_fwd.hpp, строка 158 · prototype

```
boost::flyweights::BOOST_TEMPLATED_STREAM(istream,ElemType,Traits)
```

[Разбор связанной реализации](symbols-1640.md#sym-1639871)

<a id="sym-1639880"></a>

## boost::flyweights::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/flyweight_fwd.hpp, строка 203 · prototype

```
std::size_t boost::flyweights::hash_value(const flyweight<T,BOOST_FLYWEIGHT_TEMPL_ARGS (_)> & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639881"></a>

## boost::flyweights::hashed_factory_class::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/hashed_factory.hpp, строка 74 · function

```
handle_type boost::flyweights::hashed_factory_class::insert(const Entry & x)
```

AST · строки 74–77

```
76 Возвращает &*cont.insert(x).first
```

<a id="sym-1639882"></a>

## boost::flyweights::hashed_factory_class::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/hashed_factory.hpp, строка 80 · function

```
handle_type boost::flyweights::hashed_factory_class::insert(Entry && x)
```

AST · строки 80–83

```
82 Возвращает &*cont.insert(std::move(x)).first
```

<a id="sym-1639883"></a>

## boost::flyweights::hashed_factory_class::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/hashed_factory.hpp, строка 86 · function

```
void boost::flyweights::hashed_factory_class::erase(handle_type h)
```

AST · строки 86–89

```
88 Вызывает cont.erase(cont.iterator_to(*h))
```

<a id="sym-1639884"></a>

## boost::flyweights::hashed_factory_class::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/hashed_factory.hpp, строка 91 · function

```
const Entry & boost::flyweights::hashed_factory_class::entry(handle_type h)
```

Границы Ctags · строки 91–91

```
91 Возвращает *h
```

<a id="sym-1639885"></a>

## boost::flyweights::detail::variant_key_value::rep_type::BOOST_FLYWEIGHT_PERFECT_FWD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 67 · function

```
boost::flyweights::detail::variant_key_value::rep_type::BOOST_FLYWEIGHT_PERFECT_FWD(explicit rep_type,BOOST_FLYWEIGHT_PERFECT_FWD_CTR_BODY)
```

Границы Ctags · строки 67–77

```
75 Если (!x.value_cted)
75   Операция — new(key_ptr())key_type(*x.key_ptr())
76 Иначе
76   Операция — new(key_ptr())key_type(key_from_value(*x.value_ptr()))
```

<a id="sym-1639886"></a>

## boost::flyweights::detail::variant_key_value::rep_type::rep_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 79 · function

```
boost::flyweights::detail::variant_key_value::rep_type::rep_type(const value_type & x)
```

AST · строки 79–82

```
79 Инициализирует — :value_cted(false)
81 Операция — new(key_ptr())key_type(key_from_value(x))
```

<a id="sym-1639887"></a>

## boost::flyweights::detail::variant_key_value::rep_type::rep_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 85 · function

```
boost::flyweights::detail::variant_key_value::rep_type::rep_type(rep_type && x)
```

AST · строки 85–89

```
85 Инициализирует — :value_cted(false)
87 Если (!x.value_cted)
87   Операция — new(key_ptr())key_type(std::move(*x.key_ptr()))
88 Иначе
88   Операция — new(key_ptr())key_type(key_from_value(*x.value_ptr()))
```

<a id="sym-1639888"></a>

## boost::flyweights::detail::variant_key_value::rep_type::rep_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 91 · function

```
boost::flyweights::detail::variant_key_value::rep_type::rep_type(value_type && x)
```

AST · строки 91–94

```
91 Инициализирует — :value_cted(false)
93 Операция — new(key_ptr())key_type(key_from_value(x))
```

<a id="sym-1639889"></a>

## boost::flyweights::detail::variant_key_value::rep_type::~rep_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 97 · function

```
boost::flyweights::detail::variant_key_value::rep_type::~rep_type()
```

AST · строки 97–101

```
99 Если (value_cted)
99   Вызывает value_ptr()->~value_type()
100 Иначе
100   Вызывает key_ptr()->~key_type()
```

<a id="sym-1639890"></a>

## boost::flyweights::detail::variant_key_value::rep_type::operator const key_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 103 · function

```
boost::flyweights::detail::variant_key_value::rep_type::operator const key_type&() const
```

Границы Ctags · строки 103–109

```
107 Если (value_cted)
107   Возвращает key_from_value(*value_ptr())
108 Иначе
108   Возвращает *key_ptr()
```

<a id="sym-1639891"></a>

## boost::flyweights::detail::variant_key_value::rep_type::operator const value_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 111 · function

```
boost::flyweights::detail::variant_key_value::rep_type::operator const value_type&() const
```

Границы Ctags · строки 111–115

```
113 Вызывает BOOST_ASSERT(value_cted)
114 Возвращает *value_ptr()
```

<a id="sym-1639892"></a>

## boost::flyweights::detail::variant_key_value::rep_type::key_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 120 · function

```
key_type * boost::flyweights::detail::variant_key_value::rep_type::key_ptr() const
```

AST · строки 120–123

```
122 Возвращает static_cast<key_type*>(static_cast<void*>(&key_spc))
```

<a id="sym-1639893"></a>

## boost::flyweights::detail::variant_key_value::rep_type::value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 125 · function

```
value_type * boost::flyweights::detail::variant_key_value::rep_type::value_ptr() const
```

AST · строки 125–128

```
127 Возвращает static_cast<value_type*>(static_cast<void*>(&value_spc))
```

<a id="sym-1639894"></a>

## boost::flyweights::detail::variant_key_value::rep_type::key_from_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 130 · function

```
const key_type & boost::flyweights::detail::variant_key_value::rep_type::key_from_value(const value_type & x)
```

Границы Ctags · строки 130–134

```
132 Объявляет — KeyFromValue k;
133 Возвращает k(x)
```

<a id="sym-1639895"></a>

## boost::flyweights::detail::variant_key_value::rep_type::key_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 136 · function

```
void boost::flyweights::detail::variant_key_value::rep_type::key_construct_value() const
```

AST · строки 136–143

```
138 Если (!value_cted)
139   Операция — new(value_ptr())value_type(*key_ptr())
140   Вызывает key_ptr()->~key_type()
141   Записывает в value_cted значение true
```

<a id="sym-1639896"></a>

## boost::flyweights::detail::variant_key_value::rep_type::copy_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 145 · function

```
void boost::flyweights::detail::variant_key_value::rep_type::copy_construct_value(const value_type & x) const
```

AST · строки 145–152

```
147 Если (!value_cted)
148   Операция — new(value_ptr())value_type(x)
149   Вызывает key_ptr()->~key_type()
150   Записывает в value_cted значение true
```

<a id="sym-1639897"></a>

## boost::flyweights::detail::variant_key_value::rep_type::move_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 155 · function

```
void boost::flyweights::detail::variant_key_value::rep_type::move_construct_value(value_type && x) const
```

AST · строки 155–162

```
157 Если (!value_cted)
158   Операция — new(value_ptr())value_type(std::move(x))
159   Вызывает key_ptr()->~key_type()
160   Записывает в value_cted значение true
```

<a id="sym-1639898"></a>

## boost::flyweights::detail::variant_key_value::key_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 176 · function

```
void boost::flyweights::detail::variant_key_value::key_construct_value(const rep_type & r)
```

Передаёт управление r.key_construct_value без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает r.key_construct_value()
```

<a id="sym-1639899"></a>

## boost::flyweights::detail::variant_key_value::copy_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 181 · function

```
void boost::flyweights::detail::variant_key_value::copy_construct_value(const rep_type & r,const value_type & x)
```

Передаёт управление r.copy_construct_value с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает r.copy_construct_value(x)
```

<a id="sym-1639900"></a>

## boost::flyweights::detail::variant_key_value::move_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 187 · function

```
void boost::flyweights::detail::variant_key_value::move_construct_value(const rep_type & r,value_type && x)
```

AST · строки 187–190

```
189 Вызывает r.move_construct_value(std::move(x))
```

<a id="sym-1639901"></a>

## boost::flyweights::detail::product_key_value::rep_type::rep_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 213 · function

```
boost::flyweights::detail::product_key_value::rep_type::rep_type()
```

AST · строки 213–213

```
213 Инициализирует — :key(),value_cted(false)
213 Пустое тело функции.
```

<a id="sym-1639902"></a>

## boost::flyweights::detail::product_key_value::rep_type::BOOST_FLYWEIGHT_PERFECT_FWD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 219 · function

```
boost::flyweights::detail::product_key_value::rep_type::BOOST_FLYWEIGHT_PERFECT_FWD(explicit rep_type,BOOST_FLYWEIGHT_PERFECT_FWD_CTR_BODY)
```

Границы Ctags · строки 219–225

```
225 Пустое тело функции.
```

<a id="sym-1639903"></a>

## boost::flyweights::detail::product_key_value::rep_type::rep_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 226 · function

```
boost::flyweights::detail::product_key_value::rep_type::rep_type(const value_type &)
```

AST · строки 226–226

```
226 Инициализирует — :key(no_key_from_value_failure())
226 Пустое тело функции.
```

<a id="sym-1639904"></a>

## boost::flyweights::detail::product_key_value::rep_type::rep_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 229 · function

```
boost::flyweights::detail::product_key_value::rep_type::rep_type(rep_type && x)
```

AST · строки 229–229

```
229 Инициализирует — :key(std::move(x.key)),value_cted(false)
229 Пустое тело функции.
```

<a id="sym-1639905"></a>

## boost::flyweights::detail::product_key_value::rep_type::rep_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 230 · function

```
boost::flyweights::detail::product_key_value::rep_type::rep_type(value_type &&)
```

AST · строки 230–230

```
230 Инициализирует — :key(no_key_from_value_failure())
230 Пустое тело функции.
```

<a id="sym-1639906"></a>

## boost::flyweights::detail::product_key_value::rep_type::~rep_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 233 · function

```
boost::flyweights::detail::product_key_value::rep_type::~rep_type()
```

AST · строки 233–236

```
235 Если (value_cted)
235   Вызывает value_ptr()->~value_type()
```

<a id="sym-1639907"></a>

## boost::flyweights::detail::product_key_value::rep_type::operator const key_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 238 · function

```
boost::flyweights::detail::product_key_value::rep_type::operator const key_type&() const
```

Границы Ctags · строки 238–238

```
238 Возвращает key
```

<a id="sym-1639908"></a>

## boost::flyweights::detail::product_key_value::rep_type::operator const value_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 240 · function

```
boost::flyweights::detail::product_key_value::rep_type::operator const value_type&() const
```

Границы Ctags · строки 240–244

```
242 Вызывает BOOST_ASSERT(value_cted)
243 Возвращает *value_ptr()
```

<a id="sym-1639909"></a>

## boost::flyweights::detail::product_key_value::rep_type::value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 249 · function

```
value_type * boost::flyweights::detail::product_key_value::rep_type::value_ptr() const
```

AST · строки 249–252

```
251 Возвращает static_cast<value_type*>(static_cast<void*>(&value_spc))
```

<a id="sym-1639910"></a>

## boost::flyweights::detail::product_key_value::rep_type::no_key_from_value_failure::operator const key_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 261 · prototype

```
boost::flyweights::detail::product_key_value::rep_type::no_key_from_value_failure::operator const key_type&() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1639911"></a>

## boost::flyweights::detail::product_key_value::rep_type::key_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 264 · function

```
void boost::flyweights::detail::product_key_value::rep_type::key_construct_value() const
```

AST · строки 264–270

```
266 Если (!value_cted)
267   Операция — new(value_ptr())value_type(key)
268   Записывает в value_cted значение true
```

<a id="sym-1639912"></a>

## boost::flyweights::detail::product_key_value::key_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 280 · function

```
void boost::flyweights::detail::product_key_value::key_construct_value(const rep_type & r)
```

Передаёт управление r.key_construct_value без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает r.key_construct_value()
```

<a id="sym-1639913"></a>

## boost::flyweights::detail::product_key_value::copy_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 290 · function

```
void boost::flyweights::detail::product_key_value::copy_construct_value(const rep_type &,const value_type &)
```

AST · строки 290–290

```
290 Пустое тело функции.
```

<a id="sym-1639914"></a>

## boost::flyweights::detail::product_key_value::move_construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/key_value.hpp, строка 293 · function

```
void boost::flyweights::detail::product_key_value::move_construct_value(const rep_type &,value_type &&)
```

AST · строки 293–293

```
293 Пустое тело функции.
```

<a id="sym-1639915"></a>

## boost::flyweights::detail::refcounted_value::refcounted_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 57 · function

```
boost::flyweights::detail::refcounted_value::refcounted_value(const Value & x_)
```

AST · строки 57–59

```
57 Инициализирует — : x(x_),ref(0),del_ref(0)
59 Пустое тело функции.
```

<a id="sym-1639916"></a>

## boost::flyweights::detail::refcounted_value::refcounted_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 61 · function

```
boost::flyweights::detail::refcounted_value::refcounted_value(const refcounted_value & r)
```

AST · строки 61–63

```
61 Инициализирует — : x(r.x),ref(0),del_ref(0)
63 Пустое тело функции.
```

<a id="sym-1639917"></a>

## boost::flyweights::detail::refcounted_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 65 · function

```
refcounted_value & boost::flyweights::detail::refcounted_value::operator =(const refcounted_value & r)
```

Границы Ctags · строки 65–69

```
67 Записывает в x значение r.x
68 Возвращает *this
```

<a id="sym-1639918"></a>

## boost::flyweights::detail::refcounted_value::refcounted_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 72 · function

```
boost::flyweights::detail::refcounted_value::refcounted_value(Value && x_)
```

AST · строки 72–74

```
72 Инициализирует — : x(std::move(x_)),ref(0),del_ref(0)
74 Пустое тело функции.
```

<a id="sym-1639919"></a>

## boost::flyweights::detail::refcounted_value::refcounted_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 76 · function

```
boost::flyweights::detail::refcounted_value::refcounted_value(refcounted_value && r)
```

AST · строки 76–78

```
76 Инициализирует — : x(std::move(r.x)),ref(0),del_ref(0)
78 Пустое тело функции.
```

<a id="sym-1639920"></a>

## boost::flyweights::detail::refcounted_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 80 · function

```
refcounted_value & boost::flyweights::detail::refcounted_value::operator =(refcounted_value && r)
```

Границы Ctags · строки 80–84

```
82 Записывает в x значение std::move(r.x)
83 Возвращает *this
```

<a id="sym-1639921"></a>

## boost::flyweights::detail::refcounted_value::operator const Value&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 87 · function

```
boost::flyweights::detail::refcounted_value::operator const Value&() const
```

Границы Ctags · строки 87–87

```
87 Возвращает x
```

<a id="sym-1639922"></a>

## boost::flyweights::detail::refcounted_value::operator const Key&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 88 · function

```
boost::flyweights::detail::refcounted_value::operator const Key&() const
```

Границы Ctags · строки 88–88

```
88 Возвращает x
```

<a id="sym-1639923"></a>

## boost::flyweights::detail::refcounted_value::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 95 · function

```
long boost::flyweights::detail::refcounted_value::count() const
```

AST · строки 95–95

```
95 Возвращает ref
```

<a id="sym-1639924"></a>

## boost::flyweights::detail::refcounted_value::add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 96 · function

```
long boost::flyweights::detail::refcounted_value::add_ref() const
```

AST · строки 96–96

```
96 Возвращает ++ref
```

<a id="sym-1639925"></a>

## boost::flyweights::detail::refcounted_value::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 97 · function

```
bool boost::flyweights::detail::refcounted_value::release() const
```

AST · строки 97–97

```
97 Возвращает (--ref==0)
```

<a id="sym-1639926"></a>

## boost::flyweights::detail::refcounted_value::add_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 99 · function

```
void boost::flyweights::detail::refcounted_value::add_deleter() const
```

AST · строки 99–99

```
99 Операция — ++del_ref
```

<a id="sym-1639927"></a>

## boost::flyweights::detail::refcounted_value::release_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 100 · function

```
bool boost::flyweights::detail::refcounted_value::release_deleter() const
```

AST · строки 100–100

```
100 Возвращает (--del_ref==0)
```

<a id="sym-1639928"></a>

## boost::flyweights::detail::refcounted_handle::refcounted_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 112 · function

```
boost::flyweights::detail::refcounted_handle::refcounted_handle(const Handle & h_)
```

AST · строки 112–117

```
112 Инициализирует — :h(h_)
114 Если (TrackingHelper::entry(*this).add_ref()==1)
115   Вызывает TrackingHelper::entry(*this).add_deleter()
```

<a id="sym-1639929"></a>

## boost::flyweights::detail::refcounted_handle::refcounted_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 119 · function

```
boost::flyweights::detail::refcounted_handle::refcounted_handle(const refcounted_handle & x)
```

AST · строки 119–122

```
119 Инициализирует — :h(x.h)
121 Вызывает TrackingHelper::entry(*this).add_ref()
```

<a id="sym-1639930"></a>

## boost::flyweights::detail::refcounted_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 124 · function

```
refcounted_handle & boost::flyweights::detail::refcounted_handle::operator =(refcounted_handle x)
```

Границы Ctags · строки 124–128

```
126 Вызывает this->swap(x)
127 Возвращает *this
```

<a id="sym-1639931"></a>

## boost::flyweights::detail::refcounted_handle::~refcounted_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 130 · function

```
boost::flyweights::detail::refcounted_handle::~refcounted_handle()
```

AST · строки 130–135

```
132 Если (TrackingHelper::entry(*this).release())
133   Вызывает TrackingHelper::erase(*this,check_erase)
```

<a id="sym-1639932"></a>

## boost::flyweights::detail::refcounted_handle::operator const Handle&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 137 · function

```
boost::flyweights::detail::refcounted_handle::operator const Handle&() const
```

Границы Ctags · строки 137–137

```
137 Возвращает h
```

<a id="sym-1639933"></a>

## boost::flyweights::detail::refcounted_handle::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 139 · function

```
void boost::flyweights::detail::refcounted_handle::swap(refcounted_handle & x)
```

Передаёт управление boost::core::invoke_swap с аргументами h,x.h. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает boost::core::invoke_swap(h,x.h)
```

<a id="sym-1639934"></a>

## boost::flyweights::detail::refcounted_handle::check_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 145 · function

```
bool boost::flyweights::detail::refcounted_handle::check_erase(const refcounted_handle & x)
```

AST · строки 145–148

```
147 Возвращает TrackingHelper::entry(x).release_deleter()
```

<a id="sym-1639935"></a>

## boost::flyweights::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 154 · function

```
void boost::flyweights::detail::swap(refcounted_handle<Handle,TrackingHelper> & x,refcounted_handle<Handle,TrackingHelper> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 154–159

```
158 Вызывает x.swap(y)
```

<a id="sym-1639936"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/refcounted.hpp, строка 169 · function

```
void boost::swap(::boost::flyweights::detail::refcounted_handle<Handle,TrackingHelper> & x,::boost::flyweights::detail::refcounted_handle<Handle,TrackingHelper> & y)
```

AST · строки 169–174

```
173 Вызывает ::boost::flyweights::detail::swap(x,y)
```

<a id="sym-1639937"></a>

## boost::flyweights::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/serialize.hpp, строка 36 · function

```
void boost::flyweights::serialize(Archive & ar,::boost::flyweights::flyweight<T,Arg1,Arg2,Arg3> & f,const unsigned int version)
```

Передаёт управление core::split_free с аргументами ar,f,version. Сам вызов записан как отдельная инструкция.

AST · строки 36–41

```
40 Вызывает core::split_free(ar,f,version)
```

<a id="sym-1639938"></a>

## boost::flyweights::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/serialize.hpp, строка 47 · function

```
void boost::flyweights::save(Archive & ar,const::boost::flyweights::flyweight<T,Arg1,Arg2,Arg3> & f,const unsigned int)
```

AST · строки 47–63

```
51 Операция — typedef ::boost::flyweights::flyweight<T,Arg1,Arg2,Arg3> flyweight;
52 Операция — typedef ::boost::flyweights::detail::save_helper<flyweight> helper;
53 Операция — typedef typename helper::size_type size_type;
55 Объявляет — helper& hlp=ar.template get_helper<helper>();
57 Объявляет — size_type n=hlp.find(f);
58 Операция — ar<<make_nvp("item",n)
59 Если (n==hlp.size())
60   Операция — ar<<make_nvp("key",f.get_key())
61   Вызывает hlp.push_back(f)
```

<a id="sym-1639939"></a>

## boost::flyweights::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/serialize.hpp, строка 69 · function

```
void boost::flyweights::load(Archive & ar,::boost::flyweights::flyweight<T,Arg1,Arg2,Arg3> & f,const unsigned int version)
```

AST · строки 69–91

```
73 Операция — typedef ::boost::flyweights::flyweight<T,Arg1,Arg2,Arg3> flyweight;
74 Операция — typedef typename flyweight::key_type key_type;
75 Операция — typedef ::boost::flyweights::detail::load_helper<flyweight> helper;
76 Операция — typedef typename helper::size_type size_type;
78 Объявляет — helper& hlp=ar.template get_helper<helper>();
80 Объявляет — size_type n=0;
81 Операция — ar>>make_nvp("item",n)
82 Если (n>hlp.size())
83   Вызывает throw_exception(std::runtime_error("Invalid or corrupted archive"))
85 Иначе
85   Если (n==hlp.size())
86     Объявляет — ::boost::flyweights::detail::archive_constructed<key_type> k( "key",ar,version);
88     Вызывает hlp.push_back(flyweight(k.get()))
90 Записывает в f значение hlp[n]
```

<a id="sym-1639940"></a>

## boost::flyweights::static_holder_class::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/flyweight/static_holder.hpp, строка 31 · function

```
C & boost::flyweights::static_holder_class::get()
```

Границы Ctags · строки 31–35

```
33 Объявляет — static C c;
34 Возвращает c
```

<a id="sym-1639941"></a>

## boost::foreach::in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 120 · function

```
std::pair<T,T> boost::foreach::in_range(T begin,T end)
```

Возвращает результат std::make_pair с аргументами begin, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает std::make_pair(begin, end)
```

<a id="sym-1639942"></a>

## boost_foreach_is_lightweight_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 174 · function

```
boost::foreach::is_lightweight_proxy<T> * boost_foreach_is_lightweight_proxy(T * &,BOOST_FOREACH_TAG_DEFAULT)
```

AST · строки 174–174

```
174 Возвращает 0
```

<a id="sym-1639943"></a>

## boost_foreach_is_lightweight_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 178 · function

```
boost::mpl::true_ * boost_foreach_is_lightweight_proxy(std::pair<T,T> * &,boost::foreach::tag)
```

AST · строки 178–178

```
178 Возвращает 0
```

<a id="sym-1639944"></a>

## boost_foreach_is_lightweight_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 182 · function

```
boost::mpl::true_ * boost_foreach_is_lightweight_proxy(boost::iterator_range<T> * &,boost::foreach::tag)
```

AST · строки 182–182

```
182 Возвращает 0
```

<a id="sym-1639945"></a>

## boost_foreach_is_lightweight_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 186 · function

```
boost::mpl::true_ * boost_foreach_is_lightweight_proxy(boost::sub_range<T> * &,boost::foreach::tag)
```

AST · строки 186–186

```
186 Возвращает 0
```

<a id="sym-1639946"></a>

## boost_foreach_is_lightweight_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 190 · function

```
boost::mpl::true_ * boost_foreach_is_lightweight_proxy(T ** &,boost::foreach::tag)
```

AST · строки 190–190

```
190 Возвращает 0
```

<a id="sym-1639947"></a>

## boost_foreach_is_noncopyable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 199 · function

```
boost::foreach::is_noncopyable<T> * boost_foreach_is_noncopyable(T * &,BOOST_FOREACH_TAG_DEFAULT)
```

AST · строки 199–199

```
199 Возвращает 0
```

<a id="sym-1639948"></a>

## boost::foreach_detail_::and_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 211 · function

```
boost::mpl::and_<Bool1,Bool2> * boost::foreach_detail_::and_(Bool1 *,Bool2 *)
```

AST · строки 211–211

```
211 Возвращает 0
```

<a id="sym-1639949"></a>

## boost::foreach_detail_::and_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 214 · function

```
boost::mpl::and_<Bool1,Bool2,Bool3> * boost::foreach_detail_::and_(Bool1 *,Bool2 *,Bool3 *)
```

AST · строки 214–214

```
214 Возвращает 0
```

<a id="sym-1639950"></a>

## boost::foreach_detail_::or_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 217 · function

```
boost::mpl::or_<Bool1,Bool2> * boost::foreach_detail_::or_(Bool1 *,Bool2 *)
```

AST · строки 217–217

```
217 Возвращает 0
```

<a id="sym-1639951"></a>

## boost::foreach_detail_::or_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 220 · function

```
boost::mpl::or_<Bool1,Bool2,Bool3> * boost::foreach_detail_::or_(Bool1 *,Bool2 *,Bool3 *)
```

AST · строки 220–220

```
220 Возвращает 0
```

<a id="sym-1639952"></a>

## boost::foreach_detail_::not_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 223 · function

```
boost::mpl::not_<Bool1> * boost::foreach_detail_::not_(Bool1 *)
```

AST · строки 223–223

```
223 Возвращает 0
```

<a id="sym-1639953"></a>

## boost::foreach_detail_::is_array_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 226 · function

```
boost::is_array<T> * boost::foreach_detail_::is_array_(T const &)
```

AST · строки 226–226

```
226 Возвращает 0
```

<a id="sym-1639954"></a>

## boost::foreach_detail_::is_const_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 229 · function

```
boost::is_const<T> * boost::foreach_detail_::is_const_(T &)
```

AST · строки 229–229

```
229 Возвращает 0
```

<a id="sym-1639955"></a>

## boost::foreach_detail_::is_const_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 233 · function

```
boost::mpl::true_ * boost::foreach_detail_::is_const_(T const &)
```

AST · строки 233–233

```
233 Возвращает 0
```

<a id="sym-1639956"></a>

## boost::foreach_detail_::is_rvalue_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 238 · function

```
boost::mpl::false_ * boost::foreach_detail_::is_rvalue_(T &,int)
```

AST · строки 238–238

```
238 Возвращает 0
```

<a id="sym-1639957"></a>

## boost::foreach_detail_::is_rvalue_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 241 · function

```
boost::mpl::true_ * boost::foreach_detail_::is_rvalue_(T const &,...)
```

AST · строки 241–241

```
241 Возвращает 0
```

<a id="sym-1639958"></a>

## boost::foreach_detail_::is_rvalue_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 244 · function

```
boost::is_rvalue_reference<T &&> * boost::foreach_detail_::is_rvalue_(T &&,int)
```

AST · строки 244–244

```
244 Возвращает 0
```

<a id="sym-1639959"></a>

## boost::foreach_detail_::auto_any_base::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 254 · function

```
boost::foreach_detail_::auto_any_base::operator bool() const
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 254–257

```
256 Возвращает false
```

<a id="sym-1639960"></a>

## boost::foreach_detail_::auto_any::auto_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 263 · function

```
boost::foreach_detail_::auto_any::auto_any(T const & t)
```

AST · строки 263–266

```
264 Инициализирует — : item(t)
265 Пустое тело функции.
```

<a id="sym-1639961"></a>

## boost::foreach_detail_::auto_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 277 · function

```
BOOST_DEDUCED_TYPENAME boost::mpl::if_<C,T const,T>::type & boost::foreach_detail_::auto_any_cast(auto_any_t a)
```

Границы Ctags · строки 277–280

```
279 Возвращает static_cast<auto_any<T> const &>(a).item
```

<a id="sym-1639962"></a>

## boost::foreach_detail_::encode_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 409 · function

```
type2type<T> * boost::foreach_detail_::encode_type(T &,boost::false_type *)
```

AST · строки 409–409

```
409 Возвращает 0
```

<a id="sym-1639963"></a>

## boost::foreach_detail_::encode_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 412 · function

```
type2type<T,const_> * boost::foreach_detail_::encode_type(T const &,boost::true_type *)
```

AST · строки 412–412

```
412 Возвращает 0
```

<a id="sym-1639964"></a>

## boost::foreach_detail_::encode_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 415 · function

```
type2type<T> * boost::foreach_detail_::encode_type(T &,boost::mpl::false_ *)
```

AST · строки 415–415

```
415 Возвращает 0
```

<a id="sym-1639965"></a>

## boost::foreach_detail_::encode_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 418 · function

```
type2type<T,const_> * boost::foreach_detail_::encode_type(T const &,boost::mpl::true_ *)
```

AST · строки 418–418

```
418 Возвращает 0
```

<a id="sym-1639966"></a>

## boost::foreach_detail_::set_false

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 423 · function

```
bool boost::foreach_detail_::set_false(bool & b)
```

AST · строки 423–427

```
425 Записывает в b значение false
426 Возвращает false
```

<a id="sym-1639967"></a>

## boost::foreach_detail_::to_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 433 · function

```
T * & boost::foreach_detail_::to_ptr(T const &)
```

Границы Ctags · строки 433–437

```
435 Объявляет — static T *t = 0;
436 Возвращает t
```

<a id="sym-1639968"></a>

## boost::foreach_detail_::__anon551a8ff80102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 443 · function

```
boost::foreach_detail_::__anon551a8ff80102
```

Тело лямбды · строки 443–446

```
444 Объявляет — static T (*t)[N] = 0;
445 Возвращает t
```

<a id="sym-1639969"></a>

## boost::foreach_detail_::to_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 442 · function

```
T (* &)[N]{}T & derefof (T * t) boost::foreach_detail_::to_ptr(T (&)[N])
```

Границы Ctags · строки 442–461

```
456 Возвращает reinterpret_cast<T &>( *const_cast<char *>( reinterpret_cast<char const volatile *>(t) ) )
```

<a id="sym-1639970"></a>

## boost::foreach_detail_::rvalue_probe::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 497 · function

```
boost::foreach_detail_::rvalue_probe::operator value_type()
```

Границы Ctags · строки 497–497

```
497 Возвращает *reinterpret_cast<value_type *>(this)
```

<a id="sym-1639971"></a>

## boost::foreach_detail_::rvalue_probe::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 498 · function

```
boost::foreach_detail_::rvalue_probe::operator T&() const
```

Границы Ctags · строки 498–498

```
498 Возвращает *reinterpret_cast<T *>(const_cast<rvalue_probe *>(this))
```

<a id="sym-1639972"></a>

## boost::foreach_detail_::make_probe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 502 · function

```
rvalue_probe<T> const boost::foreach_detail_::make_probe(T const &)
```

AST · строки 502–505

```
504 Возвращает rvalue_probe<T>()
```

<a id="sym-1639973"></a>

## boost::foreach_detail_::rvalue_probe::rvalue_probe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 527 · function

```
boost::foreach_detail_::rvalue_probe::rvalue_probe(T & t,bool & b)
```

AST · строки 527–531

```
528 Инициализирует — : value(t) , is_rvalue(b)
530 Пустое тело функции.
```

<a id="sym-1639974"></a>

## boost::foreach_detail_::rvalue_probe::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 545 · function

```
boost::foreach_detail_::rvalue_probe::operator value_type()
```

Границы Ctags · строки 545–549

```
547 Записывает в this->is_rvalue значение true
548 Возвращает this->value
```

<a id="sym-1639975"></a>

## boost::foreach_detail_::rvalue_probe::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 551 · function

```
boost::foreach_detail_::rvalue_probe::operator T&() const
```

Границы Ctags · строки 551–554

```
553 Возвращает this->value
```

<a id="sym-1639976"></a>

## boost::foreach_detail_::make_probe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 562 · function

```
rvalue_probe<T> boost::foreach_detail_::make_probe(T & t,bool & b)
```

AST · строки 562–562

```
562 Возвращает rvalue_probe<T>(t, b)
```

<a id="sym-1639977"></a>

## boost::foreach_detail_::make_probe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 565 · function

```
rvalue_probe<T const> boost::foreach_detail_::make_probe(T const & t,bool & b)
```

AST · строки 565–565

```
565 Возвращает rvalue_probe<T const>(t, b)
```

<a id="sym-1639978"></a>

## boost::foreach_detail_::simple_variant::simple_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 573 · function

```
boost::foreach_detail_::simple_variant::simple_variant(T const * t)
```

AST · строки 573–577

```
574 Инициализирует — : is_rvalue(false)
576 Записывает в *static_cast<T const **>(this->data.address()) значение t
```

<a id="sym-1639979"></a>

## boost::foreach_detail_::simple_variant::simple_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 579 · function

```
boost::foreach_detail_::simple_variant::simple_variant(T const & t)
```

AST · строки 579–583

```
580 Инициализирует — : is_rvalue(true)
582 Операция — ::new(this->data.address()) T(t)
```

<a id="sym-1639980"></a>

## boost::foreach_detail_::simple_variant::simple_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 585 · function

```
boost::foreach_detail_::simple_variant::simple_variant(simple_variant const & that)
```

AST · строки 585–592

```
586 Инициализирует — : is_rvalue(that.is_rvalue)
588 Если (this->is_rvalue)
589   Операция — ::new(this->data.address()) T(*that.get())
590 Иначе
591   Записывает в *static_cast<T const **>(this->data.address()) значение that.get()
```

<a id="sym-1639981"></a>

## boost::foreach_detail_::simple_variant::~simple_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 594 · function

```
boost::foreach_detail_::simple_variant::~simple_variant()
```

AST · строки 594–598

```
596 Если (this->is_rvalue)
597   Вызывает this->get()->~T()
```

<a id="sym-1639982"></a>

## boost::foreach_detail_::simple_variant::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 600 · function

```
T const * boost::foreach_detail_::simple_variant::get() const
```

AST · строки 600–606

```
602 Если (this->is_rvalue)
603   Возвращает static_cast<T const *>(this->data.address())
604 Иначе
605   Возвращает *static_cast<T const * const *>(this->data.address())
```

<a id="sym-1639983"></a>

## boost::foreach_detail_::simple_variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 610 · prototype

```
simple_variant & boost::foreach_detail_::simple_variant::operator =(simple_variant const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639984"></a>

## boost::foreach_detail_::should_copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 620 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<boost::mpl::or_<LValue,IsProxy>,IsProxy>::type * boost::foreach_detail_::should_copy_impl(LValue *,IsProxy *,bool *)
```

AST · строки 620–623

```
622 Возвращает 0
```

<a id="sym-1639985"></a>

## boost::foreach_detail_::should_copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 627 · function

```
bool * boost::foreach_detail_::should_copy_impl(boost::mpl::false_ *,boost::mpl::false_ *,bool * is_rvalue)
```

AST · строки 627–630

```
629 Возвращает is_rvalue
```

<a id="sym-1639986"></a>

## boost::foreach_detail_::contain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 638 · function

```
auto_any<T> boost::foreach_detail_::contain(T const & t,boost::mpl::true_ *)
```

AST · строки 638–641

```
640 Возвращает auto_any<T>(t)
```

<a id="sym-1639987"></a>

## boost::foreach_detail_::contain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 644 · function

```
auto_any<T * > boost::foreach_detail_::contain(T & t,boost::mpl::false_ *)
```

AST · строки 644–652

```
647 Ветка препроцессора — #if BOOST_WORKAROUND(__SUNPRO_CC, BOOST_TESTED_AT(0x570))
648   Возвращает auto_any<T *>(&t)
649   Ветка препроцессора — #else
650     Возвращает auto_any<T *>(boost::addressof(t))
```

<a id="sym-1639988"></a>

## boost::foreach_detail_::contain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 657 · function

```
auto_any<simple_variant<T>> boost::foreach_detail_::contain(T const & t,bool * rvalue)
```

AST · строки 657–660

```
659 Возвращает auto_any<simple_variant<T> >(*rvalue ? simple_variant<T>(t) : simple_variant<T>(&t))
```

<a id="sym-1639989"></a>

## boost::foreach_detail_::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 668 · function

```
auto_any<BOOST_DEDUCED_TYPENAME foreach_iterator<T,C>::type> boost::foreach_detail_::begin(auto_any_t col,type2type<T,C> *,boost::mpl::true_ *)
```

AST с фрагментами · строки 668–672

```
670 Возвращает auto_any<BOOST_DEDUCED_TYPENAME foreach_iterator<T, C>::type>( boost::begin(auto_any_cast<T, C>(col)))
```

<a id="sym-1639990"></a>

## boost::foreach_detail_::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 676 · function

```
auto_any<BOOST_DEDUCED_TYPENAME foreach_iterator<T,C>::type> boost::foreach_detail_::begin(auto_any_t col,type2type<T,C> *,boost::mpl::false_ *)
```

AST с фрагментами · строки 676–682

```
678 Операция — typedef BOOST_DEDUCED_TYPENAME type2type<T, C>::type type;
679 Операция — typedef BOOST_DEDUCED_TYPENAME foreach_iterator<T, C>::type iterator;
680 Возвращает auto_any<BOOST_DEDUCED_TYPENAME foreach_iterator<T, C>::type>( iterator(boost::begin(BOOST_FOREACH_DEREFOF((auto_any_cast<type *, boost::mpl::false_>(col))))))
```

<a id="sym-1639991"></a>

## boost::foreach_detail_::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 687 · function

```
auto_any<BOOST_DEDUCED_TYPENAME foreach_iterator<T,const_>::type> boost::foreach_detail_::begin(auto_any_t col,type2type<T,const_> *,bool *)
```

AST с фрагментами · строки 687–691

```
689 Возвращает auto_any<BOOST_DEDUCED_TYPENAME foreach_iterator<T, const_>::type>( boost::begin(*auto_any_cast<simple_variant<T>, boost::mpl::false_>(col).get()))
```

<a id="sym-1639992"></a>

## boost::foreach_detail_::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 697 · function

```
auto_any<T * > boost::foreach_detail_::begin(auto_any_t col,type2type<T *,C> *,boost::mpl::true_ *)
```

AST · строки 697–700

```
699 Возвращает auto_any<T *>(auto_any_cast<T *, boost::mpl::false_>(col))
```

<a id="sym-1639993"></a>

## boost::foreach_detail_::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 708 · function

```
auto_any<BOOST_DEDUCED_TYPENAME foreach_iterator<T,C>::type> boost::foreach_detail_::end(auto_any_t col,type2type<T,C> *,boost::mpl::true_ *)
```

AST с фрагментами · строки 708–712

```
710 Возвращает auto_any<BOOST_DEDUCED_TYPENAME foreach_iterator<T, C>::type>( boost::end(auto_any_cast<T, C>(col)))
```

<a id="sym-1639994"></a>

## boost::foreach_detail_::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 716 · function

```
auto_any<BOOST_DEDUCED_TYPENAME foreach_iterator<T,C>::type> boost::foreach_detail_::end(auto_any_t col,type2type<T,C> *,boost::mpl::false_ *)
```

AST с фрагментами · строки 716–722

```
718 Операция — typedef BOOST_DEDUCED_TYPENAME type2type<T, C>::type type;
719 Операция — typedef BOOST_DEDUCED_TYPENAME foreach_iterator<T, C>::type iterator;
720 Возвращает auto_any<BOOST_DEDUCED_TYPENAME foreach_iterator<T, C>::type>( iterator(boost::end(BOOST_FOREACH_DEREFOF((auto_any_cast<type *, boost::mpl::false_>(col))))))
```

<a id="sym-1639995"></a>

## boost::foreach_detail_::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 727 · function

```
auto_any<BOOST_DEDUCED_TYPENAME foreach_iterator<T,const_>::type> boost::foreach_detail_::end(auto_any_t col,type2type<T,const_> *,bool *)
```

AST с фрагментами · строки 727–731

```
729 Возвращает auto_any<BOOST_DEDUCED_TYPENAME foreach_iterator<T, const_>::type>( boost::end(*auto_any_cast<simple_variant<T>, boost::mpl::false_>(col).get()))
```

<a id="sym-1639996"></a>

## boost::foreach_detail_::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 737 · function

```
auto_any<int> boost::foreach_detail_::end(auto_any_t,type2type<T *,C> *,boost::mpl::true_ *)
```

AST · строки 737–740

```
739 Возвращает auto_any<int>(0)
```

<a id="sym-1639997"></a>

## boost::foreach_detail_::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 747 · function

```
bool boost::foreach_detail_::done(auto_any_t cur,auto_any_t end,type2type<T,C> *)
```

AST с фрагментами · строки 747–751

```
749 Операция — typedef BOOST_DEDUCED_TYPENAME foreach_iterator<T, C>::type iter_t;
750 Возвращает auto_any_cast<iter_t, boost::mpl::false_>(cur) == auto_any_cast<iter_t, boost::mpl::false_>(end)
```

<a id="sym-1639998"></a>

## boost::foreach_detail_::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 755 · function

```
bool boost::foreach_detail_::done(auto_any_t cur,auto_any_t,type2type<T *,C> *)
```

AST · строки 755–758

```
757 Возвращает ! *auto_any_cast<T *, boost::mpl::false_>(cur)
```

<a id="sym-1639999"></a>

## boost::foreach_detail_::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 765 · function

```
void boost::foreach_detail_::next(auto_any_t cur,type2type<T,C> *)
```

AST с фрагментами · строки 765–769

```
767 Операция — typedef BOOST_DEDUCED_TYPENAME foreach_iterator<T, C>::type iter_t;
768 Операция — ++auto_any_cast<iter_t, boost::mpl::false_>(cur)
```

<a id="sym-1640000"></a>

## boost::foreach_detail_::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 776 · function

```
BOOST_DEDUCED_TYPENAME foreach_reference<T,C>::type boost::foreach_detail_::deref(auto_any_t cur,type2type<T,C> *)
```

AST с фрагментами · строки 776–780

```
778 Операция — typedef BOOST_DEDUCED_TYPENAME foreach_iterator<T, C>::type iter_t;
779 Возвращает *auto_any_cast<iter_t, boost::mpl::false_>(cur)
```

