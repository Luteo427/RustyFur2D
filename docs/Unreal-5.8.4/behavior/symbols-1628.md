# Записи 1627001–1628000

[По модулям](README.md) · [Предыдущий том](symbols-1627.md) · [Следующий том](symbols-1629.md)

<a id="sym-1627001"></a>

## boost::cobalt::experimental::make_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 372 · function

```
auto boost::cobalt::experimental::make_context(Func && func,std::allocator_arg_t,StackAlloc && salloc,Args &&...args)
```

AST · строки 372–377

```
374 Возвращает make_context<typename std::tuple_element_t<0u, callable_traits::args_t<Func>>::return_type>( std::forward<Func>(func), std::allocator_arg, std::forward<StackAlloc>(salloc), std::forward<Args>(args)... )
```

<a id="sym-1627002"></a>

## boost::cobalt::experimental::make_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 381 · function

```
auto boost::cobalt::experimental::make_context(Func && func,Args &&...args)
```

AST · строки 381–386

```
383 Возвращает make_context<typename std::tuple_element_t<0u, callable_traits::args_t<Func>>::return_type>( std::forward<Func>(func), std::forward<Args>(args)... )
```

<a id="sym-1627003"></a>

## boost::cobalt::experimental::frame::__anon2515788c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/frame.hpp, строка 20 · function

```
boost::cobalt::experimental::frame::__anon2515788c0102(frame * ff)
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — []
20 Вызывает static_cast<Impl*>(ff)->resume()
```

<a id="sym-1627004"></a>

## boost::cobalt::experimental::frame::__anon2515788c0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/frame.hpp, строка 21 · function

```
boost::cobalt::experimental::frame::__anon2515788c0202(frame * ff)
```

Лямбда AST · строки 21–21

```
21 Захват лямбды — []
21 Вызывает static_cast<Impl*>(ff)->destroy()
```

<a id="sym-1627005"></a>

## boost::cobalt::experimental::frame::frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/frame.hpp, строка 26 · function

```
boost::cobalt::experimental::frame::frame(Args &&...args)
```

AST · строки 26–28

```
26 Инициализирует — : promise(std::forward<Args>(args)...)
27 Пустое тело функции.
```

<a id="sym-1627006"></a>

## std::coroutine_handle::operator coroutine_handle<>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 20 · function

```
std::coroutine_handle::operator coroutine_handle<>() const
```

Границы Ctags · строки 20–20

```
20 Возвращает coroutine_handle<>::from_address(address())
```

<a id="sym-1627007"></a>

## std::coroutine_handle::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 22 · function

```
std::coroutine_handle::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 22–22

```
22 Возвращает true
```

<a id="sym-1627008"></a>

## std::coroutine_handle::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 24 · function

```
bool std::coroutine_handle::done() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-1627009"></a>

## std::coroutine_handle::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 25 · function

```
void std::coroutine_handle::operator ()() const
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1627010"></a>

## std::coroutine_handle::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 27 · function

```
void std::coroutine_handle::resume() const
```

Передаёт управление frame_->promiseresume без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает frame_->promiseresume()
```

<a id="sym-1627011"></a>

## std::coroutine_handle::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 28 · function

```
void std::coroutine_handle::destroy() const
```

Передаёт управление frame_->destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает frame_->destroy()
```

<a id="sym-1627012"></a>

## std::coroutine_handle::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 30 · function

```
boost::asio::basic_yield_context<Executor> & std::coroutine_handle::promise() const
```

Границы Ctags · строки 30–30

```
30 Возвращает frame_->promise
```

<a id="sym-1627013"></a>

## std::coroutine_handle::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 32 · function

```
void * std::coroutine_handle::address() const
```

AST · строки 32–32

```
32 Возвращает frame_
```

<a id="sym-1627014"></a>

## std::coroutine_handle::yield_context_frame::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 38 · function

```
void std::coroutine_handle::yield_context_frame::resume()
```

Передаёт управление lifetime.resume без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает lifetime.resume()
```

<a id="sym-1627015"></a>

## std::coroutine_handle::yield_context_frame::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 42 · function

```
void std::coroutine_handle::yield_context_frame::destroy()
```

AST · строки 42–46

```
45 Объявляет — auto lf = std::move(lifetime);
```

<a id="sym-1627016"></a>

## std::coroutine_handle::coroutine_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 51 · function

```
std::coroutine_handle::coroutine_handle(yield_context_frame & frame)
```

AST · строки 51–51

```
51 Инициализирует — : frame_(&frame)
51 Пустое тело функции.
```

<a id="sym-1627017"></a>

## boost::cobalt::experimental::await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 60 · function

```
auto boost::cobalt::experimental::await(Aw && aw,boost::asio::basic_yield_context<Executor> ctx)
```

AST · строки 60–87

```
62 Если (!std::forward<Aw>(aw).await_ready())
65   Операция — using ch = std::coroutine_handle<boost::asio::basic_yield_context<Executor>>;
66   Объявляет — typename ch::yield_context_frame fr{std::move(ctx)};
67   Объявляет — ch h{fr};
68   Вызывает ctx.spawned_thread_->suspend_with( [&] { using rt = decltype(std::forward<Aw>(aw).await_suspend(h)); if constexpr (std::is_void_v<rt>) std::forward<Aw>(aw).await_suspend(h); else if constexpr (std::is_same_v<rt, bool>) { if (!std::forward<Aw>(aw).await_suspend(h)) ctx.spawned_thread_->resume(); } else std::forward<Aw>(aw).await_suspend(h).resume(); } )
85 Возвращает std::forward<Aw>(aw).await_resume()
```

<a id="sym-1627018"></a>

## boost::cobalt::experimental::await::__anon5170a27c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 70 · function

```
boost::cobalt::experimental::await::__anon5170a27c0102
```

Лямбда AST · строки 70–81

```
69 Захват лямбды — [&]
71 Операция — using rt = decltype(std::forward<Aw>(aw).await_suspend(h));
72 Если (std::is_void_v<rt>)
73   Вызывает std::forward<Aw>(aw).await_suspend(h)
74 Иначе
74   Если (std::is_same_v<rt, bool>)
76     Если (!std::forward<Aw>(aw).await_suspend(h))
77       Вызывает ctx.spawned_thread_->resume()
79   Иначе
80     Вызывает std::forward<Aw>(aw).await_suspend(h).resume()
```

<a id="sym-1627019"></a>

## boost::cobalt::experimental::await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 91 · function

```
auto boost::cobalt::experimental::await(Aw && aw,boost::asio::basic_yield_context<Executor> ctx)
```

AST с фрагментами · строки 91–94

```
93 Возвращает await(std::forward<Aw>(aw).operator co_await(), std::move(ctx))
```

<a id="sym-1627020"></a>

## boost::cobalt::experimental::await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/yield_context.hpp, строка 98 · function

```
auto boost::cobalt::experimental::await(Aw && aw,boost::asio::basic_yield_context<Executor> ctx)
```

AST с фрагментами · строки 98–101

```
100 Возвращает await(operator co_await(std::forward<Aw>(aw)), std::move(ctx))
```

<a id="sym-1627021"></a>

## boost::cobalt::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/gather.hpp, строка 19 · function

```
auto boost::cobalt::gather(Promise &&...p)
```

AST · строки 19–23

```
21 Возвращает detail::gather_variadic_impl<Promise ...>( static_cast<Promise&&>(p)...)
```

<a id="sym-1627022"></a>

## boost::cobalt::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/gather.hpp, строка 28 · function

```
requires awaitable<std::decay_t<decltype(* std::declval<PromiseRange> ().begin ()) >> auto boost::cobalt::gather(PromiseRange && p)
```

AST · строки 28–31

```
30 Возвращает detail::gather_ranged_impl<PromiseRange>{static_cast<PromiseRange&&>(p)}
```

<a id="sym-1627023"></a>

## boost::cobalt::generator::generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 26 · prototype

```
boost::cobalt::generator::generator(generator && lhs)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627024"></a>

## boost::cobalt::generator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 27 · prototype

```
generator & boost::cobalt::generator::operator =(generator &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627025"></a>

## boost::cobalt::generator::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 30 · prototype

```
boost::cobalt::generator::operator bool() const
```

[Разбор связанной реализации](symbols-1628.md#sym-1627034)

Комментарий исходника

```
True until it co_returns & is co_awaited after <1>
```

<a id="sym-1627026"></a>

## boost::cobalt::generator::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 33 · prototype

```
void boost::cobalt::generator::cancel(asio::cancellation_type ct=asio::cancellation_type::all)
```

[Разбор связанной реализации](symbols-1628.md#sym-1627035)

Комментарий исходника

```
Cancel the generator. <3>
```

<a id="sym-1627027"></a>

## boost::cobalt::generator::ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 36 · prototype

```
bool boost::cobalt::generator::ready() const
```

[Разбор связанной реализации](symbols-1628.md#sym-1627036)

Комментарий исходника

```
Check if a value is available
```

<a id="sym-1627028"></a>

## boost::cobalt::generator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 39 · prototype

```
Yield boost::cobalt::generator::get()
```

[Разбор связанной реализации](symbols-1628.md#sym-1627037)

Комментарий исходника

```
Get the returned value. If !ready() this function has undefined behaviour.
```

<a id="sym-1627029"></a>

## boost::cobalt::generator::~generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 42 · prototype

```
boost::cobalt::generator::~generator()
```

[Разбор связанной реализации](symbols-1628.md#sym-1627038)

Комментарий исходника

```
Cancel & detach the generator.
```

<a id="sym-1627030"></a>

## boost::cobalt::generator::generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 47 · prototype

```
boost::cobalt::generator::generator(const generator &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1627031"></a>

## boost::cobalt::generator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 48 · prototype

```
generator & boost::cobalt::generator::operator =(const generator &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1627032"></a>

## boost::cobalt::generator::generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 50 · function

```
boost::cobalt::generator::generator(noop<Yield> n)
```

AST · строки 50–50

```
50 Инициализирует — : receiver_(std::move(n))
50 Пустое тело функции.
```

<a id="sym-1627033"></a>

## boost::cobalt::generator::generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 58 · function

```
boost::cobalt::generator::generator(detail::generator_promise<Yield,Push> * generator)
```

AST · строки 58–60

```
58 Инициализирует — : receiver_(generator->receiver, generator->signal)
59 Пустое тело функции.
```

<a id="sym-1627034"></a>

## boost::cobalt::generator::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 85 · function

```
boost::cobalt::generator::operator bool() const
```

Границы Ctags · строки 85–88

```
87 Возвращает !receiver_.done || receiver_.result || receiver_.exception
```

<a id="sym-1627035"></a>

## boost::cobalt::generator::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 91 · function

```
void boost::cobalt::generator::cancel(asio::cancellation_type ct)
```

AST · строки 91–95

```
93 Если (!receiver_.done && *receiver_.reference == &receiver_)
94   Вызывает receiver_.cancel_signal->emit(ct)
```

<a id="sym-1627036"></a>

## boost::cobalt::generator::ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 98 · function

```
bool boost::cobalt::generator::ready() const
```

AST · строки 98–98

```
98 Возвращает receiver_.result || receiver_.exception
```

<a id="sym-1627037"></a>

## boost::cobalt::generator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 101 · function

```
Yield boost::cobalt::generator::get()
```

AST · строки 101–106

```
103 Вызывает BOOST_ASSERT(ready())
104 Вызывает receiver_.rethrow_if()
105 Возвращает receiver_.get_result()
```

<a id="sym-1627038"></a>

## boost::cobalt::generator::~generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 109 · function

```
boost::cobalt::generator::~generator()
```

Передаёт управление cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает cancel()
```

<a id="sym-1627039"></a>

## boost::cobalt::generator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/generator.hpp, строка 113 · function

```
generator<Yield,Push> & boost::cobalt::generator::operator =(generator && lhs)
```

Границы Ctags · строки 113–118

```
115 Вызывает cancel()
116 Записывает в receiver_ значение std::move(lhs.receiver_)
117 Возвращает *this
```

<a id="sym-1627040"></a>

## boost::cobalt::channel::channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 21 · function

```
boost::cobalt::channel::channel(std::size_t limit,executor executor,pmr::memory_resource * resource)
```

AST · строки 21–25

```
25 Инициализирует — : buffer_(limit, pmr::polymorphic_allocator<T>(resource)), executor_(executor)
25 Пустое тело функции.
```

<a id="sym-1627041"></a>

## boost::cobalt::channel::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 35 · function

```
const executor_type & boost::cobalt::channel::get_executor()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COBALT_IMPL_CHANNEL_HPP
```

AST · строки 35–35

```
35 Возвращает executor_
```

<a id="sym-1627042"></a>

## boost::cobalt::channel::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 38 · function

```
bool boost::cobalt::channel::is_open() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COBALT_IMPL_CHANNEL_HPP
```

Возвращает результат применения оператора ! к is_closed_.

AST · строки 38–38

```
38 Возвращает !is_closed_
```

<a id="sym-1627043"></a>

## boost::cobalt::channel::~channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 42 · function

```
boost::cobalt::channel::~channel()
```

AST · строки 42–50

```
44 Цикл с условием — while (!read_queue_.empty())
45   Вызывает read_queue_.front().awaited_from.reset()
47 Цикл с условием — while (!write_queue_.empty())
48   Вызывает write_queue_.front().awaited_from.reset()
```

<a id="sym-1627044"></a>

## boost::cobalt::channel::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 53 · function

```
void boost::cobalt::channel::close()
```

AST · строки 53–75

```
55 Записывает в is_closed_ значение true
56 Цикл с условием — while (!read_queue_.empty())
58   Объявляет — auto & op = read_queue_.front();
59   Вызывает op.unlink()
60   Записывает в op.cancelled значение true
61   Вызывает op.cancel_slot.clear()
63   Если (op.awaited_from)
64     Вызывает asio::post(executor_, std::move(op.awaited_from))
66 Цикл с условием — while (!write_queue_.empty())
68   Объявляет — auto & op = write_queue_.front();
69   Вызывает op.unlink()
70   Записывает в op.cancelled значение true
71   Вызывает op.cancel_slot.clear()
72   Если (op.awaited_from)
73     Вызывает asio::post(executor_, std::move(op.awaited_from))
```

<a id="sym-1627045"></a>

## boost::cobalt::channel::read_op::cancel_impl::cancel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 82 · function

```
boost::cobalt::channel::read_op::cancel_impl::cancel_impl(read_op * op)
```

AST · строки 82–82

```
82 Инициализирует — : op(op)
82 Пустое тело функции.
```

<a id="sym-1627046"></a>

## boost::cobalt::channel::read_op::cancel_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 83 · function

```
void boost::cobalt::channel::read_op::cancel_impl::operator ()(asio::cancellation_type)
```

AST · строки 83–92

```
85 Записывает в op->cancelled значение true
86 Вызывает op->unlink()
87 Если (op->awaited_from)
88   Вызывает asio::post( op->chn->executor_, std::move(op->awaited_from))
91 Вызывает op->cancel_slot.clear()
```

<a id="sym-1627047"></a>

## boost::cobalt::channel::read_op::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 97 · function

```
std::coroutine_handle<void> boost::cobalt::channel::read_op::await_suspend(std::coroutine_handle<Promise> h)
```

Границы Ctags · строки 97–138

```
99 Если (requires (Promise p) {p.get_cancellation_slot();})
100   Если ((cancel_slot = h.promise().get_cancellation_slot()).is_connected())
101     Вызывает cancel_slot.emplace<cancel_impl>(this)
103 Если (awaited_from)
104   Вызывает boost::throw_exception(std::runtime_error("already-awaited"), loc)
105 Вызывает awaited_from.reset(h.address())
107 Если (requires (Promise p) {p.begin_transaction();})
108   Записывает в begin_transaction значение +[](void * p){std::coroutine_handle<Promise>::from_address(p).promise().begin_transaction();}
110 Если (chn->write_queue_.empty())
112   Вызывает chn->read_queue_.push_back(*this)
113   Возвращает std::noop_coroutine()
115 Иначе
117   Вызывает cancel_slot.clear()
118   Объявляет — auto & op = chn->write_queue_.front();
120   Записывает в op.direct значение true
121   Если (std::is_copy_constructible_v<T>)
123     Если (op.ref.index() == 0)
124       Записывает в direct значение std::move(*variant2::get<0>(op.ref))
125     Иначе
126       Записывает в direct значение *variant2::get<1>(op.ref)
128   Иначе
129     Записывает в direct значение std::move(*op.ref)
131   Вызывает op.transactional_unlink()
132   Вызывает BOOST_ASSERT(op.awaited_from)
133   Вызывает BOOST_ASSERT(awaited_from)
135   Вызывает asio::post(chn->executor_, std::move(awaited_from))
136   Возвращает op.awaited_from.release()
```

<a id="sym-1627048"></a>

## boost::cobalt::channel::read_op::await_suspend::__anon880d0e7e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 108 · function

```
boost::cobalt::channel::read_op::await_suspend::__anon880d0e7e0102(void * p)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — []
108 Вызывает std::coroutine_handle<Promise>::from_address(p).promise().begin_transaction()
```

<a id="sym-1627049"></a>

## boost::cobalt::channel::read_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 142 · function

```
T boost::cobalt::channel::read_op::await_resume()
```

Границы Ctags · строки 142–145

```
144 Возвращает await_resume(as_result_tag{}).value(loc)
```

<a id="sym-1627050"></a>

## boost::cobalt::channel::read_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 148 · function

```
std::tuple<system::error_code,T> boost::cobalt::channel::read_op::await_resume(const struct as_tuple_tag &)
```

Границы Ctags · строки 148–157

```
150 Объявляет — auto res = await_resume(as_result_tag{});
152 Если (res.has_error())
153   Возвращает {res.error(), T{}}
154 Иначе
155   Возвращает {system::error_code{}, std::move(*res)}
```

<a id="sym-1627051"></a>

## boost::cobalt::channel::read_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 160 · function

```
system::result<T> boost::cobalt::channel::read_op::await_resume(const struct as_result_tag &)
```

Границы Ctags · строки 160–184

```
162 Если (cancel_slot.is_connected())
163   Вызывает cancel_slot.clear()
165 Если (cancelled)
166   Возвращает {system::in_place_error, asio::error::operation_aborted}
168 Объявляет — T value = direct ? std::move(*direct) : std::move(chn->buffer_.front());
169 Если (!direct)
170   Вызывает chn->buffer_.pop_front()
172 Если (!chn->write_queue_.empty())
174   Объявляет — auto &op = chn->write_queue_.front();
175   Вызывает BOOST_ASSERT(chn->read_queue_.empty())
176   Если (op.await_ready())
178     Вызывает op.transactional_unlink()
179     Вызывает BOOST_ASSERT(op.awaited_from)
180     Вызывает asio::post(chn->executor_, std::move(op.awaited_from))
183 Возвращает {system::in_place_value, std::move(value)}
```

<a id="sym-1627052"></a>

## boost::cobalt::channel::write_op::cancel_impl::cancel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 190 · function

```
boost::cobalt::channel::write_op::cancel_impl::cancel_impl(write_op * op)
```

AST · строки 190–190

```
190 Инициализирует — : op(op)
190 Пустое тело функции.
```

<a id="sym-1627053"></a>

## boost::cobalt::channel::write_op::cancel_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 191 · function

```
void boost::cobalt::channel::write_op::cancel_impl::operator ()(asio::cancellation_type)
```

AST · строки 191–199

```
193 Записывает в op->cancelled значение true
194 Вызывает op->unlink()
195 Если (op->awaited_from)
196   Вызывает asio::post( op->chn->executor_, std::move(op->awaited_from))
198 Вызывает op->cancel_slot.clear()
```

<a id="sym-1627054"></a>

## boost::cobalt::channel::write_op::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 204 · function

```
std::coroutine_handle<void> boost::cobalt::channel::write_op::await_suspend(std::coroutine_handle<Promise> h)
```

Границы Ctags · строки 204–242

```
206 Если (requires (Promise p) {p.get_cancellation_slot();})
207   Если ((cancel_slot = h.promise().get_cancellation_slot()).is_connected())
208     Вызывает cancel_slot.emplace<cancel_impl>(this)
210 Вызывает awaited_from.reset(h.address())
211 Если (requires (Promise p) {p.begin_transaction();})
212   Записывает в begin_transaction значение +[](void * p){std::coroutine_handle<Promise>::from_address(p).promise().begin_transaction();}
214 Если (chn->read_queue_.empty())
216   Вызывает chn->write_queue_.push_back(*this)
217   Возвращает std::noop_coroutine()
219 Иначе
221   Вызывает cancel_slot.clear()
222   Объявляет — auto & op = chn->read_queue_.front();
223   Если (std::is_copy_constructible_v<T>)
225     Если (ref.index() == 0)
226       Вызывает op.direct.emplace(std::move(*variant2::get<0>(ref)))
227     Иначе
228       Вызывает op.direct.emplace(*variant2::get<1>(ref))
230   Иначе
231     Вызывает op.direct.emplace(std::move(*ref))
233   Записывает в direct значение true
234   Вызывает op.transactional_unlink()
236   Вызывает BOOST_ASSERT(op.awaited_from)
237   Вызывает BOOST_ASSERT(awaited_from)
238   Вызывает asio::post(chn->executor_, std::move(awaited_from))
240   Возвращает op.awaited_from.release()
```

<a id="sym-1627055"></a>

## boost::cobalt::channel::write_op::await_suspend::__anon880d0e7e0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 212 · function

```
boost::cobalt::channel::write_op::await_suspend::__anon880d0e7e0202(void * p)
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — []
212 Вызывает std::coroutine_handle<Promise>::from_address(p).promise().begin_transaction()
```

<a id="sym-1627056"></a>

## boost::cobalt::channel::write_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 245 · function

```
std::tuple<system::error_code> boost::cobalt::channel::write_op::await_resume(const struct as_tuple_tag &)
```

Границы Ctags · строки 245–248

```
247 Возвращает await_resume(as_result_tag{}).error()
```

<a id="sym-1627057"></a>

## boost::cobalt::channel::write_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 251 · function

```
void boost::cobalt::channel::write_op::await_resume()
```

Границы Ctags · строки 251–254

```
253 Вызывает await_resume(as_result_tag{}).value(loc)
```

<a id="sym-1627058"></a>

## boost::cobalt::channel::write_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 257 · function

```
system::result<void> boost::cobalt::channel::write_op::await_resume(const struct as_result_tag &)
```

Границы Ctags · строки 257–290

```
259 Если (cancel_slot.is_connected())
260   Вызывает cancel_slot.clear()
261 Если (cancelled)
262   Вызывает boost::throw_exception(system::system_error(asio::error::operation_aborted), loc)
264 Если (!direct)
266   Вызывает BOOST_ASSERT(!chn->buffer_.full())
267   Если (std::is_copy_constructible_v<T>)
269     Если (ref.index() == 0)
270       Вызывает chn->buffer_.push_back(std::move(*variant2::get<0>(ref)))
271     Иначе
272       Вызывает chn->buffer_.push_back(*variant2::get<1>(ref))
274   Иначе
275     Вызывает chn->buffer_.push_back(std::move(*ref))
278 Если (!chn->read_queue_.empty())
280   Объявляет — auto & op = chn->read_queue_.front();
281   Вызывает BOOST_ASSERT(chn->write_queue_.empty())
282   Если (op.await_ready())
284     Вызывает op.transactional_unlink()
285     Вызывает BOOST_ASSERT(op.awaited_from)
286     Вызывает asio::post(chn->executor_, std::move(op.awaited_from))
289 Возвращает system::in_place_value
```

<a id="sym-1627059"></a>

## boost::cobalt::channel::read_op::cancel_impl::cancel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 295 · function

```
boost::cobalt::channel::read_op::cancel_impl::cancel_impl(read_op * op)
```

AST · строки 295–295

```
295 Инициализирует — : op(op)
295 Пустое тело функции.
```

<a id="sym-1627060"></a>

## boost::cobalt::channel::read_op::cancel_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 296 · function

```
void boost::cobalt::channel::read_op::cancel_impl::operator ()(asio::cancellation_type)
```

AST · строки 296–302

```
298 Записывает в op->cancelled значение true
299 Вызывает op->unlink()
300 Вызывает asio::post(op->chn->executor_, std::move(op->awaited_from))
301 Вызывает op->cancel_slot.clear()
```

<a id="sym-1627061"></a>

## boost::cobalt::channel::write_op::cancel_impl::cancel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 308 · function

```
boost::cobalt::channel::write_op::cancel_impl::cancel_impl(write_op * op)
```

AST · строки 308–308

```
308 Инициализирует — : op(op)
308 Пустое тело функции.
```

<a id="sym-1627062"></a>

## boost::cobalt::channel::write_op::cancel_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 309 · function

```
void boost::cobalt::channel::write_op::cancel_impl::operator ()(asio::cancellation_type)
```

AST · строки 309–315

```
311 Записывает в op->cancelled значение true
312 Вызывает op->unlink()
313 Вызывает asio::post(op->chn->executor_, std::move(op->awaited_from))
314 Вызывает op->cancel_slot.clear()
```

<a id="sym-1627063"></a>

## boost::cobalt::channel::read_op::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 319 · function

```
std::coroutine_handle<void> boost::cobalt::channel::read_op::await_suspend(std::coroutine_handle<Promise> h)
```

Границы Ctags · строки 319–349

```
321 Если (requires (Promise p) {p.get_cancellation_slot();})
322   Если ((cancel_slot = h.promise().get_cancellation_slot()).is_connected())
323     Вызывает cancel_slot.emplace<cancel_impl>(this)
325 Вызывает awaited_from.reset(h.address())
327 Если (requires (Promise p) {p.begin_transaction();})
328   Записывает в begin_transaction значение +[](void * p){std::coroutine_handle<Promise>::from_address(p).promise().begin_transaction();}
331 Если (chn->write_queue_.empty())
333   Вызывает chn->read_queue_.push_back(*this)
334   Возвращает std::noop_coroutine()
336 Иначе
338   Вызывает cancel_slot.clear()
339   Объявляет — auto & op = chn->write_queue_.front();
340   Записывает в op.direct значение true
341   Записывает в direct значение true
342   Вызывает op.transactional_unlink()
344   Вызывает BOOST_ASSERT(op.awaited_from)
345   Вызывает BOOST_ASSERT(awaited_from)
346   Вызывает asio::post(chn->executor_, std::move(awaited_from))
347   Возвращает op.awaited_from.release()
```

<a id="sym-1627064"></a>

## boost::cobalt::channel::read_op::await_suspend::__anon880d0e7e0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 328 · function

```
boost::cobalt::channel::read_op::await_suspend::__anon880d0e7e0302(void * p)
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — []
328 Вызывает std::coroutine_handle<Promise>::from_address(p).promise().begin_transaction()
```

<a id="sym-1627065"></a>

## boost::cobalt::channel::write_op::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 353 · function

```
std::coroutine_handle<void> boost::cobalt::channel::write_op::await_suspend(std::coroutine_handle<Promise> h)
```

Границы Ctags · строки 353–383

```
355 Если (requires (Promise p) {p.get_cancellation_slot();})
356   Если ((cancel_slot = h.promise().get_cancellation_slot()).is_connected())
357     Вызывает cancel_slot.emplace<cancel_impl>(this)
359 Вызывает awaited_from.reset(h.address())
361 Если (requires (Promise p) {p.begin_transaction();})
362   Записывает в begin_transaction значение +[](void * p){std::coroutine_handle<Promise>::from_address(p).promise().begin_transaction();}
364 Если (chn->read_queue_.empty())
366   Вызывает chn->write_queue_.push_back(*this)
367   Возвращает std::noop_coroutine()
369 Иначе
371   Вызывает cancel_slot.clear()
372   Объявляет — auto & op = chn->read_queue_.front();
373   Записывает в op.direct значение true
374   Записывает в direct значение true
375   Вызывает op.transactional_unlink()
377   Вызывает BOOST_ASSERT(op.awaited_from)
378   Вызывает BOOST_ASSERT(awaited_from)
380   Вызывает asio::post(chn->executor_, std::move(awaited_from))
381   Возвращает op.awaited_from.release()
```

<a id="sym-1627066"></a>

## boost::cobalt::channel::write_op::await_suspend::__anon880d0e7e0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/impl/channel.hpp, строка 362 · function

```
boost::cobalt::channel::write_op::await_suspend::__anon880d0e7e0402(void * p)
```

Лямбда AST · строки 362–362

```
362 Захват лямбды — []
362 Вызывает std::coroutine_handle<Promise>::from_address(p).promise().begin_transaction()
```

<a id="sym-1627067"></a>

## boost::cobalt::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/join.hpp, строка 19 · function

```
auto boost::cobalt::join(Promise &&...p)
```

AST · строки 19–23

```
21 Возвращает detail::join_variadic_impl<Promise ...>( static_cast<Promise&&>(p)...)
```

<a id="sym-1627068"></a>

## boost::cobalt::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/join.hpp, строка 28 · function

```
requires awaitable<std::decay_t<decltype(* std::declval<PromiseRange> ().begin ()) >> auto boost::cobalt::join(PromiseRange && p)
```

AST · строки 28–31

```
30 Возвращает detail::join_ranged_impl<PromiseRange>{static_cast<PromiseRange&&>(p)}
```

<a id="sym-1627069"></a>

## co_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/main.hpp, строка 26 · prototype

```
boost::cobalt::main co_main(int argc,char * argv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-1627070"></a>

## boost::cobalt::main::main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/main.hpp, строка 34 · function

```
boost::cobalt::main::main(detail::main_promise * promise)
```

AST · строки 34–34

```
34 Инициализирует — : promise(promise)
34 Пустое тело функции.
```

<a id="sym-1627071"></a>

## boost::cobalt::noop::noop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/noop.hpp, строка 24 · function

```
boost::cobalt::noop::noop(Args &&...args)
```

AST · строки 24–27

```
25 Инициализирует — : value(std::forward<Args>(args)...)
26 Пустое тело функции.
```

<a id="sym-1627072"></a>

## boost::cobalt::noop::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/noop.hpp, строка 31 · function

```
bool boost::cobalt::noop::await_ready()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1627073"></a>

## boost::cobalt::noop::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/noop.hpp, строка 33 · function

```
void boost::cobalt::noop::await_suspend(std::coroutine_handle<P>)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1627074"></a>

## boost::cobalt::noop::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/noop.hpp, строка 34 · function

```
T boost::cobalt::noop::await_resume()
```

Возвращает результат std::move с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает std::move(value)
```

<a id="sym-1627075"></a>

## boost::cobalt::noop::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/noop.hpp, строка 42 · function

```
bool boost::cobalt::noop::await_ready()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1627076"></a>

## boost::cobalt::noop::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/noop.hpp, строка 44 · function

```
void boost::cobalt::noop::await_suspend(std::coroutine_handle<P>)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1627077"></a>

## boost::cobalt::noop::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/noop.hpp, строка 45 · function

```
void boost::cobalt::noop::await_resume()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1627078"></a>

## boost::cobalt::noop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/noop.hpp, строка 49 · prototype

```
boost::cobalt::noop(T &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627079"></a>

## boost::cobalt::noop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/noop.hpp, строка 50 · prototype

```
boost::cobalt::noop(const T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627080"></a>

## boost::cobalt::noop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/noop.hpp, строка 51 · prototype

```
boost::cobalt::noop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1627081"></a>

## boost::cobalt::op::ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 26 · function

```
void boost::cobalt::op::ready(cobalt::handler<Args...>)
```

Границы Ctags · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1627082"></a>

## boost::cobalt::op::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 27 · prototype

```
void boost::cobalt::op::initiate(cobalt::completion_handler<Args...> complete)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1627083"></a>

## boost::cobalt::op::~op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 28 · prototype

```
boost::cobalt::op::~op()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627084"></a>

## boost::cobalt::op::awaitable_base::awaitable_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 41 · function

```
boost::cobalt::op::awaitable_base::awaitable_base(op<Args...> * op_,resource_type * resource)
```

AST · строки 41–41

```
41 Инициализирует — : op_(*op_), resource(resource)
41 Пустое тело функции.
```

<a id="sym-1627085"></a>

## boost::cobalt::op::awaitable_base::awaitable_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 42 · prototype

```
boost::cobalt::op::awaitable_base::awaitable_base(awaitable_base && lhs)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627086"></a>

## boost::cobalt::op::awaitable_base::~awaitable_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 45 · function

```
BOOST_NOINLINE boost::cobalt::op::awaitable_base::~awaitable_base()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1627087"></a>

## boost::cobalt::op::awaitable_base::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 48 · function

```
bool boost::cobalt::op::awaitable_base::await_ready()
```

AST · строки 48–52

```
50 Вызывает op_.ready(handler<Args...>(result))
51 Возвращает result.has_value()
```

<a id="sym-1627088"></a>

## boost::cobalt::op::awaitable_base::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 60 · function

```
bool boost::cobalt::op::awaitable_base::await_suspend(std::coroutine_handle<Promise> h,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

Границы Ctags с фрагментами · строки 60–85

```
66 Операция — BOOST_TRY { completed_immediately = detail::completed_immediately_t::initiating
70 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
71   Вызывает op_.initiate(completion_handler<Args...>{h, result, resource, &completed_immediately, loc})
72   Ветка препроцессора — #else
73     Вызывает op_.initiate(completion_handler<Args...>{h, result, resource, &completed_immediately})
75 Если (completed_immediately == detail::completed_immediately_t::initiating)
76   Записывает в completed_immediately значение detail::completed_immediately_t::no
77 Возвращает completed_immediately != detail::completed_immediately_t::yes
```

<a id="sym-1627089"></a>

## boost::cobalt::op::awaitable_base::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 87 · function

```
auto boost::cobalt::op::awaitable_base::await_resume(const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 87–92

```
89 Если (init_ep)
90   Вызывает std::rethrow_exception(init_ep)
91 Возвращает await_resume(as_result_tag{}).value(loc)
```

<a id="sym-1627090"></a>

## boost::cobalt::op::awaitable_base::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 97 · function

```
BOOST_NOINLINE auto boost::cobalt::op::awaitable_base::await_resume(const struct as_tuple_tag &)
```

AST · строки 97–102

```
99 Если (init_ep)
100   Вызывает std::rethrow_exception(init_ep)
101 Возвращает *std::move(result)
```

<a id="sym-1627091"></a>

## boost::cobalt::op::awaitable_base::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 107 · function

```
BOOST_NOINLINE auto boost::cobalt::op::awaitable_base::await_resume(const struct as_result_tag &)
```

AST · строки 107–112

```
109 Если (init_ep)
110   Вызывает std::rethrow_exception(init_ep)
111 Возвращает interpret_as_result(*std::move(result))
```

<a id="sym-1627092"></a>

## boost::cobalt::op::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 120 · function

```
boost::cobalt::op::awaitable::awaitable(op<Args...> * op_)
```

AST · строки 120–120

```
120 Инициализирует — : awaitable_base(op_, &resource)
120 Пустое тело функции.
```

<a id="sym-1627093"></a>

## boost::cobalt::op::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 121 · function

```
boost::cobalt::op::awaitable::awaitable(awaitable && rhs)
```

AST · строки 121–124

```
121 Инициализирует — : awaitable_base(std::move(rhs))
123 Записывает в this->awaitable_base::resource значение &resource
```

<a id="sym-1627094"></a>

## boost::cobalt::op::awaitable::replace_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 126 · function

```
awaitable_base boost::cobalt::op::awaitable::replace_resource(typename awaitable_base::resource_type * resource)
```

AST · строки 126–131

```
128 Объявляет — awaitable_base nw = std::move(*this);
129 Записывает в nw.resource значение resource
130 Возвращает nw
```

<a id="sym-1627095"></a>

## boost::cobalt::op::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 134 · function

```
awaitable boost::cobalt::op::operator co_await()
```

AST · строки 134–137

```
136 Возвращает awaitable{this}
```

<a id="sym-1627096"></a>

## boost::cobalt::use_op_t::use_op_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 143 · function

```
boost::cobalt::use_op_t::use_op_t()
```

AST · строки 143–145

```
144 Пустое тело функции.
```

<a id="sym-1627097"></a>

## boost::cobalt::use_op_t::executor_with_default::executor_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 155 · function

```
boost::cobalt::use_op_t::executor_with_default::executor_with_default(const InnerExecutor & ex)
```

AST · строки 155–158

```
156 Инициализирует — : InnerExecutor(ex)
157 Пустое тело функции.
```

<a id="sym-1627098"></a>

## boost::cobalt::use_op_t::executor_with_default::executor_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 162 · function

```
boost::cobalt::use_op_t::executor_with_default::executor_with_default(const InnerExecutor1 & ex,typename std::enable_if<std::conditional<!std::is_same<InnerExecutor1,executor_with_default>::value,std::is_convertible<InnerExecutor1,InnerExecutor>,std::false_type>::type::value>::type=0)
```

AST · строки 162–171

```
169 Инициализирует — : InnerExecutor(ex)
170 Пустое тело функции.
```

<a id="sym-1627099"></a>

## boost::cobalt::use_op_t::as_default_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 186 · function

```
std::decay_t<T>::rebind_executor::other boost::cobalt::use_op_t::as_default_on(T && object)
```

AST с фрагментами · строки 186–191

```
188 Возвращает typename std::decay_t<T>::template rebind_executor< executor_with_default<typename std::decay_t<T>::executor_type> >::other(std::forward<T>(object))
```

<a id="sym-1627100"></a>

## boost::cobalt::enable_await_deferred::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 200 · function

```
auto boost::cobalt::enable_await_deferred::await_transform(asio::deferred_async_operation<void (Args...),Initiation,InitArgs...> op_)
```

AST · строки 200–215

```
202 Операция — struct deferred_op : op<Args...> { asio::deferred_async_operation<void(Args...), Initiation, InitArgs...> op_; deferred_op(asio::deferred_async_operation<void(Args...), Initiation, InitArgs...> op_) : op_(std::move(op_)) {} void initiate(cobalt::completion_handler<Args...> complete) override { std::move(op_)(std::move(complete)); } }
214 Возвращает deferred_op{std::move(op_)}
```

<a id="sym-1627101"></a>

## boost::cobalt::enable_await_deferred::await_transform::deferred_op::deferred_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 205 · function

```
boost::cobalt::enable_await_deferred::await_transform::deferred_op::deferred_op(asio::deferred_async_operation<void (Args...),Initiation,InitArgs...> op_)
```

AST · строки 205–206

```
206 Инициализирует — : op_(std::move(op_))
206 Пустое тело функции.
```

<a id="sym-1627102"></a>

## boost::cobalt::enable_await_deferred::await_transform::deferred_op::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 208 · function

```
void boost::cobalt::enable_await_deferred::await_transform::deferred_op::initiate(cobalt::completion_handler<Args...> complete)
```

AST · строки 208–211

```
210 Вызывает std::move(op_)(std::move(complete))
```

<a id="sym-1627103"></a>

## boost::asio::async_result::op_impl::op_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 234 · function

```
boost::asio::async_result::op_impl::op_impl(Initiation_ initiation,InitArgs_ &&...args)
```

AST · строки 234–237

```
236 Инициализирует — : initiation(std::forward<Initiation_>(initiation)) , args(std::forward<InitArgs_>(args)...)
237 Пустое тело функции.
```

<a id="sym-1627104"></a>

## boost::asio::async_result::op_impl::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 239 · function

```
void boost::asio::async_result::op_impl::initiate(cobalt::completion_handler<Args...> complete)
```

AST · строки 239–247

```
241 Вызывает std::apply( [&](InitArgs && ... args) { std::move(initiation)(std::move(complete), std::move(args)...); }, std::move(args))
```

<a id="sym-1627105"></a>

## boost::asio::async_result::op_impl::initiate::__anond7f800a30102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 243 · function

```
boost::asio::async_result::op_impl::initiate::__anond7f800a30102(InitArgs && ... args)
```

Лямбда AST · строки 243–246

```
242 Захват лямбды — [&]
244 Вызывает std::move(initiation)(std::move(complete), std::move(args)...)
```

<a id="sym-1627106"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/op.hpp, строка 251 · function

```
op_impl<std::decay_t<Initiation>,std::decay_t<InitArgs>...> boost::asio::async_result::initiate(Initiation && initiation,boost::cobalt::use_op_t,InitArgs &&...args)
```

AST · строки 251–259

```
256 Возвращает op_impl<std::decay_t<Initiation>, std::decay_t<InitArgs>...>( std::forward<Initiation>(initiation), std::forward<InitArgs>(args)...)
```

<a id="sym-1627107"></a>

## boost::cobalt::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 20 · prototype

```
boost::cobalt::promise::promise(promise && lhs)
```

[Разбор связанной реализации](symbols-1628.md#sym-1627123)

<a id="sym-1627108"></a>

## boost::cobalt::promise::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 21 · prototype

```
promise & boost::cobalt::promise::operator =(promise && lhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627109"></a>

## boost::cobalt::promise::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 24 · prototype

```
auto boost::cobalt::promise::operator co_await()
```

[Разбор связанной реализации](symbols-1628.md#sym-1627125)

Комментарий исходника

```
enable `co_await`. <1>
```

<a id="sym-1627110"></a>

## boost::cobalt::promise::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 27 · prototype

```
void boost::cobalt::promise::operator +()
```

[Разбор связанной реализации](symbols-1628.md#sym-1627126)

Комментарий исходника

```
Ignore the return value, i.e. detach it. <2>
```

<a id="sym-1627111"></a>

## boost::cobalt::promise::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 30 · prototype

```
void boost::cobalt::promise::cancel(asio::cancellation_type ct=asio::cancellation_type::all)
```

[Разбор связанной реализации](symbols-1628.md#sym-1627127)

Комментарий исходника

```
Cancel the promise.
```

<a id="sym-1627112"></a>

## boost::cobalt::promise::ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 33 · prototype

```
bool boost::cobalt::promise::ready() const
```

[Разбор связанной реализации](symbols-1628.md#sym-1627128)

Комментарий исходника

```
Check if the result is ready
```

<a id="sym-1627113"></a>

## boost::cobalt::promise::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 35 · prototype

```
boost::cobalt::promise::operator bool() const
```

[Разбор связанной реализации](symbols-1628.md#sym-1627129)

Комментарий исходника

```
Check if the promise can be awaited.
```

<a id="sym-1627114"></a>

## boost::cobalt::promise::attached

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 38 · prototype

```
bool boost::cobalt::promise::attached() const
```

[Разбор связанной реализации](symbols-1628.md#sym-1627130)

Комментарий исходника

```
Detach or attach
```

<a id="sym-1627115"></a>

## boost::cobalt::promise::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 39 · prototype

```
void boost::cobalt::promise::detach()
```

[Разбор связанной реализации](symbols-1628.md#sym-1627131)

<a id="sym-1627116"></a>

## boost::cobalt::promise::attach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 40 · prototype

```
void boost::cobalt::promise::attach()
```

[Разбор связанной реализации](symbols-1628.md#sym-1627132)

<a id="sym-1627117"></a>

## boost::cobalt::promise::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 52 · function

```
Return boost::cobalt::promise::get(const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 52–56

```
54 Вызывает BOOST_ASSERT(ready())
55 Возвращает receiver_.get_result().value(loc)
```

<a id="sym-1627118"></a>

## boost::cobalt::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 59 · prototype

```
boost::cobalt::promise::promise(const promise &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1627119"></a>

## boost::cobalt::promise::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 60 · prototype

```
promise & boost::cobalt::promise::operator =(const promise &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1627120"></a>

## boost::cobalt::promise::~promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 62 · function

```
boost::cobalt::promise::~promise()
```

AST · строки 62–66

```
64 Если (attached_)
65   Вызывает cancel()
```

<a id="sym-1627121"></a>

## boost::cobalt::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 68 · function

```
boost::cobalt::promise::promise(noop<Return> n)
```

AST · строки 68–68

```
68 Инициализирует — : receiver_(std::move(n)), attached_(false)
68 Пустое тело функции.
```

<a id="sym-1627122"></a>

## boost::cobalt::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 73 · function

```
boost::cobalt::promise::promise(detail::cobalt_promise<Return> * promise)
```

AST · строки 73–75

```
73 Инициализирует — : receiver_(promise->receiver, promise->signal), attached_{true}
74 Пустое тело функции.
```

<a id="sym-1627123"></a>

## boost::cobalt::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 87 · function

```
boost::cobalt::promise::promise(promise && lhs)
```

AST · строки 87–90

```
88 Инициализирует — : receiver_(std::move(lhs.receiver_)), attached_(std::exchange(lhs.attached_, false))
89 Пустое тело функции.
```

<a id="sym-1627124"></a>

## boost::cobalt::promise::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 94 · function

```
promise<T> & boost::cobalt::promise::operator =(promise && lhs)
```

Границы Ctags · строки 94–101

```
96 Если (attached_)
97   Вызывает cancel()
98 Записывает в receiver_ значение std::move(lhs.receiver_)
99 Записывает в attached_ значение std::exchange(lhs.attached_, false)
100 Возвращает *this
```

<a id="sym-1627125"></a>

## boost::cobalt::promise::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 105 · function

```
auto boost::cobalt::promise::operator co_await()
```

Возвращает результат receiver_.get_awaitable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает receiver_.get_awaitable()
```

<a id="sym-1627126"></a>

## boost::cobalt::promise::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 110 · function

```
void boost::cobalt::promise::operator +()
```

Передаёт управление detach без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает detach()
```

<a id="sym-1627127"></a>

## boost::cobalt::promise::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 114 · function

```
void boost::cobalt::promise::cancel(asio::cancellation_type ct)
```

AST · строки 114–118

```
116 Если (!receiver_.done && *receiver_.reference == &receiver_)
117   Вызывает receiver_.cancel_signal->emit(ct)
```

<a id="sym-1627128"></a>

## boost::cobalt::promise::ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 122 · function

```
bool boost::cobalt::promise::ready() const
```

AST · строки 122–122

```
122 Возвращает receiver_.done
```

<a id="sym-1627129"></a>

## boost::cobalt::promise::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 126 · function

```
boost::cobalt::promise::operator bool() const
```

Границы Ctags · строки 126–129

```
128 Возвращает !receiver_.done || !receiver_.result_taken
```

<a id="sym-1627130"></a>

## boost::cobalt::promise::attached

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 133 · function

```
bool boost::cobalt::promise::attached() const
```

AST · строки 133–133

```
133 Возвращает attached_
```

<a id="sym-1627131"></a>

## boost::cobalt::promise::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 137 · function

```
void boost::cobalt::promise::detach()
```

Выполняет присваивание attached_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–137

```
137 Записывает в attached_ значение false
```

<a id="sym-1627132"></a>

## boost::cobalt::promise::attach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/promise.hpp, строка 140 · function

```
void boost::cobalt::promise::attach()
```

Выполняет присваивание attached_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–140

```
140 Записывает в attached_ значение true
```

<a id="sym-1627133"></a>

## boost::cobalt::detail::prng

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/race.hpp, строка 22 · function

```
std::default_random_engine & boost::cobalt::detail::prng()
```

Границы Ctags · строки 22–26

```
24 Объявляет — thread_local static std::default_random_engine g(std::random_device{}());
25 Возвращает g
```

<a id="sym-1627134"></a>

## boost::cobalt::race

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/race.hpp, строка 48 · function

```
detail::race_variadic_impl<Ct,URBG,Promise...> boost::cobalt::race(URBG && g,Promise &&...p)
```

AST · строки 48–51

```
50 Возвращает detail::race_variadic_impl<Ct, URBG, Promise ...>(std::forward<URBG>(g), static_cast<Promise&&>(p)...)
```

<a id="sym-1627135"></a>

## boost::cobalt::race

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/race.hpp, строка 59 · function

```
detail::race_ranged_impl<Ct,URBG,PromiseRange> boost::cobalt::race(URBG && g,PromiseRange && p)
```

AST · строки 59–65

```
61 Если (std::empty(p))
62   Вызывает throw_exception(std::invalid_argument("empty range raceed"))
64 Возвращает detail::race_ranged_impl<Ct, URBG, PromiseRange>{std::forward<URBG>(g), static_cast<PromiseRange&&>(p)}
```

<a id="sym-1627136"></a>

## boost::cobalt::race

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/race.hpp, строка 69 · function

```
detail::race_variadic_impl<Ct,std::default_random_engine &,Promise...> boost::cobalt::race(Promise &&...p)
```

AST · строки 69–72

```
71 Возвращает race<Ct>(detail::prng(), static_cast<Promise&&>(p)...)
```

<a id="sym-1627137"></a>

## boost::cobalt::race

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/race.hpp, строка 78 · function

```
detail::race_ranged_impl<Ct,std::default_random_engine &,PromiseRange> boost::cobalt::race(PromiseRange && p)
```

AST · строки 78–84

```
80 Если (std::empty(p))
81   Вызывает throw_exception(std::invalid_argument("empty range raceed"))
83 Возвращает race<Ct>(detail::prng(), static_cast<PromiseRange&&>(p))
```

<a id="sym-1627138"></a>

## boost::cobalt::left_race

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/race.hpp, строка 88 · function

```
detail::race_variadic_impl<Ct,detail::left_race_tag,Promise...> boost::cobalt::left_race(Promise &&...p)
```

AST · строки 88–92

```
90 Возвращает detail::race_variadic_impl<Ct, detail::left_race_tag, Promise ...>( detail::left_race_tag{}, static_cast<Promise&&>(p)...)
```

<a id="sym-1627139"></a>

## boost::cobalt::left_race

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/race.hpp, строка 98 · function

```
detail::race_ranged_impl<Ct,detail::left_race_tag,PromiseRange> boost::cobalt::left_race(PromiseRange && p)
```

AST · строки 98–105

```
100 Если (std::empty(p))
101   Вызывает throw_exception(std::invalid_argument("empty range left_raceed"))
103 Возвращает detail::race_ranged_impl<Ct, detail::left_race_tag, PromiseRange>{ detail::left_race_tag{}, static_cast<PromiseRange&&>(p)}
```

<a id="sym-1627140"></a>

## boost::cobalt::detail::system::throw_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 24 · prototype

```
boost::cobalt::detail::system::throw_exception_from_error(t,loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627141"></a>

## boost::cobalt::detail::throw_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 29 · prototype

```
boost::cobalt::detail::throw_exception_from_error(t,loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627142"></a>

## boost::cobalt::interpret_as_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 35 · function

```
auto boost::cobalt::interpret_as_result(std::tuple<> &&)
```

AST · строки 35–38

```
37 Возвращает system::result<void>()
```

<a id="sym-1627143"></a>

## boost::cobalt::interpret_as_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 41 · function

```
auto boost::cobalt::interpret_as_result(std::tuple<Arg> && args)
```

AST · строки 41–53

```
43 Если (detail::result_error<Arg>)
45   Если (std::get<0>(args))
46     Возвращает system::result<void, Arg>(system::in_place_error, std::get<0>(args))
47   Иначе
48     Возвращает system::result<void, Arg>(system::in_place_value)
51 Иначе
52   Возвращает system::result<Arg>(std::move(std::get<0>(args)))
```

<a id="sym-1627144"></a>

## boost::cobalt::interpret_as_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 57 · function

```
system::result<std::tuple<First,Args...>> boost::cobalt::interpret_as_result(std::tuple<First,Args...> && args)
```

Возвращает результат std::move с аргументами args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает std::move(args)
```

<a id="sym-1627145"></a>

## boost::cobalt::interpret_as_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 64 · function

```
system::result<std::tuple<Args...>,Error> boost::cobalt::interpret_as_result(std::tuple<Error,Args...> && args)
```

AST · строки 64–72

```
66 Если (std::get<0>(args))
67   Возвращает {system::in_place_error, std::move(std::get<0>(args))}
68 Возвращает { system::in_place_value, std::apply([](auto, auto && ... rest) {return std::make_tuple(std::move(rest)...);}, std::move(args)) }
```

<a id="sym-1627146"></a>

## boost::cobalt::interpret_as_result::__anonb7c6ab230102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 70 · function

```
boost::cobalt::interpret_as_result::__anonb7c6ab230102()
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — []
70 Возвращает std::make_tuple(std::move(rest)...)
```

<a id="sym-1627147"></a>

## boost::cobalt::interpret_as_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 75 · function

```
system::result<Arg,Error> boost::cobalt::interpret_as_result(std::tuple<Error,Arg> && args)
```

AST · строки 75–81

```
77 Если (std::get<0>(args))
78   Возвращает {system::in_place_error, std::get<0>(args)}
80 Возвращает {system::in_place_value, std::get<1>(std::move(args))}
```

<a id="sym-1627148"></a>

## boost::cobalt::as_result_t::as_result_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 89 · function

```
boost::cobalt::as_result_t::as_result_t(Aw && aw)
```

AST · строки 89–89

```
89 Инициализирует — : aw_(std::forward<Aw>(aw))
89 Пустое тело функции.
```

<a id="sym-1627149"></a>

## boost::cobalt::as_result_t::as_result_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 93 · function

```
boost::cobalt::as_result_t::as_result_t(Aw_ && aw)
```

AST · строки 93–93

```
93 Инициализирует — : aw_(std::forward<Aw_>(aw).operator co_await())
93 Пустое тело функции.
```

<a id="sym-1627150"></a>

## boost::cobalt::as_result_t::as_result_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 97 · function

```
boost::cobalt::as_result_t::as_result_t(Aw_ && aw)
```

AST · строки 97–97

```
97 Инициализирует — : aw_(operator co_await(std::forward<Aw_>(aw)))
97 Пустое тело функции.
```

<a id="sym-1627151"></a>

## boost::cobalt::as_result_t::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 99 · function

```
bool boost::cobalt::as_result_t::await_ready()
```

Возвращает результат aw_.await_ready без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает aw_.await_ready()
```

<a id="sym-1627152"></a>

## boost::cobalt::as_result_t::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 101 · function

```
auto boost::cobalt::as_result_t::await_suspend(std::coroutine_handle<T> h)
```

Возвращает результат aw_.await_suspend с аргументами h. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает aw_.await_suspend(h)
```

<a id="sym-1627153"></a>

## boost::cobalt::as_result_t::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 103 · function

```
auto boost::cobalt::as_result_t::await_resume()
```

AST с фрагментами · строки 103–138

```
105 Если (requires {aw_.await_resume(as_result_tag{});})
106   Возвращает aw_.await_resume(as_result_tag{})
107 Иначе
109   Операция — using type = decltype(aw_.await_resume());
110   Если (std::is_void_v<type>)
112     Операция — using res_t = system::result<type, std::exception_ptr>;
113     Операция — BOOST_TRY { aw_.await_resume()
116     Возвращает res_t{system::in_place_value}
118   Вложенное определение — BOOST_CATCH (...)
122   Операция — BOOST_CATCH_END
124 Фрагмент с неоднозначным синтаксисом — else { using res_t = system::result<type, std::exception_ptr>; BOOST_TRY { return res_t{system::in_place_value, aw_.await_resume()}; } BOOST_CATCH (...) { return res_t{system::in_place_error, std::current_exception()}; } BOOST_CATCH_END } }
```

<a id="sym-1627154"></a>

## boost::cobalt::as_result_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 145 · prototype

```
boost::cobalt::as_result_t(Aw &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627155"></a>

## boost::cobalt::as_result_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 149 · prototype

```
boost::cobalt::as_result_t(Aw_ && aw)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627156"></a>

## boost::cobalt::as_result_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 153 · prototype

```
boost::cobalt::as_result_t(Aw_ && aw)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627157"></a>

## boost::cobalt::as_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 156 · function

```
as_result_t<Aw> boost::cobalt::as_result(Aw && aw)
```

AST · строки 156–159

```
158 Возвращает as_result_t<Aw>(std::forward<Aw>(aw))
```

<a id="sym-1627158"></a>

## boost::cobalt::as_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 166 · function

```
auto boost::cobalt::as_result(Aw && aw)
```

AST · строки 166–177

```
168 Операция — struct lazy_tuple { Aw aw; auto operator co_await () { return as_result_t(std::forward<Aw>(aw)); } }
176 Возвращает lazy_tuple{std::forward<Aw>(aw)}
```

<a id="sym-1627159"></a>

## boost::cobalt::as_result::lazy_tuple::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 171 · function

```
auto boost::cobalt::as_result::lazy_tuple::operator co_await()
```

AST · строки 171–174

```
173 Возвращает as_result_t(std::forward<Aw>(aw))
```

<a id="sym-1627160"></a>

## boost::cobalt::as_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 184 · function

```
auto boost::cobalt::as_result(Aw && aw)
```

AST · строки 184–195

```
186 Операция — struct lazy_tuple { Aw aw; auto operator co_await () { return as_result_t(std::forward<Aw>(aw)); } }
194 Возвращает lazy_tuple{std::forward<Aw>(aw)}
```

<a id="sym-1627161"></a>

## boost::cobalt::as_result::lazy_tuple::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 189 · function

```
auto boost::cobalt::as_result::lazy_tuple::operator co_await()
```

AST · строки 189–192

```
191 Возвращает as_result_t(std::forward<Aw>(aw))
```

<a id="sym-1627162"></a>

## boost::cobalt::as_tuple_t::as_tuple_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 202 · function

```
boost::cobalt::as_tuple_t::as_tuple_t(Aw && aw)
```

AST · строки 202–202

```
202 Инициализирует — : aw_(std::forward<Aw>(aw))
202 Пустое тело функции.
```

<a id="sym-1627163"></a>

## boost::cobalt::as_tuple_t::as_tuple_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 206 · function

```
boost::cobalt::as_tuple_t::as_tuple_t(Aw_ && aw)
```

AST · строки 206–206

```
206 Инициализирует — : aw_(std::forward<Aw_>(aw).operator co_await())
206 Пустое тело функции.
```

<a id="sym-1627164"></a>

## boost::cobalt::as_tuple_t::as_tuple_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 210 · function

```
boost::cobalt::as_tuple_t::as_tuple_t(Aw_ && aw)
```

AST · строки 210–210

```
210 Инициализирует — : aw_(operator co_await(std::forward<Aw_>(aw)))
210 Пустое тело функции.
```

<a id="sym-1627165"></a>

## boost::cobalt::as_tuple_t::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 213 · function

```
bool boost::cobalt::as_tuple_t::await_ready()
```

Возвращает результат aw_.await_ready без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает aw_.await_ready()
```

<a id="sym-1627166"></a>

## boost::cobalt::as_tuple_t::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 215 · function

```
auto boost::cobalt::as_tuple_t::await_suspend(std::coroutine_handle<T> h)
```

Возвращает результат aw_.await_suspend с аргументами h. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает aw_.await_suspend(h)
```

<a id="sym-1627167"></a>

## boost::cobalt::as_tuple_t::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 217 · function

```
auto boost::cobalt::as_tuple_t::await_resume()
```

AST с фрагментами · строки 217–261

```
219 Операция — using type = decltype(aw_.await_resume());
220 Если (requires {aw_.await_resume(as_tuple_tag{});})
221   Возвращает aw_.await_resume(as_tuple_tag{})
222 Иначе
222   Если (noexcept(aw_.await_resume()))
224     Если (std::is_void_v<type>)
226       Вызывает aw_.await_resume()
227       Возвращает std::make_tuple()
229     Иначе
230       Возвращает std::make_tuple(aw_.await_resume())
233   Иначе
235     Если (std::is_void_v<type>)
237       Операция — BOOST_TRY { aw_.await_resume()
240       Возвращает std::make_tuple(std::exception_ptr())
242     Вложенное определение — BOOST_CATCH (...)
246     Операция — BOOST_CATCH_END
248 Операция — else { BOOST_TRY { return make_tuple_(std::exception_ptr(), aw_.await_resume()); } BOOST_CATCH (...) { return make_tuple_(std::current_exception(), type())
```

<a id="sym-1627168"></a>

## boost::cobalt::as_tuple_t::make_tuple_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 264 · function

```
std::tuple<std::exception_ptr,Args...> boost::cobalt::as_tuple_t::make_tuple_(std::exception_ptr ep,std::tuple<Args...> && tup)
```

AST · строки 264–271

```
266 Возвращает std::apply( [&](auto ... args) { return std::make_tuple(std::move(ep), std::move(args)...); }, std::move(tup))
```

<a id="sym-1627169"></a>

## boost::cobalt::as_tuple_t::make_tuple_::__anonb7c6ab230202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 268 · function

```
boost::cobalt::as_tuple_t::make_tuple_::__anonb7c6ab230202(auto ... args)
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [&]
269 Возвращает std::make_tuple(std::move(ep), std::move(args)...)
```

<a id="sym-1627170"></a>

## boost::cobalt::as_tuple_t::make_tuple_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 274 · function

```
std::tuple<std::exception_ptr,Arg> boost::cobalt::as_tuple_t::make_tuple_(std::exception_ptr ep,Arg && arg)
```

AST · строки 274–277

```
276 Возвращает std::make_tuple(std::move(ep), std::move(arg))
```

<a id="sym-1627171"></a>

## boost::cobalt::as_tuple_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 286 · prototype

```
boost::cobalt::as_tuple_t(Aw &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627172"></a>

## boost::cobalt::as_tuple_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 290 · prototype

```
boost::cobalt::as_tuple_t(Aw_ && aw)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627173"></a>

## boost::cobalt::as_tuple_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 294 · prototype

```
boost::cobalt::as_tuple_t(Aw_ && aw)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627174"></a>

## boost::cobalt::as_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 298 · function

```
as_tuple_t<Aw> boost::cobalt::as_tuple(Aw && aw)
```

AST · строки 298–301

```
300 Возвращает as_tuple_t<Aw>(std::forward<Aw>(aw))
```

<a id="sym-1627175"></a>

## boost::cobalt::as_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 308 · function

```
auto boost::cobalt::as_tuple(Aw && aw)
```

AST · строки 308–319

```
310 Операция — struct lazy_tuple { Aw aw; auto operator co_await () { return as_tuple_t(std::forward<Aw>(aw)); } }
318 Возвращает lazy_tuple{std::forward<Aw>(aw)}
```

<a id="sym-1627176"></a>

## boost::cobalt::as_tuple::lazy_tuple::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 313 · function

```
auto boost::cobalt::as_tuple::lazy_tuple::operator co_await()
```

AST · строки 313–316

```
315 Возвращает as_tuple_t(std::forward<Aw>(aw))
```

<a id="sym-1627177"></a>

## boost::cobalt::as_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 326 · function

```
auto boost::cobalt::as_tuple(Aw && aw)
```

AST · строки 326–337

```
328 Операция — struct lazy_tuple { Aw aw; auto operator co_await () { return as_tuple_t(std::forward<Aw>(aw)); } }
336 Возвращает lazy_tuple{std::forward<Aw>(aw)}
```

<a id="sym-1627178"></a>

## boost::cobalt::as_tuple::lazy_tuple::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/result.hpp, строка 331 · function

```
auto boost::cobalt::as_tuple::lazy_tuple::operator co_await()
```

AST · строки 331–334

```
333 Возвращает as_tuple_t(std::forward<Aw>(aw))
```

<a id="sym-1627179"></a>

## boost::cobalt::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/run.hpp, строка 17 · function

```
T boost::cobalt::run(task<T> t)
```

AST · строки 17–57

```
19 Ветка препроцессора — #if !defined(BOOST_COBALT_NO_PMR)
20   Объявляет — pmr::unsynchronized_pool_resource root_resource{this_thread::get_default_resource()};
21   Операция — struct reset_res { void operator()(pmr::memory_resource * res) { this_thread::set_default_resource(res); } }
28   Объявляет — std::unique_ptr<pmr::memory_resource, reset_res> pr{ boost::cobalt::this_thread::set_default_resource(&root_resource)};
31 Объявляет — std::future<T> f;
33 Объявляет — asio::io_context ctx{BOOST_ASIO_CONCURRENCY_HINT_1};
34 Операция — struct reset_exec { std::optional<executor> exec; reset_exec() { if (this_thread::has_executor()) exec = this_thread::get_executor(); } ~reset_exec() { if (exec) this_thread::set_executor(*exec); } }
51 Объявляет — reset_exec re;
52 Вызывает this_thread::set_executor(ctx.get_executor())
53 Записывает в f значение spawn(ctx, std::move(t), asio::bind_executor(ctx.get_executor(), asio::use_future))
54 Вызывает ctx.run()
56 Возвращает f.get()
```

<a id="sym-1627180"></a>

## boost::cobalt::run::reset_res::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/run.hpp, строка 23 · function

```
void boost::cobalt::run::reset_res::operator ()(pmr::memory_resource * res)
```

Передаёт управление this_thread::set_default_resource с аргументами res. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает this_thread::set_default_resource(res)
```

<a id="sym-1627181"></a>

## boost::cobalt::run::reset_exec::reset_exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/run.hpp, строка 38 · function

```
boost::cobalt::run::reset_exec::reset_exec()
```

AST · строки 38–42

```
40 Если (this_thread::has_executor())
41   Записывает в exec значение this_thread::get_executor()
```

<a id="sym-1627182"></a>

## boost::cobalt::run::reset_exec::~reset_exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/run.hpp, строка 44 · function

```
boost::cobalt::run::reset_exec::~reset_exec()
```

AST · строки 44–48

```
46 Если (exec)
47   Вызывает this_thread::set_executor(*exec)
```

<a id="sym-1627183"></a>

## boost::cobalt::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/spawn.hpp, строка 17 · function

```
auto boost::cobalt::spawn(Context & context,task<T> && t,CompletionToken && token)
```

AST · строки 17–23

```
21 Возвращает asio::async_initiate<CompletionToken, void(std::exception_ptr, T)>( detail::async_initiate_spawn{context.get_executor()}, token, std::move(t))
```

<a id="sym-1627184"></a>

## boost::cobalt::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/spawn.hpp, строка 26 · function

```
auto boost::cobalt::spawn(Executor executor,task<T> && t,CompletionToken && token BOOST_ASIO_DEFAULT_COMPLETION_TOKEN (Executor))
```

AST · строки 26–31

```
29 Возвращает asio::async_initiate<CompletionToken, void(std::exception_ptr, T)>( detail::async_initiate_spawn{executor}, token, std::move(t))
```

<a id="sym-1627185"></a>

## boost::cobalt::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/spawn.hpp, строка 34 · function

```
auto boost::cobalt::spawn(Context & context,task<void> && t,CompletionToken && token)
```

AST · строки 34–40

```
38 Возвращает asio::async_initiate<CompletionToken, void(std::exception_ptr)>( detail::async_initiate_spawn{context.get_executor()}, token, std::move(t))
```

<a id="sym-1627186"></a>

## boost::cobalt::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/spawn.hpp, строка 43 · function

```
auto boost::cobalt::spawn(Executor executor,task<void> && t,CompletionToken && token BOOST_ASIO_DEFAULT_COMPLETION_TOKEN (Executor))
```

AST · строки 43–49

```
46 Возвращает asio::async_initiate<CompletionToken, void(std::exception_ptr)>( detail::async_initiate_spawn{executor}, token, std::move(t))
```

<a id="sym-1627187"></a>

## boost::cobalt::task::task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/task.hpp, строка 25 · prototype

```
boost::cobalt::task::task(task && lhs)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627188"></a>

## boost::cobalt::task::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/task.hpp, строка 26 · prototype

```
task & boost::cobalt::task::operator =(task &&)
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1627189"></a>

## boost::cobalt::task::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/task.hpp, строка 29 · prototype

```
auto boost::cobalt::task::operator co_await()
```

[Разбор связанной реализации](symbols-1628.md#sym-1627198)

Комментарий исходника

```
enable `co_await`
```

<a id="sym-1627190"></a>

## boost::cobalt::task::task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/task.hpp, строка 32 · prototype

```
boost::cobalt::task::task(const task &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1627191"></a>

## boost::cobalt::task::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/task.hpp, строка 33 · prototype

```
task & boost::cobalt::task::operator =(const task &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1627192"></a>

## boost::cobalt::task::task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/task.hpp, строка 37 · function

```
boost::cobalt::task::task(noop<Return> n)
```

AST · строки 37–37

```
37 Инициализирует — : receiver_(std::move(n))
37 Пустое тело функции.
```

<a id="sym-1627193"></a>

## boost::cobalt::task::task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/task.hpp, строка 43 · function

```
boost::cobalt::task::task(detail::task_promise<Return> * task)
```

AST · строки 43–45

```
43 Инициализирует — : receiver_(task)
44 Пустое тело функции.
```

<a id="sym-1627194"></a>

## boost::cobalt::use_task_t::use_task_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/task.hpp, строка 57 · function

```
boost::cobalt::use_task_t::use_task_t()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1627195"></a>

## boost::cobalt::use_task_t::executor_with_default::executor_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/task.hpp, строка 69 · function

```
boost::cobalt::use_task_t::executor_with_default::executor_with_default(const InnerExecutor & ex)
```

AST · строки 69–72

```
70 Инициализирует — : InnerExecutor(ex)
71 Пустое тело функции.
```

<a id="sym-1627196"></a>

## boost::cobalt::use_task_t::executor_with_default::executor_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/task.hpp, строка 76 · function

```
boost::cobalt::use_task_t::executor_with_default::executor_with_default(const InnerExecutor1 & ex,typename std::enable_if<std::conditional<!std::is_same<InnerExecutor1,executor_with_default>::value,std::is_convertible<InnerExecutor1,InnerExecutor>,std::false_type>::type::value>::type=0)
```

AST · строки 76–85

```
83 Инициализирует — : InnerExecutor(ex)
84 Пустое тело функции.
```

<a id="sym-1627197"></a>

## boost::cobalt::use_task_t::as_default_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/task.hpp, строка 100 · function

```
std::decay_t<T>::rebind_executor::other boost::cobalt::use_task_t::as_default_on(T && object)
```

AST с фрагментами · строки 100–105

```
102 Возвращает typename std::decay_t<T>::template rebind_executor< executor_with_default<typename std::decay_t<T>::executor_type> >::other(std::forward<T>(object))
```

<a id="sym-1627198"></a>

## boost::cobalt::task::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/task.hpp, строка 112 · function

```
auto boost::cobalt::task::operator co_await()
```

Возвращает результат receiver_.get_awaitable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает receiver_.get_awaitable()
```

<a id="sym-1627199"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/task.hpp, строка 127 · function

```
return_type boost::asio::async_result::initiate(Initiation initiation,boost::cobalt::use_task_t,InitArgs...args)
```

AST · строки 127–136

```
132 Завершает корутину — co_return co_await async_initiate< const cobalt::use_op_t&, void(Args...)>( std::move(initiation), cobalt::use_op, std::move(args)...);
```

<a id="sym-1627200"></a>

## boost::cobalt::this_coro::reset_cancellation_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 82 · function

```
reset_cancellation_source_t<CancellationSlot> boost::cobalt::this_coro::reset_cancellation_source(CancellationSlot slot={})
```

AST · строки 82–85

```
84 Возвращает reset_cancellation_source_t<CancellationSlot>{std::move(slot)}
```

<a id="sym-1627201"></a>

## boost::cobalt::promise_cancellation_base::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 94 · function

```
cancellation_slot_type boost::cobalt::promise_cancellation_base::get_cancellation_slot() const
```

Возвращает результат state_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает state_.slot()
```

<a id="sym-1627202"></a>

## boost::cobalt::promise_cancellation_base::promise_cancellation_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 97 · function

```
boost::cobalt::promise_cancellation_base::promise_cancellation_base(CancellationSlot slot={},InitialFilter filter={})
```

AST · строки 97–98

```
98 Инициализирует — : source_(slot), state_{source_, filter}
98 Пустое тело функции.
```

<a id="sym-1627203"></a>

## boost::cobalt::promise_cancellation_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 102 · function

```
auto boost::cobalt::promise_cancellation_base::await_transform(cobalt::this_coro::cancelled_t)
```

AST · строки 102–105

```
104 Возвращает cancelled_t_awaitable{state_.cancelled()}
```

<a id="sym-1627204"></a>

## boost::cobalt::promise_cancellation_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 108 · function

```
auto boost::cobalt::promise_cancellation_base::await_transform(asio::this_coro::cancellation_state_t)
```

AST · строки 108–111

```
110 Возвращает cancellation_state_t_awaitable{state_}
```

<a id="sym-1627205"></a>

## boost::cobalt::promise_cancellation_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 114 · function

```
auto boost::cobalt::promise_cancellation_base::await_transform(asio::this_coro::reset_cancellation_state_0_t)
```

AST · строки 114–117

```
116 Возвращает reset_cancellation_state_0_t_awaitable{state_, source_}
```

<a id="sym-1627206"></a>

## boost::cobalt::promise_cancellation_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 121 · function

```
auto boost::cobalt::promise_cancellation_base::await_transform(asio::this_coro::reset_cancellation_state_1_t<Filter> reset)
```

AST · строки 121–125

```
124 Возвращает reset_cancellation_state_1_t_awaitable<Filter>{state_, BOOST_ASIO_MOVE_CAST(Filter)(reset.filter), source_}
```

<a id="sym-1627207"></a>

## boost::cobalt::promise_cancellation_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 129 · function

```
auto boost::cobalt::promise_cancellation_base::await_transform(asio::this_coro::reset_cancellation_state_2_t<InFilter,OutFilter> reset)
```

AST · строки 129–137

```
133 Возвращает reset_cancellation_state_2_t_awaitable<InFilter, OutFilter>{state_, BOOST_ASIO_MOVE_CAST(InFilter)(reset.in_filter), BOOST_ASIO_MOVE_CAST(OutFilter)(reset.out_filter), source_}
```

<a id="sym-1627208"></a>

## boost::cobalt::promise_cancellation_base::cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 138 · function

```
const asio::cancellation_state & boost::cobalt::promise_cancellation_base::cancellation_state() const
```

Границы Ctags · строки 138–138

```
138 Возвращает state_
```

<a id="sym-1627209"></a>

## boost::cobalt::promise_cancellation_base::cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 139 · function

```
asio::cancellation_state & boost::cobalt::promise_cancellation_base::cancellation_state()
```

Границы Ctags · строки 139–139

```
139 Возвращает state_
```

<a id="sym-1627210"></a>

## boost::cobalt::promise_cancellation_base::cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 140 · function

```
asio::cancellation_type boost::cobalt::promise_cancellation_base::cancelled() const
```

Возвращает результат state_.cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает state_.cancelled()
```

<a id="sym-1627211"></a>

## boost::cobalt::promise_cancellation_base::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 145 · function

```
cancellation_slot_type boost::cobalt::promise_cancellation_base::get_cancellation_slot()
```

Возвращает результат state_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает state_.slot()
```

<a id="sym-1627212"></a>

## boost::cobalt::promise_cancellation_base::reset_cancellation_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 147 · function

```
void boost::cobalt::promise_cancellation_base::reset_cancellation_source(CancellationSlot source=CancellationSlot ())
```

AST · строки 147–152

```
149 Записывает в source_ значение source
150 Записывает в state_ значение asio::cancellation_state{source, DefaultFilter()}
151 Вызывает state_.clear()
```

<a id="sym-1627213"></a>

## boost::cobalt::promise_cancellation_base::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 154 · function

```
CancellationSlot & boost::cobalt::promise_cancellation_base::source()
```

Границы Ctags · строки 154–154

```
154 Возвращает source_
```

<a id="sym-1627214"></a>

## boost::cobalt::promise_cancellation_base::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 155 · function

```
const CancellationSlot & boost::cobalt::promise_cancellation_base::source() const
```

Границы Ctags · строки 155–155

```
155 Возвращает source_
```

<a id="sym-1627215"></a>

## boost::cobalt::promise_cancellation_base::cancelled_t_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 164 · function

```
bool boost::cobalt::promise_cancellation_base::cancelled_t_awaitable::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 164–167

```
166 Возвращает true
```

<a id="sym-1627216"></a>

## boost::cobalt::promise_cancellation_base::cancelled_t_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 169 · function

```
void boost::cobalt::promise_cancellation_base::cancelled_t_awaitable::await_suspend(std::coroutine_handle<void>)
```

AST · строки 169–171

```
170 Пустое тело функции.
```

<a id="sym-1627217"></a>

## boost::cobalt::promise_cancellation_base::cancelled_t_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 173 · function

```
auto boost::cobalt::promise_cancellation_base::cancelled_t_awaitable::await_resume() const
```

AST · строки 173–176

```
175 Возвращает state
```

<a id="sym-1627218"></a>

## boost::cobalt::promise_cancellation_base::cancellation_state_t_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 183 · function

```
bool boost::cobalt::promise_cancellation_base::cancellation_state_t_awaitable::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 183–186

```
185 Возвращает true
```

<a id="sym-1627219"></a>

## boost::cobalt::promise_cancellation_base::cancellation_state_t_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 188 · function

```
void boost::cobalt::promise_cancellation_base::cancellation_state_t_awaitable::await_suspend(std::coroutine_handle<void>)
```

AST · строки 188–190

```
189 Пустое тело функции.
```

<a id="sym-1627220"></a>

## boost::cobalt::promise_cancellation_base::cancellation_state_t_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 192 · function

```
auto boost::cobalt::promise_cancellation_base::cancellation_state_t_awaitable::await_resume() const
```

AST · строки 192–195

```
194 Возвращает state
```

<a id="sym-1627221"></a>

## boost::cobalt::promise_cancellation_base::reset_cancellation_state_0_t_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 203 · function

```
bool boost::cobalt::promise_cancellation_base::reset_cancellation_state_0_t_awaitable::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 203–206

```
205 Возвращает true
```

<a id="sym-1627222"></a>

## boost::cobalt::promise_cancellation_base::reset_cancellation_state_0_t_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 208 · function

```
void boost::cobalt::promise_cancellation_base::reset_cancellation_state_0_t_awaitable::await_suspend(std::coroutine_handle<void>)
```

AST · строки 208–210

```
209 Пустое тело функции.
```

<a id="sym-1627223"></a>

## boost::cobalt::promise_cancellation_base::reset_cancellation_state_0_t_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 212 · function

```
auto boost::cobalt::promise_cancellation_base::reset_cancellation_state_0_t_awaitable::await_resume() const
```

AST · строки 212–215

```
214 Записывает в state значение asio::cancellation_state(source, DefaultFilter())
```

<a id="sym-1627224"></a>

## boost::cobalt::promise_cancellation_base::reset_cancellation_state_1_t_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 225 · function

```
bool boost::cobalt::promise_cancellation_base::reset_cancellation_state_1_t_awaitable::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 225–228

```
227 Возвращает true
```

<a id="sym-1627225"></a>

## boost::cobalt::promise_cancellation_base::reset_cancellation_state_1_t_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 230 · function

```
void boost::cobalt::promise_cancellation_base::reset_cancellation_state_1_t_awaitable::await_suspend(std::coroutine_handle<void>)
```

AST · строки 230–232

```
231 Пустое тело функции.
```

<a id="sym-1627226"></a>

## boost::cobalt::promise_cancellation_base::reset_cancellation_state_1_t_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 234 · function

```
auto boost::cobalt::promise_cancellation_base::reset_cancellation_state_1_t_awaitable::await_resume()
```

AST · строки 234–239

```
236 Записывает в state значение asio::cancellation_state( source, BOOST_ASIO_MOVE_CAST(Filter)(filter_))
```

<a id="sym-1627227"></a>

## boost::cobalt::promise_cancellation_base::reset_cancellation_state_2_t_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 251 · function

```
bool boost::cobalt::promise_cancellation_base::reset_cancellation_state_2_t_awaitable::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 251–254

```
253 Возвращает true
```

<a id="sym-1627228"></a>

## boost::cobalt::promise_cancellation_base::reset_cancellation_state_2_t_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 256 · function

```
void boost::cobalt::promise_cancellation_base::reset_cancellation_state_2_t_awaitable::await_suspend(std::coroutine_handle<void>)
```

AST · строки 256–258

```
257 Пустое тело функции.
```

<a id="sym-1627229"></a>

## boost::cobalt::promise_cancellation_base::reset_cancellation_state_2_t_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 260 · function

```
auto boost::cobalt::promise_cancellation_base::reset_cancellation_state_2_t_awaitable::await_resume()
```

AST · строки 260–266

```
262 Записывает в state значение asio::cancellation_state( source, BOOST_ASIO_MOVE_CAST(InFilter)(in_filter_), BOOST_ASIO_MOVE_CAST(OutFilter)(out_filter_))
```

<a id="sym-1627230"></a>

## boost::cobalt::promise_throw_if_cancelled_base::promise_throw_if_cancelled_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 272 · function

```
boost::cobalt::promise_throw_if_cancelled_base::promise_throw_if_cancelled_base(bool throw_if_cancelled=true)
```

AST · строки 272–272

```
272 Инициализирует — : throw_if_cancelled_(throw_if_cancelled)
272 Пустое тело функции.
```

<a id="sym-1627231"></a>

## boost::cobalt::promise_throw_if_cancelled_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 276 · function

```
auto boost::cobalt::promise_throw_if_cancelled_base::await_transform(this_coro::throw_if_cancelled_0_t)
```

AST · строки 276–280

```
279 Возвращает throw_if_cancelled_0_awaitable_{throw_if_cancelled_}
```

<a id="sym-1627232"></a>

## boost::cobalt::promise_throw_if_cancelled_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 284 · function

```
auto boost::cobalt::promise_throw_if_cancelled_base::await_transform(this_coro::throw_if_cancelled_1_t throw_if_cancelled)
```

AST · строки 284–288

```
287 Возвращает throw_if_cancelled_1_awaitable_{this, throw_if_cancelled.value}
```

<a id="sym-1627233"></a>

## boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 289 · function

```
bool boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled() const
```

AST · строки 289–289

```
289 Возвращает throw_if_cancelled_
```

<a id="sym-1627234"></a>

## boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled_0_awaitable_::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 297 · function

```
bool boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled_0_awaitable_::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 297–300

```
299 Возвращает true
```

<a id="sym-1627235"></a>

## boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled_0_awaitable_::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 302 · function

```
void boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled_0_awaitable_::await_suspend(std::coroutine_handle<void>)
```

AST · строки 302–304

```
303 Пустое тело функции.
```

<a id="sym-1627236"></a>

## boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled_0_awaitable_::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 306 · function

```
auto boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled_0_awaitable_::await_resume()
```

AST · строки 306–309

```
308 Возвращает value_
```

<a id="sym-1627237"></a>

## boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled_1_awaitable_::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 317 · function

```
bool boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled_1_awaitable_::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 317–320

```
319 Возвращает true
```

<a id="sym-1627238"></a>

## boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled_1_awaitable_::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 322 · function

```
void boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled_1_awaitable_::await_suspend(std::coroutine_handle<void>)
```

AST · строки 322–324

```
323 Пустое тело функции.
```

<a id="sym-1627239"></a>

## boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled_1_awaitable_::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 326 · function

```
auto boost::cobalt::promise_throw_if_cancelled_base::throw_if_cancelled_1_awaitable_::await_resume()
```

Выполняет присваивание this_->throw_if_cancelled_ из value_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 326–329

```
328 Записывает в this_->throw_if_cancelled_ значение value_
```

<a id="sym-1627240"></a>

## boost::cobalt::promise_memory_resource_base::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 337 · function

```
allocator_type boost::cobalt::promise_memory_resource_base::get_allocator() const
```

AST · строки 337–337

```
337 Возвращает allocator_type{resource}
```

<a id="sym-1627241"></a>

## boost::cobalt::promise_memory_resource_base::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 341 · function

```
void * boost::cobalt::promise_memory_resource_base::operator new(const std::size_t size,Args &...args)
```

AST · строки 341–348

```
343 Объявляет — auto res = detail::get_memory_resource_from_args(args...);
344 Объявляет — const auto p = res->allocate(size + sizeof(std::max_align_t));
345 Объявляет — auto pp = static_cast<pmr::memory_resource**>(p);
346 Записывает в *pp значение res
347 Возвращает static_cast<std::max_align_t *>(p) + 1
```

<a id="sym-1627242"></a>

## boost::cobalt::promise_memory_resource_base::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 350 · function

```
void boost::cobalt::promise_memory_resource_base::operator delete(void * raw,const std::size_t size)
```

AST · строки 350–355

```
352 Объявляет — const auto p = static_cast<std::max_align_t *>(raw) - 1;
353 Объявляет — pmr::memory_resource * res = *reinterpret_cast<pmr::memory_resource**>(p);
354 Вызывает res->deallocate(p, size + sizeof(std::max_align_t))
```

<a id="sym-1627243"></a>

## boost::cobalt::promise_memory_resource_base::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 358 · function

```
void * boost::cobalt::promise_memory_resource_base::operator new(const std::size_t size,Args &...args)
```

AST · строки 358–371

```
360 Операция — using tt = std::pair<pmr::memory_resource *, std::size_t>;
363 Объявляет — constexpr auto block_size = sizeof(tt) / sizeof(std::max_align_t) + (sizeof(tt) % sizeof(std::max_align_t) ? 1 : 0);
367 Объявляет — auto res = detail::get_memory_resource_from_args(args...);
368 Объявляет — const auto p = res->allocate(size + (block_size * sizeof(std::max_align_t)));
369 Операция — new (p) tt(res, size)
370 Возвращает static_cast<std::max_align_t*>(p) + block_size
```

<a id="sym-1627244"></a>

## boost::cobalt::promise_memory_resource_base::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 373 · function

```
void boost::cobalt::promise_memory_resource_base::operator delete(void * raw)
```

AST · строки 373–388

```
375 Операция — using tt = std::pair<pmr::memory_resource *, std::size_t>;
378 Объявляет — constexpr auto block_size = sizeof(tt) / sizeof(std::max_align_t) + (sizeof(tt) % sizeof(std::max_align_t) ? 1 : 0);
381 Объявляет — const auto p = static_cast<std::max_align_t*>(raw) - block_size;
383 Объявляет — const auto tp = *reinterpret_cast<tt*>(p);
384 Объявляет — const auto res = tp.first;
385 Объявляет — const auto size = tp.second;
387 Вызывает res->deallocate(p, size + (block_size * sizeof(std::max_align_t)))
```

<a id="sym-1627245"></a>

## boost::cobalt::promise_memory_resource_base::promise_memory_resource_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 391 · function

```
boost::cobalt::promise_memory_resource_base::promise_memory_resource_base(pmr::memory_resource * resource=this_thread::get_default_resource ())
```

AST · строки 391–391

```
391 Инициализирует — : resource(resource)
391 Пустое тело функции.
```

<a id="sym-1627246"></a>

## boost::cobalt::allocate_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 401 · function

```
void * boost::cobalt::allocate_coroutine(const std::size_t size,AllocatorType alloc_)
```

AST · строки 401–415

```
403 Операция — using alloc_type = typename std::allocator_traits<AllocatorType>::template rebind_alloc<std::max_align_t>;
404 Объявляет — alloc_type alloc{alloc_};
406 Объявляет — const std::size_t aligned_size = size / sizeof(std::max_align_t) + (size % sizeof(std::max_align_t) > 0 ? 1 : 0);
409 Объявляет — const std::size_t alloc_size = sizeof(AllocatorType) / sizeof(std::max_align_t) + (sizeof(AllocatorType) % sizeof(std::max_align_t) > 0 ? 1 : 0);
412 Объявляет — const auto raw = std::allocator_traits<alloc_type>::allocate(alloc, alloc_size + aligned_size);
413 Операция — new(raw + aligned_size) alloc_type(std::move(alloc))
414 Возвращает raw
```

<a id="sym-1627247"></a>

## boost::cobalt::deallocate_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 419 · function

```
void boost::cobalt::deallocate_coroutine(void * raw_,const std::size_t size)
```

AST · строки 419–434

```
421 Операция — using alloc_type = typename std::allocator_traits<AllocatorType>::template rebind_alloc<std::max_align_t>;
422 Объявляет — const auto raw = static_cast<std::max_align_t*>(raw_);
424 Объявляет — const std::size_t aligned_size = size / sizeof(std::max_align_t) + (size % sizeof(std::max_align_t) > 0 ? 1 : 0);
427 Объявляет — const std::size_t alloc_size = sizeof(AllocatorType) / sizeof(std::max_align_t) + (sizeof(AllocatorType) % sizeof(std::max_align_t) > 0 ? 1 : 0);
430 Объявляет — auto alloc_p = reinterpret_cast<alloc_type *>(raw + aligned_size);
431 Объявляет — auto alloc = std::move(*alloc_p);
432 Вызывает alloc_p->~alloc_type()
433 Вызывает std::allocator_traits<alloc_type>::deallocate(alloc, raw, aligned_size + alloc_size)
```

<a id="sym-1627248"></a>

## boost::cobalt::allocate_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 440 · function

```
void * boost::cobalt::allocate_coroutine(const std::size_t size,AllocatorType alloc_)
```

AST · строки 440–461

```
442 Операция — using alloc_type = typename std::allocator_traits<AllocatorType>::template rebind_alloc<std::max_align_t>;
443 Объявляет — alloc_type alloc{alloc_};
445 Объявляет — const std::size_t aligned_size = size / sizeof(std::max_align_t) + (size % sizeof(std::max_align_t) > 0 ? 1 : 0);
448 Объявляет — const std::size_t alloc_size = sizeof(AllocatorType) / sizeof(std::max_align_t) + (sizeof(AllocatorType) % sizeof(std::max_align_t) > 0 ? 1 : 0);
451 Объявляет — const std::size_t size_size = sizeof(std::size_t) / sizeof(std::max_align_t) + (sizeof(std::size_t) % sizeof(std::max_align_t) > 0 ? 1 : 0);
455 Операция — static_assert(alignof(std::max_align_t) >= sizeof(std::size_t));
456 Объявляет — const auto raw = std::allocator_traits<alloc_type>::allocate(alloc, alloc_size + aligned_size + size_size);
458 Операция — new(raw) alloc_type(std::move(alloc))
459 Операция — new(raw + alloc_size) std::size_t(aligned_size)
460 Возвращает raw + alloc_size + size_size
```

<a id="sym-1627249"></a>

## boost::cobalt::deallocate_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 465 · function

```
void boost::cobalt::deallocate_coroutine(void * raw_)
```

AST · строки 465–480

```
467 Операция — using alloc_type = typename std::allocator_traits<AllocatorType>::template rebind_alloc<std::max_align_t>;
468 Объявляет — const auto raw = static_cast<std::max_align_t*>(raw_);
470 Объявляет — const std::size_t size_size = sizeof(std::size_t) / sizeof(std::max_align_t) + (sizeof(std::size_t) % sizeof(std::max_align_t) > 0 ? 1 : 0);
472 Объявляет — const std::size_t aligned_size = *reinterpret_cast<std::size_t *>(raw - size_size);
473 Объявляет — const std::size_t alloc_size = sizeof(AllocatorType) / sizeof(std::max_align_t) + (sizeof(AllocatorType) % sizeof(std::max_align_t) > 0 ? 1 : 0);
476 Объявляет — auto alloc_p = reinterpret_cast<alloc_type *>(raw - alloc_size - size_size);
477 Объявляет — auto alloc = std::move(*alloc_p);
478 Вызывает alloc_p->~alloc_type()
479 Вызывает std::allocator_traits<alloc_type>::deallocate(alloc, raw - alloc_size - size_size, aligned_size + alloc_size + size_size)
```

<a id="sym-1627250"></a>

## boost::cobalt::enable_await_allocator::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 488 · function

```
auto boost::cobalt::enable_await_allocator::await_transform(this_coro::allocator_t)
```

AST · строки 488–492

```
490 Возвращает allocator_awaitable_{static_cast<Promise*>(this)->get_allocator()}
```

<a id="sym-1627251"></a>

## boost::cobalt::enable_await_allocator::allocator_awaitable_::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 499 · function

```
bool boost::cobalt::enable_await_allocator::allocator_awaitable_::await_ready()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 499–499

```
499 Возвращает true
```

<a id="sym-1627252"></a>

## boost::cobalt::enable_await_allocator::allocator_awaitable_::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 501 · function

```
bool boost::cobalt::enable_await_allocator::allocator_awaitable_::await_suspend(std::coroutine_handle<void>)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 501–501

```
501 Возвращает false
```

<a id="sym-1627253"></a>

## boost::cobalt::enable_await_allocator::allocator_awaitable_::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 502 · function

```
allocator_type boost::cobalt::enable_await_allocator::allocator_awaitable_::await_resume()
```

AST · строки 502–505

```
504 Возвращает alloc
```

<a id="sym-1627254"></a>

## boost::cobalt::enable_await_executor::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 512 · function

```
auto boost::cobalt::enable_await_executor::await_transform(this_coro::executor_t)
```

AST · строки 512–515

```
514 Возвращает executor_awaitable_{static_cast<Promise*>(this)->get_executor()}
```

<a id="sym-1627255"></a>

## boost::cobalt::enable_await_executor::executor_awaitable_::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 522 · function

```
bool boost::cobalt::enable_await_executor::executor_awaitable_::await_ready()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 522–522

```
522 Возвращает true
```

<a id="sym-1627256"></a>

## boost::cobalt::enable_await_executor::executor_awaitable_::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 524 · function

```
bool boost::cobalt::enable_await_executor::executor_awaitable_::await_suspend(std::coroutine_handle<void>)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 524–524

```
524 Возвращает false
```

<a id="sym-1627257"></a>

## boost::cobalt::enable_await_executor::executor_awaitable_::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_coro.hpp, строка 525 · function

```
executor_type boost::cobalt::enable_await_executor::executor_awaitable_::await_resume()
```

AST · строки 525–528

```
527 Возвращает exec
```

<a id="sym-1627258"></a>

## boost::cobalt::this_thread::get_default_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_thread.hpp, строка 21 · prototype

```
BOOST_COBALT_DECL pmr::memory_resource * boost::cobalt::this_thread::get_default_resource()
```

Реализация для этой записи пока не установлена.

<a id="sym-1627259"></a>

## boost::cobalt::this_thread::set_default_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_thread.hpp, строка 22 · prototype

```
BOOST_COBALT_DECL pmr::memory_resource * boost::cobalt::this_thread::set_default_resource(pmr::memory_resource * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627260"></a>

## boost::cobalt::this_thread::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_thread.hpp, строка 23 · prototype

```
BOOST_COBALT_DECL pmr::polymorphic_allocator<void> boost::cobalt::this_thread::get_allocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1627261"></a>

## boost::cobalt::this_thread::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_thread.hpp, строка 27 · prototype

```
BOOST_COBALT_DECL executor & boost::cobalt::this_thread::get_executor(const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627262"></a>

## boost::cobalt::this_thread::has_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_thread.hpp, строка 29 · prototype

```
BOOST_COBALT_DECL bool boost::cobalt::this_thread::has_executor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1627263"></a>

## boost::cobalt::this_thread::set_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/this_thread.hpp, строка 30 · prototype

```
BOOST_COBALT_DECL void boost::cobalt::this_thread::set_executor(executor exec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1627264"></a>

## boost::cobalt::thread::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 24 · prototype

```
void boost::cobalt::thread::cancel(asio::cancellation_type type=asio::cancellation_type::all)
```

[Разбор связанной реализации](symbols-1628.md#sym-1627275)

Комментарий исходника

```
Send a cancellation signal
```

<a id="sym-1627265"></a>

## boost::cobalt::thread::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 28 · prototype

```
auto boost::cobalt::thread::operator co_await()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1628.md#sym-1627277) · [вариант 2](symbols-1628.md#sym-1627278)

Комментарий исходника

```
Allow the thread to be awaited. NOOP if the thread is invalid.
```

<a id="sym-1627266"></a>

## boost::cobalt::thread::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 29 · prototype

```
auto boost::cobalt::thread::operator co_await()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1628.md#sym-1627277) · [вариант 2](symbols-1628.md#sym-1627278)

<a id="sym-1627267"></a>

## boost::cobalt::thread::~thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 32 · prototype

```
boost::cobalt::thread::~thread()
```

[Разбор связанной реализации](symbols-1628.md#sym-1627279)

Комментарий исходника

```
Stops the io_context & joins the executor
```

<a id="sym-1627268"></a>

## boost::cobalt::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 34 · prototype

```
boost::cobalt::thread::thread(thread &&)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627269"></a>

## boost::cobalt::thread::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 39 · prototype

```
id boost::cobalt::thread::get_id() const
```

[Разбор связанной реализации](symbols-1628.md#sym-1627280)

<a id="sym-1627270"></a>

## boost::cobalt::thread::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 52 · prototype

```
BOOST_COBALT_DECL void boost::cobalt::thread::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1627271"></a>

## boost::cobalt::thread::joinable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 53 · prototype

```
BOOST_COBALT_DECL bool boost::cobalt::thread::joinable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1627272"></a>

## boost::cobalt::thread::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 54 · prototype

```
BOOST_COBALT_DECL void boost::cobalt::thread::detach()
```

Реализация для этой записи пока не установлена.

<a id="sym-1627273"></a>

## boost::cobalt::thread::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 56 · function

```
executor_type boost::cobalt::thread::get_executor(const boost::source_location & loc=BOOST_CURRENT_LOCATION) const
```

AST · строки 56–63

```
58 Объявляет — auto st = state_;
59 Если (!st || st->done)
60   Вызывает cobalt::detail::throw_bad_executor(loc)
62 Возвращает st ->ctx.get_executor()
```

<a id="sym-1627274"></a>

## boost::cobalt::thread::thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 69 · function

```
boost::cobalt::thread::thread(std::thread thr,std::shared_ptr<detail::thread_state> state)
```

AST · строки 69–72

```
70 Инициализирует — : thread_(std::move(thr)), state_(std::move(state))
71 Пустое тело функции.
```

<a id="sym-1627275"></a>

## boost::cobalt::thread::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 83 · function

```
void boost::cobalt::thread::cancel(asio::cancellation_type type)
```

AST · строки 83–92

```
85 Если (auto st = state_)
86   Вызывает asio::post(state_->ctx, [s= state_, type] { BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, __func__)); s->signal.emit(type); })
```

<a id="sym-1627276"></a>

## boost::cobalt::thread::cancel::__anon46a1387c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 88 · function

```
boost::cobalt::thread::cancel::__anon46a1387c0102
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [s= state_, type]
89 Вызывает BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, __func__))
90 Вызывает s->signal.emit(type)
```

<a id="sym-1627277"></a>

## boost::cobalt::thread::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 96 · function

```
auto boost::cobalt::thread::operator co_await()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COBALT_THREAD_HPP
```

AST · строки 96–99

```
98 Возвращает detail::thread_awaitable{std::move(state_)}
```

<a id="sym-1627278"></a>

## boost::cobalt::thread::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 101 · function

```
auto boost::cobalt::thread::operator co_await()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COBALT_THREAD_HPP
```

AST · строки 101–104

```
103 Возвращает detail::thread_awaitable{std::move(thread_), std::move(state_)}
```

<a id="sym-1627279"></a>

## boost::cobalt::thread::~thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 106 · function

```
boost::cobalt::thread::~thread()
```

AST · строки 106–116

```
108 Если (state_)
110   Вызывает state_->ctx.stop()
111   Вызывает state_.reset()
114 Если (thread_.joinable())
115   Вызывает thread_.join()
```

<a id="sym-1627280"></a>

## boost::cobalt::thread::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/thread.hpp, строка 120 · function

```
thread::id boost::cobalt::thread::get_id() const
```

Возвращает результат thread_.get_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает thread_.get_id()
```

<a id="sym-1627281"></a>

## boost::cobalt::unique_handle::unique_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 21 · prototype

```
boost::cobalt::unique_handle::unique_handle()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627282"></a>

## boost::cobalt::unique_handle::unique_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 23 · function

```
boost::cobalt::unique_handle::unique_handle(T * promise,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 23–24

```
24 Инициализирует — : handle_(promise), loc_(loc)
24 Пустое тело функции.
```

<a id="sym-1627283"></a>

## boost::cobalt::unique_handle::unique_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 26 · function

```
boost::cobalt::unique_handle::unique_handle(T * promise)
```

AST · строки 26–26

```
26 Инициализирует — : handle_(promise)
26 Пустое тело функции.
```

<a id="sym-1627284"></a>

## boost::cobalt::unique_handle::unique_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 28 · function

```
boost::cobalt::unique_handle::unique_handle(std::nullptr_t)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1627285"></a>

## boost::cobalt::unique_handle::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 30 · function

```
std::coroutine_handle<T> boost::cobalt::unique_handle::release()
```

AST · строки 30–33

```
32 Возвращает std::coroutine_handle<T>::from_promise(*handle_.release())
```

<a id="sym-1627286"></a>

## boost::cobalt::unique_handle::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 35 · function

```
void * boost::cobalt::unique_handle::address() const
```

AST · строки 35–35

```
35 Возвращает get_handle_().address()
```

<a id="sym-1627287"></a>

## boost::cobalt::unique_handle::from_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 38 · function

```
unique_handle boost::cobalt::unique_handle::from_address(void * a,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 38–46

```
42 Объявляет — unique_handle res;
43 Записывает в res.loc_ значение loc
44 Вызывает res.handle_.reset(&std::coroutine_handle<T>::from_address(a).promise())
45 Возвращает res
```

<a id="sym-1627288"></a>

## boost::cobalt::unique_handle::from_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 48 · function

```
unique_handle boost::cobalt::unique_handle::from_address(void * a)
```

AST · строки 48–53

```
50 Объявляет — unique_handle res;
51 Вызывает res.handle_.reset(&std::coroutine_handle<T>::from_address(a).promise())
52 Возвращает res
```

<a id="sym-1627289"></a>

## boost::cobalt::unique_handle::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 57 · function

```
bool boost::cobalt::unique_handle::done() const
```

AST · строки 57–57

```
57 Возвращает get_handle_().done()
```

<a id="sym-1627290"></a>

## boost::cobalt::unique_handle::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 58 · function

```
boost::cobalt::unique_handle::operator bool() const
```

Границы Ctags · строки 58–58

```
58 Возвращает static_cast<bool>(handle_)
```

<a id="sym-1627291"></a>

## boost::cobalt::unique_handle::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 60 · function

```
void boost::cobalt::unique_handle::destroy()
```

Передаёт управление handle_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает handle_.reset()
```

<a id="sym-1627292"></a>

## boost::cobalt::unique_handle::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 62 · function

```
void boost::cobalt::unique_handle::operator ()() const
```

AST · строки 62–68

```
64 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
65   Вызывает BOOST_ASIO_HANDLER_LOCATION((loc_.file_name(), loc_.line(), loc_.function_name()))
67 Вызывает resume()
```

<a id="sym-1627293"></a>

## boost::cobalt::unique_handle::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 69 · function

```
void boost::cobalt::unique_handle::resume() const
```

AST · строки 69–69

```
69 Вызывает get_handle_().resume()
```

<a id="sym-1627294"></a>

## boost::cobalt::unique_handle::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 71 · function

```
void boost::cobalt::unique_handle::operator ()()
```

AST · строки 71–77

```
73 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
74   Вызывает BOOST_ASIO_HANDLER_LOCATION((loc_.file_name(), loc_.line(), loc_.function_name()))
76 Вызывает release().resume()
```

<a id="sym-1627295"></a>

## boost::cobalt::unique_handle::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 78 · function

```
void boost::cobalt::unique_handle::resume()
```

AST · строки 78–78

```
78 Вызывает release().resume()
```

<a id="sym-1627296"></a>

## boost::cobalt::unique_handle::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 80 · function

```
T & boost::cobalt::unique_handle::promise()
```

Границы Ctags · строки 80–80

```
80 Возвращает *handle_
```

<a id="sym-1627297"></a>

## boost::cobalt::unique_handle::from_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 83 · function

```
unique_handle boost::cobalt::unique_handle::from_promise(T & p,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 83–91

```
87 Объявляет — unique_handle res;
88 Записывает в res.loc_ значение loc
89 Вызывает res.handle_.reset(&p)
90 Возвращает res
```

<a id="sym-1627298"></a>

## boost::cobalt::unique_handle::from_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 93 · function

```
unique_handle boost::cobalt::unique_handle::from_promise(T & p)
```

AST · строки 93–98

```
95 Объявляет — unique_handle res;
96 Вызывает res.handle_.reset(&p)
97 Возвращает res
```

<a id="sym-1627299"></a>

## boost::cobalt::unique_handle::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 101 · function

```
T & boost::cobalt::unique_handle::operator *()
```

Границы Ctags · строки 101–101

```
101 Возвращает *handle_
```

<a id="sym-1627300"></a>

## boost::cobalt::unique_handle::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 102 · function

```
const T & boost::cobalt::unique_handle::operator *() const
```

Границы Ctags · строки 102–102

```
102 Возвращает *handle_
```

<a id="sym-1627301"></a>

## boost::cobalt::unique_handle::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 105 · function

```
T * boost::cobalt::unique_handle::operator ->()
```

Возвращает результат handle_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает handle_.get()
```

<a id="sym-1627302"></a>

## boost::cobalt::unique_handle::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 106 · function

```
const T * boost::cobalt::unique_handle::operator ->() const
```

Возвращает результат handle_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает handle_.get()
```

<a id="sym-1627303"></a>

## boost::cobalt::unique_handle::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 108 · function

```
T * boost::cobalt::unique_handle::get()
```

Возвращает результат handle_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает handle_.get()
```

<a id="sym-1627304"></a>

## boost::cobalt::unique_handle::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 109 · function

```
const T * boost::cobalt::unique_handle::get() const
```

Возвращает результат handle_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает handle_.get()
```

<a id="sym-1627305"></a>

## boost::cobalt::unique_handle::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 112 · function

```
void boost::cobalt::unique_handle::reset(T * handle=nullptr,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 112–116

```
115 Записывает в loc_ значение loc
115 Вызывает handle_.reset(handle)
```

<a id="sym-1627306"></a>

## boost::cobalt::unique_handle::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 118 · function

```
void boost::cobalt::unique_handle::reset(T * handle=nullptr)
```

Передаёт управление handle_.reset с аргументами handle. Сам вызов записан как отдельная инструкция.

AST · строки 118–118

```
118 Вызывает handle_.reset(handle)
```

<a id="sym-1627307"></a>

## boost::cobalt::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 122 · function

```
auto boost::cobalt::operator ==(const unique_handle & h,std::nullptr_t)
```

Результат определяет оператор == для левого операнда h.handle_ и правого операнда nullptr.

AST · строки 122–122

```
122 Возвращает h.handle_ == nullptr
```

<a id="sym-1627308"></a>

## boost::cobalt::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 124 · function

```
auto boost::cobalt::operator !=(const unique_handle & h,std::nullptr_t)
```

Результат определяет оператор != для левого операнда h.handle_ и правого операнда nullptr.

AST · строки 124–124

```
124 Возвращает h.handle_ != nullptr
```

<a id="sym-1627309"></a>

## boost::cobalt::unique_handle::deleter_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 129 · function

```
void boost::cobalt::unique_handle::deleter_::operator ()(T * p)
```

AST · строки 129–132

```
131 Вызывает std::coroutine_handle<T>::from_promise(*p).destroy()
```

<a id="sym-1627310"></a>

## boost::cobalt::unique_handle::get_handle_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 135 · function

```
std::coroutine_handle<T> boost::cobalt::unique_handle::get_handle_() const
```

AST · строки 135–138

```
137 Возвращает std::coroutine_handle<T>::from_promise(*handle_)
```

<a id="sym-1627311"></a>

## boost::cobalt::unique_handle::unique_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 149 · prototype

```
boost::cobalt::unique_handle::unique_handle()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627312"></a>

## boost::cobalt::unique_handle::unique_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 150 · function

```
boost::cobalt::unique_handle::unique_handle(std::nullptr_t)
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-1627313"></a>

## boost::cobalt::unique_handle::unique_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 152 · function

```
boost::cobalt::unique_handle::unique_handle(void * handle,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 152–153

```
153 Инициализирует — : handle_(handle), loc_(loc)
153 Пустое тело функции.
```

<a id="sym-1627314"></a>

## boost::cobalt::unique_handle::unique_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 155 · function

```
boost::cobalt::unique_handle::unique_handle(void * handle)
```

AST · строки 155–155

```
155 Инициализирует — : handle_(handle)
155 Пустое тело функции.
```

<a id="sym-1627315"></a>

## boost::cobalt::unique_handle::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 157 · function

```
std::coroutine_handle<void> boost::cobalt::unique_handle::release()
```

AST · строки 157–160

```
159 Возвращает std::coroutine_handle<void>::from_address(handle_.release())
```

<a id="sym-1627316"></a>

## boost::cobalt::unique_handle::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 161 · function

```
void * boost::cobalt::unique_handle::address() const
```

AST · строки 161–161

```
161 Возвращает get_handle_().address()
```

<a id="sym-1627317"></a>

## boost::cobalt::unique_handle::from_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 163 · function

```
unique_handle<void> boost::cobalt::unique_handle::from_address(void * a,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 163–171

```
167 Объявляет — unique_handle res;
168 Записывает в res.loc_ значение loc
169 Вызывает res.handle_.reset(std::coroutine_handle<void>::from_address(a).address())
170 Возвращает res
```

<a id="sym-1627318"></a>

## boost::cobalt::unique_handle::from_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 173 · function

```
unique_handle<void> boost::cobalt::unique_handle::from_address(void * a)
```

AST · строки 173–179

```
176 Объявляет — unique_handle res;
177 Вызывает res.handle_.reset(std::coroutine_handle<void>::from_address(a).address())
178 Возвращает res
```

<a id="sym-1627319"></a>

## boost::cobalt::unique_handle::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 182 · function

```
boost::cobalt::unique_handle::operator bool() const
```

Границы Ctags · строки 182–182

```
182 Возвращает static_cast<bool>(handle_)
```

<a id="sym-1627320"></a>

## boost::cobalt::unique_handle::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 183 · function

```
bool boost::cobalt::unique_handle::done() const
```

AST · строки 183–183

```
183 Возвращает get_handle_().done()
```

<a id="sym-1627321"></a>

## boost::cobalt::unique_handle::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 185 · function

```
void boost::cobalt::unique_handle::operator ()() const
```

AST · строки 185–191

```
187 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
188   Вызывает BOOST_ASIO_HANDLER_LOCATION((loc_.file_name(), loc_.line(), loc_.function_name()))
190 Вызывает resume()
```

<a id="sym-1627322"></a>

## boost::cobalt::unique_handle::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 192 · function

```
void boost::cobalt::unique_handle::resume() const
```

AST · строки 192–192

```
192 Вызывает get_handle_().resume()
```

<a id="sym-1627323"></a>

## boost::cobalt::unique_handle::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 194 · function

```
void boost::cobalt::unique_handle::operator ()()
```

AST · строки 194–200

```
196 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
197   Вызывает BOOST_ASIO_HANDLER_LOCATION((loc_.file_name(), loc_.line(), loc_.function_name()))
199 Вызывает release().resume()
```

<a id="sym-1627324"></a>

## boost::cobalt::unique_handle::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 201 · function

```
void boost::cobalt::unique_handle::resume()
```

AST · строки 201–201

```
201 Вызывает release().resume()
```

<a id="sym-1627325"></a>

## boost::cobalt::unique_handle::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 203 · function

```
void boost::cobalt::unique_handle::destroy()
```

Передаёт управление handle_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 203–203

```
203 Вызывает handle_.reset()
```

<a id="sym-1627326"></a>

## boost::cobalt::unique_handle::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 205 · function

```
void * boost::cobalt::unique_handle::get()
```

Возвращает результат handle_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает handle_.get()
```

<a id="sym-1627327"></a>

## boost::cobalt::unique_handle::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 206 · function

```
const void * boost::cobalt::unique_handle::get() const
```

Возвращает результат handle_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает handle_.get()
```

<a id="sym-1627328"></a>

## boost::cobalt::unique_handle::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 209 · function

```
void boost::cobalt::unique_handle::reset(void * handle=nullptr,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 209–214

```
212 Записывает в loc_ значение loc
213 Вызывает handle_.reset(handle)
```

<a id="sym-1627329"></a>

## boost::cobalt::unique_handle::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 216 · function

```
void boost::cobalt::unique_handle::reset(void * handle=nullptr)
```

Передаёт управление handle_.reset с аргументами handle. Сам вызов записан как отдельная инструкция.

AST · строки 216–216

```
216 Вызывает handle_.reset(handle)
```

<a id="sym-1627330"></a>

## boost::cobalt::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 220 · function

```
auto boost::cobalt::operator ==(const unique_handle & h,std::nullptr_t)
```

Результат определяет оператор == для левого операнда h.handle_ и правого операнда nullptr.

AST · строки 220–220

```
220 Возвращает h.handle_ == nullptr
```

<a id="sym-1627331"></a>

## boost::cobalt::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 222 · function

```
auto boost::cobalt::operator !=(const unique_handle & h,std::nullptr_t)
```

Результат определяет оператор != для левого операнда h.handle_ и правого операнда nullptr.

AST · строки 222–222

```
222 Возвращает h.handle_ != nullptr
```

<a id="sym-1627332"></a>

## boost::cobalt::unique_handle::deleter_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 226 · function

```
void boost::cobalt::unique_handle::deleter_::operator ()(void * p)
```

AST · строки 226–229

```
228 Вызывает std::coroutine_handle<void>::from_address(p).destroy()
```

<a id="sym-1627333"></a>

## boost::cobalt::unique_handle::get_handle_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 232 · function

```
std::coroutine_handle<void> boost::cobalt::unique_handle::get_handle_() const
```

AST · строки 232–235

```
234 Возвращает std::coroutine_handle<void>::from_address(handle_.get())
```

<a id="sym-1627334"></a>

## boost::cobalt::unique_handle::unique_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 246 · prototype

```
boost::cobalt::unique_handle::unique_handle()
```

Явное объявление · строки 246–246

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627335"></a>

## boost::cobalt::unique_handle::unique_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 247 · function

```
boost::cobalt::unique_handle::unique_handle(std::nullptr_t)
```

AST · строки 247–247

```
247 Пустое тело функции.
```

<a id="sym-1627336"></a>

## boost::cobalt::unique_handle::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 249 · function

```
std::coroutine_handle<void> boost::cobalt::unique_handle::release()
```

Возвращает результат std::noop_coroutine без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает std::noop_coroutine()
```

<a id="sym-1627337"></a>

## boost::cobalt::unique_handle::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 253 · function

```
void * boost::cobalt::unique_handle::address() const
```

AST · строки 253–253

```
253 Возвращает std::noop_coroutine().address()
```

<a id="sym-1627338"></a>

## boost::cobalt::unique_handle::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 254 · function

```
bool boost::cobalt::unique_handle::done() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 254–254

```
254 Возвращает true
```

<a id="sym-1627339"></a>

## boost::cobalt::unique_handle::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 255 · function

```
void boost::cobalt::unique_handle::operator ()() const
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-1627340"></a>

## boost::cobalt::unique_handle::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 256 · function

```
void boost::cobalt::unique_handle::resume() const
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1627341"></a>

## boost::cobalt::unique_handle::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 257 · function

```
void boost::cobalt::unique_handle::destroy()
```

AST · строки 257–257

```
257 Пустое тело функции.
```

<a id="sym-1627342"></a>

## boost::cobalt::unique_handle::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 258 · function

```
boost::cobalt::unique_handle::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 258–258

```
258 Возвращает true
```

<a id="sym-1627343"></a>

## boost::cobalt::unique_handle::executor_type::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 263 · function

```
void boost::cobalt::unique_handle::executor_type::execute(Fn &&) const
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-1627344"></a>

## boost::cobalt::unique_handle::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 266 · function

```
executor_type boost::cobalt::unique_handle::get_executor() const
```

AST · строки 266–266

```
266 Возвращает {}
```

<a id="sym-1627345"></a>

## boost::cobalt::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 269 · function

```
auto boost::cobalt::operator ==(const unique_handle &,std::nullptr_t)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 269–269

```
269 Возвращает false
```

<a id="sym-1627346"></a>

## boost::cobalt::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 271 · function

```
auto boost::cobalt::operator !=(const unique_handle &,std::nullptr_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 271–271

```
271 Возвращает true
```

<a id="sym-1627347"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 287 · function

```
Associator<Promise,DefaultCandidate>::type boost::asio::associator::get(const boost::cobalt::unique_handle<Promise> & h)
```

AST · строки 287–290

```
289 Возвращает Associator<Promise, DefaultCandidate>::get(*h)
```

<a id="sym-1627348"></a>

## boost::asio::associator::BOOST_ASIO_AUTO_RETURN_TYPE_PREFIX2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/unique_handle.hpp, строка 292 · function

```
boost::asio::associator::BOOST_ASIO_AUTO_RETURN_TYPE_PREFIX2(typename Associator<Handler,DefaultCandidate>::type)
```

Границы Ctags · строки 292–300

```
299 Возвращает Associator<Promise, DefaultCandidate>::get(*h, c)
```

<a id="sym-1627349"></a>

## boost::cobalt::wait_group::wait_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 17 · prototype

```
boost::cobalt::wait_group::wait_group(asio::cancellation_type normal_cancel=asio::cancellation_type::none,asio::cancellation_type exception_cancel=asio::cancellation_type::all)
```

[Разбор связанной реализации](symbols-1628.md#sym-1627358)

<a id="sym-1627350"></a>

## boost::cobalt::wait_group::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 21 · prototype

```
void boost::cobalt::wait_group::push_back(promise<void> p)
```

[Разбор связанной реализации](symbols-1628.md#sym-1627363)

Комментарий исходника

```
insert a task into the group
```

<a id="sym-1627351"></a>

## boost::cobalt::wait_group::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 24 · prototype

```
std::size_t boost::cobalt::wait_group::size() const
```

[Разбор связанной реализации](symbols-1628.md#sym-1627359)

Комментарий исходника

```
the number of tasks in the group
```

<a id="sym-1627352"></a>

## boost::cobalt::wait_group::reap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 26 · prototype

```
std::size_t boost::cobalt::wait_group::reap()
```

[Разбор связанной реализации](symbols-1628.md#sym-1627360)

Комментарий исходника

```
remove completed tasks without waiting (i.e. zombie tasks)
```

<a id="sym-1627353"></a>

## boost::cobalt::wait_group::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 28 · prototype

```
void boost::cobalt::wait_group::cancel(asio::cancellation_type ct=asio::cancellation_type::all)
```

[Разбор связанной реализации](symbols-1628.md#sym-1627362)

Комментарий исходника

```
cancel all tasks
```

<a id="sym-1627354"></a>

## boost::cobalt::wait_group::wait_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 45 · function

```
detail::race_wrapper boost::cobalt::wait_group::wait_one()
```

Возвращает результат detail::race_wrapper с аргументами waitables_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает detail::race_wrapper(waitables_)
```

<a id="sym-1627355"></a>

## boost::cobalt::wait_group::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 50 · function

```
detail::gather_wrapper boost::cobalt::wait_group::wait()
```

Возвращает результат detail::gather_wrapper с аргументами waitables_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–54

```
52 Возвращает detail::gather_wrapper(waitables_)
```

<a id="sym-1627356"></a>

## boost::cobalt::wait_group::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 55 · function

```
detail::gather_wrapper::awaitable_type boost::cobalt::wait_group::operator co_await()
```

AST с фрагментами · строки 55–58

```
57 Возвращает detail::gather_wrapper(waitables_).operator co_await()
```

<a id="sym-1627357"></a>

## boost::cobalt::wait_group::await_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 60 · function

```
detail::gather_wrapper boost::cobalt::wait_group::await_exit(std::exception_ptr ep)
```

AST · строки 60–67

```
62 Объявляет — auto ct = ep ? ct_except_ : ct_normal_;
63 Если (ct != asio::cancellation_type::none)
64   Перебор — for (auto & w : waitables_)
65     Вызывает w.cancel(ct)
66 Возвращает detail::gather_wrapper(waitables_)
```

<a id="sym-1627358"></a>

## boost::cobalt::wait_group::wait_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 77 · function

```
boost::cobalt::wait_group::wait_group(asio::cancellation_type normal_cancel,asio::cancellation_type exception_cancel)
```

AST · строки 77–80

```
80 Инициализирует — : ct_normal_(normal_cancel), ct_except_(exception_cancel)
80 Пустое тело функции.
```

<a id="sym-1627359"></a>

## boost::cobalt::wait_group::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 83 · function

```
std::size_t boost::cobalt::wait_group::size() const
```

Возвращает результат waitables_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает waitables_.size()
```

<a id="sym-1627360"></a>

## boost::cobalt::wait_group::reap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 86 · function

```
std::size_t boost::cobalt::wait_group::reap()
```

AST · строки 86–89

```
88 Возвращает erase_if(waitables_, [](promise<void> & p) { return p.ready() && p;})
```

<a id="sym-1627361"></a>

## boost::cobalt::wait_group::reap::__anon88c20ae50102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 88 · function

```
boost::cobalt::wait_group::reap::__anon88c20ae50102(promise<void> & p)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Возвращает p.ready() && p
```

<a id="sym-1627362"></a>

## boost::cobalt::wait_group::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 92 · function

```
void boost::cobalt::wait_group::cancel(asio::cancellation_type ct)
```

AST · строки 92–96

```
94 Перебор — for (auto & w : waitables_)
95   Вызывает w.cancel(ct)
```

<a id="sym-1627363"></a>

## boost::cobalt::wait_group::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/wait_group.hpp, строка 99 · function

```
void boost::cobalt::wait_group::push_back(promise<void> p)
```

AST · строки 99–99

```
99 Вызывает waitables_.push_back(std::move(p))
```

<a id="sym-1627364"></a>

## boost::cobalt::detail::invoke_await_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/with.hpp, строка 25 · function

```
auto boost::cobalt::detail::invoke_await_exit(T && t,std::exception_ptr & e)
```

AST · строки 25–28

```
27 Возвращает std::forward<T>(t).await_exit(e)
```

<a id="sym-1627365"></a>

## boost::cobalt::with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/with.hpp, строка 40 · function

```
detail::with_impl<void> boost::cobalt::with(Arg arg,Func func,Teardown teardown)
```

AST · строки 40–69

```
43 Объявляет — std::exception_ptr e;
44 Ветка препроцессора — #if defined(BOOST_NO_EXCEPTIONS)
45   Операция — co_await std::move(func)(arg)
46   Операция — co_await std::move(teardown)(arg, e)
47   Ветка препроцессора — #else
48     Защищённый блок — try
50       Операция — co_await std::move(func)(arg)
52       Обработчик исключения — catch (...)
54         Записывает в e значение std::current_exception()
57     Защищённый блок — try
59       Операция — co_await std::move(teardown)(std::move(arg), e)
61       Обработчик исключения — catch (...)
63         Если (!e)
64           Записывает в e значение std::current_exception()
66     Если (e)
67       Вызывает std::rethrow_exception(e)
```

<a id="sym-1627366"></a>

## boost::cobalt::with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/with.hpp, строка 82 · function

```
detail::with_impl<void> boost::cobalt::with(Arg arg,Func func,Teardown teardown)
```

AST · строки 82–110

```
84 Объявляет — std::exception_ptr e;
85 Ветка препроцессора — #if defined(BOOST_NO_EXCEPTIONS)
86   Вызывает std::move(func)(arg)
87   Операция — co_await std::move(teardown)(arg, e)
88   Ветка препроцессора — #else
89     Защищённый блок — try
91       Вызывает std::move(func)(arg)
93       Обработчик исключения — catch (...)
95         Записывает в e значение std::current_exception()
98     Защищённый блок — try
100       Операция — co_await std::move(teardown)(arg, e)
102       Обработчик исключения — catch (...)
104         Если (!e)
105           Записывает в e значение std::current_exception()
107     Если (e)
108       Вызывает std::rethrow_exception(e)
```

<a id="sym-1627367"></a>

## boost::cobalt::with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/with.hpp, строка 120 · function

```
detail::with_impl<detail::co_await_result_t<decltype(std::move (func)(arg)) >> boost::cobalt::with(Arg arg,Func func,Teardown teardown)
```

AST · строки 120–152

```
123 Объявляет — std::exception_ptr e;
124 Объявляет — std::optional<detail::co_await_result_t<decltype(std::move(func)(arg))>> res;
126 Ветка препроцессора — #if defined(BOOST_NO_EXCEPTIONS)
127   Записывает в res значение co_await std::move(func)(arg)
128   Операция — co_await std::move(teardown)(std::move(arg), e)
129   Ветка препроцессора — #else
130     Защищённый блок — try
132       Записывает в res значение co_await std::move(func)(arg)
134       Обработчик исключения — catch (...)
136         Записывает в e значение std::current_exception()
139     Защищённый блок — try
141       Операция — co_await std::move(teardown)(std::move(arg), e)
143       Обработчик исключения — catch (...)
145         Если (!e)
146           Записывает в e значение std::current_exception()
148     Если (e)
149       Вызывает std::rethrow_exception(e)
151 Завершает корутину — co_return std::move(res);
```

<a id="sym-1627368"></a>

## boost::cobalt::with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/with.hpp, строка 165 · function

```
detail::with_impl<decltype(std::move (func)(arg)) > boost::cobalt::with(Arg arg,Func func,Teardown teardown)
```

AST · строки 165–196

```
167 Объявляет — std::exception_ptr e;
168 Объявляет — std::optional<decltype(std::move(func)(arg))> res;
170 Ветка препроцессора — #if defined(BOOST_NO_EXCEPTIONS)
171   Записывает в res значение std::move(func)(arg)
172   Операция — co_await std::move(teardown)(arg, e)
173   Ветка препроцессора — #else
174     Защищённый блок — try
176       Записывает в res значение std::move(func)(arg)
178       Обработчик исключения — catch (...)
180         Записывает в e значение std::current_exception()
183     Защищённый блок — try
185       Операция — co_await std::move(teardown)(arg, e)
187       Обработчик исключения — catch (...)
189         Если (!e)
190           Записывает в e значение std::current_exception()
192     Если (e)
193       Вызывает std::rethrow_exception(e)
195 Завершает корутину — co_return std::move(res);
```

<a id="sym-1627369"></a>

## boost::cobalt::with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/with.hpp, строка 205 · function

```
auto boost::cobalt::with(Arg && arg,Func && func)
```

AST · строки 205–208

```
207 Возвращает with(std::forward<Arg>(arg), std::forward<Func>(func), &detail::invoke_await_exit<Arg>)
```

<a id="sym-1627370"></a>

## boost::compat::detail::bind_back_::bind_back_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/bind_back.hpp, строка 45 · function

```
boost::compat::detail::bind_back_::bind_back_(F2 && f2,A2 &&...a2)
```

AST · строки 45–45

```
45 Инициализирует — : f_( std::forward<F2>(f2) ), a_( std::forward<A2>(a2)... )
45 Пустое тело функции.
```

<a id="sym-1627371"></a>

## boost::compat::bind_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/bind_back.hpp, строка 64 · function

```
detail::bind_back_<decay_t<F>,decay_t<A>...> boost::compat::bind_back(F && f,A &&...a)
```

AST · строки 64–67

```
66 Возвращает { std::forward<F>(f), std::forward<A>(a)... }
```

<a id="sym-1627372"></a>

## boost::compat::detail::bind_front_::bind_front_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/bind_front.hpp, строка 45 · function

```
boost::compat::detail::bind_front_::bind_front_(F2 && f2,A2 &&...a2)
```

AST · строки 45–45

```
45 Инициализирует — : f_( std::forward<F2>(f2) ), a_( std::forward<A2>(a2)... )
45 Пустое тело функции.
```

<a id="sym-1627373"></a>

## boost::compat::bind_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/bind_front.hpp, строка 64 · function

```
detail::bind_front_<decay_t<F>,decay_t<A>...> boost::compat::bind_front(F && f,A &&...a)
```

AST · строки 64–67

```
66 Возвращает { std::forward<F>(f), std::forward<A>(a)... }
```

<a id="sym-1627374"></a>

## boost::compat::detail::throw_system_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/detail/throw_system_error.hpp, строка 16 · function

```
BOOST_NORETURN BOOST_NOINLINE void boost::compat::detail::throw_system_error(std::errc e,boost::source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 16–19

```
18 Вызывает boost::throw_exception( std::system_error( std::make_error_code( e ) ), loc )
```

<a id="sym-1627375"></a>

## boost::compat::nontype_t::nontype_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 28 · prototype

```
boost::compat::nontype_t::nontype_t()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627376"></a>

## boost::compat::detail::invoke_function_holder::invoke_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 43 · function

```
R boost::compat::detail::invoke_function_holder::invoke_function(thunk_storage<NoEx> s,Args &&...args)
```

AST · строки 43–46

```
44 Объявляет — auto f = reinterpret_cast<Fp>(s.pfn_);
45 Возвращает compat::invoke_r<R>(f, std::forward<Args>(args)...)
```

<a id="sym-1627377"></a>

## boost::compat::detail::invoke_object_holder::invoke_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 51 · function

```
R boost::compat::detail::invoke_object_holder::invoke_object(thunk_storage<NoEx> s,Args &&...args)
```

AST · строки 51–55

```
52 Операция — using T = remove_reference_t<F>;
53 Операция — using cv_T = conditional_t<Const, add_const_t<T>, T>;
54 Возвращает compat::invoke_r<R>(*static_cast<cv_T*>(s.pobj_), std::forward<Args>(args)...)
```

<a id="sym-1627378"></a>

## boost::compat::detail::invoke_mem_fn_holder::invoke_mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 62 · function

```
R boost::compat::detail::invoke_mem_fn_holder::invoke_mem_fn(thunk_storage<NoEx>,Args &&...args)
```

AST · строки 62–64

```
63 Возвращает compat::invoke_r<R>(f, std::forward<Args>(args)...)
```

<a id="sym-1627379"></a>

## boost::compat::detail::invoke_target_mem_fn_holder::invoke_mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 69 · function

```
R boost::compat::detail::invoke_target_mem_fn_holder::invoke_mem_fn(thunk_storage<NoEx> s,Args &&...args)
```

AST · строки 69–73

```
70 Операция — using T = remove_reference_t<U>;
71 Операция — using cv_T = conditional_t<Const, add_const_t<T>, T>;
72 Возвращает compat::invoke_r<R>(f, *static_cast<cv_T*>(s.pobj_), std::forward<Args>(args)...)
```

<a id="sym-1627380"></a>

## boost::compat::detail::invoke_ptr_mem_fn_holder::invoke_mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 78 · function

```
R boost::compat::detail::invoke_ptr_mem_fn_holder::invoke_mem_fn(thunk_storage<NoEx> s,Args &&...args)
```

AST · строки 78–81

```
79 Операция — using cv_T = conditional_t<Const, add_const_t<T>, T>;
80 Возвращает compat::invoke_r<R>(f, static_cast<cv_T*>(s.pobj_), std::forward<Args>(args)...)
```

<a id="sym-1627381"></a>

## boost::compat::detail::function_ref_base::function_ref_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 98 · function

```
boost::compat::detail::function_ref_base::function_ref_base(fp_tag,F * fn)
```

AST · строки 98–101

```
99 Инициализирует — : thunk_{}, invoke_(&invoke_function_holder<NoEx, F*, R, Args...>::invoke_function)
100 Записывает в thunk_.pfn_ значение reinterpret_cast<decltype(thunk_.pfn_)>(fn)
```

<a id="sym-1627382"></a>

## boost::compat::detail::function_ref_base::function_ref_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 104 · function

```
boost::compat::detail::function_ref_base::function_ref_base(obj_tag,F && fn)
```

AST · строки 104–107

```
105 Инициализирует — : thunk_{}, invoke_(&invoke_object_holder<Const, NoEx, F, R, Args...>::invoke_object)
106 Записывает в thunk_.pobj_ значение const_cast<void*>(static_cast<void const*>(std::addressof(fn)))
```

<a id="sym-1627383"></a>

## boost::compat::detail::function_ref_base::function_ref_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 112 · function

```
boost::compat::detail::function_ref_base::function_ref_base(mem_fn_tag,nontype_t<f>)
```

AST · строки 112–115

```
113 Инициализирует — : thunk_{}, invoke_(&invoke_mem_fn_holder<F{f}, Const, NoEx, R, Args...>::invoke_mem_fn)
114 Записывает в thunk_.pobj_ значение nullptr
```

<a id="sym-1627384"></a>

## boost::compat::detail::function_ref_base::function_ref_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 118 · function

```
boost::compat::detail::function_ref_base::function_ref_base(mem_fn_tag,nontype_t<f>,U && obj)
```

AST · строки 118–121

```
119 Инициализирует — : thunk_{}, invoke_(&invoke_target_mem_fn_holder<F{f}, U, Const, NoEx, R, Args...>::invoke_mem_fn)
120 Записывает в thunk_.pobj_ значение const_cast<void*>(static_cast<void const*>(std::addressof(obj)))
```

<a id="sym-1627385"></a>

## boost::compat::detail::function_ref_base::function_ref_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 124 · function

```
boost::compat::detail::function_ref_base::function_ref_base(mem_fn_tag,nontype_t<f>,T * obj)
```

AST · строки 124–127

```
125 Инициализирует — : thunk_{}, invoke_(&invoke_ptr_mem_fn_holder<F{f}, T, Const, NoEx, R, Args...>::invoke_mem_fn)
126 Записывает в thunk_.pobj_ значение const_cast<void*>(static_cast<void const*>(obj))
```

<a id="sym-1627386"></a>

## boost::compat::detail::function_ref_base::function_ref_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 131 · prototype

```
boost::compat::detail::function_ref_base::function_ref_base(const function_ref_base &)
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627387"></a>

## boost::compat::detail::function_ref_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 132 · prototype

```
function_ref_base & boost::compat::detail::function_ref_base::operator =(const function_ref_base &)
```

Явное объявление · строки 132–132

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1627388"></a>

## boost::compat::detail::function_ref_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 134 · function

```
R boost::compat::detail::function_ref_base::operator ()(Args...args) const
```

AST · строки 134–134

```
134 Возвращает this->invoke_(thunk_, std::forward<Args>(args)...)
```

<a id="sym-1627389"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 152 · function

```
boost::compat::function_ref::function_ref(F * fn)
```

AST · строки 152–152

```
152 Инициализирует — : base_type(fp_tag{}, fn)
152 Пустое тело функции.
```

<a id="sym-1627390"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 158 · function

```
boost::compat::function_ref::function_ref(F && fn)
```

AST · строки 158–158

```
158 Инициализирует — : base_type(obj_tag{}, fn)
158 Пустое тело функции.
```

<a id="sym-1627391"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 163 · function

```
boost::compat::function_ref::function_ref(nontype_t<f> x)
```

AST · строки 163–163

```
163 Инициализирует — : base_type(mem_fn_tag{}, x)
163 Пустое тело функции.
```

<a id="sym-1627392"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 167 · function

```
boost::compat::function_ref::function_ref(nontype_t<f> x,U && obj)
```

AST · строки 167–167

```
167 Инициализирует — : base_type(mem_fn_tag{}, x, std::forward<U>(obj))
167 Пустое тело функции.
```

<a id="sym-1627393"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 170 · function

```
boost::compat::function_ref::function_ref(nontype_t<f> x,T * obj)
```

AST · строки 170–170

```
170 Инициализирует — : base_type(mem_fn_tag{}, x, obj)
170 Пустое тело функции.
```

<a id="sym-1627394"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 174 · prototype

```
boost::compat::function_ref::function_ref(const function_ref &)
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627395"></a>

## boost::compat::function_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 175 · prototype

```
function_ref & boost::compat::function_ref::operator =(const function_ref &)
```

Явное объявление · строки 175–175

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1627396"></a>

## boost::compat::function_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 178 · prototype

```
function_ref & boost::compat::function_ref::operator =(T)
```

Явное объявление · строки 178–178

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1627397"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 194 · function

```
boost::compat::function_ref::function_ref(F * fn)
```

AST · строки 194–194

```
194 Инициализирует — : base_type(fp_tag{}, fn)
194 Пустое тело функции.
```

<a id="sym-1627398"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 200 · function

```
boost::compat::function_ref::function_ref(F && fn)
```

AST · строки 200–200

```
200 Инициализирует — : base_type(obj_tag{}, fn)
200 Пустое тело функции.
```

<a id="sym-1627399"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 205 · function

```
boost::compat::function_ref::function_ref(nontype_t<f> x)
```

AST · строки 205–205

```
205 Инициализирует — : base_type(mem_fn_tag{}, x)
205 Пустое тело функции.
```

<a id="sym-1627400"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 209 · function

```
boost::compat::function_ref::function_ref(nontype_t<f> x,U && obj)
```

AST · строки 209–209

```
209 Инициализирует — : base_type(mem_fn_tag{}, x, std::forward<U>(obj))
209 Пустое тело функции.
```

<a id="sym-1627401"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 212 · function

```
boost::compat::function_ref::function_ref(nontype_t<f> x,T const * obj)
```

AST · строки 212–212

```
212 Инициализирует — : base_type(mem_fn_tag{}, x, obj)
212 Пустое тело функции.
```

<a id="sym-1627402"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 216 · prototype

```
boost::compat::function_ref::function_ref(const function_ref &)
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627403"></a>

## boost::compat::function_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 217 · prototype

```
function_ref & boost::compat::function_ref::operator =(const function_ref &)
```

Явное объявление · строки 217–217

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1627404"></a>

## boost::compat::function_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 220 · prototype

```
function_ref & boost::compat::function_ref::operator =(T)
```

Явное объявление · строки 220–220

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1627405"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 238 · function

```
boost::compat::function_ref::function_ref(F * fn)
```

AST · строки 238–238

```
238 Инициализирует — : base_type(fp_tag{}, fn)
238 Пустое тело функции.
```

<a id="sym-1627406"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 244 · function

```
boost::compat::function_ref::function_ref(F && fn)
```

AST · строки 244–244

```
244 Инициализирует — : base_type(obj_tag{}, fn)
244 Пустое тело функции.
```

<a id="sym-1627407"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 249 · function

```
boost::compat::function_ref::function_ref(nontype_t<f> x)
```

AST · строки 249–249

```
249 Инициализирует — : base_type(mem_fn_tag{}, x)
249 Пустое тело функции.
```

<a id="sym-1627408"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 253 · function

```
boost::compat::function_ref::function_ref(nontype_t<f> x,U && obj)
```

AST · строки 253–253

```
253 Инициализирует — : base_type(mem_fn_tag{}, x, std::forward<U>(obj))
253 Пустое тело функции.
```

<a id="sym-1627409"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 256 · function

```
boost::compat::function_ref::function_ref(nontype_t<f> x,T * obj)
```

AST · строки 256–256

```
256 Инициализирует — : base_type(mem_fn_tag{}, x, obj)
256 Пустое тело функции.
```

<a id="sym-1627410"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 260 · prototype

```
boost::compat::function_ref::function_ref(const function_ref &)
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627411"></a>

## boost::compat::function_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 261 · prototype

```
function_ref & boost::compat::function_ref::operator =(const function_ref &)
```

Явное объявление · строки 261–261

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1627412"></a>

## boost::compat::function_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 264 · prototype

```
function_ref & boost::compat::function_ref::operator =(T)
```

Явное объявление · строки 264–264

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1627413"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 280 · function

```
boost::compat::function_ref::function_ref(F * fn)
```

AST · строки 280–280

```
280 Инициализирует — : base_type(fp_tag{}, fn)
280 Пустое тело функции.
```

<a id="sym-1627414"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 286 · function

```
boost::compat::function_ref::function_ref(F && fn)
```

AST · строки 286–286

```
286 Инициализирует — : base_type(obj_tag{}, fn)
286 Пустое тело функции.
```

<a id="sym-1627415"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 291 · function

```
boost::compat::function_ref::function_ref(nontype_t<f> x)
```

AST · строки 291–291

```
291 Инициализирует — : base_type(mem_fn_tag{}, x)
291 Пустое тело функции.
```

<a id="sym-1627416"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 295 · function

```
boost::compat::function_ref::function_ref(nontype_t<f> x,U && obj)
```

AST · строки 295–295

```
295 Инициализирует — : base_type(mem_fn_tag{}, x, std::forward<U>(obj))
295 Пустое тело функции.
```

<a id="sym-1627417"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 298 · function

```
boost::compat::function_ref::function_ref(nontype_t<f> x,T const * obj)
```

AST · строки 298–298

```
298 Инициализирует — : base_type(mem_fn_tag{}, x, obj)
298 Пустое тело функции.
```

<a id="sym-1627418"></a>

## boost::compat::function_ref::function_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 302 · prototype

```
boost::compat::function_ref::function_ref(const function_ref &)
```

Явное объявление · строки 302–302

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627419"></a>

## boost::compat::function_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 303 · prototype

```
function_ref & boost::compat::function_ref::operator =(const function_ref &)
```

Явное объявление · строки 303–303

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1627420"></a>

## boost::compat::function_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/function_ref.hpp, строка 306 · prototype

```
function_ref & boost::compat::function_ref::operator =(T)
```

Явное объявление · строки 306–306

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1627421"></a>

## boost::compat::invoke_r

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/invoke.hpp, строка 68 · function

```
R boost::compat::invoke_r(F && f,A &&...a)
```

AST · строки 68–72

```
71 Возвращает static_cast<R>( compat::invoke( std::forward<F>(f), std::forward<A>(a)... ) )
```

<a id="sym-1627422"></a>

## boost::compat::invoke_r

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/invoke.hpp, строка 76 · function

```
R boost::compat::invoke_r(F && f,A &&...a)
```

AST · строки 76–80

```
79 Возвращает compat::invoke( std::forward<F>(f), std::forward<A>(a)... )
```

<a id="sym-1627423"></a>

## boost::compat::latch::latch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/latch.hpp, строка 27 · function

```
boost::compat::latch::latch(std::ptrdiff_t expected)
```

AST · строки 27–30

```
27 Инициализирует — : n_{expected}, m_{}, cv_{}
28 Вызывает BOOST_ASSERT(n_ >= 0)
29 Вызывает BOOST_ASSERT(n_ <= max())
```

<a id="sym-1627424"></a>

## boost::compat::latch::latch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/latch.hpp, строка 32 · prototype

```
boost::compat::latch::latch(latch const &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1627425"></a>

## boost::compat::latch::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/latch.hpp, строка 33 · prototype

```
latch & boost::compat::latch::operator =(latch const &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1627426"></a>

## boost::compat::latch::~latch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/latch.hpp, строка 35 · prototype

```
boost::compat::latch::~latch()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627427"></a>

## boost::compat::latch::count_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/latch.hpp, строка 37 · function

```
void boost::compat::latch::count_down(std::ptrdiff_t n=1)
```

AST · строки 37–40

```
38 Объявляет — std::unique_lock<std::mutex> lk(m_);
39 Вызывает count_down_and_notify(lk, n)
```

<a id="sym-1627428"></a>

## boost::compat::latch::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/latch.hpp, строка 42 · function

```
bool boost::compat::latch::try_wait() const
```

AST · строки 42–45

```
43 Объявляет — std::unique_lock<std::mutex> lk(m_);
44 Возвращает is_ready()
```

<a id="sym-1627429"></a>

## boost::compat::latch::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/latch.hpp, строка 47 · function

```
void boost::compat::latch::wait() const
```

AST · строки 47–50

```
48 Объявляет — std::unique_lock<std::mutex> lk(m_);
49 Вызывает wait_impl(lk)
```

<a id="sym-1627430"></a>

## boost::compat::latch::arrive_and_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/latch.hpp, строка 52 · function

```
void boost::compat::latch::arrive_and_wait(std::ptrdiff_t n=1)
```

AST · строки 52–58

```
53 Объявляет — std::unique_lock<std::mutex> lk(m_);
54 Объявляет — bool should_wait = count_down_and_notify(lk, n);
55 Если (should_wait)
56   Вызывает wait_impl(lk)
```

<a id="sym-1627431"></a>

## boost::compat::latch::max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/latch.hpp, строка 60 · function

```
std::ptrdiff_t boost::compat::latch::max()
```

AST · строки 60–60

```
60 Возвращает PTRDIFF_MAX
```

<a id="sym-1627432"></a>

## boost::compat::latch::is_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/latch.hpp, строка 63 · function

```
bool boost::compat::latch::is_ready() const
```

Результат определяет оператор == для левого операнда n_ и правого операнда 0.

AST · строки 63–63

```
63 Возвращает n_ == 0
```

<a id="sym-1627433"></a>

## boost::compat::latch::count_down_and_notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/latch.hpp, строка 65 · function

```
bool boost::compat::latch::count_down_and_notify(std::unique_lock<std::mutex> & lk,std::ptrdiff_t n)
```

AST · строки 65–76

```
67 Вызывает BOOST_ASSERT(n <= n_)
68 Обновляет n_ операцией -= с n
69 Если (n_ == 0)
70   Вызывает lk.unlock()
71   Вызывает cv_.notify_all()
72   Возвращает false
75 Возвращает true
```

<a id="sym-1627434"></a>

## boost::compat::latch::wait_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/latch.hpp, строка 78 · function

```
void boost::compat::latch::wait_impl(std::unique_lock<std::mutex> & lk) const
```

AST · строки 78–80

```
79 Вызывает cv_.wait(lk, [this] { return this->is_ready(); })
```

<a id="sym-1627435"></a>

## boost::compat::latch::wait_impl::__anon57ef40bf0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/latch.hpp, строка 79 · function

```
boost::compat::latch::wait_impl::__anon57ef40bf0102
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [this]
79 Возвращает this->is_ready()
```

<a id="sym-1627436"></a>

## boost::compat::mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/mem_fn.hpp, строка 64 · function

```
auto boost::compat::mem_fn(M T::* pm)
```

AST · строки 64–67

```
66 Возвращает detail::_mfn<M, T>{ pm }
```

<a id="sym-1627437"></a>

## boost::compat::mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/mem_fn.hpp, строка 70 · function

```
auto boost::compat::mem_fn(M T::* pm)
```

AST · строки 70–73

```
72 Возвращает detail::_md<M, T>{ pm }
```

<a id="sym-1627438"></a>

## boost::compat::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 21 · prototype

```
void boost::compat::swap(shared_lock<Mutex> & x,shared_lock<Mutex> & y)
```

[Разбор связанной реализации](symbols-1628.md#sym-1627457)

<a id="sym-1627439"></a>

## boost::compat::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 32 · prototype

```
boost::compat::shared_lock::shared_lock()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1627440"></a>

## boost::compat::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 34 · function

```
boost::compat::shared_lock::shared_lock(mutex_type & m)
```

AST · строки 34–34

```
34 Инициализирует — : pm_( std::addressof( m ) )
34 Вызывает lock()
```

<a id="sym-1627441"></a>

## boost::compat::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 36 · function

```
boost::compat::shared_lock::shared_lock(mutex_type & m,std::defer_lock_t)
```

AST · строки 36–37

```
37 Инициализирует — : pm_( std::addressof( m ) )
37 Пустое тело функции.
```

<a id="sym-1627442"></a>

## boost::compat::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 39 · function

```
boost::compat::shared_lock::shared_lock(mutex_type & m,std::try_to_lock_t)
```

AST · строки 39–42

```
40 Инициализирует — : pm_( std::addressof( m ) )
41 Вызывает try_lock()
```

<a id="sym-1627443"></a>

## boost::compat::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 44 · function

```
boost::compat::shared_lock::shared_lock(mutex_type & m,std::adopt_lock_t)
```

AST · строки 44–45

```
45 Инициализирует — : pm_( std::addressof( m ) ), owns_{ true }
45 Пустое тело функции.
```

<a id="sym-1627444"></a>

## boost::compat::shared_lock::~shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 47 · function

```
boost::compat::shared_lock::~shared_lock()
```

AST · строки 47–51

```
48 Если ( owns_ )
49   Вызывает unlock()
```

<a id="sym-1627445"></a>

## boost::compat::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 53 · prototype

```
boost::compat::shared_lock::shared_lock(const shared_lock &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1627446"></a>

## boost::compat::shared_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 54 · prototype

```
shared_lock & boost::compat::shared_lock::operator =(const shared_lock &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1627447"></a>

## boost::compat::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 56 · function

```
boost::compat::shared_lock::shared_lock(shared_lock && u)
```

AST · строки 56–62

```
57 Записывает в pm_ значение u.pm_
58 Записывает в owns_ значение u.owns_
60 Записывает в u.pm_ значение nullptr
61 Записывает в u.owns_ значение false
```

<a id="sym-1627448"></a>

## boost::compat::shared_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 64 · function

```
shared_lock & boost::compat::shared_lock::operator =(shared_lock && u)
```

Границы Ctags · строки 64–67

```
65 Вызывает shared_lock( std::move( u ) ).swap( *this )
66 Возвращает *this
```

<a id="sym-1627449"></a>

## boost::compat::shared_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 69 · function

```
void boost::compat::shared_lock::lock()
```

AST · строки 69–80

```
70 Если ( !pm_ )
71   Вызывает detail::throw_system_error( std::errc::operation_not_permitted )
74 Если ( owns_lock() )
75   Вызывает detail::throw_system_error( std::errc::resource_deadlock_would_occur )
78 Вызывает pm_->lock_shared()
79 Записывает в owns_ значение true
```

<a id="sym-1627450"></a>

## boost::compat::shared_lock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 82 · function

```
bool boost::compat::shared_lock::try_lock()
```

AST · строки 82–94

```
83 Если ( !pm_ )
84   Вызывает detail::throw_system_error( std::errc::operation_not_permitted )
87 Если ( owns_lock() )
88   Вызывает detail::throw_system_error( std::errc::resource_deadlock_would_occur )
91 Объявляет — bool b = pm_->try_lock_shared();
92 Записывает в owns_ значение b
93 Возвращает b
```

<a id="sym-1627451"></a>

## boost::compat::shared_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 96 · function

```
void boost::compat::shared_lock::unlock()
```

AST · строки 96–103

```
97 Если ( !pm_ || !owns_ )
98   Вызывает detail::throw_system_error( std::errc::operation_not_permitted )
101 Вызывает pm_->unlock_shared()
102 Записывает в owns_ значение false
```

<a id="sym-1627452"></a>

## boost::compat::shared_lock::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 105 · function

```
void boost::compat::shared_lock::swap(shared_lock & u)
```

AST · строки 105–108

```
106 Вызывает std::swap( pm_, u.pm_ )
107 Вызывает std::swap( owns_, u.owns_ )
```

<a id="sym-1627453"></a>

## boost::compat::shared_lock::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 110 · function

```
mutex_type * boost::compat::shared_lock::release()
```

AST · строки 110–115

```
111 Объявляет — mutex_type* pm = pm_;
112 Записывает в pm_ значение nullptr
113 Записывает в owns_ значение false
114 Возвращает pm
```

<a id="sym-1627454"></a>

## boost::compat::shared_lock::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 117 · function

```
mutex_type * boost::compat::shared_lock::mutex() const
```

AST · строки 117–117

```
117 Возвращает pm_
```

<a id="sym-1627455"></a>

## boost::compat::shared_lock::owns_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 119 · function

```
bool boost::compat::shared_lock::owns_lock() const
```

AST · строки 119–119

```
119 Возвращает owns_
```

<a id="sym-1627456"></a>

## boost::compat::shared_lock::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 120 · function

```
boost::compat::shared_lock::operator bool() const
```

Границы Ctags · строки 120–120

```
120 Возвращает owns_
```

<a id="sym-1627457"></a>

## boost::compat::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/shared_lock.hpp, строка 124 · function

```
void boost::compat::swap(shared_lock<Mutex> & x,shared_lock<Mutex> & y)
```

Передаёт управление x.swap с аргументами  y . Сам вызов записан как отдельная инструкция.

AST · строки 124–126

```
125 Вызывает x.swap( y )
```

<a id="sym-1627458"></a>

## boost::compat::detail::to_array_lvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/to_array.hpp, строка 22 · function

```
std::array<remove_cv_t<T>,N> boost::compat::detail::to_array_lvalue(T (& a)[N],index_sequence<I...>)
```

AST · строки 22–25

```
24 Возвращает {{a[I]...}}
```

<a id="sym-1627459"></a>

## boost::compat::to_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compat/to_array.hpp, строка 36 · function

```
std::array<remove_cv_t<T>,N> boost::compat::to_array(T (& a)[N])
```

AST · строки 36–44

```
38 Операция — static_assert( std::is_constructible<remove_cv_t<T>, T&>::value, "This overload requires the resulting element type to be constructible from T&" );
42 Операция — static_assert(!std::is_array<T>::value, "to_array does not work for multi-dimensional C arrays");
43 Возвращает detail::to_array_lvalue(a, make_index_sequence<N>{})
```

<a id="sym-1627460"></a>

## boost::compute::detail::generic_accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/accumulate.hpp, строка 33 · function

```
T boost::compute::detail::generic_accumulate(InputIterator first,InputIterator last,T init,BinaryFunction function,command_queue & queue)
```

AST · строки 33–56

```
39 Объявляет — const context &context = queue.get_context();
41 Объявляет — size_t size = iterator_range_size(first, last);
42 Если (size == 0)
43   Возвращает init
47 Объявляет — array<T, 1> device_result(context);
48 Вызывает detail::serial_accumulate( first, last, device_result.begin(), init, function, queue )
53 Объявляет — T result;
54 Вызывает ::boost::compute::copy_n(device_result.begin(), 1, &result, queue)
55 Возвращает result
```

<a id="sym-1627461"></a>

## boost::compute::detail::can_accumulate_with_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/accumulate.hpp, строка 63 · function

```
bool boost::compute::detail::can_accumulate_with_reduce(T init,F function)
```

AST · строки 63–69

```
65 Операция — (void) init
66 Операция — (void) function
68 Возвращает false
```

<a id="sym-1627462"></a>

## boost::compute::detail::can_accumulate_with_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/accumulate.hpp, строка 89 · function

```
BOOST_PP_SEQ_FOR_EACH (BOOST_COMPUTE_DETAIL_DECLARE_CAN_ACCUMULATE_WITH_REDUCE,_,(char_)(uchar_)(short_)(ushort_)(int_)(uint_)(long_)(ulong_))bool boost::compute::detail::can_accumulate_with_reduce(T init,min<T>)
```

AST · строки 89–92

```
91 Возвращает init == (std::numeric_limits<T>::max)()
```

<a id="sym-1627463"></a>

## boost::compute::detail::can_accumulate_with_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/accumulate.hpp, строка 95 · function

```
bool boost::compute::detail::can_accumulate_with_reduce(T init,max<T>)
```

AST · строки 95–98

```
97 Возвращает init == (std::numeric_limits<T>::min)()
```

<a id="sym-1627464"></a>

## boost::compute::detail::dispatch_accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/accumulate.hpp, строка 103 · function

```
T boost::compute::detail::dispatch_accumulate(InputIterator first,InputIterator last,T init,BinaryFunction function,command_queue & queue)
```

AST · строки 103–122

```
109 Объявляет — size_t size = iterator_range_size(first, last);
110 Если (size == 0)
111   Возвращает init
114 Если (can_accumulate_with_reduce(init, function))
115   Объявляет — T result;
116   Вызывает reduce(first, last, &result, function, queue)
117   Возвращает result
119 Иначе
120   Возвращает generic_accumulate(first, last, init, function, queue)
```

<a id="sym-1627465"></a>

## boost::compute::accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/accumulate.hpp, строка 166 · function

```
T boost::compute::accumulate(InputIterator first,InputIterator last,T init,BinaryFunction function,command_queue & queue=system::default_queue ())
```

AST · строки 166–175

```
172 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
174 Возвращает detail::dispatch_accumulate(first, last, init, function, queue)
```

<a id="sym-1627466"></a>

## boost::compute::accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/accumulate.hpp, строка 179 · function

```
T boost::compute::accumulate(InputIterator first,InputIterator last,T init,command_queue & queue=system::default_queue ())
```

AST · строки 179–188

```
184 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
185 Операция — typedef typename std::iterator_traits<InputIterator>::value_type IT;
187 Возвращает detail::dispatch_accumulate(first, last, init, plus<IT>(), queue)
```

<a id="sym-1627467"></a>

## boost::compute::detail::dispatch_adjacent_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/adjacent_difference.hpp, строка 33 · function

```
OutputIterator boost::compute::detail::dispatch_adjacent_difference(InputIterator first,InputIterator last,OutputIterator result,BinaryFunction op,command_queue & queue=system::default_queue ())
```

AST · строки 33–54

```
39 Объявляет — size_t count = detail::iterator_range_size(first, last);
40 Объявляет — detail::meta_kernel k("adjacent_difference");
42 Операция — k << "const uint i = get_global_id(0);\n" << "if(i == 0){\n" << "    " << result[k.var<uint_>("0")] << " = " << first[k.var<uint_>("0")] << ";\n" << "}\n" << "else {\n" << "    " << result[k.var<uint_>("i")] << " = " << op(first[k.var<uint_>("i")], first[k.var<uint_>("i-1")]) << ";\n" << "}\n"
51 Вызывает k.exec_1d(queue, 0, count, 1)
53 Возвращает result + count
```

<a id="sym-1627468"></a>

## boost::compute::adjacent_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/adjacent_difference.hpp, строка 76 · function

```
OutputIterator boost::compute::adjacent_difference(InputIterator first,InputIterator last,OutputIterator result,BinaryFunction op,command_queue & queue=system::default_queue ())
```

AST · строки 76–104

```
82 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
83 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
84 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
86 Если (first == last)
87   Возвращает result
90 Если (first == result)
91   Объявляет — vector<value_type> temp(detail::iterator_range_size(first, last), queue.get_context());
93   Вызывает copy(first, last, temp.begin(), queue)
95   Возвращает ::boost::compute::detail::dispatch_adjacent_difference( temp.begin(), temp.end(), result, op, queue )
99 Иначе
100   Возвращает ::boost::compute::detail::dispatch_adjacent_difference( first, last, result, op, queue )
```

<a id="sym-1627469"></a>

## boost::compute::adjacent_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/adjacent_difference.hpp, строка 109 · function

```
OutputIterator boost::compute::adjacent_difference(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 109–121

```
114 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
115 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
116 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
118 Возвращает ::boost::compute::adjacent_difference( first, last, result, ::boost::compute::minus<value_type>(), queue )
```

<a id="sym-1627470"></a>

## boost::compute::detail::serial_adjacent_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/adjacent_find.hpp, строка 34 · function

```
InputIterator boost::compute::detail::serial_adjacent_find(InputIterator first,InputIterator last,Compare compare,command_queue & queue)
```

AST · строки 34–70

```
39 Если (first == last)
40   Возвращает last
43 Объявляет — const context &context = queue.get_context();
45 Объявляет — detail::scalar<uint_> output(context);
47 Объявляет — detail::meta_kernel k("serial_adjacent_find");
49 Объявляет — size_t size_arg = k.add_arg<const uint_>("size");
50 Объявляет — size_t output_arg = k.add_arg<uint_ *>(memory_object::global_memory, "output");
52 Операция — k << k.decl<uint_>("result") << " = size;\n" << "for(uint i = 0; i < size - 1; i++){\n" << "    if(" << compare(first[k.expr<uint_>("i")], first[k.expr<uint_>("i+1")]) << "){\n" << "        result = i;\n" << "        break;\n" << "    }\n" << "}\n" << "*output = result;\n"
62 Вызывает k.set_arg<const uint_>( size_arg, static_cast<uint_>(detail::iterator_range_size(first, last)) )
65 Вызывает k.set_arg(output_arg, output.get_buffer())
67 Вызывает k.exec_1d(queue, 0, 1, 1)
69 Возвращает first + output.read(queue)
```

<a id="sym-1627471"></a>

## boost::compute::detail::adjacent_find_with_atomics

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/adjacent_find.hpp, строка 74 · function

```
InputIterator boost::compute::detail::adjacent_find_with_atomics(InputIterator first,InputIterator last,Compare compare,command_queue & queue)
```

AST · строки 74–105

```
79 Если (first == last)
80   Возвращает last
83 Объявляет — const context &context = queue.get_context();
84 Объявляет — size_t count = detail::iterator_range_size(first, last);
87 Объявляет — detail::scalar<uint_> output(context);
88 Вызывает output.write(static_cast<uint_>(count), queue)
90 Объявляет — detail::meta_kernel k("adjacent_find_with_atomics");
92 Объявляет — size_t output_arg = k.add_arg<uint_ *>(memory_object::global_memory, "output");
94 Операция — k << "const uint i = get_global_id(0);\n" << "if(" << compare(first[k.expr<uint_>("i")], first[k.expr<uint_>("i+1")]) << "){\n" << "    atomic_min(output, i);\n" << "}\n"
100 Вызывает k.set_arg(output_arg, output.get_buffer())
102 Вызывает k.exec_1d(queue, 0, count - 1, 1)
104 Возвращает first + output.read(queue)
```

<a id="sym-1627472"></a>

## boost::compute::adjacent_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/adjacent_find.hpp, строка 125 · function

```
InputIterator boost::compute::adjacent_find(InputIterator first,InputIterator last,Compare compare,command_queue & queue=system::default_queue ())
```

AST · строки 125–138

```
130 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
131 Объявляет — size_t count = detail::iterator_range_size(first, last);
132 Если (count < 32)
133   Возвращает detail::serial_adjacent_find(first, last, compare, queue)
135 Иначе
136   Возвращает detail::adjacent_find_with_atomics(first, last, compare, queue)
```

<a id="sym-1627473"></a>

## boost::compute::adjacent_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/adjacent_find.hpp, строка 143 · function

```
InputIterator boost::compute::adjacent_find(InputIterator first,InputIterator last,command_queue & queue=system::default_queue ())
```

AST · строки 143–164

```
147 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
148 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
150 Объявляет — using ::boost::compute::lambda::_1;
151 Объявляет — using ::boost::compute::lambda::_2;
152 Объявляет — using ::boost::compute::lambda::all;
154 Если (vector_size<value_type>::value == 1)
155   Возвращает ::boost::compute::adjacent_find( first, last, _1 == _2, queue )
159 Иначе
160   Возвращает ::boost::compute::adjacent_find( first, last, all(_1 == _2), queue )
```

<a id="sym-1627474"></a>

## boost::compute::all_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/all_of.hpp, строка 30 · function

```
bool boost::compute::all_of(InputIterator first,InputIterator last,UnaryPredicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 30–37

```
35 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
36 Возвращает ::boost::compute::find_if_not(first, last, predicate, queue) == last
```

<a id="sym-1627475"></a>

## boost::compute::any_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/any_of.hpp, строка 34 · function

```
bool boost::compute::any_of(InputIterator first,InputIterator last,UnaryPredicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 34–41

```
39 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
40 Возвращает ::boost::compute::find_if(first, last, predicate, queue) != last
```

<a id="sym-1627476"></a>

## boost::compute::binary_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/binary_search.hpp, строка 29 · function

```
bool boost::compute::binary_search(InputIterator first,InputIterator last,const T & value,command_queue & queue=system::default_queue ())
```

AST · строки 29–38

```
34 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
35 Объявляет — InputIterator position = lower_bound(first, last, value, queue);
37 Возвращает position != last && position.read(queue) == value
```

<a id="sym-1627477"></a>

## boost::compute::detail::dispatch_copy_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 102 · function

```
future<OutputIterator> boost::compute::detail::dispatch_copy_async(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<mpl::not_<is_device_iterator<InputIterator>>,is_device_iterator<OutputIterator>,is_same_value_type<InputIterator,OutputIterator>>>::type * =0)
```

AST · строки 102–123

```
117 Вызывает BOOST_STATIC_ASSERT_MSG( is_contiguous_iterator<InputIterator>::value, "copy_async() is only supported for contiguous host iterators" )
122 Возвращает copy_to_device_async(first, last, result, queue, events)
```

<a id="sym-1627478"></a>

## boost::compute::detail::dispatch_copy_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 129 · function

```
future<OutputIterator> boost::compute::detail::dispatch_copy_async(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<mpl::not_<is_device_iterator<InputIterator>>,is_device_iterator<OutputIterator>,mpl::not_<is_same_value_type<InputIterator,OutputIterator>>>>::type * =0)
```

AST · строки 129–174

```
146 Вызывает BOOST_STATIC_ASSERT_MSG( is_contiguous_iterator<InputIterator>::value, "copy_async() is only supported for contiguous host iterators" )
151 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
153 Объявляет — const context &context = queue.get_context();
154 Объявляет — size_t count = iterator_range_size(first, last);
156 Если (count < size_t(1))
157   Возвращает future<OutputIterator>()
162 Объявляет — ::boost::compute::mapped_view<input_type> mapped_host( // make sure it's a pointer to constant data // to force read only mapping const_cast<const input_type*>( ::boost::addressof(*first) ), count, context );
171 Возвращает copy_on_device_async( mapped_host.begin(), mapped_host.end(), result, queue, events )
```

<a id="sym-1627479"></a>

## boost::compute::detail::dispatch_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 180 · function

```
OutputIterator boost::compute::detail::dispatch_copy(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<mpl::not_<is_device_iterator<InputIterator>>,is_device_iterator<OutputIterator>,is_same_value_type<InputIterator,OutputIterator>,is_contiguous_iterator<InputIterator>>>::type * =0)
```

Возвращает результат copy_to_device с аргументами first, last, result, queue, events. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–197

```
196 Возвращает copy_to_device(first, last, result, queue, events)
```

<a id="sym-1627480"></a>

## boost::compute::detail::dispatch_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 204 · function

```
OutputIterator boost::compute::detail::dispatch_copy(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<mpl::not_<is_device_iterator<InputIterator>>,is_device_iterator<OutputIterator>,mpl::not_<is_same_value_type<InputIterator,OutputIterator>>,is_contiguous_iterator<InputIterator>>>::type * =0)
```

AST · строки 204–285

```
222 Операция — typedef typename OutputIterator::value_type output_type;
223 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
225 Объявляет — const device &device = queue.get_device();
228 Объявляет — std::string cache_key = std::string("__boost_compute_copy_to_device_") + type_name<input_type>() + "_" + type_name<output_type>();
231 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
234 Объявляет — uint_ map_copy_threshold;
235 Объявляет — uint_ direct_copy_threshold;
238 Если (device.type() & device::gpu)
240   Записывает в map_copy_threshold значение 524288
241   Записывает в direct_copy_threshold значение 52428800
243 Иначе
245   Записывает в map_copy_threshold значение 134217728
246   Записывает в direct_copy_threshold значение 0
250 Записывает в map_copy_threshold значение parameters->get( cache_key, "map_copy_threshold", map_copy_threshold )
254 Записывает в direct_copy_threshold значение parameters->get( cache_key, "direct_copy_threshold", direct_copy_threshold )
260 Объявляет — size_t count = iterator_range_size(first, last);
261 Объявляет — size_t input_size_bytes = count * sizeof(input_type);
264 Если (input_size_bytes < map_copy_threshold)
265   Возвращает copy_to_device_map(first, last, result, queue, events)
269 Иначе
269   Если (input_size_bytes < direct_copy_threshold)
270     Объявляет — std::vector<output_type> vector(first, last);
271     Возвращает copy_to_device( vector.begin(), vector.end(), result, queue, events )
284 Возвращает dispatch_copy_async(first, last, result, queue, events).get()
```

<a id="sym-1627481"></a>

## boost::compute::detail::dispatch_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 291 · function

```
OutputIterator boost::compute::detail::dispatch_copy(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<mpl::not_<is_device_iterator<InputIterator>>,is_device_iterator<OutputIterator>,mpl::not_<is_contiguous_iterator<InputIterator>>>>::type * =0)
```

AST · строки 291–361

```
308 Операция — typedef typename OutputIterator::value_type output_type;
309 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
311 Объявляет — const device &device = queue.get_device();
314 Объявляет — std::string cache_key = std::string("__boost_compute_copy_to_device_") + type_name<input_type>() + "_" + type_name<output_type>();
317 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
320 Объявляет — uint_ map_copy_threshold;
321 Объявляет — uint_ direct_copy_threshold;
324 Если (device.type() & device::gpu)
326   Записывает в map_copy_threshold значение 524288
327   Записывает в direct_copy_threshold значение 52428800
329 Иначе
331   Записывает в map_copy_threshold значение 134217728
332   Записывает в direct_copy_threshold значение 0
336 Записывает в map_copy_threshold значение parameters->get( cache_key, "map_copy_threshold", map_copy_threshold )
340 Записывает в direct_copy_threshold значение parameters->get( cache_key, "direct_copy_threshold", direct_copy_threshold )
346 Объявляет — size_t input_size = iterator_range_size(first, last);
347 Объявляет — size_t input_size_bytes = input_size * sizeof(input_type);
353 Если (input_size_bytes < map_copy_threshold || direct_copy_threshold <= map_copy_threshold)
355   Возвращает copy_to_device_map(first, last, result, queue, events)
359 Объявляет — std::vector<output_type> vector(first, last);
360 Возвращает copy_to_device(vector.begin(), vector.end(), result, queue, events)
```

<a id="sym-1627482"></a>

## boost::compute::detail::dispatch_copy_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 366 · function

```
future<OutputIterator> boost::compute::detail::dispatch_copy_async(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<is_device_iterator<InputIterator>,mpl::not_<is_device_iterator<OutputIterator>>,is_same_value_type<OutputIterator,InputIterator>>>::type * =0)
```

AST · строки 366–387

```
381 Вызывает BOOST_STATIC_ASSERT_MSG( is_contiguous_iterator<OutputIterator>::value, "copy_async() is only supported for contiguous host iterators" )
386 Возвращает copy_to_host_async(first, last, result, queue, events)
```

<a id="sym-1627483"></a>

## boost::compute::detail::dispatch_copy_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 393 · function

```
future<OutputIterator> boost::compute::detail::dispatch_copy_async(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<is_device_iterator<InputIterator>,mpl::not_<is_device_iterator<OutputIterator>>,mpl::not_<is_same_value_type<OutputIterator,InputIterator>>>>::type * =0)
```

AST · строки 393–454

```
410 Вызывает BOOST_STATIC_ASSERT_MSG( is_contiguous_iterator<OutputIterator>::value, "copy_async() is only supported for contiguous host iterators" )
415 Операция — typedef typename std::iterator_traits<OutputIterator>::value_type output_type;
416 Объявляет — const context &context = queue.get_context();
417 Объявляет — size_t count = iterator_range_size(first, last);
419 Если (count < size_t(1))
420   Возвращает future<OutputIterator>()
424 Объявляет — buffer mapped_host( context, count * sizeof(output_type), buffer::write_only | buffer::use_host_ptr, static_cast<void*>( ::boost::addressof(*result) ) );
433 Объявляет — ::boost::compute::future<buffer_iterator<output_type> > future = copy_on_device_async( first, last, make_buffer_iterator<output_type>(mapped_host), queue, events );
442 Объявляет — event map_event;
443 Объявляет — void* ptr = queue.enqueue_map_buffer_async( mapped_host, CL_MAP_READ, 0, count * sizeof(output_type), map_event, future.get_event() );
451 Объявляет — event unmap_event = queue.enqueue_unmap_buffer(mapped_host, ptr, map_event);
453 Возвращает make_future(result + count, unmap_event)
```

<a id="sym-1627484"></a>

## boost::compute::detail::dispatch_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 460 · function

```
OutputIterator boost::compute::detail::dispatch_copy(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<is_device_iterator<InputIterator>,mpl::not_<is_device_iterator<OutputIterator>>,is_same_value_type<OutputIterator,InputIterator>,is_contiguous_iterator<OutputIterator>,mpl::not_<is_bool_value_type<OutputIterator>>>>::type * =0)
```

Возвращает результат copy_to_host с аргументами first, last, result, queue, events. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–480

```
479 Возвращает copy_to_host(first, last, result, queue, events)
```

<a id="sym-1627485"></a>

## boost::compute::detail::dispatch_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 488 · function

```
OutputIterator boost::compute::detail::dispatch_copy(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<is_device_iterator<InputIterator>,mpl::not_<is_device_iterator<OutputIterator>>,mpl::or_<mpl::not_<is_contiguous_iterator<OutputIterator>>,is_bool_value_type<OutputIterator>>>>::type * =0)
```

AST · строки 488–562

```
508 Операция — typedef typename std::iterator_traits<OutputIterator>::value_type output_type;
509 Операция — typedef typename InputIterator::value_type input_type;
511 Объявляет — const device &device = queue.get_device();
514 Объявляет — std::string cache_key = std::string("__boost_compute_copy_to_host_") + type_name<input_type>() + "_" + type_name<output_type>();
517 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
520 Объявляет — uint_ map_copy_threshold;
521 Объявляет — uint_ direct_copy_threshold;
524 Если (device.type() & device::gpu)
526   Записывает в map_copy_threshold значение 33554432
527   Записывает в direct_copy_threshold значение 0
529 Иначе
531   Записывает в map_copy_threshold значение 134217728
532   Записывает в direct_copy_threshold значение 0
536 Записывает в map_copy_threshold значение parameters->get( cache_key, "map_copy_threshold", map_copy_threshold )
540 Записывает в direct_copy_threshold значение parameters->get( cache_key, "direct_copy_threshold", direct_copy_threshold )
546 Объявляет — size_t count = iterator_range_size(first, last);
547 Объявляет — size_t input_size_bytes = count * sizeof(input_type);
553 Если (input_size_bytes < map_copy_threshold || direct_copy_threshold <= map_copy_threshold)
555   Возвращает copy_to_host_map(first, last, result, queue, events)
559 Объявляет — std::vector<input_type> vector(count);
560 Вызывает copy_to_host(first, last, vector.begin(), queue, events)
561 Возвращает std::copy(vector.begin(), vector.end(), result)
```

<a id="sym-1627486"></a>

## boost::compute::detail::dispatch_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 570 · function

```
OutputIterator boost::compute::detail::dispatch_copy(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<is_device_iterator<InputIterator>,mpl::not_<is_device_iterator<OutputIterator>>,mpl::not_<is_same_value_type<OutputIterator,InputIterator>>,is_contiguous_iterator<OutputIterator>,mpl::not_<is_bool_value_type<OutputIterator>>>>::type * =0)
```

AST · строки 570–653

```
591 Операция — typedef typename std::iterator_traits<OutputIterator>::value_type output_type;
592 Операция — typedef typename InputIterator::value_type input_type;
594 Объявляет — const device &device = queue.get_device();
597 Объявляет — std::string cache_key = std::string("__boost_compute_copy_to_host_") + type_name<input_type>() + "_" + type_name<output_type>();
600 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
603 Объявляет — uint_ map_copy_threshold;
604 Объявляет — uint_ direct_copy_threshold;
607 Если (device.type() & device::gpu)
609   Записывает в map_copy_threshold значение 524288
610   Записывает в direct_copy_threshold значение 52428800
612 Иначе
614   Записывает в map_copy_threshold значение 134217728
615   Записывает в direct_copy_threshold значение 0
619 Записывает в map_copy_threshold значение parameters->get( cache_key, "map_copy_threshold", map_copy_threshold )
623 Записывает в direct_copy_threshold значение parameters->get( cache_key, "direct_copy_threshold", direct_copy_threshold )
629 Объявляет — size_t count = iterator_range_size(first, last);
630 Объявляет — size_t input_size_bytes = count * sizeof(input_type);
633 Если (input_size_bytes < map_copy_threshold)
634   Возвращает copy_to_host_map(first, last, result, queue, events)
638 Иначе
638   Если (input_size_bytes < direct_copy_threshold)
639     Объявляет — std::vector<input_type> vector(count);
640     Вызывает copy_to_host(first, last, vector.begin(), queue, events)
641     Возвращает std::copy(vector.begin(), vector.end(), result)
652 Возвращает dispatch_copy_async(first, last, result, queue, events).get()
```

<a id="sym-1627487"></a>

## boost::compute::detail::dispatch_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 658 · function

```
OutputIterator boost::compute::detail::dispatch_copy(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<is_device_iterator<InputIterator>,is_device_iterator<OutputIterator>,mpl::not_<can_copy_with_copy_buffer<InputIterator,OutputIterator>>>>::type * =0)
```

Возвращает результат copy_on_device с аргументами first, last, result, queue, events. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–676

```
675 Возвращает copy_on_device(first, last, result, queue, events)
```

<a id="sym-1627488"></a>

## boost::compute::detail::dispatch_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 681 · function

```
OutputIterator boost::compute::detail::dispatch_copy(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<is_device_iterator<InputIterator>,is_device_iterator<OutputIterator>,can_copy_with_copy_buffer<InputIterator,OutputIterator>>>::type * =0)
```

AST · строки 681–712

```
696 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
697 Операция — typedef typename std::iterator_traits<InputIterator>::difference_type difference_type;
699 Объявляет — difference_type n = std::distance(first, last);
700 Если (n < 1)
702   Возвращает result
705 Вызывает queue.enqueue_copy_buffer(first.get_buffer(), result.get_buffer(), first.get_index() * sizeof(value_type), result.get_index() * sizeof(value_type), static_cast<size_t>(n) * sizeof(value_type), events)
711 Возвращает result + n
```

<a id="sym-1627489"></a>

## boost::compute::detail::dispatch_copy_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 717 · function

```
future<OutputIterator> boost::compute::detail::dispatch_copy_async(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<is_device_iterator<InputIterator>,is_device_iterator<OutputIterator>,mpl::not_<can_copy_with_copy_buffer<InputIterator,OutputIterator>>>>::type * =0)
```

Возвращает результат copy_on_device_async с аргументами first, last, result, queue, events. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–735

```
734 Возвращает copy_on_device_async(first, last, result, queue, events)
```

<a id="sym-1627490"></a>

## boost::compute::detail::dispatch_copy_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 740 · function

```
future<OutputIterator> boost::compute::detail::dispatch_copy_async(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if<mpl::and_<is_device_iterator<InputIterator>,is_device_iterator<OutputIterator>,can_copy_with_copy_buffer<InputIterator,OutputIterator>>>::type * =0)
```

AST · строки 740–775

```
755 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
756 Операция — typedef typename std::iterator_traits<InputIterator>::difference_type difference_type;
758 Объявляет — difference_type n = std::distance(first, last);
759 Если (n < 1)
761   Возвращает make_future(result, event())
764 Объявляет — event event_ = queue.enqueue_copy_buffer( first.get_buffer(), result.get_buffer(), first.get_index() * sizeof(value_type), result.get_index() * sizeof(value_type), static_cast<size_t>(n) * sizeof(value_type), events );
774 Возвращает make_future(result + n, event_)
```

<a id="sym-1627491"></a>

## boost::compute::detail::dispatch_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 780 · function

```
OutputIterator boost::compute::detail::dispatch_copy(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events,typename boost::enable_if_c<!is_device_iterator<InputIterator>::value &&!is_device_iterator<OutputIterator>::value>::type * =0)
```

AST · строки 780–794

```
790 Операция — (void) queue
791 Операция — (void) events
793 Возвращает std::copy(first, last, result)
```

<a id="sym-1627492"></a>

## boost::compute::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 854 · function

```
OutputIterator boost::compute::copy(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue=system::default_queue (),const wait_list & events=wait_list ())
```

Возвращает результат detail::dispatch_copy с аргументами first, last, result, queue, events. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–861

```
860 Возвращает detail::dispatch_copy(first, last, result, queue, events)
```

<a id="sym-1627493"></a>

## boost::compute::copy_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy.hpp, строка 869 · function

```
future<OutputIterator> boost::compute::copy_async(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue=system::default_queue (),const wait_list & events=wait_list ())
```

Возвращает результат detail::dispatch_copy_async с аргументами first, last, result, queue, events. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–876

```
875 Возвращает detail::dispatch_copy_async(first, last, result, queue, events)
```

<a id="sym-1627494"></a>

## boost::compute::detail::copy_index_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy_if.hpp, строка 27 · function

```
OutputIterator boost::compute::detail::copy_index_if(InputIterator first,InputIterator last,OutputIterator result,Predicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 27–40

```
33 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
34 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
35 Операция — typedef typename std::iterator_traits<InputIterator>::value_type T;
37 Возвращает detail::transform_if_impl( first, last, result, identity<T>(), predicate, true, queue )
```

<a id="sym-1627495"></a>

## boost::compute::copy_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy_if.hpp, строка 49 · function

```
OutputIterator boost::compute::copy_if(InputIterator first,InputIterator last,OutputIterator result,Predicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 49–62

```
55 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
56 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
57 Операция — typedef typename std::iterator_traits<InputIterator>::value_type T;
59 Возвращает ::boost::compute::transform_if( first, last, result, identity<T>(), predicate, queue )
```

<a id="sym-1627496"></a>

## boost::compute::copy_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/copy_n.hpp, строка 37 · function

```
OutputIterator boost::compute::copy_n(InputIterator first,Size count,OutputIterator result,command_queue & queue=system::default_queue (),const wait_list & events=wait_list ())
```

AST · строки 37–50

```
43 Операция — typedef typename std::iterator_traits<InputIterator>::difference_type difference_type;
45 Возвращает ::boost::compute::copy(first, first + static_cast<difference_type>(count), result, queue, events)
```

<a id="sym-1627497"></a>

## boost::compute::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/count.hpp, строка 34 · function

```
size_t boost::compute::count(InputIterator first,InputIterator last,const T & value,command_queue & queue=system::default_queue ())
```

AST · строки 34–57

```
39 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
40 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
42 Объявляет — using ::boost::compute::_1;
43 Объявляет — using ::boost::compute::lambda::all;
45 Если (vector_size<value_type>::value == 1)
46   Возвращает ::boost::compute::count_if(first, last, _1 == value, queue)
51 Иначе
52   Возвращает ::boost::compute::count_if(first, last, all(_1 == value), queue)
```

<a id="sym-1627498"></a>

## boost::compute::count_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/count_if.hpp, строка 35 · function

```
size_t boost::compute::count_if(InputIterator first,InputIterator last,Predicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 35–64

```
40 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
41 Объявляет — const device &device = queue.get_device();
43 Объявляет — size_t input_size = detail::iterator_range_size(first, last);
44 Если (input_size == 0)
45   Возвращает 0
48 Если (device.type() & device::cpu)
49   Если (input_size < 1024)
50     Возвращает detail::serial_count_if(first, last, predicate, queue)
52   Иначе
53     Возвращает detail::count_if_with_threads(first, last, predicate, queue)
56 Иначе
57   Если (input_size < 32)
58     Возвращает detail::serial_count_if(first, last, predicate, queue)
60   Иначе
61     Возвращает detail::count_if_with_reduce(first, last, predicate, queue)
```

<a id="sym-1627499"></a>

## boost::compute::detail::balanced_path_kernel::balanced_path_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/balanced_path.hpp, строка 38 · function

```
boost::compute::detail::balanced_path_kernel::balanced_path_kernel()
```

AST · строки 38–41

```
38 Инициализирует — : meta_kernel("balanced_path")
40 Записывает в tile_size значение 4
```

<a id="sym-1627500"></a>

## boost::compute::detail::balanced_path_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/balanced_path.hpp, строка 46 · function

```
void boost::compute::detail::balanced_path_kernel::set_range(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator1 result_a,OutputIterator2 result_b,Compare comp)
```

AST · строки 46–123

```
54 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type;
56 Записывает в m_a_count значение iterator_range_size(first1, last1)
57 Записывает в m_a_count_arg значение add_arg<uint_>("a_count")
59 Записывает в m_b_count значение iterator_range_size(first2, last2)
60 Записывает в m_b_count_arg значение add_arg<uint_>("b_count")
62 Операция — *this << "uint i = get_global_id(0);\n" << "uint target = (i+1)*" << tile_size << ";\n" << "uint start = max(convert_int(0),convert_int(target)-convert_int(b_count));\n" << "uint end = min(target,a_count);\n" << "uint a_index, b_index;\n" << "while(start<end)\n" << "{\n" << "   a_index = (start + end)/2;\n" << "   b_index = target - a_index - 1;\n" << "   if(!(" << comp(first2[expr<uint_>("b_index")], first1[expr<uint_>("a_index")]) << "))\n" << "       start = a_index + 1;\n" << "   else end = a_index;\n" << "}\n" << "a_index = start;\n" << "b_index = target - start;\n" << "if(b_index < b_count)\n" << "{\n" << "   " << decl<const value_type>("x") << " = " << first2[expr<uint_>("b_index")] << ";\n" << "   uint a_start = 0, a_end = a_index, a_mid;\n" << "   uint b_start = 0, b_end = b_index, b_mid;\n" << "   while(a_start<a_end)\n" << "   {\n" << "       a_mid = (a_start + a_end)/2;\n" << "       if(" << comp(first1[expr<uint_>("a_mid")], expr<value_type>("x")) << ")\n" << "           a_start = a_mid+1;\n" << "       else a_end = a_mid;\n" << "   }\n" << "   while(b_start<b_end)\n" << "   {\n" << "       b_mid = (b_start + b_end)/2;\n" << "       if(" << comp(first2[expr<uint_>("b_mid")], expr<value_type>("x")) << ")\n" << "           b_start = b_mid+1;\n" << "       else b_end = b_mid;\n" << "   }\n" << "   uint a_run = a_index - a_start;\n" << "   uint b_run = b_index - b_start;\n" << "   uint x_count = a_run + b_run;\n" << "   uint b_advance = max(x_count / 2, x_count - a_run);\n" << "   b_end = min(b_count, b_start + b_advance + 1);\n" << "   uint temp_start = b_index, temp_end = b_end, temp_mid;" << "   while(temp_start < temp_end)\n" << "   {\n" << "       temp_mid = (temp_start + temp_end + 1)/2;\n" << "       if(" << comp(expr<value_type>("x"), first2[expr<uint_>("temp_mid")]) << ")\n" << "           temp_end = temp_mid-1;\n" << "       else temp_start = temp_mid;\n" << "   }\n" << "   b_run = temp_start - b_start + 1;\n" << "   b_advance = min(b_advance, b_run);\n" << "   uint a_advance = x_count - b_advance;\n" << "   uint star = convert_uint((a_advance == b_advance + 1) " << "&& (b_advance < b_run));\n" << "   a_index = a_start + a_advance;\n" << "   b_index = target - a_index + star;\n" << "}\n" << result_a[expr<uint_>("i")] << " = a_index;\n" << result_b[expr<uint_>("i")] << " = b_index;\n"
```

<a id="sym-1627501"></a>

## boost::compute::detail::balanced_path_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/balanced_path.hpp, строка 127 · function

```
void boost::compute::detail::balanced_path_kernel::set_range(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator1 result_a,OutputIterator2 result_b)
```

AST · строки 127–137

```
134 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type;
135 Объявляет — ::boost::compute::less<value_type> less_than;
136 Вызывает set_range(first1, last1, first2, last2, result_a, result_b, less_than)
```

<a id="sym-1627502"></a>

## boost::compute::detail::balanced_path_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/balanced_path.hpp, строка 139 · function

```
event boost::compute::detail::balanced_path_kernel::exec(command_queue & queue)
```

AST · строки 139–149

```
141 Если ((m_a_count + m_b_count)/tile_size == 0)
142   Возвращает event()
145 Вызывает set_arg(m_a_count_arg, uint_(m_a_count))
146 Вызывает set_arg(m_b_count_arg, uint_(m_b_count))
148 Возвращает exec_1d(queue, 0, (m_a_count + m_b_count)/tile_size)
```

<a id="sym-1627503"></a>

## boost::compute::detail::binary_find_kernel::binary_find_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/binary_find.hpp, строка 33 · function

```
boost::compute::detail::binary_find_kernel::binary_find_kernel(InputIterator first,InputIterator last,UnaryPredicate predicate)
```

AST · строки 33–51

```
36 Инициализирует — : meta_kernel("binary_find")
38 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
40 Записывает в m_index_arg значение add_arg<uint_ *>(memory_object::global_memory, "index")
41 Записывает в m_block_arg значение add_arg<uint_>("block")
43 Объявляет — atomic_min<uint_> atomic_min_uint;
45 Операция — *this << "uint i = get_global_id(0) * block;\n" << decl<value_type>("value") << "=" << first[var<uint_>("i")] << ";\n" << "if(" << predicate(var<value_type>("value")) << ") {\n" << atomic_min_uint(var<uint_ *>("index"), var<uint_>("i")) << ";\n" << "}\n"
```

<a id="sym-1627504"></a>

## boost::compute::detail::binary_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/binary_find.hpp, строка 69 · function

```
InputIterator boost::compute::detail::binary_find(InputIterator first,InputIterator last,UnaryPredicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 69–127

```
74 Объявляет — const device &device = queue.get_device();
76 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
79 Объявляет — const std::string cache_key = "__boost_binary_find";
81 Объявляет — size_t find_if_limit = 128;
82 Объявляет — size_t threads = parameters->get(cache_key, "tpb", 128);
83 Объявляет — size_t count = iterator_range_size(first, last);
85 Объявляет — InputIterator search_first = first;
86 Объявляет — InputIterator search_last = last;
88 Объявляет — scalar<uint_> index(queue.get_context());
91 Объявляет — binary_find_kernel<InputIterator, UnaryPredicate> binary_find_kernel(search_first, search_last, predicate);
93 Объявляет — ::boost::compute::kernel kernel = binary_find_kernel.compile(queue.get_context());
96 Вызывает kernel.set_arg(binary_find_kernel.m_index_arg, index.get_buffer())
98 Цикл с условием — while(count > find_if_limit)
99   Вызывает index.write(static_cast<uint_>(count), queue)
102   Объявляет — uint_ block = static_cast<uint_>((count - 1)/(threads - 1));
103   Вызывает kernel.set_arg(binary_find_kernel.m_block_arg, block)
104   Вызывает queue.enqueue_1d_range_kernel(kernel, 0, threads, 0)
106   Объявляет — size_t i = index.read(queue);
108   Если (i == count)
109     Записывает в search_first значение search_last - ((count - 1)%(threads - 1))
110     Выходит из ближайшего цикла или switch — break;
111   Иначе
112     Записывает в search_last значение search_first + i
113     Записывает в search_first значение search_last - ((count - 1)/(threads - 1))
117   Записывает в search_last значение (std::min)(search_last, last)
118   Записывает в search_last значение (std::max)(search_last, first)
120   Записывает в search_first значение (std::max)(search_first, first)
121   Записывает в search_first значение (std::min)(search_first, last)
123   Записывает в count значение iterator_range_size(search_first, search_last)
126 Возвращает find_if(search_first, search_last, predicate, queue)
```

<a id="sym-1627505"></a>

## boost::compute::detail::compact_kernel::compact_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/compact.hpp, строка 36 · function

```
boost::compute::detail::compact_kernel::compact_kernel()
```

AST · строки 36–39

```
36 Инициализирует — : meta_kernel("compact")
38 Записывает в tile_size значение 4
```

<a id="sym-1627506"></a>

## boost::compute::detail::compact_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/compact.hpp, строка 42 · function

```
void boost::compute::detail::compact_kernel::set_range(InputIterator1 start,InputIterator2 counts_begin,InputIterator2 counts_end,OutputIterator result)
```

AST · строки 42–58

```
47 Записывает в m_count значение iterator_range_size(counts_begin, counts_end) - 1
49 Операция — *this << "uint i = get_global_id(0);\n" << "uint count = i*" << tile_size << ";\n" << "for(uint j = " << counts_begin[expr<uint_>("i")] << "; j<" << counts_begin[expr<uint_>("i+1")] << "; j++, count++)\n" << "{\n" << result[expr<uint_>("j")] << " = " << start[expr<uint_>("count")] << ";\n" << "}\n"
```

<a id="sym-1627507"></a>

## boost::compute::detail::compact_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/compact.hpp, строка 60 · function

```
event boost::compute::detail::compact_kernel::exec(command_queue & queue)
```

AST · строки 60–67

```
62 Если (m_count == 0)
63   Возвращает event()
66 Возвращает exec_1d(queue, 0, m_count)
```

<a id="sym-1627508"></a>

## boost::compute::detail::copy_on_device_cpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_on_device.hpp, строка 32 · function

```
event boost::compute::detail::copy_on_device_cpu(InputIterator first,OutputIterator result,size_t count,command_queue & queue,const wait_list & events)
```

AST · строки 32–57

```
38 Объявляет — meta_kernel k("copy");
39 Объявляет — const device& device = queue.get_device();
41 Операция — k << "uint block = " << "(uint)ceil(((float)count)/get_global_size(0));\n" << "uint index = get_global_id(0) * block;\n" << "uint end = min(count, index + block);\n" << "while(index < end){\n" << result[k.var<uint_>("index")] << '=' << first[k.var<uint_>("index")] << ";\n" << "index++;\n" << "}\n"
52 Вызывает k.add_set_arg<const uint_>("count", static_cast<uint_>(count))
54 Объявляет — size_t global_work_size = device.compute_units();
55 Если (count <= 1024)
55   Записывает в global_work_size значение 1
56 Возвращает k.exec_1d(queue, 0, global_work_size, events)
```

<a id="sym-1627509"></a>

## boost::compute::detail::copy_on_device_gpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_on_device.hpp, строка 60 · function

```
event boost::compute::detail::copy_on_device_gpu(InputIterator first,OutputIterator result,size_t count,command_queue & queue,const wait_list & events)
```

AST · строки 60–92

```
66 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
68 Объявляет — const device& device = queue.get_device();
69 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
71 Объявляет — std::string cache_key = "__boost_copy_kernel_" + boost::lexical_cast<std::string>(sizeof(input_type));
74 Объявляет — uint_ vpt = parameters->get(cache_key, "vpt", 4);
75 Объявляет — uint_ tpb = parameters->get(cache_key, "tpb", 128);
77 Объявляет — meta_kernel k("copy");
78 Операция — k << "uint index = get_local_id(0) + " << "(" << vpt * tpb << " * get_group_id(0));\n" << "for(uint i = 0; i < " << vpt << "; i++){\n" << "    if(index < count){\n" << result[k.var<uint_>("index")] << '=' << first[k.var<uint_>("index")] << ";\n" << "       index += " << tpb << ";\n" "    }\n" "}\n"
89 Вызывает k.add_set_arg<const uint_>("count", static_cast<uint_>(count))
90 Объявляет — size_t global_work_size = calculate_work_size(count, vpt, tpb);
91 Возвращает k.exec_1d(queue, 0, global_work_size, tpb, events)
```

<a id="sym-1627510"></a>

## boost::compute::detail::dispatch_copy_on_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_on_device.hpp, строка 95 · function

```
event boost::compute::detail::dispatch_copy_on_device(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events)
```

AST · строки 95–117

```
101 Объявляет — const size_t count = detail::iterator_range_size(first, last);
103 Если (count == 0)
105   Возвращает event()
108 Объявляет — const device& device = queue.get_device();
112 Если ((device.type() & device::cpu) && !is_apple_platform_device(device))
114   Возвращает copy_on_device_cpu(first, result, count, queue, events)
116 Возвращает copy_on_device_gpu(first, result, count, queue, events)
```

<a id="sym-1627511"></a>

## boost::compute::detail::copy_on_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_on_device.hpp, строка 120 · function

```
OutputIterator boost::compute::detail::copy_on_device(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events)
```

AST · строки 120–128

```
126 Вызывает dispatch_copy_on_device(first, last, result, queue, events)
127 Возвращает result + std::distance(first, last)
```

<a id="sym-1627512"></a>

## boost::compute::detail::copy_on_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_on_device.hpp, строка 131 · function

```
discard_iterator boost::compute::detail::copy_on_device(InputIterator first,InputIterator last,discard_iterator result,command_queue & queue,const wait_list & events)
```

AST · строки 131–141

```
137 Операция — (void) queue
138 Операция — (void) events
140 Возвращает result + std::distance(first, last)
```

<a id="sym-1627513"></a>

## boost::compute::detail::copy_on_device_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_on_device.hpp, строка 144 · function

```
future<OutputIterator> boost::compute::detail::copy_on_device_async(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue,const wait_list & events)
```

AST · строки 144–152

```
150 Объявляет — event event_ = dispatch_copy_on_device(first, last, result, queue, events);
151 Возвращает make_future(result + std::distance(first, last), event_)
```

<a id="sym-1627514"></a>

## boost::compute::detail::copy_on_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_on_device.hpp, строка 157 · function

```
svm_ptr<T> boost::compute::detail::copy_on_device(svm_ptr<T> first,svm_ptr<T> last,svm_ptr<T> result,command_queue & queue,const wait_list & events)
```

AST · строки 157–173

```
163 Объявляет — size_t count = iterator_range_size(first, last);
164 Если (count == 0)
165   Возвращает result
168 Вызывает queue.enqueue_svm_memcpy( result.get(), first.get(), count * sizeof(T), events )
172 Возвращает result + count
```

<a id="sym-1627515"></a>

## boost::compute::detail::copy_on_device_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_on_device.hpp, строка 176 · function

```
future<svm_ptr<T>> boost::compute::detail::copy_on_device_async(svm_ptr<T> first,svm_ptr<T> last,svm_ptr<T> result,command_queue & queue,const wait_list & events)
```

AST · строки 176–192

```
182 Объявляет — size_t count = iterator_range_size(first, last);
183 Если (count == 0)
184   Возвращает future<svm_ptr<T> >()
187 Объявляет — event event_ = queue.enqueue_svm_memcpy_async( result.get(), first.get(), count * sizeof(T), events );
191 Возвращает make_future(result + count, event_)
```

<a id="sym-1627516"></a>

## boost::compute::detail::copy_to_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_to_device.hpp, строка 28 · function

```
DeviceIterator boost::compute::detail::copy_to_device(HostIterator first,HostIterator last,DeviceIterator result,command_queue & queue,const wait_list & events)
```

AST · строки 28–55

```
34 Операция — typedef typename std::iterator_traits<DeviceIterator>::value_type value_type;
37 Операция — typedef typename std::iterator_traits<DeviceIterator>::difference_type difference_type;
41 Объявляет — size_t count = iterator_range_size(first, last);
42 Если (count == 0)
43   Возвращает result
46 Объявляет — size_t offset = result.get_index();
48 Вызывает queue.enqueue_write_buffer(result.get_buffer(), offset * sizeof(value_type), count * sizeof(value_type), ::boost::addressof(*first), events)
54 Возвращает result + static_cast<difference_type>(count)
```

<a id="sym-1627517"></a>

## boost::compute::detail::copy_to_device_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_to_device.hpp, строка 58 · function

```
DeviceIterator boost::compute::detail::copy_to_device_map(HostIterator first,HostIterator last,DeviceIterator result,command_queue & queue,const wait_list & events)
```

AST · строки 58–100

```
64 Операция — typedef typename std::iterator_traits<DeviceIterator>::value_type value_type;
67 Операция — typedef typename std::iterator_traits<DeviceIterator>::difference_type difference_type;
71 Объявляет — size_t count = iterator_range_size(first, last);
72 Если (count == 0)
73   Возвращает result
76 Объявляет — size_t offset = result.get_index();
79 Объявляет — value_type *pointer = static_cast<value_type*>( queue.enqueue_map_buffer( result.get_buffer(), CL_MAP_WRITE, offset * sizeof(value_type), count * sizeof(value_type), events ) );
90 Вызывает std::copy(first, last, pointer)
93 Объявляет — boost::compute::event unmap_event = queue.enqueue_unmap_buffer( result.get_buffer(), static_cast<void*>(pointer) );
97 Вызывает unmap_event.wait()
99 Возвращает result + static_cast<difference_type>(count)
```

<a id="sym-1627518"></a>

## boost::compute::detail::copy_to_device_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_to_device.hpp, строка 103 · function

```
future<DeviceIterator> boost::compute::detail::copy_to_device_async(HostIterator first,HostIterator last,DeviceIterator result,command_queue & queue,const wait_list & events)
```

AST · строки 103–131

```
109 Операция — typedef typename std::iterator_traits<DeviceIterator>::value_type value_type;
112 Операция — typedef typename std::iterator_traits<DeviceIterator>::difference_type difference_type;
116 Объявляет — size_t count = iterator_range_size(first, last);
117 Если (count == 0)
118   Возвращает future<DeviceIterator>()
121 Объявляет — size_t offset = result.get_index();
123 Объявляет — event event_ = queue.enqueue_write_buffer_async(result.get_buffer(), offset * sizeof(value_type), count * sizeof(value_type), ::boost::addressof(*first), events);
130 Возвращает make_future(result + static_cast<difference_type>(count), event_)
```

<a id="sym-1627519"></a>

## boost::compute::detail::copy_to_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_to_device.hpp, строка 136 · function

```
svm_ptr<T> boost::compute::detail::copy_to_device(HostIterator first,HostIterator last,svm_ptr<T> result,command_queue & queue,const wait_list & events)
```

AST · строки 136–152

```
142 Объявляет — size_t count = iterator_range_size(first, last);
143 Если (count == 0)
144   Возвращает result
147 Вызывает queue.enqueue_svm_memcpy( result.get(), ::boost::addressof(*first), count * sizeof(T), events )
151 Возвращает result + count
```

<a id="sym-1627520"></a>

## boost::compute::detail::copy_to_device_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_to_device.hpp, строка 155 · function

```
future<svm_ptr<T>> boost::compute::detail::copy_to_device_async(HostIterator first,HostIterator last,svm_ptr<T> result,command_queue & queue,const wait_list & events)
```

AST · строки 155–171

```
161 Объявляет — size_t count = iterator_range_size(first, last);
162 Если (count == 0)
163   Возвращает future<svm_ptr<T> >()
166 Объявляет — event event_ = queue.enqueue_svm_memcpy_async( result.get(), ::boost::addressof(*first), count * sizeof(T), events );
170 Возвращает make_future(result + count, event_)
```

<a id="sym-1627521"></a>

## boost::compute::detail::copy_to_device_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_to_device.hpp, строка 174 · function

```
svm_ptr<T> boost::compute::detail::copy_to_device_map(HostIterator first,HostIterator last,svm_ptr<T> result,command_queue & queue,const wait_list & events)
```

AST · строки 174–197

```
180 Объявляет — size_t count = iterator_range_size(first, last);
181 Если (count == 0)
182   Возвращает result
186 Вызывает queue.enqueue_svm_map( result.get(), count * sizeof(T), CL_MAP_WRITE, events )
191 Вызывает std::copy(first, last, static_cast<T*>(result.get()))
194 Вызывает queue.enqueue_svm_unmap(result.get()).wait()
196 Возвращает result + count
```

<a id="sym-1627522"></a>

## boost::compute::detail::copy_to_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_to_host.hpp, строка 29 · function

```
HostIterator boost::compute::detail::copy_to_host(DeviceIterator first,DeviceIterator last,HostIterator result,command_queue & queue,const wait_list & events)
```

AST · строки 29–54

```
35 Операция — typedef typename std::iterator_traits<DeviceIterator>::value_type value_type;
39 Объявляет — size_t count = iterator_range_size(first, last);
40 Если (count == 0)
41   Возвращает result
44 Объявляет — const buffer &buffer = first.get_buffer();
45 Объявляет — size_t offset = first.get_index();
47 Вызывает queue.enqueue_read_buffer(buffer, offset * sizeof(value_type), count * sizeof(value_type), ::boost::addressof(*result), events)
53 Возвращает iterator_plus_distance(result, count)
```

<a id="sym-1627523"></a>

## boost::compute::detail::copy_to_host_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_to_host.hpp, строка 57 · function

```
HostIterator boost::compute::detail::copy_to_host_map(DeviceIterator first,DeviceIterator last,HostIterator result,command_queue & queue,const wait_list & events)
```

AST · строки 57–103

```
63 Операция — typedef typename std::iterator_traits<DeviceIterator>::value_type value_type;
66 Операция — typedef typename std::iterator_traits<DeviceIterator>::difference_type difference_type;
70 Объявляет — size_t count = iterator_range_size(first, last);
71 Если (count == 0)
72   Возвращает result
75 Объявляет — size_t offset = first.get_index();
78 Объявляет — value_type *pointer = static_cast<value_type*>( queue.enqueue_map_buffer( first.get_buffer(), CL_MAP_READ, offset * sizeof(value_type), count * sizeof(value_type), events ) );
89 Вызывает std::copy( pointer, pointer + static_cast<difference_type>(count), result )
96 Объявляет — boost::compute::event unmap_event = queue.enqueue_unmap_buffer( first.get_buffer(), static_cast<void*>(pointer) );
100 Вызывает unmap_event.wait()
102 Возвращает iterator_plus_distance(result, count)
```

<a id="sym-1627524"></a>

## boost::compute::detail::copy_to_host_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_to_host.hpp, строка 106 · function

```
future<HostIterator> boost::compute::detail::copy_to_host_async(DeviceIterator first,DeviceIterator last,HostIterator result,command_queue & queue,const wait_list & events)
```

AST · строки 106–132

```
112 Операция — typedef typename std::iterator_traits<DeviceIterator>::value_type value_type;
116 Объявляет — size_t count = iterator_range_size(first, last);
117 Если (count == 0)
118   Возвращает future<HostIterator>()
121 Объявляет — const buffer &buffer = first.get_buffer();
122 Объявляет — size_t offset = first.get_index();
124 Объявляет — event event_ = queue.enqueue_read_buffer_async(buffer, offset * sizeof(value_type), count * sizeof(value_type), ::boost::addressof(*result), events);
131 Возвращает make_future(iterator_plus_distance(result, count), event_)
```

<a id="sym-1627525"></a>

## boost::compute::detail::copy_to_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_to_host.hpp, строка 137 · function

```
HostIterator boost::compute::detail::copy_to_host(svm_ptr<T> first,svm_ptr<T> last,HostIterator result,command_queue & queue,const wait_list & events)
```

AST · строки 137–153

```
143 Объявляет — size_t count = iterator_range_size(first, last);
144 Если (count == 0)
145   Возвращает result
148 Вызывает queue.enqueue_svm_memcpy( ::boost::addressof(*result), first.get(), count * sizeof(T), events )
152 Возвращает result + count
```

<a id="sym-1627526"></a>

## boost::compute::detail::copy_to_host_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_to_host.hpp, строка 156 · function

```
future<HostIterator> boost::compute::detail::copy_to_host_async(svm_ptr<T> first,svm_ptr<T> last,HostIterator result,command_queue & queue,const wait_list & events)
```

AST · строки 156–172

```
162 Объявляет — size_t count = iterator_range_size(first, last);
163 Если (count == 0)
164   Возвращает future<HostIterator>()
167 Объявляет — event event_ = queue.enqueue_svm_memcpy_async( ::boost::addressof(*result), first.get(), count * sizeof(T), events );
171 Возвращает make_future(iterator_plus_distance(result, count), event_)
```

<a id="sym-1627527"></a>

## boost::compute::detail::copy_to_host_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/copy_to_host.hpp, строка 175 · function

```
HostIterator boost::compute::detail::copy_to_host_map(svm_ptr<T> first,svm_ptr<T> last,HostIterator result,command_queue & queue,const wait_list & events)
```

AST · строки 175–200

```
181 Объявляет — size_t count = iterator_range_size(first, last);
182 Если (count == 0)
183   Возвращает result
187 Вызывает queue.enqueue_svm_map(first.get(), count * sizeof(T), CL_MAP_READ, events)
190 Вызывает std::copy( static_cast<T*>(first.get()), static_cast<T*>(last.get()), result )
197 Вызывает queue.enqueue_svm_unmap(first.get()).wait()
199 Возвращает iterator_plus_distance(result, count)
```

<a id="sym-1627528"></a>

## boost::compute::detail::count_if_with_ballot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/count_if_with_ballot.hpp, строка 27 · function

```
size_t boost::compute::detail::count_if_with_ballot(InputIterator first,InputIterator last,Predicate predicate,command_queue & queue)
```

AST · строки 27–72

```
32 Объявляет — size_t count = iterator_range_size(first, last);
33 Объявляет — size_t block_size = 32;
34 Объявляет — size_t block_count = count / block_size;
35 Если (block_count * block_size != count)
36   Операция — block_count++
39 Объявляет — const ::boost::compute::context &context = queue.get_context();
41 Объявляет — ::boost::compute::vector<uint_> counts(block_count, context);
43 Объявляет — ::boost::compute::detail::nvidia_popcount<uint_> popc;
44 Объявляет — ::boost::compute::detail::nvidia_ballot<uint_> ballot;
46 Объявляет — meta_kernel k("count_if_with_ballot");
47 Операция — k << "const uint gid = get_global_id(0);\n" << "bool value = false;\n" << "if(gid < count)\n" << "    value = " << predicate(first[k.var<const uint_>("gid")]) << ";\n" << "uint bits = " << ballot(k.var<const uint_>("value")) << ";\n" << "if(get_local_id(0) == 0)\n" << counts.begin()[k.var<uint_>("get_group_id(0)") ] << " = " << popc(k.var<uint_>("bits")) << ";\n"
60 Вызывает k.add_set_arg<const uint_>("count", count)
62 Вызывает k.exec_1d(queue, 0, block_size * block_count, block_size)
64 Объявляет — uint_ result;
65 Вызывает ::boost::compute::reduce( counts.begin(), counts.end(), &result, queue )
71 Возвращает result
```

<a id="sym-1627529"></a>

## boost::compute::detail::invoked_countable_predicate::invoked_countable_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/count_if_with_reduce.hpp, строка 25 · function

```
boost::compute::detail::invoked_countable_predicate::invoked_countable_predicate(Predicate p,Arg a)
```

AST · строки 25–28

```
26 Инициализирует — : predicate(p), arg(a)
27 Пустое тело функции.
```

<a id="sym-1627530"></a>

## boost::compute::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/count_if_with_reduce.hpp, строка 35 · function

```
meta_kernel & boost::compute::detail::operator <<(meta_kernel & kernel,const invoked_countable_predicate<Predicate,Arg> & expr)
```

Границы Ctags · строки 35–39

```
38 Возвращает kernel << "(" << expr.predicate(expr.arg) << " ? 1 : 0)"
```

<a id="sym-1627531"></a>

## boost::compute::detail::countable_predicate::countable_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/count_if_with_reduce.hpp, строка 48 · function

```
boost::compute::detail::countable_predicate::countable_predicate(Predicate predicate)
```

AST · строки 48–51

```
49 Инициализирует — : m_predicate(predicate)
50 Пустое тело функции.
```

<a id="sym-1627532"></a>

## boost::compute::detail::countable_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/count_if_with_reduce.hpp, строка 54 · function

```
invoked_countable_predicate<Predicate,Arg> boost::compute::detail::countable_predicate::operator ()(const Arg & arg) const
```

AST · строки 54–57

```
56 Возвращает invoked_countable_predicate<Predicate, Arg>(m_predicate, arg)
```

<a id="sym-1627533"></a>

## boost::compute::detail::count_if_with_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/count_if_with_reduce.hpp, строка 64 · function

```
size_t boost::compute::detail::count_if_with_reduce(InputIterator first,InputIterator last,Predicate predicate,command_queue & queue)
```

AST · строки 64–81

```
69 Объявляет — countable_predicate<Predicate> reduce_predicate(predicate);
71 Объявляет — ulong_ count = 0;
72 Вызывает ::boost::compute::reduce( ::boost::compute::make_transform_iterator(first, reduce_predicate), ::boost::compute::make_transform_iterator(last, reduce_predicate), &count, ::boost::compute::plus<ulong_>(), queue )
80 Возвращает static_cast<size_t>(count)
```

<a id="sym-1627534"></a>

## boost::compute::detail::count_if_with_threads_kernel::count_if_with_threads_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/count_if_with_threads.hpp, строка 31 · function

```
boost::compute::detail::count_if_with_threads_kernel::count_if_with_threads_kernel()
```

AST · строки 31–34

```
32 Инициализирует — : meta_kernel("count_if_with_threads")
33 Пустое тело функции.
```

<a id="sym-1627535"></a>

## boost::compute::detail::count_if_with_threads_kernel::set_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/count_if_with_threads.hpp, строка 36 · function

```
void boost::compute::detail::count_if_with_threads_kernel::set_args(InputIterator first,InputIterator last,Predicate predicate)
```

AST · строки 36–71

```
41 Операция — typedef typename std::iterator_traits<InputIterator>::value_type T;
43 Записывает в m_size значение detail::iterator_range_size(first, last)
45 Записывает в m_size_arg значение add_arg<const ulong_>("size")
46 Записывает в m_counts_arg значение add_arg<ulong_ *>(memory_object::global_memory, "counts")
48 Операция — *this << // thread parameters "const uint gid = get_global_id(0);\n" << "const uint block_size = size / get_global_size(0);\n" << "const uint start = block_size * gid;\n" << "uint end = 0;\n" << "if(gid == get_global_size(0) - 1)\n" << "    end = size;\n" << "else\n" << "    end = block_size * gid + block_size;\n" << // count values "uint count = 0;\n" << "for(uint i = start; i < end; i++){\n" << decl<const T>("value") << "=" << first[expr<uint_>("i")] << ";\n" << if_(predicate(var<const T>("value"))) << "{\n" << "count++;\n" << "}\n" << "}\n" << // write count "counts[gid] = count;\n"
```

<a id="sym-1627536"></a>

## boost::compute::detail::count_if_with_threads_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/count_if_with_threads.hpp, строка 73 · function

```
size_t boost::compute::detail::count_if_with_threads_kernel::exec(command_queue & queue)
```

AST · строки 73–104

```
75 Объявляет — const device &device = queue.get_device();
76 Объявляет — const context &context = queue.get_context();
78 Объявляет — size_t threads = device.compute_units();
80 Объявляет — const size_t minimum_block_size = 2048;
81 Если (m_size / threads < minimum_block_size)
82   Записывает в threads значение static_cast<size_t>( (std::max)( std::ceil(float(m_size) / minimum_block_size), 1.0f ) )
91 Объявляет — ::boost::compute::vector<ulong_> counts(threads, context);
94 Вызывает set_arg(m_size_arg, static_cast<ulong_>(m_size))
95 Вызывает set_arg(m_counts_arg, counts.get_buffer())
96 Вызывает exec_1d(queue, 0, threads, 1)
99 Объявляет — std::vector<ulong_> host_counts(threads);
100 Вызывает ::boost::compute::copy(counts.begin(), counts.end(), host_counts.begin(), queue)
103 Возвращает std::accumulate(host_counts.begin(), host_counts.end(), size_t(0))
```

<a id="sym-1627537"></a>

## boost::compute::detail::count_if_with_threads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/count_if_with_threads.hpp, строка 115 · function

```
size_t boost::compute::detail::count_if_with_threads(InputIterator first,InputIterator last,Predicate predicate,command_queue & queue)
```

AST · строки 115–123

```
120 Объявляет — count_if_with_threads_kernel<InputIterator, Predicate> kernel;
121 Вызывает kernel.set_args(first, last, predicate)
122 Возвращает kernel.exec(queue)
```

<a id="sym-1627538"></a>

## boost::compute::detail::find_extrema

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/find_extrema.hpp, строка 25 · function

```
InputIterator boost::compute::detail::find_extrema(InputIterator first,InputIterator last,Compare compare,const bool find_minimum,command_queue & queue)
```

AST · строки 25–64

```
31 Объявляет — size_t count = iterator_range_size(first, last);
34 Если (count == 0 || count == 1)
35   Возвращает first
38 Объявляет — const device &device = queue.get_device();
41 Если (device.type() & device::cpu)
42   Возвращает find_extrema_on_cpu(first, last, compare, find_minimum, queue)
47 Если (count < 512)
49   Возвращает serial_find_extrema(first, last, compare, find_minimum, queue)
52 Если (find_extrema_with_reduce_requirements_met(first, last, queue))
54   Возвращает find_extrema_with_reduce(first, last, compare, find_minimum, queue)
59 Ветка препроцессора — #ifndef BOOST_COMPUTE_CL_VERSION_1_1
60   Возвращает serial_find_extrema(first, last, compare, find_minimum, queue)
63 Возвращает find_extrema_with_atomics(first, last, compare, find_minimum, queue)
```

<a id="sym-1627539"></a>

## boost::compute::detail::find_extrema_on_cpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/find_extrema_on_cpu.hpp, строка 27 · function

```
InputIterator boost::compute::detail::find_extrema_on_cpu(InputIterator first,InputIterator last,Compare compare,const bool find_minimum,command_queue & queue)
```

AST · строки 27–132

```
33 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
34 Операция — typedef typename std::iterator_traits<InputIterator>::difference_type difference_type;
35 Объявляет — size_t count = iterator_range_size(first, last);
37 Объявляет — const device &device = queue.get_device();
38 Объявляет — const uint_ compute_units = queue.get_device().compute_units();
40 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
42 Объявляет — std::string cache_key = "__boost_find_extrema_cpu_" + boost::lexical_cast<std::string>(sizeof(input_type));
48 Объявляет — uint_ serial_find_extrema_threshold = parameters->get( cache_key, "serial_find_extrema_threshold", 16384 * sizeof(input_type) );
53 Записывает в serial_find_extrema_threshold значение (std::max)(serial_find_extrema_threshold, uint_(2 * compute_units))
56 Объявляет — const context &context = queue.get_context();
57 Если (count < serial_find_extrema_threshold)
58   Возвращает serial_find_extrema(first, last, compare, find_minimum, queue)
61 Объявляет — meta_kernel k("find_extrema_on_cpu");
62 Объявляет — buffer output(context, sizeof(input_type) * compute_units);
63 Объявляет — buffer output_idx( context, sizeof(uint_) * compute_units, buffer::read_write | buffer::alloc_host_ptr );
68 Объявляет — size_t count_arg = k.add_arg<uint_>("count");
69 Объявляет — size_t output_arg = k.add_arg<input_type *>(memory_object::global_memory, "output");
71 Объявляет — size_t output_idx_arg = k.add_arg<uint_ *>(memory_object::global_memory, "output_idx");
74 Операция — k << "uint block = " << "(uint)ceil(((float)count)/get_global_size(0));\n" << "uint index = get_global_id(0) * block;\n" << "uint end = min(count, index + block);\n" << "uint value_index = index;\n" << k.decl<input_type>("value") << " = " << first[k.var<uint_>("index")] << ";\n" << "index++;\n" << "while(index < end){\n" << k.decl<input_type>("candidate") << " = " << first[k.var<uint_>("index")] << ";\n" << "#ifndef BOOST_COMPUTE_FIND_MAXIMUM\n" << "bool compare = " << compare(k.var<input_type>("candidate"), k.var<input_type>("value")) << ";\n" << "#else\n" << "bool compare = " << compare(k.var<input_type>("value"), k.var<input_type>("candidate")) << ";\n" << "#endif\n" << "value = compare ? candidate : value;\n" << "value_index = compare ? index : value_index;\n" << "index++;\n" << "}\n" << "output[get_global_id(0)] = value;\n" << "output_idx[get_global_id(0)] = value_index;\n"
101 Объявляет — size_t global_work_size = compute_units;
102 Объявляет — std::string options;
103 Если (!find_minimum)
104   Записывает в options значение "-DBOOST_COMPUTE_FIND_MAXIMUM"
106 Объявляет — kernel kernel = k.compile(context, options);
108 Вызывает kernel.set_arg(count_arg, static_cast<uint_>(count))
109 Вызывает kernel.set_arg(output_arg, output)
110 Вызывает kernel.set_arg(output_idx_arg, output_idx)
111 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, global_work_size, 0)
113 Объявляет — buffer_iterator<input_type> result = serial_find_extrema( make_buffer_iterator<input_type>(output), make_buffer_iterator<input_type>(output, global_work_size), compare, find_minimum, queue );
121 Объявляет — uint_* output_idx_host_ptr = static_cast<uint_*>( queue.enqueue_map_buffer( output_idx, command_queue::map_read, 0, global_work_size * sizeof(uint_) ) );
129 Объявляет — difference_type extremum_idx = static_cast<difference_type>(*(output_idx_host_ptr + result.get_index()));
131 Возвращает first + extremum_idx
```

<a id="sym-1627540"></a>

## boost::compute::detail::find_extrema_with_atomics

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/find_extrema_with_atomics.hpp, строка 26 · function

```
InputIterator boost::compute::detail::find_extrema_with_atomics(InputIterator first,InputIterator last,Compare compare,const bool find_minimum,command_queue & queue)
```

AST · строки 26–102

```
32 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
33 Операция — typedef typename std::iterator_traits<InputIterator>::difference_type difference_type;
35 Объявляет — const context &context = queue.get_context();
37 Объявляет — meta_kernel k("find_extrema");
38 Объявляет — atomic_cmpxchg<uint_> atomic_cmpxchg_uint;
40 Операция — k << "const uint gid = get_global_id(0);\n" << "uint old_index = *index;\n" << k.decl<value_type>("old") << " = " << first[k.var<uint_>("old_index")] << ";\n" << k.decl<value_type>("new") << " = " << first[k.var<uint_>("gid")] << ";\n" << k.decl<bool>("compare_result") << ";\n" << "#ifdef BOOST_COMPUTE_FIND_MAXIMUM\n" << "while(" << "(compare_result = " << compare(k.var<value_type>("old"), k.var<value_type>("new")) << ")" << " || (!(compare_result" << " || " << compare(k.var<value_type>("new"), k.var<value_type>("old")) << ") " "&& gid < old_index)){\n" << "#else\n" << // while condition explained for minimum case with less (<) // as comparison function: // while(new_value < old_value // OR (new_value == old_value AND new_index < old_index)) "while(" << "(compare_result = " << compare(k.var<value_type>("new"), k.var<value_type>("old")) << ")" << " || (!(compare_result" << " || " << compare(k.var<value_type>("old"), k.var<value_type>("new")) << ") " "&& gid < old_index)){\n" << "#endif\n" << "  if(" << atomic_cmpxchg_uint(k.var<uint_ *>("index"), k.var<uint_>("old_index"), k.var<uint_>("gid")) << " == old_index)\n" << "      break;\n" << "  else\n" << "    old_index = *index;\n" << "old = " << first[k.var<uint_>("old_index")] << ";\n" << "}\n"
81 Объявляет — size_t index_arg_index = k.add_arg<uint_ *>(memory_object::global_memory, "index");
83 Объявляет — std::string options;
84 Если (!find_minimum)
85   Записывает в options значение "-DBOOST_COMPUTE_FIND_MAXIMUM"
87 Объявляет — kernel kernel = k.compile(context, options);
90 Объявляет — scalar<uint_> index(context);
91 Вызывает kernel.set_arg(index_arg_index, index.get_buffer())
94 Вызывает index.write(0, queue)
97 Объявляет — size_t count = iterator_range_size(first, last);
98 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, count, 0)
101 Возвращает first + static_cast<difference_type>(index.read(queue))
```

<a id="sym-1627541"></a>

## boost::compute::detail::find_extrema_with_reduce_requirements_met

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/find_extrema_with_reduce.hpp, строка 33 · function

```
bool boost::compute::detail::find_extrema_with_reduce_requirements_met(InputIterator first,InputIterator last,command_queue & queue)
```

AST · строки 33–73

```
37 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
39 Объявляет — const device &device = queue.get_device();
43 Если (device.get_info<CL_DEVICE_LOCAL_MEM_TYPE>() != CL_LOCAL)
45   Возвращает false
48 Объявляет — const size_t max_work_group_size = device.get_info<CL_DEVICE_MAX_WORK_GROUP_SIZE>();
50 Объявляет — const size_t local_mem_size = device.get_info<CL_DEVICE_LOCAL_MEM_SIZE>();
52 Объявляет — std::string cache_key = std::string("__boost_find_extrema_reduce_") + type_name<input_type>();
55 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
59 Объявляет — size_t work_group_size = parameters->get(cache_key, "wgsize", 256);
61 Записывает в work_group_size значение (std::min)(max_work_group_size, work_group_size)
64 Объявляет — size_t required_local_mem_size = 0;
66 Обновляет required_local_mem_size операцией += с sizeof(uint_) * work_group_size
68 Обновляет required_local_mem_size операцией += с sizeof(input_type) * work_group_size
72 Возвращает ((required_local_mem_size * 4) <= local_mem_size)
```

<a id="sym-1627542"></a>

## boost::compute::detail::find_extrema_with_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/find_extrema_with_reduce.hpp, строка 82 · function

```
void boost::compute::detail::find_extrema_with_reduce(InputIterator input,vector<uint_>::iterator input_idx,size_t count,ResultIterator result,vector<uint_>::iterator result_idx,size_t work_groups_no,size_t work_group_size,Compare compare,const bool find_minimum,const bool use_input_idx,command_queue & queue)
```

AST · строки 82–228

```
94 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
96 Объявляет — const context &context = queue.get_context();
98 Объявляет — meta_kernel k("find_extrema_reduce");
99 Объявляет — size_t count_arg = k.add_arg<uint_>("count");
100 Объявляет — size_t block_arg = k.add_arg<input_type *>(memory_object::local_memory, "block");
101 Объявляет — size_t block_idx_arg = k.add_arg<uint_ *>(memory_object::local_memory, "block_idx");
103 Операция — k << // Work item global id k.decl<const uint_>("gid") << " = get_global_id(0);\n" << // Index of element that will be read from input buffer k.decl<uint_>("idx") << " = gid;\n" << k.decl<input_type>("acc") << ";\n" << k.decl<uint_>("acc_idx") << ";\n" << "if(gid < count) {\n" << // Real index of currently best element "#ifdef BOOST_COMPUTE_USE_INPUT_IDX\n" << k.var<uint_>("acc_idx") << " = " << input_idx[k.var<uint_>("idx")] << ";\n" << "#else\n" << k.var<uint_>("acc_idx") << " = idx;\n" << "#endif\n" << // Init accumulator with first[get_global_id(0)] "acc = " << input[k.var<uint_>("idx")] << ";\n" << "idx += get_global_size(0);\n" << "}\n" << k.decl<bool>("compare_result") << ";\n" << k.decl<bool>("equal") << ";\n\n" << "while( idx < count ){\n" << // Next element k.decl<input_type>("next") << " = " << input[k.var<uint_>("idx")] << ";\n" << "#ifdef BOOST_COMPUTE_USE_INPUT_IDX\n" << k.decl<uint_>("next_idx") << " = " << input_idx[k.var<uint_>("idx")] << ";\n" << "#endif\n" << // Comparison between currently best element (acc) and next element "#ifdef BOOST_COMPUTE_FIND_MAXIMUM\n" << "compare_result = " << compare(k.var<input_type>("next"), k.var<input_type>("acc")) << ";\n" << "# ifdef BOOST_COMPUTE_USE_INPUT_IDX\n" << "equal = !compare_result && !" << compare(k.var<input_type>("acc"), k.var<input_type>("next")) << ";\n" << "# endif\n" << "#else\n" << "compare_result = " << compare(k.var<input_type>("acc"), k.var<input_type>("next")) << ";\n" << "# ifdef BOOST_COMPUTE_USE_INPUT_IDX\n" << "equal = !compare_result && !" << compare(k.var<input_type>("next"), k.var<input_type>("acc")) << ";\n" << "# endif\n" << "#endif\n" << // save the winner "acc = compare_result ? acc : next;\n" << "#ifdef BOOST_COMPUTE_USE_INPUT_IDX\n" << "acc_idx = compare_result ? " << "acc_idx : " << "(equal ? min(acc_idx, next_idx) : next_idx);\n" << "#else\n" << "acc_idx = compare_result ? acc_idx : idx;\n" << "#endif\n" << "idx += get_global_size(0);\n" << "}\n\n" << // Work item local id k.decl<const uint_>("lid") << " = get_local_id(0);\n" << "block[lid] = acc;\n" << "block_idx[lid] = acc_idx;\n" << "barrier(CLK_LOCAL_MEM_FENCE);\n" << k.decl<uint_>("group_offset") << " = count - (get_local_size(0) * get_group_id(0));\n\n"
174 Операция — k << "#pragma unroll\n" "for(" << k.decl<uint_>("offset") << " = " << uint_(work_group_size) << " / 2; offset > 0; " << "offset = offset / 2) {\n" << "if((lid < offset) && ((lid + offset) < group_offset)) { \n" << k.decl<input_type>("mine") << " = block[lid];\n" << k.decl<input_type>("other") << " = block[lid+offset];\n" << "#ifdef BOOST_COMPUTE_FIND_MAXIMUM\n" << "compare_result = " << compare(k.var<input_type>("other"), k.var<input_type>("mine")) << ";\n" << "equal = !compare_result && !" << compare(k.var<input_type>("mine"), k.var<input_type>("other")) << ";\n" << "#else\n" << "compare_result = " << compare(k.var<input_type>("mine"), k.var<input_type>("other")) << ";\n" << "equal = !compare_result && !" << compare(k.var<input_type>("other"), k.var<input_type>("mine")) << ";\n" << "#endif\n" << "block[lid] = compare_result ? mine : other;\n" << k.decl<uint_>("mine_idx") << " = block_idx[lid];\n" << k.decl<uint_>("other_idx") << " = block_idx[lid+offset];\n" << "block_idx[lid] = compare_result ? " << "mine_idx : " << "(equal ? min(mine_idx, other_idx) : other_idx);\n" << "}\n" "barrier(CLK_LOCAL_MEM_FENCE);\n" << "}\n\n" << // write block result to global output "if(lid == 0){\n" << result[k.var<uint_>("get_group_id(0)")] << " = block[0];\n" << result_idx[k.var<uint_>("get_group_id(0)")] << " = block_idx[0];\n" << "}"
210 Объявляет — std::string options;
211 Если (!find_minimum)
212   Записывает в options значение "-DBOOST_COMPUTE_FIND_MAXIMUM"
214 Если (use_input_idx)
215   Обновляет options операцией += с " -DBOOST_COMPUTE_USE_INPUT_IDX"
218 Объявляет — kernel kernel = k.compile(context, options);
220 Вызывает kernel.set_arg(count_arg, static_cast<uint_>(count))
221 Вызывает kernel.set_arg(block_arg, local_buffer<input_type>(work_group_size))
222 Вызывает kernel.set_arg(block_idx_arg, local_buffer<uint_>(work_group_size))
224 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, work_groups_no * work_group_size, work_group_size)
```

<a id="sym-1627543"></a>

## boost::compute::detail::find_extrema_with_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/find_extrema_with_reduce.hpp, строка 231 · function

```
void boost::compute::detail::find_extrema_with_reduce(InputIterator input,size_t count,ResultIterator result,vector<uint_>::iterator result_idx,size_t work_groups_no,size_t work_group_size,Compare compare,const bool find_minimum,command_queue & queue)
```

AST · строки 231–247

```
242 Объявляет — buffer_iterator<uint_> dummy = result_idx;
243 Возвращает find_extrema_with_reduce( input, dummy, count, result, result_idx, work_groups_no, work_group_size, compare, find_minimum, false, queue )
```

<a id="sym-1627544"></a>

## boost::compute::detail::find_extrema_with_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/find_extrema_with_reduce.hpp, строка 251 · function

```
InputIterator boost::compute::detail::find_extrema_with_reduce(InputIterator first,InputIterator last,Compare compare,const bool find_minimum,command_queue & queue)
```

AST · строки 251–326

```
257 Операция — typedef typename std::iterator_traits<InputIterator>::difference_type difference_type;
258 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
260 Объявляет — const context &context = queue.get_context();
261 Объявляет — const device &device = queue.get_device();
264 Объявляет — const size_t compute_units_no = device.get_info<CL_DEVICE_MAX_COMPUTE_UNITS>();
265 Объявляет — const size_t max_work_group_size = device.get_info<CL_DEVICE_MAX_WORK_GROUP_SIZE>();
267 Объявляет — const size_t count = detail::iterator_range_size(first, last);
269 Объявляет — std::string cache_key = std::string("__boost_find_extrema_with_reduce_") + type_name<input_type>();
273 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
278 Объявляет — size_t work_group_size = parameters->get(cache_key, "wgsize", 256);
279 Объявляет — size_t work_groups_per_cu = parameters->get(cache_key, "wgpcu", 100);
282 Записывает в work_group_size значение (std::min)(max_work_group_size, work_group_size)
283 Объявляет — size_t work_groups_no = compute_units_no * work_groups_per_cu;
284 Записывает в work_groups_no значение (std::min)( work_groups_no, static_cast<size_t>(std::ceil(float(count) / work_group_size)) )
293 Объявляет — vector<input_type> candidates(work_groups_no, context);
294 Объявляет — vector<uint_> candidates_idx(work_groups_no, context);
297 Вызывает find_extrema_with_reduce( first, count, candidates.begin(), candidates_idx.begin(), work_groups_no, work_group_size, compare, find_minimum, queue )
305 Объявляет — vector<input_type, ::boost::compute::pinned_allocator<input_type> > result(1, context);
307 Объявляет — vector<uint_, ::boost::compute::pinned_allocator<uint_> > result_idx(1, context);
311 Вызывает find_extrema_with_reduce( candidates.begin(), candidates_idx.begin(), work_groups_no, result.begin(), result_idx.begin(), 1, work_group_size, compare, find_minimum, true, queue )
317 Объявляет — uint_* result_idx_host_ptr = static_cast<uint_*>( queue.enqueue_map_buffer( result_idx.get_buffer(), command_queue::map_read, 0, sizeof(uint_) ) );
325 Возвращает first + static_cast<difference_type>(*result_idx_host_ptr)
```

<a id="sym-1627545"></a>

## boost::compute::detail::find_extrema_with_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/find_extrema_with_reduce.hpp, строка 329 · function

```
InputIterator boost::compute::detail::find_extrema_with_reduce(InputIterator first,InputIterator last,::boost::compute::less<typename std::iterator_traits<InputIterator>::value_type> compare,const bool find_minimum,command_queue & queue)
```

AST · строки 329–438

```
340 Операция — typedef typename std::iterator_traits<InputIterator>::difference_type difference_type;
341 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
343 Объявляет — const context &context = queue.get_context();
344 Объявляет — const device &device = queue.get_device();
347 Объявляет — const size_t compute_units_no = device.get_info<CL_DEVICE_MAX_COMPUTE_UNITS>();
348 Объявляет — const size_t max_work_group_size = device.get_info<CL_DEVICE_MAX_WORK_GROUP_SIZE>();
350 Объявляет — const size_t count = detail::iterator_range_size(first, last);
352 Объявляет — std::string cache_key = std::string("__boost_find_extrema_with_reduce_") + type_name<input_type>();
356 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
361 Объявляет — size_t work_group_size = parameters->get(cache_key, "wgsize", 256);
362 Объявляет — size_t work_groups_per_cu = parameters->get(cache_key, "wgpcu", 64);
365 Записывает в work_group_size значение (std::min)(max_work_group_size, work_group_size)
366 Объявляет — size_t work_groups_no = compute_units_no * work_groups_per_cu;
367 Записывает в work_groups_no значение (std::min)( work_groups_no, static_cast<size_t>(std::ceil(float(count) / work_group_size)) )
377 Объявляет — vector<input_type, ::boost::compute::pinned_allocator<input_type> > candidates(work_groups_no, context);
379 Объявляет — vector<uint_, ::boost::compute::pinned_allocator <uint_> > candidates_idx(work_groups_no, context);
383 Вызывает find_extrema_with_reduce( first, count, candidates.begin(), candidates_idx.begin(), work_groups_no, work_group_size, compare, find_minimum, queue )
391 Объявляет — input_type* candidates_host_ptr = static_cast<input_type*>( queue.enqueue_map_buffer( candidates.get_buffer(), command_queue::map_read, 0, work_groups_no * sizeof(input_type) ) );
399 Объявляет — uint_* candidates_idx_host_ptr = static_cast<uint_*>( queue.enqueue_map_buffer( candidates_idx.get_buffer(), command_queue::map_read, 0, work_groups_no * sizeof(uint_) ) );
407 Объявляет — input_type* i = candidates_host_ptr;
408 Объявляет — uint_* idx = candidates_idx_host_ptr;
409 Объявляет — uint_* extremum_idx = idx;
410 Объявляет — input_type extremum = *candidates_host_ptr;
411 Операция — i++
411 Операция — idx++
414 Если (!find_minimum)
415   Цикл с условием — while(idx != (candidates_idx_host_ptr + work_groups_no))
416     Объявляет — input_type next = *i;
417     Объявляет — bool compare_result = next > extremum;
418     Объявляет — bool equal = next == extremum;
419     Записывает в extremum значение compare_result ? next : extremum
420     Записывает в extremum_idx значение compare_result ? idx : extremum_idx
421     Записывает в extremum_idx значение equal ? ((*extremum_idx < *idx) ? extremum_idx : idx) : extremum_idx
422     Операция — idx++, i++
425 Иначе
426   Цикл с условием — while(idx != (candidates_idx_host_ptr + work_groups_no))
427     Объявляет — input_type next = *i;
428     Объявляет — bool compare_result = next < extremum;
429     Объявляет — bool equal = next == extremum;
430     Записывает в extremum значение compare_result ? next : extremum
431     Записывает в extremum_idx значение compare_result ? idx : extremum_idx
432     Записывает в extremum_idx значение equal ? ((*extremum_idx < *idx) ? extremum_idx : idx) : extremum_idx
433     Операция — idx++, i++
437 Возвращает first + static_cast<difference_type>(*extremum_idx)
```

<a id="sym-1627546"></a>

## boost::compute::detail::find_if_with_atomics_one_vpt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/find_if_with_atomics.hpp, строка 31 · function

```
InputIterator boost::compute::detail::find_if_with_atomics_one_vpt(InputIterator first,InputIterator last,UnaryPredicate predicate,const size_t count,command_queue & queue)
```

AST · строки 31–64

```
37 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
38 Операция — typedef typename std::iterator_traits<InputIterator>::difference_type difference_type;
40 Объявляет — const context &context = queue.get_context();
42 Объявляет — detail::meta_kernel k("find_if");
43 Объявляет — size_t index_arg = k.add_arg<int *>(memory_object::global_memory, "index");
44 Объявляет — atomic_min<uint_> atomic_min_uint;
46 Операция — k << k.decl<const uint_>("i") << " = get_global_id(0);\n" << k.decl<const value_type>("value") << "=" << first[k.var<const uint_>("i")] << ";\n" << "if(" << predicate(k.var<const value_type>("value")) << "){\n" << "    " << atomic_min_uint(k.var<uint_ *>("index"), k.var<uint_>("i")) << ";\n" << "}\n"
53 Объявляет — kernel kernel = k.compile(context);
55 Объявляет — scalar<uint_> index(context);
56 Вызывает kernel.set_arg(index_arg, index.get_buffer())
59 Вызывает index.write(static_cast<uint_>(count), queue)
60 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, count, 0)
63 Возвращает first + static_cast<difference_type>(index.read(queue))
```

<a id="sym-1627547"></a>

## boost::compute::detail::find_if_with_atomics_multiple_vpt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/find_if_with_atomics.hpp, строка 67 · function

```
InputIterator boost::compute::detail::find_if_with_atomics_multiple_vpt(InputIterator first,InputIterator last,UnaryPredicate predicate,const size_t count,const size_t vpt,command_queue & queue)
```

AST · строки 67–154

```
74 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
75 Операция — typedef typename std::iterator_traits<InputIterator>::difference_type difference_type;
77 Объявляет — const context &context = queue.get_context();
78 Объявляет — const device &device = queue.get_device();
80 Объявляет — detail::meta_kernel k("find_if");
81 Объявляет — size_t index_arg = k.add_arg<uint_ *>(memory_object::global_memory, "index");
82 Объявляет — size_t count_arg = k.add_arg<const uint_>("count");
83 Объявляет — size_t vpt_arg = k.add_arg<const uint_>("vpt");
84 Объявляет — atomic_min<uint_> atomic_min_uint;
87 Если (device.type() & device::gpu)
88   Операция — k << k.decl<const uint_>("lsize") << " = get_local_size(0);\n" << k.decl<uint_>("id") << " = get_local_id(0) + get_group_id(0) * lsize * vpt;\n" << k.decl<const uint_>("end") << " = min(" << "id + (lsize *" << k.var<uint_>("vpt") << ")," << "count" << ");\n" << // checking if the index is already found "__local uint local_index;\n" << "if(get_local_id(0) == 0){\n" << "    local_index = *index;\n " << "};\n" << "barrier(CLK_LOCAL_MEM_FENCE);\n" << "if(local_index < id){\n" << "    return;\n" << "}\n" << "while(id < end){\n" << "    " << k.decl<const value_type>("value") << " = " << first[k.var<const uint_>("id")] << ";\n" "    if(" << predicate(k.var<const value_type>("value")) << "){\n" << "        " << atomic_min_uint(k.var<uint_ *>("index"), k.var<uint_>("id")) << ";\n" << "        return;\n" "    }\n" << "    id+=lsize;\n" << "}\n"
118 Иначе
119   Операция — k << k.decl<uint_>("id") << " = get_global_id(0) * " << k.var<uint_>("vpt") << ";\n" << k.decl<const uint_>("end") << " = min(" << "id + " << k.var<uint_>("vpt") << "," << "count" << ");\n" << "while(id < end && (*index) > id){\n" << "    " << k.decl<const value_type>("value") << " = " << first[k.var<const uint_>("id")] << ";\n" "    if(" << predicate(k.var<const value_type>("value")) << "){\n" << "        " << atomic_min_uint(k.var<uint_ *>("index"), k.var<uint_>("id")) << ";\n" << "        return;\n" << "    }\n" << "    id++;\n" << "}\n"
137 Объявляет — kernel kernel = k.compile(context);
139 Объявляет — scalar<uint_> index(context);
140 Вызывает kernel.set_arg(index_arg, index.get_buffer())
141 Вызывает kernel.set_arg(count_arg, static_cast<uint_>(count))
142 Вызывает kernel.set_arg(vpt_arg, static_cast<uint_>(vpt))
145 Вызывает index.write(static_cast<uint_>(count), queue)
147 Объявляет — const size_t global_wg_size = static_cast<size_t>( std::ceil(float(count) / vpt) );
150 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, global_wg_size, 0)
153 Возвращает first + static_cast<difference_type>(index.read(queue))
```

<a id="sym-1627548"></a>

## boost::compute::detail::find_if_with_atomics

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/find_if_with_atomics.hpp, строка 158 · function

```
InputIterator boost::compute::detail::find_if_with_atomics(InputIterator first,InputIterator last,UnaryPredicate predicate,command_queue & queue)
```

AST · строки 158–207

```
163 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
165 Объявляет — size_t count = detail::iterator_range_size(first, last);
166 Если (count == 0)
167   Возвращает last
170 Объявляет — const device &device = queue.get_device();
173 Объявляет — std::string cache_key = std::string("__boost_find_if_with_atomics_") + type_name<value_type>();
175 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
180 Если (device.type() & device::gpu)
181   Объявляет — const size_t one_vpt_threshold = parameters->get(cache_key, "one_vpt_threshold", 1048576);
183   Если (count <= one_vpt_threshold)
184     Возвращает find_if_with_atomics_one_vpt( first, last, predicate, count, queue )
191 Объявляет — size_t vpt;
192 Если (device.type() & device::gpu)
194   Записывает в vpt значение parameters->get(cache_key, "vpt", 32)
195 Иначе
197   Объявляет — const size_t max_compute_units = device.get_info<CL_DEVICE_MAX_COMPUTE_UNITS>();
199   Записывает в vpt значение static_cast<size_t>( std::ceil(float(count) / max_compute_units) )
204 Возвращает find_if_with_atomics_multiple_vpt( first, last, predicate, count, vpt, queue )
```

<a id="sym-1627549"></a>

## boost::compute::detail::inplace_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/inplace_reduce.hpp, строка 28 · function

```
void boost::compute::detail::inplace_reduce(Iterator first,Iterator last,BinaryFunction function,command_queue & queue)
```

AST · строки 28–130

```
33 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
37 Объявляет — size_t input_size = iterator_range_size(first, last);
38 Если (input_size < 2)
39   Завершает вызов без значения
42 Объявляет — const context &context = queue.get_context();
44 Объявляет — size_t block_size = 64;
45 Объявляет — size_t values_per_thread = 8;
46 Объявляет — size_t block_count = input_size / (block_size * values_per_thread);
47 Если (block_count * block_size * values_per_thread != input_size)
48   Операция — block_count++
50 Объявляет — vector<value_type> output(block_count, context);
52 Объявляет — meta_kernel k("inplace_reduce");
53 Объявляет — size_t input_arg = k.add_arg<value_type *>(memory_object::global_memory, "input");
54 Объявляет — size_t input_size_arg = k.add_arg<const uint_>("input_size");
55 Объявляет — size_t output_arg = k.add_arg<value_type *>(memory_object::global_memory, "output");
56 Объявляет — size_t scratch_arg = k.add_arg<value_type *>(memory_object::local_memory, "scratch");
57 Операция — k << "const uint gid = get_global_id(0);\n" << "const uint lid = get_local_id(0);\n" << "const uint values_per_thread =\n" << uint_(values_per_thread) << ";\n" << // thread reduce "const uint index = gid * values_per_thread;\n" << "if(index < input_size){\n" << k.decl<value_type>("sum") << " = input[index];\n" << "for(uint i = 1;\n" << "i < values_per_thread && (index + i) < input_size;\n" << "i++){\n" << "    sum = " << function(k.var<value_type>("sum"), k.var<value_type>("input[index+i]")) << ";\n" << "}\n" << "scratch[lid] = sum;\n" << "}\n" << // local reduce "for(uint i = 1; i < get_local_size(0); i <<= 1){\n" << "    barrier(CLK_LOCAL_MEM_FENCE);\n" << "    uint mask = (i << 1) - 1;\n" << "    uint next_index = (gid + i) * values_per_thread;\n" "    if((lid & mask) == 0 && next_index < input_size){\n" << "        scratch[lid] = " << function(k.var<value_type>("scratch[lid]"), k.var<value_type>("scratch[lid+i]")) << ";\n" << "    }\n" << "}\n" << // write output for block "if(lid == 0){\n" << "    output[get_group_id(0)] = scratch[0];\n" << "}\n"
95 Объявляет — const buffer *input_buffer = &first.get_buffer();
96 Объявляет — const buffer *output_buffer = &output.get_buffer();
98 Объявляет — kernel kernel = k.compile(context);
100 Цикл с условием — while(input_size > 1)
101   Вызывает kernel.set_arg(input_arg, *input_buffer)
102   Вызывает kernel.set_arg(input_size_arg, static_cast<uint_>(input_size))
103   Вызывает kernel.set_arg(output_arg, *output_buffer)
104   Вызывает kernel.set_arg(scratch_arg, local_buffer<value_type>(block_size))
106   Вызывает queue.enqueue_1d_range_kernel(kernel, 0, block_count * block_size, block_size)
111   Записывает в input_size значение static_cast<size_t>( std::ceil(float(input_size) / (block_size * values_per_thread) ) )
117   Записывает в block_count значение input_size / (block_size * values_per_thread)
118   Если (block_count * block_size * values_per_thread != input_size)
119     Операция — block_count++
121   Вызывает std::swap(input_buffer, output_buffer)
124 Если (input_buffer != &first.get_buffer())
125   Вызывает ::boost::compute::copy(output.begin(), output.begin() + 1, first, queue)
```

<a id="sym-1627550"></a>

## boost::compute::detail::serial_insertion_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/insertion_sort.hpp, строка 26 · function

```
void boost::compute::detail::serial_insertion_sort(Iterator first,Iterator last,Compare compare,command_queue & queue)
```

AST · строки 26–72

```
31 Операция — typedef typename std::iterator_traits<Iterator>::value_type T;
33 Объявляет — size_t count = iterator_range_size(first, last);
34 Если (count < 2)
35   Завершает вызов без значения
38 Объявляет — meta_kernel k("serial_insertion_sort");
39 Объявляет — size_t local_data_arg = k.add_arg<T *>(memory_object::local_memory, "data");
40 Объявляет — size_t count_arg = k.add_arg<uint_>("n");
42 Операция — k << // copy data to local memory "for(uint i = 0; i < n; i++){\n" << "    data[i] = " << first[k.var<uint_>("i")] << ";\n" "}\n" // sort data in local memory "for(uint i = 1; i < n; i++){\n" << "    " << k.decl<const T>("value") << " = data[i];\n" << "    uint pos = i;\n" << "    while(pos > 0 && " << compare(k.var<const T>("value"), k.var<const T>("data[pos-1]")) << "){\n" << "        data[pos] = data[pos-1];\n" << "        pos--;\n" << "    }\n" << "    data[pos] = value;\n" << "}\n" << // copy sorted data to output "for(uint i = 0; i < n; i++){\n" << "    " << first[k.var<uint_>("i")] << " = data[i];\n" "}\n"
66 Объявляет — const context &context = queue.get_context();
67 Объявляет — ::boost::compute::kernel kernel = k.compile(context);
68 Вызывает kernel.set_arg(local_data_arg, local_buffer<T>(count))
69 Вызывает kernel.set_arg(count_arg, static_cast<uint_>(count))
71 Вызывает queue.enqueue_task(kernel)
```

<a id="sym-1627551"></a>

## boost::compute::detail::serial_insertion_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/insertion_sort.hpp, строка 75 · function

```
void boost::compute::detail::serial_insertion_sort(Iterator first,Iterator last,command_queue & queue)
```

AST · строки 75–84

```
79 Операция — typedef typename std::iterator_traits<Iterator>::value_type T;
81 Объявляет — ::boost::compute::less<T> less;
83 Возвращает serial_insertion_sort(first, last, less, queue)
```

<a id="sym-1627552"></a>

## boost::compute::detail::serial_insertion_sort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/insertion_sort.hpp, строка 87 · function

```
void boost::compute::detail::serial_insertion_sort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,Compare compare,command_queue & queue)
```

AST · строки 87–142

```
93 Операция — typedef typename std::iterator_traits<KeyIterator>::value_type key_type;
94 Операция — typedef typename std::iterator_traits<ValueIterator>::value_type value_type;
96 Объявляет — size_t count = iterator_range_size(keys_first, keys_last);
97 Если (count < 2)
98   Завершает вызов без значения
101 Объявляет — meta_kernel k("serial_insertion_sort_by_key");
102 Объявляет — size_t local_keys_arg = k.add_arg<key_type *>(memory_object::local_memory, "keys");
103 Объявляет — size_t local_data_arg = k.add_arg<value_type *>(memory_object::local_memory, "data");
104 Объявляет — size_t count_arg = k.add_arg<uint_>("n");
106 Операция — k << // copy data to local memory "for(uint i = 0; i < n; i++){\n" << "    keys[i] = " << keys_first[k.var<uint_>("i")] << ";\n" "    data[i] = " << values_first[k.var<uint_>("i")] << ";\n" "}\n" // sort data in local memory "for(uint i = 1; i < n; i++){\n" << "    " << k.decl<const key_type>("key") << " = keys[i];\n" << "    " << k.decl<const value_type>("value") << " = data[i];\n" << "    uint pos = i;\n" << "    while(pos > 0 && " << compare(k.var<const key_type>("key"), k.var<const key_type>("keys[pos-1]")) << "){\n" << "        keys[pos] = keys[pos-1];\n" << "        data[pos] = data[pos-1];\n" << "        pos--;\n" << "    }\n" << "    keys[pos] = key;\n" << "    data[pos] = value;\n" << "}\n" << // copy sorted data to output "for(uint i = 0; i < n; i++){\n" << "    " << keys_first[k.var<uint_>("i")] << " = keys[i];\n" "    " << values_first[k.var<uint_>("i")] << " = data[i];\n" "}\n"
135 Объявляет — const context &context = queue.get_context();
136 Объявляет — ::boost::compute::kernel kernel = k.compile(context);
137 Вызывает kernel.set_arg(local_keys_arg, static_cast<uint_>(count * sizeof(key_type)), 0)
138 Вызывает kernel.set_arg(local_data_arg, static_cast<uint_>(count * sizeof(value_type)), 0)
139 Вызывает kernel.set_arg(count_arg, static_cast<uint_>(count))
141 Вызывает queue.enqueue_task(kernel)
```

<a id="sym-1627553"></a>

## boost::compute::detail::serial_insertion_sort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/insertion_sort.hpp, строка 145 · function

```
void boost::compute::detail::serial_insertion_sort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,command_queue & queue)
```

AST · строки 145–159

```
150 Операция — typedef typename std::iterator_traits<KeyIterator>::value_type key_type;
152 Вызывает serial_insertion_sort_by_key( keys_first, keys_last, values_first, boost::compute::less<key_type>(), queue )
```

<a id="sym-1627554"></a>

## boost::compute::detail::merge_path_kernel::merge_path_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_path.hpp, строка 38 · function

```
boost::compute::detail::merge_path_kernel::merge_path_kernel()
```

AST · строки 38–41

```
38 Инициализирует — : meta_kernel("merge_path")
40 Записывает в tile_size значение 4
```

<a id="sym-1627555"></a>

## boost::compute::detail::merge_path_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_path.hpp, строка 46 · function

```
void boost::compute::detail::merge_path_kernel::set_range(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator1 result_a,OutputIterator2 result_b,Compare comp)
```

AST · строки 46–77

```
54 Записывает в m_a_count значение iterator_range_size(first1, last1)
55 Записывает в m_a_count_arg значение add_arg<uint_>("a_count")
57 Записывает в m_b_count значение iterator_range_size(first2, last2)
58 Записывает в m_b_count_arg значение add_arg<uint_>("b_count")
60 Операция — *this << "uint i = get_global_id(0);\n" << "uint target = (i+1)*" << tile_size << ";\n" << "uint start = max(convert_int(0),convert_int(target)-convert_int(b_count));\n" << "uint end = min(target,a_count);\n" << "uint a_index, b_index;\n" << "while(start<end)\n" << "{\n" << "   a_index = (start + end)/2;\n" << "   b_index = target - a_index - 1;\n" << "   if(!(" << comp(first2[expr<uint_>("b_index")], first1[expr<uint_>("a_index")]) << "))\n" << "       start = a_index + 1;\n" << "   else end = a_index;\n" << "}\n" << result_a[expr<uint_>("i")] << " = start;\n" << result_b[expr<uint_>("i")] << " = target - start;\n"
```

<a id="sym-1627556"></a>

## boost::compute::detail::merge_path_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_path.hpp, строка 81 · function

```
void boost::compute::detail::merge_path_kernel::set_range(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator1 result_a,OutputIterator2 result_b)
```

AST · строки 81–91

```
88 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type;
89 Объявляет — ::boost::compute::less<value_type> less_than;
90 Вызывает set_range(first1, last1, first2, last2, result_a, result_b, less_than)
```

<a id="sym-1627557"></a>

## boost::compute::detail::merge_path_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_path.hpp, строка 93 · function

```
event boost::compute::detail::merge_path_kernel::exec(command_queue & queue)
```

AST · строки 93–103

```
95 Если ((m_a_count + m_b_count)/tile_size == 0)
96   Возвращает event()
99 Вызывает set_arg(m_a_count_arg, uint_(m_a_count))
100 Вызывает set_arg(m_b_count_arg, uint_(m_b_count))
102 Возвращает exec_1d(queue, 0, (m_a_count + m_b_count)/tile_size)
```

<a id="sym-1627558"></a>

## boost::compute::detail::merge_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_cpu.hpp, строка 27 · function

```
void boost::compute::detail::merge_blocks(KeyIterator keys_first,ValueIterator values_first,KeyIterator keys_result,ValueIterator values_result,Compare compare,size_t count,const size_t block_size,const bool sort_by_key,command_queue & queue)
```

AST · строки 27–112

```
37 Операция — (void) values_result
38 Операция — (void) values_first
40 Объявляет — meta_kernel k("merge_sort_on_cpu_merge_blocks");
41 Объявляет — size_t count_arg = k.add_arg<const uint_>("count");
42 Объявляет — size_t block_size_arg = k.add_arg<uint_>("block_size");
44 Операция — k << k.decl<uint_>("b1_start") << " = get_global_id(0) * block_size * 2;\n" << k.decl<uint_>("b1_end") << " = min(count, b1_start + block_size);\n" << k.decl<uint_>("b2_start") << " = min(count, b1_start + block_size);\n" << k.decl<uint_>("b2_end") << " = min(count, b2_start + block_size);\n" << k.decl<uint_>("result_idx") << " = b1_start;\n" << // merging block 1 and block 2 (stable) "while(b1_start < b1_end && b2_start < b2_end){\n" << "    if( " << compare(keys_first[k.var<uint_>("b2_start")], keys_first[k.var<uint_>("b1_start")]) << "){\n" << "        " << keys_result[k.var<uint_>("result_idx")] << " = " << keys_first[k.var<uint_>("b2_start")] << ";\n"
57 Если (sort_by_key)
58   Операция — k << "        " << values_result[k.var<uint_>("result_idx")] << " = " << values_first[k.var<uint_>("b2_start")] << ";\n"
62 Операция — k << "        b2_start++;\n" << "    }\n" << "    else {\n" << "        " << keys_result[k.var<uint_>("result_idx")] << " = " << keys_first[k.var<uint_>("b1_start")] << ";\n"
68 Если (sort_by_key)
69   Операция — k << "        " << values_result[k.var<uint_>("result_idx")] << " = " << values_first[k.var<uint_>("b1_start")] << ";\n"
73 Операция — k << "        b1_start++;\n" << "    }\n" << "    result_idx++;\n" << "}\n" << "while(b1_start < b1_end){\n" << "    " << keys_result[k.var<uint_>("result_idx")] << " = " << keys_first[k.var<uint_>("b1_start")] << ";\n"
81 Если (sort_by_key)
82   Операция — k << "    " << values_result[k.var<uint_>("result_idx")] << " = " << values_first[k.var<uint_>("b1_start")] << ";\n"
86 Операция — k << "    b1_start++;\n" << "    result_idx++;\n" << "}\n" << "while(b2_start < b2_end){\n" << "    " << keys_result[k.var<uint_>("result_idx")] << " = " << keys_first[k.var<uint_>("b2_start")] << ";\n"
93 Если (sort_by_key)
94   Операция — k << "    " << values_result[k.var<uint_>("result_idx")] << " = " << values_first[k.var<uint_>("b2_start")] << ";\n"
98 Операция — k << "    b2_start++;\n" << "    result_idx++;\n" << "}\n"
103 Объявляет — const context &context = queue.get_context();
104 Объявляет — ::boost::compute::kernel kernel = k.compile(context);
105 Вызывает kernel.set_arg(count_arg, static_cast<const uint_>(count))
106 Вызывает kernel.set_arg(block_size_arg, static_cast<uint_>(block_size))
108 Объявляет — const size_t global_size = static_cast<size_t>( std::ceil(float(count) / (2 * block_size)) );
111 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, global_size, 0)
```

<a id="sym-1627559"></a>

## boost::compute::detail::merge_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_cpu.hpp, строка 115 · function

```
void boost::compute::detail::merge_blocks(Iterator first,Iterator result,Compare compare,size_t count,const size_t block_size,const bool sort_by_key,command_queue & queue)
```

AST · строки 115–126

```
124 Объявляет — Iterator dummy;
125 Вызывает merge_blocks(first, dummy, result, dummy, compare, count, block_size, false, queue)
```

<a id="sym-1627560"></a>

## boost::compute::detail::dispatch_merge_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_cpu.hpp, строка 129 · function

```
void boost::compute::detail::dispatch_merge_blocks(Iterator first,Iterator result,Compare compare,size_t count,const size_t block_size,const size_t input_size_threshold,const size_t blocks_no_threshold,command_queue & queue)
```

AST · строки 129–159

```
138 Объявляет — const size_t blocks_no = static_cast<size_t>( std::ceil(float(count) / block_size) );
143 Если (blocks_no <= blocks_no_threshold && count >= input_size_threshold)
144   Объявляет — Iterator last = first + count;
145   Цикл — for(size_t i = 0; i < count; i+= 2*block_size)
147     Объявляет — Iterator first1 = (std::min)(first + i, last);
148     Объявляет — Iterator last1 = (std::min)(first1 + block_size, last);
149     Объявляет — Iterator first2 = last1;
150     Объявляет — Iterator last2 = (std::min)(first2 + block_size, last);
151     Объявляет — Iterator block_result = (std::min)(result + i, result + count);
152     Вызывает merge_with_merge_path(first1, last1, first2, last2, block_result, compare, queue)
156 Иначе
157   Вызывает merge_blocks(first, result, compare, count, block_size, false, queue)
```

<a id="sym-1627561"></a>

## boost::compute::detail::block_insertion_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_cpu.hpp, строка 162 · function

```
void boost::compute::detail::block_insertion_sort(KeyIterator keys_first,ValueIterator values_first,Compare compare,const size_t count,const size_t block_size,const bool sort_by_key,command_queue & queue)
```

AST · строки 162–222

```
170 Операция — (void) values_first
172 Операция — typedef typename std::iterator_traits<KeyIterator>::value_type K;
173 Операция — typedef typename std::iterator_traits<ValueIterator>::value_type T;
175 Объявляет — meta_kernel k("merge_sort_on_cpu_block_insertion_sort");
176 Объявляет — size_t count_arg = k.add_arg<uint_>("count");
177 Объявляет — size_t block_size_arg = k.add_arg<uint_>("block_size");
179 Операция — k << k.decl<uint_>("start") << " = get_global_id(0) * block_size;\n" << k.decl<uint_>("end") << " = min(count, start + block_size);\n" << // block insertion sort (stable) "for(uint i = start+1; i < end; i++){\n" << "    " << k.decl<const K>("key") << " = " << keys_first[k.var<uint_>("i")] << ";\n"
187 Если (sort_by_key)
188   Операция — k << "    " << k.decl<const T>("value") << " = " << values_first[k.var<uint_>("i")] << ";\n"
192 Операция — k << "    uint pos = i;\n" << "    while(pos > start && " << compare(k.var<const K>("key"), keys_first[k.var<uint_>("pos-1")]) << "){\n" << "        " << keys_first[k.var<uint_>("pos")] << " = " << keys_first[k.var<uint_>("pos-1")] << ";\n"
199 Если (sort_by_key)
200   Операция — k << "        " << values_first[k.var<uint_>("pos")] << " = " << values_first[k.var<uint_>("pos-1")] << ";\n"
204 Операция — k << "        pos--;\n" << "    }\n" << "    " << keys_first[k.var<uint_>("pos")] << " = key;\n"
208 Если (sort_by_key)
209   Операция — k << "    " << values_first[k.var<uint_>("pos")] << " = value;\n"
212 Операция — k << "}\n"
215 Объявляет — const context &context = queue.get_context();
216 Объявляет — ::boost::compute::kernel kernel = k.compile(context);
217 Вызывает kernel.set_arg(count_arg, static_cast<uint_>(count))
218 Вызывает kernel.set_arg(block_size_arg, static_cast<uint_>(block_size))
220 Объявляет — const size_t global_size = static_cast<size_t>(std::ceil(float(count) / block_size));
221 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, global_size, 0)
```

<a id="sym-1627562"></a>

## boost::compute::detail::block_insertion_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_cpu.hpp, строка 225 · function

```
void boost::compute::detail::block_insertion_sort(Iterator first,Compare compare,const size_t count,const size_t block_size,command_queue & queue)
```

AST · строки 225–234

```
232 Объявляет — Iterator dummy;
233 Вызывает block_insertion_sort(first, dummy, compare, count, block_size, false, queue)
```

<a id="sym-1627563"></a>

## boost::compute::detail::merge_sort_on_cpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_cpu.hpp, строка 238 · function

```
void boost::compute::detail::merge_sort_on_cpu(Iterator first,Iterator last,Compare compare,command_queue & queue)
```

AST · строки 238–299

```
243 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
245 Объявляет — size_t count = iterator_range_size(first, last);
246 Если (count < 2)
247   Завершает вызов без значения
250 Иначе
250   Если (count <= 512)
251     Вызывает block_insertion_sort(first, compare, count, count, queue)
252     Завершает вызов без значения
255 Объявляет — const context &context = queue.get_context();
256 Объявляет — const device &device = queue.get_device();
259 Объявляет — std::string cache_key = std::string("__boost_merge_sort_on_cpu_") + type_name<value_type>();
261 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
268 Объявляет — const size_t merge_with_path_blocks_no_threshold = parameters->get(cache_key, "merge_with_merge_path_blocks_no_threshold", 8);
270 Объявляет — const size_t merge_with_path_input_size_threshold = parameters->get(cache_key, "merge_with_merge_path_input_size_threshold", 2097152);
273 Объявляет — const size_t block_size = parameters->get(cache_key, "insertion_sort_block_size", 64);
275 Вызывает block_insertion_sort(first, compare, count, block_size, queue)
278 Объявляет — vector<value_type> temp(count, context);
279 Объявляет — bool result_in_temporary_buffer = false;
281 Цикл — for(size_t i = block_size; i < count; i *= 2)
282   Записывает в result_in_temporary_buffer значение !result_in_temporary_buffer
283   Если (result_in_temporary_buffer)
284     Вызывает dispatch_merge_blocks(first, temp.begin(), compare, count, i, merge_with_path_input_size_threshold, merge_with_path_blocks_no_threshold, queue)
288   Иначе
289     Вызывает dispatch_merge_blocks(temp.begin(), first, compare, count, i, merge_with_path_input_size_threshold, merge_with_path_blocks_no_threshold, queue)
296 Если (result_in_temporary_buffer)
297   Вызывает copy(temp.begin(), temp.end(), first, queue)
```

<a id="sym-1627564"></a>

## boost::compute::detail::merge_sort_by_key_on_cpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_cpu.hpp, строка 303 · function

```
void boost::compute::detail::merge_sort_by_key_on_cpu(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,Compare compare,command_queue & queue)
```

AST · строки 303–360

```
309 Операция — typedef typename std::iterator_traits<KeyIterator>::value_type key_type;
310 Операция — typedef typename std::iterator_traits<ValueIterator>::value_type value_type;
312 Объявляет — size_t count = iterator_range_size(keys_first, keys_last);
313 Если (count < 2)
314   Завершает вызов без значения
317 Иначе
317   Если (count <= 512)
318     Вызывает block_insertion_sort(keys_first, values_first, compare, count, count, true, queue)
320     Завершает вызов без значения
323 Объявляет — const context &context = queue.get_context();
324 Объявляет — const device &device = queue.get_device();
327 Объявляет — std::string cache_key = std::string("__boost_merge_sort_by_key_on_cpu_") + type_name<value_type>() + "_with_" + type_name<key_type>();
330 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
333 Объявляет — const size_t block_size = parameters->get(cache_key, "insertion_sort_by_key_block_size", 64);
335 Вызывает block_insertion_sort(keys_first, values_first, compare, count, block_size, true, queue)
339 Объявляет — vector<value_type> values_temp(count, context);
340 Объявляет — vector<key_type> keys_temp(count, context);
341 Объявляет — bool result_in_temporary_buffer = false;
343 Цикл — for(size_t i = block_size; i < count; i *= 2)
344   Записывает в result_in_temporary_buffer значение !result_in_temporary_buffer
345   Если (result_in_temporary_buffer)
346     Вызывает merge_blocks(keys_first, values_first, keys_temp.begin(), values_temp.begin(), compare, count, i, true, queue)
349   Иначе
350     Вызывает merge_blocks(keys_temp.begin(), values_temp.begin(), keys_first, values_first, compare, count, i, true, queue)
356 Если (result_in_temporary_buffer)
357   Вызывает copy(keys_temp.begin(), keys_temp.end(), keys_first, queue)
358   Вызывает copy(values_temp.begin(), values_temp.end(), values_first, queue)
```

<a id="sym-1627565"></a>

## boost::compute::detail::pick_bitonic_block_sort_block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_gpu.hpp, строка 29 · function

```
size_t boost::compute::detail::pick_bitonic_block_sort_block_size(size_t proposed_wg,size_t lmem_size,bool sort_by_key)
```

AST · строки 29–61

```
33 Объявляет — size_t n = proposed_wg;
35 Объявляет — size_t lmem_required = n * sizeof(KeyType);
36 Если (sort_by_key)
37   Обновляет lmem_required операцией += с n * sizeof(ValueType)
42 Цикл с условием — while(lmem_size < (lmem_required * 4) && (n > 64))
43   Обновляет n операцией /= с 2
44   Записывает в lmem_required значение n * sizeof(KeyType)
46 Цикл с условием — while(lmem_size < lmem_required && (n != 1))
47   Обновляет n операцией /= с 2
48   Если (n < 1)
48     Записывает в n значение 1
49   Записывает в lmem_required значение n * sizeof(KeyType)
52 Если (n < 2)
52   Возвращает 1
53 Иначе
53   Если (n < 4)
53     Возвращает 2
54   Иначе
54     Если (n < 8)
54       Возвращает 4
55     Иначе
55       Если (n < 16)
55         Возвращает 8
56       Иначе
56         Если (n < 32)
56           Возвращает 16
57         Иначе
57           Если (n < 64)
57             Возвращает 32
58           Иначе
58             Если (n < 128)
58               Возвращает 64
59             Иначе
59               Если (n < 256)
59                 Возвращает 128
60               Иначе
60                 Возвращает 256
```

<a id="sym-1627566"></a>

## boost::compute::detail::bitonic_block_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_gpu.hpp, строка 86 · function

```
size_t boost::compute::detail::bitonic_block_sort(KeyIterator keys_first,ValueIterator values_first,Compare compare,const size_t count,const bool sort_by_key,command_queue & queue)
```

AST · строки 86–298

```
93 Операция — typedef typename std::iterator_traits<KeyIterator>::value_type key_type;
94 Операция — typedef typename std::iterator_traits<ValueIterator>::value_type value_type;
96 Объявляет — meta_kernel k("bitonic_block_sort");
97 Объявляет — size_t count_arg = k.add_arg<const uint_>("count");
99 Объявляет — size_t local_keys_arg = k.add_arg<key_type *>(memory_object::local_memory, "lkeys");
100 Объявляет — size_t local_vals_arg = 0;
101 Если (sort_by_key)
102   Записывает в local_vals_arg значение k.add_arg<uchar_ *>(memory_object::local_memory, "lidx")
105 Операция — k << // Work item global and local ids k.decl<const uint_>("gid") << " = get_global_id(0);\n" << k.decl<const uint_>("lid") << " = get_local_id(0);\n"
111 Операция — k << k.decl<key_type>("my_key") << ";\n"
116 Если (sort_by_key)
118   Операция — k << k.decl<uchar_>("my_index") << " = (uchar)(lid);\n"
123 Операция — k << "if(gid < count) {\n" << k.var<key_type>("my_key") << " = " << keys_first[k.var<const uint_>("gid")] << ";\n" << "}\n"
130 Операция — k << "lkeys[lid] = my_key;\n"
132 Если (sort_by_key)
134   Операция — k << "lidx[lid] = my_index;\n"
137 Операция — k << k.decl<const uint_>("offset") << " = get_group_id(0) * get_local_size(0);\n" << k.decl<const uint_>("n") << " = min((uint)(get_local_size(0)),(count - offset));\n"
144 Операция — k << // check if n is power of 2 "if(((n != 0) && ((n & (~n + 1)) == n))) {\n"
149 Операция — k << // wait for keys and vals to be stored in local memory "barrier(CLK_LOCAL_MEM_FENCE);\n" << "#pragma unroll\n" << "for(" << k.decl<uint_>("length") << " = 1; " << "length < n; " << "length <<= 1" << ") {\n" << // direction of sort: false -> asc, true -> desc k.decl<bool>("direction") << "= ((lid & (length<<1)) != 0);\n" << "for(" << k.decl<uint_>("k") << " = length; " << "k > 0; " << "k >>= 1" << ") {\n" << // sibling to compare with my key k.decl<uint_>("sibling_idx") << " = lid ^ k;\n" << k.decl<key_type>("sibling_key") << " = lkeys[sibling_idx];\n" << k.decl<bool>("compare") << " = " << compare(k.var<key_type>("sibling_key"), k.var<key_type>("my_key")) << ";\n" << k.decl<bool>("equal") << " = !(compare || " << compare(k.var<key_type>("my_key"), k.var<key_type>("sibling_key")) << ");\n" << k.decl<bool>("swap") << " = compare ^ (sibling_idx < lid) ^ direction;\n" << "swap = equal ? false : swap;\n" << "my_key = swap ? sibling_key : my_key;\n"
180 Если (sort_by_key)
182   Операция — k << "my_index = swap ? lidx[sibling_idx] : my_index;\n"
185 Операция — k << "barrier(CLK_LOCAL_MEM_FENCE);\n" << "lkeys[lid] = my_key;\n"
188 Если (sort_by_key)
190   Операция — k << "lidx[lid] = my_index;\n"
193 Операция — k << "barrier(CLK_LOCAL_MEM_FENCE);\n" << "}\n" << "}\n"
201 Операция — k << "}\n" << "else { \n"
205 Операция — k << k.decl<bool>("lid_is_even") << " = (lid%2) == 0;\n" << k.decl<uint_>("oddsibling_idx") << " = " << "(lid_is_even) ? max(lid,(uint)(1)) - 1 : min(lid+1,n-1);\n" << k.decl<uint_>("evensibling_idx") << " = " << "(lid_is_even) ? min(lid+1,n-1) : max(lid,(uint)(1)) - 1;\n" << // wait for keys and vals to be stored in local memory "barrier(CLK_LOCAL_MEM_FENCE);\n" << "#pragma unroll\n" << "for(" << k.decl<uint_>("i") << " = 0; " << "i < n; " << "i++" << ") {\n" << k.decl<uint_>("sibling_idx") << " = i%2 == 0 ? evensibling_idx : oddsibling_idx;\n" << k.decl<key_type>("sibling_key") << " = lkeys[sibling_idx];\n" << k.decl<bool>("compare") << " = " << compare(k.var<key_type>("sibling_key"), k.var<key_type>("my_key")) << ";\n" << k.decl<bool>("equal") << " = !(compare || " << compare(k.var<key_type>("my_key"), k.var<key_type>("sibling_key")) << ");\n" << k.decl<bool>("swap") << " = compare ^ (sibling_idx < lid);\n" << "swap = equal ? false : swap;\n" << "my_key = swap ? sibling_key : my_key;\n"
234 Если (sort_by_key)
236   Операция — k << "my_index = swap ? lidx[sibling_idx] : my_index;\n"
239 Операция — k << "barrier(CLK_LOCAL_MEM_FENCE);\n" << "lkeys[lid] = my_key;\n"
242 Если (sort_by_key)
244   Операция — k << "lidx[lid] = my_index;\n"
247 Операция — k << "barrier(CLK_LOCAL_MEM_FENCE);\n" "}\n" << // for "}\n"
255 Операция — k << "if(gid < count) {\n" << keys_first[k.var<const uint_>("gid")] << " = " << k.var<key_type>("my_key") << ";\n"
259 Если (sort_by_key)
261   Операция — k << k.decl<value_type>("my_value") << " = " << values_first[k.var<const uint_>("offset + my_index")] << ";\n" << "barrier(CLK_GLOBAL_MEM_FENCE);\n" << values_first[k.var<const uint_>("gid")] << " = my_value;\n"
267 Операция — k << // end if "}\n"
271 Объявляет — const context &context = queue.get_context();
272 Объявляет — const device &device = queue.get_device();
273 Объявляет — ::boost::compute::kernel kernel = k.compile(context);
275 Объявляет — const size_t work_group_size = pick_bitonic_block_sort_block_size<key_type, uchar_>( kernel.get_work_group_info<size_t>( device, CL_KERNEL_WORK_GROUP_SIZE ), device.get_info<size_t>(CL_DEVICE_LOCAL_MEM_SIZE), sort_by_key );
284 Объявляет — const size_t global_size = work_group_size * static_cast<size_t>( std::ceil(float(count) / work_group_size) );
289 Вызывает kernel.set_arg(count_arg, static_cast<uint_>(count))
290 Вызывает kernel.set_arg(local_keys_arg, local_buffer<key_type>(work_group_size))
291 Если (sort_by_key)
292   Вызывает kernel.set_arg(local_vals_arg, local_buffer<uchar_>(work_group_size))
295 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, global_size, work_group_size)
297 Возвращает work_group_size
```

<a id="sym-1627567"></a>

## boost::compute::detail::block_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_gpu.hpp, строка 301 · function

```
size_t boost::compute::detail::block_sort(KeyIterator keys_first,ValueIterator values_first,Compare compare,const size_t count,const bool sort_by_key,const bool stable,command_queue & queue)
```

AST · строки 301–318

```
309 Если (stable)
311   Возвращает size_t(1)
313 Возвращает bitonic_block_sort( keys_first, values_first, compare, count, sort_by_key, queue )
```

<a id="sym-1627568"></a>

## boost::compute::detail::merge_blocks_on_gpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_gpu.hpp, строка 322 · function

```
void boost::compute::detail::merge_blocks_on_gpu(KeyIterator keys_first,ValueIterator values_first,KeyIterator out_keys_first,ValueIterator out_values_first,Compare compare,const size_t count,const size_t block_size,const bool sort_by_key,command_queue & queue)
```

AST · строки 322–465

```
332 Операция — typedef typename std::iterator_traits<KeyIterator>::value_type key_type;
333 Операция — typedef typename std::iterator_traits<ValueIterator>::value_type value_type;
335 Объявляет — meta_kernel k("merge_blocks");
336 Объявляет — size_t count_arg = k.add_arg<const uint_>("count");
337 Объявляет — size_t block_size_arg = k.add_arg<const uint_>("block_size");
339 Операция — k << // get global id k.decl<const uint_>("gid") << " = get_global_id(0);\n" << "if(gid >= count) {\n" << "return;\n" << "}\n" << k.decl<const key_type>("my_key") << " = " << keys_first[k.var<const uint_>("gid")] << ";\n"
349 Если (sort_by_key)
350   Операция — k << k.decl<const value_type>("my_value") << " = " << values_first[k.var<const uint_>("gid")] << ";\n"
355 Операция — k << // get my block idx k.decl<const uint_>("my_block_idx") << " = gid / block_size;\n" << k.decl<const bool>("my_block_idx_is_odd") << " = " << "my_block_idx & 0x1;\n" << k.decl<const uint_>("other_block_idx") << " = " << // if(my_block_idx is odd) {} else {} "my_block_idx_is_odd ? my_block_idx - 1 : my_block_idx + 1;\n" << // get ranges of my block and the other block // [my_block_start; my_block_end) // [other_block_start; other_block_end) k.decl<const uint_>("my_block_start") << " = " << "min(my_block_idx * block_size, count);\n" << // including k.decl<const uint_>("my_block_end") << " = " << "min((my_block_idx + 1) * block_size, count);\n" << // excluding k.decl<const uint_>("other_block_start") << " = " << "min(other_block_idx * block_size, count);\n" << // including k.decl<const uint_>("other_block_end") << " = " << "min((other_block_idx + 1) * block_size, count);\n" << // excluding // other block is empty, nothing to merge here "if(other_block_start == count){\n" << out_keys_first[k.var<uint_>("gid")] << " = my_key;\n"
381 Если (sort_by_key)
382   Операция — k << out_values_first[k.var<uint_>("gid")] << " = my_value;\n"
386 Операция — k << "return;\n" << "}\n" << // lower bound // left_idx - lower bound k.decl<uint_>("left_idx") << " = other_block_start;\n" << k.decl<uint_>("right_idx") << " = other_block_end;\n" << "while(left_idx < right_idx) {\n" << k.decl<uint_>("mid_idx") << " = (left_idx + right_idx) / 2;\n" << k.decl<key_type>("mid_key") << " = " << keys_first[k.var<const uint_>("mid_idx")] << ";\n" << k.decl<bool>("smaller") << " = " << compare(k.var<key_type>("mid_key"), k.var<key_type>("my_key")) << ";\n" << "left_idx = smaller ? mid_idx + 1 : left_idx;\n" << "right_idx = smaller ? right_idx :  mid_idx;\n" << "}\n" << // left_idx is found position in other block // if my_block is odd we need to get the upper bound "right_idx = other_block_end;\n" << "if(my_block_idx_is_odd && left_idx != right_idx) {\n" << k.decl<key_type>("upper_key") << " = " << keys_first[k.var<const uint_>("left_idx")] << ";\n" << "while(" << "!(" << compare(k.var<key_type>("upper_key"), k.var<key_type>("my_key")) << ") && " << "!(" << compare(k.var<key_type>("my_key"), k.var<key_type>("upper_key")) << ") && " << "left_idx < right_idx" << ")" << "{\n" << k.decl<uint_>("mid_idx") << " = (left_idx + right_idx) / 2;\n" << k.decl<key_type>("mid_key") << " = " << keys_first[k.var<const uint_>("mid_idx")] << ";\n" << k.decl<bool>("equal") << " = " << "!(" << compare(k.var<key_type>("mid_key"), k.var<key_type>("my_key")) << ") && " << "!(" << compare(k.var<key_type>("my_key"), k.var<key_type>("mid_key")) << ");\n" << "left_idx = equal ? mid_idx + 1 : left_idx + 1;\n" << "right_idx = equal ? right_idx : mid_idx;\n" << "upper_key = " << keys_first[k.var<const uint_>("left_idx")] << ";\n" << "}\n" << "}\n" << k.decl<uint_>("offset") << " = 0;\n" << "offset += gid - my_block_start;\n" << "offset += left_idx - other_block_start;\n" << "offset += min(my_block_start, other_block_start);\n" << out_keys_first[k.var<uint_>("offset")] << " = my_key;\n"
443 Если (sort_by_key)
444   Операция — k << out_values_first[k.var<uint_>("offset")] << " = my_value;\n"
448 Объявляет — const context &context = queue.get_context();
449 Объявляет — ::boost::compute::kernel kernel = k.compile(context);
451 Объявляет — const size_t work_group_size = (std::min)( size_t(256), kernel.get_work_group_info<size_t>( queue.get_device(), CL_KERNEL_WORK_GROUP_SIZE ) );
457 Объявляет — const size_t global_size = work_group_size * static_cast<size_t>( std::ceil(float(count) / work_group_size) );
462 Вызывает kernel.set_arg(count_arg, static_cast<uint_>(count))
463 Вызывает kernel.set_arg(block_size_arg, static_cast<uint_>(block_size))
464 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, global_size, work_group_size)
```

<a id="sym-1627569"></a>

## boost::compute::detail::merge_sort_by_key_on_gpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_gpu.hpp, строка 468 · function

```
void boost::compute::detail::merge_sort_by_key_on_gpu(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,Compare compare,bool stable,command_queue & queue)
```

AST · строки 468–521

```
475 Операция — typedef typename std::iterator_traits<KeyIterator>::value_type key_type;
476 Операция — typedef typename std::iterator_traits<ValueIterator>::value_type value_type;
478 Объявляет — size_t count = iterator_range_size(keys_first, keys_last);
479 Если (count < 2)
480   Завершает вызов без значения
483 Объявляет — size_t block_size = block_sort( keys_first, values_first, compare, count, true /* sort_by_key */, stable /* stable */, queue );
492 Если (count <= block_size)
493   Завершает вызов без значения
496 Объявляет — const context &context = queue.get_context();
498 Объявляет — bool result_in_temporary_buffer = false;
499 Объявляет — ::boost::compute::vector<key_type> temp_keys(count, context);
500 Объявляет — ::boost::compute::vector<value_type> temp_values(count, context);
502 Цикл — for(; block_size < count; block_size *= 2)
503   Записывает в result_in_temporary_buffer значение !result_in_temporary_buffer
504   Если (result_in_temporary_buffer)
505     Вызывает merge_blocks_on_gpu(keys_first, values_first, temp_keys.begin(), temp_values.begin(), compare, count, block_size, true /* sort_by_key */, queue)
509   Иначе
510     Вызывает merge_blocks_on_gpu(temp_keys.begin(), temp_values.begin(), keys_first, values_first, compare, count, block_size, true /* sort_by_key */, queue)
517 Если (result_in_temporary_buffer)
518   Вызывает copy_async(temp_keys.begin(), temp_keys.end(), keys_first, queue)
519   Вызывает copy_async(temp_values.begin(), temp_values.end(), values_first, queue)
```

<a id="sym-1627570"></a>

## boost::compute::detail::merge_sort_on_gpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_gpu.hpp, строка 524 · function

```
void boost::compute::detail::merge_sort_on_gpu(Iterator first,Iterator last,Compare compare,bool stable,command_queue & queue)
```

AST · строки 524–572

```
530 Операция — typedef typename std::iterator_traits<Iterator>::value_type key_type;
532 Объявляет — size_t count = iterator_range_size(first, last);
533 Если (count < 2)
534   Завершает вызов без значения
537 Объявляет — Iterator dummy;
538 Объявляет — size_t block_size = block_sort( first, dummy, compare, count, false /* sort_by_key */, stable /* stable */, queue );
547 Если (count <= block_size)
548   Завершает вызов без значения
551 Объявляет — const context &context = queue.get_context();
553 Объявляет — bool result_in_temporary_buffer = false;
554 Объявляет — ::boost::compute::vector<key_type> temp_keys(count, context);
556 Цикл — for(; block_size < count; block_size *= 2)
557   Записывает в result_in_temporary_buffer значение !result_in_temporary_buffer
558   Если (result_in_temporary_buffer)
559     Вызывает merge_blocks_on_gpu(first, dummy, temp_keys.begin(), dummy, compare, count, block_size, false /* sort_by_key */, queue)
562   Иначе
563     Вызывает merge_blocks_on_gpu(temp_keys.begin(), dummy, first, dummy, compare, count, block_size, false /* sort_by_key */, queue)
569 Если (result_in_temporary_buffer)
570   Вызывает copy_async(temp_keys.begin(), temp_keys.end(), first, queue)
```

<a id="sym-1627571"></a>

## boost::compute::detail::merge_sort_by_key_on_gpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_gpu.hpp, строка 575 · function

```
void boost::compute::detail::merge_sort_by_key_on_gpu(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,Compare compare,command_queue & queue)
```

Передаёт управление merge_sort_by_key_on_gpu с аргументами  keys_first, keys_last, values_first, compare, false /* not stable */, queue . Сам вызов записан как отдельная инструкция.

AST · строки 575–585

```
581 Вызывает merge_sort_by_key_on_gpu( keys_first, keys_last, values_first, compare, false /* not stable */, queue )
```

<a id="sym-1627572"></a>

## boost::compute::detail::merge_sort_on_gpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_sort_on_gpu.hpp, строка 588 · function

```
void boost::compute::detail::merge_sort_on_gpu(Iterator first,Iterator last,Compare compare,command_queue & queue)
```

Передаёт управление merge_sort_on_gpu с аргументами  first, last, compare, false /* not stable */, queue . Сам вызов записан как отдельная инструкция.

AST · строки 588–596

```
593 Вызывает merge_sort_on_gpu( first, last, compare, false /* not stable */, queue )
```

<a id="sym-1627573"></a>

## boost::compute::detail::serial_merge_kernel::serial_merge_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_with_merge_path.hpp, строка 37 · function

```
boost::compute::detail::serial_merge_kernel::serial_merge_kernel()
```

AST · строки 37–40

```
37 Инициализирует — : meta_kernel("merge")
39 Записывает в tile_size значение 4
```

<a id="sym-1627574"></a>

## boost::compute::detail::serial_merge_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_with_merge_path.hpp, строка 45 · function

```
void boost::compute::detail::serial_merge_kernel::set_range(InputIterator1 first1,InputIterator2 first2,InputIterator3 tile_first1,InputIterator3 tile_last1,InputIterator4 tile_first2,OutputIterator result,Compare comp)
```

AST · строки 45–94

```
53 Записывает в m_count значение iterator_range_size(tile_first1, tile_last1) - 1
55 Операция — *this << "uint i = get_global_id(0);\n" << "uint start1 = " << tile_first1[expr<uint_>("i")] << ";\n" << "uint end1 = " << tile_first1[expr<uint_>("i+1")] << ";\n" << "uint start2 = " << tile_first2[expr<uint_>("i")] << ";\n" << "uint end2 = " << tile_first2[expr<uint_>("i+1")] << ";\n" << "uint index = i*" << tile_size << ";\n" << "while(start1<end1 && start2<end2)\n" << "{\n" << "   if(!(" << comp(first2[expr<uint_>("start2")], first1[expr<uint_>("start1")]) << "))\n" << "   {\n" << result[expr<uint_>("index")] << " = " << first1[expr<uint_>("start1")] << ";\n" << "       index++;\n" << "       start1++;\n" << "   }\n" << "   else\n" << "   {\n" << result[expr<uint_>("index")] << " = " << first2[expr<uint_>("start2")] << ";\n" << "       index++;\n" << "       start2++;\n" << "   }\n" << "}\n" << "while(start1<end1)\n" << "{\n" << result[expr<uint_>("index")] << " = " << first1[expr<uint_>("start1")] << ";\n" << "   index++;\n" << "   start1++;\n" << "}\n" << "while(start2<end2)\n" << "{\n" << result[expr<uint_>("index")] << " = " << first2[expr<uint_>("start2")] << ";\n" << "   index++;\n" << "   start2++;\n" << "}\n"
```

<a id="sym-1627575"></a>

## boost::compute::detail::serial_merge_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_with_merge_path.hpp, строка 99 · function

```
void boost::compute::detail::serial_merge_kernel::set_range(InputIterator1 first1,InputIterator2 first2,InputIterator3 tile_first1,InputIterator3 tile_last1,InputIterator4 tile_first2,OutputIterator result)
```

AST · строки 99–109

```
106 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type;
107 Объявляет — ::boost::compute::less<value_type> less_than;
108 Вызывает set_range(first1, first2, tile_first1, tile_last1, tile_first2, result, less_than)
```

<a id="sym-1627576"></a>

## boost::compute::detail::serial_merge_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_with_merge_path.hpp, строка 111 · function

```
event boost::compute::detail::serial_merge_kernel::exec(command_queue & queue)
```

AST · строки 111–118

```
113 Если (m_count == 0)
114   Возвращает event()
117 Возвращает exec_1d(queue, 0, m_count)
```

<a id="sym-1627577"></a>

## boost::compute::detail::merge_with_merge_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_with_merge_path.hpp, строка 142 · function

```
OutputIterator boost::compute::detail::merge_with_merge_path(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,Compare comp,command_queue & queue=system::default_queue ())
```

AST · строки 142–182

```
150 Операция — typedef typename std::iterator_traits<OutputIterator>::difference_type result_difference_type;
153 Объявляет — size_t tile_size = 1024;
155 Объявляет — size_t count1 = iterator_range_size(first1, last1);
156 Объявляет — size_t count2 = iterator_range_size(first2, last2);
158 Объявляет — vector<uint_> tile_a((count1+count2+tile_size-1)/tile_size+1, queue.get_context());
159 Объявляет — vector<uint_> tile_b((count1+count2+tile_size-1)/tile_size+1, queue.get_context());
162 Объявляет — merge_path_kernel tiling_kernel;
163 Записывает в tiling_kernel.tile_size значение static_cast<unsigned int>(tile_size)
164 Вызывает tiling_kernel.set_range(first1, last1, first2, last2, tile_a.begin()+1, tile_b.begin()+1, comp)
166 Вызывает fill_n(tile_a.begin(), 1, uint_(0), queue)
167 Вызывает fill_n(tile_b.begin(), 1, uint_(0), queue)
168 Вызывает tiling_kernel.exec(queue)
170 Вызывает fill_n(tile_a.end()-1, 1, static_cast<uint_>(count1), queue)
171 Вызывает fill_n(tile_b.end()-1, 1, static_cast<uint_>(count2), queue)
174 Объявляет — serial_merge_kernel merge_kernel;
175 Записывает в merge_kernel.tile_size значение static_cast<unsigned int>(tile_size)
176 Вызывает merge_kernel.set_range(first1, first2, tile_a.begin(), tile_a.end(), tile_b.begin(), result, comp)
179 Вызывает merge_kernel.exec(queue)
181 Возвращает result + static_cast<result_difference_type>(count1 + count2)
```

<a id="sym-1627578"></a>

## boost::compute::detail::merge_with_merge_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/merge_with_merge_path.hpp, строка 187 · function

```
OutputIterator boost::compute::detail::merge_with_merge_path(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 187–197

```
194 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type;
195 Объявляет — ::boost::compute::less<value_type> less_than;
196 Возвращает merge_with_merge_path(first1, last1, first2, last2, result, less_than, queue)
```

<a id="sym-1627579"></a>

## boost::compute::detail::enable_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/radix_sort.hpp, строка 79 · function

```
const char * boost::compute::detail::enable_double()
```

AST · строки 79–82

```
81 Возвращает " -DT2_double=0"
```

<a id="sym-1627580"></a>

## boost::compute::detail::enable_double

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/radix_sort.hpp, строка 85 · function

```
const char * boost::compute::detail::enable_double()
```

AST · строки 85–88

```
87 Возвращает " -DT2_double=1"
```

<a id="sym-1627581"></a>

## boost::compute::detail::radix_sort_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/radix_sort.hpp, строка 253 · function

```
void boost::compute::detail::radix_sort_impl(const buffer_iterator<T> first,const buffer_iterator<T> last,const buffer_iterator<T2> values_first,const bool ascending,command_queue & queue)
```

AST · строки 253–426

```
260 Операция — typedef T value_type;
261 Операция — typedef typename radix_sort_value_type<sizeof(T)>::type sort_type;
263 Объявляет — const device &device = queue.get_device();
264 Объявляет — const context &context = queue.get_context();
269 Объявляет — bool sort_by_key = (values_first.get_buffer().get() != 0);
272 Объявляет — std::string cache_key = std::string("__boost_radix_sort_") + type_name<value_type>();
275 Если (sort_by_key)
276   Обновляет cache_key операцией += с std::string("_with_") + type_name<T2>()
279 Объявляет — boost::shared_ptr<program_cache> cache = program_cache::get_global_cache(context);
281 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
285 Объявляет — const uint_ k = parameters->get(cache_key, "k", 4);
286 Объявляет — const uint_ k2 = 1 << k;
287 Объявляет — const uint_ block_size = parameters->get(cache_key, "tpb", 128);
290 Объявляет — std::stringstream options;
291 Операция — options << "-DK_BITS=" << k
292 Операция — options << " -DT=" << type_name<sort_type>()
293 Операция — options << " -DBLOCK_SIZE=" << block_size
295 Если (boost::is_floating_point<value_type>::value)
296   Операция — options << " -DIS_FLOATING_POINT"
299 Если (boost::is_signed<value_type>::value)
300   Операция — options << " -DIS_SIGNED"
303 Если (sort_by_key)
304   Операция — options << " -DSORT_BY_KEY"
305   Операция — options << " -DT2=" << type_name<T2>()
306   Операция — options << enable_double<T2>()
309 Если (ascending)
310   Операция — options << " -DASC"
314 Объявляет — std::string custom_type_def = boost::compute::type_definition<T2>() + "\n";
317 Объявляет — program radix_sort_program = cache->get_or_build( cache_key, options.str(), custom_type_def + radix_sort_source, context );
321 Объявляет — kernel count_kernel(radix_sort_program, "count");
322 Объявляет — kernel scan_kernel(radix_sort_program, "scan");
323 Объявляет — kernel scatter_kernel(radix_sort_program, "scatter");
325 Объявляет — size_t count = detail::iterator_range_size(first, last);
327 Объявляет — uint_ block_count = static_cast<uint_>(count / block_size);
328 Если (block_count * block_size != count)
329   Операция — block_count++
333 Объявляет — vector<value_type> output(count, context);
334 Объявляет — vector<T2> values_output(sort_by_key ? count : 0, context);
335 Объявляет — vector<uint_> offsets(k2, context);
336 Объявляет — vector<uint_> counts(block_count * k2, context);
338 Объявляет — const buffer *input_buffer = &first.get_buffer();
339 Объявляет — uint_ input_offset = static_cast<uint_>(first.get_index());
340 Объявляет — const buffer *output_buffer = &output.get_buffer();
341 Объявляет — uint_ output_offset = 0;
342 Объявляет — const buffer *values_input_buffer = &values_first.get_buffer();
343 Объявляет — uint_ values_input_offset = static_cast<uint_>(values_first.get_index());
344 Объявляет — const buffer *values_output_buffer = &values_output.get_buffer();
345 Объявляет — uint_ values_output_offset = 0;
347 Цикл — for(uint_ i = 0; i < sizeof(sort_type) * CHAR_BIT / k; i++)
349   Вызывает count_kernel.set_arg(0, *input_buffer)
350   Вызывает count_kernel.set_arg(1, input_offset)
351   Вызывает count_kernel.set_arg(2, static_cast<uint_>(count))
352   Вызывает count_kernel.set_arg(3, counts)
353   Вызывает count_kernel.set_arg(4, offsets)
354   Вызывает count_kernel.set_arg(5, block_size * sizeof(uint_), 0)
355   Вызывает count_kernel.set_arg(6, i * k)
356   Вызывает queue.enqueue_1d_range_kernel(count_kernel, 0, block_count * block_size, block_size)
362   Если (k == 1)
363     Операция — typedef uint2_ counter_type;
364     Вызывает ::boost::compute::exclusive_scan( make_buffer_iterator<counter_type>(counts.get_buffer(), 0), make_buffer_iterator<counter_type>(counts.get_buffer(), counts.size() / 2), make_buffer_iterator<counter_type>(counts.get_buffer()), queue )
371   Иначе
371     Если (k == 2)
372       Операция — typedef uint4_ counter_type;
373       Вызывает ::boost::compute::exclusive_scan( make_buffer_iterator<counter_type>(counts.get_buffer(), 0), make_buffer_iterator<counter_type>(counts.get_buffer(), counts.size() / 4), make_buffer_iterator<counter_type>(counts.get_buffer()), queue )
380     Иначе
380       Если (k == 4)
381         Операция — typedef uint16_ counter_type;
382         Вызывает ::boost::compute::exclusive_scan( make_buffer_iterator<counter_type>(counts.get_buffer(), 0), make_buffer_iterator<counter_type>(counts.get_buffer(), counts.size() / 16), make_buffer_iterator<counter_type>(counts.get_buffer()), queue )
389       Иначе
390         Вызывает BOOST_ASSERT(false && "unknown k")
391         Выходит из ближайшего цикла или switch — break;
395   Вызывает scan_kernel.set_arg(0, counts)
396   Вызывает scan_kernel.set_arg(1, offsets)
397   Вызывает scan_kernel.set_arg(2, block_count)
398   Вызывает queue.enqueue_task(scan_kernel)
401   Вызывает scatter_kernel.set_arg(0, *input_buffer)
402   Вызывает scatter_kernel.set_arg(1, input_offset)
403   Вызывает scatter_kernel.set_arg(2, static_cast<uint_>(count))
404   Вызывает scatter_kernel.set_arg(3, i * k)
405   Вызывает scatter_kernel.set_arg(4, counts)
406   Вызывает scatter_kernel.set_arg(5, offsets)
407   Вызывает scatter_kernel.set_arg(6, *output_buffer)
408   Вызывает scatter_kernel.set_arg(7, output_offset)
409   Если (sort_by_key)
410     Вызывает scatter_kernel.set_arg(8, *values_input_buffer)
411     Вызывает scatter_kernel.set_arg(9, values_input_offset)
412     Вызывает scatter_kernel.set_arg(10, *values_output_buffer)
413     Вызывает scatter_kernel.set_arg(11, values_output_offset)
415   Вызывает queue.enqueue_1d_range_kernel(scatter_kernel, 0, block_count * block_size, block_size)
421   Вызывает std::swap(input_buffer, output_buffer)
422   Вызывает std::swap(values_input_buffer, values_output_buffer)
423   Вызывает std::swap(input_offset, output_offset)
424   Вызывает std::swap(values_input_offset, values_output_offset)
```

<a id="sym-1627582"></a>

## boost::compute::detail::radix_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/radix_sort.hpp, строка 429 · function

```
void boost::compute::detail::radix_sort(Iterator first,Iterator last,command_queue & queue)
```

AST · строки 429–434

```
433 Вызывает radix_sort_impl(first, last, buffer_iterator<int>(), true, queue)
```

<a id="sym-1627583"></a>

## boost::compute::detail::radix_sort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/radix_sort.hpp, строка 437 · function

```
void boost::compute::detail::radix_sort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,command_queue & queue)
```

Передаёт управление radix_sort_impl с аргументами keys_first, keys_last, values_first, true, queue. Сам вызов записан как отдельная инструкция.

AST · строки 437–443

```
442 Вызывает radix_sort_impl(keys_first, keys_last, values_first, true, queue)
```

<a id="sym-1627584"></a>

## boost::compute::detail::radix_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/radix_sort.hpp, строка 446 · function

```
void boost::compute::detail::radix_sort(Iterator first,Iterator last,const bool ascending,command_queue & queue)
```

AST · строки 446–452

```
451 Вызывает radix_sort_impl(first, last, buffer_iterator<int>(), ascending, queue)
```

<a id="sym-1627585"></a>

## boost::compute::detail::radix_sort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/radix_sort.hpp, строка 455 · function

```
void boost::compute::detail::radix_sort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,const bool ascending,command_queue & queue)
```

Передаёт управление radix_sort_impl с аргументами keys_first, keys_last, values_first, ascending, queue. Сам вызов записан как отдельная инструкция.

AST · строки 455–462

```
461 Вызывает radix_sort_impl(keys_first, keys_last, values_first, ascending, queue)
```

<a id="sym-1627586"></a>

## boost::compute::detail::random_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/random_fill.hpp, строка 25 · function

```
void boost::compute::detail::random_fill(OutputIterator first,OutputIterator last,Generator & g,command_queue & queue)
```

Передаёт управление g.fill с аргументами first, last, queue. Сам вызов записан как отдельная инструкция.

AST · строки 25–31

```
30 Вызывает g.fill(first, last, queue)
```

<a id="sym-1627587"></a>

## boost::compute::detail::random_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/random_fill.hpp, строка 35 · function

```
void boost::compute::detail::random_fill(OutputIterator first,OutputIterator last,typename std::iterator_traits<OutputIterator>::value_type lo,typename std::iterator_traits<OutputIterator>::value_type hi,command_queue & queue)
```

AST · строки 35–51

```
41 Операция — typedef typename std::iterator_traits<OutputIterator>::value_type value_type;
43 Операция — typedef typename boost::compute::default_random_engine engine_type;
45 Операция — typedef typename boost::compute::uniform_real_distribution<value_type> distribution_type;
48 Объявляет — engine_type engine(queue);
49 Объявляет — distribution_type generator(lo, hi);
50 Вызывает generator.fill(first, last, engine, queue)
```

<a id="sym-1627588"></a>

## boost::compute::detail::reduce_by_key_on_gpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_by_key.hpp, строка 32 · function

```
size_t boost::compute::detail::reduce_by_key_on_gpu(InputKeyIterator keys_first,InputKeyIterator keys_last,InputValueIterator values_first,OutputKeyIterator keys_result,OutputValueIterator values_result,BinaryFunction function,BinaryPredicate predicate,command_queue & queue)
```

Возвращает результат detail::reduce_by_key_with_scan с аргументами keys_first, keys_last, values_first, keys_result, values_result, function, predicate, queue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–44

```
41 Возвращает detail::reduce_by_key_with_scan(keys_first, keys_last, values_first, keys_result, values_result, function, predicate, queue)
```

<a id="sym-1627589"></a>

## boost::compute::detail::reduce_by_key_on_gpu_requirements_met

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_by_key.hpp, строка 48 · function

```
bool boost::compute::detail::reduce_by_key_on_gpu_requirements_met(InputKeyIterator keys_first,InputValueIterator values_first,OutputKeyIterator keys_result,OutputValueIterator values_result,const size_t count,command_queue & queue)
```

AST · строки 48–62

```
55 Объявляет — const device &device = queue.get_device();
56 Возвращает (count > 256) && !(device.type() & device::cpu) && reduce_by_key_with_scan_requirements_met(keys_first, values_first, keys_result,values_result, count, queue)
61 Возвращает true
```

<a id="sym-1627590"></a>

## boost::compute::detail::dispatch_reduce_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_by_key.hpp, строка 68 · function

```
std::pair<OutputKeyIterator,OutputValueIterator> boost::compute::detail::dispatch_reduce_by_key(InputKeyIterator keys_first,InputKeyIterator keys_last,InputValueIterator values_first,OutputKeyIterator keys_result,OutputValueIterator values_result,BinaryFunction function,BinaryPredicate predicate,command_queue & queue)
```

AST · строки 68–113

```
77 Операция — typedef typename std::iterator_traits<OutputKeyIterator>::difference_type key_difference_type;
79 Операция — typedef typename std::iterator_traits<OutputValueIterator>::difference_type value_difference_type;
82 Объявляет — const size_t count = detail::iterator_range_size(keys_first, keys_last);
83 Если (count < 2)
84   Вызывает boost::compute::copy_n(keys_first, count, keys_result, queue)
85   Вызывает boost::compute::copy_n(values_first, count, values_result, queue)
86   Возвращает std::make_pair<OutputKeyIterator, OutputValueIterator>( keys_result + static_cast<key_difference_type>(count), values_result + static_cast<value_difference_type>(count) )
93 Объявляет — size_t result_size = 0;
94 Если (reduce_by_key_on_gpu_requirements_met(keys_first, values_first, keys_result, values_result, count, queue))
96   Записывает в result_size значение detail::reduce_by_key_on_gpu(keys_first, keys_last, values_first, keys_result, values_result, function, predicate, queue)
101 Иначе
102   Записывает в result_size значение detail::serial_reduce_by_key(keys_first, keys_last, values_first, keys_result, values_result, function, predicate, queue)
108 Возвращает std::make_pair<OutputKeyIterator, OutputValueIterator>( keys_result + static_cast<key_difference_type>(result_size), values_result + static_cast<value_difference_type>(result_size) )
```

<a id="sym-1627591"></a>

## boost::compute::detail::generate_uint_keys

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_by_key_with_scan.hpp, строка 53 · function

```
void boost::compute::detail::generate_uint_keys(InputKeyIterator keys_first,size_t number_of_keys,BinaryPredicate predicate,vector<uint_>::iterator new_keys_first,size_t preferred_work_group_size,command_queue & queue)
```

AST · строки 53–98

```
60 Операция — typedef typename std::iterator_traits<InputKeyIterator>::value_type key_type;
63 Объявляет — detail::meta_kernel k("reduce_by_key_new_key_flags");
64 Вызывает k.add_set_arg<const uint_>("count", uint_(number_of_keys))
66 Операция — k << k.decl<const uint_>("gid") << " = get_global_id(0);\n" << k.decl<uint_>("value") << " = 0;\n" << "if(gid >= count){\n    return;\n}\n" << "if(gid > 0){ \n" << k.decl<key_type>("key") << " = " << keys_first[k.var<const uint_>("gid")] << ";\n" << k.decl<key_type>("previous_key") << " = " << keys_first[k.var<const uint_>("gid - 1")] << ";\n" << "    value = " << predicate(k.var<key_type>("previous_key"), k.var<key_type>("key")) << " ? 0 : 1;\n" << "}\n else {\n" << "    value = 0;\n" << "}\n" << new_keys_first[k.var<const uint_>("gid")] << " = value;\n"
83 Объявляет — const context &context = queue.get_context();
84 Объявляет — kernel kernel = k.compile(context);
86 Объявляет — size_t work_group_size = preferred_work_group_size;
87 Объявляет — size_t work_groups_no = static_cast<size_t>( std::ceil(float(number_of_keys) / work_group_size) );
91 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, work_groups_no * work_group_size, work_group_size)
96 Вызывает inclusive_scan(new_keys_first, new_keys_first + number_of_keys, new_keys_first, queue)
```

<a id="sym-1627592"></a>

## boost::compute::detail::carry_outs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_by_key_with_scan.hpp, строка 105 · function

```
void boost::compute::detail::carry_outs(vector<uint_>::iterator keys_first,InputValueIterator values_first,size_t count,vector<uint_>::iterator carry_out_keys_first,OutputValueIterator carry_out_values_first,BinaryFunction function,size_t work_group_size,command_queue & queue)
```

AST · строки 105–179

```
114 Операция — typedef typename std::iterator_traits<OutputValueIterator>::value_type value_out_type;
117 Объявляет — detail::meta_kernel k("reduce_by_key_with_scan_carry_outs");
118 Вызывает k.add_set_arg<const uint_>("count", uint_(count))
119 Объявляет — size_t local_keys_arg = k.add_arg<uint_ *>(memory_object::local_memory, "lkeys");
120 Объявляет — size_t local_vals_arg = k.add_arg<value_out_type *>(memory_object::local_memory, "lvals");
122 Операция — k << k.decl<const uint_>("gid") << " = get_global_id(0);\n" << k.decl<const uint_>("wg_size") << " = get_local_size(0);\n" << k.decl<const uint_>("lid") << " = get_local_id(0);\n" << k.decl<const uint_>("group_id") << " = get_group_id(0);\n" << k.decl<uint_>("key") << ";\n" << k.decl<value_out_type>("value") << ";\n" << "if(gid < count){\n" << k.var<uint_>("key") << " = " << keys_first[k.var<const uint_>("gid")] << ";\n" << k.var<value_out_type>("value") << " = " << values_first[k.var<const uint_>("gid")] << ";\n" << "lkeys[lid] = key;\n" << "lvals[lid] = value;\n" << "}\n" << // Calculate carry out for each work group by performing Hillis/Steele scan // where only last element (key-value pair) is saved k.decl<value_out_type>("result") << " = value;\n" << k.decl<uint_>("other_key") << ";\n" << k.decl<value_out_type>("other_value") << ";\n" << "for(" << k.decl<uint_>("offset") << " = 1; " << "offset < wg_size; offset *= 2){\n" "    barrier(CLK_LOCAL_MEM_FENCE);\n" << "    if(lid >= offset){\n" "        other_key = lkeys[lid - offset];\n" << "        if(other_key == key){\n" << "            other_value = lvals[lid - offset];\n" << "            result = " << function(k.var<value_out_type>("result"), k.var<value_out_type>("other_value")) << ";\n" << "        }\n" << "    }\n" << "    barrier(CLK_LOCAL_MEM_FENCE);\n" << "    lvals[lid] = result;\n" << "}\n" << // save carry out "if(lid == (wg_size - 1)){\n" << carry_out_keys_first[k.var<const uint_>("group_id")] << " = key;\n" << carry_out_values_first[k.var<const uint_>("group_id")] << " = result;\n" << "}\n"
166 Объявляет — size_t work_groups_no = static_cast<size_t>( std::ceil(float(count) / work_group_size) );
170 Объявляет — const context &context = queue.get_context();
171 Объявляет — kernel kernel = k.compile(context);
172 Вызывает kernel.set_arg(local_keys_arg, local_buffer<uint_>(work_group_size))
173 Вызывает kernel.set_arg(local_vals_arg, local_buffer<value_out_type>(work_group_size))
175 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, work_groups_no * work_group_size, work_group_size)
```

<a id="sym-1627593"></a>

## boost::compute::detail::carry_ins

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_by_key_with_scan.hpp, строка 184 · function

```
void boost::compute::detail::carry_ins(vector<uint_>::iterator carry_out_keys_first,OutputValueIterator carry_out_values_first,OutputValueIterator carry_in_values_first,size_t carry_out_size,BinaryFunction function,size_t work_group_size,command_queue & queue)
```

AST · строки 184–293

```
192 Операция — typedef typename std::iterator_traits<OutputValueIterator>::value_type value_out_type;
195 Объявляет — uint_ values_pre_work_item = static_cast<uint_>( std::ceil(float(carry_out_size) / work_group_size) );
199 Объявляет — detail::meta_kernel k("reduce_by_key_with_scan_carry_ins");
200 Вызывает k.add_set_arg<const uint_>("carry_out_size", uint_(carry_out_size))
201 Вызывает k.add_set_arg<const uint_>("values_per_work_item", values_pre_work_item)
202 Объявляет — size_t local_keys_arg = k.add_arg<uint_ *>(memory_object::local_memory, "lkeys");
203 Объявляет — size_t local_vals_arg = k.add_arg<value_out_type *>(memory_object::local_memory, "lvals");
205 Операция — k << k.decl<uint_>("id") << " = get_global_id(0) * values_per_work_item;\n" << k.decl<uint_>("idx") << " = id;\n" << k.decl<const uint_>("wg_size") << " = get_local_size(0);\n" << k.decl<const uint_>("lid") << " = get_local_id(0);\n" << k.decl<const uint_>("group_id") << " = get_group_id(0);\n" << k.decl<uint_>("key") << ";\n" << k.decl<value_out_type>("value") << ";\n" << k.decl<uint_>("previous_key") << ";\n" << k.decl<value_out_type>("result") << ";\n" << "if(id < carry_out_size){\n" << k.var<uint_>("previous_key") << " = " << carry_out_keys_first[k.var<const uint_>("id")] << ";\n" << k.var<value_out_type>("result") << " = " << carry_out_values_first[k.var<const uint_>("id")] << ";\n" << carry_in_values_first[k.var<const uint_>("id")] << " = result;\n" << "}\n" << k.decl<const uint_>("end") << " = (id + values_per_work_item) <= carry_out_size" << " ? (values_per_work_item + id) :  carry_out_size;\n" << "for(idx = idx + 1; idx < end; idx += 1){\n" << "    key = " << carry_out_keys_first[k.var<const uint_>("idx")] << ";\n" << "    value = " << carry_out_values_first[k.var<const uint_>("idx")] << ";\n" << "    if(previous_key == key){\n" << "        result = " << function(k.var<value_out_type>("result"), k.var<value_out_type>("value")) << ";\n" << "    }\n else { \n" << "        result = value;\n" "    }\n" << "    " << carry_in_values_first[k.var<const uint_>("idx")] << " = result;\n" << "    previous_key = key;\n" "}\n" << // save the last key and result to local memory "lkeys[lid] = previous_key;\n" << "lvals[lid] = result;\n" << // Hillis/Steele scan "for(" << k.decl<uint_>("offset") << " = 1; " << "offset < wg_size; offset *= 2){\n" "    barrier(CLK_LOCAL_MEM_FENCE);\n" << "    if(lid >= offset){\n" "        key = lkeys[lid - offset];\n" << "        if(previous_key == key){\n" << "            value = lvals[lid - offset];\n" << "            result = " << function(k.var<value_out_type>("result"), k.var<value_out_type>("value")) << ";\n" << "        }\n" << "    }\n" << "    barrier(CLK_LOCAL_MEM_FENCE);\n" << "    lvals[lid] = result;\n" << "}\n" << "barrier(CLK_LOCAL_MEM_FENCE);\n" << "if(lid > 0){\n" << // load key-value reduced by previous work item "    previous_key = lkeys[lid - 1];\n" << "    result       = lvals[lid - 1];\n" << "}\n" << // add key-value reduced by previous work item "for(idx = id; idx < id + values_per_work_item; idx += 1){\n" << // make sure all carry-ins are saved in global memory "    barrier( CLK_GLOBAL_MEM_FENCE );\n" << "    if(lid > 0 && idx < carry_out_size) {\n" "        key = " << carry_out_keys_first[k.var<const uint_>("idx")] << ";\n" << "        value = " << carry_in_values_first[k.var<const uint_>("idx")] << ";\n" << "        if(previous_key == key){\n" << "            value = " << function(k.var<value_out_type>("result"), k.var<value_out_type>("value")) << ";\n" << "        }\n" << "        " << carry_in_values_first[k.var<const uint_>("idx")] << " = value;\n" << "    }\n" << "}\n"
284 Объявляет — const context &context = queue.get_context();
285 Объявляет — kernel kernel = k.compile(context);
286 Вызывает kernel.set_arg(local_keys_arg, local_buffer<uint_>(work_group_size))
287 Вызывает kernel.set_arg(local_vals_arg, local_buffer<value_out_type>(work_group_size))
289 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, work_group_size, work_group_size)
```

<a id="sym-1627594"></a>

## boost::compute::detail::final_reduction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_by_key_with_scan.hpp, строка 304 · function

```
void boost::compute::detail::final_reduction(InputKeyIterator keys_first,InputValueIterator values_first,OutputKeyIterator keys_result,OutputValueIterator values_result,size_t count,BinaryFunction function,vector<uint_>::iterator new_keys_first,vector<uint_>::iterator carry_in_keys_first,OutputValueIterator carry_in_values_first,size_t carry_in_size,size_t work_group_size,command_queue & queue)
```

AST · строки 304–400

```
317 Операция — typedef typename std::iterator_traits<OutputValueIterator>::value_type value_out_type;
320 Объявляет — detail::meta_kernel k("reduce_by_key_with_scan_final_reduction");
321 Вызывает k.add_set_arg<const uint_>("count", uint_(count))
322 Объявляет — size_t local_keys_arg = k.add_arg<uint_ *>(memory_object::local_memory, "lkeys");
323 Объявляет — size_t local_vals_arg = k.add_arg<value_out_type *>(memory_object::local_memory, "lvals");
325 Операция — k << k.decl<const uint_>("gid") << " = get_global_id(0);\n" << k.decl<const uint_>("wg_size") << " = get_local_size(0);\n" << k.decl<const uint_>("lid") << " = get_local_id(0);\n" << k.decl<const uint_>("group_id") << " = get_group_id(0);\n" << k.decl<uint_>("key") << ";\n" << k.decl<value_out_type>("value") << ";\n" "if(gid < count){\n" << k.var<uint_>("key") << " = " << new_keys_first[k.var<const uint_>("gid")] << ";\n" << k.var<value_out_type>("value") << " = " << values_first[k.var<const uint_>("gid")] << ";\n" << "lkeys[lid] = key;\n" << "lvals[lid] = value;\n" << "}\n" << // Hillis/Steele scan k.decl<value_out_type>("result") << " = value;\n" << k.decl<uint_>("other_key") << ";\n" << k.decl<value_out_type>("other_value") << ";\n" << "for(" << k.decl<uint_>("offset") << " = 1; " << "offset < wg_size ; offset *= 2){\n" "    barrier(CLK_LOCAL_MEM_FENCE);\n" << "    if(lid >= offset) {\n" << "        other_key = lkeys[lid - offset];\n" << "        if(other_key == key){\n" << "            other_value = lvals[lid - offset];\n" << "            result = " << function(k.var<value_out_type>("result"), k.var<value_out_type>("other_value")) << ";\n" << "        }\n" << "    }\n" << "    barrier(CLK_LOCAL_MEM_FENCE);\n" << "    lvals[lid] = result;\n" << "}\n" << "if(gid >= count) {\n return;\n};\n" << k.decl<const bool>("save") << " = (gid < (count - 1)) ?" << new_keys_first[k.var<const uint_>("gid + 1")] << " != key" << ": true;\n" << // Add carry in k.decl<uint_>("carry_in_key") << ";\n" << "if(group_id > 0 && save) {\n" << "    carry_in_key = " << carry_in_keys_first[k.var<const uint_>("group_id - 1")] << ";\n" << "    if(key == carry_in_key){\n" << "        other_value = " << carry_in_values_first[k.var<const uint_>("group_id - 1")] << ";\n" << "        result = " << function(k.var<value_out_type>("result"), k.var<value_out_type>("other_value")) << ";\n" << "    }\n" << "}\n" << // Save result only if the next key is different or it's the last element. "if(save){\n" << keys_result[k.var<uint_>("key")] << " = " << keys_first[k.var<const uint_>("gid")] << ";\n" << values_result[k.var<uint_>("key")] << " = result;\n" << "}\n"
387 Объявляет — size_t work_groups_no = static_cast<size_t>( std::ceil(float(count) / work_group_size) );
391 Объявляет — const context &context = queue.get_context();
392 Объявляет — kernel kernel = k.compile(context);
393 Вызывает kernel.set_arg(local_keys_arg, local_buffer<uint_>(work_group_size))
394 Вызывает kernel.set_arg(local_vals_arg, local_buffer<value_out_type>(work_group_size))
396 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, work_groups_no * work_group_size, work_group_size)
```

<a id="sym-1627595"></a>

## boost::compute::detail::get_work_group_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_by_key_with_scan.hpp, строка 405 · function

```
size_t boost::compute::detail::get_work_group_size(const device & device)
```

AST · строки 405–418

```
407 Объявляет — std::string cache_key = std::string("__boost_reduce_by_key_with_scan") + "k_" + type_name<KeyType>() + "_v_" + type_name<ValueType>();
411 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
414 Возвращает (std::max)( static_cast<size_t>(parameters->get(cache_key, "wgsize", 256)), static_cast<size_t>(device.get_info<CL_DEVICE_MAX_WORK_GROUP_SIZE>()) )
```

<a id="sym-1627596"></a>

## boost::compute::detail::reduce_by_key_with_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_by_key_with_scan.hpp, строка 432 · function

```
size_t boost::compute::detail::reduce_by_key_with_scan(InputKeyIterator keys_first,InputKeyIterator keys_last,InputValueIterator values_first,OutputKeyIterator keys_result,OutputValueIterator values_result,BinaryFunction function,BinaryPredicate predicate,command_queue & queue)
```

AST · строки 432–488

```
441 Операция — typedef typename std::iterator_traits<InputValueIterator>::value_type value_type;
443 Операция — typedef typename std::iterator_traits<InputKeyIterator>::value_type key_type;
445 Операция — typedef typename std::iterator_traits<OutputValueIterator>::value_type value_out_type;
448 Объявляет — const context &context = queue.get_context();
449 Объявляет — size_t count = detail::iterator_range_size(keys_first, keys_last);
451 Если (count == 0)
452   Возвращает size_t(0)
455 Объявляет — const device &device = queue.get_device();
456 Объявляет — size_t work_group_size = get_work_group_size<value_type, key_type>(device);
461 Объявляет — vector<uint_> new_keys(count, context);
462 Объявляет — vector<uint_>::iterator new_keys_first = new_keys.begin();
463 Вызывает generate_uint_keys(keys_first, count, predicate, new_keys_first, work_group_size, queue)
467 Объявляет — const size_t carry_out_size = static_cast<size_t>( std::ceil(float(count) / work_group_size) );
470 Объявляет — vector<uint_> carry_out_keys(carry_out_size, context);
471 Объявляет — vector<value_out_type> carry_out_values(carry_out_size, context);
472 Вызывает carry_outs(new_keys_first, values_first, count, carry_out_keys.begin(), carry_out_values.begin(), function, work_group_size, queue)
475 Объявляет — vector<value_out_type> carry_in_values(carry_out_size, context);
476 Вызывает carry_ins(carry_out_keys.begin(), carry_out_values.begin(), carry_in_values.begin(), carry_out_size, function, work_group_size, queue)
480 Вызывает final_reduction(keys_first, values_first, keys_result, values_result, count, function, new_keys_first, carry_out_keys.begin(), carry_in_values.begin(), carry_out_size, work_group_size, queue)
485 Объявляет — const size_t result = read_single_value<uint_>(new_keys.get_buffer(), count - 1, queue);
487 Возвращает result + 1
```

<a id="sym-1627597"></a>

## boost::compute::detail::reduce_by_key_with_scan_requirements_met

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_by_key_with_scan.hpp, строка 495 · function

```
bool boost::compute::detail::reduce_by_key_with_scan_requirements_met(InputKeyIterator keys_first,InputValueIterator values_first,OutputKeyIterator keys_result,OutputValueIterator values_result,const size_t count,command_queue & queue)
```

AST · строки 495–535

```
502 Операция — typedef typename std::iterator_traits<InputValueIterator>::value_type value_type;
504 Операция — typedef typename std::iterator_traits<InputKeyIterator>::value_type key_type;
506 Операция — typedef typename std::iterator_traits<OutputValueIterator>::value_type value_out_type;
509 Операция — (void) keys_first
510 Операция — (void) values_first
511 Операция — (void) keys_result
512 Операция — (void) values_result
514 Объявляет — const device &device = queue.get_device();
516 Если (device.get_info<CL_DEVICE_LOCAL_MEM_TYPE>() != CL_LOCAL)
518   Возвращает false
522 Объявляет — const size_t local_mem_size = device.get_info<CL_DEVICE_LOCAL_MEM_SIZE>();
525 Объявляет — size_t work_group_size = get_work_group_size<key_type, value_type>(device);
528 Объявляет — size_t required_local_mem_size = 0;
530 Обновляет required_local_mem_size операцией += с sizeof(uint_) * work_group_size
532 Обновляет required_local_mem_size операцией += с sizeof(value_out_type) * work_group_size
534 Возвращает (required_local_mem_size <= local_mem_size)
```

<a id="sym-1627598"></a>

## boost::compute::detail::reduce_on_cpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_on_cpu.hpp, строка 30 · function

```
void boost::compute::detail::reduce_on_cpu(InputIterator first,InputIterator last,OutputIterator result,BinaryFunction function,command_queue & queue)
```

AST · строки 30–104

```
36 Операция — typedef typename std::iterator_traits<InputIterator>::value_type T;
38 Операция — typedef typename ::boost::compute::result_of<BinaryFunction(T, T)>::type result_type;
41 Объявляет — const device &device = queue.get_device();
42 Объявляет — const uint_ compute_units = queue.get_device().compute_units();
44 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
47 Объявляет — std::string cache_key = "__boost_reduce_cpu_" + boost::lexical_cast<std::string>(sizeof(T));
52 Объявляет — uint_ serial_reduce_threshold = parameters->get(cache_key, "serial_reduce_threshold", 16384 * sizeof(T));
54 Записывает в serial_reduce_threshold значение (std::max)(serial_reduce_threshold, uint_(compute_units))
57 Объявляет — const context &context = queue.get_context();
58 Объявляет — size_t count = detail::iterator_range_size(first, last);
59 Если (count == 0)
60   Завершает вызов без значения
62 Иначе
62   Если (count < serial_reduce_threshold)
63     Возвращает serial_reduce(first, last, result, function, queue)
66 Объявляет — meta_kernel k("reduce_on_cpu");
67 Объявляет — buffer output(context, sizeof(result_type) * compute_units);
69 Объявляет — size_t count_arg = k.add_arg<uint_>("count");
70 Объявляет — size_t output_arg = k.add_arg<result_type *>(memory_object::global_memory, "output");
73 Операция — k << "uint block = " << "(uint)ceil(((float)count)/get_global_size(0));\n" << "uint index = get_global_id(0) * block;\n" << "uint end = min(count, index + block);\n" << k.decl<result_type>("result") << " = " << first[k.var<uint_>("index")] << ";\n" << "index++;\n" << "while(index < end){\n" << "result = " << function(k.var<T>("result"), first[k.var<uint_>("index")]) << ";\n" << "index++;\n" << "}\n" << "output[get_global_id(0)] = result;\n"
88 Объявляет — size_t global_work_size = compute_units;
89 Объявляет — kernel kernel = k.compile(context);
92 Вызывает kernel.set_arg(count_arg, static_cast<uint_>(count))
93 Вызывает kernel.set_arg(output_arg, output)
94 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, global_work_size, 0)
97 Вызывает reduce_on_cpu( make_buffer_iterator<result_type>(output), make_buffer_iterator<result_type>(output, global_work_size), result, function, queue )
```

<a id="sym-1627599"></a>

## boost::compute::detail::ReduceBody::body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_on_gpu.hpp, строка 35 · function

```
std::string boost::compute::detail::ReduceBody::body()
```

AST · строки 35–47

```
37 Объявляет — std::stringstream k;
39 Операция — k << "for(int i = 1; i < TPB; i <<= 1){\n" << "   barrier(CLK_LOCAL_MEM_FENCE);\n" << "   uint mask = (i << 1) - 1;\n" << "   if((lid & mask) == 0){\n" << "       scratch[lid] += scratch[lid+i];\n" << "   }\n" << "}\n"
46 Возвращает k.str()
```

<a id="sym-1627600"></a>

## boost::compute::detail::ReduceBody::body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_on_gpu.hpp, строка 57 · function

```
std::string boost::compute::detail::ReduceBody::body()
```

AST · строки 57–85

```
59 Объявляет — std::stringstream k;
63 Операция — k << "barrier(CLK_LOCAL_MEM_FENCE);\n" << "if(TPB >= 1024){\n" << "if(lid < 512) { sum += scratch[lid + 512]; scratch[lid] = sum;} barrier(CLK_LOCAL_MEM_FENCE);}\n" << "if(TPB >= 512){\n" << "if(lid < 256) { sum += scratch[lid + 256]; scratch[lid] = sum;} barrier(CLK_LOCAL_MEM_FENCE);}\n" << "if(TPB >= 256){\n" << "if(lid < 128) { sum += scratch[lid + 128]; scratch[lid] = sum;} barrier(CLK_LOCAL_MEM_FENCE);}\n" << "if(TPB >= 128){\n" << "if(lid < 64) { sum += scratch[lid + 64]; scratch[lid] = sum;} barrier(CLK_LOCAL_MEM_FENCE);} \n" << // warp reduction "if(lid < 32){\n" << // volatile this way we don't need any barrier "volatile __local " << type_name<T>() << " *lmem = scratch;\n" << "if(TPB >= 64) { lmem[lid] = sum = sum + lmem[lid+32];} \n" << "if(TPB >= 32) { lmem[lid] = sum = sum + lmem[lid+16];} \n" << "if(TPB >= 16) { lmem[lid] = sum = sum + lmem[lid+ 8];} \n" << "if(TPB >=  8) { lmem[lid] = sum = sum + lmem[lid+ 4];} \n" << "if(TPB >=  4) { lmem[lid] = sum = sum + lmem[lid+ 2];} \n" << "if(TPB >=  2) { lmem[lid] = sum = sum + lmem[lid+ 1];} \n" << "}\n"
84 Возвращает k.str()
```

<a id="sym-1627601"></a>

## boost::compute::detail::initial_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_on_gpu.hpp, строка 89 · function

```
void boost::compute::detail::initial_reduce(InputIterator first,InputIterator last,buffer result,const Function & function,kernel & reduce_kernel,const uint_ vpt,const uint_ tpb,command_queue & queue)
```

AST · строки 89–142

```
98 Операция — (void) function
99 Операция — (void) reduce_kernel
101 Операция — typedef typename std::iterator_traits<InputIterator>::value_type Arg;
102 Операция — typedef typename boost::tr1_result_of<Function(Arg, Arg)>::type T;
104 Объявляет — size_t count = std::distance(first, last);
105 Объявляет — detail::meta_kernel k("initial_reduce");
106 Вызывает k.add_set_arg<const uint_>("count", uint_(count))
107 Объявляет — size_t output_arg = k.add_arg<T *>(memory_object::global_memory, "output");
109 Операция — k << k.decl<const uint_>("offset") << " = get_group_id(0) * VPT * TPB;\n" << k.decl<const uint_>("lid") << " = get_local_id(0);\n" << "__local " << type_name<T>() << " scratch[TPB];\n" << // private reduction k.decl<T>("sum") << " = 0;\n" << "for(uint i = 0; i < VPT; i++){\n" << "    if(offset + lid + i*TPB < count){\n" << "        sum = sum + " << first[k.var<uint_>("offset+lid+i*TPB")] << ";\n" << "    }\n" << "}\n" << "scratch[lid] = sum;\n" << // local reduction ReduceBody<T,false>::body() << // write sum to output "if(lid == 0){\n" << "    output[get_group_id(0)] = scratch[0];\n" << "}\n"
133 Объявляет — const context &context = queue.get_context();
134 Объявляет — std::stringstream options;
135 Операция — options << "-DVPT=" << vpt << " -DTPB=" << tpb
136 Объявляет — kernel generic_reduce_kernel = k.compile(context, options.str());
137 Вызывает generic_reduce_kernel.set_arg(output_arg, result)
139 Объявляет — size_t work_size = calculate_work_size(count, vpt, tpb);
141 Вызывает queue.enqueue_1d_range_kernel(generic_reduce_kernel, 0, work_size, tpb)
```

<a id="sym-1627602"></a>

## boost::compute::detail::initial_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_on_gpu.hpp, строка 145 · function

```
void boost::compute::detail::initial_reduce(const buffer_iterator<T> & first,const buffer_iterator<T> & last,const buffer & result,const plus<T> & function,kernel & reduce_kernel,const uint_ vpt,const uint_ tpb,command_queue & queue)
```

AST · строки 145–167

```
154 Операция — (void) function
156 Объявляет — size_t count = std::distance(first, last);
158 Вызывает reduce_kernel.set_arg(0, first.get_buffer())
159 Вызывает reduce_kernel.set_arg(1, uint_(first.get_index()))
160 Вызывает reduce_kernel.set_arg(2, uint_(count))
161 Вызывает reduce_kernel.set_arg(3, result)
162 Вызывает reduce_kernel.set_arg(4, uint_(0))
164 Объявляет — size_t work_size = calculate_work_size(count, vpt, tpb);
166 Вызывает queue.enqueue_1d_range_kernel(reduce_kernel, 0, work_size, tpb)
```

<a id="sym-1627603"></a>

## boost::compute::detail::reduce_on_gpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/reduce_on_gpu.hpp, строка 170 · function

```
void boost::compute::detail::reduce_on_gpu(InputIterator first,InputIterator last,buffer_iterator<T> result,Function function,command_queue & queue)
```

AST · строки 170–280

```
176 Объявляет — const device &device = queue.get_device();
177 Объявляет — const context &context = queue.get_context();
179 Объявляет — detail::meta_kernel k("reduce");
180 Вызывает k.add_arg<const T*>(memory_object::global_memory, "input")
181 Вызывает k.add_arg<const uint_>("offset")
182 Вызывает k.add_arg<const uint_>("count")
183 Вызывает k.add_arg<T*>(memory_object::global_memory, "output")
184 Вызывает k.add_arg<const uint_>("output_offset")
186 Операция — k << k.decl<const uint_>("block_offset") << " = get_group_id(0) * VPT * TPB;\n" << "__global const " << type_name<T>() << " *block = input + offset + block_offset;\n" << k.decl<const uint_>("lid") << " = get_local_id(0);\n" << "__local " << type_name<T>() << " scratch[TPB];\n" << // private reduction k.decl<T>("sum") << " = 0;\n" << "for(uint i = 0; i < VPT; i++){\n" << "    if(block_offset + lid + i*TPB < count){\n" << "        sum = sum + block[lid+i*TPB]; \n" << "    }\n" << "}\n" << "scratch[lid] = sum;\n"
203 Если (is_nvidia_device(device))
204   Операция — k << ReduceBody<T,true>::body()
205 Иначе
206   Операция — k << ReduceBody<T,false>::body()
208 Операция — k << // write sum to output "if(lid == 0){\n" << "    output[output_offset + get_group_id(0)] = scratch[0];\n" << "}\n"
214 Объявляет — std::string cache_key = std::string("__boost_reduce_on_gpu_") + type_name<T>();
217 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
220 Объявляет — uint_ vpt = parameters->get(cache_key, "vpt", 8);
221 Объявляет — uint_ tpb = parameters->get(cache_key, "tpb", 128);
224 Объявляет — std::stringstream options;
225 Операция — options << "-DT=" << type_name<T>() << " -DVPT=" << vpt << " -DTPB=" << tpb
230 Объявляет — boost::shared_ptr<program_cache> cache = program_cache::get_global_cache(context);
233 Объявляет — program reduce_program = cache->get_or_build( cache_key, options.str(), k.source(), context );
238 Объявляет — kernel reduce_kernel(reduce_program, "reduce");
240 Объявляет — size_t count = std::distance(first, last);
243 Объявляет — buffer ping(context, std::ceil(float(count) / vpt / tpb) * sizeof(T));
244 Вызывает initial_reduce(first, last, ping, function, reduce_kernel, vpt, tpb, queue)
247 Записывает в count значение static_cast<size_t>(std::ceil(float(count) / vpt / tpb))
250 Объявляет — const buffer *input_buffer = &ping;
251 Объявляет — buffer pong(context, static_cast<size_t>(count / vpt / tpb * sizeof(T)));
252 Объявляет — const buffer *output_buffer = &pong;
253 Если (count > vpt * tpb)
254   Цикл с условием — while(count > vpt * tpb)
255     Вызывает reduce_kernel.set_arg(0, *input_buffer)
256     Вызывает reduce_kernel.set_arg(1, uint_(0))
257     Вызывает reduce_kernel.set_arg(2, uint_(count))
258     Вызывает reduce_kernel.set_arg(3, *output_buffer)
259     Вызывает reduce_kernel.set_arg(4, uint_(0))
261     Объявляет — size_t work_size = static_cast<size_t>(std::ceil(float(count) / vpt));
262     Если (work_size % tpb != 0)
263       Обновляет work_size операцией += с tpb - work_size % tpb
265     Вызывает queue.enqueue_1d_range_kernel(reduce_kernel, 0, work_size, tpb)
267     Вызывает std::swap(input_buffer, output_buffer)
268     Записывает в count значение static_cast<size_t>(std::ceil(float(count) / vpt / tpb))
273 Вызывает reduce_kernel.set_arg(0, *input_buffer)
274 Вызывает reduce_kernel.set_arg(1, uint_(0))
275 Вызывает reduce_kernel.set_arg(2, uint_(count))
276 Вызывает reduce_kernel.set_arg(3, result.get_buffer())
277 Вызывает reduce_kernel.set_arg(4, uint_(result.get_index()))
279 Вызывает queue.enqueue_1d_range_kernel(reduce_kernel, 0, tpb, tpb)
```

<a id="sym-1627604"></a>

## boost::compute::detail::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/scan.hpp, строка 23 · function

```
OutputIterator boost::compute::detail::scan(InputIterator first,InputIterator last,OutputIterator result,bool exclusive,T init,BinaryOperator op,command_queue & queue)
```

AST · строки 23–39

```
31 Объявляет — const device &device = queue.get_device();
33 Если (device.type() & device::cpu)
34   Возвращает scan_on_cpu(first, last, result, exclusive, init, op, queue)
36 Иначе
37   Возвращает scan_on_gpu(first, last, result, exclusive, init, op, queue)
```

<a id="sym-1627605"></a>

## boost::compute::detail::scan_on_cpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/scan_on_cpu.hpp, строка 29 · function

```
OutputIterator boost::compute::detail::scan_on_cpu(InputIterator first,InputIterator last,OutputIterator result,bool exclusive,T init,BinaryOperator op,command_queue & queue)
```

AST · строки 29–199

```
37 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
39 Операция — typedef typename std::iterator_traits<OutputIterator>::value_type output_type;
42 Объявляет — const context &context = queue.get_context();
43 Объявляет — const device &device = queue.get_device();
44 Объявляет — const size_t compute_units = queue.get_device().compute_units();
46 Объявляет — boost::shared_ptr<parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
49 Объявляет — std::string cache_key = "__boost_scan_cpu_" + boost::lexical_cast<std::string>(sizeof(T));
54 Объявляет — uint_ serial_scan_threshold = parameters->get(cache_key, "serial_scan_threshold", 16384 * sizeof(T));
56 Записывает в serial_scan_threshold значение (std::max)(serial_scan_threshold, uint_(compute_units))
59 Объявляет — size_t count = detail::iterator_range_size(first, last);
60 Если (count == 0)
61   Возвращает result
63 Иначе
63   Если (count < serial_scan_threshold)
64     Возвращает serial_scan(first, last, result, exclusive, init, op, queue)
67 Объявляет — buffer block_partial_sums(context, sizeof(output_type) * compute_units );
70 Объявляет — meta_kernel k("scan_on_cpu_block_scan");
73 Объявляет — size_t count_arg = k.add_arg<uint_>("count");
74 Объявляет — size_t init_arg = k.add_arg<output_type>("initial_value");
75 Объявляет — size_t block_partial_sums_arg = k.add_arg<output_type *>(memory_object::global_memory, "block_partial_sums");
78 Операция — k << "uint block = (count + get_global_size(0))/(get_global_size(0) + 1);\n" << "uint index = get_global_id(0) * block;\n" << "uint end = min(count, index + block);\n" << "if(index >= end) return;\n"
84 Если (!exclusive)
85   Операция — k << k.decl<output_type>("sum") << " = " << first[k.var<uint_>("index")] << ";\n" << result[k.var<uint_>("index")] << " = sum;\n" << "index++;\n"
91 Иначе
92   Операция — k << k.decl<output_type>("sum") << ";\n" << "if(index == 0){\n" << "sum = initial_value;\n" << "}\n" << "else {\n" << "sum = " << first[k.var<uint_>("index")] << ";\n" << "index++;\n" << "}\n"
103 Операция — k << "while(index < end){\n" << // load next value k.decl<const input_type>("value") << " = " << first[k.var<uint_>("index")] << ";\n"
109 Если (exclusive)
110   Операция — k << "if(get_global_id(0) == 0){\n" << result[k.var<uint_>("index")] << " = sum;\n" << "}\n"
115 Операция — k << "sum = " << op(k.var<output_type>("sum"), k.var<output_type>("value")) << ";\n"
119 Если (!exclusive)
120   Операция — k << "if(get_global_id(0) == 0){\n" << result[k.var<uint_>("index")] << " = sum;\n" << "}\n"
126 Операция — k << "index++;\n" << "}\n" << // end while "block_partial_sums[get_global_id(0)] = sum;\n"
132 Объявляет — kernel block_scan_kernel = k.compile(context);
135 Вызывает block_scan_kernel.set_arg(count_arg, static_cast<uint_>(count))
136 Вызывает block_scan_kernel.set_arg(init_arg, static_cast<output_type>(init))
137 Вызывает block_scan_kernel.set_arg(block_partial_sums_arg, block_partial_sums)
140 Объявляет — size_t global_work_size = compute_units;
141 Вызывает queue.enqueue_1d_range_kernel(block_scan_kernel, 0, global_work_size, 0)
144 Если (compute_units < 2)
145   Возвращает result + count
149 Объявляет — meta_kernel l("scan_on_cpu_final_scan");
152 Записывает в count_arg значение l.add_arg<uint_>("count")
153 Записывает в block_partial_sums_arg значение l.add_arg<output_type *>(memory_object::global_memory, "block_partial_sums")
156 Операция — l << "uint block = (count + get_global_size(0))/(get_global_size(0) + 1);\n" << "uint index = block + get_global_id(0) * block;\n" << "uint end = min(count, index + block);\n" << k.decl<output_type>("sum") << " = block_partial_sums[0];\n" << "for(uint i = 0; i < get_global_id(0); i++) {\n" << "sum = " << op(k.var<output_type>("sum"), k.var<output_type>("block_partial_sums[i + 1]")) << ";\n" << "}\n" << "while(index < end){\n"
167 Если (exclusive)
168   Операция — l << l.decl<output_type>("value") << " = " << first[k.var<uint_>("index")] << ";\n" << result[k.var<uint_>("index")] << " = sum;\n" << "sum = " << op(k.var<output_type>("sum"), k.var<output_type>("value")) << ";\n"
175 Иначе
176   Операция — l << "sum = " << op(k.var<output_type>("sum"), first[k.var<uint_>("index")]) << ";\n" << result[k.var<uint_>("index")] << " = sum;\n"
181 Операция — l << "index++;\n" << "}\n"
187 Объявляет — kernel final_scan_kernel = l.compile(context);
190 Вызывает final_scan_kernel.set_arg(count_arg, static_cast<uint_>(count))
191 Вызывает final_scan_kernel.set_arg(block_partial_sums_arg, block_partial_sums)
194 Записывает в global_work_size значение compute_units
195 Вызывает queue.enqueue_1d_range_kernel(final_scan_kernel, 0, global_work_size, 0)
198 Возвращает result + count
```

<a id="sym-1627606"></a>

## boost::compute::detail::local_scan_kernel::local_scan_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/scan_on_gpu.hpp, строка 30 · function

```
boost::compute::detail::local_scan_kernel::local_scan_kernel(InputIterator first,InputIterator last,OutputIterator result,bool exclusive,BinaryOperator op)
```

AST · строки 30–123

```
35 Инициализирует — : meta_kernel("local_scan")
37 Операция — typedef typename std::iterator_traits<InputIterator>::value_type T;
39 Операция — (void) last
41 Объявляет — bool checked = true;
43 Записывает в m_block_sums_arg значение add_arg<T *>(memory_object::global_memory, "block_sums")
44 Записывает в m_scratch_arg значение add_arg<T *>(memory_object::local_memory, "scratch")
45 Записывает в m_block_size_arg значение add_arg<const cl_uint>("block_size")
46 Записывает в m_count_arg значение add_arg<const cl_uint>("count")
47 Записывает в m_init_value_arg значение add_arg<const T>("init")
50 Операция — *this << "const uint gid = get_global_id(0);\n" << "const uint lid = get_local_id(0);\n"
55 Если (checked)
56   Операция — *this << "if(gid < count){\n"
61 Если (exclusive)
62   Операция — *this << decl<const T>("local_init") << "= (gid == 0) ? init : 0;\n" << "if(lid == 0){ scratch[lid] = local_init; }\n" << "else { scratch[lid] = " << first[expr<cl_uint>("gid-1")] << "; }\n"
67 Иначе
68   Операция — *this << "scratch[lid] = " << first[expr<cl_uint>("gid")] << ";\n"
72 Если (checked)
73   Операция — *this << "}\n" "else {\n" << "    scratch[lid] = 0;\n" << "}\n"
81 Операция — *this << "barrier(CLK_LOCAL_MEM_FENCE);\n"
85 Операция — *this << "for(uint i = 1; i < block_size; i <<= 1){\n" << "    " << decl<const T>("x") << " = lid >= i ? scratch[lid-i] : 0;\n" << "    barrier(CLK_LOCAL_MEM_FENCE);\n" << "    if(lid >= i){\n" << "        scratch[lid] = " << op(var<T>("scratch[lid]"), var<T>("x")) << ";\n" << "    }\n" << "    barrier(CLK_LOCAL_MEM_FENCE);\n" << "}\n"
96 Если (checked)
97   Операция — *this << "if(gid < count){\n"
101 Операция — *this << result[expr<cl_uint>("gid")] << " = scratch[lid];\n"
104 Если (checked)
105   Операция — *this << "}\n"
109 Если (exclusive)
110   Операция — *this << "if(lid == block_size - 1 && gid < count) {\n" << "    block_sums[get_group_id(0)] = " << op(first[expr<cl_uint>("gid")], var<T>("scratch[lid]")) << ";\n" << "}\n"
117 Иначе
118   Операция — *this << "if(lid == block_size - 1){\n" << "    block_sums[get_group_id(0)] = scratch[lid];\n" << "}\n"
```

<a id="sym-1627607"></a>

## boost::compute::detail::write_scanned_output_kernel::write_scanned_output_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/scan_on_gpu.hpp, строка 136 · function

```
boost::compute::detail::write_scanned_output_kernel::write_scanned_output_kernel(BinaryOperator op)
```

AST · строки 136–163

```
137 Инициализирует — : meta_kernel("write_scanned_output")
139 Объявляет — bool checked = true;
141 Записывает в m_output_arg значение add_arg<T *>(memory_object::global_memory, "output")
142 Записывает в m_block_sums_arg значение add_arg<const T *>(memory_object::global_memory, "block_sums")
143 Записывает в m_count_arg значение add_arg<const cl_uint>("count")
146 Операция — *this << "const uint gid = get_global_id(0);\n" << "const uint block_id = get_group_id(0);\n"
151 Если (checked)
152   Операция — *this << "if(gid < count){\n"
156 Операция — *this << "output[gid] = " << op(var<T>("block_sums[block_id]"), var<T>("output[gid] ")) << ";\n"
160 Если (checked)
161   Операция — *this << "}\n"
```

<a id="sym-1627608"></a>

## boost::compute::detail::pick_scan_block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/scan_on_gpu.hpp, строка 171 · function

```
size_t boost::compute::detail::pick_scan_block_size(InputIterator first,InputIterator last)
```

AST · строки 171–185

```
173 Объявляет — size_t count = iterator_range_size(first, last);
175 Если (count == 0)
175   Возвращает 0
176 Иначе
176   Если (count <= 1)
176     Возвращает 1
177   Иначе
177     Если (count <= 2)
177       Возвращает 2
178     Иначе
178       Если (count <= 4)
178         Возвращает 4
179       Иначе
179         Если (count <= 8)
179           Возвращает 8
180         Иначе
180           Если (count <= 16)
180             Возвращает 16
181           Иначе
181             Если (count <= 32)
181               Возвращает 32
182             Иначе
182               Если (count <= 64)
182                 Возвращает 64
183               Иначе
183                 Если (count <= 128)
183                   Возвращает 128
184                 Иначе
184                   Возвращает 256
```

<a id="sym-1627609"></a>

## boost::compute::detail::scan_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/scan_on_gpu.hpp, строка 188 · function

```
OutputIterator boost::compute::detail::scan_impl(InputIterator first,InputIterator last,OutputIterator result,bool exclusive,T init,BinaryOperator op,command_queue & queue)
```

AST · строки 188–267

```
196 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
199 Операция — typedef typename std::iterator_traits<InputIterator>::difference_type difference_type;
202 Операция — typedef typename std::iterator_traits<OutputIterator>::value_type output_type;
206 Объявляет — const context &context = queue.get_context();
207 Объявляет — const size_t count = detail::iterator_range_size(first, last);
209 Объявляет — size_t block_size = pick_scan_block_size(first, last);
210 Объявляет — size_t block_count = count / block_size;
212 Если (block_count * block_size < count)
213   Операция — block_count++
216 Объявляет — ::boost::compute::vector<input_type> block_sums(block_count, context);
219 Объявляет — input_type zero;
220 Вызывает std::memset(&zero, 0, sizeof(input_type))
221 Вызывает ::boost::compute::fill(block_sums.begin(), block_sums.end(), zero, queue)
224 Объявляет — local_scan_kernel<InputIterator, OutputIterator, BinaryOperator> local_scan_kernel(first, last, result, exclusive, op);
227 Объявляет — ::boost::compute::kernel kernel = local_scan_kernel.compile(context);
228 Вызывает kernel.set_arg(local_scan_kernel.m_scratch_arg, local_buffer<input_type>(block_size))
229 Вызывает kernel.set_arg(local_scan_kernel.m_block_sums_arg, block_sums)
230 Вызывает kernel.set_arg(local_scan_kernel.m_block_size_arg, static_cast<cl_uint>(block_size))
231 Вызывает kernel.set_arg(local_scan_kernel.m_count_arg, static_cast<cl_uint>(count))
232 Вызывает kernel.set_arg(local_scan_kernel.m_init_value_arg, static_cast<output_type>(init))
234 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, block_count * block_size, block_size)
240 Если (block_count > 1)
241   Вызывает scan_impl(block_sums.begin(), block_sums.end(), block_sums.begin(), false, init, op, queue )
252 Если (block_count > 1)
253   Объявляет — write_scanned_output_kernel<input_type, BinaryOperator> write_output_kernel(op);
255   Записывает в kernel значение write_output_kernel.compile(context)
256   Вызывает kernel.set_arg(write_output_kernel.m_output_arg, result.get_buffer())
257   Вызывает kernel.set_arg(write_output_kernel.m_block_sums_arg, block_sums)
258   Вызывает kernel.set_arg(write_output_kernel.m_count_arg, static_cast<cl_uint>(count))
260   Вызывает queue.enqueue_1d_range_kernel(kernel, block_size, block_count * block_size, block_size)
266 Возвращает result + static_cast<difference_type>(count)
```

<a id="sym-1627610"></a>

## boost::compute::detail::dispatch_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/scan_on_gpu.hpp, строка 270 · function

```
OutputIterator boost::compute::detail::dispatch_scan(InputIterator first,InputIterator last,OutputIterator result,bool exclusive,T init,BinaryOperator op,command_queue & queue)
```

Возвращает результат scan_impl с аргументами first, last, result, exclusive, init, op, queue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–279

```
278 Возвращает scan_impl(first, last, result, exclusive, init, op, queue)
```

<a id="sym-1627611"></a>

## boost::compute::detail::dispatch_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/scan_on_gpu.hpp, строка 282 · function

```
InputIterator boost::compute::detail::dispatch_scan(InputIterator first,InputIterator last,InputIterator result,bool exclusive,T init,BinaryOperator op,command_queue & queue)
```

AST · строки 282–308

```
290 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
292 Если (first == result)
294   Объявляет — const context &context = queue.get_context();
297   Объявляет — size_t count = iterator_range_size(first, last);
298   Объявляет — vector<value_type> tmp(count, context);
299   Вызывает copy(first, last, tmp.begin(), queue)
302   Возвращает scan_impl(tmp.begin(), tmp.end(), first, exclusive, init, op, queue)
304 Иначе
306   Возвращает scan_impl(first, last, result, exclusive, init, op, queue)
```

<a id="sym-1627612"></a>

## boost::compute::detail::scan_on_gpu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/scan_on_gpu.hpp, строка 311 · function

```
OutputIterator boost::compute::detail::scan_on_gpu(InputIterator first,InputIterator last,OutputIterator result,bool exclusive,T init,BinaryOperator op,command_queue & queue)
```

AST · строки 311–324

```
319 Если (first == last)
320   Возвращает result
323 Возвращает dispatch_scan(first, last, result, exclusive, init, op, queue)
```

<a id="sym-1627613"></a>

## boost::compute::detail::search_kernel::search_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/search_all.hpp, строка 34 · function

```
boost::compute::detail::search_kernel::search_kernel()
```

AST · строки 34–35

```
34 Инициализирует — : meta_kernel("search")
35 Пустое тело функции.
```

<a id="sym-1627614"></a>

## boost::compute::detail::search_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/search_all.hpp, строка 37 · function

```
void boost::compute::detail::search_kernel::set_range(PatternIterator p_first,PatternIterator p_last,TextIterator t_first,TextIterator t_last,OutputIterator result)
```

AST · строки 37–63

```
43 Записывает в m_p_count значение iterator_range_size(p_first, p_last)
44 Записывает в m_p_count_arg значение add_arg<uint_>("p_count")
46 Записывает в m_count значение iterator_range_size(t_first, t_last)
47 Записывает в m_count значение m_count + 1 - m_p_count
49 Операция — *this << "uint i = get_global_id(0);\n" << "const uint i1 = i;\n" << "uint j;\n" << "for(j = 0; j<p_count; j++,i++)\n" << "{\n" << "   if(" << p_first[expr<uint_>("j")] << " != " << t_first[expr<uint_>("i")] << ")\n" << "       j = p_count + 1;\n" << "}\n" << "if(j == p_count)\n" << result[expr<uint_>("i1")] << " = 1;\n" << "else\n" << result[expr<uint_>("i1")] << " = 0;\n"
```

<a id="sym-1627615"></a>

## boost::compute::detail::search_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/search_all.hpp, строка 65 · function

```
event boost::compute::detail::search_kernel::exec(command_queue & queue)
```

AST · строки 65–74

```
67 Если (m_count == 0)
68   Возвращает event()
71 Вызывает set_arg(m_p_count_arg, uint_(m_p_count))
73 Возвращает exec_1d(queue, 0, m_count)
```

<a id="sym-1627616"></a>

## boost::compute::detail::serial_accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/serial_accumulate.hpp, строка 23 · function

```
void boost::compute::detail::serial_accumulate(InputIterator first,InputIterator last,OutputIterator result,T init,BinaryFunction function,command_queue & queue)
```

AST · строки 23–50

```
30 Объявляет — const context &context = queue.get_context();
31 Объявляет — size_t count = detail::iterator_range_size(first, last);
33 Объявляет — meta_kernel k("serial_accumulate");
34 Объявляет — size_t init_arg = k.add_arg<T>("init");
35 Объявляет — size_t count_arg = k.add_arg<cl_uint>("count");
37 Операция — k << k.decl<T>("result") << " = init;\n" << "for(uint i = 0; i < count; i++)\n" << "    result = " << function(k.var<T>("result"), first[k.var<cl_uint>("i")]) << ";\n" << result[0] << " = result;\n"
44 Объявляет — kernel kernel = k.compile(context);
46 Вызывает kernel.set_arg(init_arg, init)
47 Вызывает kernel.set_arg(count_arg, static_cast<cl_uint>(count))
49 Вызывает queue.enqueue_task(kernel)
```

<a id="sym-1627617"></a>

## boost::compute::detail::serial_count_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/serial_count_if.hpp, строка 26 · function

```
size_t boost::compute::detail::serial_count_if(InputIterator first,InputIterator last,Predicate predicate,command_queue & queue)
```

AST · строки 26–62

```
31 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
33 Объявляет — const context &context = queue.get_context();
34 Объявляет — size_t size = iterator_range_size(first, last);
36 Объявляет — meta_kernel k("serial_count_if");
37 Вызывает k.add_set_arg("size", static_cast<uint_>(size))
38 Объявляет — size_t result_arg = k.add_arg<uint_ *>(memory_object::global_memory, "result");
40 Операция — k << "uint count = 0;\n" << "for(uint i = 0; i < size; i++){\n" << k.decl<const value_type>("value") << "=" << first[k.var<uint_>("i")] << ";\n" << "if(" << predicate(k.var<const value_type>("value")) << "){\n" << "count++;\n" << "}\n" "}\n" "*result = count;\n"
51 Объявляет — kernel kernel = k.compile(context);
54 Объявляет — scalar<uint_> result(context);
55 Вызывает kernel.set_arg(result_arg, result.get_buffer())
58 Вызывает queue.enqueue_task(kernel)
61 Возвращает result.read(queue)
```

<a id="sym-1627618"></a>

## boost::compute::detail::serial_find_extrema

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/serial_find_extrema.hpp, строка 25 · function

```
InputIterator boost::compute::detail::serial_find_extrema(InputIterator first,InputIterator last,Compare compare,const bool find_minimum,command_queue & queue)
```

AST · строки 25–81

```
31 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
32 Операция — typedef typename std::iterator_traits<InputIterator>::difference_type difference_type;
34 Объявляет — const context &context = queue.get_context();
36 Объявляет — meta_kernel k("serial_find_extrema");
38 Операция — k << k.decl<value_type>("value") << " = " << first[k.expr<uint_>("0")] << ";\n" << k.decl<uint_>("value_index") << " = 0;\n" << "for(uint i = 1; i < size; i++){\n" << "  " << k.decl<value_type>("candidate") << "=" << first[k.expr<uint_>("i")] << ";\n" << "#ifndef BOOST_COMPUTE_FIND_MAXIMUM\n" << "  if(" << compare(k.var<value_type>("candidate"), k.var<value_type>("value")) << "){\n" << "#else\n" << "  if(" << compare(k.var<value_type>("value"), k.var<value_type>("candidate")) << "){\n" << "#endif\n" << "    value = candidate;\n" << "    value_index = i;\n" << "  }\n" << "}\n" << "*index = value_index;\n"
59 Объявляет — size_t index_arg_index = k.add_arg<uint_ *>(memory_object::global_memory, "index");
60 Объявляет — size_t size_arg_index = k.add_arg<uint_>("size");
62 Объявляет — std::string options;
63 Если (!find_minimum)
64   Записывает в options значение "-DBOOST_COMPUTE_FIND_MAXIMUM"
66 Объявляет — kernel kernel = k.compile(context, options);
69 Объявляет — scalar<uint_> index(context);
70 Вызывает kernel.set_arg(index_arg_index, index.get_buffer())
73 Объявляет — size_t count = iterator_range_size(first, last);
74 Вызывает kernel.set_arg(size_arg_index, static_cast<uint_>(count))
77 Вызывает queue.enqueue_task(kernel)
80 Возвращает first + static_cast<difference_type>(index.read(queue))
```

<a id="sym-1627619"></a>

## boost::compute::detail::serial_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/serial_merge.hpp, строка 28 · function

```
OutputIterator boost::compute::detail::serial_merge(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,Compare comp,command_queue & queue)
```

AST · строки 28–91

```
36 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type input_type1;
39 Операция — typedef typename std::iterator_traits<InputIterator2>::value_type input_type2;
42 Операция — typedef typename std::iterator_traits<OutputIterator>::difference_type result_difference_type;
46 Объявляет — std::ptrdiff_t size1 = std::distance(first1, last1);
47 Объявляет — std::ptrdiff_t size2 = std::distance(first2, last2);
49 Объявляет — meta_kernel k("serial_merge");
50 Вызывает k.add_set_arg<uint_>("size1", static_cast<uint_>(size1))
51 Вызывает k.add_set_arg<uint_>("size2", static_cast<uint_>(size2))
53 Операция — k << "uint i = 0;\n" << // index in result range "uint j = 0;\n" << // index in first input range "uint k = 0;\n" << // index in second input range // fetch initial values from each range k.decl<input_type1>("j_value") << " = " << first1[0] << ";\n" << k.decl<input_type2>("k_value") << " = " << first2[0] << ";\n" << // merge values from both input ranges to the result range "while(j < size1 && k < size2){\n" << "    if(" << comp(k.var<input_type1>("j_value"), k.var<input_type2>("k_value")) << "){\n" << "        " << result[k.var<uint_>("i++")] << " = j_value;\n" << "        j_value = " << first1[k.var<uint_>("++j")] << ";\n" << "    }\n" << "    else{\n" "        " << result[k.var<uint_>("i++")] << " = k_value;\n" "        k_value = " << first2[k.var<uint_>("++k")] << ";\n" << "    }\n" "}\n" // copy any remaining values from first range "while(j < size1){\n" << result[k.var<uint_>("i++")] << " = " << first1[k.var<uint_>("j++")] << ";\n" << "}\n" // copy any remaining values from second range "while(k < size2){\n" << result[k.var<uint_>("i++")] << " = " << first2[k.var<uint_>("k++")] << ";\n" << "}\n"
88 Вызывает k.exec(queue)
90 Возвращает result + static_cast<result_difference_type>(size1 + size2)
```

<a id="sym-1627620"></a>

## boost::compute::detail::serial_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/serial_reduce.hpp, строка 25 · function

```
void boost::compute::detail::serial_reduce(InputIterator first,InputIterator last,OutputIterator result,BinaryFunction function,command_queue & queue)
```

AST · строки 25–57

```
31 Операция — typedef typename std::iterator_traits<InputIterator>::value_type T;
33 Операция — typedef typename ::boost::compute::result_of<BinaryFunction(T, T)>::type result_type;
36 Объявляет — const context &context = queue.get_context();
37 Объявляет — size_t count = detail::iterator_range_size(first, last);
38 Если (count == 0)
39   Завершает вызов без значения
42 Объявляет — meta_kernel k("serial_reduce");
43 Объявляет — size_t count_arg = k.add_arg<cl_uint>("count");
45 Операция — k << k.decl<result_type>("result") << " = " << first[0] << ";\n" << "for(uint i = 1; i < count; i++)\n" << "    result = " << function(k.var<T>("result"), first[k.var<uint_>("i")]) << ";\n" << result[0] << " = result;\n"
52 Объявляет — kernel kernel = k.compile(context);
54 Вызывает kernel.set_arg(count_arg, static_cast<uint_>(count))
56 Вызывает queue.enqueue_task(kernel)
```

<a id="sym-1627621"></a>

## boost::compute::detail::serial_reduce_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/serial_reduce_by_key.hpp, строка 31 · function

```
size_t boost::compute::detail::serial_reduce_by_key(InputKeyIterator keys_first,InputKeyIterator keys_last,InputValueIterator values_first,OutputKeyIterator keys_result,OutputValueIterator values_result,BinaryFunction function,BinaryPredicate predicate,command_queue & queue)
```

AST · строки 31–100

```
40 Операция — typedef typename std::iterator_traits<InputValueIterator>::value_type value_type;
42 Операция — typedef typename std::iterator_traits<InputKeyIterator>::value_type key_type;
44 Операция — typedef typename ::boost::compute::result_of<BinaryFunction(value_type, value_type)>::type result_type;
47 Объявляет — const context &context = queue.get_context();
48 Объявляет — size_t count = detail::iterator_range_size(keys_first, keys_last);
49 Если (count < 1)
50   Возвращает count
53 Объявляет — meta_kernel k("serial_reduce_by_key");
54 Объявляет — size_t count_arg = k.add_arg<uint_>("count");
55 Объявляет — size_t result_size_arg = k.add_arg<uint_ *>(memory_object::global_memory, "result_size");
58 Операция — k << k.decl<result_type>("result") << " = " << values_first[0] << ";\n" << k.decl<key_type>("previous_key") << " = " << keys_first[0] << ";\n" << k.decl<result_type>("value") << ";\n" << k.decl<key_type>("key") << ";\n" << k.decl<uint_>("size") << " = 1;\n" << keys_result[0] << " = previous_key;\n" << values_result[0] << " = result;\n" << "for(ulong i = 1; i < count; i++) {\n" << "    value = " << values_first[k.var<uint_>("i")] << ";\n" << "    key = " << keys_first[k.var<uint_>("i")] << ";\n" << "    if (" << predicate(k.var<key_type>("previous_key"), k.var<key_type>("key")) << ") {\n" << "        result = " << function(k.var<result_type>("result"), k.var<result_type>("value")) << ";\n" << "    }\n " << "    else { \n" << keys_result[k.var<uint_>("size - 1")] << " = previous_key;\n" << values_result[k.var<uint_>("size - 1")] << " = result;\n" << "        result = value;\n" << "        size++;\n" << "    } \n" << "    previous_key = key;\n" << "}\n" << keys_result[k.var<uint_>("size - 1")] << " = previous_key;\n" << values_result[k.var<uint_>("size - 1")] << " = result;\n" << "*result_size = size;"
91 Объявляет — kernel kernel = k.compile(context);
93 Объявляет — scalar<uint_> result_size(context);
94 Вызывает kernel.set_arg(result_size_arg, result_size.get_buffer())
95 Вызывает kernel.set_arg(count_arg, static_cast<uint_>(count))
97 Вызывает queue.enqueue_task(kernel)
99 Возвращает static_cast<size_t>(result_size.read(queue))
```

<a id="sym-1627622"></a>

## boost::compute::detail::serial_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/detail/serial_scan.hpp, строка 27 · function

```
OutputIterator boost::compute::detail::serial_scan(InputIterator first,InputIterator last,OutputIterator result,bool exclusive,T init,BinaryOperator op,command_queue & queue)
```

AST · строки 27–97

```
35 Если (first == last)
36   Возвращает result
39 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
41 Операция — typedef typename std::iterator_traits<OutputIterator>::value_type output_type;
44 Объявляет — const context &context = queue.get_context();
47 Объявляет — meta_kernel k("serial_scan");
50 Объявляет — size_t n_arg = k.add_arg<ulong_>("n");
51 Объявляет — size_t init_arg = k.add_arg<output_type>("initial_value");
53 Если (!exclusive)
54   Операция — k << k.decl<const ulong_>("start_idx") << " = 1;\n" << k.decl<output_type>("sum") << " = " << first[0] << ";\n" << result[0] << " = sum;\n"
59 Иначе
60   Операция — k << k.decl<const ulong_>("start_idx") << " = 0;\n" << k.decl<output_type>("sum") << " = initial_value;\n"
65 Операция — k << "for(ulong i = start_idx; i < n; i++){\n" << k.decl<const input_type>("x") << " = " << first[k.var<ulong_>("i")] << ";\n"
70 Если (exclusive)
71   Операция — k << result[k.var<ulong_>("i")] << " = sum;\n"
74 Операция — k << "    sum = " << op(k.var<output_type>("sum"), k.var<output_type>("x")) << ";\n"
78 Если (!exclusive)
79   Операция — k << result[k.var<ulong_>("i")] << " = sum;\n"
82 Операция — k << "}\n"
85 Объявляет — kernel scan_kernel = k.compile(context);
88 Объявляет — size_t n = detail::iterator_range_size(first, last);
89 Вызывает scan_kernel.set_arg<ulong_>(n_arg, n)
90 Вызывает scan_kernel.set_arg<output_type>(init_arg, static_cast<output_type>(init))
93 Вызывает queue.enqueue_1d_range_kernel(scan_kernel, 0, 1, 1)
96 Возвращает result + n
```

<a id="sym-1627623"></a>

## boost::compute::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/equal.hpp, строка 29 · function

```
bool boost::compute::equal(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,command_queue & queue=system::default_queue ())
```

AST · строки 29–40

```
34 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
35 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
36 Возвращает ::boost::compute::mismatch(first1, last1, first2, queue).first == last1
```

<a id="sym-1627624"></a>

## boost::compute::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/equal.hpp, строка 44 · function

```
bool boost::compute::equal(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,command_queue & queue=system::default_queue ())
```

AST · строки 44–57

```
50 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
51 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
52 Если (std::distance(first1, last1) != std::distance(first2, last2))
53   Возвращает false
56 Возвращает ::boost::compute::equal(first1, last1, first2, queue)
```

<a id="sym-1627625"></a>

## boost::compute::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/equal_range.hpp, строка 33 · function

```
std::pair<InputIterator,InputIterator> boost::compute::equal_range(InputIterator first,InputIterator last,const T & value,command_queue & queue=system::default_queue ())
```

AST · строки 33–43

```
38 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
39 Возвращает std::make_pair( ::boost::compute::lower_bound(first, last, value, queue), ::boost::compute::upper_bound(first, last, value, queue) )
```

<a id="sym-1627626"></a>

## boost::compute::exclusive_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/exclusive_scan.hpp, строка 57 · function

```
OutputIterator boost::compute::exclusive_scan(InputIterator first,InputIterator last,OutputIterator result,T init,BinaryOperator binary_op,command_queue & queue=system::default_queue ())
```

AST · строки 57–67

```
64 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
65 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
66 Возвращает detail::scan(first, last, result, true, init, binary_op, queue)
```

<a id="sym-1627627"></a>

## boost::compute::exclusive_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/exclusive_scan.hpp, строка 72 · function

```
OutputIterator boost::compute::exclusive_scan(InputIterator first,InputIterator last,OutputIterator result,T init,command_queue & queue=system::default_queue ())
```

AST · строки 72–86

```
78 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
79 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
80 Операция — typedef typename std::iterator_traits<OutputIterator>::value_type output_type;
83 Возвращает detail::scan(first, last, result, true, init, boost::compute::plus<output_type>(), queue)
```

<a id="sym-1627628"></a>

## boost::compute::exclusive_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/exclusive_scan.hpp, строка 91 · function

```
OutputIterator boost::compute::exclusive_scan(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 91–104

```
96 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
97 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
98 Операция — typedef typename std::iterator_traits<OutputIterator>::value_type output_type;
101 Возвращает detail::scan(first, last, result, true, output_type(0), boost::compute::plus<output_type>(), queue)
```

<a id="sym-1627629"></a>

## boost::compute::detail::fill_with_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/fill.hpp, строка 42 · function

```
void boost::compute::detail::fill_with_copy(BufferIterator first,size_t count,const T & value,command_queue & queue)
```

AST · строки 42–53

```
47 Вызывает ::boost::compute::copy( ::boost::compute::make_constant_iterator(value, 0), ::boost::compute::make_constant_iterator(value, count), first, queue )
```

<a id="sym-1627630"></a>

## boost::compute::detail::fill_async_with_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/fill.hpp, строка 57 · function

```
future<void> boost::compute::detail::fill_async_with_copy(BufferIterator first,size_t count,const T & value,command_queue & queue)
```

AST · строки 57–68

```
62 Возвращает ::boost::compute::copy_async( ::boost::compute::make_constant_iterator(value, 0), ::boost::compute::make_constant_iterator(value, count), first, queue )
```

<a id="sym-1627631"></a>

## boost::compute::detail::dispatch_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/fill.hpp, строка 103 · function

```
void boost::compute::detail::dispatch_fill(BufferIterator first,size_t count,const T & value,command_queue & queue,typename boost::enable_if<is_valid_fill_buffer_iterator<BufferIterator>>::type * =0)
```

AST · строки 103–146

```
111 Операция — typedef typename std::iterator_traits<BufferIterator>::value_type value_type;
113 Если (count == 0)
115   Завершает вызов без значения
119 Если (!queue.check_device_version(1, 2))
120   Возвращает fill_with_copy(first, count, value, queue)
123 Объявляет — value_type pattern = static_cast<value_type>(value);
124 Объявляет — size_t offset = static_cast<size_t>(first.get_index());
126 Если (count == 1)
130   Вызывает queue.enqueue_write_buffer( first.get_buffer(), offset * sizeof(value_type), sizeof(value_type), &pattern )
137 Иначе
138   Вызывает queue.enqueue_fill_buffer( first.get_buffer(), &pattern, sizeof(value_type), offset * sizeof(value_type), count * sizeof(value_type) )
```

<a id="sym-1627632"></a>

## boost::compute::detail::dispatch_fill_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/fill.hpp, строка 150 · function

```
future<void> boost::compute::detail::dispatch_fill_async(BufferIterator first,size_t count,const T & value,command_queue & queue,typename boost::enable_if<is_valid_fill_buffer_iterator<BufferIterator>>::type * =0)
```

AST · строки 150–176

```
158 Операция — typedef typename std::iterator_traits<BufferIterator>::value_type value_type;
161 Если (!queue.check_device_version(1, 2))
162   Возвращает fill_async_with_copy(first, count, value, queue)
165 Объявляет — value_type pattern = static_cast<value_type>(value);
166 Объявляет — size_t offset = static_cast<size_t>(first.get_index());
168 Объявляет — event event_ = queue.enqueue_fill_buffer(first.get_buffer(), &pattern, sizeof(value_type), offset * sizeof(value_type), count * sizeof(value_type));
175 Возвращает future<void>(event_)
```

<a id="sym-1627633"></a>

## boost::compute::detail::dispatch_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/fill.hpp, строка 181 · function

```
void boost::compute::detail::dispatch_fill(svm_ptr<T> first,size_t count,const T & value,command_queue & queue)
```

AST · строки 181–193

```
186 Если (count == 0)
187   Завершает вызов без значения
190 Вызывает queue.enqueue_svm_fill( first.get(), &value, sizeof(T), count * sizeof(T) )
```

<a id="sym-1627634"></a>

## boost::compute::detail::dispatch_fill_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/fill.hpp, строка 196 · function

```
future<void> boost::compute::detail::dispatch_fill_async(svm_ptr<T> first,size_t count,const T & value,command_queue & queue)
```

AST · строки 196–210

```
201 Если (count == 0)
202   Возвращает future<void>()
205 Объявляет — event event_ = queue.enqueue_svm_fill( first.get(), &value, sizeof(T), count * sizeof(T) );
209 Возвращает future<void>(event_)
```

<a id="sym-1627635"></a>

## boost::compute::detail::dispatch_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/fill.hpp, строка 216 · function

```
void boost::compute::detail::dispatch_fill(BufferIterator first,size_t count,const T & value,command_queue & queue,typename boost::disable_if<is_valid_fill_buffer_iterator<BufferIterator>>::type * =0)
```

Передаёт управление fill_with_copy с аргументами first, count, value, queue. Сам вызов записан как отдельная инструкция.

AST · строки 216–225

```
224 Вызывает fill_with_copy(first, count, value, queue)
```

<a id="sym-1627636"></a>

## boost::compute::detail::dispatch_fill_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/fill.hpp, строка 229 · function

```
future<void> boost::compute::detail::dispatch_fill_async(BufferIterator first,size_t count,const T & value,command_queue & queue,typename boost::disable_if<is_valid_fill_buffer_iterator<BufferIterator>>::type * =0)
```

Возвращает результат fill_async_with_copy с аргументами first, count, value, queue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–238

```
237 Возвращает fill_async_with_copy(first, count, value, queue)
```

<a id="sym-1627637"></a>

## boost::compute::detail::dispatch_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/fill.hpp, строка 241 · function

```
void boost::compute::detail::dispatch_fill(BufferIterator first,size_t count,const T & value,command_queue & queue)
```

Передаёт управление fill_with_copy с аргументами first, count, value, queue. Сам вызов записан как отдельная инструкция.

AST · строки 241–247

```
246 Вызывает fill_with_copy(first, count, value, queue)
```

<a id="sym-1627638"></a>

## boost::compute::detail::dispatch_fill_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/fill.hpp, строка 250 · function

```
future<void> boost::compute::detail::dispatch_fill_async(BufferIterator first,size_t count,const T & value,command_queue & queue)
```

Возвращает результат fill_async_with_copy с аргументами first, count, value, queue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–256

```
255 Возвращает fill_async_with_copy(first, count, value, queue)
```

<a id="sym-1627639"></a>

## boost::compute::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/fill.hpp, строка 281 · function

```
void boost::compute::fill(BufferIterator first,BufferIterator last,const T & value,command_queue & queue=system::default_queue ())
```

AST · строки 281–293

```
286 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<BufferIterator>::value)
287 Объявляет — size_t count = detail::iterator_range_size(first, last);
288 Если (count == 0)
289   Завершает вызов без значения
292 Вызывает detail::dispatch_fill(first, count, value, queue)
```

<a id="sym-1627640"></a>

## boost::compute::fill_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/fill.hpp, строка 296 · function

```
future<void> boost::compute::fill_async(BufferIterator first,BufferIterator last,const T & value,command_queue & queue=system::default_queue ())
```

AST · строки 296–308

```
301 Вызывает BOOST_STATIC_ASSERT(detail::is_buffer_iterator<BufferIterator>::value)
302 Объявляет — size_t count = detail::iterator_range_size(first, last);
303 Если (count == 0)
304   Возвращает future<void>()
307 Возвращает detail::dispatch_fill_async(first, count, value, queue)
```

<a id="sym-1627641"></a>

## boost::compute::fill_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/fill_n.hpp, строка 30 · function

```
void boost::compute::fill_n(BufferIterator first,Size count,const T & value,command_queue & queue=system::default_queue ())
```

AST · строки 30–37

```
35 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<BufferIterator>::value)
36 Вызывает ::boost::compute::fill(first, first + count, value, queue)
```

<a id="sym-1627642"></a>

## boost::compute::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/find.hpp, строка 31 · function

```
InputIterator boost::compute::find(InputIterator first,InputIterator last,const T & value,command_queue & queue=system::default_queue ())
```

AST · строки 31–58

```
36 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
37 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
39 Объявляет — using ::boost::compute::_1;
40 Объявляет — using ::boost::compute::lambda::all;
42 Если (vector_size<value_type>::value == 1)
43   Возвращает ::boost::compute::find_if( first, last, _1 == value, queue )
50 Иначе
51   Возвращает ::boost::compute::find_if( first, last, all(_1 == value), queue )
```

<a id="sym-1627643"></a>

## boost::compute::detail::find_end_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/find_end.hpp, строка 36 · function

```
InputIterator boost::compute::detail::find_end_helper(InputIterator first,InputIterator last,UnaryPredicate predicate,command_queue & queue)
```

AST · строки 36–79

```
41 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
42 Операция — typedef typename std::iterator_traits<InputIterator>::difference_type difference_type;
44 Объявляет — size_t count = detail::iterator_range_size(first, last);
45 Если (count == 0)
46   Возвращает last
49 Объявляет — const context &context = queue.get_context();
51 Объявляет — detail::meta_kernel k("find_end");
52 Объявляет — size_t index_arg = k.add_arg<int *>(memory_object::global_memory, "index");
53 Объявляет — atomic_max<int_> atomic_max_int;
55 Операция — k << k.decl<const int_>("i") << " = get_global_id(0);\n" << k.decl<const value_type>("value") << "=" << first[k.var<const int_>("i")] << ";\n" << "if(" << predicate(k.var<const value_type>("value")) << "){\n" << "    " << atomic_max_int(k.var<int_ *>("index"), k.var<int_>("i")) << ";\n" << "}\n"
62 Объявляет — kernel kernel = k.compile(context);
64 Объявляет — scalar<int_> index(context);
65 Вызывает kernel.set_arg(index_arg, index.get_buffer())
67 Вызывает index.write(static_cast<int_>(-1), queue)
69 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, count, 0)
71 Объявляет — int result = static_cast<int>(index.read(queue));
73 Если (result == -1)
74   Возвращает last
76 Иначе
77   Возвращает first + static_cast<difference_type>(result)
```

<a id="sym-1627644"></a>

## boost::compute::find_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/find_end.hpp, строка 99 · function

```
TextIterator boost::compute::find_end(TextIterator t_first,TextIterator t_last,PatternIterator p_first,PatternIterator p_last,command_queue & queue=system::default_queue ())
```

AST · строки 99–139

```
105 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<TextIterator>::value)
106 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<PatternIterator>::value)
108 Объявляет — const context &context = queue.get_context();
111 Объявляет — vector<uint_> matching_indices( detail::iterator_range_size(t_first, t_last) + 1 - detail::iterator_range_size(p_first, p_last), context );
117 Объявляет — detail::search_kernel<PatternIterator, TextIterator, vector<uint_>::iterator> kernel;
121 Вызывает kernel.set_range(p_first, p_last, t_first, t_last, matching_indices.begin())
122 Вызывает kernel.exec(queue)
124 Объявляет — using boost::compute::_1;
126 Объявляет — vector<uint_>::iterator index = detail::find_end_helper( matching_indices.begin(), matching_indices.end(), _1 == 1, queue );
135 Если (index == matching_indices.end())
136   Возвращает t_last
138 Возвращает t_first + detail::iterator_range_size(matching_indices.begin(), index)
```

<a id="sym-1627645"></a>

## boost::compute::find_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/find_if.hpp, строка 29 · function

```
InputIterator boost::compute::find_if(InputIterator first,InputIterator last,UnaryPredicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 29–36

```
34 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
35 Возвращает detail::find_if_with_atomics(first, last, predicate, queue)
```

<a id="sym-1627646"></a>

## boost::compute::find_if_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/find_if_not.hpp, строка 32 · function

```
InputIterator boost::compute::find_if_not(InputIterator first,InputIterator last,UnaryPredicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 32–44

```
37 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
38 Возвращает ::boost::compute::find_if( first, last, not1(predicate), queue )
```

<a id="sym-1627647"></a>

## boost::compute::detail::for_each_kernel::for_each_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/for_each.hpp, строка 29 · function

```
boost::compute::detail::for_each_kernel::for_each_kernel(InputIterator first,InputIterator last,Function function)
```

AST · строки 29–37

```
30 Инициализирует — : meta_kernel("for_each")
33 Записывает в m_count значение detail::iterator_range_size(first, last)
36 Операция — *this << function(first[get_global_id(0)]) << ";\n"
```

<a id="sym-1627648"></a>

## boost::compute::detail::for_each_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/for_each.hpp, строка 39 · function

```
void boost::compute::detail::for_each_kernel::exec(command_queue & queue)
```

Передаёт управление exec_1d с аргументами queue, 0, m_count. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает exec_1d(queue, 0, m_count)
```

<a id="sym-1627649"></a>

## boost::compute::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/for_each.hpp, строка 55 · function

```
UnaryFunction boost::compute::for_each(InputIterator first,InputIterator last,UnaryFunction function,command_queue & queue=system::default_queue ())
```

AST · строки 55–67

```
60 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
62 Объявляет — detail::for_each_kernel<InputIterator, UnaryFunction> kernel(first, last, function);
64 Вызывает kernel.exec(queue)
66 Возвращает function
```

<a id="sym-1627650"></a>

## boost::compute::for_each_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/for_each_n.hpp, строка 29 · function

```
UnaryFunction boost::compute::for_each_n(InputIterator first,Size count,UnaryFunction function,command_queue & queue=system::default_queue ())
```

AST · строки 29–36

```
34 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
35 Возвращает ::boost::compute::for_each(first, first + count, function, queue)
```

<a id="sym-1627651"></a>

## boost::compute::detail::gather_kernel::gather_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/gather.hpp, строка 33 · function

```
boost::compute::detail::gather_kernel::gather_kernel()
```

AST · строки 33–34

```
33 Инициализирует — : meta_kernel("gather")
34 Пустое тело функции.
```

<a id="sym-1627652"></a>

## boost::compute::detail::gather_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/gather.hpp, строка 36 · function

```
void boost::compute::detail::gather_kernel::set_range(MapIterator first,MapIterator last,InputIterator input,OutputIterator result)
```

AST · строки 36–47

```
41 Записывает в m_count значение iterator_range_size(first, last)
43 Операция — *this << "const uint i = get_global_id(0);\n" << result[expr<uint_>("i")] << "=" << input[first[expr<uint_>("i")]] << ";\n"
```

<a id="sym-1627653"></a>

## boost::compute::detail::gather_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/gather.hpp, строка 49 · function

```
event boost::compute::detail::gather_kernel::exec(command_queue & queue)
```

AST · строки 49–56

```
51 Если (m_count == 0)
52   Возвращает event()
55 Возвращает exec_1d(queue, 0, m_count)
```

<a id="sym-1627654"></a>

## boost::compute::gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/gather.hpp, строка 72 · function

```
void boost::compute::gather(MapIterator first,MapIterator last,InputIterator input,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 72–86

```
78 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
79 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<MapIterator>::value)
80 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
82 Объявляет — detail::gather_kernel<InputIterator, MapIterator, OutputIterator> kernel;
84 Вызывает kernel.set_range(first, last, input, result)
85 Вызывает kernel.exec(queue)
```

<a id="sym-1627655"></a>

## boost::compute::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/generate.hpp, строка 31 · function

```
void boost::compute::generate(OutputIterator first,OutputIterator last,Generator generator,command_queue & queue=system::default_queue ())
```

AST · строки 31–50

```
36 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
37 Объявляет — size_t count = detail::iterator_range_size(first, last);
38 Если (count == 0)
39   Завершает вызов без значения
42 Вызывает ::boost::compute::copy( ::boost::compute::make_function_input_iterator(generator, first.get_index()), ::boost::compute::make_function_input_iterator(generator, last.get_index()), first, queue )
```

<a id="sym-1627656"></a>

## boost::compute::generate_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/generate_n.hpp, строка 26 · function

```
void boost::compute::generate_n(OutputIterator first,Size count,Generator generator,command_queue & queue=system::default_queue ())
```

AST · строки 26–32

```
31 Вызывает ::boost::compute::generate(first, first + count, generator, queue)
```

<a id="sym-1627657"></a>

## boost::compute::detail::serial_includes_kernel::serial_includes_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/includes.hpp, строка 41 · function

```
boost::compute::detail::serial_includes_kernel::serial_includes_kernel()
```

AST · строки 41–44

```
41 Инициализирует — : meta_kernel("includes")
42 Пустое тело функции.
```

<a id="sym-1627658"></a>

## boost::compute::detail::serial_includes_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/includes.hpp, строка 49 · function

```
void boost::compute::detail::serial_includes_kernel::set_range(InputIterator1 first1,InputIterator2 first2,InputIterator3 tile_first1,InputIterator3 tile_last1,InputIterator4 tile_first2,OutputIterator result)
```

AST · строки 49–84

```
56 Записывает в m_count значение iterator_range_size(tile_first1, tile_last1) - 1
58 Операция — *this << "uint i = get_global_id(0);\n" << "uint start1 = " << tile_first1[expr<uint_>("i")] << ";\n" << "uint end1 = " << tile_first1[expr<uint_>("i+1")] << ";\n" << "uint start2 = " << tile_first2[expr<uint_>("i")] << ";\n" << "uint end2 = " << tile_first2[expr<uint_>("i+1")] << ";\n" << "uint includes = 1;\n" << "while(start1<end1 && start2<end2)\n" << "{\n" << "   if(" << first1[expr<uint_>("start1")] << " == " << first2[expr<uint_>("start2")] << ")\n" << "   {\n" << "       start1++; start2++;\n" << "   }\n" << "   else if(" << first1[expr<uint_>("start1")] << " < " << first2[expr<uint_>("start2")] << ")\n" << "       start1++;\n" << "   else\n" << "   {\n" << "       includes = 0;\n" << "       break;\n" << "   }\n" << "}\n" << "if(start2<end2)\n" << "   includes = 0;\n" << result[expr<uint_>("i")] << " = includes;\n"
```

<a id="sym-1627659"></a>

## boost::compute::detail::serial_includes_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/includes.hpp, строка 86 · function

```
event boost::compute::detail::serial_includes_kernel::exec(command_queue & queue)
```

AST · строки 86–93

```
88 Если (m_count == 0)
89   Возвращает event()
92 Возвращает exec_1d(queue, 0, m_count)
```

<a id="sym-1627660"></a>

## boost::compute::includes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/includes.hpp, строка 118 · function

```
bool boost::compute::includes(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,command_queue & queue=system::default_queue ())
```

AST · строки 118–157

```
124 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
125 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
127 Объявляет — size_t tile_size = 1024;
129 Объявляет — size_t count1 = detail::iterator_range_size(first1, last1);
130 Объявляет — size_t count2 = detail::iterator_range_size(first2, last2);
132 Объявляет — vector<uint_> tile_a((count1+count2+tile_size-1)/tile_size+1, queue.get_context());
133 Объявляет — vector<uint_> tile_b((count1+count2+tile_size-1)/tile_size+1, queue.get_context());
136 Объявляет — detail::balanced_path_kernel tiling_kernel;
137 Записывает в tiling_kernel.tile_size значение static_cast<unsigned int>(tile_size)
138 Вызывает tiling_kernel.set_range(first1, last1, first2, last2, tile_a.begin()+1, tile_b.begin()+1)
140 Вызывает fill_n(tile_a.begin(), 1, uint_(0), queue)
141 Вызывает fill_n(tile_b.begin(), 1, uint_(0), queue)
142 Вызывает tiling_kernel.exec(queue)
144 Вызывает fill_n(tile_a.end()-1, 1, static_cast<uint_>(count1), queue)
145 Вызывает fill_n(tile_b.end()-1, 1, static_cast<uint_>(count2), queue)
147 Объявляет — vector<uint_> result((count1+count2+tile_size-1)/tile_size, queue.get_context());
150 Объявляет — detail::serial_includes_kernel includes_kernel;
151 Вызывает includes_kernel.set_range(first1, first2, tile_a.begin(), tile_a.end(), tile_b.begin(), result.begin())
154 Вызывает includes_kernel.exec(queue)
156 Возвращает find(result.begin(), result.end(), 0, queue) == result.end()
```

<a id="sym-1627661"></a>

## boost::compute::inclusive_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/inclusive_scan.hpp, строка 55 · function

```
OutputIterator boost::compute::inclusive_scan(InputIterator first,InputIterator last,OutputIterator result,BinaryOperator binary_op,command_queue & queue=system::default_queue ())
```

AST · строки 55–69

```
61 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
62 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
63 Операция — typedef typename std::iterator_traits<OutputIterator>::value_type output_type;
66 Возвращает detail::scan(first, last, result, false, output_type(0), binary_op, queue)
```

<a id="sym-1627662"></a>

## boost::compute::inclusive_scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/inclusive_scan.hpp, строка 74 · function

```
OutputIterator boost::compute::inclusive_scan(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 74–87

```
79 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
80 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
81 Операция — typedef typename std::iterator_traits<OutputIterator>::value_type output_type;
84 Возвращает detail::scan(first, last, result, false, output_type(0), boost::compute::plus<output_type>(), queue)
```

<a id="sym-1627663"></a>

## boost::compute::inner_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/inner_product.hpp, строка 36 · function

```
T boost::compute::inner_product(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,T init,command_queue & queue=system::default_queue ())
```

AST · строки 36–64

```
42 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
43 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
44 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type input_type;
46 Объявляет — ptrdiff_t n = std::distance(first1, last1);
48 Возвращает ::boost::compute::accumulate( ::boost::compute::make_transform_iterator( ::boost::compute::make_zip_iterator( boost::make_tuple(first1, first2) ), detail::unpack(multiplies<input_type>()) ), ::boost::compute::make_transform_iterator( ::boost::compute::make_zip_iterator( boost::make_tuple(last1, first2 + n) ), detail::unpack(multiplies<input_type>()) ), init, queue )
```

<a id="sym-1627664"></a>

## boost::compute::inner_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/inner_product.hpp, строка 72 · function

```
T boost::compute::inner_product(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,T init,BinaryAccumulateFunction accumulate_function,BinaryTransformFunction transform_function,command_queue & queue=system::default_queue ())
```

AST · строки 72–98

```
80 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
81 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
82 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type;
84 Объявляет — size_t count = detail::iterator_range_size(first1, last1);
85 Объявляет — vector<value_type> result(count, queue.get_context());
86 Вызывает transform(first1, last1, first2, result.begin(), transform_function, queue)
93 Возвращает ::boost::compute::accumulate(result.begin(), result.end(), init, accumulate_function, queue)
```

<a id="sym-1627665"></a>

## boost::compute::inplace_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/inplace_merge.hpp, строка 32 · function

```
void boost::compute::inplace_merge(Iterator first,Iterator middle,Iterator last,command_queue & queue=system::default_queue ())
```

AST · строки 32–61

```
37 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator>::value)
38 Вызывает BOOST_ASSERT(first < middle && middle < last)
40 Операция — typedef typename std::iterator_traits<Iterator>::value_type T;
42 Объявляет — const context &context = queue.get_context();
44 Объявляет — ptrdiff_t left_size = std::distance(first, middle);
45 Объявляет — ptrdiff_t right_size = std::distance(middle, last);
47 Объявляет — vector<T> left(left_size, context);
48 Объявляет — vector<T> right(right_size, context);
50 Вызывает copy(first, middle, left.begin(), queue)
51 Вызывает copy(middle, last, right.begin(), queue)
53 Вызывает ::boost::compute::merge( left.begin(), left.end(), right.begin(), right.end(), first, queue )
```

<a id="sym-1627666"></a>

## boost::compute::iota

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/iota.hpp, строка 35 · function

```
void boost::compute::iota(BufferIterator first,BufferIterator last,const T & value,command_queue & queue=system::default_queue ())
```

AST · строки 35–49

```
40 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<BufferIterator>::value)
41 Объявляет — T count = static_cast<T>(detail::iterator_range_size(first, last));
43 Вызывает copy( ::boost::compute::make_counting_iterator(value), ::boost::compute::make_counting_iterator(value + count), first, queue )
```

<a id="sym-1627667"></a>

## boost::compute::is_partitioned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/is_partitioned.hpp, строка 30 · function

```
bool boost::compute::is_partitioned(InputIterator first,InputIterator last,UnaryPredicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 30–44

```
35 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
36 Возвращает ::boost::compute::find_if( ::boost::compute::find_if_not(first, last, predicate, queue), last, predicate, queue) == last
```

<a id="sym-1627668"></a>

## boost::compute::is_permutation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/is_permutation.hpp, строка 44 · function

```
bool boost::compute::is_permutation(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,command_queue & queue=system::default_queue ())
```

AST · строки 44–68

```
50 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
51 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
52 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type1;
53 Операция — typedef typename std::iterator_traits<InputIterator2>::value_type value_type2;
55 Объявляет — size_t count1 = detail::iterator_range_size(first1, last1);
56 Объявляет — size_t count2 = detail::iterator_range_size(first2, last2);
58 Если (count1 != count2)
58   Возвращает false
60 Объявляет — vector<value_type1> temp1(first1, last1, queue);
61 Объявляет — vector<value_type2> temp2(first2, last2, queue);
63 Вызывает sort(temp1.begin(), temp1.end(), queue)
64 Вызывает sort(temp2.begin(), temp2.end(), queue)
66 Возвращает equal(temp1.begin(), temp1.end(), temp2.begin(), queue)
```

<a id="sym-1627669"></a>

## boost::compute::is_sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/is_sorted.hpp, строка 40 · function

```
bool boost::compute::is_sorted(InputIterator first,InputIterator last,Compare compare,command_queue & queue=system::default_queue ())
```

AST · строки 40–52

```
45 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
46 Объявляет — using ::boost::compute::placeholders::_1;
47 Объявляет — using ::boost::compute::placeholders::_2;
49 Возвращает ::boost::compute::adjacent_find( first, last, ::boost::compute::bind(compare, _2, _1), queue ) == last
```

<a id="sym-1627670"></a>

## boost::compute::is_sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/is_sorted.hpp, строка 56 · function

```
bool boost::compute::is_sorted(InputIterator first,InputIterator last,command_queue & queue=system::default_queue ())
```

AST · строки 56–66

```
60 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
61 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
63 Возвращает ::boost::compute::is_sorted( first, last, ::boost::compute::less<value_type>(), queue )
```

<a id="sym-1627671"></a>

## boost::compute::detail::dispatch_lexicographical_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/lexicographical_compare.hpp, строка 47 · function

```
bool boost::compute::detail::dispatch_lexicographical_compare(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,command_queue & queue)
```

AST · строки 47–103

```
53 Объявляет — const boost::compute::context &context = queue.get_context();
55 Объявляет — boost::shared_ptr<program_cache> cache = program_cache::get_global_cache(context);
58 Объявляет — size_t iterator_size1 = iterator_range_size(first1, last1);
59 Объявляет — size_t iterator_size2 = iterator_range_size(first2, last2);
60 Объявляет — size_t max_size = (std::max)(iterator_size1, iterator_size2);
62 Если (max_size == 0)
63   Возвращает false
66 Объявляет — boost::compute::vector<bool> result_vector(max_size, context);
69 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type1;
70 Операция — typedef typename std::iterator_traits<InputIterator2>::value_type value_type2;
73 Объявляет — std::string cache_key = std::string("__boost_lexicographical_compare") + type_name<value_type1>() + type_name<value_type2>();
77 Объявляет — std::stringstream options;
78 Операция — options << " -DT1=" << type_name<value_type1>()
79 Операция — options << " -DT2=" << type_name<value_type2>()
81 Объявляет — program lexicographical_compare_program = cache->get_or_build( cache_key, options.str(), lexicographical_compare_source, context );
85 Объявляет — kernel lexicographical_compare_kernel(lexicographical_compare_program, "lexicographical_compare");
88 Вызывает lexicographical_compare_kernel.set_arg<uint_>(0, iterator_size1)
89 Вызывает lexicographical_compare_kernel.set_arg<uint_>(1, iterator_size2)
90 Вызывает lexicographical_compare_kernel.set_arg(2, first1.get_buffer())
91 Вызывает lexicographical_compare_kernel.set_arg(3, first2.get_buffer())
92 Вызывает lexicographical_compare_kernel.set_arg(4, result_vector.get_buffer())
94 Вызывает queue.enqueue_1d_range_kernel(lexicographical_compare_kernel, 0, max_size, 0)
99 Возвращает boost::compute::any_of(result_vector.begin(), result_vector.end(), _1 == 0, queue)
```

<a id="sym-1627672"></a>

## boost::compute::lexicographical_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/lexicographical_compare.hpp, строка 113 · function

```
bool boost::compute::lexicographical_compare(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,command_queue & queue=system::default_queue ())
```

AST · строки 113–123

```
119 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
120 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
122 Возвращает detail::dispatch_lexicographical_compare(first1, last1, first2, last2, queue)
```

<a id="sym-1627673"></a>

## boost::compute::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/lower_bound.hpp, строка 33 · function

```
InputIterator boost::compute::lower_bound(InputIterator first,InputIterator last,const T & value,command_queue & queue=system::default_queue ())
```

AST · строки 33–45

```
38 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
39 Объявляет — using ::boost::compute::_1;
41 Объявляет — InputIterator position = detail::binary_find(first, last, _1 >= value, queue);
44 Возвращает position
```

<a id="sym-1627674"></a>

## boost::compute::max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/max_element.hpp, строка 55 · function

```
InputIterator boost::compute::max_element(InputIterator first,InputIterator last,Compare compare,command_queue & queue=system::default_queue ())
```

AST · строки 55–62

```
60 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
61 Возвращает detail::find_extrema(first, last, compare, false, queue)
```

<a id="sym-1627675"></a>

## boost::compute::max_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/max_element.hpp, строка 67 · function

```
InputIterator boost::compute::max_element(InputIterator first,InputIterator last,command_queue & queue=system::default_queue ())
```

AST · строки 67–77

```
71 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
72 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
74 Возвращает ::boost::compute::max_element( first, last, ::boost::compute::less<value_type>(), queue )
```

<a id="sym-1627676"></a>

## boost::compute::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/merge.hpp, строка 50 · function

```
OutputIterator boost::compute::merge(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,Compare comp,command_queue & queue=system::default_queue ())
```

AST · строки 50–94

```
58 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
59 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
60 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
61 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type input1_type;
62 Операция — typedef typename std::iterator_traits<InputIterator2>::value_type input2_type;
63 Операция — typedef typename std::iterator_traits<OutputIterator>::value_type output_type;
65 Объявляет — const device &device = queue.get_device();
67 Объявляет — std::string cache_key = std::string("__boost_merge_") + type_name<input1_type>() + "_" + type_name<input2_type>() + "_" + type_name<output_type>();
70 Объявляет — boost::shared_ptr<detail::parameter_cache> parameters = detail::parameter_cache::get_global_cache(device);
74 Объявляет — size_t default_serial_merge_threshold = 32768;
75 Если (device.type() & device::gpu)
76   Записывает в default_serial_merge_threshold значение 2048
80 Объявляет — const size_t serial_merge_threshold = parameters->get(cache_key, "serial_merge_threshold", static_cast<uint_>(default_serial_merge_threshold));
85 Объявляет — const size_t total_count = detail::iterator_range_size(first1, last1) + detail::iterator_range_size(first2, last2);
90 Если (total_count <= serial_merge_threshold)
91   Возвращает detail::serial_merge(first1, last1, first2, last2, result, comp, queue)
93 Возвращает detail::merge_with_merge_path(first1, last1, first2, last2, result, comp, queue)
```

<a id="sym-1627677"></a>

## boost::compute::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/merge.hpp, строка 98 · function

```
OutputIterator boost::compute::merge(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 98–111

```
105 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
106 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
107 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
108 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type;
109 Объявляет — less<value_type> less_than;
110 Возвращает merge(first1, last1, first2, last2, result, less_than, queue)
```

<a id="sym-1627678"></a>

## boost::compute::min_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/min_element.hpp, строка 55 · function

```
InputIterator boost::compute::min_element(InputIterator first,InputIterator last,Compare compare,command_queue & queue=system::default_queue ())
```

AST · строки 55–62

```
60 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
61 Возвращает detail::find_extrema(first, last, compare, true, queue)
```

<a id="sym-1627679"></a>

## boost::compute::min_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/min_element.hpp, строка 67 · function

```
InputIterator boost::compute::min_element(InputIterator first,InputIterator last,command_queue & queue=system::default_queue ())
```

AST · строки 67–77

```
71 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
72 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
74 Возвращает ::boost::compute::min_element( first, last, ::boost::compute::less<value_type>(), queue )
```

<a id="sym-1627680"></a>

## boost::compute::minmax_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/minmax_element.hpp, строка 43 · function

```
std::pair<InputIterator,InputIterator> boost::compute::minmax_element(InputIterator first,InputIterator last,Compare compare,command_queue & queue=system::default_queue ())
```

AST · строки 43–56

```
48 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
49 Если (first == last)
51   Возвращает std::make_pair(first, first)
54 Возвращает std::make_pair(min_element(first, last, compare, queue), max_element(first, last, compare, queue))
```

<a id="sym-1627681"></a>

## boost::compute::minmax_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/minmax_element.hpp, строка 61 · function

```
std::pair<InputIterator,InputIterator> boost::compute::minmax_element(InputIterator first,InputIterator last,command_queue & queue=system::default_queue ())
```

AST · строки 61–73

```
65 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
66 Если (first == last)
68   Возвращает std::make_pair(first, first)
71 Возвращает std::make_pair(min_element(first, last, queue), max_element(first, last, queue))
```

<a id="sym-1627682"></a>

## boost::compute::mismatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/mismatch.hpp, строка 38 · function

```
std::pair<InputIterator1,InputIterator2> boost::compute::mismatch(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,command_queue & queue=system::default_queue ())
```

AST · строки 38–72

```
43 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
44 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
45 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type;
47 Объявляет — ::boost::compute::equal_to<value_type> op;
49 Объявляет — InputIterator2 last2 = first2 + std::distance(first1, last1);
51 Объявляет — InputIterator1 iter = boost::get<0>( ::boost::compute::find( ::boost::compute::make_transform_iterator( ::boost::compute::make_zip_iterator( boost::make_tuple(first1, first2) ), detail::unpack(op) ), ::boost::compute::make_transform_iterator( ::boost::compute::make_zip_iterator( boost::make_tuple(last1, last2) ), detail::unpack(op) ), false, queue ).base().get_iterator_tuple() );
71 Возвращает std::make_pair(iter, first2 + std::distance(first1, iter))
```

<a id="sym-1627683"></a>

## boost::compute::mismatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/mismatch.hpp, строка 77 · function

```
std::pair<InputIterator1,InputIterator2> boost::compute::mismatch(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,command_queue & queue=system::default_queue ())
```

AST · строки 77–93

```
83 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
84 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
85 Если (std::distance(first1, last1) < std::distance(first2, last2))
86   Возвращает ::boost::compute::mismatch(first1, last1, first2, queue)
88 Иначе
89   Возвращает ::boost::compute::mismatch( first1, first1 + std::distance(first2, last2), first2, queue )
```

<a id="sym-1627684"></a>

## boost::compute::detail::next_permutation_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/next_permutation.hpp, строка 35 · function

```
InputIterator boost::compute::detail::next_permutation_helper(InputIterator first,InputIterator last,command_queue & queue)
```

AST · строки 35–73

```
39 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
41 Объявляет — size_t count = detail::iterator_range_size(first, last);
42 Если (count == 0 || count == 1)
43   Возвращает last
45 Записывает в count значение count - 1
46 Объявляет — const context &context = queue.get_context();
48 Объявляет — detail::meta_kernel k("next_permutation");
49 Объявляет — size_t index_arg = k.add_arg<int *>(memory_object::global_memory, "index");
50 Объявляет — atomic_max<int_> atomic_max_int;
52 Операция — k << k.decl<const int_>("i") << " = get_global_id(0);\n" << k.decl<const value_type>("cur_value") << "=" << first[k.var<const int_>("i")] << ";\n" << k.decl<const value_type>("next_value") << "=" << first[k.expr<const int_>("i+1")] << ";\n" << "if(cur_value < next_value){\n" << "    " << atomic_max_int(k.var<int_ *>("index"), k.var<int_>("i")) << ";\n" << "}\n"
61 Объявляет — kernel kernel = k.compile(context);
63 Объявляет — scalar<int_> index(context);
64 Вызывает kernel.set_arg(index_arg, index.get_buffer())
66 Вызывает index.write(static_cast<int_>(-1), queue)
68 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, count, 0)
70 Объявляет — int result = static_cast<int>(index.read(queue));
71 Если (result == -1)
71   Возвращает last
72 Иначе
72   Возвращает first + result
```

<a id="sym-1627685"></a>

## boost::compute::detail::np_ceiling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/next_permutation.hpp, строка 82 · function

```
InputIterator boost::compute::detail::np_ceiling(InputIterator first,InputIterator last,ValueType value,command_queue & queue)
```

AST · строки 82–121

```
87 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
89 Объявляет — size_t count = detail::iterator_range_size(first, last);
90 Если (count == 0)
91   Возвращает last
93 Объявляет — const context &context = queue.get_context();
95 Объявляет — detail::meta_kernel k("np_ceiling");
96 Объявляет — size_t index_arg = k.add_arg<int *>(memory_object::global_memory, "index");
97 Объявляет — size_t value_arg = k.add_arg<value_type>(memory_object::private_memory, "value");
98 Объявляет — atomic_max<int_> atomic_max_int;
100 Операция — k << k.decl<const int_>("i") << " = get_global_id(0);\n" << k.decl<const value_type>("cur_value") << "=" << first[k.var<const int_>("i")] << ";\n" << "if(cur_value <= " << first[k.expr<int_>("*index")] << "      && cur_value > value){\n" << "    " << atomic_max_int(k.var<int_ *>("index"), k.var<int_>("i")) << ";\n" << "}\n"
108 Объявляет — kernel kernel = k.compile(context);
110 Объявляет — scalar<int_> index(context);
111 Вызывает kernel.set_arg(index_arg, index.get_buffer())
113 Вызывает index.write(static_cast<int_>(0), queue)
115 Вызывает kernel.set_arg(value_arg, value)
117 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, count, 0)
119 Объявляет — int result = static_cast<int>(index.read(queue));
120 Возвращает first + result
```

<a id="sym-1627686"></a>

## boost::compute::next_permutation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/next_permutation.hpp, строка 139 · function

```
bool boost::compute::next_permutation(InputIterator first,InputIterator last,command_queue & queue=system::default_queue ())
```

AST · строки 139–170

```
143 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
144 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
146 Если (first == last)
146   Возвращает false
148 Объявляет — InputIterator first_element = detail::next_permutation_helper(first, last, queue);
151 Если (first_element == last)
153   Вызывает reverse(first, last, queue)
154   Возвращает false
157 Объявляет — value_type first_value = first_element.read(queue);
159 Объявляет — InputIterator ceiling_element = detail::np_ceiling(first_element + 1, last, first_value, queue);
162 Объявляет — value_type ceiling_value = ceiling_element.read(queue);
164 Вызывает first_element.write(ceiling_value, queue)
165 Вызывает ceiling_element.write(first_value, queue)
167 Вызывает reverse(first_element + 1, last, queue)
169 Возвращает true
```

<a id="sym-1627687"></a>

## boost::compute::none_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/none_of.hpp, строка 30 · function

```
bool boost::compute::none_of(InputIterator first,InputIterator last,UnaryPredicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 30–37

```
35 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
36 Возвращает ::boost::compute::find_if(first, last, predicate, queue) == last
```

<a id="sym-1627688"></a>

## boost::compute::nth_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/nth_element.hpp, строка 32 · function

```
void boost::compute::nth_element(Iterator first,Iterator nth,Iterator last,Compare compare,command_queue & queue=system::default_queue ())
```

AST · строки 32–72

```
38 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator>::value)
39 Если (nth == last)
39   Завершает вызов без значения
41 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
43 Цикл с условием — while(1)
45   Объявляет — value_type value = nth.read(queue);
47   Объявляет — using boost::compute::placeholders::_1;
48   Объявляет — Iterator new_nth = partition( first, last, ::boost::compute::bind(compare, _1, value), queue );
52   Объявляет — Iterator old_nth = find(new_nth, last, value, queue);
54   Объявляет — value_type new_value = new_nth.read(queue);
56   Вызывает fill_n(new_nth, 1, value, queue)
57   Вызывает fill_n(old_nth, 1, new_value, queue)
59   Записывает в new_value значение nth.read(queue)
61   Если (value == new_value)
61     Выходит из ближайшего цикла или switch — break;
63   Если (std::distance(first, nth) < std::distance(first, new_nth))
65     Записывает в last значение new_nth
67   Иначе
69     Записывает в first значение new_nth
```

<a id="sym-1627689"></a>

## boost::compute::nth_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/nth_element.hpp, строка 76 · function

```
void boost::compute::nth_element(Iterator first,Iterator nth,Iterator last,command_queue & queue=system::default_queue ())
```

AST · строки 76–89

```
81 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator>::value)
82 Если (nth == last)
82   Завершает вызов без значения
84 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
86 Объявляет — less<value_type> less_than;
88 Возвращает nth_element(first, nth, last, less_than, queue)
```

<a id="sym-1627690"></a>

## boost::compute::partial_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/partial_sum.hpp, строка 33 · function

```
OutputIterator boost::compute::partial_sum(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 33–41

```
38 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
39 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
40 Возвращает ::boost::compute::inclusive_scan(first, last, result, queue)
```

<a id="sym-1627691"></a>

## boost::compute::partition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/partition.hpp, строка 33 · function

```
Iterator boost::compute::partition(Iterator first,Iterator last,UnaryPredicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 33–40

```
38 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator>::value)
39 Возвращает stable_partition(first, last, predicate, queue)
```

<a id="sym-1627692"></a>

## boost::compute::partition_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/partition_copy.hpp, строка 38 · function

```
std::pair<OutputIterator1,OutputIterator2> boost::compute::partition_copy(InputIterator first,InputIterator last,OutputIterator1 first_true,OutputIterator2 first_false,UnaryPredicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 38–67

```
45 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
46 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator1>::value)
47 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator2>::value)
50 Объявляет — OutputIterator1 last_true = ::boost::compute::copy_if(first, last, first_true, predicate, queue);
58 Объявляет — OutputIterator2 last_false = ::boost::compute::copy_if(first, last, first_false, not1(predicate), queue);
66 Возвращает std::make_pair(last_true, last_false)
```

<a id="sym-1627693"></a>

## boost::compute::partition_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/partition_point.hpp, строка 40 · function

```
InputIterator boost::compute::partition_point(InputIterator first,InputIterator last,UnaryPredicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 40–47

```
45 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
46 Возвращает detail::binary_find(first, last, not1(predicate), queue)
```

<a id="sym-1627694"></a>

## boost::compute::detail::prev_permutation_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/prev_permutation.hpp, строка 35 · function

```
InputIterator boost::compute::detail::prev_permutation_helper(InputIterator first,InputIterator last,command_queue & queue)
```

AST · строки 35–73

```
39 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
41 Объявляет — size_t count = detail::iterator_range_size(first, last);
42 Если (count == 0 || count == 1)
43   Возвращает last
45 Записывает в count значение count - 1
46 Объявляет — const context &context = queue.get_context();
48 Объявляет — detail::meta_kernel k("prev_permutation");
49 Объявляет — size_t index_arg = k.add_arg<int *>(memory_object::global_memory, "index");
50 Объявляет — atomic_max<int_> atomic_max_int;
52 Операция — k << k.decl<const int_>("i") << " = get_global_id(0);\n" << k.decl<const value_type>("cur_value") << "=" << first[k.var<const int_>("i")] << ";\n" << k.decl<const value_type>("next_value") << "=" << first[k.expr<const int_>("i+1")] << ";\n" << "if(cur_value > next_value){\n" << "    " << atomic_max_int(k.var<int_ *>("index"), k.var<int_>("i")) << ";\n" << "}\n"
61 Объявляет — kernel kernel = k.compile(context);
63 Объявляет — scalar<int_> index(context);
64 Вызывает kernel.set_arg(index_arg, index.get_buffer())
66 Вызывает index.write(static_cast<int_>(-1), queue)
68 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, count, 0)
70 Объявляет — int result = static_cast<int>(index.read(queue));
71 Если (result == -1)
71   Возвращает last
72 Иначе
72   Возвращает first + result
```

<a id="sym-1627695"></a>

## boost::compute::detail::pp_floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/prev_permutation.hpp, строка 82 · function

```
InputIterator boost::compute::detail::pp_floor(InputIterator first,InputIterator last,ValueType value,command_queue & queue)
```

AST · строки 82–121

```
87 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
89 Объявляет — size_t count = detail::iterator_range_size(first, last);
90 Если (count == 0)
91   Возвращает last
93 Объявляет — const context &context = queue.get_context();
95 Объявляет — detail::meta_kernel k("pp_floor");
96 Объявляет — size_t index_arg = k.add_arg<int *>(memory_object::global_memory, "index");
97 Объявляет — size_t value_arg = k.add_arg<value_type>(memory_object::private_memory, "value");
98 Объявляет — atomic_max<int_> atomic_max_int;
100 Операция — k << k.decl<const int_>("i") << " = get_global_id(0);\n" << k.decl<const value_type>("cur_value") << "=" << first[k.var<const int_>("i")] << ";\n" << "if(cur_value >= " << first[k.expr<int_>("*index")] << "      && cur_value < value){\n" << "    " << atomic_max_int(k.var<int_ *>("index"), k.var<int_>("i")) << ";\n" << "}\n"
108 Объявляет — kernel kernel = k.compile(context);
110 Объявляет — scalar<int_> index(context);
111 Вызывает kernel.set_arg(index_arg, index.get_buffer())
113 Вызывает index.write(static_cast<int_>(0), queue)
115 Вызывает kernel.set_arg(value_arg, value)
117 Вызывает queue.enqueue_1d_range_kernel(kernel, 0, count, 0)
119 Объявляет — int result = static_cast<int>(index.read(queue));
120 Возвращает first + result
```

<a id="sym-1627696"></a>

## boost::compute::prev_permutation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/prev_permutation.hpp, строка 139 · function

```
bool boost::compute::prev_permutation(InputIterator first,InputIterator last,command_queue & queue=system::default_queue ())
```

AST · строки 139–170

```
143 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
144 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
146 Если (first == last)
146   Возвращает false
148 Объявляет — InputIterator first_element = detail::prev_permutation_helper(first, last, queue);
151 Если (first_element == last)
153   Вызывает reverse(first, last, queue)
154   Возвращает false
157 Объявляет — value_type first_value = first_element.read(queue);
159 Объявляет — InputIterator ceiling_element = detail::pp_floor(first_element + 1, last, first_value, queue);
162 Объявляет — value_type ceiling_value = ceiling_element.read(queue);
164 Вызывает first_element.write(ceiling_value, queue)
165 Вызывает ceiling_element.write(first_value, queue)
167 Вызывает reverse(first_element + 1, last, queue)
169 Возвращает true
```

<a id="sym-1627697"></a>

## boost::compute::random_shuffle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/random_shuffle.hpp, строка 41 · function

```
void boost::compute::random_shuffle(Iterator first,Iterator last,command_queue & queue=system::default_queue ())
```

AST · строки 41–85

```
45 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator>::value)
46 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
48 Объявляет — size_t count = detail::iterator_range_size(first, last);
49 Если (count == 0)
50   Завершает вызов без значения
54 Объявляет — std::vector<cl_uint> random_indices(count);
55 Вызывает boost::iota(random_indices, 0)
56 Ветка препроцессора — #ifdef BOOST_COMPUTE_USE_CPP11
57   Объявляет — std::random_device nondeterministic_randomness;
58   Объявляет — std::default_random_engine random_engine(nondeterministic_randomness());
59   Вызывает std::shuffle(random_indices.begin(), random_indices.end(), random_engine)
60   Ветка препроцессора — #else
61     Вызывает std::random_shuffle(random_indices.begin(), random_indices.end())
65 Объявляет — const context &context = queue.get_context();
66 Объявляет — vector<cl_uint> indices(count, context);
67 Вызывает ::boost::compute::copy(random_indices.begin(), random_indices.end(), indices.begin(), queue)
73 Объявляет — vector<value_type> tmp(count, context);
74 Вызывает ::boost::compute::copy(first, last, tmp.begin(), queue)
80 Вызывает ::boost::compute::scatter(tmp.begin(), tmp.end(), indices.begin(), first, queue)
```

<a id="sym-1627698"></a>

## boost::compute::detail::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reduce.hpp, строка 38 · function

```
size_t boost::compute::detail::reduce(InputIterator first,size_t count,OutputIterator result,size_t block_size,BinaryFunction function,command_queue & queue)
```

AST · строки 38–125

```
45 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
48 Операция — typedef typename boost::compute::result_of<BinaryFunction(input_type, input_type)>::type result_type;
52 Объявляет — const context &context = queue.get_context();
53 Объявляет — size_t block_count = count / 2 / block_size;
54 Объявляет — size_t total_block_count = static_cast<size_t>(std::ceil(float(count) / 2.f / float(block_size)));
57 Если (block_count != 0)
58   Объявляет — meta_kernel k("block_reduce");
59   Объявляет — size_t output_arg = k.add_arg<result_type *>(memory_object::global_memory, "output");
60   Объявляет — size_t block_arg = k.add_arg<input_type *>(memory_object::local_memory, "block");
62   Операция — k << "const uint gid = get_global_id(0);\n" << "const uint lid = get_local_id(0);\n" << // copy values to local memory "block[lid] = " << function(first[k.make_var<uint_>("gid*2+0")], first[k.make_var<uint_>("gid*2+1")]) << ";\n" << // perform reduction "for(uint i = 1; i < " << uint_(block_size) << "; i <<= 1){\n" << "    barrier(CLK_LOCAL_MEM_FENCE);\n" << "    uint mask = (i << 1) - 1;\n" << "    if((lid & mask) == 0){\n" << "        block[lid] = " << function(k.expr<input_type>("block[lid]"), k.expr<input_type>("block[lid+i]")) << ";\n" << "    }\n" << "}\n" << // write block result to global output "if(lid == 0)\n" << "    output[get_group_id(0)] = block[0];\n"
86   Объявляет — kernel kernel = k.compile(context);
87   Вызывает kernel.set_arg(output_arg, result.get_buffer())
88   Вызывает kernel.set_arg(block_arg, local_buffer<input_type>(block_size))
90   Вызывает queue.enqueue_1d_range_kernel(kernel, 0, block_count * block_size, block_size)
97 Если (block_count * block_size * 2 < count)
98   Объявляет — size_t last_block_start = block_count * block_size * 2;
100   Объявляет — meta_kernel k("extra_serial_reduce");
101   Объявляет — size_t count_arg = k.add_arg<uint_>("count");
102   Объявляет — size_t offset_arg = k.add_arg<uint_>("offset");
103   Объявляет — size_t output_arg = k.add_arg<result_type *>(memory_object::global_memory, "output");
104   Объявляет — size_t output_offset_arg = k.add_arg<uint_>("output_offset");
106   Операция — k << k.decl<result_type>("result") << " = \n" << first[k.expr<uint_>("offset")] << ";\n" << "for(uint i = offset + 1; i < count; i++)\n" << "    result = " << function(k.var<result_type>("result"), first[k.var<uint_>("i")]) << ";\n" << "output[output_offset] = result;\n"
115   Объявляет — kernel kernel = k.compile(context);
116   Вызывает kernel.set_arg(count_arg, static_cast<uint_>(count))
117   Вызывает kernel.set_arg(offset_arg, static_cast<uint_>(last_block_start))
118   Вызывает kernel.set_arg(output_arg, result.get_buffer())
119   Вызывает kernel.set_arg(output_offset_arg, static_cast<uint_>(block_count))
121   Вызывает queue.enqueue_task(kernel)
124 Возвращает total_block_count
```

<a id="sym-1627699"></a>

## boost::compute::detail::block_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reduce.hpp, строка 136 · function

```
vector<typename boost::compute::result_of<BinaryFunction (typename std::iterator_traits<InputIterator>::value_type,typename std::iterator_traits<InputIterator>::value_type)>::type> boost::compute::detail::block_reduce(InputIterator first,size_t count,size_t block_size,BinaryFunction function,command_queue & queue)
```

AST · строки 136–157

```
142 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
145 Операция — typedef typename boost::compute::result_of<BinaryFunction(input_type, input_type)>::type result_type;
149 Объявляет — const context &context = queue.get_context();
150 Объявляет — size_t total_block_count = static_cast<size_t>(std::ceil(float(count) / 2.f / float(block_size)));
152 Объявляет — vector<result_type> result_vector(total_block_count, context);
154 Вызывает reduce(first, count, result_vector.begin(), block_size, function, queue)
156 Возвращает result_vector
```

<a id="sym-1627700"></a>

## boost::compute::detail::generic_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reduce.hpp, строка 161 · function

```
void boost::compute::detail::generic_reduce(InputIterator first,InputIterator last,OutputIterator result,BinaryFunction function,command_queue & queue)
```

AST · строки 161–203

```
167 Операция — typedef typename std::iterator_traits<InputIterator>::value_type input_type;
170 Операция — typedef typename boost::compute::result_of<BinaryFunction(input_type, input_type)>::type result_type;
174 Объявляет — const device &device = queue.get_device();
175 Объявляет — const context &context = queue.get_context();
177 Объявляет — size_t count = detail::iterator_range_size(first, last);
179 Если (device.type() & device::cpu)
180   Объявляет — array<result_type, 1> value(context);
181   Вызывает detail::reduce_on_cpu(first, last, value.begin(), function, queue)
182   Вызывает boost::compute::copy_n(value.begin(), 1, result, queue)
184 Иначе
185   Объявляет — size_t block_size = 256;
188   Объявляет — vector<result_type> results = detail::block_reduce(first, count, block_size, function, queue);
194   Если (results.size() > 1)
195     Вызывает detail::inplace_reduce(results.begin(), results.end(), function, queue)
201   Вызывает boost::compute::copy_n(results.begin(), 1, result, queue)
```

<a id="sym-1627701"></a>

## boost::compute::detail::dispatch_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reduce.hpp, строка 206 · function

```
void boost::compute::detail::dispatch_reduce(InputIterator first,InputIterator last,OutputIterator result,const plus<T> & function,command_queue & queue)
```

AST · строки 206–226

```
212 Объявляет — const context &context = queue.get_context();
213 Объявляет — const device &device = queue.get_device();
216 Объявляет — array<T, 1> value(context);
217 Если (device.type() & device::cpu)
218   Вызывает detail::reduce_on_cpu(first, last, value.begin(), function, queue)
220 Иначе
221   Вызывает reduce_on_gpu(first, last, value.begin(), function, queue)
225 Вызывает copy_n(value.begin(), 1, result, queue)
```

<a id="sym-1627702"></a>

## boost::compute::detail::dispatch_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reduce.hpp, строка 229 · function

```
void boost::compute::detail::dispatch_reduce(InputIterator first,InputIterator last,OutputIterator result,BinaryFunction function,command_queue & queue)
```

Передаёт управление generic_reduce с аргументами first, last, result, function, queue. Сам вызов записан как отдельная инструкция.

AST · строки 229–236

```
235 Вызывает generic_reduce(first, last, result, function, queue)
```

<a id="sym-1627703"></a>

## boost::compute::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reduce.hpp, строка 276 · function

```
void boost::compute::reduce(InputIterator first,InputIterator last,OutputIterator result,BinaryFunction function,command_queue & queue=system::default_queue ())
```

AST · строки 276–288

```
282 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
283 Если (first == last)
284   Завершает вызов без значения
287 Вызывает detail::dispatch_reduce(first, last, result, function, queue)
```

<a id="sym-1627704"></a>

## boost::compute::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reduce.hpp, строка 292 · function

```
void boost::compute::reduce(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 292–305

```
297 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
298 Операция — typedef typename std::iterator_traits<InputIterator>::value_type T;
300 Если (first == last)
301   Завершает вызов без значения
304 Вызывает detail::dispatch_reduce(first, last, result, plus<T>(), queue)
```

<a id="sym-1627705"></a>

## boost::compute::reduce_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reduce_by_key.hpp, строка 65 · function

```
std::pair<OutputKeyIterator,OutputValueIterator> boost::compute::reduce_by_key(InputKeyIterator keys_first,InputKeyIterator keys_last,InputValueIterator values_first,OutputKeyIterator keys_result,OutputValueIterator values_result,BinaryFunction function,BinaryPredicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 65–83

```
74 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputKeyIterator>::value)
75 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputValueIterator>::value)
76 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputKeyIterator>::value)
77 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputValueIterator>::value)
79 Возвращает detail::dispatch_reduce_by_key(keys_first, keys_last, values_first, keys_result, values_result, function, predicate, queue)
```

<a id="sym-1627706"></a>

## boost::compute::reduce_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reduce_by_key.hpp, строка 90 · function

```
std::pair<OutputKeyIterator,OutputValueIterator> boost::compute::reduce_by_key(InputKeyIterator keys_first,InputKeyIterator keys_last,InputValueIterator values_first,OutputKeyIterator keys_result,OutputValueIterator values_result,BinaryFunction function,command_queue & queue=system::default_queue ())
```

AST · строки 90–108

```
98 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputKeyIterator>::value)
99 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputValueIterator>::value)
100 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputKeyIterator>::value)
101 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputValueIterator>::value)
102 Операция — typedef typename std::iterator_traits<InputKeyIterator>::value_type key_type;
104 Возвращает reduce_by_key(keys_first, keys_last, values_first, keys_result, values_result, function, equal_to<key_type>(), queue)
```

<a id="sym-1627707"></a>

## boost::compute::reduce_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reduce_by_key.hpp, строка 114 · function

```
std::pair<OutputKeyIterator,OutputValueIterator> boost::compute::reduce_by_key(InputKeyIterator keys_first,InputKeyIterator keys_last,InputValueIterator values_first,OutputKeyIterator keys_result,OutputValueIterator values_result,command_queue & queue=system::default_queue ())
```

AST · строки 114–132

```
121 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputKeyIterator>::value)
122 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputValueIterator>::value)
123 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputKeyIterator>::value)
124 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputValueIterator>::value)
125 Операция — typedef typename std::iterator_traits<InputKeyIterator>::value_type key_type;
126 Операция — typedef typename std::iterator_traits<InputValueIterator>::value_type value_type;
128 Возвращает reduce_by_key(keys_first, keys_last, values_first, keys_result, values_result, plus<value_type>(), equal_to<key_type>(), queue)
```

<a id="sym-1627708"></a>

## boost::compute::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/remove.hpp, строка 32 · function

```
Iterator boost::compute::remove(Iterator first,Iterator last,const T & value,command_queue & queue=system::default_queue ())
```

AST · строки 32–55

```
37 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator>::value)
38 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
40 Объявляет — using ::boost::compute::_1;
41 Объявляет — using ::boost::compute::lambda::all;
43 Если (vector_size<value_type>::value == 1)
44   Возвращает ::boost::compute::remove_if(first, last, _1 == value, queue)
49 Иначе
50   Возвращает ::boost::compute::remove_if(first, last, all(_1 == value), queue)
```

<a id="sym-1627709"></a>

## boost::compute::remove_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/remove_if.hpp, строка 32 · function

```
Iterator boost::compute::remove_if(Iterator first,Iterator last,Predicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 32–48

```
37 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator>::value)
38 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
41 Объявляет — ::boost::compute::vector<value_type> tmp(first, last, queue);
43 Возвращает ::boost::compute::copy_if(tmp.begin(), tmp.end(), first, not1(predicate), queue)
```

<a id="sym-1627710"></a>

## boost::compute::detail::replace_kernel::replace_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/replace.hpp, строка 30 · function

```
boost::compute::detail::replace_kernel::replace_kernel()
```

AST · строки 30–34

```
31 Инициализирует — : meta_kernel("replace")
33 Записывает в m_count значение 0
```

<a id="sym-1627711"></a>

## boost::compute::detail::replace_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/replace.hpp, строка 36 · function

```
void boost::compute::detail::replace_kernel::set_range(Iterator first,Iterator last)
```

AST · строки 36–44

```
38 Записывает в m_count значение detail::iterator_range_size(first, last)
40 Операция — *this << "const uint i = get_global_id(0);\n" << "if(" << first[var<cl_uint>("i")] << " == " << var<T>("old_value") << ")\n" << "    " << first[var<cl_uint>("i")] << '=' << var<T>("new_value") << ";\n"
```

<a id="sym-1627712"></a>

## boost::compute::detail::replace_kernel::set_old_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/replace.hpp, строка 46 · function

```
void boost::compute::detail::replace_kernel::set_old_value(const T & old_value)
```

AST · строки 46–49

```
48 Вызывает add_set_arg<T>("old_value", old_value)
```

<a id="sym-1627713"></a>

## boost::compute::detail::replace_kernel::set_new_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/replace.hpp, строка 51 · function

```
void boost::compute::detail::replace_kernel::set_new_value(const T & new_value)
```

AST · строки 51–54

```
53 Вызывает add_set_arg<T>("new_value", new_value)
```

<a id="sym-1627714"></a>

## boost::compute::detail::replace_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/replace.hpp, строка 56 · function

```
void boost::compute::detail::replace_kernel::exec(command_queue & queue)
```

AST · строки 56–64

```
58 Если (m_count == 0)
60   Завершает вызов без значения
63 Вызывает exec_1d(queue, 0, m_count)
```

<a id="sym-1627715"></a>

## boost::compute::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/replace.hpp, строка 77 · function

```
void boost::compute::replace(Iterator first,Iterator last,const T & old_value,const T & new_value,command_queue & queue=system::default_queue ())
```

AST · строки 77–91

```
83 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator>::value)
84 Объявляет — detail::replace_kernel<Iterator, T> kernel;
86 Вызывает kernel.set_range(first, last)
87 Вызывает kernel.set_old_value(old_value)
88 Вызывает kernel.set_new_value(new_value)
90 Вызывает kernel.exec(queue)
```

<a id="sym-1627716"></a>

## boost::compute::replace_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/replace_copy.hpp, строка 36 · function

```
OutputIterator boost::compute::replace_copy(InputIterator first,InputIterator last,OutputIterator result,const T & old_value,const T & new_value,command_queue & queue=system::default_queue ())
```

AST · строки 36–65

```
43 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
44 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
46 Операция — typedef typename std::iterator_traits<OutputIterator>::difference_type difference_type;
48 Объявляет — difference_type count = std::distance(first, last);
49 Если (count == 0)
50   Возвращает result
54 Вызывает ::boost::compute::copy(first, last, result, queue)
57 Вызывает ::boost::compute::replace(result, result + count, old_value, new_value, queue)
64 Возвращает result + count
```

<a id="sym-1627717"></a>

## boost::compute::detail::reverse_kernel::reverse_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reverse.hpp, строка 29 · function

```
boost::compute::detail::reverse_kernel::reverse_kernel(Iterator first,Iterator last)
```

AST · строки 29–44

```
30 Инициализирует — : meta_kernel("reverse")
32 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
35 Записывает в m_size значение detail::iterator_range_size(first, last)
36 Вызывает add_set_arg<const cl_uint>("size", static_cast<const cl_uint>(m_size))
38 Операция — *this << decl<cl_uint>("i") << " = get_global_id(0);\n" << decl<cl_uint>("j") << " = size - get_global_id(0) - 1;\n" << decl<value_type>("tmp") << "=" << first[var<cl_uint>("i")] << ";\n" << first[var<cl_uint>("i")] << "=" << first[var<cl_uint>("j")] << ";\n" << first[var<cl_uint>("j")] << "= tmp;\n"
```

<a id="sym-1627718"></a>

## boost::compute::detail::reverse_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reverse.hpp, строка 46 · function

```
void boost::compute::detail::reverse_kernel::exec(command_queue & queue)
```

Передаёт управление exec_1d с аргументами queue, 0, m_size / 2. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает exec_1d(queue, 0, m_size / 2)
```

<a id="sym-1627719"></a>

## boost::compute::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reverse.hpp, строка 62 · function

```
void boost::compute::reverse(Iterator first,Iterator last,command_queue & queue=system::default_queue ())
```

AST · строки 62–75

```
66 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator>::value)
67 Объявляет — size_t count = detail::iterator_range_size(first, last);
68 Если (count < 2)
69   Завершает вызов без значения
72 Объявляет — detail::reverse_kernel<Iterator> kernel(first, last);
74 Вызывает kernel.exec(queue)
```

<a id="sym-1627720"></a>

## boost::compute::detail::reverse_copy_kernel::reverse_copy_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reverse_copy.hpp, строка 31 · function

```
boost::compute::detail::reverse_copy_kernel::reverse_copy_kernel(Iterator first,Iterator last,OutputIterator result)
```

AST · строки 31–42

```
32 Инициализирует — : meta_kernel("reverse_copy")
35 Записывает в m_size значение detail::iterator_range_size(first, last)
36 Вызывает add_set_arg<const cl_uint>("size", static_cast<const cl_uint>(m_size))
38 Операция — *this << decl<cl_uint>("i") << " = get_global_id(0);\n" << decl<cl_uint>("j") << " = size - get_global_id(0) - 1;\n" << result[var<cl_uint>("j")] << "=" << first[var<cl_uint>("i")] << ";\n"
```

<a id="sym-1627721"></a>

## boost::compute::detail::reverse_copy_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reverse_copy.hpp, строка 44 · function

```
void boost::compute::detail::reverse_copy_kernel::exec(command_queue & queue)
```

Передаёт управление exec_1d с аргументами queue, 0, m_size. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает exec_1d(queue, 0, m_size)
```

<a id="sym-1627722"></a>

## boost::compute::reverse_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/reverse_copy.hpp, строка 62 · function

```
OutputIterator boost::compute::reverse_copy(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 62–82

```
67 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
68 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
70 Операция — typedef typename std::iterator_traits<OutputIterator>::difference_type difference_type;
72 Объявляет — difference_type count = std::distance(first, last);
74 Объявляет — detail::reverse_copy_kernel<InputIterator, OutputIterator> kernel(first, last, result);
78 Вызывает kernel.exec(queue)
81 Возвращает result + count
```

<a id="sym-1627723"></a>

## boost::compute::rotate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/rotate.hpp, строка 28 · function

```
void boost::compute::rotate(InputIterator first,InputIterator n_first,InputIterator last,command_queue & queue=system::default_queue ())
```

AST · строки 28–51

```
34 Если (n_first==first || n_first==last)
36   Завершает вызов без значения
40 Операция — typedef typename std::iterator_traits<InputIterator>::value_type T;
42 Объявляет — size_t count = detail::iterator_range_size(first, n_first);
43 Объявляет — size_t count2 = detail::iterator_range_size(first, last);
45 Объявляет — const context &context = queue.get_context();
46 Объявляет — vector<T> temp(count2, context);
47 Вызывает ::boost::compute::copy(first, last, temp.begin(), queue)
49 Вызывает ::boost::compute::copy(temp.begin()+count, temp.end(), first, queue)
50 Вызывает ::boost::compute::copy(temp.begin(), temp.begin()+count, last-count, queue)
```

<a id="sym-1627724"></a>

## boost::compute::rotate_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/rotate_copy.hpp, строка 27 · function

```
void boost::compute::rotate_copy(InputIterator first,InputIterator n_first,InputIterator last,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 27–38

```
33 Объявляет — size_t count = detail::iterator_range_size(first, n_first);
34 Объявляет — size_t count2 = detail::iterator_range_size(n_first, last);
36 Вызывает ::boost::compute::copy(first+count, last, result, queue)
37 Вызывает ::boost::compute::copy(first, first+count, result+count2, queue)
```

<a id="sym-1627725"></a>

## boost::compute::detail::scatter_kernel::scatter_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/scatter.hpp, строка 34 · function

```
boost::compute::detail::scatter_kernel::scatter_kernel()
```

AST · строки 34–35

```
34 Инициализирует — : meta_kernel("scatter")
35 Пустое тело функции.
```

<a id="sym-1627726"></a>

## boost::compute::detail::scatter_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/scatter.hpp, строка 37 · function

```
void boost::compute::detail::scatter_kernel::set_range(InputIterator first,InputIterator last,MapIterator map,OutputIterator result)
```

AST · строки 37–56

```
42 Записывает в m_count значение iterator_range_size(first, last)
43 Записывает в m_input_offset значение first.get_index()
44 Записывает в m_output_offset значение result.get_index()
46 Записывает в m_input_offset_arg значение add_arg<uint_>("input_offset")
47 Записывает в m_output_offset_arg значение add_arg<uint_>("output_offset")
49 Операция — *this << "const uint i = get_global_id(0);\n" << "uint i1 = " << map[expr<uint_>("i")] << " + output_offset;\n" << "uint i2 = i + input_offset;\n" << result[expr<uint_>("i1")] << "=" << first[expr<uint_>("i2")] << ";\n"
```

<a id="sym-1627727"></a>

## boost::compute::detail::scatter_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/scatter.hpp, строка 58 · function

```
event boost::compute::detail::scatter_kernel::exec(command_queue & queue)
```

AST · строки 58–68

```
60 Если (m_count == 0)
61   Возвращает event()
64 Вызывает set_arg(m_input_offset_arg, uint_(m_input_offset))
65 Вызывает set_arg(m_output_offset_arg, uint_(m_output_offset))
67 Возвращает exec_1d(queue, 0, m_count)
```

<a id="sym-1627728"></a>

## boost::compute::scatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/scatter.hpp, строка 88 · function

```
void boost::compute::scatter(InputIterator first,InputIterator last,MapIterator map,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 88–102

```
94 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
95 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<MapIterator>::value)
96 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
98 Объявляет — detail::scatter_kernel<InputIterator, MapIterator, OutputIterator> kernel;
100 Вызывает kernel.set_range(first, last, map, result)
101 Вызывает kernel.exec(queue)
```

<a id="sym-1627729"></a>

## boost::compute::detail::scatter_if_kernel::scatter_if_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/scatter_if.hpp, строка 34 · function

```
boost::compute::detail::scatter_if_kernel::scatter_if_kernel()
```

AST · строки 34–35

```
34 Инициализирует — : meta_kernel("scatter_if")
35 Пустое тело функции.
```

<a id="sym-1627730"></a>

## boost::compute::detail::scatter_if_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/scatter_if.hpp, строка 37 · function

```
void boost::compute::detail::scatter_if_kernel::set_range(InputIterator first,InputIterator last,MapIterator map,StencilIterator stencil,OutputIterator result,Predicate predicate)
```

AST · строки 37–59

```
44 Записывает в m_count значение iterator_range_size(first, last)
45 Записывает в m_input_offset значение first.get_index()
46 Записывает в m_output_offset значение result.get_index()
48 Записывает в m_input_offset_arg значение add_arg<uint_>("input_offset")
49 Записывает в m_output_offset_arg значение add_arg<uint_>("output_offset")
51 Операция — *this << "const uint i = get_global_id(0);\n" << "uint i1 = " << map[expr<uint_>("i")] << " + output_offset;\n" << "uint i2 = i + input_offset;\n" << if_(predicate(stencil[expr<uint_>("i")])) << "\n" << result[expr<uint_>("i1")] << "=" << first[expr<uint_>("i2")] << ";\n"
```

<a id="sym-1627731"></a>

## boost::compute::detail::scatter_if_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/scatter_if.hpp, строка 61 · function

```
event boost::compute::detail::scatter_if_kernel::exec(command_queue & queue)
```

AST · строки 61–71

```
63 Если (m_count == 0)
64   Возвращает event()
67 Вызывает set_arg(m_input_offset_arg, uint_(m_input_offset))
68 Вызывает set_arg(m_output_offset_arg, uint_(m_output_offset))
70 Возвращает exec_1d(queue, 0, m_count)
```

<a id="sym-1627732"></a>

## boost::compute::scatter_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/scatter_if.hpp, строка 91 · function

```
void boost::compute::scatter_if(InputIterator first,InputIterator last,MapIterator map,StencilIterator stencil,OutputIterator result,Predicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 91–108

```
99 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
100 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<MapIterator>::value)
101 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<StencilIterator>::value)
102 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
104 Объявляет — detail::scatter_if_kernel<InputIterator, MapIterator, StencilIterator, OutputIterator, Predicate> kernel;
106 Вызывает kernel.set_range(first, last, map, stencil, result, predicate)
107 Вызывает kernel.exec(queue)
```

<a id="sym-1627733"></a>

## boost::compute::scatter_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/scatter_if.hpp, строка 111 · function

```
void boost::compute::scatter_if(InputIterator first,InputIterator last,MapIterator map,StencilIterator stencil,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 111–126

```
118 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
119 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<MapIterator>::value)
120 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<StencilIterator>::value)
121 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
123 Операция — typedef typename std::iterator_traits<StencilIterator>::value_type T;
125 Вызывает scatter_if(first, last, map, stencil, result, identity<T>(), queue)
```

<a id="sym-1627734"></a>

## boost::compute::search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/search.hpp, строка 42 · function

```
TextIterator boost::compute::search(TextIterator t_first,TextIterator t_last,PatternIterator p_first,PatternIterator p_last,command_queue & queue=system::default_queue ())
```

AST · строки 42–75

```
48 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<TextIterator>::value)
49 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<PatternIterator>::value)
52 Объявляет — vector<uint_> matching_indices( detail::iterator_range_size(t_first, t_last) - detail::iterator_range_size(p_first, p_last) + 1, queue.get_context() );
59 Объявляет — detail::search_kernel<PatternIterator, TextIterator, vector<uint_>::iterator> kernel;
63 Вызывает kernel.set_range(p_first, p_last, t_first, t_last, matching_indices.begin())
64 Вызывает kernel.exec(queue)
66 Объявляет — vector<uint_>::iterator index = ::boost::compute::find( matching_indices.begin(), matching_indices.end(), uint_(1), queue );
71 Если (index == matching_indices.end())
72   Возвращает t_last
74 Возвращает t_first + detail::iterator_range_size(matching_indices.begin(), index)
```

<a id="sym-1627735"></a>

## boost::compute::detail::search_n_kernel::search_n_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/search_n.hpp, строка 40 · function

```
boost::compute::detail::search_n_kernel::search_n_kernel()
```

AST · строки 40–41

```
40 Инициализирует — : meta_kernel("search_n")
41 Пустое тело функции.
```

<a id="sym-1627736"></a>

## boost::compute::detail::search_n_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/search_n.hpp, строка 43 · function

```
void boost::compute::detail::search_n_kernel::set_range(TextIterator t_first,TextIterator t_last,value_type value,size_t n,OutputIterator result)
```

AST · строки 43–71

```
49 Записывает в m_n значение n
50 Записывает в m_n_arg значение add_arg<uint_>("n")
52 Записывает в m_value значение value
53 Записывает в m_value_arg значение add_arg<value_type>("value")
55 Записывает в m_count значение iterator_range_size(t_first, t_last)
56 Записывает в m_count значение m_count + 1 - m_n
58 Операция — *this << "uint i = get_global_id(0);\n" << "uint i1 = i;\n" << "uint j;\n" << "for(j = 0; j<n; j++,i++)\n" << "{\n" << "   if(value != " << t_first[expr<uint_>("i")] << ")\n" << "       j = n + 1;\n" << "}\n" << "if(j == n)\n" << result[expr<uint_>("i1")] << " = 1;\n" << "else\n" << result[expr<uint_>("i1")] << " = 0;\n"
```

<a id="sym-1627737"></a>

## boost::compute::detail::search_n_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/search_n.hpp, строка 73 · function

```
event boost::compute::detail::search_n_kernel::exec(command_queue & queue)
```

AST · строки 73–83

```
75 Если (m_count == 0)
76   Возвращает event()
79 Вызывает set_arg(m_n_arg, uint_(m_n))
80 Вызывает set_arg(m_value_arg, m_value)
82 Возвращает exec_1d(queue, 0, m_count)
```

<a id="sym-1627738"></a>

## boost::compute::search_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/search_n.hpp, строка 110 · function

```
TextIterator boost::compute::search_n(TextIterator t_first,TextIterator t_last,size_t n,ValueType value,command_queue & queue=system::default_queue ())
```

AST · строки 110–141

```
116 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<TextIterator>::value)
119 Объявляет — vector<uint_> matching_indices( detail::iterator_range_size(t_first, t_last) + 1 - n, queue.get_context() );
126 Объявляет — detail::search_n_kernel<TextIterator, vector<uint_>::iterator> kernel;
129 Вызывает kernel.set_range(t_first, t_last, value, n, matching_indices.begin())
130 Вызывает kernel.exec(queue)
132 Объявляет — vector<uint_>::iterator index = ::boost::compute::find( matching_indices.begin(), matching_indices.end(), uint_(1), queue );
137 Если (index == matching_indices.end())
138   Возвращает t_last
140 Возвращает t_first + detail::iterator_range_size(matching_indices.begin(), index)
```

<a id="sym-1627739"></a>

## boost::compute::detail::serial_set_difference_kernel::serial_set_difference_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_difference.hpp, строка 42 · function

```
boost::compute::detail::serial_set_difference_kernel::serial_set_difference_kernel()
```

AST · строки 42–45

```
42 Инициализирует — : meta_kernel("set_difference")
44 Записывает в tile_size значение 4
```

<a id="sym-1627740"></a>

## boost::compute::detail::serial_set_difference_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_difference.hpp, строка 50 · function

```
void boost::compute::detail::serial_set_difference_kernel::set_range(InputIterator1 first1,InputIterator2 first2,InputIterator3 tile_first1,InputIterator3 tile_last1,InputIterator4 tile_first2,OutputIterator1 result,OutputIterator2 counts)
```

AST · строки 50–96

```
58 Записывает в m_count значение iterator_range_size(tile_first1, tile_last1) - 1
60 Операция — *this << "uint i = get_global_id(0);\n" << "uint start1 = " << tile_first1[expr<uint_>("i")] << ";\n" << "uint end1 = " << tile_first1[expr<uint_>("i+1")] << ";\n" << "uint start2 = " << tile_first2[expr<uint_>("i")] << ";\n" << "uint end2 = " << tile_first2[expr<uint_>("i+1")] << ";\n" << "uint index = i*" << tile_size << ";\n" << "uint count = 0;\n" << "while(start1<end1 && start2<end2)\n" << "{\n" << "   if(" << first1[expr<uint_>("start1")] << " == " << first2[expr<uint_>("start2")] << ")\n" << "   {\n" << "       start1++; start2++;\n" << "   }\n" << "   else if(" << first1[expr<uint_>("start1")] << " < " << first2[expr<uint_>("start2")] << ")\n" << "   {\n" << result[expr<uint_>("index")] << " = " << first1[expr<uint_>("start1")] << ";\n" << "       index++; count++;\n" << "       start1++;\n" << "   }\n" << "   else\n" << "   {\n" << "       start2++;\n" << "   }\n" << "}\n" << "while(start1<end1)\n" << "{\n" << result[expr<uint_>("index")] << " = " << first1[expr<uint_>("start1")] << ";\n" << "   index++; count++;\n" << "   start1++;\n" << "}\n" << counts[expr<uint_>("i")] << " = count;\n"
```

<a id="sym-1627741"></a>

## boost::compute::detail::serial_set_difference_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_difference.hpp, строка 98 · function

```
event boost::compute::detail::serial_set_difference_kernel::exec(command_queue & queue)
```

AST · строки 98–105

```
100 Если (m_count == 0)
101   Возвращает event()
104 Возвращает exec_1d(queue, 0, m_count)
```

<a id="sym-1627742"></a>

## boost::compute::set_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_difference.hpp, строка 131 · function

```
OutputIterator boost::compute::set_difference(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 131–186

```
138 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
139 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
140 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
142 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type;
144 Объявляет — int tile_size = 1024;
146 Объявляет — int count1 = detail::iterator_range_size(first1, last1);
147 Объявляет — int count2 = detail::iterator_range_size(first2, last2);
149 Объявляет — vector<uint_> tile_a((count1+count2+tile_size-1)/tile_size+1, queue.get_context());
150 Объявляет — vector<uint_> tile_b((count1+count2+tile_size-1)/tile_size+1, queue.get_context());
153 Объявляет — detail::balanced_path_kernel tiling_kernel;
154 Записывает в tiling_kernel.tile_size значение tile_size
155 Вызывает tiling_kernel.set_range(first1, last1, first2, last2, tile_a.begin()+1, tile_b.begin()+1)
157 Вызывает fill_n(tile_a.begin(), 1, 0, queue)
158 Вызывает fill_n(tile_b.begin(), 1, 0, queue)
159 Вызывает tiling_kernel.exec(queue)
161 Вызывает fill_n(tile_a.end()-1, 1, count1, queue)
162 Вызывает fill_n(tile_b.end()-1, 1, count2, queue)
164 Объявляет — vector<value_type> temp_result(count1+count2, queue.get_context());
165 Объявляет — vector<uint_> counts((count1+count2+tile_size-1)/tile_size + 1, queue.get_context());
166 Вызывает fill_n(counts.end()-1, 1, 0, queue)
169 Объявляет — detail::serial_set_difference_kernel difference_kernel;
170 Записывает в difference_kernel.tile_size значение tile_size
171 Вызывает difference_kernel.set_range(first1, first2, tile_a.begin(), tile_a.end(), tile_b.begin(), temp_result.begin(), counts.begin())
174 Вызывает difference_kernel.exec(queue)
176 Вызывает exclusive_scan(counts.begin(), counts.end(), counts.begin(), queue)
179 Объявляет — detail::compact_kernel compact_kernel;
180 Записывает в compact_kernel.tile_size значение tile_size
181 Вызывает compact_kernel.set_range(temp_result.begin(), counts.begin(), counts.end(), result)
183 Вызывает compact_kernel.exec(queue)
185 Возвращает result + (counts.end() - 1).read(queue)
```

<a id="sym-1627743"></a>

## boost::compute::detail::serial_set_intersection_kernel::serial_set_intersection_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_intersection.hpp, строка 42 · function

```
boost::compute::detail::serial_set_intersection_kernel::serial_set_intersection_kernel()
```

AST · строки 42–45

```
42 Инициализирует — : meta_kernel("set_intersection")
44 Записывает в tile_size значение 4
```

<a id="sym-1627744"></a>

## boost::compute::detail::serial_set_intersection_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_intersection.hpp, строка 50 · function

```
void boost::compute::detail::serial_set_intersection_kernel::set_range(InputIterator1 first1,InputIterator2 first2,InputIterator3 tile_first1,InputIterator3 tile_last1,InputIterator4 tile_first2,OutputIterator1 result,OutputIterator2 counts)
```

AST · строки 50–84

```
58 Записывает в m_count значение iterator_range_size(tile_first1, tile_last1) - 1
60 Операция — *this << "uint i = get_global_id(0);\n" << "uint start1 = " << tile_first1[expr<uint_>("i")] << ";\n" << "uint end1 = " << tile_first1[expr<uint_>("i+1")] << ";\n" << "uint start2 = " << tile_first2[expr<uint_>("i")] << ";\n" << "uint end2 = " << tile_first2[expr<uint_>("i+1")] << ";\n" << "uint index = i*" << tile_size << ";\n" << "uint count = 0;\n" << "while(start1<end1 && start2<end2)\n" << "{\n" << "   if(" << first1[expr<uint_>("start1")] << " == " << first2[expr<uint_>("start2")] << ")\n" << "   {\n" << result[expr<uint_>("index")] << " = " << first1[expr<uint_>("start1")] << ";\n" << "       index++; count++;\n" << "       start1++; start2++;\n" << "   }\n" << "   else if(" << first1[expr<uint_>("start1")] << " < " << first2[expr<uint_>("start2")] << ")\n" << "       start1++;\n" << "   else start2++;\n" << "}\n" << counts[expr<uint_>("i")] << " = count;\n"
```

<a id="sym-1627745"></a>

## boost::compute::detail::serial_set_intersection_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_intersection.hpp, строка 86 · function

```
event boost::compute::detail::serial_set_intersection_kernel::exec(command_queue & queue)
```

AST · строки 86–93

```
88 Если (m_count == 0)
89   Возвращает event()
92 Возвращает exec_1d(queue, 0, m_count)
```

<a id="sym-1627746"></a>

## boost::compute::set_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_intersection.hpp, строка 119 · function

```
OutputIterator boost::compute::set_intersection(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 119–174

```
126 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
127 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
128 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
130 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type;
132 Объявляет — int tile_size = 1024;
134 Объявляет — int count1 = detail::iterator_range_size(first1, last1);
135 Объявляет — int count2 = detail::iterator_range_size(first2, last2);
137 Объявляет — vector<uint_> tile_a((count1+count2+tile_size-1)/tile_size+1, queue.get_context());
138 Объявляет — vector<uint_> tile_b((count1+count2+tile_size-1)/tile_size+1, queue.get_context());
141 Объявляет — detail::balanced_path_kernel tiling_kernel;
142 Записывает в tiling_kernel.tile_size значение tile_size
143 Вызывает tiling_kernel.set_range(first1, last1, first2, last2, tile_a.begin()+1, tile_b.begin()+1)
145 Вызывает fill_n(tile_a.begin(), 1, 0, queue)
146 Вызывает fill_n(tile_b.begin(), 1, 0, queue)
147 Вызывает tiling_kernel.exec(queue)
149 Вызывает fill_n(tile_a.end()-1, 1, count1, queue)
150 Вызывает fill_n(tile_b.end()-1, 1, count2, queue)
152 Объявляет — vector<value_type> temp_result(count1+count2, queue.get_context());
153 Объявляет — vector<uint_> counts((count1+count2+tile_size-1)/tile_size + 1, queue.get_context());
154 Вызывает fill_n(counts.end()-1, 1, 0, queue)
157 Объявляет — detail::serial_set_intersection_kernel intersection_kernel;
158 Записывает в intersection_kernel.tile_size значение tile_size
159 Вызывает intersection_kernel.set_range(first1, first2, tile_a.begin(), tile_a.end(), tile_b.begin(), temp_result.begin(), counts.begin())
162 Вызывает intersection_kernel.exec(queue)
164 Вызывает exclusive_scan(counts.begin(), counts.end(), counts.begin(), queue)
167 Объявляет — detail::compact_kernel compact_kernel;
168 Записывает в compact_kernel.tile_size значение tile_size
169 Вызывает compact_kernel.set_range(temp_result.begin(), counts.begin(), counts.end(), result)
171 Вызывает compact_kernel.exec(queue)
173 Возвращает result + (counts.end() - 1).read(queue)
```

<a id="sym-1627747"></a>

## boost::compute::detail::serial_set_symmetric_difference_kernel::serial_set_symmetric_difference_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_symmetric_difference.hpp, строка 43 · function

```
boost::compute::detail::serial_set_symmetric_difference_kernel::serial_set_symmetric_difference_kernel()
```

AST · строки 43–46

```
43 Инициализирует — : meta_kernel("set_symmetric_difference")
45 Записывает в tile_size значение 4
```

<a id="sym-1627748"></a>

## boost::compute::detail::serial_set_symmetric_difference_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_symmetric_difference.hpp, строка 51 · function

```
void boost::compute::detail::serial_set_symmetric_difference_kernel::set_range(InputIterator1 first1,InputIterator2 first2,InputIterator3 tile_first1,InputIterator3 tile_last1,InputIterator4 tile_first2,OutputIterator1 result,OutputIterator2 counts)
```

AST · строки 51–107

```
59 Записывает в m_count значение iterator_range_size(tile_first1, tile_last1) - 1
61 Операция — *this << "uint i = get_global_id(0);\n" << "uint start1 = " << tile_first1[expr<uint_>("i")] << ";\n" << "uint end1 = " << tile_first1[expr<uint_>("i+1")] << ";\n" << "uint start2 = " << tile_first2[expr<uint_>("i")] << ";\n" << "uint end2 = " << tile_first2[expr<uint_>("i+1")] << ";\n" << "uint index = i*" << tile_size << ";\n" << "uint count = 0;\n" << "while(start1<end1 && start2<end2)\n" << "{\n" << "   if(" << first1[expr<uint_>("start1")] << " == " << first2[expr<uint_>("start2")] << ")\n" << "   {\n" << "       start1++; start2++;\n" << "   }\n" << "   else if(" << first1[expr<uint_>("start1")] << " < " << first2[expr<uint_>("start2")] << ")\n" << "   {\n" << result[expr<uint_>("index")] << " = " << first1[expr<uint_>("start1")] << ";\n" << "       index++; count++;\n" << "       start1++;\n" << "   }\n" << "   else\n" << "   {\n" << result[expr<uint_>("index")] << " = " << first2[expr<uint_>("start2")] << ";\n" << "       index++; count++;\n" << "       start2++;\n" << "   }\n" << "}\n" << "while(start1<end1)\n" << "{\n" << result[expr<uint_>("index")] << " = " << first1[expr<uint_>("start1")] << ";\n" << "   index++; count++;\n" << "   start1++;\n" << "}\n" << "while(start2<end2)\n" << "{\n" << result[expr<uint_>("index")] << " = " << first2[expr<uint_>("start2")] << ";\n" << "   index++; count++;\n" << "   start2++;\n" << "}\n" << counts[expr<uint_>("i")] << " = count;\n"
```

<a id="sym-1627749"></a>

## boost::compute::detail::serial_set_symmetric_difference_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_symmetric_difference.hpp, строка 109 · function

```
event boost::compute::detail::serial_set_symmetric_difference_kernel::exec(command_queue & queue)
```

AST · строки 109–116

```
111 Если (m_count == 0)
112   Возвращает event()
115 Возвращает exec_1d(queue, 0, m_count)
```

<a id="sym-1627750"></a>

## boost::compute::set_symmetric_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_symmetric_difference.hpp, строка 143 · function

```
OutputIterator boost::compute::set_symmetric_difference(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 143–199

```
150 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
151 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
152 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
154 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type;
156 Объявляет — int tile_size = 1024;
158 Объявляет — int count1 = detail::iterator_range_size(first1, last1);
159 Объявляет — int count2 = detail::iterator_range_size(first2, last2);
161 Объявляет — vector<uint_> tile_a((count1+count2+tile_size-1)/tile_size+1, queue.get_context());
162 Объявляет — vector<uint_> tile_b((count1+count2+tile_size-1)/tile_size+1, queue.get_context());
165 Объявляет — detail::balanced_path_kernel tiling_kernel;
166 Записывает в tiling_kernel.tile_size значение tile_size
167 Вызывает tiling_kernel.set_range(first1, last1, first2, last2, tile_a.begin()+1, tile_b.begin()+1)
169 Вызывает fill_n(tile_a.begin(), 1, 0, queue)
170 Вызывает fill_n(tile_b.begin(), 1, 0, queue)
171 Вызывает tiling_kernel.exec(queue)
173 Вызывает fill_n(tile_a.end()-1, 1, count1, queue)
174 Вызывает fill_n(tile_b.end()-1, 1, count2, queue)
176 Объявляет — vector<value_type> temp_result(count1+count2, queue.get_context());
177 Объявляет — vector<uint_> counts((count1+count2+tile_size-1)/tile_size + 1, queue.get_context());
178 Вызывает fill_n(counts.end()-1, 1, 0, queue)
181 Объявляет — detail::serial_set_symmetric_difference_kernel symmetric_difference_kernel;
182 Записывает в symmetric_difference_kernel.tile_size значение tile_size
183 Вызывает symmetric_difference_kernel.set_range(first1, first2, tile_a.begin(), tile_a.end(), tile_b.begin(), temp_result.begin(), counts.begin())
187 Вызывает symmetric_difference_kernel.exec(queue)
189 Вызывает exclusive_scan(counts.begin(), counts.end(), counts.begin(), queue)
192 Объявляет — detail::compact_kernel compact_kernel;
193 Записывает в compact_kernel.tile_size значение tile_size
194 Вызывает compact_kernel.set_range(temp_result.begin(), counts.begin(), counts.end(), result)
196 Вызывает compact_kernel.exec(queue)
198 Возвращает result + (counts.end() - 1).read(queue)
```

<a id="sym-1627751"></a>

## boost::compute::detail::serial_set_union_kernel::serial_set_union_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_union.hpp, строка 42 · function

```
boost::compute::detail::serial_set_union_kernel::serial_set_union_kernel()
```

AST · строки 42–45

```
42 Инициализирует — : meta_kernel("set_union")
44 Записывает в tile_size значение 4
```

<a id="sym-1627752"></a>

## boost::compute::detail::serial_set_union_kernel::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_union.hpp, строка 50 · function

```
void boost::compute::detail::serial_set_union_kernel::set_range(InputIterator1 first1,InputIterator2 first2,InputIterator3 tile_first1,InputIterator3 tile_last1,InputIterator4 tile_first2,OutputIterator1 result,OutputIterator2 counts)
```

AST · строки 50–109

```
58 Записывает в m_count значение iterator_range_size(tile_first1, tile_last1) - 1
60 Операция — *this << "uint i = get_global_id(0);\n" << "uint start1 = " << tile_first1[expr<uint_>("i")] << ";\n" << "uint end1 = " << tile_first1[expr<uint_>("i+1")] << ";\n" << "uint start2 = " << tile_first2[expr<uint_>("i")] << ";\n" << "uint end2 = " << tile_first2[expr<uint_>("i+1")] << ";\n" << "uint index = i*" << tile_size << ";\n" << "uint count = 0;\n" << "while(start1<end1 && start2<end2)\n" << "{\n" << "   if(" << first1[expr<uint_>("start1")] << " == " << first2[expr<uint_>("start2")] << ")\n" << "   {\n" << result[expr<uint_>("index")] << " = " << first1[expr<uint_>("start1")] << ";\n" << "       index++; count++;\n" << "       start1++; start2++;\n" << "   }\n" << "   else if(" << first1[expr<uint_>("start1")] << " < " << first2[expr<uint_>("start2")] << ")\n" << "   {\n" << result[expr<uint_>("index")] << " = " << first1[expr<uint_>("start1")] << ";\n" << "       index++; count++;\n" << "       start1++;\n" << "   }\n" << "   else\n" << "   {\n" << result[expr<uint_>("index")] << " = " << first2[expr<uint_>("start2")] << ";\n" << "       index++; count++;\n" << "       start2++;\n" << "   }\n" << "}\n" << "while(start1<end1)\n" << "{\n" << result[expr<uint_>("index")] << " = " << first1[expr<uint_>("start1")] << ";\n" << "   index++; count++;\n" << "   start1++;\n" << "}\n" << "while(start2<end2)\n" << "{\n" << result[expr<uint_>("index")] << " = " << first2[expr<uint_>("start2")] << ";\n" << "   index++; count++;\n" << "   start2++;\n" << "}\n" << counts[expr<uint_>("i")] << " = count;\n"
```

<a id="sym-1627753"></a>

## boost::compute::detail::serial_set_union_kernel::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_union.hpp, строка 111 · function

```
event boost::compute::detail::serial_set_union_kernel::exec(command_queue & queue)
```

AST · строки 111–118

```
113 Если (m_count == 0)
114   Возвращает event()
117 Возвращает exec_1d(queue, 0, m_count)
```

<a id="sym-1627754"></a>

## boost::compute::set_union

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/set_union.hpp, строка 144 · function

```
OutputIterator boost::compute::set_union(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 144–199

```
151 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
152 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
153 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
155 Операция — typedef typename std::iterator_traits<InputIterator1>::value_type value_type;
157 Объявляет — int tile_size = 1024;
159 Объявляет — int count1 = detail::iterator_range_size(first1, last1);
160 Объявляет — int count2 = detail::iterator_range_size(first2, last2);
162 Объявляет — vector<uint_> tile_a((count1+count2+tile_size-1)/tile_size+1, queue.get_context());
163 Объявляет — vector<uint_> tile_b((count1+count2+tile_size-1)/tile_size+1, queue.get_context());
166 Объявляет — detail::balanced_path_kernel tiling_kernel;
167 Записывает в tiling_kernel.tile_size значение tile_size
168 Вызывает tiling_kernel.set_range(first1, last1, first2, last2, tile_a.begin()+1, tile_b.begin()+1)
170 Вызывает fill_n(tile_a.begin(), 1, 0, queue)
171 Вызывает fill_n(tile_b.begin(), 1, 0, queue)
172 Вызывает tiling_kernel.exec(queue)
174 Вызывает fill_n(tile_a.end()-1, 1, count1, queue)
175 Вызывает fill_n(tile_b.end()-1, 1, count2, queue)
177 Объявляет — vector<value_type> temp_result(count1+count2, queue.get_context());
178 Объявляет — vector<uint_> counts((count1+count2+tile_size-1)/tile_size + 1, queue.get_context());
179 Вызывает fill_n(counts.end()-1, 1, 0, queue)
182 Объявляет — detail::serial_set_union_kernel union_kernel;
183 Записывает в union_kernel.tile_size значение tile_size
184 Вызывает union_kernel.set_range(first1, first2, tile_a.begin(), tile_a.end(), tile_b.begin(), temp_result.begin(), counts.begin())
187 Вызывает union_kernel.exec(queue)
189 Вызывает exclusive_scan(counts.begin(), counts.end(), counts.begin(), queue)
192 Объявляет — detail::compact_kernel compact_kernel;
193 Записывает в compact_kernel.tile_size значение tile_size
194 Вызывает compact_kernel.set_range(temp_result.begin(), counts.begin(), counts.end(), result)
196 Вызывает compact_kernel.exec(queue)
198 Возвращает result + (counts.end() - 1).read(queue)
```

<a id="sym-1627755"></a>

## boost::compute::detail::dispatch_gpu_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/sort.hpp, строка 35 · function

```
void boost::compute::detail::dispatch_gpu_sort(buffer_iterator<T> first,buffer_iterator<T> last,less<T>,command_queue & queue,typename boost::enable_if_c<is_radix_sortable<T>::value>::type * =0)
```

AST · строки 35–55

```
43 Объявляет — size_t count = detail::iterator_range_size(first, last);
45 Если (count < 2)
47   Завершает вызов без значения
49 Иначе
49   Если (count <= 32)
50     Вызывает ::boost::compute::detail::serial_insertion_sort(first, last, queue)
52   Иначе
53     Вызывает ::boost::compute::detail::radix_sort(first, last, queue)
```

<a id="sym-1627756"></a>

## boost::compute::detail::dispatch_gpu_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/sort.hpp, строка 58 · function

```
void boost::compute::detail::dispatch_gpu_sort(buffer_iterator<T> first,buffer_iterator<T> last,greater<T> compare,command_queue & queue,typename boost::enable_if_c<is_radix_sortable<T>::value>::type * =0)
```

AST · строки 58–81

```
66 Объявляет — size_t count = detail::iterator_range_size(first, last);
68 Если (count < 2)
70   Завершает вызов без значения
72 Иначе
72   Если (count <= 32)
73     Вызывает ::boost::compute::detail::serial_insertion_sort( first, last, compare, queue )
77   Иначе
79     Вызывает ::boost::compute::detail::radix_sort(first, last, false, queue)
```

<a id="sym-1627757"></a>

## boost::compute::detail::dispatch_gpu_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/sort.hpp, строка 84 · function

```
void boost::compute::detail::dispatch_gpu_sort(Iterator first,Iterator last,Compare compare,command_queue & queue)
```

AST · строки 84–105

```
89 Объявляет — size_t count = detail::iterator_range_size(first, last);
91 Если (count < 2)
93   Завершает вызов без значения
95 Иначе
95   Если (count <= 32)
96     Вызывает ::boost::compute::detail::serial_insertion_sort( first, last, compare, queue )
100   Иначе
101     Вызывает ::boost::compute::detail::merge_sort_on_gpu( first, last, compare, queue )
```

<a id="sym-1627758"></a>

## boost::compute::detail::dispatch_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/sort.hpp, строка 109 · function

```
void boost::compute::detail::dispatch_sort(Iterator first,Iterator last,Compare compare,command_queue & queue,typename boost::enable_if<is_device_iterator<Iterator>>::type * =0)
```

AST · строки 109–122

```
117 Если (queue.get_device().type() & device::gpu)
118   Вызывает dispatch_gpu_sort(first, last, compare, queue)
119   Завершает вызов без значения
121 Вызывает ::boost::compute::detail::merge_sort_on_cpu(first, last, compare, queue)
```

<a id="sym-1627759"></a>

## boost::compute::detail::dispatch_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/sort.hpp, строка 126 · function

```
void boost::compute::detail::dispatch_sort(Iterator first,Iterator last,Compare compare,command_queue & queue,typename boost::disable_if<is_device_iterator<Iterator>>::type * =0)
```

AST · строки 126–148

```
134 Операция — typedef typename std::iterator_traits<Iterator>::value_type T;
136 Объявляет — size_t size = static_cast<size_t>(std::distance(first, last));
139 Объявляет — mapped_view<T> view( boost::addressof(*first), size, queue.get_context() );
144 Вызывает dispatch_sort(view.begin(), view.end(), compare, queue)
147 Вызывает view.map(queue)
```

<a id="sym-1627760"></a>

## boost::compute::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/sort.hpp, строка 183 · function

```
void boost::compute::sort(Iterator first,Iterator last,Compare compare,command_queue & queue=system::default_queue ())
```

AST · строки 183–189

```
188 Вызывает ::boost::compute::detail::dispatch_sort(first, last, compare, queue)
```

<a id="sym-1627761"></a>

## boost::compute::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/sort.hpp, строка 193 · function

```
void boost::compute::sort(Iterator first,Iterator last,command_queue & queue=system::default_queue ())
```

AST · строки 193–202

```
197 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
199 Вызывает ::boost::compute::sort( first, last, ::boost::compute::less<value_type>(), queue )
```

<a id="sym-1627762"></a>

## boost::compute::detail::dispatch_gpu_sort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/sort_by_key.hpp, строка 35 · function

```
void boost::compute::detail::dispatch_gpu_sort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,less<typename std::iterator_traits<KeyIterator>::value_type> compare,command_queue & queue,typename boost::enable_if_c<is_radix_sortable<typename std::iterator_traits<KeyIterator>::value_type>::value>::type * =0)
```

AST · строки 35–58

```
46 Объявляет — size_t count = detail::iterator_range_size(keys_first, keys_last);
48 Если (count < 32)
49   Вызывает detail::serial_insertion_sort_by_key( keys_first, keys_last, values_first, compare, queue )
53 Иначе
54   Вызывает detail::radix_sort_by_key( keys_first, keys_last, values_first, queue )
```

<a id="sym-1627763"></a>

## boost::compute::detail::dispatch_gpu_sort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/sort_by_key.hpp, строка 62 · function

```
void boost::compute::detail::dispatch_gpu_sort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,greater<typename std::iterator_traits<KeyIterator>::value_type> compare,command_queue & queue,typename boost::enable_if_c<is_radix_sortable<typename std::iterator_traits<KeyIterator>::value_type>::value>::type * =0)
```

AST · строки 62–86

```
73 Объявляет — size_t count = detail::iterator_range_size(keys_first, keys_last);
75 Если (count < 32)
76   Вызывает detail::serial_insertion_sort_by_key( keys_first, keys_last, values_first, compare, queue )
80 Иначе
82   Вызывает detail::radix_sort_by_key( keys_first, keys_last, values_first, false, queue )
```

<a id="sym-1627764"></a>

## boost::compute::detail::dispatch_gpu_sort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/sort_by_key.hpp, строка 89 · function

```
void boost::compute::detail::dispatch_gpu_sort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,Compare compare,command_queue & queue)
```

AST · строки 89–106

```
95 Объявляет — size_t count = detail::iterator_range_size(keys_first, keys_last);
97 Если (count < 32)
98   Вызывает detail::serial_insertion_sort_by_key( keys_first, keys_last, values_first, compare, queue )
101 Иначе
102   Вызывает detail::merge_sort_by_key_on_gpu( keys_first, keys_last, values_first, compare, queue )
```

<a id="sym-1627765"></a>

## boost::compute::detail::dispatch_sort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/sort_by_key.hpp, строка 109 · function

```
void boost::compute::detail::dispatch_sort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,Compare compare,command_queue & queue)
```

AST · строки 109–122

```
115 Если (queue.get_device().type() & device::gpu)
116   Вызывает dispatch_gpu_sort_by_key(keys_first, keys_last, values_first, compare, queue)
117   Завершает вызов без значения
119 Вызывает ::boost::compute::detail::merge_sort_by_key_on_cpu( keys_first, keys_last, values_first, compare, queue )
```

<a id="sym-1627766"></a>

## boost::compute::sort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/sort_by_key.hpp, строка 136 · function

```
void boost::compute::sort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,Compare compare,command_queue & queue=system::default_queue ())
```

AST · строки 136–147

```
142 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<KeyIterator>::value)
143 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<ValueIterator>::value)
144 Вызывает ::boost::compute::detail::dispatch_sort_by_key( keys_first, keys_last, values_first, compare, queue )
```

<a id="sym-1627767"></a>

## boost::compute::sort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/sort_by_key.hpp, строка 151 · function

```
void boost::compute::sort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,command_queue & queue=system::default_queue ())
```

AST · строки 151–163

```
156 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<KeyIterator>::value)
157 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<ValueIterator>::value)
158 Операция — typedef typename std::iterator_traits<KeyIterator>::value_type key_type;
160 Вызывает ::boost::compute::sort_by_key( keys_first, keys_last, values_first, less<key_type>(), queue )
```

<a id="sym-1627768"></a>

## boost::compute::stable_partition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/stable_partition.hpp, строка 44 · function

```
Iterator boost::compute::stable_partition(Iterator first,Iterator last,UnaryPredicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 44–73

```
49 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator>::value)
50 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
53 Объявляет — ::boost::compute::vector<value_type> tmp(first, last, queue);
56 Объявляет — Iterator last_true = ::boost::compute::copy_if(tmp.begin(), tmp.end(), first, predicate, queue);
64 Объявляет — Iterator last_false = ::boost::compute::copy_if(tmp.begin(), tmp.end(), last_true, not1(predicate), queue);
72 Возвращает last_true
```

<a id="sym-1627769"></a>

## boost::compute::detail::dispatch_gpu_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/stable_sort.hpp, строка 34 · function

```
void boost::compute::detail::dispatch_gpu_stable_sort(Iterator first,Iterator last,Compare compare,command_queue & queue)
```

AST · строки 34–50

```
39 Объявляет — size_t count = detail::iterator_range_size(first, last);
41 Если (count < 32)
42   Вызывает detail::serial_insertion_sort( first, last, compare, queue )
45 Иначе
46   Вызывает detail::merge_sort_on_gpu( first, last, compare, true /* stable */, queue )
```

<a id="sym-1627770"></a>

## boost::compute::detail::dispatch_gpu_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/stable_sort.hpp, строка 54 · function

```
boost::enable_if_c<is_radix_sortable<T>::value>::type boost::compute::detail::dispatch_gpu_stable_sort(buffer_iterator<T> first,buffer_iterator<T> last,less<T>,command_queue & queue)
```

AST · строки 54–60

```
59 Вызывает ::boost::compute::detail::radix_sort(first, last, queue)
```

<a id="sym-1627771"></a>

## boost::compute::detail::dispatch_gpu_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/stable_sort.hpp, строка 64 · function

```
boost::enable_if_c<is_radix_sortable<T>::value>::type boost::compute::detail::dispatch_gpu_stable_sort(buffer_iterator<T> first,buffer_iterator<T> last,greater<T>,command_queue & queue)
```

AST · строки 64–71

```
70 Вызывает ::boost::compute::detail::radix_sort(first, last, false, queue)
```

<a id="sym-1627772"></a>

## boost::compute::stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/stable_sort.hpp, строка 82 · function

```
void boost::compute::stable_sort(Iterator first,Iterator last,Compare compare,command_queue & queue=system::default_queue ())
```

AST · строки 82–96

```
87 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator>::value)
89 Если (queue.get_device().type() & device::gpu)
90   Вызывает ::boost::compute::detail::dispatch_gpu_stable_sort( first, last, compare, queue )
93   Завершает вызов без значения
95 Вызывает ::boost::compute::detail::merge_sort_on_cpu(first, last, compare, queue)
```

<a id="sym-1627773"></a>

## boost::compute::stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/stable_sort.hpp, строка 100 · function

```
void boost::compute::stable_sort(Iterator first,Iterator last,command_queue & queue=system::default_queue ())
```

AST · строки 100–110

```
104 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator>::value)
105 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
107 Объявляет — ::boost::compute::less<value_type> less;
109 Вызывает ::boost::compute::stable_sort(first, last, less, queue)
```

<a id="sym-1627774"></a>

## boost::compute::detail::dispatch_gpu_ssort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/stable_sort_by_key.hpp, строка 31 · function

```
void boost::compute::detail::dispatch_gpu_ssort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,less<typename std::iterator_traits<KeyIterator>::value_type> compare,command_queue & queue,typename boost::enable_if_c<is_radix_sortable<typename std::iterator_traits<KeyIterator>::value_type>::value>::type * =0)
```

AST · строки 31–54

```
42 Объявляет — size_t count = detail::iterator_range_size(keys_first, keys_last);
44 Если (count < 32)
45   Вызывает detail::serial_insertion_sort_by_key( keys_first, keys_last, values_first, compare, queue )
49 Иначе
50   Вызывает detail::radix_sort_by_key( keys_first, keys_last, values_first, queue )
```

<a id="sym-1627775"></a>

## boost::compute::detail::dispatch_gpu_ssort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/stable_sort_by_key.hpp, строка 58 · function

```
void boost::compute::detail::dispatch_gpu_ssort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,greater<typename std::iterator_traits<KeyIterator>::value_type> compare,command_queue & queue,typename boost::enable_if_c<is_radix_sortable<typename std::iterator_traits<KeyIterator>::value_type>::value>::type * =0)
```

AST · строки 58–82

```
69 Объявляет — size_t count = detail::iterator_range_size(keys_first, keys_last);
71 Если (count < 32)
72   Вызывает detail::serial_insertion_sort_by_key( keys_first, keys_last, values_first, compare, queue )
76 Иначе
78   Вызывает detail::radix_sort_by_key( keys_first, keys_last, values_first, false, queue )
```

<a id="sym-1627776"></a>

## boost::compute::detail::dispatch_gpu_ssort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/stable_sort_by_key.hpp, строка 85 · function

```
void boost::compute::detail::dispatch_gpu_ssort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,Compare compare,command_queue & queue)
```

AST · строки 85–104

```
91 Объявляет — size_t count = detail::iterator_range_size(keys_first, keys_last);
93 Если (count < 32)
94   Вызывает detail::serial_insertion_sort_by_key( keys_first, keys_last, values_first, compare, queue )
98 Иначе
99   Вызывает detail::merge_sort_by_key_on_gpu( keys_first, keys_last, values_first, compare, true /* stable */, queue )
```

<a id="sym-1627777"></a>

## boost::compute::detail::dispatch_ssort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/stable_sort_by_key.hpp, строка 107 · function

```
void boost::compute::detail::dispatch_ssort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,Compare compare,command_queue & queue)
```

AST · строки 107–122

```
113 Если (queue.get_device().type() & device::gpu)
114   Вызывает dispatch_gpu_ssort_by_key( keys_first, keys_last, values_first, compare, queue )
117   Завершает вызов без значения
119 Вызывает ::boost::compute::detail::merge_sort_by_key_on_cpu( keys_first, keys_last, values_first, compare, queue )
```

<a id="sym-1627778"></a>

## boost::compute::stable_sort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/stable_sort_by_key.hpp, строка 136 · function

```
void boost::compute::stable_sort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,Compare compare,command_queue & queue=system::default_queue ())
```

AST · строки 136–147

```
142 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<KeyIterator>::value)
143 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<ValueIterator>::value)
144 Вызывает ::boost::compute::detail::dispatch_ssort_by_key( keys_first, keys_last, values_first, compare, queue )
```

<a id="sym-1627779"></a>

## boost::compute::stable_sort_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/stable_sort_by_key.hpp, строка 151 · function

```
void boost::compute::stable_sort_by_key(KeyIterator keys_first,KeyIterator keys_last,ValueIterator values_first,command_queue & queue=system::default_queue ())
```

AST · строки 151–163

```
156 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<KeyIterator>::value)
157 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<ValueIterator>::value)
158 Операция — typedef typename std::iterator_traits<KeyIterator>::value_type key_type;
160 Вызывает ::boost::compute::stable_sort_by_key( keys_first, keys_last, values_first, less<key_type>(), queue )
```

<a id="sym-1627780"></a>

## boost::compute::swap_ranges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/swap_ranges.hpp, строка 30 · function

```
Iterator2 boost::compute::swap_ranges(Iterator1 first1,Iterator1 last1,Iterator2 first2,command_queue & queue=system::default_queue ())
```

AST · строки 30–47

```
35 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator1>::value)
36 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<Iterator2>::value)
38 Операция — typedef typename std::iterator_traits<Iterator1>::value_type value_type;
40 Объявляет — Iterator2 last2 = first2 + std::distance(first1, last1);
42 Объявляет — ::boost::compute::vector<value_type> tmp(first1, last1, queue);
43 Вызывает ::boost::compute::copy(first2, last2, first1, queue)
44 Вызывает ::boost::compute::copy(tmp.begin(), tmp.end(), first2, queue)
46 Возвращает last2
```

<a id="sym-1627781"></a>

## boost::compute::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/transform.hpp, строка 39 · function

```
OutputIterator boost::compute::transform(InputIterator first,InputIterator last,OutputIterator result,UnaryOperator op,command_queue & queue=system::default_queue ())
```

AST · строки 39–53

```
45 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
46 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
47 Возвращает copy( ::boost::compute::make_transform_iterator(first, op), ::boost::compute::make_transform_iterator(last, op), result, queue )
```

<a id="sym-1627782"></a>

## boost::compute::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/transform.hpp, строка 60 · function

```
OutputIterator boost::compute::transform(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,OutputIterator result,BinaryOperator op,command_queue & queue=system::default_queue ())
```

AST · строки 60–82

```
67 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
68 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
69 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
71 Операция — typedef typename std::iterator_traits<InputIterator1>::difference_type difference_type;
73 Объявляет — difference_type n = std::distance(first1, last1);
75 Возвращает transform( ::boost::compute::make_zip_iterator(boost::make_tuple(first1, first2)), ::boost::compute::make_zip_iterator(boost::make_tuple(last1, first2 + n)), result, detail::unpack(op), queue )
```

<a id="sym-1627783"></a>

## boost::compute::detail::transform_if_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/transform_if.hpp, строка 34 · function

```
OutputIterator boost::compute::detail::transform_if_impl(InputIterator first,InputIterator last,OutputIterator result,UnaryFunction function,Predicate predicate,bool copyIndex,command_queue & queue)
```

AST · строки 34–82

```
42 Операция — typedef typename std::iterator_traits<OutputIterator>::difference_type difference_type;
44 Объявляет — size_t count = detail::iterator_range_size(first, last);
45 Если (count == 0)
46   Возвращает result
49 Объявляет — const context &context = queue.get_context();
52 Объявляет — ::boost::compute::vector<cl_uint> indices(count, context);
55 Объявляет — ::boost::compute::detail::meta_kernel k1("transform_if_write_counts");
56 Операция — k1 << indices.begin()[k1.get_global_id(0)] << " = " << predicate(first[k1.get_global_id(0)]) << " ? 1 : 0;\n"
58 Вызывает k1.exec_1d(queue, 0, count)
61 Объявляет — size_t copied_element_count = (indices.cend() - 1).read(queue);
62 Вызывает ::boost::compute::exclusive_scan( indices.begin(), indices.end(), indices.begin(), queue )
65 Обновляет copied_element_count операцией += с (indices.cend() - 1).read(queue)
68 Объявляет — ::boost::compute::detail::meta_kernel k2("transform_if_do_copy");
69 Операция — k2 << "if(" << predicate(first[k2.get_global_id(0)]) << ")" << "    " << result[indices.begin()[k2.get_global_id(0)]] << "="
72 Если (copyIndex)
73   Операция — k2 << k2.get_global_id(0) << ";\n"
75 Иначе
76   Операция — k2 << function(first[k2.get_global_id(0)]) << ";\n"
79 Вызывает k2.exec_1d(queue, 0, count)
81 Возвращает result + static_cast<difference_type>(copied_element_count)
```

<a id="sym-1627784"></a>

## boost::compute::detail::transform_if_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/transform_if.hpp, строка 85 · function

```
discard_iterator boost::compute::detail::transform_if_impl(InputIterator first,InputIterator last,discard_iterator result,UnaryFunction function,Predicate predicate,bool copyIndex,command_queue & queue)
```

AST · строки 85–97

```
93 Операция — (void) function
94 Операция — (void) copyIndex
96 Возвращает result + count_if(first, last, predicate, queue)
```

<a id="sym-1627785"></a>

## boost::compute::transform_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/transform_if.hpp, строка 106 · function

```
OutputIterator boost::compute::transform_if(InputIterator first,InputIterator last,OutputIterator result,UnaryFunction function,Predicate predicate,command_queue & queue=system::default_queue ())
```

AST · строки 106–118

```
113 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
114 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
115 Возвращает detail::transform_if_impl( first, last, result, function, predicate, false, queue )
```

<a id="sym-1627786"></a>

## boost::compute::transform_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/transform_reduce.hpp, строка 44 · function

```
void boost::compute::transform_reduce(InputIterator first,InputIterator last,OutputIterator result,UnaryTransformFunction transform_function,BinaryReduceFunction reduce_function,command_queue & queue=system::default_queue ())
```

AST · строки 44–59

```
51 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
52 Вызывает ::boost::compute::reduce( ::boost::compute::make_transform_iterator(first, transform_function), ::boost::compute::make_transform_iterator(last, transform_function), result, reduce_function, queue )
```

<a id="sym-1627787"></a>

## boost::compute::transform_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/transform_reduce.hpp, строка 67 · function

```
void boost::compute::transform_reduce(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,OutputIterator result,BinaryTransformFunction transform_function,BinaryReduceFunction reduce_function,command_queue & queue=system::default_queue ())
```

AST · строки 67–95

```
75 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator1>::value)
76 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator2>::value)
77 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
79 Операция — typedef typename std::iterator_traits<InputIterator1>::difference_type difference_type;
81 Объявляет — difference_type n = std::distance(first1, last1);
83 Вызывает ::boost::compute::transform_reduce( ::boost::compute::make_zip_iterator( boost::make_tuple(first1, first2) ), ::boost::compute::make_zip_iterator( boost::make_tuple(last1, first2 + n) ), result, detail::unpack(transform_function), reduce_function, queue )
```

<a id="sym-1627788"></a>

## boost::compute::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/unique.hpp, строка 41 · function

```
InputIterator boost::compute::unique(InputIterator first,InputIterator last,BinaryPredicate op,command_queue & queue=system::default_queue ())
```

AST · строки 41–54

```
46 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
47 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
49 Объявляет — vector<value_type> temp(first, last, queue);
51 Возвращает ::boost::compute::unique_copy( temp.begin(), temp.end(), first, op, queue )
```

<a id="sym-1627789"></a>

## boost::compute::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/unique.hpp, строка 58 · function

```
InputIterator boost::compute::unique(InputIterator first,InputIterator last,command_queue & queue=system::default_queue ())
```

AST · строки 58–68

```
62 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
63 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
65 Возвращает ::boost::compute::unique( first, last, ::boost::compute::equal_to<value_type>(), queue )
```

<a id="sym-1627790"></a>

## boost::compute::detail::serial_unique_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/unique_copy.hpp, строка 33 · function

```
OutputIterator boost::compute::detail::serial_unique_copy(InputIterator first,InputIterator last,OutputIterator result,BinaryPredicate op,command_queue & queue)
```

AST · строки 33–77

```
39 Если (first == last)
40   Возвращает result
43 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
45 Объявляет — const context &context = queue.get_context();
47 Объявляет — size_t count = detail::iterator_range_size(first, last);
49 Объявляет — detail::meta_kernel k("serial_unique_copy");
51 Объявляет — vector<uint_> unique_count_vector(1, context);
53 Объявляет — size_t size_arg = k.add_arg<const uint_>("size");
54 Объявляет — size_t unique_count_arg = k.add_arg<uint_ *>(memory_object::global_memory, "unique_count");
56 Операция — k << k.decl<uint_>("index") << " = 0;\n" << k.decl<value_type>("current") << " = " << first[k.var<uint_>("0")] << ";\n" << result[k.var<uint_>("0")] << " = current;\n" << "for(uint i = 1; i < size; i++){\n" << "    " << k.decl<value_type>("next") << " = " << first[k.var<uint_>("i")] << ";\n" << "    if(!" << op(k.var<value_type>("current"), k.var<value_type>("next")) << "){\n" << "        " << result[k.var<uint_>("++index")] << " = next;\n" << "        " << "current = next;\n" << "    }\n" << "}\n" << "*unique_count = index + 1;\n"
68 Вызывает k.set_arg<const uint_>(size_arg, count)
69 Вызывает k.set_arg(unique_count_arg, unique_count_vector.get_buffer())
71 Вызывает k.exec_1d(queue, 0, 1, 1)
73 Объявляет — uint_ unique_count;
74 Вызывает copy_n(unique_count_vector.begin(), 1, &unique_count, queue)
76 Возвращает result + unique_count
```

<a id="sym-1627791"></a>

## boost::compute::detail::unique_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/unique_copy.hpp, строка 80 · function

```
OutputIterator boost::compute::detail::unique_copy(InputIterator first,InputIterator last,OutputIterator result,BinaryPredicate op,command_queue & queue)
```

AST · строки 80–117

```
86 Если (first == last)
87   Возвращает result
90 Объявляет — const context &context = queue.get_context();
91 Объявляет — size_t count = detail::iterator_range_size(first, last);
94 Объявляет — vector<uint_> flags(count, context);
97 Вызывает transform( first, last - 1, first + 1, flags.begin() + 1, not2(op), queue )
102 Вызывает fill_n(flags.begin(), 1, 1, queue)
105 Объявляет — vector<uint_> indices(count, context);
108 Объявляет — vector<uint_>::iterator last_index = detail::copy_index_if( flags.begin(), flags.end(), indices.begin(), lambda::_1 == 1, queue );
113 Вызывает gather(indices.begin(), last_index, first, result, queue)
116 Возвращает result + std::distance(indices.begin(), last_index)
```

<a id="sym-1627792"></a>

## boost::compute::unique_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/unique_copy.hpp, строка 137 · function

```
OutputIterator boost::compute::unique_copy(InputIterator first,InputIterator last,OutputIterator result,BinaryPredicate op,command_queue & queue=system::default_queue ())
```

AST · строки 137–153

```
143 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
144 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
146 Объявляет — size_t count = detail::iterator_range_size(first, last);
147 Если (count < 32)
148   Возвращает detail::serial_unique_copy(first, last, result, op, queue)
150 Иначе
151   Возвращает detail::unique_copy(first, last, result, op, queue)
```

<a id="sym-1627793"></a>

## boost::compute::unique_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/unique_copy.hpp, строка 157 · function

```
OutputIterator boost::compute::unique_copy(InputIterator first,InputIterator last,OutputIterator result,command_queue & queue=system::default_queue ())
```

AST · строки 157–170

```
162 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
163 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<OutputIterator>::value)
165 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
167 Возвращает ::boost::compute::unique_copy( first, last, result, ::boost::compute::equal_to<value_type>(), queue )
```

<a id="sym-1627794"></a>

## boost::compute::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/algorithm/upper_bound.hpp, строка 32 · function

```
InputIterator boost::compute::upper_bound(InputIterator first,InputIterator last,const T & value,command_queue & queue=system::default_queue ())
```

AST · строки 32–44

```
37 Вызывает BOOST_STATIC_ASSERT(is_device_iterator<InputIterator>::value)
38 Объявляет — using ::boost::compute::_1;
40 Объявляет — InputIterator position = detail::binary_find(first, last, _1 > value, queue);
43 Возвращает position
```

<a id="sym-1627795"></a>

## boost::compute::buffer_allocator::buffer_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/buffer_allocator.hpp, строка 36 · function

```
boost::compute::buffer_allocator::buffer_allocator(const context & context)
```

AST · строки 36–40

```
37 Инициализирует — : m_context(context), m_mem_flags(buffer::read_write)
39 Пустое тело функции.
```

<a id="sym-1627796"></a>

## boost::compute::buffer_allocator::buffer_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/buffer_allocator.hpp, строка 42 · function

```
boost::compute::buffer_allocator::buffer_allocator(const buffer_allocator<T> & other)
```

AST · строки 42–46

```
43 Инициализирует — : m_context(other.m_context), m_mem_flags(other.m_mem_flags)
45 Пустое тело функции.
```

<a id="sym-1627797"></a>

## boost::compute::buffer_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/buffer_allocator.hpp, строка 48 · function

```
buffer_allocator<T> & boost::compute::buffer_allocator::operator =(const buffer_allocator<T> & other)
```

Границы Ctags · строки 48–56

```
50 Если (this != &other)
51   Записывает в m_context значение other.m_context
52   Записывает в m_mem_flags значение other.m_mem_flags
55 Возвращает *this
```

<a id="sym-1627798"></a>

## boost::compute::buffer_allocator::buffer_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/buffer_allocator.hpp, строка 59 · function

```
boost::compute::buffer_allocator::buffer_allocator(buffer_allocator<T> && other)
```

AST · строки 59–63

```
60 Инициализирует — : m_context(std::move(other.m_context)), m_mem_flags(other.m_mem_flags)
62 Пустое тело функции.
```

<a id="sym-1627799"></a>

## boost::compute::buffer_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/buffer_allocator.hpp, строка 65 · function

```
buffer_allocator<T> & boost::compute::buffer_allocator::operator =(buffer_allocator<T> && other)
```

Границы Ctags · строки 65–71

```
67 Записывает в m_context значение std::move(other.m_context)
68 Записывает в m_mem_flags значение other.m_mem_flags
70 Возвращает *this
```

<a id="sym-1627800"></a>

## boost::compute::buffer_allocator::~buffer_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/buffer_allocator.hpp, строка 74 · function

```
boost::compute::buffer_allocator::~buffer_allocator()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1627801"></a>

## boost::compute::buffer_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/buffer_allocator.hpp, строка 78 · function

```
pointer boost::compute::buffer_allocator::allocate(size_type n)
```

AST · строки 78–83

```
80 Объявляет — buffer buf(m_context, n * sizeof(T), m_mem_flags);
81 Вызывает clRetainMemObject(buf.get())
82 Возвращает detail::device_ptr<T>(buf)
```

<a id="sym-1627802"></a>

## boost::compute::buffer_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/buffer_allocator.hpp, строка 85 · function

```
void boost::compute::buffer_allocator::deallocate(pointer p,size_type n)
```

AST · строки 85–92

```
87 Вызывает BOOST_ASSERT(p.get_buffer().get_context() == m_context)
89 Операция — (void) n
91 Вызывает clReleaseMemObject(p.get_buffer().get())
```

<a id="sym-1627803"></a>

## boost::compute::buffer_allocator::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/buffer_allocator.hpp, строка 94 · function

```
size_type boost::compute::buffer_allocator::max_size() const
```

AST · строки 94–97

```
96 Возвращает m_context.get_device().max_memory_alloc_size() / sizeof(T)
```

<a id="sym-1627804"></a>

## boost::compute::buffer_allocator::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/buffer_allocator.hpp, строка 99 · function

```
context boost::compute::buffer_allocator::get_context() const
```

AST · строки 99–102

```
101 Возвращает m_context
```

<a id="sym-1627805"></a>

## boost::compute::buffer_allocator::set_mem_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/buffer_allocator.hpp, строка 105 · function

```
void boost::compute::buffer_allocator::set_mem_flags(cl_mem_flags flags)
```

Выполняет присваивание m_mem_flags из flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в m_mem_flags значение flags
```

<a id="sym-1627806"></a>

## boost::compute::pinned_allocator::pinned_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/pinned_allocator.hpp, строка 23 · function

```
boost::compute::pinned_allocator::pinned_allocator(const context & context)
```

AST · строки 23–29

```
24 Инициализирует — : buffer_allocator<T>(context)
26 Вызывает buffer_allocator<T>::set_mem_flags( buffer::read_write | buffer::alloc_host_ptr )
```

<a id="sym-1627807"></a>

## boost::compute::pinned_allocator::pinned_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/pinned_allocator.hpp, строка 31 · function

```
boost::compute::pinned_allocator::pinned_allocator(const pinned_allocator<T> & other)
```

AST · строки 31–34

```
32 Инициализирует — : buffer_allocator<T>(other)
33 Пустое тело функции.
```

<a id="sym-1627808"></a>

## boost::compute::pinned_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/pinned_allocator.hpp, строка 36 · function

```
pinned_allocator<T> & boost::compute::pinned_allocator::operator =(const pinned_allocator<T> & other)
```

Границы Ctags · строки 36–43

```
38 Если (this != &other)
39   Вызывает buffer_allocator<T>::operator=(other)
42 Возвращает *this
```

<a id="sym-1627809"></a>

## boost::compute::pinned_allocator::~pinned_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/allocator/pinned_allocator.hpp, строка 45 · function

```
boost::compute::pinned_allocator::~pinned_allocator()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1627810"></a>

## boost::compute::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 27 · function

```
boost::compute::future::future()
```

AST · строки 27–30

```
28 Инициализирует — : m_event(0)
29 Пустое тело функции.
```

<a id="sym-1627811"></a>

## boost::compute::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 32 · function

```
boost::compute::future::future(const T & result,const event & event)
```

AST · строки 32–36

```
33 Инициализирует — : m_result(result), m_event(event)
35 Пустое тело функции.
```

<a id="sym-1627812"></a>

## boost::compute::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 38 · function

```
boost::compute::future::future(const future<T> & other)
```

AST · строки 38–42

```
39 Инициализирует — : m_result(other.m_result), m_event(other.m_event)
41 Пустое тело функции.
```

<a id="sym-1627813"></a>

## boost::compute::future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 44 · function

```
future & boost::compute::future::operator =(const future<T> & other)
```

Границы Ctags · строки 44–52

```
46 Если (this != &other)
47   Записывает в m_result значение other.m_result
48   Записывает в m_event значение other.m_event
51 Возвращает *this
```

<a id="sym-1627814"></a>

## boost::compute::future::~future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 54 · function

```
boost::compute::future::~future()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1627815"></a>

## boost::compute::future::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 60 · function

```
T boost::compute::future::get()
```

AST · строки 60–65

```
62 Вызывает wait()
64 Возвращает m_result
```

<a id="sym-1627816"></a>

## boost::compute::future::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 68 · function

```
bool boost::compute::future::valid() const
```

Результат определяет оператор != для левого операнда m_event и правого операнда 0.

AST · строки 68–71

```
70 Возвращает m_event != 0
```

<a id="sym-1627817"></a>

## boost::compute::future::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 74 · function

```
void boost::compute::future::wait() const
```

Передаёт управление m_event.wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает m_event.wait()
```

<a id="sym-1627818"></a>

## boost::compute::future::get_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 80 · function

```
event boost::compute::future::get_event() const
```

AST · строки 80–83

```
82 Возвращает m_event
```

<a id="sym-1627819"></a>

## boost::compute::future::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 93 · function

```
future & boost::compute::future::then(Function callback)
```

Границы Ctags · строки 93–97

```
95 Вызывает m_event.set_callback(callback)
96 Возвращает *this
```

<a id="sym-1627820"></a>

## boost::compute::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 110 · function

```
boost::compute::future::future()
```

AST · строки 110–113

```
111 Инициализирует — : m_event(0)
112 Пустое тело функции.
```

<a id="sym-1627821"></a>

## boost::compute::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 116 · function

```
boost::compute::future::future(const future<T> & other)
```

AST · строки 116–119

```
117 Инициализирует — : m_event(other.get_event())
118 Пустое тело функции.
```

<a id="sym-1627822"></a>

## boost::compute::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 121 · function

```
boost::compute::future::future(const event & event)
```

AST · строки 121–124

```
122 Инициализирует — : m_event(event)
123 Пустое тело функции.
```

<a id="sym-1627823"></a>

## boost::compute::future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 127 · function

```
future<void> & boost::compute::future::operator =(const future<T> & other)
```

Границы Ctags · строки 127–132

```
129 Записывает в m_event значение other.get_event()
131 Возвращает *this
```

<a id="sym-1627824"></a>

## boost::compute::future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 134 · function

```
future<void> & boost::compute::future::operator =(const future<void> & other)
```

Границы Ctags · строки 134–141

```
136 Если (this != &other)
137   Записывает в m_event значение other.m_event
140 Возвращает *this
```

<a id="sym-1627825"></a>

## boost::compute::future::~future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 143 · function

```
boost::compute::future::~future()
```

AST · строки 143–145

```
144 Пустое тело функции.
```

<a id="sym-1627826"></a>

## boost::compute::future::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 147 · function

```
void boost::compute::future::get()
```

Передаёт управление wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает wait()
```

<a id="sym-1627827"></a>

## boost::compute::future::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 152 · function

```
bool boost::compute::future::valid() const
```

Результат определяет оператор != для левого операнда m_event и правого операнда 0.

AST · строки 152–155

```
154 Возвращает m_event != 0
```

<a id="sym-1627828"></a>

## boost::compute::future::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 157 · function

```
void boost::compute::future::wait() const
```

Передаёт управление m_event.wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает m_event.wait()
```

<a id="sym-1627829"></a>

## boost::compute::future::get_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 162 · function

```
event boost::compute::future::get_event() const
```

AST · строки 162–165

```
164 Возвращает m_event
```

<a id="sym-1627830"></a>

## boost::compute::future::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 175 · function

```
future<void> & boost::compute::future::then(Function callback)
```

Границы Ctags · строки 175–179

```
177 Вызывает m_event.set_callback(callback)
178 Возвращает *this
```

<a id="sym-1627831"></a>

## boost::compute::make_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/future.hpp, строка 188 · function

```
future<Result> boost::compute::make_future(const Result & result,const event & event)
```

AST · строки 188–191

```
190 Возвращает future<Result>(result, event)
```

<a id="sym-1627832"></a>

## boost::compute::detail::insert_events_variadic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/wait.hpp, строка 23 · function

```
void boost::compute::detail::insert_events_variadic(wait_list & l,Event && event)
```

AST · строки 23–26

```
25 Вызывает l.insert(std::forward<Event>(event))
```

<a id="sym-1627833"></a>

## boost::compute::detail::insert_events_variadic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/wait.hpp, строка 29 · function

```
void boost::compute::detail::insert_events_variadic(wait_list & l,Event && event,Rest &&...rest)
```

AST · строки 29–34

```
31 Вызывает l.insert(std::forward<Event>(event))
33 Вызывает insert_events_variadic(l, std::forward<Rest>(rest)...)
```

<a id="sym-1627834"></a>

## boost::compute::wait_for_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/wait.hpp, строка 45 · function

```
void boost::compute::wait_for_all(Events &&...events)
```

AST · строки 45–50

```
47 Объявляет — wait_list l;
48 Вызывает detail::insert_events_variadic(l, std::forward<Events>(events)...)
49 Вызывает l.wait()
```

<a id="sym-1627835"></a>

## boost::compute::wait_guard::wait_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/wait_guard.hpp, строка 44 · function

```
boost::compute::wait_guard::wait_guard(const Waitable & waitable)
```

AST · строки 44–47

```
45 Инициализирует — : m_waitable(waitable)
46 Пустое тело функции.
```

<a id="sym-1627836"></a>

## boost::compute::wait_guard::~wait_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/async/wait_guard.hpp, строка 51 · function

```
boost::compute::wait_guard::~wait_guard()
```

Передаёт управление m_waitable.wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает m_waitable.wait()
```

<a id="sym-1627837"></a>

## boost::compute::buffer::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 58 · function

```
boost::compute::buffer::buffer()
```

AST · строки 58–61

```
59 Инициализирует — : memory_object()
60 Пустое тело функции.
```

<a id="sym-1627838"></a>

## boost::compute::buffer::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 65 · function

```
boost::compute::buffer::buffer(cl_mem mem,bool retain=true)
```

AST · строки 65–68

```
66 Инициализирует — : memory_object(mem, retain)
67 Пустое тело функции.
```

<a id="sym-1627839"></a>

## boost::compute::buffer::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 74 · function

```
boost::compute::buffer::buffer(const context & context,size_t size,cl_mem_flags flags=read_write,void * host_ptr=0)
```

AST · строки 74–88

```
79 Объявляет — cl_int error = 0;
80 Записывает в m_mem значение clCreateBuffer(context, flags, (std::max)(size, size_t(1)), host_ptr, &error)
85 Если (!m_mem)
86   Вызывает BOOST_THROW_EXCEPTION(opencl_error(error))
```

<a id="sym-1627840"></a>

## boost::compute::buffer::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 91 · function

```
boost::compute::buffer::buffer(const buffer & other)
```

AST · строки 91–94

```
92 Инициализирует — : memory_object(other)
93 Пустое тело функции.
```

<a id="sym-1627841"></a>

## boost::compute::buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 97 · function

```
buffer & boost::compute::buffer::operator =(const buffer & other)
```

Границы Ctags · строки 97–104

```
99 Если (this != &other)
100   Вызывает memory_object::operator=(other)
103 Возвращает *this
```

<a id="sym-1627842"></a>

## boost::compute::buffer::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 108 · function

```
boost::compute::buffer::buffer(buffer && other)
```

AST · строки 108–111

```
109 Инициализирует — : memory_object(std::move(other))
110 Пустое тело функции.
```

<a id="sym-1627843"></a>

## boost::compute::buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 114 · function

```
buffer & boost::compute::buffer::operator =(buffer && other)
```

Границы Ctags · строки 114–119

```
116 Вызывает memory_object::operator=(std::move(other))
118 Возвращает *this
```

<a id="sym-1627844"></a>

## boost::compute::buffer::~buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 123 · function

```
boost::compute::buffer::~buffer()
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-1627845"></a>

## boost::compute::buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 128 · function

```
size_t boost::compute::buffer::size() const
```

Возвращает результат get_memory_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает get_memory_size()
```

<a id="sym-1627846"></a>

## boost::compute::buffer::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 134 · function

```
size_t boost::compute::buffer::max_size() const
```

AST · строки 134–137

```
136 Возвращает get_context().get_device().max_memory_alloc_size()
```

<a id="sym-1627847"></a>

## boost::compute::buffer::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 143 · function

```
T boost::compute::buffer::get_info(cl_mem_info info) const
```

AST · строки 143–146

```
145 Возвращает get_memory_info<T>(info)
```

<a id="sym-1627848"></a>

## boost::compute::buffer::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 151 · prototype

```
detail::get_object_info_type<buffer,Enum>::type boost::compute::buffer::get_info() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1627849"></a>

## boost::compute::buffer::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 155 · prototype

```
buffer boost::compute::buffer::clone(command_queue & queue) const
```

[Разбор связанной реализации](symbols-1628.md#sym-1627948)

Комментарий исходника

```
Creates a new buffer with a copy of the data in \c *this. Uses
\p queue to perform the copy.
```

<a id="sym-1627850"></a>

## boost::compute::buffer::create_subbuffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 167 · function

```
buffer boost::compute::buffer::create_subbuffer(cl_mem_flags flags,size_t origin,size_t size)
```

AST · строки 167–189

```
170 Вызывает BOOST_ASSERT(origin + size <= this->size())
171 Вызывает BOOST_ASSERT(origin % (get_context(). get_device(). get_info<CL_DEVICE_MEM_BASE_ADDR_ALIGN>() / 8) == 0)
174 Объявляет — cl_int error = 0;
176 Объявляет — cl_buffer_region region = { origin, size };
178 Объявляет — cl_mem mem = clCreateSubBuffer(m_mem, flags, CL_BUFFER_CREATE_TYPE_REGION, &region, &error);
184 Если (!mem)
185   Вызывает BOOST_THROW_EXCEPTION(opencl_error(error))
188 Возвращает buffer(mem, false)
```

<a id="sym-1627851"></a>

## boost::compute::detail::set_kernel_arg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/buffer.hpp, строка 217 · function

```
void boost::compute::detail::set_kernel_arg::operator ()(kernel & kernel_,size_t index,const buffer & buffer_)
```

AST · строки 217–220

```
219 Вызывает kernel_.set_arg(index, buffer_.get())
```

<a id="sym-1627852"></a>

## boost::compute::detail::invoked_closure::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 43 · prototype

```
boost::compute::detail::invoked_closure::BOOST_STATIC_CONSTANT(size_t,arity=boost::tuples::length<ArgTuple>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1627853"></a>

## boost::compute::detail::invoked_closure::invoked_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 47 · function

```
boost::compute::detail::invoked_closure::invoked_closure(const std::string & name,const std::string & source,const std::map<std::string,std::string> & definitions,const ArgTuple & args,const CaptureTuple & capture)
```

AST · строки 47–58

```
52 Инициализирует — : m_name(name), m_source(source), m_definitions(definitions), m_args(args), m_capture(capture)
57 Пустое тело функции.
```

<a id="sym-1627854"></a>

## boost::compute::detail::invoked_closure::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 60 · function

```
std::string boost::compute::detail::invoked_closure::name() const
```

AST · строки 60–63

```
62 Возвращает m_name
```

<a id="sym-1627855"></a>

## boost::compute::detail::invoked_closure::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 65 · function

```
std::string boost::compute::detail::invoked_closure::source() const
```

AST · строки 65–68

```
67 Возвращает m_source
```

<a id="sym-1627856"></a>

## boost::compute::detail::invoked_closure::definitions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 70 · function

```
const std::map<std::string,std::string> & boost::compute::detail::invoked_closure::definitions() const
```

Границы Ctags · строки 70–73

```
72 Возвращает m_definitions
```

<a id="sym-1627857"></a>

## boost::compute::detail::invoked_closure::args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 75 · function

```
const ArgTuple & boost::compute::detail::invoked_closure::args() const
```

Границы Ctags · строки 75–78

```
77 Возвращает m_args
```

<a id="sym-1627858"></a>

## boost::compute::detail::invoked_closure::capture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 80 · function

```
const CaptureTuple & boost::compute::detail::invoked_closure::capture() const
```

Границы Ctags · строки 80–83

```
82 Возвращает m_capture
```

<a id="sym-1627859"></a>

## boost::compute::closure::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 103 · prototype

```
boost::compute::closure::BOOST_STATIC_CONSTANT(size_t,arity=boost::function_traits<Signature>::arity)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1627860"></a>

## boost::compute::closure::closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 107 · function

```
boost::compute::closure::closure(const std::string & name,const CaptureTuple & capture,const std::string & source)
```

AST · строки 107–114

```
110 Инициализирует — : m_name(name), m_source(source), m_capture(capture)
113 Пустое тело функции.
```

<a id="sym-1627861"></a>

## boost::compute::closure::~closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 116 · function

```
boost::compute::closure::~closure()
```

AST · строки 116–118

```
117 Пустое тело функции.
```

<a id="sym-1627862"></a>

## boost::compute::closure::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 120 · function

```
std::string boost::compute::closure::name() const
```

AST · строки 120–123

```
122 Возвращает m_name
```

<a id="sym-1627863"></a>

## boost::compute::closure::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 126 · function

```
std::string boost::compute::closure::source() const
```

AST · строки 126–129

```
128 Возвращает m_source
```

<a id="sym-1627864"></a>

## boost::compute::closure::define

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 132 · function

```
void boost::compute::closure::define(std::string name,std::string value=std::string ())
```

AST · строки 132–135

```
134 Записывает в m_definitions[name] значение value
```

<a id="sym-1627865"></a>

## boost::compute::closure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 139 · function

```
detail::invoked_closure<result_type,boost::tuple<>,CaptureTuple> boost::compute::closure::operator ()() const
```

AST · строки 139–149

```
141 Вызывает BOOST_STATIC_ASSERT_MSG( arity == 0, "Non-nullary closure function invoked with zero arguments" )
146 Возвращает detail::invoked_closure<result_type, boost::tuple<>, CaptureTuple>( m_name, m_source, m_definitions, boost::make_tuple(), m_capture )
```

<a id="sym-1627866"></a>

## boost::compute::closure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 154 · function

```
detail::invoked_closure<result_type,boost::tuple<Arg1>,CaptureTuple> boost::compute::closure::operator ()(const Arg1 & arg1) const
```

AST · строки 154–164

```
156 Вызывает BOOST_STATIC_ASSERT_MSG( arity == 1, "Non-unary closure function invoked with one argument" )
161 Возвращает detail::invoked_closure<result_type, boost::tuple<Arg1>, CaptureTuple>( m_name, m_source, m_definitions, boost::make_tuple(arg1), m_capture )
```

<a id="sym-1627867"></a>

## boost::compute::closure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 169 · function

```
detail::invoked_closure<result_type,boost::tuple<Arg1,Arg2>,CaptureTuple> boost::compute::closure::operator ()(const Arg1 & arg1,const Arg2 & arg2) const
```

AST · строки 169–179

```
171 Вызывает BOOST_STATIC_ASSERT_MSG( arity == 2, "Non-binary closure function invoked with two arguments" )
176 Возвращает detail::invoked_closure<result_type, boost::tuple<Arg1, Arg2>, CaptureTuple>( m_name, m_source, m_definitions, boost::make_tuple(arg1, arg2), m_capture )
```

<a id="sym-1627868"></a>

## boost::compute::closure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 184 · function

```
detail::invoked_closure<result_type,boost::tuple<Arg1,Arg2,Arg3>,CaptureTuple> boost::compute::closure::operator ()(const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3) const
```

AST · строки 184–194

```
186 Вызывает BOOST_STATIC_ASSERT_MSG( arity == 3, "Non-ternary closure function invoked with three arguments" )
191 Возвращает detail::invoked_closure<result_type, boost::tuple<Arg1, Arg2, Arg3>, CaptureTuple>( m_name, m_source, m_definitions, boost::make_tuple(arg1, arg2, arg3), m_capture )
```

<a id="sym-1627869"></a>

## boost::compute::detail::closure_signature_argument_inserter::closure_signature_argument_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 207 · function

```
boost::compute::detail::closure_signature_argument_inserter::closure_signature_argument_inserter(std::stringstream & s_,const char * capture_string,size_t last)
```

AST · строки 207–220

```
210 Инициализирует — : s(s_)
212 Записывает в n значение 0
213 Записывает в m_last значение last
215 Объявляет — size_t capture_string_length = std::strlen(capture_string);
216 Вызывает BOOST_ASSERT(capture_string[0] == '(' && capture_string[capture_string_length-1] == ')')
218 Объявляет — std::string capture_string_(capture_string + 1, capture_string_length - 2);
219 Вызывает boost::split(m_capture_names, capture_string_ , boost::is_any_of(","))
```

<a id="sym-1627870"></a>

## boost::compute::detail::closure_signature_argument_inserter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 223 · function

```
void boost::compute::detail::closure_signature_argument_inserter::operator ()(const T &) const
```

AST · строки 223–238

```
225 Вызывает BOOST_ASSERT(n < m_capture_names.size())
228 Объявляет — std::string variable_name = m_capture_names[n];
231 Вызывает boost::trim(variable_name)
233 Операция — s << capture_traits<T>::type_name() << " " << variable_name
234 Если (n+1 < m_last)
235   Операция — s << ", "
237 Операция — n++
```

<a id="sym-1627871"></a>

## boost::compute::detail::make_closure_declaration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 248 · function

```
std::string boost::compute::detail::make_closure_declaration(const char * name,const char * arguments,const CaptureTuple & capture_tuple,const char * capture_string)
```

AST · строки 248–279

```
253 Операция — typedef typename boost::function_traits<Signature>::result_type result_type;
255 Операция — typedef typename boost::function_types::parameter_types<Signature>::type parameter_types;
257 Операция — typedef typename mpl::size<parameter_types>::type arity_type;
260 Объявляет — std::stringstream s;
261 Операция — s << "inline " << type_name<result_type>() << " " << name
262 Операция — s << "("
265 Объявляет — signature_argument_inserter i(s, arguments, arity_type::value);
266 Вызывает mpl::for_each< typename mpl::transform<parameter_types, boost::add_pointer<mpl::_1> >::type>(i)
269 Операция — s << ", "
272 Объявляет — closure_signature_argument_inserter j( s, capture_string, boost::tuples::length<CaptureTuple>::value );
275 Вызывает fusion::for_each(capture_tuple, j)
277 Операция — s << ")"
278 Возвращает s.str()
```

<a id="sym-1627872"></a>

## boost::compute::detail::make_closure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/closure.hpp, строка 285 · function

```
closure<Signature,CaptureTuple> boost::compute::detail::make_closure_impl(const char * name,const char * arguments,const CaptureTuple & capture,const char * capture_string,const std::string & source)
```

AST · строки 285–296

```
291 Объявляет — std::stringstream s;
292 Операция — s << make_closure_declaration<Signature>(name, arguments, capture, capture_string)
293 Операция — s << source
295 Возвращает closure<Signature, CaptureTuple>(name, capture, s.str())
```

<a id="sym-1627873"></a>

## boost::compute::detail::nullary_native_kernel_trampoline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 41 · function

```
void BOOST_COMPUTE_CL_CALLBACK boost::compute::detail::nullary_native_kernel_trampoline(void * user_func_ptr)
```

AST · строки 41–46

```
43 Вызывает void (*user_func)()
44 Вызывает std::memcpy(&user_func, user_func_ptr, sizeof(user_func))
45 Вызывает user_func()
```

<a id="sym-1627874"></a>

## boost::compute::command_queue::command_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 108 · function

```
boost::compute::command_queue::command_queue()
```

AST · строки 108–111

```
109 Инициализирует — : m_queue(0)
110 Пустое тело функции.
```

<a id="sym-1627875"></a>

## boost::compute::command_queue::command_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 113 · function

```
boost::compute::command_queue::command_queue(cl_command_queue queue,bool retain=true)
```

AST · строки 113–119

```
114 Инициализирует — : m_queue(queue)
116 Если (m_queue && retain)
117   Вызывает clRetainCommandQueue(m_queue)
```

<a id="sym-1627876"></a>

## boost::compute::command_queue::command_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 125 · function

```
boost::compute::command_queue::command_queue(const context & context,const device & device,cl_command_queue_properties properties=0)
```

AST с фрагментами · строки 125–162

```
129 Вызывает BOOST_ASSERT(device.id() != 0)
131 Объявляет — cl_int error = 0;
133 Ветка препроцессора — #ifdef BOOST_COMPUTE_CL_VERSION_2_0
134   Если (device.check_version(2, 0))
135     Объявляет — std::vector<cl_queue_properties> queue_properties;
136     Если (properties)
137       Вызывает queue_properties.push_back(CL_QUEUE_PROPERTIES)
138       Вызывает queue_properties.push_back(cl_queue_properties(properties))
139       Вызывает queue_properties.push_back(cl_queue_properties(0))
142     Объявляет — const cl_queue_properties *queue_properties_ptr = queue_properties.empty() ? 0 : &queue_properties[0];
145     Записывает в m_queue значение clCreateCommandQueueWithProperties( context, device.id(), queue_properties_ptr, &error )
148   Фрагмент с неоднозначным синтаксисом — else
152 Вызывает BOOST_COMPUTE_DISABLE_DEPRECATED_DECLARATIONS()
153 Записывает в m_queue значение clCreateCommandQueue( context, device.id(), properties, &error )
156 Вызывает BOOST_COMPUTE_ENABLE_DEPRECATED_DECLARATIONS()
159 Если (!m_queue)
160   Вызывает BOOST_THROW_EXCEPTION(opencl_error(error))
```

<a id="sym-1627877"></a>

## boost::compute::command_queue::command_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 165 · function

```
boost::compute::command_queue::command_queue(const command_queue & other)
```

AST · строки 165–171

```
166 Инициализирует — : m_queue(other.m_queue)
168 Если (m_queue)
169   Вызывает clRetainCommandQueue(m_queue)
```

<a id="sym-1627878"></a>

## boost::compute::command_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 174 · function

```
command_queue & boost::compute::command_queue::operator =(const command_queue & other)
```

Границы Ctags · строки 174–189

```
176 Если (this != &other)
177   Если (m_queue)
178     Вызывает clReleaseCommandQueue(m_queue)
181   Записывает в m_queue значение other.m_queue
183   Если (m_queue)
184     Вызывает clRetainCommandQueue(m_queue)
188 Возвращает *this
```

<a id="sym-1627879"></a>

## boost::compute::command_queue::command_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 193 · function

```
boost::compute::command_queue::command_queue(command_queue && other)
```

AST · строки 193–197

```
194 Инициализирует — : m_queue(other.m_queue)
196 Записывает в other.m_queue значение 0
```

<a id="sym-1627880"></a>

## boost::compute::command_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 200 · function

```
command_queue & boost::compute::command_queue::operator =(command_queue && other)
```

Границы Ctags · строки 200–210

```
202 Если (m_queue)
203   Вызывает clReleaseCommandQueue(m_queue)
206 Записывает в m_queue значение other.m_queue
207 Записывает в other.m_queue значение 0
209 Возвращает *this
```

<a id="sym-1627881"></a>

## boost::compute::command_queue::~command_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 216 · function

```
boost::compute::command_queue::~command_queue()
```

AST · строки 216–223

```
218 Если (m_queue)
219   Вызывает BOOST_COMPUTE_ASSERT_CL_SUCCESS( clReleaseCommandQueue(m_queue) )
```

<a id="sym-1627882"></a>

## boost::compute::command_queue::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 226 · function

```
cl_command_queue & boost::compute::command_queue::get() const
```

Границы Ctags · строки 226–229

```
228 Возвращает const_cast<cl_command_queue &>(m_queue)
```

<a id="sym-1627883"></a>

## boost::compute::command_queue::get_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 232 · function

```
device boost::compute::command_queue::get_device() const
```

AST · строки 232–235

```
234 Возвращает device(get_info<cl_device_id>(CL_QUEUE_DEVICE))
```

<a id="sym-1627884"></a>

## boost::compute::command_queue::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 238 · function

```
context boost::compute::command_queue::get_context() const
```

AST · строки 238–241

```
240 Возвращает context(get_info<cl_context>(CL_QUEUE_CONTEXT))
```

<a id="sym-1627885"></a>

## boost::compute::command_queue::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 247 · function

```
T boost::compute::command_queue::get_info(cl_command_queue_info info) const
```

AST · строки 247–250

```
249 Возвращает detail::get_object_info<T>(clGetCommandQueueInfo, m_queue, info)
```

<a id="sym-1627886"></a>

## boost::compute::command_queue::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 255 · prototype

```
detail::get_object_info_type<command_queue,Enum>::type boost::compute::command_queue::get_info() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1627887"></a>

## boost::compute::command_queue::get_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 258 · function

```
cl_command_queue_properties boost::compute::command_queue::get_properties() const
```

AST · строки 258–261

```
260 Возвращает get_info<cl_command_queue_properties>(CL_QUEUE_PROPERTIES)
```

<a id="sym-1627888"></a>

## boost::compute::command_queue::get_default_device_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 267 · function

```
command_queue boost::compute::command_queue::get_default_device_queue() const
```

AST · строки 267–270

```
269 Возвращает command_queue(get_info<cl_command_queue>(CL_QUEUE_DEVICE_DEFAULT))
```

<a id="sym-1627889"></a>

## boost::compute::command_queue::set_as_default_device_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 279 · function

```
void boost::compute::command_queue::set_as_default_device_queue() const
```

AST · строки 279–289

```
281 Объявляет — cl_int ret = clSetDefaultDeviceCommandQueue( this->get_context().get(), this->get_device().get(), m_queue );
286 Если (ret != CL_SUCCESS)
287   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
```

<a id="sym-1627890"></a>

## boost::compute::command_queue::enqueue_read_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 297 · function

```
event boost::compute::command_queue::enqueue_read_buffer(const buffer & buffer,size_t offset,size_t size,void * host_ptr,const wait_list & events=wait_list ())
```

AST · строки 297–327

```
303 Вызывает BOOST_ASSERT(m_queue != 0)
304 Вызывает BOOST_ASSERT(size <= buffer.size())
305 Вызывает BOOST_ASSERT(buffer.get_context() == this->get_context())
306 Вызывает BOOST_ASSERT(host_ptr != 0)
308 Объявляет — event event_;
310 Объявляет — cl_int ret = clEnqueueReadBuffer( m_queue, buffer.get(), CL_TRUE, offset, size, host_ptr, events.size(), events.get_event_ptr(), &event_.get() );
322 Если (ret != CL_SUCCESS)
323   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
326 Возвращает event_
```

<a id="sym-1627891"></a>

## boost::compute::command_queue::enqueue_read_buffer_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 335 · function

```
event boost::compute::command_queue::enqueue_read_buffer_async(const buffer & buffer,size_t offset,size_t size,void * host_ptr,const wait_list & events=wait_list ())
```

AST · строки 335–365

```
341 Вызывает BOOST_ASSERT(m_queue != 0)
342 Вызывает BOOST_ASSERT(size <= buffer.size())
343 Вызывает BOOST_ASSERT(buffer.get_context() == this->get_context())
344 Вызывает BOOST_ASSERT(host_ptr != 0)
346 Объявляет — event event_;
348 Объявляет — cl_int ret = clEnqueueReadBuffer( m_queue, buffer.get(), CL_FALSE, offset, size, host_ptr, events.size(), events.get_event_ptr(), &event_.get() );
360 Если (ret != CL_SUCCESS)
361   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
364 Возвращает event_
```

<a id="sym-1627892"></a>

## boost::compute::command_queue::enqueue_read_buffer_rect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 374 · function

```
event boost::compute::command_queue::enqueue_read_buffer_rect(const buffer & buffer,const size_t buffer_origin[3],const size_t host_origin[3],const size_t region[3],size_t buffer_row_pitch,size_t buffer_slice_pitch,size_t host_row_pitch,size_t host_slice_pitch,void * host_ptr,const wait_list & events=wait_list ())
```

AST · строки 374–413

```
385 Вызывает BOOST_ASSERT(m_queue != 0)
386 Вызывает BOOST_ASSERT(buffer.get_context() == this->get_context())
387 Вызывает BOOST_ASSERT(host_ptr != 0)
389 Объявляет — event event_;
391 Объявляет — cl_int ret = clEnqueueReadBufferRect( m_queue, buffer.get(), CL_TRUE, buffer_origin, host_origin, region, buffer_row_pitch, buffer_slice_pitch, host_row_pitch, host_slice_pitch, host_ptr, events.size(), events.get_event_ptr(), &event_.get() );
408 Если (ret != CL_SUCCESS)
409   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
412 Возвращает event_
```

<a id="sym-1627893"></a>

## boost::compute::command_queue::enqueue_read_buffer_rect_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 421 · function

```
event boost::compute::command_queue::enqueue_read_buffer_rect_async(const buffer & buffer,const size_t buffer_origin[3],const size_t host_origin[3],const size_t region[3],size_t buffer_row_pitch,size_t buffer_slice_pitch,size_t host_row_pitch,size_t host_slice_pitch,void * host_ptr,const wait_list & events=wait_list ())
```

AST · строки 421–460

```
432 Вызывает BOOST_ASSERT(m_queue != 0)
433 Вызывает BOOST_ASSERT(buffer.get_context() == this->get_context())
434 Вызывает BOOST_ASSERT(host_ptr != 0)
436 Объявляет — event event_;
438 Объявляет — cl_int ret = clEnqueueReadBufferRect( m_queue, buffer.get(), CL_FALSE, buffer_origin, host_origin, region, buffer_row_pitch, buffer_slice_pitch, host_row_pitch, host_slice_pitch, host_ptr, events.size(), events.get_event_ptr(), &event_.get() );
455 Если (ret != CL_SUCCESS)
456   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
459 Возвращает event_
```

<a id="sym-1627894"></a>

## boost::compute::command_queue::enqueue_write_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 468 · function

```
event boost::compute::command_queue::enqueue_write_buffer(const buffer & buffer,size_t offset,size_t size,const void * host_ptr,const wait_list & events=wait_list ())
```

AST · строки 468–498

```
474 Вызывает BOOST_ASSERT(m_queue != 0)
475 Вызывает BOOST_ASSERT(size <= buffer.size())
476 Вызывает BOOST_ASSERT(buffer.get_context() == this->get_context())
477 Вызывает BOOST_ASSERT(host_ptr != 0)
479 Объявляет — event event_;
481 Объявляет — cl_int ret = clEnqueueWriteBuffer( m_queue, buffer.get(), CL_TRUE, offset, size, host_ptr, events.size(), events.get_event_ptr(), &event_.get() );
493 Если (ret != CL_SUCCESS)
494   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
497 Возвращает event_
```

<a id="sym-1627895"></a>

## boost::compute::command_queue::enqueue_write_buffer_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 506 · function

```
event boost::compute::command_queue::enqueue_write_buffer_async(const buffer & buffer,size_t offset,size_t size,const void * host_ptr,const wait_list & events=wait_list ())
```

AST · строки 506–536

```
512 Вызывает BOOST_ASSERT(m_queue != 0)
513 Вызывает BOOST_ASSERT(size <= buffer.size())
514 Вызывает BOOST_ASSERT(buffer.get_context() == this->get_context())
515 Вызывает BOOST_ASSERT(host_ptr != 0)
517 Объявляет — event event_;
519 Объявляет — cl_int ret = clEnqueueWriteBuffer( m_queue, buffer.get(), CL_FALSE, offset, size, host_ptr, events.size(), events.get_event_ptr(), &event_.get() );
531 Если (ret != CL_SUCCESS)
532   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
535 Возвращает event_
```

<a id="sym-1627896"></a>

## boost::compute::command_queue::enqueue_write_buffer_rect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 545 · function

```
event boost::compute::command_queue::enqueue_write_buffer_rect(const buffer & buffer,const size_t buffer_origin[3],const size_t host_origin[3],const size_t region[3],size_t buffer_row_pitch,size_t buffer_slice_pitch,size_t host_row_pitch,size_t host_slice_pitch,void * host_ptr,const wait_list & events=wait_list ())
```

AST · строки 545–584

```
556 Вызывает BOOST_ASSERT(m_queue != 0)
557 Вызывает BOOST_ASSERT(buffer.get_context() == this->get_context())
558 Вызывает BOOST_ASSERT(host_ptr != 0)
560 Объявляет — event event_;
562 Объявляет — cl_int ret = clEnqueueWriteBufferRect( m_queue, buffer.get(), CL_TRUE, buffer_origin, host_origin, region, buffer_row_pitch, buffer_slice_pitch, host_row_pitch, host_slice_pitch, host_ptr, events.size(), events.get_event_ptr(), &event_.get() );
579 Если (ret != CL_SUCCESS)
580   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
583 Возвращает event_
```

<a id="sym-1627897"></a>

## boost::compute::command_queue::enqueue_write_buffer_rect_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 592 · function

```
event boost::compute::command_queue::enqueue_write_buffer_rect_async(const buffer & buffer,const size_t buffer_origin[3],const size_t host_origin[3],const size_t region[3],size_t buffer_row_pitch,size_t buffer_slice_pitch,size_t host_row_pitch,size_t host_slice_pitch,void * host_ptr,const wait_list & events=wait_list ())
```

AST · строки 592–631

```
603 Вызывает BOOST_ASSERT(m_queue != 0)
604 Вызывает BOOST_ASSERT(buffer.get_context() == this->get_context())
605 Вызывает BOOST_ASSERT(host_ptr != 0)
607 Объявляет — event event_;
609 Объявляет — cl_int ret = clEnqueueWriteBufferRect( m_queue, buffer.get(), CL_FALSE, buffer_origin, host_origin, region, buffer_row_pitch, buffer_slice_pitch, host_row_pitch, host_slice_pitch, host_ptr, events.size(), events.get_event_ptr(), &event_.get() );
626 Если (ret != CL_SUCCESS)
627   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
630 Возвращает event_
```

<a id="sym-1627898"></a>

## boost::compute::command_queue::enqueue_copy_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 640 · function

```
event boost::compute::command_queue::enqueue_copy_buffer(const buffer & src_buffer,const buffer & dst_buffer,size_t src_offset,size_t dst_offset,size_t size,const wait_list & events=wait_list ())
```

AST · строки 640–672

```
647 Вызывает BOOST_ASSERT(m_queue != 0)
648 Вызывает BOOST_ASSERT(src_offset + size <= src_buffer.size())
649 Вызывает BOOST_ASSERT(dst_offset + size <= dst_buffer.size())
650 Вызывает BOOST_ASSERT(src_buffer.get_context() == this->get_context())
651 Вызывает BOOST_ASSERT(dst_buffer.get_context() == this->get_context())
653 Объявляет — event event_;
655 Объявляет — cl_int ret = clEnqueueCopyBuffer( m_queue, src_buffer.get(), dst_buffer.get(), src_offset, dst_offset, size, events.size(), events.get_event_ptr(), &event_.get() );
667 Если (ret != CL_SUCCESS)
668   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
671 Возвращает event_
```

<a id="sym-1627899"></a>

## boost::compute::command_queue::enqueue_copy_buffer_rect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 681 · function

```
event boost::compute::command_queue::enqueue_copy_buffer_rect(const buffer & src_buffer,const buffer & dst_buffer,const size_t src_origin[3],const size_t dst_origin[3],const size_t region[3],size_t buffer_row_pitch,size_t buffer_slice_pitch,size_t host_row_pitch,size_t host_slice_pitch,const wait_list & events=wait_list ())
```

AST · строки 681–719

```
692 Вызывает BOOST_ASSERT(m_queue != 0)
693 Вызывает BOOST_ASSERT(src_buffer.get_context() == this->get_context())
694 Вызывает BOOST_ASSERT(dst_buffer.get_context() == this->get_context())
696 Объявляет — event event_;
698 Объявляет — cl_int ret = clEnqueueCopyBufferRect( m_queue, src_buffer.get(), dst_buffer.get(), src_origin, dst_origin, region, buffer_row_pitch, buffer_slice_pitch, host_row_pitch, host_slice_pitch, events.size(), events.get_event_ptr(), &event_.get() );
714 Если (ret != CL_SUCCESS)
715   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
718 Возвращает event_
```

<a id="sym-1627900"></a>

## boost::compute::command_queue::enqueue_fill_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 730 · function

```
event boost::compute::command_queue::enqueue_fill_buffer(const buffer & buffer,const void * pattern,size_t pattern_size,size_t offset,size_t size,const wait_list & events=wait_list ())
```

AST · строки 730–760

```
737 Вызывает BOOST_ASSERT(m_queue != 0)
738 Вызывает BOOST_ASSERT(offset + size <= buffer.size())
739 Вызывает BOOST_ASSERT(buffer.get_context() == this->get_context())
741 Объявляет — event event_;
743 Объявляет — cl_int ret = clEnqueueFillBuffer( m_queue, buffer.get(), pattern, pattern_size, offset, size, events.size(), events.get_event_ptr(), &event_.get() );
755 Если (ret != CL_SUCCESS)
756   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
759 Возвращает event_
```

<a id="sym-1627901"></a>

## boost::compute::command_queue::enqueue_map_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 768 · function

```
void * boost::compute::command_queue::enqueue_map_buffer(const buffer & buffer,cl_map_flags flags,size_t offset,size_t size,event & map_buffer_event,const wait_list & events=wait_list ())
```

AST · строки 768–798

```
775 Вызывает BOOST_ASSERT(m_queue != 0)
776 Вызывает BOOST_ASSERT(offset + size <= buffer.size())
777 Вызывает BOOST_ASSERT(buffer.get_context() == this->get_context())
779 Объявляет — cl_int ret = 0;
780 Объявляет — void *pointer = clEnqueueMapBuffer( m_queue, buffer.get(), CL_TRUE, flags, offset, size, events.size(), events.get_event_ptr(), &map_buffer_event.get(), &ret );
793 Если (ret != CL_SUCCESS)
794   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
797 Возвращает pointer
```

<a id="sym-1627902"></a>

## boost::compute::command_queue::enqueue_map_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 801 · function

```
void * boost::compute::command_queue::enqueue_map_buffer(const buffer & buffer,cl_map_flags flags,size_t offset,size_t size,const wait_list & events=wait_list ())
```

AST · строки 801–809

```
807 Объявляет — event event_;
808 Возвращает enqueue_map_buffer(buffer, flags, offset, size, event_, events)
```

<a id="sym-1627903"></a>

## boost::compute::command_queue::enqueue_map_buffer_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 819 · function

```
void * boost::compute::command_queue::enqueue_map_buffer_async(const buffer & buffer,cl_map_flags flags,size_t offset,size_t size,event & map_buffer_event,const wait_list & events=wait_list ())
```

AST · строки 819–849

```
826 Вызывает BOOST_ASSERT(m_queue != 0)
827 Вызывает BOOST_ASSERT(offset + size <= buffer.size())
828 Вызывает BOOST_ASSERT(buffer.get_context() == this->get_context())
830 Объявляет — cl_int ret = 0;
831 Объявляет — void *pointer = clEnqueueMapBuffer( m_queue, buffer.get(), CL_FALSE, flags, offset, size, events.size(), events.get_event_ptr(), &map_buffer_event.get(), &ret );
844 Если (ret != CL_SUCCESS)
845   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
848 Возвращает pointer
```

<a id="sym-1627904"></a>

## boost::compute::command_queue::enqueue_unmap_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 854 · function

```
event boost::compute::command_queue::enqueue_unmap_buffer(const buffer & buffer,void * mapped_ptr,const wait_list & events=wait_list ())
```

AST · строки 854–861

```
858 Вызывает BOOST_ASSERT(buffer.get_context() == this->get_context())
860 Возвращает enqueue_unmap_mem_object(buffer.get(), mapped_ptr, events)
```

<a id="sym-1627905"></a>

## boost::compute::command_queue::enqueue_unmap_mem_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 866 · function

```
event boost::compute::command_queue::enqueue_unmap_mem_object(cl_mem mem,void * mapped_ptr,const wait_list & events=wait_list ())
```

AST · строки 866–888

```
870 Вызывает BOOST_ASSERT(m_queue != 0)
872 Объявляет — event event_;
874 Объявляет — cl_int ret = clEnqueueUnmapMemObject( m_queue, mem, mapped_ptr, events.size(), events.get_event_ptr(), &event_.get() );
883 Если (ret != CL_SUCCESS)
884   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
887 Возвращает event_
```

<a id="sym-1627906"></a>

## boost::compute::command_queue::enqueue_read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 893 · function

```
event boost::compute::command_queue::enqueue_read_image(const image_object & image,const size_t * origin,const size_t * region,size_t row_pitch,size_t slice_pitch,void * host_ptr,const wait_list & events=wait_list ())
```

AST · строки 893–924

```
901 Вызывает BOOST_ASSERT(m_queue != 0)
903 Объявляет — event event_;
905 Объявляет — cl_int ret = clEnqueueReadImage( m_queue, image.get(), CL_TRUE, origin, region, row_pitch, slice_pitch, host_ptr, events.size(), events.get_event_ptr(), &event_.get() );
919 Если (ret != CL_SUCCESS)
920   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
923 Возвращает event_
```

<a id="sym-1627907"></a>

## boost::compute::command_queue::enqueue_read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 928 · function

```
event boost::compute::command_queue::enqueue_read_image(const image_object & image,const extents<N> origin,const extents<N> region,void * host_ptr,size_t row_pitch=0,size_t slice_pitch=0,const wait_list & events=wait_list ())
```

AST · строки 928–947

```
936 Вызывает BOOST_ASSERT(image.get_context() == this->get_context())
938 Объявляет — size_t origin3[3] = { 0, 0, 0 };
939 Объявляет — size_t region3[3] = { 1, 1, 1 };
941 Вызывает std::copy(origin.data(), origin.data() + N, origin3)
942 Вызывает std::copy(region.data(), region.data() + N, region3)
944 Возвращает enqueue_read_image( image, origin3, region3, row_pitch, slice_pitch, host_ptr, events )
```

<a id="sym-1627908"></a>

## boost::compute::command_queue::enqueue_write_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 952 · function

```
event boost::compute::command_queue::enqueue_write_image(image_object & image,const size_t * origin,const size_t * region,const void * host_ptr,size_t input_row_pitch=0,size_t input_slice_pitch=0,const wait_list & events=wait_list ())
```

AST · строки 952–983

```
960 Вызывает BOOST_ASSERT(m_queue != 0)
962 Объявляет — event event_;
964 Объявляет — cl_int ret = clEnqueueWriteImage( m_queue, image.get(), CL_TRUE, origin, region, input_row_pitch, input_slice_pitch, host_ptr, events.size(), events.get_event_ptr(), &event_.get() );
978 Если (ret != CL_SUCCESS)
979   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
982 Возвращает event_
```

<a id="sym-1627909"></a>

## boost::compute::command_queue::enqueue_write_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 987 · function

```
event boost::compute::command_queue::enqueue_write_image(image_object & image,const extents<N> origin,const extents<N> region,const void * host_ptr,const size_t input_row_pitch=0,const size_t input_slice_pitch=0,const wait_list & events=wait_list ())
```

AST · строки 987–1006

```
995 Вызывает BOOST_ASSERT(image.get_context() == this->get_context())
997 Объявляет — size_t origin3[3] = { 0, 0, 0 };
998 Объявляет — size_t region3[3] = { 1, 1, 1 };
1000 Вызывает std::copy(origin.data(), origin.data() + N, origin3)
1001 Вызывает std::copy(region.data(), region.data() + N, region3)
1003 Возвращает enqueue_write_image( image, origin3, region3, host_ptr, input_row_pitch, input_slice_pitch, events )
```

<a id="sym-1627910"></a>

## boost::compute::command_queue::enqueue_map_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1014 · function

```
void * boost::compute::command_queue::enqueue_map_image(const image_object & image,cl_map_flags flags,const size_t * origin,const size_t * region,size_t & output_row_pitch,size_t & output_slice_pitch,event & map_image_event,const wait_list & events=wait_list ())
```

AST · строки 1014–1047

```
1023 Вызывает BOOST_ASSERT(m_queue != 0)
1024 Вызывает BOOST_ASSERT(image.get_context() == this->get_context())
1026 Объявляет — cl_int ret = 0;
1027 Объявляет — void *pointer = clEnqueueMapImage( m_queue, image.get(), CL_TRUE, flags, origin, region, &output_row_pitch, &output_slice_pitch, events.size(), events.get_event_ptr(), &map_image_event.get(), &ret );
1042 Если (ret != CL_SUCCESS)
1043   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1046 Возвращает pointer
```

<a id="sym-1627911"></a>

## boost::compute::command_queue::enqueue_map_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1050 · function

```
void * boost::compute::command_queue::enqueue_map_image(const image_object & image,cl_map_flags flags,const size_t * origin,const size_t * region,size_t & output_row_pitch,size_t & output_slice_pitch,const wait_list & events=wait_list ())
```

AST · строки 1050–1063

```
1058 Объявляет — event event_;
1059 Возвращает enqueue_map_image( image, flags, origin, region, output_row_pitch, output_slice_pitch, event_, events )
```

<a id="sym-1627912"></a>

## boost::compute::command_queue::enqueue_map_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1067 · function

```
void * boost::compute::command_queue::enqueue_map_image(image_object & image,cl_map_flags flags,const extents<N> origin,const extents<N> region,size_t & output_row_pitch,size_t & output_slice_pitch,event & map_image_event,const wait_list & events=wait_list ())
```

AST · строки 1067–1088

```
1076 Вызывает BOOST_ASSERT(image.get_context() == this->get_context())
1078 Объявляет — size_t origin3[3] = { 0, 0, 0 };
1079 Объявляет — size_t region3[3] = { 1, 1, 1 };
1081 Вызывает std::copy(origin.data(), origin.data() + N, origin3)
1082 Вызывает std::copy(region.data(), region.data() + N, region3)
1084 Возвращает enqueue_map_image( image, flags, origin3, region3, output_row_pitch, output_slice_pitch, map_image_event, events )
```

<a id="sym-1627913"></a>

## boost::compute::command_queue::enqueue_map_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1092 · function

```
void * boost::compute::command_queue::enqueue_map_image(image_object & image,cl_map_flags flags,const extents<N> origin,const extents<N> region,size_t & output_row_pitch,size_t & output_slice_pitch,const wait_list & events=wait_list ())
```

AST · строки 1092–1105

```
1100 Объявляет — event event_;
1101 Возвращает enqueue_map_image( image, flags, origin, region, output_row_pitch, output_slice_pitch, event_, events )
```

<a id="sym-1627914"></a>

## boost::compute::command_queue::enqueue_map_image_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1115 · function

```
void * boost::compute::command_queue::enqueue_map_image_async(const image_object & image,cl_map_flags flags,const size_t * origin,const size_t * region,size_t & output_row_pitch,size_t & output_slice_pitch,event & map_image_event,const wait_list & events=wait_list ())
```

AST · строки 1115–1148

```
1124 Вызывает BOOST_ASSERT(m_queue != 0)
1125 Вызывает BOOST_ASSERT(image.get_context() == this->get_context())
1127 Объявляет — cl_int ret = 0;
1128 Объявляет — void *pointer = clEnqueueMapImage( m_queue, image.get(), CL_FALSE, flags, origin, region, &output_row_pitch, &output_slice_pitch, events.size(), events.get_event_ptr(), &map_image_event.get(), &ret );
1143 Если (ret != CL_SUCCESS)
1144   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1147 Возвращает pointer
```

<a id="sym-1627915"></a>

## boost::compute::command_queue::enqueue_map_image_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1152 · function

```
void * boost::compute::command_queue::enqueue_map_image_async(image_object & image,cl_map_flags flags,const extents<N> origin,const extents<N> region,size_t & output_row_pitch,size_t & output_slice_pitch,event & map_image_event,const wait_list & events=wait_list ())
```

AST · строки 1152–1173

```
1161 Вызывает BOOST_ASSERT(image.get_context() == this->get_context())
1163 Объявляет — size_t origin3[3] = { 0, 0, 0 };
1164 Объявляет — size_t region3[3] = { 1, 1, 1 };
1166 Вызывает std::copy(origin.data(), origin.data() + N, origin3)
1167 Вызывает std::copy(region.data(), region.data() + N, region3)
1169 Возвращает enqueue_map_image_async( image, flags, origin3, region3, output_row_pitch, output_slice_pitch, map_image_event, events )
```

<a id="sym-1627916"></a>

## boost::compute::command_queue::enqueue_unmap_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1178 · function

```
event boost::compute::command_queue::enqueue_unmap_image(const image_object & image,void * mapped_ptr,const wait_list & events=wait_list ())
```

AST · строки 1178–1185

```
1182 Вызывает BOOST_ASSERT(image.get_context() == this->get_context())
1184 Возвращает enqueue_unmap_mem_object(image.get(), mapped_ptr, events)
```

<a id="sym-1627917"></a>

## boost::compute::command_queue::enqueue_copy_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1190 · function

```
event boost::compute::command_queue::enqueue_copy_image(const image_object & src_image,image_object & dst_image,const size_t * src_origin,const size_t * dst_origin,const size_t * region,const wait_list & events=wait_list ())
```

AST · строки 1190–1218

```
1197 Вызывает BOOST_ASSERT(m_queue != 0)
1199 Объявляет — event event_;
1201 Объявляет — cl_int ret = clEnqueueCopyImage( m_queue, src_image.get(), dst_image.get(), src_origin, dst_origin, region, events.size(), events.get_event_ptr(), &event_.get() );
1213 Если (ret != CL_SUCCESS)
1214   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1217 Возвращает event_
```

<a id="sym-1627918"></a>

## boost::compute::command_queue::enqueue_copy_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1222 · function

```
event boost::compute::command_queue::enqueue_copy_image(const image_object & src_image,image_object & dst_image,const extents<N> src_origin,const extents<N> dst_origin,const extents<N> region,const wait_list & events=wait_list ())
```

AST · строки 1222–1245

```
1229 Вызывает BOOST_ASSERT(src_image.get_context() == this->get_context())
1230 Вызывает BOOST_ASSERT(dst_image.get_context() == this->get_context())
1231 Вызывает BOOST_ASSERT_MSG(src_image.format() == dst_image.format(), "Source and destination image formats must match.")
1234 Объявляет — size_t src_origin3[3] = { 0, 0, 0 };
1235 Объявляет — size_t dst_origin3[3] = { 0, 0, 0 };
1236 Объявляет — size_t region3[3] = { 1, 1, 1 };
1238 Вызывает std::copy(src_origin.data(), src_origin.data() + N, src_origin3)
1239 Вызывает std::copy(dst_origin.data(), dst_origin.data() + N, dst_origin3)
1240 Вызывает std::copy(region.data(), region.data() + N, region3)
1242 Возвращает enqueue_copy_image( src_image, dst_image, src_origin3, dst_origin3, region3, events )
```

<a id="sym-1627919"></a>

## boost::compute::command_queue::enqueue_copy_image_to_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1250 · function

```
event boost::compute::command_queue::enqueue_copy_image_to_buffer(const image_object & src_image,memory_object & dst_buffer,const size_t * src_origin,const size_t * region,size_t dst_offset,const wait_list & events=wait_list ())
```

AST · строки 1250–1278

```
1257 Вызывает BOOST_ASSERT(m_queue != 0)
1259 Объявляет — event event_;
1261 Объявляет — cl_int ret = clEnqueueCopyImageToBuffer( m_queue, src_image.get(), dst_buffer.get(), src_origin, region, dst_offset, events.size(), events.get_event_ptr(), &event_.get() );
1273 Если (ret != CL_SUCCESS)
1274   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1277 Возвращает event_
```

<a id="sym-1627920"></a>

## boost::compute::command_queue::enqueue_copy_buffer_to_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1283 · function

```
event boost::compute::command_queue::enqueue_copy_buffer_to_image(const memory_object & src_buffer,image_object & dst_image,size_t src_offset,const size_t * dst_origin,const size_t * region,const wait_list & events=wait_list ())
```

AST · строки 1283–1311

```
1290 Вызывает BOOST_ASSERT(m_queue != 0)
1292 Объявляет — event event_;
1294 Объявляет — cl_int ret = clEnqueueCopyBufferToImage( m_queue, src_buffer.get(), dst_image.get(), src_offset, dst_origin, region, events.size(), events.get_event_ptr(), &event_.get() );
1306 Если (ret != CL_SUCCESS)
1307   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1310 Возвращает event_
```

<a id="sym-1627921"></a>

## boost::compute::command_queue::enqueue_fill_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1319 · function

```
event boost::compute::command_queue::enqueue_fill_image(image_object & image,const void * fill_color,const size_t * origin,const size_t * region,const wait_list & events=wait_list ())
```

AST · строки 1319–1345

```
1325 Вызывает BOOST_ASSERT(m_queue != 0)
1327 Объявляет — event event_;
1329 Объявляет — cl_int ret = clEnqueueFillImage( m_queue, image.get(), fill_color, origin, region, events.size(), events.get_event_ptr(), &event_.get() );
1340 Если (ret != CL_SUCCESS)
1341   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1344 Возвращает event_
```

<a id="sym-1627922"></a>

## boost::compute::command_queue::enqueue_fill_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1349 · function

```
event boost::compute::command_queue::enqueue_fill_image(image_object & image,const void * fill_color,const extents<N> origin,const extents<N> region,const wait_list & events=wait_list ())
```

AST · строки 1349–1366

```
1355 Вызывает BOOST_ASSERT(image.get_context() == this->get_context())
1357 Объявляет — size_t origin3[3] = { 0, 0, 0 };
1358 Объявляет — size_t region3[3] = { 1, 1, 1 };
1360 Вызывает std::copy(origin.data(), origin.data() + N, origin3)
1361 Вызывает std::copy(region.data(), region.data() + N, region3)
1363 Возвращает enqueue_fill_image( image, fill_color, origin3, region3, events )
```

<a id="sym-1627923"></a>

## boost::compute::command_queue::enqueue_migrate_memory_objects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1373 · function

```
event boost::compute::command_queue::enqueue_migrate_memory_objects(uint_ num_mem_objects,const cl_mem * mem_objects,cl_mem_migration_flags flags,const wait_list & events=wait_list ())
```

AST · строки 1373–1397

```
1378 Вызывает BOOST_ASSERT(m_queue != 0)
1380 Объявляет — event event_;
1382 Объявляет — cl_int ret = clEnqueueMigrateMemObjects( m_queue, num_mem_objects, mem_objects, flags, events.size(), events.get_event_ptr(), &event_.get() );
1392 Если (ret != CL_SUCCESS)
1393   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1396 Возвращает event_
```

<a id="sym-1627924"></a>

## boost::compute::command_queue::enqueue_nd_range_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1403 · function

```
event boost::compute::command_queue::enqueue_nd_range_kernel(const kernel & kernel,size_t work_dim,const size_t * global_work_offset,const size_t * global_work_size,const size_t * local_work_size,const wait_list & events=wait_list ())
```

AST · строки 1403–1432

```
1410 Вызывает BOOST_ASSERT(m_queue != 0)
1411 Вызывает BOOST_ASSERT(kernel.get_context() == this->get_context())
1413 Объявляет — event event_;
1415 Объявляет — cl_int ret = clEnqueueNDRangeKernel( m_queue, kernel, static_cast<cl_uint>(work_dim), global_work_offset, global_work_size, local_work_size, events.size(), events.get_event_ptr(), &event_.get() );
1427 Если (ret != CL_SUCCESS)
1428   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1431 Возвращает event_
```

<a id="sym-1627925"></a>

## boost::compute::command_queue::enqueue_nd_range_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1436 · function

```
event boost::compute::command_queue::enqueue_nd_range_kernel(const kernel & kernel,const extents<N> & global_work_offset,const extents<N> & global_work_size,const extents<N> & local_work_size,const wait_list & events=wait_list ())
```

AST · строки 1436–1450

```
1442 Возвращает enqueue_nd_range_kernel( kernel, N, global_work_offset.data(), global_work_size.data(), local_work_size.data(), events )
```

<a id="sym-1627926"></a>

## boost::compute::command_queue::enqueue_1d_range_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1454 · function

```
event boost::compute::command_queue::enqueue_1d_range_kernel(const kernel & kernel,size_t global_work_offset,size_t global_work_size,size_t local_work_size,const wait_list & events=wait_list ())
```

Возвращает результат enqueue_nd_range_kernel с аргументами  kernel, 1, &global_work_offset, &global_work_size, local_work_size ? &local_work_size : 0, events . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1454–1468

```
1460 Возвращает enqueue_nd_range_kernel( kernel, 1, &global_work_offset, &global_work_size, local_work_size ? &local_work_size : 0, events )
```

<a id="sym-1627927"></a>

## boost::compute::command_queue::enqueue_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1473 · function

```
event boost::compute::command_queue::enqueue_task(const kernel & kernel,const wait_list & events=wait_list ())
```

AST · строки 1473–1499

```
1475 Вызывает BOOST_ASSERT(m_queue != 0)
1476 Вызывает BOOST_ASSERT(kernel.get_context() == this->get_context())
1478 Объявляет — event event_;
1482 Ветка препроцессора — #ifdef BOOST_COMPUTE_CL_VERSION_2_0
1483   Объявляет — size_t one = 1;
1484   Объявляет — cl_int ret = clEnqueueNDRangeKernel( m_queue, kernel, 1, 0, &one, &one, events.size(), events.get_event_ptr(), &event_.get() );
1488   Ветка препроцессора — #else
1489     Объявляет — cl_int ret = clEnqueueTask( m_queue, kernel, events.size(), events.get_event_ptr(), &event_.get() );
1494 Если (ret != CL_SUCCESS)
1495   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1498 Возвращает event_
```

<a id="sym-1627928"></a>

## boost::compute::command_queue::enqueue_native_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1502 · function

```
event boost::compute::command_queue::enqueue_native_kernel(void (BOOST_COMPUTE_CL_CALLBACK * user_func)(void *),void * args,size_t cb_args,uint_ num_mem_objects,const cl_mem * mem_list,const void ** args_mem_loc,const wait_list & events=wait_list ())
```

AST · строки 1502–1530

```
1510 Вызывает BOOST_ASSERT(m_queue != 0)
1512 Объявляет — event event_;
1513 Объявляет — cl_int ret = clEnqueueNativeKernel( m_queue, user_func, args, cb_args, num_mem_objects, mem_list, args_mem_loc, events.size(), events.get_event_ptr(), &event_.get() );
1525 Если (ret != CL_SUCCESS)
1526   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1529 Возвращает event_
```

<a id="sym-1627929"></a>

## boost::compute::command_queue::enqueue_native_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1534 · function

```
event boost::compute::command_queue::enqueue_native_kernel(void (BOOST_COMPUTE_CL_CALLBACK * user_func)(void),const wait_list & events=wait_list ())
```

AST · строки 1534–1546

```
1537 Возвращает enqueue_native_kernel( detail::nullary_native_kernel_trampoline, reinterpret_cast<void *>(&user_func), sizeof(user_func), 0, 0, 0, events )
```

<a id="sym-1627930"></a>

## boost::compute::command_queue::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1551 · function

```
void boost::compute::command_queue::flush()
```

AST · строки 1551–1559

```
1553 Вызывает BOOST_ASSERT(m_queue != 0)
1555 Объявляет — cl_int ret = clFlush(m_queue);
1556 Если (ret != CL_SUCCESS)
1557   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
```

<a id="sym-1627931"></a>

## boost::compute::command_queue::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1564 · function

```
void boost::compute::command_queue::finish()
```

AST · строки 1564–1572

```
1566 Вызывает BOOST_ASSERT(m_queue != 0)
1568 Объявляет — cl_int ret = clFinish(m_queue);
1569 Если (ret != CL_SUCCESS)
1570   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
```

<a id="sym-1627932"></a>

## boost::compute::command_queue::enqueue_barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1575 · function

```
void boost::compute::command_queue::enqueue_barrier()
```

AST с фрагментами · строки 1575–1595

```
1577 Вызывает BOOST_ASSERT(m_queue != 0)
1578 Объявляет — cl_int ret = CL_SUCCESS;
1580 Ветка препроцессора — #ifdef BOOST_COMPUTE_CL_VERSION_1_2
1581   Если (get_device().check_version(1, 2))
1582     Записывает в ret значение clEnqueueBarrierWithWaitList(m_queue, 0, 0, 0)
1583   Фрагмент с неоднозначным синтаксисом — else
1587 Вызывает BOOST_COMPUTE_DISABLE_DEPRECATED_DECLARATIONS()
1588 Записывает в ret значение clEnqueueBarrier(m_queue)
1589 Вызывает BOOST_COMPUTE_ENABLE_DEPRECATED_DECLARATIONS()
1592 Если (ret != CL_SUCCESS)
1593   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
```

<a id="sym-1627933"></a>

## boost::compute::command_queue::enqueue_barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1601 · function

```
event boost::compute::command_queue::enqueue_barrier(const wait_list & events)
```

AST · строки 1601–1617

```
1603 Вызывает BOOST_ASSERT(m_queue != 0)
1605 Объявляет — event event_;
1606 Объявляет — cl_int ret = CL_SUCCESS;
1608 Записывает в ret значение clEnqueueBarrierWithWaitList( m_queue, events.size(), events.get_event_ptr(), &event_.get() )
1612 Если (ret != CL_SUCCESS)
1613   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1616 Возвращает event_
```

<a id="sym-1627934"></a>

## boost::compute::command_queue::enqueue_marker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1622 · function

```
event boost::compute::command_queue::enqueue_marker()
```

AST с фрагментами · строки 1622–1644

```
1624 Объявляет — event event_;
1625 Объявляет — cl_int ret = CL_SUCCESS;
1627 Ветка препроцессора — #ifdef BOOST_COMPUTE_CL_VERSION_1_2
1628   Если (get_device().check_version(1, 2))
1629     Записывает в ret значение clEnqueueMarkerWithWaitList(m_queue, 0, 0, &event_.get())
1630   Фрагмент с неоднозначным синтаксисом — else
1634 Вызывает BOOST_COMPUTE_DISABLE_DEPRECATED_DECLARATIONS()
1635 Записывает в ret значение clEnqueueMarker(m_queue, &event_.get())
1636 Вызывает BOOST_COMPUTE_ENABLE_DEPRECATED_DECLARATIONS()
1639 Если (ret != CL_SUCCESS)
1640   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1643 Возвращает event_
```

<a id="sym-1627935"></a>

## boost::compute::command_queue::enqueue_marker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1651 · function

```
event boost::compute::command_queue::enqueue_marker(const wait_list & events)
```

AST · строки 1651–1664

```
1653 Объявляет — event event_;
1655 Объявляет — cl_int ret = clEnqueueMarkerWithWaitList( m_queue, events.size(), events.get_event_ptr(), &event_.get() );
1659 Если (ret != CL_SUCCESS)
1660   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1663 Возвращает event_
```

<a id="sym-1627936"></a>

## boost::compute::command_queue::enqueue_svm_memcpy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1674 · function

```
event boost::compute::command_queue::enqueue_svm_memcpy(void * dst_ptr,const void * src_ptr,size_t size,const wait_list & events=wait_list ())
```

AST · строки 1674–1697

```
1679 Объявляет — event event_;
1681 Объявляет — cl_int ret = clEnqueueSVMMemcpy( m_queue, CL_TRUE, dst_ptr, src_ptr, size, events.size(), events.get_event_ptr(), &event_.get() );
1692 Если (ret != CL_SUCCESS)
1693   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1696 Возвращает event_
```

<a id="sym-1627937"></a>

## boost::compute::command_queue::enqueue_svm_memcpy_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1705 · function

```
event boost::compute::command_queue::enqueue_svm_memcpy_async(void * dst_ptr,const void * src_ptr,size_t size,const wait_list & events=wait_list ())
```

AST · строки 1705–1728

```
1710 Объявляет — event event_;
1712 Объявляет — cl_int ret = clEnqueueSVMMemcpy( m_queue, CL_FALSE, dst_ptr, src_ptr, size, events.size(), events.get_event_ptr(), &event_.get() );
1723 Если (ret != CL_SUCCESS)
1724   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1727 Возвращает event_
```

<a id="sym-1627938"></a>

## boost::compute::command_queue::enqueue_svm_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1736 · function

```
event boost::compute::command_queue::enqueue_svm_fill(void * svm_ptr,const void * pattern,size_t pattern_size,size_t size,const wait_list & events=wait_list ())
```

AST · строки 1736–1761

```
1743 Объявляет — event event_;
1745 Объявляет — cl_int ret = clEnqueueSVMMemFill( m_queue, svm_ptr, pattern, pattern_size, size, events.size(), events.get_event_ptr(), &event_.get() );
1756 Если (ret != CL_SUCCESS)
1757   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1760 Возвращает event_
```

<a id="sym-1627939"></a>

## boost::compute::command_queue::enqueue_svm_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1770 · function

```
event boost::compute::command_queue::enqueue_svm_free(void * svm_ptr,const wait_list & events=wait_list ())
```

AST · строки 1770–1791

```
1773 Объявляет — event event_;
1775 Объявляет — cl_int ret = clEnqueueSVMFree( m_queue, 1, &svm_ptr, 0, 0, events.size(), events.get_event_ptr(), &event_.get() );
1786 Если (ret != CL_SUCCESS)
1787   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1790 Возвращает event_
```

<a id="sym-1627940"></a>

## boost::compute::command_queue::enqueue_svm_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1798 · function

```
event boost::compute::command_queue::enqueue_svm_map(void * svm_ptr,size_t size,cl_map_flags flags,const wait_list & events=wait_list ())
```

AST · строки 1798–1821

```
1803 Объявляет — event event_;
1805 Объявляет — cl_int ret = clEnqueueSVMMap( m_queue, CL_TRUE, flags, svm_ptr, size, events.size(), events.get_event_ptr(), &event_.get() );
1816 Если (ret != CL_SUCCESS)
1817   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1820 Возвращает event_
```

<a id="sym-1627941"></a>

## boost::compute::command_queue::enqueue_svm_unmap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1828 · function

```
event boost::compute::command_queue::enqueue_svm_unmap(void * svm_ptr,const wait_list & events=wait_list ())
```

AST · строки 1828–1846

```
1831 Объявляет — event event_;
1833 Объявляет — cl_int ret = clEnqueueSVMUnmap( m_queue, svm_ptr, events.size(), events.get_event_ptr(), &event_.get() );
1841 Если (ret != CL_SUCCESS)
1842   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1845 Возвращает event_
```

<a id="sym-1627942"></a>

## boost::compute::command_queue::enqueue_svm_migrate_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1861 · function

```
event boost::compute::command_queue::enqueue_svm_migrate_memory(const std::vector<const void * > & svm_ptrs,const std::vector<size_t> & sizes,const cl_mem_migration_flags flags=0,const wait_list & events=wait_list ())
```

AST · строки 1861–1885

```
1866 Вызывает BOOST_ASSERT(svm_ptrs.size() == sizes.size() || sizes.size() == 0)
1867 Объявляет — event event_;
1869 Объявляет — cl_int ret = clEnqueueSVMMigrateMem( m_queue, static_cast<cl_uint>(svm_ptrs.size()), const_cast<void const **>(&svm_ptrs[0]), sizes.size() > 0 ? &sizes[0] : NULL, flags, events.size(), events.get_event_ptr(), &event_.get() );
1880 Если (ret != CL_SUCCESS)
1881   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1884 Возвращает event_
```

<a id="sym-1627943"></a>

## boost::compute::command_queue::enqueue_svm_migrate_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1897 · function

```
event boost::compute::command_queue::enqueue_svm_migrate_memory(const void * svm_ptr,const size_t size=0,const cl_mem_migration_flags flags=0,const wait_list & events=wait_list ())
```

AST · строки 1897–1920

```
1902 Объявляет — event event_;
1904 Объявляет — cl_int ret = clEnqueueSVMMigrateMem( m_queue, cl_uint(1), &svm_ptr, &size, flags, events.size(), events.get_event_ptr(), &event_.get() );
1915 Если (ret != CL_SUCCESS)
1916   Вызывает BOOST_THROW_EXCEPTION(opencl_error(ret))
1919 Возвращает event_
```

<a id="sym-1627944"></a>

## boost::compute::command_queue::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1924 · function

```
bool boost::compute::command_queue::operator ==(const command_queue & other) const
```

Результат определяет оператор == для левого операнда m_queue и правого операнда other.m_queue.

AST · строки 1924–1927

```
1926 Возвращает m_queue == other.m_queue
```

<a id="sym-1627945"></a>

## boost::compute::command_queue::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1930 · function

```
bool boost::compute::command_queue::operator !=(const command_queue & other) const
```

Результат определяет оператор != для левого операнда m_queue и правого операнда other.m_queue.

AST · строки 1930–1933

```
1932 Возвращает m_queue != other.m_queue
```

<a id="sym-1627946"></a>

## boost::compute::command_queue::operator cl_command_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1936 · function

```
boost::compute::command_queue::operator cl_command_queue() const
```

Границы Ctags · строки 1936–1939

```
1938 Возвращает m_queue
```

<a id="sym-1627947"></a>

## boost::compute::command_queue::check_device_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1942 · function

```
bool boost::compute::command_queue::check_device_version(int major,int minor) const
```

AST · строки 1942–1945

```
1944 Возвращает get_device().check_version(major, minor)
```

<a id="sym-1627948"></a>

## boost::compute::buffer::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1951 · function

```
buffer boost::compute::buffer::clone(command_queue & queue) const
```

AST · строки 1951–1956

```
1953 Объявляет — buffer copy(get_context(), size(), get_memory_flags());
1954 Вызывает queue.enqueue_copy_buffer(*this, copy, 0, 0, size())
1955 Возвращает copy
```

<a id="sym-1627949"></a>

## boost::compute::image1d::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1958 · function

```
image1d boost::compute::image1d::clone(command_queue & queue) const
```

AST · строки 1958–1967

```
1960 Объявляет — image1d copy( get_context(), width(), format(), get_memory_flags() );
1964 Вызывает queue.enqueue_copy_image(*this, copy, origin(), copy.origin(), size())
1966 Возвращает copy
```

<a id="sym-1627950"></a>

## boost::compute::image2d::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1969 · function

```
image2d boost::compute::image2d::clone(command_queue & queue) const
```

AST · строки 1969–1978

```
1971 Объявляет — image2d copy( get_context(), width(), height(), format(), get_memory_flags() );
1975 Вызывает queue.enqueue_copy_image(*this, copy, origin(), copy.origin(), size())
1977 Возвращает copy
```

<a id="sym-1627951"></a>

## boost::compute::image3d::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/command_queue.hpp, строка 1980 · function

```
image3d boost::compute::image3d::clone(command_queue & queue) const
```

AST · строки 1980–1989

```
1982 Объявляет — image3d copy( get_context(), width(), height(), depth(), format(), get_memory_flags() );
1986 Вызывает queue.enqueue_copy_image(*this, copy, origin(), copy.origin(), size())
1988 Возвращает copy
```

<a id="sym-1627952"></a>

## boost::compute::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 68 · function

```
boost::compute::array::array(const context & context=system::default_context ())
```

AST · строки 68–71

```
69 Инициализирует — : m_buffer(context, sizeof(T) * N)
70 Пустое тело функции.
```

<a id="sym-1627953"></a>

## boost::compute::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 73 · function

```
boost::compute::array::array(const array<T,N> & other)
```

AST · строки 73–79

```
74 Инициализирует — : m_buffer(other.m_buffer.get_context(), sizeof(T) * N)
76 Объявляет — command_queue queue = default_queue();
77 Вызывает boost::compute::copy(other.begin(), other.end(), begin(), queue)
78 Вызывает queue.finish()
```

<a id="sym-1627954"></a>

## boost::compute::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 81 · function

```
boost::compute::array::array(const boost::array<T,N> & array,const context & context=system::default_context ())
```

AST · строки 81–88

```
83 Инициализирует — : m_buffer(context, sizeof(T) * N)
85 Объявляет — command_queue queue = default_queue();
86 Вызывает boost::compute::copy(array.begin(), array.end(), begin(), queue)
87 Вызывает queue.finish()
```

<a id="sym-1627955"></a>

## boost::compute::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 90 · function

```
boost::compute::array::array(const array<T,N> & other,const command_queue & queue)
```

AST · строки 90–95

```
92 Инициализирует — : m_buffer(other.m_buffer.get_context(), sizeof(T) * N)
94 Вызывает boost::compute::copy(other.begin(), other.end(), begin(), queue)
```

<a id="sym-1627956"></a>

## boost::compute::array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 97 · function

```
array<T,N> & boost::compute::array::operator =(const array<T,N> & other)
```

Границы Ctags · строки 97–106

```
99 Если (this != &other)
100   Объявляет — command_queue queue = default_queue();
101   Вызывает boost::compute::copy(other.begin(), other.end(), begin(), queue)
102   Вызывает queue.finish()
105 Возвращает *this
```

<a id="sym-1627957"></a>

## boost::compute::array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 108 · function

```
array<T,N> & boost::compute::array::operator =(const boost::array<T,N> & array)
```

Границы Ctags · строки 108–115

```
110 Объявляет — command_queue queue = default_queue();
111 Вызывает boost::compute::copy(array.begin(), array.end(), begin(), queue)
112 Вызывает queue.finish()
114 Возвращает *this
```

<a id="sym-1627958"></a>

## boost::compute::array::~array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 117 · function

```
boost::compute::array::~array()
```

AST · строки 117–119

```
118 Пустое тело функции.
```

<a id="sym-1627959"></a>

## boost::compute::array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 121 · function

```
iterator boost::compute::array::begin()
```

AST · строки 121–124

```
123 Возвращает buffer_iterator<T>(m_buffer, 0)
```

<a id="sym-1627960"></a>

## boost::compute::array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 126 · function

```
const_iterator boost::compute::array::begin() const
```

AST · строки 126–129

```
128 Возвращает buffer_iterator<T>(m_buffer, 0)
```

<a id="sym-1627961"></a>

## boost::compute::array::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 131 · function

```
const_iterator boost::compute::array::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает begin()
```

<a id="sym-1627962"></a>

## boost::compute::array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 136 · function

```
iterator boost::compute::array::end()
```

AST · строки 136–139

```
138 Возвращает buffer_iterator<T>(m_buffer, N)
```

<a id="sym-1627963"></a>

## boost::compute::array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 141 · function

```
const_iterator boost::compute::array::end() const
```

AST · строки 141–144

```
143 Возвращает buffer_iterator<T>(m_buffer, N)
```

<a id="sym-1627964"></a>

## boost::compute::array::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 146 · function

```
const_iterator boost::compute::array::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает end()
```

<a id="sym-1627965"></a>

## boost::compute::array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 151 · function

```
reverse_iterator boost::compute::array::rbegin()
```

AST · строки 151–154

```
153 Возвращает reverse_iterator(end() - 1)
```

<a id="sym-1627966"></a>

## boost::compute::array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 156 · function

```
const_reverse_iterator boost::compute::array::rbegin() const
```

AST · строки 156–159

```
158 Возвращает reverse_iterator(end() - 1)
```

<a id="sym-1627967"></a>

## boost::compute::array::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 161 · function

```
const_reverse_iterator boost::compute::array::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает rbegin()
```

<a id="sym-1627968"></a>

## boost::compute::array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 166 · function

```
reverse_iterator boost::compute::array::rend()
```

AST · строки 166–169

```
168 Возвращает reverse_iterator(begin() - 1)
```

<a id="sym-1627969"></a>

## boost::compute::array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 171 · function

```
const_reverse_iterator boost::compute::array::rend() const
```

AST · строки 171–174

```
173 Возвращает reverse_iterator(begin() - 1)
```

<a id="sym-1627970"></a>

## boost::compute::array::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 176 · function

```
const_reverse_iterator boost::compute::array::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает rend()
```

<a id="sym-1627971"></a>

## boost::compute::array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 181 · function

```
size_type boost::compute::array::size() const
```

AST · строки 181–184

```
183 Возвращает N
```

<a id="sym-1627972"></a>

## boost::compute::array::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 186 · function

```
bool boost::compute::array::empty() const
```

Результат определяет оператор == для левого операнда N и правого операнда 0.

AST · строки 186–189

```
188 Возвращает N == 0
```

<a id="sym-1627973"></a>

## boost::compute::array::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 191 · function

```
size_type boost::compute::array::max_size() const
```

AST · строки 191–194

```
193 Возвращает N
```

<a id="sym-1627974"></a>

## boost::compute::array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 196 · function

```
reference boost::compute::array::operator [](size_type index)
```

AST · строки 196–199

```
198 Возвращает *(begin() + static_cast<difference_type>(index))
```

<a id="sym-1627975"></a>

## boost::compute::array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 201 · function

```
const_reference boost::compute::array::operator [](size_type index) const
```

AST · строки 201–204

```
203 Возвращает *(begin() + static_cast<difference_type>(index))
```

<a id="sym-1627976"></a>

## boost::compute::array::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 206 · function

```
reference boost::compute::array::at(size_type index)
```

AST · строки 206–213

```
208 Если (index >= N)
209   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("index out of range"))
212 Возвращает operator[](index)
```

<a id="sym-1627977"></a>

## boost::compute::array::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 215 · function

```
const_reference boost::compute::array::at(size_type index) const
```

AST · строки 215–222

```
217 Если (index >= N)
218   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("index out of range"))
221 Возвращает operator[](index)
```

<a id="sym-1627978"></a>

## boost::compute::array::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 224 · function

```
reference boost::compute::array::front()
```

AST · строки 224–227

```
226 Возвращает *begin()
```

<a id="sym-1627979"></a>

## boost::compute::array::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 229 · function

```
const_reference boost::compute::array::front() const
```

AST · строки 229–232

```
231 Возвращает *begin()
```

<a id="sym-1627980"></a>

## boost::compute::array::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 234 · function

```
reference boost::compute::array::back()
```

AST · строки 234–237

```
236 Возвращает *(end() - static_cast<difference_type>(1))
```

<a id="sym-1627981"></a>

## boost::compute::array::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 239 · function

```
const_reference boost::compute::array::back() const
```

AST · строки 239–242

```
241 Возвращает *(end() - static_cast<difference_type>(1))
```

<a id="sym-1627982"></a>

## boost::compute::array::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 244 · function

```
void boost::compute::array::fill(const value_type & value,const command_queue & queue)
```

AST · строки 244–247

```
246 Вызывает ::boost::compute::fill(begin(), end(), value, queue)
```

<a id="sym-1627983"></a>

## boost::compute::array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 249 · function

```
void boost::compute::array::swap(array<T,N> & other,const command_queue & queue)
```

AST · строки 249–252

```
251 Вызывает ::boost::compute::swap_ranges(begin(), end(), other.begin(), queue)
```

<a id="sym-1627984"></a>

## boost::compute::array::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 254 · function

```
void boost::compute::array::fill(const value_type & value)
```

AST · строки 254–259

```
256 Объявляет — command_queue queue = default_queue();
257 Вызывает ::boost::compute::fill(begin(), end(), value, queue)
258 Вызывает queue.finish()
```

<a id="sym-1627985"></a>

## boost::compute::array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 261 · function

```
void boost::compute::array::swap(array<T,N> & other)
```

AST · строки 261–266

```
263 Объявляет — command_queue queue = default_queue();
264 Вызывает ::boost::compute::swap_ranges(begin(), end(), other.begin(), queue)
265 Вызывает queue.finish()
```

<a id="sym-1627986"></a>

## boost::compute::array::get_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 268 · function

```
const buffer & boost::compute::array::get_buffer() const
```

Границы Ctags · строки 268–271

```
270 Возвращает m_buffer
```

<a id="sym-1627987"></a>

## boost::compute::array::default_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 276 · function

```
command_queue boost::compute::array::default_queue() const
```

AST · строки 276–281

```
278 Объявляет — const context &context = m_buffer.get_context();
279 Объявляет — command_queue queue(context, context.get_device());
280 Возвращает queue
```

<a id="sym-1627988"></a>

## boost::compute::detail::set_kernel_arg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 290 · function

```
void boost::compute::detail::set_kernel_arg::operator ()(kernel & kernel_,size_t index,const array<T,N> & array)
```

AST · строки 290–293

```
292 Вызывает kernel_.set_arg(index, array.get_buffer())
```

<a id="sym-1627989"></a>

## boost::compute::detail::capture_traits::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 300 · function

```
std::string boost::compute::detail::capture_traits::type_name()
```

AST · строки 300–303

```
302 Возвращает std::string("__global ") + ::boost::compute::type_name<T>() + "*"
```

<a id="sym-1627990"></a>

## boost::compute::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/array.hpp, строка 308 · function

```
meta_kernel & boost::compute::detail::operator <<(meta_kernel & k,const array<T,N> & array)
```

Границы Ctags · строки 308–311

```
310 Возвращает k << k.get_buffer_identifier<T>(array.get_buffer())
```

<a id="sym-1627991"></a>

## boost::compute::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/basic_string.hpp, строка 57 · function

```
boost::compute::basic_string::basic_string()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1627992"></a>

## boost::compute::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/basic_string.hpp, строка 61 · function

```
boost::compute::basic_string::basic_string(size_type count,CharT ch)
```

AST · строки 61–65

```
62 Инициализирует — : m_data(count)
64 Вызывает std::fill(m_data.begin(), m_data.end(), ch)
```

<a id="sym-1627993"></a>

## boost::compute::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/basic_string.hpp, строка 67 · function

```
boost::compute::basic_string::basic_string(const basic_string & other,size_type pos,size_type count=npos)
```

AST · строки 67–73

```
70 Инициализирует — : m_data(other.begin() + pos, other.begin() + (std::min)(other.size(), count))
72 Пустое тело функции.
```

<a id="sym-1627994"></a>

## boost::compute::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/basic_string.hpp, строка 75 · function

```
boost::compute::basic_string::basic_string(const char * s,size_type count)
```

AST · строки 75–78

```
76 Инициализирует — : m_data(s, s + count)
77 Пустое тело функции.
```

<a id="sym-1627995"></a>

## boost::compute::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/basic_string.hpp, строка 80 · function

```
boost::compute::basic_string::basic_string(const char * s)
```

AST · строки 80–83

```
81 Инициализирует — : m_data(s, s + std::strlen(s))
82 Пустое тело функции.
```

<a id="sym-1627996"></a>

## boost::compute::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/basic_string.hpp, строка 86 · function

```
boost::compute::basic_string::basic_string(InputIterator first,InputIterator last)
```

AST · строки 86–89

```
87 Инициализирует — : m_data(first, last)
88 Пустое тело функции.
```

<a id="sym-1627997"></a>

## boost::compute::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/basic_string.hpp, строка 91 · function

```
boost::compute::basic_string::basic_string(const basic_string<CharT,Traits> & other)
```

AST · строки 91–94

```
92 Инициализирует — : m_data(other.m_data)
93 Пустое тело функции.
```

<a id="sym-1627998"></a>

## boost::compute::basic_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/basic_string.hpp, строка 96 · function

```
basic_string<CharT,Traits> & boost::compute::basic_string::operator =(const basic_string<CharT,Traits> & other)
```

Границы Ctags · строки 96–103

```
98 Если (this != &other)
99   Записывает в m_data значение other.m_data
102 Возвращает *this
```

<a id="sym-1627999"></a>

## boost::compute::basic_string::~basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/basic_string.hpp, строка 105 · function

```
boost::compute::basic_string::~basic_string()
```

AST · строки 105–107

```
106 Пустое тело функции.
```

<a id="sym-1628000"></a>

## boost::compute::basic_string::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/compute/container/basic_string.hpp, строка 109 · function

```
reference boost::compute::basic_string::at(size_type pos)
```

Возвращает результат m_data.at с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает m_data.at(pos)
```

