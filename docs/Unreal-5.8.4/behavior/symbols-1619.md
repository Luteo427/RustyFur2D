# Записи 1618001–1619000

[По модулям](README.md) · [Предыдущий том](symbols-1618.md) · [Следующий том](symbols-1620.md)

<a id="sym-1618001"></a>

## boost::asio::io_context::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 693 · function

```
execution::mapping_t boost::asio::io_context::basic_executor_type::query(execution::mapping_t)
```

AST · строки 693–696

```
695 Возвращает execution::mapping.thread
```

<a id="sym-1618002"></a>

## boost::asio::io_context::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 708 · function

```
io_context & boost::asio::io_context::basic_executor_type::query(execution::context_t) const
```

Границы Ctags · строки 708–711

```
710 Возвращает *context_ptr()
```

<a id="sym-1618003"></a>

## boost::asio::io_context::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 724 · function

```
execution::blocking_t boost::asio::io_context::basic_executor_type::query(execution::blocking_t) const
```

AST · строки 724–729

```
726 Возвращает (bits() & blocking_never) ? execution::blocking_t(execution::blocking.never) : execution::blocking_t(execution::blocking.possibly)
```

<a id="sym-1618004"></a>

## boost::asio::io_context::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 742 · function

```
execution::relationship_t boost::asio::io_context::basic_executor_type::query(execution::relationship_t) const
```

AST · строки 742–748

```
745 Возвращает (bits() & relationship_continuation) ? execution::relationship_t(execution::relationship.continuation) : execution::relationship_t(execution::relationship.fork)
```

<a id="sym-1618005"></a>

## boost::asio::io_context::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 761 · function

```
execution::outstanding_work_t boost::asio::io_context::basic_executor_type::query(execution::outstanding_work_t)
```

AST · строки 761–767

```
764 Возвращает (Bits & outstanding_work_tracked) ? execution::outstanding_work_t(execution::outstanding_work.tracked) : execution::outstanding_work_t(execution::outstanding_work.untracked)
```

<a id="sym-1618006"></a>

## boost::asio::io_context::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 780 · function

```
Allocator boost::asio::io_context::basic_executor_type::query(execution::allocator_t<OtherAllocator>) const
```

AST · строки 780–784

```
783 Возвращает static_cast<const Allocator&>(*this)
```

<a id="sym-1618007"></a>

## boost::asio::io_context::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 796 · function

```
Allocator boost::asio::io_context::basic_executor_type::query(execution::allocator_t<void>) const
```

AST · строки 796–799

```
798 Возвращает static_cast<const Allocator&>(*this)
```

<a id="sym-1618008"></a>

## boost::asio::io_context::basic_executor_type::running_in_this_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 807 · prototype

```
bool boost::asio::io_context::basic_executor_type::running_in_this_thread() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617462)

Комментарий исходника

```
@return @c true if the current thread is running the io_context. Otherwise
returns @c false.
```

<a id="sym-1618009"></a>

## boost::asio::io_context::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 813 · function

```
bool boost::asio::io_context::operator ==(const basic_executor_type & a,const basic_executor_type & b)
```

AST · строки 813–818

```
816 Возвращает a.target_ == b.target_ && static_cast<const Allocator&>(a) == static_cast<const Allocator&>(b)
```

<a id="sym-1618010"></a>

## boost::asio::io_context::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 824 · function

```
bool boost::asio::io_context::operator !=(const basic_executor_type & a,const basic_executor_type & b)
```

AST · строки 824–829

```
827 Возвращает a.target_ != b.target_ || static_cast<const Allocator&>(a) != static_cast<const Allocator&>(b)
```

<a id="sym-1618011"></a>

## boost::asio::io_context::basic_executor_type::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 833 · prototype

```
void boost::asio::io_context::basic_executor_type::execute(Function && f) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617463)

Комментарий исходника

```
Execution function.
```

<a id="sym-1618012"></a>

## boost::asio::io_context::basic_executor_type::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 838 · prototype

```
io_context & boost::asio::io_context::basic_executor_type::context() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617464)

Комментарий исходника

```
Obtain the underlying execution context.
```

<a id="sym-1618013"></a>

## boost::asio::io_context::basic_executor_type::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 846 · prototype

```
void boost::asio::io_context::basic_executor_type::on_work_started() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617465)

Комментарий исходника

```
This function is used to inform the io_context that some work has begun.
This ensures that the io_context's run() and run_one() functions do not
exit while the work is underway.
```

<a id="sym-1618014"></a>

## boost::asio::io_context::basic_executor_type::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 854 · prototype

```
void boost::asio::io_context::basic_executor_type::on_work_finished() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617466)

Комментарий исходника

```
This function is used to inform the io_context that some work has
finished. Once the count of unfinished work reaches zero, the io_context
is stopped and the run() and run_one() functions may exit.
```

<a id="sym-1618015"></a>

## boost::asio::io_context::basic_executor_type::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 871 · prototype

```
void boost::asio::io_context::basic_executor_type::dispatch(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617467)

Комментарий исходника

```
This function is used to ask the io_context to execute the given function
object. If the current thread is running the io_context, @c dispatch()
executes the function before returning. Otherwise, the function will be
scheduled to run on the io_context.

@param f The function object to be called. The executor will make a copy
of the handler object as required. The function signature of the function
object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-1618016"></a>

## boost::asio::io_context::basic_executor_type::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 887 · prototype

```
void boost::asio::io_context::basic_executor_type::post(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617468)

Комментарий исходника

```
This function is used to ask the io_context to execute the given function
object. The function object will never be executed inside @c post().
Instead, it will be scheduled to run on the io_context.

@param f The function object to be called. The executor will make a copy
of the handler object as required. The function signature of the function
object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-1618017"></a>

## boost::asio::io_context::basic_executor_type::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 907 · prototype

```
void boost::asio::io_context::basic_executor_type::defer(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617469)

Комментарий исходника

```
This function is used to ask the io_context to execute the given function
object. The function object will never be executed inside @c defer().
Instead, it will be scheduled to run on the io_context.

If the current thread belongs to the io_context, @c defer() will delay
scheduling the function object until the current thread returns control to
the pool.

@param f The function object to be called. The executor will make a copy
of the handler object as required. The function signature of the function
object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-1618018"></a>

## boost::asio::io_context::basic_executor_type::basic_executor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 915 · function

```
boost::asio::io_context::basic_executor_type::basic_executor_type(io_context & i)
```

AST · строки 915–921

```
916 Инициализирует — : Allocator(), target_(reinterpret_cast<uintptr_t>(&i))
919 Если (Bits & outstanding_work_tracked)
920   Вызывает context_ptr()->impl_.work_started()
```

<a id="sym-1618019"></a>

## boost::asio::io_context::basic_executor_type::basic_executor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 924 · function

```
boost::asio::io_context::basic_executor_type::basic_executor_type(io_context * i,const Allocator & a,uintptr_t bits)
```

AST · строки 924–932

```
926 Инициализирует — : Allocator(a), target_(reinterpret_cast<uintptr_t>(i) | bits)
929 Если (Bits & outstanding_work_tracked)
930   Если (context_ptr())
931     Вызывает context_ptr()->impl_.work_started()
```

<a id="sym-1618020"></a>

## boost::asio::io_context::basic_executor_type::context_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 934 · function

```
io_context * boost::asio::io_context::basic_executor_type::context_ptr() const
```

AST · строки 934–937

```
936 Возвращает reinterpret_cast<io_context*>(target_ & ~runtime_bits)
```

<a id="sym-1618021"></a>

## boost::asio::io_context::basic_executor_type::bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 939 · function

```
uintptr_t boost::asio::io_context::basic_executor_type::bits() const
```

AST · строки 939–942

```
941 Возвращает target_ & runtime_bits
```

<a id="sym-1618022"></a>

## boost::asio::io_context::service::get_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 954 · prototype

```
boost::asio::io_context & boost::asio::io_context::service::get_io_context()
```

[Разбор связанной реализации](symbols-1618.md#sym-1617470)

Комментарий исходника

```
Get the io_context object that owns the service.
```

<a id="sym-1618023"></a>

## boost::asio::io_context::service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 958 · prototype

```
BOOST_ASIO_DECL void boost::asio::io_context::service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1618024"></a>

## boost::asio::io_context::service::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 966 · prototype

```
BOOST_ASIO_DECL void boost::asio::io_context::service::notify_fork(execution_context::fork_event event)
```

Комментарий исходника

```
This function is not a pure virtual so that services only have to
implement it if necessary. The default implementation does nothing.
```

<a id="sym-1618025"></a>

## boost::asio::io_context::service::service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 974 · prototype

```
BOOST_ASIO_DECL boost::asio::io_context::service::service(boost::asio::io_context & owner)
```

Комментарий исходника

```
@param owner The io_context object that owns the service.
```

<a id="sym-1618026"></a>

## boost::asio::io_context::service::~service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 977 · prototype

```
BOOST_ASIO_DECL boost::asio::io_context::service::~service()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1618027"></a>

## boost::asio::detail::service_base::service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 991 · function

```
boost::asio::detail::service_base::service_base(boost::asio::io_context & io_context)
```

AST · строки 991–994

```
992 Инициализирует — : boost::asio::io_context::service(io_context)
993 Пустое тело функции.
```

<a id="sym-1618028"></a>

## boost::asio::traits::query_static_constexpr_member::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 1153 · function

```
result_type boost::asio::traits::query_static_constexpr_member::value()
```

AST · строки 1153–1158

```
1155 Возвращает (Bits & outstanding_work_tracked) ? execution::outstanding_work_t(execution::outstanding_work.tracked) : execution::outstanding_work_t(execution::outstanding_work.untracked)
```

<a id="sym-1618029"></a>

## boost::asio::traits::query_static_constexpr_member::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 1177 · function

```
result_type boost::asio::traits::query_static_constexpr_member::value()
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1177–1180

```
1179 Возвращает result_type()
```

<a id="sym-1618030"></a>

## boost::asio::io_context::strand::strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context_strand.hpp, строка 99 · function

```
boost::asio::io_context::strand::strand(boost::asio::io_context & io_context)
```

AST · строки 99–104

```
100 Инициализирует — : service_(boost::asio::use_service< boost::asio::detail::strand_service>(io_context))
103 Вызывает service_.construct(impl_)
```

<a id="sym-1618031"></a>

## boost::asio::io_context::strand::strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context_strand.hpp, строка 111 · function

```
boost::asio::io_context::strand::strand(const strand & other)
```

AST · строки 111–115

```
112 Инициализирует — : service_(other.service_), impl_(other.impl_)
114 Пустое тело функции.
```

<a id="sym-1618032"></a>

## boost::asio::io_context::strand::~strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context_strand.hpp, строка 124 · function

```
boost::asio::io_context::strand::~strand()
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-1618033"></a>

## boost::asio::io_context::strand::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context_strand.hpp, строка 129 · function

```
boost::asio::io_context & boost::asio::io_context::strand::context() const
```

Возвращает результат service_.get_io_context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 129–132

```
131 Возвращает service_.get_io_context()
```

<a id="sym-1618034"></a>

## boost::asio::io_context::strand::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context_strand.hpp, строка 138 · function

```
void boost::asio::io_context::strand::on_work_started() const
```

AST · строки 138–141

```
140 Вызывает context().get_executor().on_work_started()
```

<a id="sym-1618035"></a>

## boost::asio::io_context::strand::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context_strand.hpp, строка 147 · function

```
void boost::asio::io_context::strand::on_work_finished() const
```

AST · строки 147–150

```
149 Вызывает context().get_executor().on_work_finished()
```

<a id="sym-1618036"></a>

## boost::asio::io_context::strand::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context_strand.hpp, строка 168 · function

```
void boost::asio::io_context::strand::dispatch(Function && f,const Allocator & a) const
```

AST · строки 168–173

```
170 Объявляет — decay_t<Function> tmp(static_cast<Function&&>(f));
171 Вызывает service_.dispatch(impl_, tmp)
172 Операция — (void)a
```

<a id="sym-1618037"></a>

## boost::asio::io_context::strand::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context_strand.hpp, строка 189 · function

```
void boost::asio::io_context::strand::post(Function && f,const Allocator & a) const
```

AST · строки 189–194

```
191 Объявляет — decay_t<Function> tmp(static_cast<Function&&>(f));
192 Вызывает service_.post(impl_, tmp)
193 Операция — (void)a
```

<a id="sym-1618038"></a>

## boost::asio::io_context::strand::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context_strand.hpp, строка 210 · function

```
void boost::asio::io_context::strand::defer(Function && f,const Allocator & a) const
```

AST · строки 210–215

```
212 Объявляет — decay_t<Function> tmp(static_cast<Function&&>(f));
213 Вызывает service_.post(impl_, tmp)
214 Операция — (void)a
```

<a id="sym-1618039"></a>

## boost::asio::io_context::strand::wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context_strand.hpp, строка 245 · function

```
unspecified boost::asio::io_context::strand::wrap(Handler handler)
```

AST · строки 245–249

```
247 Возвращает detail::wrapped_handler<io_context::strand, Handler, detail::is_continuation_if_running>(*this, handler)
```

<a id="sym-1618040"></a>

## boost::asio::io_context::strand::running_in_this_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context_strand.hpp, строка 258 · function

```
bool boost::asio::io_context::strand::running_in_this_thread() const
```

Возвращает результат service_.running_in_this_thread с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает service_.running_in_this_thread(impl_)
```

<a id="sym-1618041"></a>

## boost::asio::io_context::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context_strand.hpp, строка 268 · function

```
bool boost::asio::io_context::operator ==(const strand & a,const strand & b)
```

Результат определяет оператор == для левого операнда a.impl_ и правого операнда b.impl_.

AST · строки 268–271

```
270 Возвращает a.impl_ == b.impl_
```

<a id="sym-1618042"></a>

## boost::asio::io_context::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context_strand.hpp, строка 278 · function

```
bool boost::asio::io_context::operator !=(const strand & a,const strand & b)
```

Результат определяет оператор != для левого операнда a.impl_ и правого операнда b.impl_.

AST · строки 278–281

```
280 Возвращает a.impl_ != b.impl_
```

<a id="sym-1618043"></a>

## boost::asio::ip::address::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 52 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address::address()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1618044"></a>

## boost::asio::ip::address::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 55 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address::address(const boost::asio::ip::address_v4 & ipv4_address)
```

Комментарий исходника

```
Construct an address from an IPv4 address.
```

<a id="sym-1618045"></a>

## boost::asio::ip::address::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 59 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address::address(const boost::asio::ip::address_v6 & ipv6_address)
```

Комментарий исходника

```
Construct an address from an IPv6 address.
```

<a id="sym-1618046"></a>

## boost::asio::ip::address::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 63 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address::address(const address & other)
```

Комментарий исходника

```
Copy constructor.
```

<a id="sym-1618047"></a>

## boost::asio::ip::address::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 66 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address::address(address && other)
```

Комментарий исходника

```
Move constructor.
```

<a id="sym-1618048"></a>

## boost::asio::ip::address::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 69 · prototype

```
BOOST_ASIO_DECL address & boost::asio::ip::address::operator =(const address & other)
```

Комментарий исходника

```
Assign from another address.
```

<a id="sym-1618049"></a>

## boost::asio::ip::address::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 72 · prototype

```
BOOST_ASIO_DECL address & boost::asio::ip::address::operator =(address && other)
```

Комментарий исходника

```
Move-assign from another address.
```

<a id="sym-1618050"></a>

## boost::asio::ip::address::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 75 · prototype

```
BOOST_ASIO_DECL address & boost::asio::ip::address::operator =(const boost::asio::ip::address_v4 & ipv4_address)
```

Комментарий исходника

```
Assign from an IPv4 address.
```

<a id="sym-1618051"></a>

## boost::asio::ip::address::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 79 · prototype

```
BOOST_ASIO_DECL address & boost::asio::ip::address::operator =(const boost::asio::ip::address_v6 & ipv6_address)
```

Комментарий исходника

```
Assign from an IPv6 address.
```

<a id="sym-1618052"></a>

## boost::asio::ip::address::is_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 83 · function

```
bool boost::asio::ip::address::is_v4() const
```

Результат определяет оператор == для левого операнда type_ и правого операнда ipv4.

AST · строки 83–86

```
85 Возвращает type_ == ipv4
```

<a id="sym-1618053"></a>

## boost::asio::ip::address::is_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 89 · function

```
bool boost::asio::ip::address::is_v6() const
```

Результат определяет оператор == для левого операнда type_ и правого операнда ipv6.

AST · строки 89–92

```
91 Возвращает type_ == ipv6
```

<a id="sym-1618054"></a>

## boost::asio::ip::address::to_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 95 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address_v4 boost::asio::ip::address::to_v4() const
```

Комментарий исходника

```
Get the address as an IP version 4 address.
```

<a id="sym-1618055"></a>

## boost::asio::ip::address::to_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 98 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address_v6 boost::asio::ip::address::to_v6() const
```

Комментарий исходника

```
Get the address as an IP version 6 address.
```

<a id="sym-1618056"></a>

## boost::asio::ip::address::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 101 · prototype

```
BOOST_ASIO_DECL std::string boost::asio::ip::address::to_string() const
```

Комментарий исходника

```
Get the address as a string.
```

<a id="sym-1618057"></a>

## boost::asio::ip::address::is_loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 104 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address::is_loopback() const
```

Комментарий исходника

```
Determine whether the address is a loopback address.
```

<a id="sym-1618058"></a>

## boost::asio::ip::address::is_unspecified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 107 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address::is_unspecified() const
```

Комментарий исходника

```
Determine whether the address is unspecified.
```

<a id="sym-1618059"></a>

## boost::asio::ip::address::is_multicast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 110 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address::is_multicast() const
```

Комментарий исходника

```
Determine whether the address is a multicast address.
```

<a id="sym-1618060"></a>

## boost::asio::ip::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 117 · function

```
bool boost::asio::ip::operator !=(const address & a1,const address & a2)
```

AST · строки 117–121

```
120 Возвращает !(a1 == a2)
```

<a id="sym-1618061"></a>

## boost::asio::ip::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 128 · function

```
bool boost::asio::ip::operator >(const address & a1,const address & a2)
```

Результат определяет оператор < для левого операнда a2 и правого операнда a1.

AST · строки 128–132

```
131 Возвращает a2 < a1
```

<a id="sym-1618062"></a>

## boost::asio::ip::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 135 · function

```
bool boost::asio::ip::operator <=(const address & a1,const address & a2)
```

AST · строки 135–139

```
138 Возвращает !(a2 < a1)
```

<a id="sym-1618063"></a>

## boost::asio::ip::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 142 · function

```
bool boost::asio::ip::operator >=(const address & a1,const address & a2)
```

AST · строки 142–146

```
145 Возвращает !(a1 < a2)
```

<a id="sym-1618064"></a>

## boost::asio::ip::make_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 164 · prototype

```
BOOST_ASIO_DECL address boost::asio::ip::make_address(const char * str)
```

Комментарий исходника

```
@relates address
```

<a id="sym-1618065"></a>

## boost::asio::ip::make_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 171 · prototype

```
BOOST_ASIO_DECL address boost::asio::ip::make_address(const char * str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates address
```

<a id="sym-1618066"></a>

## boost::asio::ip::make_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 179 · prototype

```
BOOST_ASIO_DECL address boost::asio::ip::make_address(const std::string & str)
```

Комментарий исходника

```
@relates address
```

<a id="sym-1618067"></a>

## boost::asio::ip::make_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 186 · prototype

```
BOOST_ASIO_DECL address boost::asio::ip::make_address(const std::string & str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates address
```

<a id="sym-1618068"></a>

## boost::asio::ip::make_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 197 · prototype

```
BOOST_ASIO_DECL address boost::asio::ip::make_address(string_view str)
```

Комментарий исходника

```
@relates address
```

<a id="sym-1618069"></a>

## boost::asio::ip::make_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 204 · prototype

```
BOOST_ASIO_DECL address boost::asio::ip::make_address(string_view str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates address
```

<a id="sym-1618070"></a>

## boost::asio::ip::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 225 · prototype

```
std::basic_ostream<Elem,Traits> & boost::asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const address & addr)
```

[Разбор связанной реализации](symbols-1619.md#sym-1618382)

Комментарий исходника

```
Used to output a human-readable string for a specified address.

@param os The output stream to which the string will be written.

@param addr The address to be written.

@return The output stream.

@relates boost::asio::ip::address
```

<a id="sym-1618071"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address.hpp, строка 239 · function

```
std::size_t std::hash::operator ()(const boost::asio::ip::address & addr) const
```

AST · строки 239–245

```
242 Возвращает addr.is_v4() ? std::hash<boost::asio::ip::address_v4>()(addr.to_v4()) : std::hash<boost::asio::ip::address_v6>()(addr.to_v6())
```

<a id="sym-1618072"></a>

## boost::asio::ip::address_v4::address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 70 · function

```
boost::asio::ip::address_v4::address_v4()
```

Выполняет присваивание addr_.s_addr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в addr_.s_addr значение 0
```

<a id="sym-1618073"></a>

## boost::asio::ip::address_v4::address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 84 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address_v4::address_v4(const bytes_type & bytes)
```

Комментарий исходника

```
Initialises the @c address_v4 object such that <tt>to_bytes() ==
bytes</tt>.

@throws out_of_range Thrown if any element in @c bytes is not in the range
<tt>0 - 0xFF</tt>. Note that no range checking is required for platforms
where <tt>std::numeric_limits<unsigned char>::max()</tt> is <tt>0xFF</tt>.
```

<a id="sym-1618074"></a>

## boost::asio::ip::address_v4::address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 90 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address_v4::address_v4(uint_type addr)
```

Комментарий исходника

```
Initialises the @c address_v4 object such that <tt>to_uint() == addr</tt>.
```

<a id="sym-1618075"></a>

## boost::asio::ip::address_v4::address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 93 · function

```
boost::asio::ip::address_v4::address_v4(const address_v4 & other)
```

AST · строки 93–96

```
94 Инициализирует — : addr_(other.addr_)
95 Пустое тело функции.
```

<a id="sym-1618076"></a>

## boost::asio::ip::address_v4::address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 99 · function

```
boost::asio::ip::address_v4::address_v4(address_v4 && other)
```

AST · строки 99–102

```
100 Инициализирует — : addr_(other.addr_)
101 Пустое тело функции.
```

<a id="sym-1618077"></a>

## boost::asio::ip::address_v4::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 105 · function

```
address_v4 & boost::asio::ip::address_v4::operator =(const address_v4 & other)
```

Границы Ctags · строки 105–109

```
107 Записывает в addr_ значение other.addr_
108 Возвращает *this
```

<a id="sym-1618078"></a>

## boost::asio::ip::address_v4::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 112 · function

```
address_v4 & boost::asio::ip::address_v4::operator =(address_v4 && other)
```

Границы Ctags · строки 112–116

```
114 Записывает в addr_ значение other.addr_
115 Возвращает *this
```

<a id="sym-1618079"></a>

## boost::asio::ip::address_v4::to_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 119 · prototype

```
BOOST_ASIO_DECL bytes_type boost::asio::ip::address_v4::to_bytes() const
```

Комментарий исходника

```
Get the address in bytes, in network byte order.
```

<a id="sym-1618080"></a>

## boost::asio::ip::address_v4::to_uint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 122 · prototype

```
BOOST_ASIO_DECL uint_type boost::asio::ip::address_v4::to_uint() const
```

Комментарий исходника

```
Get the address as an unsigned integer in host byte order.
```

<a id="sym-1618081"></a>

## boost::asio::ip::address_v4::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 125 · prototype

```
BOOST_ASIO_DECL std::string boost::asio::ip::address_v4::to_string() const
```

Комментарий исходника

```
Get the address as a string in dotted decimal format.
```

<a id="sym-1618082"></a>

## boost::asio::ip::address_v4::is_loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 135 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v4::is_loopback() const
```

Комментарий исходника

```
This function tests whether the address is in the address block
<tt>127.0.0.0/8</tt>, which corresponds to the address range
<tt>127.0.0.0 - 127.255.255.255</tt>.

@returns <tt>(to_uint() & 0xFF000000) == 0x7F000000</tt>.
```

<a id="sym-1618083"></a>

## boost::asio::ip::address_v4::is_unspecified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 144 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v4::is_unspecified() const
```

Комментарий исходника

```
This function tests whether the address is the unspecified address
<tt>0.0.0.0</tt>.

@returns <tt>to_uint() == 0</tt>.
```

<a id="sym-1618084"></a>

## boost::asio::ip::address_v4::is_multicast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 154 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v4::is_multicast() const
```

Комментарий исходника

```
This function tests whether the address is in the multicast address block
<tt>224.0.0.0/4</tt>, which corresponds to the address range
<tt>224.0.0.0 - 239.255.255.255</tt>.

@returns <tt>(to_uint() & 0xF0000000) == 0xE0000000</tt>.
```

<a id="sym-1618085"></a>

## boost::asio::ip::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 157 · function

```
bool boost::asio::ip::operator ==(const address_v4 & a1,const address_v4 & a2)
```

Результат определяет оператор == для левого операнда a1.addr_.s_addr и правого операнда a2.addr_.s_addr.

AST · строки 157–161

```
160 Возвращает a1.addr_.s_addr == a2.addr_.s_addr
```

<a id="sym-1618086"></a>

## boost::asio::ip::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 164 · function

```
bool boost::asio::ip::operator !=(const address_v4 & a1,const address_v4 & a2)
```

Результат определяет оператор != для левого операнда a1.addr_.s_addr и правого операнда a2.addr_.s_addr.

AST · строки 164–168

```
167 Возвращает a1.addr_.s_addr != a2.addr_.s_addr
```

<a id="sym-1618087"></a>

## boost::asio::ip::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 176 · function

```
bool boost::asio::ip::operator <(const address_v4 & a1,const address_v4 & a2)
```

AST · строки 176–180

```
179 Возвращает a1.to_uint() < a2.to_uint()
```

<a id="sym-1618088"></a>

## boost::asio::ip::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 188 · function

```
bool boost::asio::ip::operator >(const address_v4 & a1,const address_v4 & a2)
```

AST · строки 188–192

```
191 Возвращает a1.to_uint() > a2.to_uint()
```

<a id="sym-1618089"></a>

## boost::asio::ip::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 200 · function

```
bool boost::asio::ip::operator <=(const address_v4 & a1,const address_v4 & a2)
```

AST · строки 200–204

```
203 Возвращает a1.to_uint() <= a2.to_uint()
```

<a id="sym-1618090"></a>

## boost::asio::ip::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 212 · function

```
bool boost::asio::ip::operator >=(const address_v4 & a1,const address_v4 & a2)
```

AST · строки 212–216

```
215 Возвращает a1.to_uint() >= a2.to_uint()
```

<a id="sym-1618091"></a>

## boost::asio::ip::address_v4::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 225 · function

```
address_v4 boost::asio::ip::address_v4::any()
```

Возвращает результат address_v4 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает address_v4()
```

<a id="sym-1618092"></a>

## boost::asio::ip::address_v4::loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 237 · function

```
address_v4 boost::asio::ip::address_v4::loopback()
```

Возвращает результат address_v4 с аргументами 0x7F000001. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает address_v4(0x7F000001)
```

<a id="sym-1618093"></a>

## boost::asio::ip::address_v4::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 249 · function

```
address_v4 boost::asio::ip::address_v4::broadcast()
```

Возвращает результат address_v4 с аргументами 0xFFFFFFFF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает address_v4(0xFFFFFFFF)
```

<a id="sym-1618094"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 263 · function

```
address_v4 boost::asio::ip::make_address_v4(const address_v4::bytes_type & bytes)
```

Возвращает результат address_v4 с аргументами bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает address_v4(bytes)
```

<a id="sym-1618095"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 272 · function

```
address_v4 boost::asio::ip::make_address_v4(address_v4::uint_type addr)
```

Возвращает результат address_v4 с аргументами addr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает address_v4(addr)
```

<a id="sym-1618096"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 281 · prototype

```
BOOST_ASIO_DECL address_v4 boost::asio::ip::make_address_v4(const char * str)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-1618097"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 287 · prototype

```
BOOST_ASIO_DECL address_v4 boost::asio::ip::make_address_v4(const char * str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-1618098"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 294 · prototype

```
BOOST_ASIO_DECL address_v4 boost::asio::ip::make_address_v4(const std::string & str)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-1618099"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 300 · prototype

```
BOOST_ASIO_DECL address_v4 boost::asio::ip::make_address_v4(const std::string & str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-1618100"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 310 · prototype

```
BOOST_ASIO_DECL address_v4 boost::asio::ip::make_address_v4(string_view str)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-1618101"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 316 · prototype

```
BOOST_ASIO_DECL address_v4 boost::asio::ip::make_address_v4(string_view str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-1618102"></a>

## boost::asio::ip::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 337 · prototype

```
std::basic_ostream<Elem,Traits> & boost::asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const address_v4 & addr)
```

[Разбор связанной реализации](symbols-1619.md#sym-1618406)

Комментарий исходника

```
Used to output a human-readable string for a specified address.

@param os The output stream to which the string will be written.

@param addr The address to be written.

@return The output stream.

@relates boost::asio::ip::address_v4
```

<a id="sym-1618103"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4.hpp, строка 351 · function

```
std::size_t std::hash::operator ()(const boost::asio::ip::address_v4 & addr) const
```

AST · строки 351–355

```
354 Возвращает std::hash<unsigned int>()(addr.to_uint())
```

<a id="sym-1618104"></a>

## boost::asio::ip::basic_address_iterator::basic_address_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_iterator.hpp, строка 57 · function

```
boost::asio::ip::basic_address_iterator::basic_address_iterator(const address_v4 & addr)
```

AST · строки 57–60

```
58 Инициализирует — : address_(addr)
59 Пустое тело функции.
```

<a id="sym-1618105"></a>

## boost::asio::ip::basic_address_iterator::basic_address_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_iterator.hpp, строка 63 · function

```
boost::asio::ip::basic_address_iterator::basic_address_iterator(const basic_address_iterator & other)
```

AST · строки 63–66

```
64 Инициализирует — : address_(other.address_)
65 Пустое тело функции.
```

<a id="sym-1618106"></a>

## boost::asio::ip::basic_address_iterator::basic_address_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_iterator.hpp, строка 69 · function

```
boost::asio::ip::basic_address_iterator::basic_address_iterator(basic_address_iterator && other)
```

AST · строки 69–72

```
70 Инициализирует — : address_(static_cast<address_v4&&>(other.address_))
71 Пустое тело функции.
```

<a id="sym-1618107"></a>

## boost::asio::ip::basic_address_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_iterator.hpp, строка 75 · function

```
basic_address_iterator & boost::asio::ip::basic_address_iterator::operator =(const basic_address_iterator & other)
```

Границы Ctags · строки 75–80

```
78 Записывает в address_ значение other.address_
79 Возвращает *this
```

<a id="sym-1618108"></a>

## boost::asio::ip::basic_address_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_iterator.hpp, строка 83 · function

```
basic_address_iterator & boost::asio::ip::basic_address_iterator::operator =(basic_address_iterator && other)
```

Границы Ctags · строки 83–87

```
85 Записывает в address_ значение static_cast<address_v4&&>(other.address_)
86 Возвращает *this
```

<a id="sym-1618109"></a>

## boost::asio::ip::basic_address_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_iterator.hpp, строка 90 · function

```
const address_v4 & boost::asio::ip::basic_address_iterator::operator *() const
```

Границы Ctags · строки 90–93

```
92 Возвращает address_
```

<a id="sym-1618110"></a>

## boost::asio::ip::basic_address_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_iterator.hpp, строка 96 · function

```
const address_v4 * boost::asio::ip::basic_address_iterator::operator ->() const
```

Применяет унарный оператор & к address_ и возвращает результат.

AST · строки 96–99

```
98 Возвращает &address_
```

<a id="sym-1618111"></a>

## boost::asio::ip::basic_address_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_iterator.hpp, строка 102 · function

```
basic_address_iterator & boost::asio::ip::basic_address_iterator::operator ++()
```

Границы Ctags · строки 102–106

```
104 Записывает в address_ значение address_v4((address_.to_uint() + 1) & 0xFFFFFFFF)
105 Возвращает *this
```

<a id="sym-1618112"></a>

## boost::asio::ip::basic_address_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_iterator.hpp, строка 109 · function

```
basic_address_iterator boost::asio::ip::basic_address_iterator::operator ++(int)
```

AST · строки 109–114

```
111 Объявляет — basic_address_iterator tmp(*this);
112 Операция — ++*this
113 Возвращает tmp
```

<a id="sym-1618113"></a>

## boost::asio::ip::basic_address_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_iterator.hpp, строка 117 · function

```
basic_address_iterator & boost::asio::ip::basic_address_iterator::operator --()
```

Границы Ctags · строки 117–121

```
119 Записывает в address_ значение address_v4((address_.to_uint() - 1) & 0xFFFFFFFF)
120 Возвращает *this
```

<a id="sym-1618114"></a>

## boost::asio::ip::basic_address_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_iterator.hpp, строка 124 · function

```
basic_address_iterator boost::asio::ip::basic_address_iterator::operator --(int)
```

AST · строки 124–129

```
126 Объявляет — basic_address_iterator tmp(*this);
127 Операция — --*this
128 Возвращает tmp
```

<a id="sym-1618115"></a>

## boost::asio::ip::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_iterator.hpp, строка 132 · function

```
bool boost::asio::ip::operator ==(const basic_address_iterator & a,const basic_address_iterator & b)
```

Результат определяет оператор == для левого операнда a.address_ и правого операнда b.address_.

AST · строки 132–136

```
135 Возвращает a.address_ == b.address_
```

<a id="sym-1618116"></a>

## boost::asio::ip::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_iterator.hpp, строка 139 · function

```
bool boost::asio::ip::operator !=(const basic_address_iterator & a,const basic_address_iterator & b)
```

Результат определяет оператор != для левого операнда a.address_ и правого операнда b.address_.

AST · строки 139–143

```
142 Возвращает a.address_ != b.address_
```

<a id="sym-1618117"></a>

## boost::asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_range.hpp, строка 42 · function

```
boost::asio::ip::basic_address_range::basic_address_range()
```

AST · строки 42–46

```
43 Инициализирует — : begin_(address_v4()), end_(address_v4())
45 Пустое тело функции.
```

<a id="sym-1618118"></a>

## boost::asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_range.hpp, строка 49 · function

```
boost::asio::ip::basic_address_range::basic_address_range(const iterator & first,const iterator & last)
```

AST · строки 49–54

```
51 Инициализирует — : begin_(first), end_(last)
53 Пустое тело функции.
```

<a id="sym-1618119"></a>

## boost::asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_range.hpp, строка 57 · function

```
boost::asio::ip::basic_address_range::basic_address_range(const basic_address_range & other)
```

AST · строки 57–61

```
58 Инициализирует — : begin_(other.begin_), end_(other.end_)
60 Пустое тело функции.
```

<a id="sym-1618120"></a>

## boost::asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_range.hpp, строка 64 · function

```
boost::asio::ip::basic_address_range::basic_address_range(basic_address_range && other)
```

AST · строки 64–68

```
65 Инициализирует — : begin_(static_cast<iterator&&>(other.begin_)), end_(static_cast<iterator&&>(other.end_))
67 Пустое тело функции.
```

<a id="sym-1618121"></a>

## boost::asio::ip::basic_address_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_range.hpp, строка 71 · function

```
basic_address_range & boost::asio::ip::basic_address_range::operator =(const basic_address_range & other)
```

Границы Ctags · строки 71–76

```
73 Записывает в begin_ значение other.begin_
74 Записывает в end_ значение other.end_
75 Возвращает *this
```

<a id="sym-1618122"></a>

## boost::asio::ip::basic_address_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_range.hpp, строка 79 · function

```
basic_address_range & boost::asio::ip::basic_address_range::operator =(basic_address_range && other)
```

Границы Ctags · строки 79–84

```
81 Записывает в begin_ значение static_cast<iterator&&>(other.begin_)
82 Записывает в end_ значение static_cast<iterator&&>(other.end_)
83 Возвращает *this
```

<a id="sym-1618123"></a>

## boost::asio::ip::basic_address_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_range.hpp, строка 87 · function

```
iterator boost::asio::ip::basic_address_range::begin() const
```

AST · строки 87–90

```
89 Возвращает begin_
```

<a id="sym-1618124"></a>

## boost::asio::ip::basic_address_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_range.hpp, строка 93 · function

```
iterator boost::asio::ip::basic_address_range::end() const
```

AST · строки 93–96

```
95 Возвращает end_
```

<a id="sym-1618125"></a>

## boost::asio::ip::basic_address_range::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_range.hpp, строка 99 · function

```
bool boost::asio::ip::basic_address_range::empty() const
```

AST · строки 99–102

```
101 Возвращает size() == 0
```

<a id="sym-1618126"></a>

## boost::asio::ip::basic_address_range::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_range.hpp, строка 105 · function

```
std::size_t boost::asio::ip::basic_address_range::size() const
```

AST · строки 105–108

```
107 Возвращает end_->to_uint() - begin_->to_uint()
```

<a id="sym-1618127"></a>

## boost::asio::ip::basic_address_range::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v4_range.hpp, строка 111 · function

```
iterator boost::asio::ip::basic_address_range::find(const address_v4 & addr) const
```

AST · строки 111–114

```
113 Возвращает addr >= *begin_ && addr < *end_ ? iterator(addr) : end_
```

<a id="sym-1618128"></a>

## boost::asio::ip::address_v6::address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 73 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address_v6::address_v6()
```

Комментарий исходника

```
Initialises the @c address_v6 object such that:
@li <tt>to_bytes()</tt> yields <tt>{0, 0, ..., 0}</tt>; and
@li <tt>scope_id() == 0</tt>.
```

<a id="sym-1618129"></a>

## boost::asio::ip::address_v6::address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 85 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address_v6::address_v6(const bytes_type & bytes,scope_id_type scope_id=0)
```

Комментарий исходника

```
Initialises the @c address_v6 object such that:
@li <tt>to_bytes() == bytes</tt>; and
@li <tt>this->scope_id() == scope_id</tt>.

@throws out_of_range Thrown if any element in @c bytes is not in the range
<tt>0 - 0xFF</tt>. Note that no range checking is required for platforms
where <tt>std::numeric_limits<unsigned char>::max()</tt> is <tt>0xFF</tt>.
```

<a id="sym-1618130"></a>

## boost::asio::ip::address_v6::address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 89 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address_v6::address_v6(const address_v6 & other)
```

Комментарий исходника

```
Copy constructor.
```

<a id="sym-1618131"></a>

## boost::asio::ip::address_v6::address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 92 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address_v6::address_v6(address_v6 && other)
```

Комментарий исходника

```
Move constructor.
```

<a id="sym-1618132"></a>

## boost::asio::ip::address_v6::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 95 · prototype

```
BOOST_ASIO_DECL address_v6 & boost::asio::ip::address_v6::operator =(const address_v6 & other)
```

Комментарий исходника

```
Assign from another address.
```

<a id="sym-1618133"></a>

## boost::asio::ip::address_v6::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 99 · prototype

```
BOOST_ASIO_DECL address_v6 & boost::asio::ip::address_v6::operator =(address_v6 && other)
```

Комментарий исходника

```
Move-assign from another address.
```

<a id="sym-1618134"></a>

## boost::asio::ip::address_v6::scope_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 105 · function

```
scope_id_type boost::asio::ip::address_v6::scope_id() const
```

AST · строки 105–108

```
107 Возвращает scope_id_
```

<a id="sym-1618135"></a>

## boost::asio::ip::address_v6::scope_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 116 · function

```
void boost::asio::ip::address_v6::scope_id(scope_id_type id)
```

Выполняет присваивание scope_id_ из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в scope_id_ значение id
```

<a id="sym-1618136"></a>

## boost::asio::ip::address_v6::to_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 122 · prototype

```
BOOST_ASIO_DECL bytes_type boost::asio::ip::address_v6::to_bytes() const
```

Комментарий исходника

```
Get the address in bytes, in network byte order.
```

<a id="sym-1618137"></a>

## boost::asio::ip::address_v6::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 125 · prototype

```
BOOST_ASIO_DECL std::string boost::asio::ip::address_v6::to_string() const
```

Комментарий исходника

```
Get the address as a string.
```

<a id="sym-1618138"></a>

## boost::asio::ip::address_v6::is_loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 132 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v6::is_loopback() const
```

Комментарий исходника

```
This function tests whether the address is the loopback address
<tt>::1</tt>.
```

<a id="sym-1618139"></a>

## boost::asio::ip::address_v6::is_unspecified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 139 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v6::is_unspecified() const
```

Комментарий исходника

```
This function tests whether the address is the loopback address
<tt>::</tt>.
```

<a id="sym-1618140"></a>

## boost::asio::ip::address_v6::is_link_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 142 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v6::is_link_local() const
```

Комментарий исходника

```
Determine whether the address is link local.
```

<a id="sym-1618141"></a>

## boost::asio::ip::address_v6::is_site_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 145 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v6::is_site_local() const
```

Комментарий исходника

```
Determine whether the address is site local.
```

<a id="sym-1618142"></a>

## boost::asio::ip::address_v6::is_v4_mapped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 148 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v6::is_v4_mapped() const
```

Комментарий исходника

```
Determine whether the address is a mapped IPv4 address.
```

<a id="sym-1618143"></a>

## boost::asio::ip::address_v6::is_multicast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 151 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v6::is_multicast() const
```

Комментарий исходника

```
Determine whether the address is a multicast address.
```

<a id="sym-1618144"></a>

## boost::asio::ip::address_v6::is_multicast_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 154 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v6::is_multicast_global() const
```

Комментарий исходника

```
Determine whether the address is a global multicast address.
```

<a id="sym-1618145"></a>

## boost::asio::ip::address_v6::is_multicast_link_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 157 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v6::is_multicast_link_local() const
```

Комментарий исходника

```
Determine whether the address is a link-local multicast address.
```

<a id="sym-1618146"></a>

## boost::asio::ip::address_v6::is_multicast_node_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 160 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v6::is_multicast_node_local() const
```

Комментарий исходника

```
Determine whether the address is a node-local multicast address.
```

<a id="sym-1618147"></a>

## boost::asio::ip::address_v6::is_multicast_org_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 163 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v6::is_multicast_org_local() const
```

Комментарий исходника

```
Determine whether the address is a org-local multicast address.
```

<a id="sym-1618148"></a>

## boost::asio::ip::address_v6::is_multicast_site_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 166 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::address_v6::is_multicast_site_local() const
```

Комментарий исходника

```
Determine whether the address is a site-local multicast address.
```

<a id="sym-1618149"></a>

## boost::asio::ip::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 173 · function

```
bool boost::asio::ip::operator !=(const address_v6 & a1,const address_v6 & a2)
```

AST · строки 173–177

```
176 Возвращает !(a1 == a2)
```

<a id="sym-1618150"></a>

## boost::asio::ip::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 184 · function

```
bool boost::asio::ip::operator >(const address_v6 & a1,const address_v6 & a2)
```

Результат определяет оператор < для левого операнда a2 и правого операнда a1.

AST · строки 184–188

```
187 Возвращает a2 < a1
```

<a id="sym-1618151"></a>

## boost::asio::ip::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 191 · function

```
bool boost::asio::ip::operator <=(const address_v6 & a1,const address_v6 & a2)
```

AST · строки 191–195

```
194 Возвращает !(a2 < a1)
```

<a id="sym-1618152"></a>

## boost::asio::ip::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 198 · function

```
bool boost::asio::ip::operator >=(const address_v6 & a1,const address_v6 & a2)
```

AST · строки 198–202

```
201 Возвращает !(a1 < a2)
```

<a id="sym-1618153"></a>

## boost::asio::ip::address_v6::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 211 · function

```
address_v6 boost::asio::ip::address_v6::any()
```

Возвращает результат address_v6 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает address_v6()
```

<a id="sym-1618154"></a>

## boost::asio::ip::address_v6::loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 221 · prototype

```
BOOST_ASIO_DECL address_v6 boost::asio::ip::address_v6::loopback()
```

Комментарий исходника

```
This function returns an address that represents the well-known loopback
address <tt>::1</tt>.
```

<a id="sym-1618155"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 237 · function

```
address_v6 boost::asio::ip::make_address_v6(const address_v6::bytes_type & bytes,scope_id_type scope_id=0)
```

Возвращает результат address_v6 с аргументами bytes, scope_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–241

```
240 Возвращает address_v6(bytes, scope_id)
```

<a id="sym-1618156"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 247 · prototype

```
BOOST_ASIO_DECL address_v6 boost::asio::ip::make_address_v6(const char * str)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-1618157"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 253 · prototype

```
BOOST_ASIO_DECL address_v6 boost::asio::ip::make_address_v6(const char * str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-1618158"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 260 · prototype

```
BOOST_ASIO_DECL address_v6 boost::asio::ip::make_address_v6(const std::string & str)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-1618159"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 266 · prototype

```
BOOST_ASIO_DECL address_v6 boost::asio::ip::make_address_v6(const std::string & str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-1618160"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 276 · prototype

```
BOOST_ASIO_DECL address_v6 boost::asio::ip::make_address_v6(string_view str)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-1618161"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 282 · prototype

```
BOOST_ASIO_DECL address_v6 boost::asio::ip::make_address_v6(string_view str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-1618162"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 296 · prototype

```
BOOST_ASIO_DECL address_v4 boost::asio::ip::make_address_v4(v4_mapped_t,const address_v6 & v6_addr)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-1618163"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 303 · prototype

```
BOOST_ASIO_DECL address_v6 boost::asio::ip::make_address_v6(v4_mapped_t,const address_v4 & v4_addr)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-1618164"></a>

## boost::asio::ip::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 321 · prototype

```
std::basic_ostream<Elem,Traits> & boost::asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const address_v6 & addr)
```

[Разбор связанной реализации](symbols-1619.md#sym-1618421)

Комментарий исходника

```
Used to output a human-readable string for a specified address.

@param os The output stream to which the string will be written.

@param addr The address to be written.

@return The output stream.

@relates boost::asio::ip::address_v6
```

<a id="sym-1618165"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 335 · function

```
std::size_t std::hash::operator ()(const boost::asio::ip::address_v6 & addr) const
```

AST · строки 335–345

```
338 Объявляет — const boost::asio::ip::address_v6::bytes_type bytes = addr.to_bytes();
339 Объявляет — std::size_t result = static_cast<std::size_t>(addr.scope_id());
340 Вызывает combine_4_bytes(result, &bytes[0])
341 Вызывает combine_4_bytes(result, &bytes[4])
342 Вызывает combine_4_bytes(result, &bytes[8])
343 Вызывает combine_4_bytes(result, &bytes[12])
344 Возвращает result
```

<a id="sym-1618166"></a>

## std::hash::combine_4_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6.hpp, строка 348 · function

```
void std::hash::combine_4_bytes(std::size_t & seed,const unsigned char * bytes)
```

AST · строки 348–356

```
350 Объявляет — const std::size_t bytes_hash = (static_cast<std::size_t>(bytes[0]) << 24) | (static_cast<std::size_t>(bytes[1]) << 16) | (static_cast<std::size_t>(bytes[2]) << 8) | (static_cast<std::size_t>(bytes[3]));
355 Обновляет seed операцией ^= с bytes_hash + 0x9e3779b9 + (seed << 6) + (seed >> 2)
```

<a id="sym-1618167"></a>

## boost::asio::ip::basic_address_iterator::basic_address_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_iterator.hpp, строка 58 · function

```
boost::asio::ip::basic_address_iterator::basic_address_iterator(const address_v6 & addr)
```

AST · строки 58–61

```
59 Инициализирует — : address_(addr)
60 Пустое тело функции.
```

<a id="sym-1618168"></a>

## boost::asio::ip::basic_address_iterator::basic_address_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_iterator.hpp, строка 64 · function

```
boost::asio::ip::basic_address_iterator::basic_address_iterator(const basic_address_iterator & other)
```

AST · строки 64–68

```
66 Инициализирует — : address_(other.address_)
67 Пустое тело функции.
```

<a id="sym-1618169"></a>

## boost::asio::ip::basic_address_iterator::basic_address_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_iterator.hpp, строка 71 · function

```
boost::asio::ip::basic_address_iterator::basic_address_iterator(basic_address_iterator && other)
```

AST · строки 71–74

```
72 Инициализирует — : address_(static_cast<address_v6&&>(other.address_))
73 Пустое тело функции.
```

<a id="sym-1618170"></a>

## boost::asio::ip::basic_address_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_iterator.hpp, строка 77 · function

```
basic_address_iterator & boost::asio::ip::basic_address_iterator::operator =(const basic_address_iterator & other)
```

Границы Ctags · строки 77–82

```
80 Записывает в address_ значение other.address_
81 Возвращает *this
```

<a id="sym-1618171"></a>

## boost::asio::ip::basic_address_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_iterator.hpp, строка 85 · function

```
basic_address_iterator & boost::asio::ip::basic_address_iterator::operator =(basic_address_iterator && other)
```

Границы Ctags · строки 85–89

```
87 Записывает в address_ значение static_cast<address_v6&&>(other.address_)
88 Возвращает *this
```

<a id="sym-1618172"></a>

## boost::asio::ip::basic_address_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_iterator.hpp, строка 92 · function

```
const address_v6 & boost::asio::ip::basic_address_iterator::operator *() const
```

Границы Ctags · строки 92–95

```
94 Возвращает address_
```

<a id="sym-1618173"></a>

## boost::asio::ip::basic_address_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_iterator.hpp, строка 98 · function

```
const address_v6 * boost::asio::ip::basic_address_iterator::operator ->() const
```

Применяет унарный оператор & к address_ и возвращает результат.

AST · строки 98–101

```
100 Возвращает &address_
```

<a id="sym-1618174"></a>

## boost::asio::ip::basic_address_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_iterator.hpp, строка 104 · function

```
basic_address_iterator & boost::asio::ip::basic_address_iterator::operator ++()
```

Границы Ctags · строки 104–118

```
106 Цикл — for (int i = 15; i >= 0; --i)
108   Если (address_.addr_.s6_addr[i] < 0xFF)
110     Операция — ++address_.addr_.s6_addr[i]
111     Выходит из ближайшего цикла или switch — break;
114   Записывает в address_.addr_.s6_addr[i] значение 0
117 Возвращает *this
```

<a id="sym-1618175"></a>

## boost::asio::ip::basic_address_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_iterator.hpp, строка 121 · function

```
basic_address_iterator boost::asio::ip::basic_address_iterator::operator ++(int)
```

AST · строки 121–126

```
123 Объявляет — basic_address_iterator tmp(*this);
124 Операция — ++*this
125 Возвращает tmp
```

<a id="sym-1618176"></a>

## boost::asio::ip::basic_address_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_iterator.hpp, строка 129 · function

```
basic_address_iterator & boost::asio::ip::basic_address_iterator::operator --()
```

Границы Ctags · строки 129–143

```
131 Цикл — for (int i = 15; i >= 0; --i)
133   Если (address_.addr_.s6_addr[i] > 0)
135     Операция — --address_.addr_.s6_addr[i]
136     Выходит из ближайшего цикла или switch — break;
139   Записывает в address_.addr_.s6_addr[i] значение 0xFF
142 Возвращает *this
```

<a id="sym-1618177"></a>

## boost::asio::ip::basic_address_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_iterator.hpp, строка 146 · function

```
basic_address_iterator boost::asio::ip::basic_address_iterator::operator --(int)
```

AST · строки 146–151

```
148 Объявляет — basic_address_iterator tmp(*this);
149 Операция — --*this
150 Возвращает tmp
```

<a id="sym-1618178"></a>

## boost::asio::ip::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_iterator.hpp, строка 154 · function

```
bool boost::asio::ip::operator ==(const basic_address_iterator & a,const basic_address_iterator & b)
```

Результат определяет оператор == для левого операнда a.address_ и правого операнда b.address_.

AST · строки 154–158

```
157 Возвращает a.address_ == b.address_
```

<a id="sym-1618179"></a>

## boost::asio::ip::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_iterator.hpp, строка 161 · function

```
bool boost::asio::ip::operator !=(const basic_address_iterator & a,const basic_address_iterator & b)
```

Результат определяет оператор != для левого операнда a.address_ и правого операнда b.address_.

AST · строки 161–165

```
164 Возвращает a.address_ != b.address_
```

<a id="sym-1618180"></a>

## boost::asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_range.hpp, строка 43 · function

```
boost::asio::ip::basic_address_range::basic_address_range()
```

AST · строки 43–47

```
44 Инициализирует — : begin_(address_v6()), end_(address_v6())
46 Пустое тело функции.
```

<a id="sym-1618181"></a>

## boost::asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_range.hpp, строка 50 · function

```
boost::asio::ip::basic_address_range::basic_address_range(const iterator & first,const iterator & last)
```

AST · строки 50–55

```
52 Инициализирует — : begin_(first), end_(last)
54 Пустое тело функции.
```

<a id="sym-1618182"></a>

## boost::asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_range.hpp, строка 58 · function

```
boost::asio::ip::basic_address_range::basic_address_range(const basic_address_range & other)
```

AST · строки 58–62

```
59 Инициализирует — : begin_(other.begin_), end_(other.end_)
61 Пустое тело функции.
```

<a id="sym-1618183"></a>

## boost::asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_range.hpp, строка 65 · function

```
boost::asio::ip::basic_address_range::basic_address_range(basic_address_range && other)
```

AST · строки 65–69

```
66 Инициализирует — : begin_(static_cast<iterator&&>(other.begin_)), end_(static_cast<iterator&&>(other.end_))
68 Пустое тело функции.
```

<a id="sym-1618184"></a>

## boost::asio::ip::basic_address_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_range.hpp, строка 72 · function

```
basic_address_range & boost::asio::ip::basic_address_range::operator =(const basic_address_range & other)
```

Границы Ctags · строки 72–78

```
75 Записывает в begin_ значение other.begin_
76 Записывает в end_ значение other.end_
77 Возвращает *this
```

<a id="sym-1618185"></a>

## boost::asio::ip::basic_address_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_range.hpp, строка 81 · function

```
basic_address_range & boost::asio::ip::basic_address_range::operator =(basic_address_range && other)
```

Границы Ctags · строки 81–86

```
83 Записывает в begin_ значение static_cast<iterator&&>(other.begin_)
84 Записывает в end_ значение static_cast<iterator&&>(other.end_)
85 Возвращает *this
```

<a id="sym-1618186"></a>

## boost::asio::ip::basic_address_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_range.hpp, строка 89 · function

```
iterator boost::asio::ip::basic_address_range::begin() const
```

AST · строки 89–92

```
91 Возвращает begin_
```

<a id="sym-1618187"></a>

## boost::asio::ip::basic_address_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_range.hpp, строка 95 · function

```
iterator boost::asio::ip::basic_address_range::end() const
```

AST · строки 95–98

```
97 Возвращает end_
```

<a id="sym-1618188"></a>

## boost::asio::ip::basic_address_range::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_range.hpp, строка 101 · function

```
bool boost::asio::ip::basic_address_range::empty() const
```

Результат определяет оператор == для левого операнда begin_ и правого операнда end_.

AST · строки 101–104

```
103 Возвращает begin_ == end_
```

<a id="sym-1618189"></a>

## boost::asio::ip::basic_address_range::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/address_v6_range.hpp, строка 107 · function

```
iterator boost::asio::ip::basic_address_range::find(const address_v6 & addr) const
```

AST · строки 107–110

```
109 Возвращает addr >= *begin_ && addr < *end_ ? iterator(addr) : end_
```

<a id="sym-1618190"></a>

## boost::asio::ip::bad_address_cast::bad_address_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/bad_address_cast.hpp, строка 37 · function

```
boost::asio::ip::bad_address_cast::bad_address_cast()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1618191"></a>

## boost::asio::ip::bad_address_cast::bad_address_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/bad_address_cast.hpp, строка 40 · function

```
boost::asio::ip::bad_address_cast::bad_address_cast(const bad_address_cast & other)
```

Границы Ctags · строки 40–47

```
46 Пустое тело функции.
```

<a id="sym-1618192"></a>

## boost::asio::ip::bad_address_cast::~bad_address_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/bad_address_cast.hpp, строка 50 · function

```
boost::asio::ip::bad_address_cast::~bad_address_cast()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1618193"></a>

## boost::asio::ip::bad_address_cast::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/bad_address_cast.hpp, строка 53 · function

```
const char * boost::asio::ip::bad_address_cast::what() const
```

AST · строки 53–56

```
55 Возвращает "bad address cast"
```

<a id="sym-1618194"></a>

## boost::asio::ip::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 65 · function

```
boost::asio::ip::basic_endpoint::basic_endpoint()
```

AST · строки 65–68

```
66 Инициализирует — : impl_()
67 Пустое тело функции.
```

<a id="sym-1618195"></a>

## boost::asio::ip::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 86 · function

```
boost::asio::ip::basic_endpoint::basic_endpoint(const InternetProtocol & internet_protocol,port_type port_num)
```

AST · строки 86–90

```
88 Инициализирует — : impl_(internet_protocol.family(), port_num)
89 Пустое тело функции.
```

<a id="sym-1618196"></a>

## boost::asio::ip::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 95 · function

```
boost::asio::ip::basic_endpoint::basic_endpoint(const boost::asio::ip::address & addr,port_type port_num)
```

AST · строки 95–99

```
97 Инициализирует — : impl_(addr, port_num)
98 Пустое тело функции.
```

<a id="sym-1618197"></a>

## boost::asio::ip::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 102 · function

```
boost::asio::ip::basic_endpoint::basic_endpoint(const basic_endpoint & other)
```

AST · строки 102–105

```
103 Инициализирует — : impl_(other.impl_)
104 Пустое тело функции.
```

<a id="sym-1618198"></a>

## boost::asio::ip::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 108 · function

```
boost::asio::ip::basic_endpoint::basic_endpoint(basic_endpoint && other)
```

AST · строки 108–111

```
109 Инициализирует — : impl_(other.impl_)
110 Пустое тело функции.
```

<a id="sym-1618199"></a>

## boost::asio::ip::basic_endpoint::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 114 · function

```
basic_endpoint & boost::asio::ip::basic_endpoint::operator =(const basic_endpoint & other)
```

Границы Ctags · строки 114–118

```
116 Записывает в impl_ значение other.impl_
117 Возвращает *this
```

<a id="sym-1618200"></a>

## boost::asio::ip::basic_endpoint::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 121 · function

```
basic_endpoint & boost::asio::ip::basic_endpoint::operator =(basic_endpoint && other)
```

Границы Ctags · строки 121–125

```
123 Записывает в impl_ значение other.impl_
124 Возвращает *this
```

<a id="sym-1618201"></a>

## boost::asio::ip::basic_endpoint::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 128 · function

```
protocol_type boost::asio::ip::basic_endpoint::protocol() const
```

AST · строки 128–133

```
130 Если (impl_.is_v4())
131   Возвращает InternetProtocol::v4()
132 Возвращает InternetProtocol::v6()
```

<a id="sym-1618202"></a>

## boost::asio::ip::basic_endpoint::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 136 · function

```
data_type * boost::asio::ip::basic_endpoint::data()
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает impl_.data()
```

<a id="sym-1618203"></a>

## boost::asio::ip::basic_endpoint::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 142 · function

```
const data_type * boost::asio::ip::basic_endpoint::data() const
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает impl_.data()
```

<a id="sym-1618204"></a>

## boost::asio::ip::basic_endpoint::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 148 · function

```
std::size_t boost::asio::ip::basic_endpoint::size() const
```

Возвращает результат impl_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает impl_.size()
```

<a id="sym-1618205"></a>

## boost::asio::ip::basic_endpoint::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 154 · function

```
void boost::asio::ip::basic_endpoint::resize(std::size_t new_size)
```

Передаёт управление impl_.resize с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает impl_.resize(new_size)
```

<a id="sym-1618206"></a>

## boost::asio::ip::basic_endpoint::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 160 · function

```
std::size_t boost::asio::ip::basic_endpoint::capacity() const
```

Возвращает результат impl_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает impl_.capacity()
```

<a id="sym-1618207"></a>

## boost::asio::ip::basic_endpoint::port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 167 · function

```
port_type boost::asio::ip::basic_endpoint::port() const
```

Возвращает результат impl_.port без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает impl_.port()
```

<a id="sym-1618208"></a>

## boost::asio::ip::basic_endpoint::port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 174 · function

```
void boost::asio::ip::basic_endpoint::port(port_type port_num)
```

Передаёт управление impl_.port с аргументами port_num. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает impl_.port(port_num)
```

<a id="sym-1618209"></a>

## boost::asio::ip::basic_endpoint::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 180 · function

```
boost::asio::ip::address boost::asio::ip::basic_endpoint::address() const
```

Возвращает результат impl_.address без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает impl_.address()
```

<a id="sym-1618210"></a>

## boost::asio::ip::basic_endpoint::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 186 · function

```
void boost::asio::ip::basic_endpoint::address(const boost::asio::ip::address & addr)
```

Передаёт управление impl_.address с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает impl_.address(addr)
```

<a id="sym-1618211"></a>

## boost::asio::ip::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 192 · function

```
bool boost::asio::ip::operator ==(const basic_endpoint<InternetProtocol> & e1,const basic_endpoint<InternetProtocol> & e2)
```

Результат определяет оператор == для левого операнда e1.impl_ и правого операнда e2.impl_.

AST · строки 192–196

```
195 Возвращает e1.impl_ == e2.impl_
```

<a id="sym-1618212"></a>

## boost::asio::ip::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 199 · function

```
bool boost::asio::ip::operator !=(const basic_endpoint<InternetProtocol> & e1,const basic_endpoint<InternetProtocol> & e2)
```

AST · строки 199–203

```
202 Возвращает !(e1 == e2)
```

<a id="sym-1618213"></a>

## boost::asio::ip::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 206 · function

```
bool boost::asio::ip::operator <(const basic_endpoint<InternetProtocol> & e1,const basic_endpoint<InternetProtocol> & e2)
```

Результат определяет оператор < для левого операнда e1.impl_ и правого операнда e2.impl_.

AST · строки 206–210

```
209 Возвращает e1.impl_ < e2.impl_
```

<a id="sym-1618214"></a>

## boost::asio::ip::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 213 · function

```
bool boost::asio::ip::operator >(const basic_endpoint<InternetProtocol> & e1,const basic_endpoint<InternetProtocol> & e2)
```

Результат определяет оператор < для левого операнда e2.impl_ и правого операнда e1.impl_.

AST · строки 213–217

```
216 Возвращает e2.impl_ < e1.impl_
```

<a id="sym-1618215"></a>

## boost::asio::ip::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 220 · function

```
bool boost::asio::ip::operator <=(const basic_endpoint<InternetProtocol> & e1,const basic_endpoint<InternetProtocol> & e2)
```

AST · строки 220–224

```
223 Возвращает !(e2 < e1)
```

<a id="sym-1618216"></a>

## boost::asio::ip::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 227 · function

```
bool boost::asio::ip::operator >=(const basic_endpoint<InternetProtocol> & e1,const basic_endpoint<InternetProtocol> & e2)
```

AST · строки 227–231

```
230 Возвращает !(e1 < e2)
```

<a id="sym-1618217"></a>

## boost::asio::ip::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 253 · prototype

```
std::basic_ostream<Elem,Traits> & boost::asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const basic_endpoint<InternetProtocol> & endpoint)
```

[Разбор связанной реализации](symbols-1619.md#sym-1618452)

Комментарий исходника

```
Used to output a human-readable string for a specified endpoint.

@param os The output stream to which the string will be written.

@param endpoint The endpoint to be written.

@return The output stream.

@relates boost::asio::ip::basic_endpoint
```

<a id="sym-1618218"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_endpoint.hpp, строка 268 · function

```
std::size_t std::hash::operator ()(const boost::asio::ip::basic_endpoint<InternetProtocol> & ep) const
```

AST · строки 268–275

```
272 Объявляет — std::size_t hash1 = std::hash<boost::asio::ip::address>()(ep.address());
273 Объявляет — std::size_t hash2 = std::hash<unsigned short>()(ep.port());
274 Возвращает hash1 ^ (hash2 + 0x9e3779b9 + (hash1 << 6) + (hash1 >> 2))
```

<a id="sym-1618219"></a>

## boost::asio::ip::basic_resolver::basic_resolver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 100 · function

```
boost::asio::ip::basic_resolver::basic_resolver(const executor_type & ex)
```

AST · строки 100–103

```
101 Инициализирует — : impl_(0, ex)
102 Пустое тело функции.
```

<a id="sym-1618220"></a>

## boost::asio::ip::basic_resolver::basic_resolver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 114 · function

```
boost::asio::ip::basic_resolver::basic_resolver(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 114–120

```
118 Инициализирует — : impl_(0, 0, context)
119 Пустое тело функции.
```

<a id="sym-1618221"></a>

## boost::asio::ip::basic_resolver::basic_resolver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 132 · function

```
boost::asio::ip::basic_resolver::basic_resolver(basic_resolver && other)
```

AST · строки 132–135

```
133 Инициализирует — : impl_(std::move(other.impl_))
134 Пустое тело функции.
```

<a id="sym-1618222"></a>

## boost::asio::ip::basic_resolver::basic_resolver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 152 · function

```
boost::asio::ip::basic_resolver::basic_resolver(basic_resolver<InternetProtocol,Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 152–158

```
156 Инициализирует — : impl_(std::move(other.impl_))
157 Пустое тело функции.
```

<a id="sym-1618223"></a>

## boost::asio::ip::basic_resolver::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 172 · function

```
basic_resolver & boost::asio::ip::basic_resolver::operator =(basic_resolver && other)
```

Границы Ctags · строки 172–176

```
174 Записывает в impl_ значение std::move(other.impl_)
175 Возвращает *this
```

<a id="sym-1618224"></a>

## boost::asio::ip::basic_resolver::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 194 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_resolver &> boost::asio::ip::basic_resolver::operator =(basic_resolver<InternetProtocol,Executor1> && other)
```

AST · строки 194–199

```
196 Объявляет — basic_resolver tmp(std::move(other));
197 Записывает в impl_ значение std::move(tmp.impl_)
198 Возвращает *this
```

<a id="sym-1618225"></a>

## boost::asio::ip::basic_resolver::~basic_resolver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 207 · function

```
boost::asio::ip::basic_resolver::~basic_resolver()
```

AST · строки 207–209

```
208 Пустое тело функции.
```

<a id="sym-1618226"></a>

## boost::asio::ip::basic_resolver::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 212 · function

```
executor_type boost::asio::ip::basic_resolver::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает impl_.get_executor()
```

<a id="sym-1618227"></a>

## boost::asio::ip::basic_resolver::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 223 · function

```
void boost::asio::ip::basic_resolver::cancel()
```

AST · строки 223–226

```
225 Возвращает impl_.get_service().cancel(impl_.get_implementation())
```

<a id="sym-1618228"></a>

## boost::asio::ip::basic_resolver::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 261 · function

```
results_type boost::asio::ip::basic_resolver::resolve(BOOST_ASIO_STRING_VIEW_PARAM host,BOOST_ASIO_STRING_VIEW_PARAM service)
```

AST · строки 261–265

```
264 Возвращает resolve(host, service, resolver_base::flags())
```

<a id="sym-1618229"></a>

## boost::asio::ip::basic_resolver::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 300 · function

```
results_type boost::asio::ip::basic_resolver::resolve(BOOST_ASIO_STRING_VIEW_PARAM host,BOOST_ASIO_STRING_VIEW_PARAM service,boost::system::error_code & ec)
```

AST · строки 300–304

```
303 Возвращает resolve(host, service, resolver_base::flags(), ec)
```

<a id="sym-1618230"></a>

## boost::asio::ip::basic_resolver::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 344 · function

```
results_type boost::asio::ip::basic_resolver::resolve(BOOST_ASIO_STRING_VIEW_PARAM host,BOOST_ASIO_STRING_VIEW_PARAM service,resolver_base::flags resolve_flags)
```

AST · строки 344–354

```
347 Объявляет — boost::system::error_code ec;
348 Объявляет — basic_resolver_query<protocol_type> q(static_cast<std::string>(host), static_cast<std::string>(service), resolve_flags);
350 Объявляет — results_type r = impl_.get_service().resolve( impl_.get_implementation(), q, ec);
352 Вызывает boost::asio::detail::throw_error(ec, "resolve")
353 Возвращает r
```

<a id="sym-1618231"></a>

## boost::asio::ip::basic_resolver::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 394 · function

```
results_type boost::asio::ip::basic_resolver::resolve(BOOST_ASIO_STRING_VIEW_PARAM host,BOOST_ASIO_STRING_VIEW_PARAM service,resolver_base::flags resolve_flags,boost::system::error_code & ec)
```

AST · строки 394–401

```
398 Объявляет — basic_resolver_query<protocol_type> q(static_cast<std::string>(host), static_cast<std::string>(service), resolve_flags);
400 Возвращает impl_.get_service().resolve(impl_.get_implementation(), q, ec)
```

<a id="sym-1618232"></a>

## boost::asio::ip::basic_resolver::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 439 · function

```
results_type boost::asio::ip::basic_resolver::resolve(const protocol_type & protocol,BOOST_ASIO_STRING_VIEW_PARAM host,BOOST_ASIO_STRING_VIEW_PARAM service)
```

AST · строки 439–443

```
442 Возвращает resolve(protocol, host, service, resolver_base::flags())
```

<a id="sym-1618233"></a>

## boost::asio::ip::basic_resolver::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 481 · function

```
results_type boost::asio::ip::basic_resolver::resolve(const protocol_type & protocol,BOOST_ASIO_STRING_VIEW_PARAM host,BOOST_ASIO_STRING_VIEW_PARAM service,boost::system::error_code & ec)
```

AST · строки 481–486

```
485 Возвращает resolve(protocol, host, service, resolver_base::flags(), ec)
```

<a id="sym-1618234"></a>

## boost::asio::ip::basic_resolver::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 529 · function

```
results_type boost::asio::ip::basic_resolver::resolve(const protocol_type & protocol,BOOST_ASIO_STRING_VIEW_PARAM host,BOOST_ASIO_STRING_VIEW_PARAM service,resolver_base::flags resolve_flags)
```

AST · строки 529–541

```
533 Объявляет — boost::system::error_code ec;
534 Объявляет — basic_resolver_query<protocol_type> q( protocol, static_cast<std::string>(host), static_cast<std::string>(service), resolve_flags);
537 Объявляет — results_type r = impl_.get_service().resolve( impl_.get_implementation(), q, ec);
539 Вызывает boost::asio::detail::throw_error(ec, "resolve")
540 Возвращает r
```

<a id="sym-1618235"></a>

## boost::asio::ip::basic_resolver::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 584 · function

```
results_type boost::asio::ip::basic_resolver::resolve(const protocol_type & protocol,BOOST_ASIO_STRING_VIEW_PARAM host,BOOST_ASIO_STRING_VIEW_PARAM service,resolver_base::flags resolve_flags,boost::system::error_code & ec)
```

AST · строки 584–592

```
588 Объявляет — basic_resolver_query<protocol_type> q( protocol, static_cast<std::string>(host), static_cast<std::string>(service), resolve_flags);
591 Возвращает impl_.get_service().resolve(impl_.get_implementation(), q, ec)
```

<a id="sym-1618236"></a>

## boost::asio::ip::basic_resolver::async_resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 644 · function

```
decltype(boost::asio::async_initiate<ResolveToken,void (boost::system::error_code,results_type)> (declval<initiate_async_resolve> (),token,declval<basic_resolver_query<protocol_type> &> ())) boost::asio::ip::basic_resolver::async_resolve(BOOST_ASIO_STRING_VIEW_PARAM host,BOOST_ASIO_STRING_VIEW_PARAM service,ResolveToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 644–655

```
653 Возвращает async_resolve(host, service, resolver_base::flags(), static_cast<ResolveToken&&>(token))
```

<a id="sym-1618237"></a>

## boost::asio::ip::basic_resolver::async_resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 713 · function

```
decltype(boost::asio::async_initiate<ResolveToken,void (boost::system::error_code,results_type)> (declval<initiate_async_resolve> (),token,declval<basic_resolver_query<protocol_type> &> ())) boost::asio::ip::basic_resolver::async_resolve(BOOST_ASIO_STRING_VIEW_PARAM host,BOOST_ASIO_STRING_VIEW_PARAM service,resolver_base::flags resolve_flags,ResolveToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 713–728

```
722 Объявляет — basic_resolver_query<protocol_type> q(static_cast<std::string>(host), static_cast<std::string>(service), resolve_flags);
725 Возвращает boost::asio::async_initiate<ResolveToken, void (boost::system::error_code, results_type)>( initiate_async_resolve(this), token, q)
```

<a id="sym-1618238"></a>

## boost::asio::ip::basic_resolver::async_resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 784 · function

```
decltype(boost::asio::async_initiate<ResolveToken,void (boost::system::error_code,results_type)> (declval<initiate_async_resolve> (),token,declval<basic_resolver_query<protocol_type> &> ())) boost::asio::ip::basic_resolver::async_resolve(const protocol_type & protocol,BOOST_ASIO_STRING_VIEW_PARAM host,BOOST_ASIO_STRING_VIEW_PARAM service,ResolveToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 784–795

```
793 Возвращает async_resolve(protocol, host, service, resolver_base::flags(), static_cast<ResolveToken&&>(token))
```

<a id="sym-1618239"></a>

## boost::asio::ip::basic_resolver::async_resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 856 · function

```
decltype(boost::asio::async_initiate<ResolveToken,void (boost::system::error_code,results_type)> (declval<initiate_async_resolve> (),token,declval<basic_resolver_query<protocol_type> &> ())) boost::asio::ip::basic_resolver::async_resolve(const protocol_type & protocol,BOOST_ASIO_STRING_VIEW_PARAM host,BOOST_ASIO_STRING_VIEW_PARAM service,resolver_base::flags resolve_flags,ResolveToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 856–873

```
866 Объявляет — basic_resolver_query<protocol_type> q( protocol, static_cast<std::string>(host), static_cast<std::string>(service), resolve_flags);
870 Возвращает boost::asio::async_initiate<ResolveToken, void (boost::system::error_code, results_type)>( initiate_async_resolve(this), token, q)
```

<a id="sym-1618240"></a>

## boost::asio::ip::basic_resolver::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 889 · function

```
results_type boost::asio::ip::basic_resolver::resolve(const endpoint_type & e)
```

AST · строки 889–896

```
891 Объявляет — boost::system::error_code ec;
892 Объявляет — results_type i = impl_.get_service().resolve( impl_.get_implementation(), e, ec);
894 Вызывает boost::asio::detail::throw_error(ec, "resolve")
895 Возвращает i
```

<a id="sym-1618241"></a>

## boost::asio::ip::basic_resolver::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 912 · function

```
results_type boost::asio::ip::basic_resolver::resolve(const endpoint_type & e,boost::system::error_code & ec)
```

AST · строки 912–915

```
914 Возвращает impl_.get_service().resolve(impl_.get_implementation(), e, ec)
```

<a id="sym-1618242"></a>

## boost::asio::ip::basic_resolver::async_resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 950 · function

```
decltype(boost::asio::async_initiate<ResolveToken,void (boost::system::error_code,results_type)> (declval<initiate_async_resolve> (),token,e)) boost::asio::ip::basic_resolver::async_resolve(const endpoint_type & e,ResolveToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 950–960

```
957 Возвращает boost::asio::async_initiate<ResolveToken, void (boost::system::error_code, results_type)>( initiate_async_resolve(this), token, e)
```

<a id="sym-1618243"></a>

## boost::asio::ip::basic_resolver::basic_resolver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 964 · prototype

```
boost::asio::ip::basic_resolver::basic_resolver(const basic_resolver &)
```

Явное объявление · строки 964–964

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1618244"></a>

## boost::asio::ip::basic_resolver::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 965 · prototype

```
basic_resolver & boost::asio::ip::basic_resolver::operator =(const basic_resolver &)
```

Явное объявление · строки 965–965

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1618245"></a>

## boost::asio::ip::basic_resolver::initiate_async_resolve::initiate_async_resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 972 · function

```
boost::asio::ip::basic_resolver::initiate_async_resolve::initiate_async_resolve(basic_resolver * self)
```

AST · строки 972–975

```
973 Инициализирует — : self_(self)
974 Пустое тело функции.
```

<a id="sym-1618246"></a>

## boost::asio::ip::basic_resolver::initiate_async_resolve::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 977 · function

```
executor_type boost::asio::ip::basic_resolver::initiate_async_resolve::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 977–980

```
979 Возвращает self_->get_executor()
```

<a id="sym-1618247"></a>

## boost::asio::ip::basic_resolver::initiate_async_resolve::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver.hpp, строка 983 · function

```
void boost::asio::ip::basic_resolver::initiate_async_resolve::operator ()(ResolveHandler && handler,const Query & q) const
```

AST с фрагментами · строки 983–995

```
988 Вызывает BOOST_ASIO_RESOLVE_HANDLER_CHECK( ResolveHandler, handler, results_type)
989 Операция — type_check
991 Объявляет — boost::asio::detail::non_const_lvalue<ResolveHandler> handler2(handler);
992 Вызывает self_->impl_.get_service().async_resolve( self_->impl_.get_implementation(), q, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1618248"></a>

## boost::asio::ip::basic_resolver_entry::basic_resolver_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_entry.hpp, строка 48 · function

```
boost::asio::ip::basic_resolver_entry::basic_resolver_entry()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1618249"></a>

## boost::asio::ip::basic_resolver_entry::basic_resolver_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_entry.hpp, строка 53 · function

```
boost::asio::ip::basic_resolver_entry::basic_resolver_entry(const endpoint_type & ep,BOOST_ASIO_STRING_VIEW_PARAM host,BOOST_ASIO_STRING_VIEW_PARAM service)
```

AST · строки 53–59

```
55 Инициализирует — : endpoint_(ep), host_name_(static_cast<std::string>(host)), service_name_(static_cast<std::string>(service))
58 Пустое тело функции.
```

<a id="sym-1618250"></a>

## boost::asio::ip::basic_resolver_entry::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_entry.hpp, строка 62 · function

```
endpoint_type boost::asio::ip::basic_resolver_entry::endpoint() const
```

AST · строки 62–65

```
64 Возвращает endpoint_
```

<a id="sym-1618251"></a>

## boost::asio::ip::basic_resolver_entry::operator endpoint_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_entry.hpp, строка 68 · function

```
boost::asio::ip::basic_resolver_entry::operator endpoint_type() const
```

Границы Ctags · строки 68–71

```
70 Возвращает endpoint_
```

<a id="sym-1618252"></a>

## boost::asio::ip::basic_resolver_entry::host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_entry.hpp, строка 74 · function

```
std::string boost::asio::ip::basic_resolver_entry::host_name() const
```

AST · строки 74–77

```
76 Возвращает host_name_
```

<a id="sym-1618253"></a>

## boost::asio::ip::basic_resolver_entry::host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_entry.hpp, строка 81 · function

```
std::basic_string<char,std::char_traits<char>,Allocator> boost::asio::ip::basic_resolver_entry::host_name(const Allocator & alloc=Allocator ()) const
```

AST · строки 81–86

```
84 Возвращает std::basic_string<char, std::char_traits<char>, Allocator>( host_name_.c_str(), alloc)
```

<a id="sym-1618254"></a>

## boost::asio::ip::basic_resolver_entry::service_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_entry.hpp, строка 89 · function

```
std::string boost::asio::ip::basic_resolver_entry::service_name() const
```

AST · строки 89–92

```
91 Возвращает service_name_
```

<a id="sym-1618255"></a>

## boost::asio::ip::basic_resolver_entry::service_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_entry.hpp, строка 96 · function

```
std::basic_string<char,std::char_traits<char>,Allocator> boost::asio::ip::basic_resolver_entry::service_name(const Allocator & alloc=Allocator ()) const
```

AST · строки 96–101

```
99 Возвращает std::basic_string<char, std::char_traits<char>, Allocator>( service_name_.c_str(), alloc)
```

<a id="sym-1618256"></a>

## boost::asio::ip::basic_resolver_iterator::basic_resolver_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 71 · function

```
boost::asio::ip::basic_resolver_iterator::basic_resolver_iterator()
```

AST · строки 71–74

```
72 Инициализирует — : index_(0)
73 Пустое тело функции.
```

<a id="sym-1618257"></a>

## boost::asio::ip::basic_resolver_iterator::basic_resolver_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 77 · function

```
boost::asio::ip::basic_resolver_iterator::basic_resolver_iterator(const basic_resolver_iterator & other)
```

AST · строки 77–81

```
78 Инициализирует — : values_(other.values_), index_(other.index_)
80 Пустое тело функции.
```

<a id="sym-1618258"></a>

## boost::asio::ip::basic_resolver_iterator::basic_resolver_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 84 · function

```
boost::asio::ip::basic_resolver_iterator::basic_resolver_iterator(basic_resolver_iterator && other)
```

AST · строки 84–89

```
85 Инициализирует — : values_(static_cast<values_ptr_type&&>(other.values_)), index_(other.index_)
88 Записывает в other.index_ значение 0
```

<a id="sym-1618259"></a>

## boost::asio::ip::basic_resolver_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 92 · function

```
basic_resolver_iterator & boost::asio::ip::basic_resolver_iterator::operator =(const basic_resolver_iterator & other)
```

Границы Ctags · строки 92–97

```
94 Записывает в values_ значение other.values_
95 Записывает в index_ значение other.index_
96 Возвращает *this
```

<a id="sym-1618260"></a>

## boost::asio::ip::basic_resolver_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 100 · function

```
basic_resolver_iterator & boost::asio::ip::basic_resolver_iterator::operator =(basic_resolver_iterator && other)
```

Границы Ctags · строки 100–110

```
102 Если (this != &other)
104   Записывает в values_ значение static_cast<values_ptr_type&&>(other.values_)
105   Записывает в index_ значение other.index_
106   Записывает в other.index_ значение 0
109 Возвращает *this
```

<a id="sym-1618261"></a>

## boost::asio::ip::basic_resolver_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 113 · function

```
const basic_resolver_entry<InternetProtocol> & boost::asio::ip::basic_resolver_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 113–116

```
115 Возвращает dereference()
```

<a id="sym-1618262"></a>

## boost::asio::ip::basic_resolver_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 119 · function

```
const basic_resolver_entry<InternetProtocol> * boost::asio::ip::basic_resolver_iterator::operator ->() const
```

AST · строки 119–122

```
121 Возвращает &dereference()
```

<a id="sym-1618263"></a>

## boost::asio::ip::basic_resolver_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 125 · function

```
basic_resolver_iterator & boost::asio::ip::basic_resolver_iterator::operator ++()
```

Границы Ctags · строки 125–129

```
127 Вызывает increment()
128 Возвращает *this
```

<a id="sym-1618264"></a>

## boost::asio::ip::basic_resolver_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 132 · function

```
basic_resolver_iterator boost::asio::ip::basic_resolver_iterator::operator ++(int)
```

AST · строки 132–137

```
134 Объявляет — basic_resolver_iterator tmp(*this);
135 Операция — ++*this
136 Возвращает tmp
```

<a id="sym-1618265"></a>

## boost::asio::ip::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 140 · function

```
bool boost::asio::ip::operator ==(const basic_resolver_iterator & a,const basic_resolver_iterator & b)
```

Возвращает результат a.equal с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–144

```
143 Возвращает a.equal(b)
```

<a id="sym-1618266"></a>

## boost::asio::ip::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 147 · function

```
bool boost::asio::ip::operator !=(const basic_resolver_iterator & a,const basic_resolver_iterator & b)
```

AST · строки 147–151

```
150 Возвращает !a.equal(b)
```

<a id="sym-1618267"></a>

## boost::asio::ip::basic_resolver_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 154 · function

```
void boost::asio::ip::basic_resolver_iterator::increment()
```

AST · строки 154–162

```
156 Если (++index_ == values_->size())
159   Вызывает values_.reset()
160   Записывает в index_ значение 0
```

<a id="sym-1618268"></a>

## boost::asio::ip::basic_resolver_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 164 · function

```
bool boost::asio::ip::basic_resolver_iterator::equal(const basic_resolver_iterator & other) const
```

AST · строки 164–171

```
166 Если (!values_ && !other.values_)
167   Возвращает true
168 Если (values_ != other.values_)
169   Возвращает false
170 Возвращает index_ == other.index_
```

<a id="sym-1618269"></a>

## boost::asio::ip::basic_resolver_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_iterator.hpp, строка 173 · function

```
const basic_resolver_entry<InternetProtocol> & boost::asio::ip::basic_resolver_iterator::dereference() const
```

Границы Ctags · строки 173–176

```
175 Возвращает (*values_)[index_]
```

<a id="sym-1618270"></a>

## boost::asio::ip::basic_resolver_query::basic_resolver_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_query.hpp, строка 63 · function

```
boost::asio::ip::basic_resolver_query::basic_resolver_query(const std::string & service,resolver_query_base::flags resolve_flags=passive|address_configured)
```

AST · строки 63–78

```
65 Инициализирует — : hints_(), host_name_(), service_name_(service)
69 Объявляет — typename InternetProtocol::endpoint endpoint;
70 Записывает в hints_.ai_flags значение static_cast<int>(resolve_flags)
71 Записывает в hints_.ai_family значение PF_UNSPEC
72 Записывает в hints_.ai_socktype значение endpoint.protocol().type()
73 Записывает в hints_.ai_protocol значение endpoint.protocol().protocol()
74 Записывает в hints_.ai_addrlen значение 0
75 Записывает в hints_.ai_canonname значение 0
76 Записывает в hints_.ai_addr значение 0
77 Записывает в hints_.ai_next значение 0
```

<a id="sym-1618271"></a>

## boost::asio::ip::basic_resolver_query::basic_resolver_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_query.hpp, строка 100 · function

```
boost::asio::ip::basic_resolver_query::basic_resolver_query(const protocol_type & protocol,const std::string & service,resolver_query_base::flags resolve_flags=passive|address_configured)
```

AST · строки 100–115

```
103 Инициализирует — : hints_(), host_name_(), service_name_(service)
107 Записывает в hints_.ai_flags значение static_cast<int>(resolve_flags)
108 Записывает в hints_.ai_family значение protocol.family()
109 Записывает в hints_.ai_socktype значение protocol.type()
110 Записывает в hints_.ai_protocol значение protocol.protocol()
111 Записывает в hints_.ai_addrlen значение 0
112 Записывает в hints_.ai_canonname значение 0
113 Записывает в hints_.ai_addr значение 0
114 Записывает в hints_.ai_next значение 0
```

<a id="sym-1618272"></a>

## boost::asio::ip::basic_resolver_query::basic_resolver_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_query.hpp, строка 148 · function

```
boost::asio::ip::basic_resolver_query::basic_resolver_query(const std::string & host,const std::string & service,resolver_query_base::flags resolve_flags=address_configured)
```

AST · строки 148–163

```
150 Инициализирует — : hints_(), host_name_(host), service_name_(service)
154 Объявляет — typename InternetProtocol::endpoint endpoint;
155 Записывает в hints_.ai_flags значение static_cast<int>(resolve_flags)
156 Записывает в hints_.ai_family значение BOOST_ASIO_OS_DEF(AF_UNSPEC)
157 Записывает в hints_.ai_socktype значение endpoint.protocol().type()
158 Записывает в hints_.ai_protocol значение endpoint.protocol().protocol()
159 Записывает в hints_.ai_addrlen значение 0
160 Записывает в hints_.ai_canonname значение 0
161 Записывает в hints_.ai_addr значение 0
162 Записывает в hints_.ai_next значение 0
```

<a id="sym-1618273"></a>

## boost::asio::ip::basic_resolver_query::basic_resolver_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_query.hpp, строка 199 · function

```
boost::asio::ip::basic_resolver_query::basic_resolver_query(const protocol_type & protocol,const std::string & host,const std::string & service,resolver_query_base::flags resolve_flags=address_configured)
```

AST · строки 199–214

```
202 Инициализирует — : hints_(), host_name_(host), service_name_(service)
206 Записывает в hints_.ai_flags значение static_cast<int>(resolve_flags)
207 Записывает в hints_.ai_family значение protocol.family()
208 Записывает в hints_.ai_socktype значение protocol.type()
209 Записывает в hints_.ai_protocol значение protocol.protocol()
210 Записывает в hints_.ai_addrlen значение 0
211 Записывает в hints_.ai_canonname значение 0
212 Записывает в hints_.ai_addr значение 0
213 Записывает в hints_.ai_next значение 0
```

<a id="sym-1618274"></a>

## boost::asio::ip::basic_resolver_query::basic_resolver_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_query.hpp, строка 217 · function

```
boost::asio::ip::basic_resolver_query::basic_resolver_query(const basic_resolver_query & other)
```

AST · строки 217–222

```
218 Инициализирует — : hints_(other.hints_), host_name_(other.host_name_), service_name_(other.service_name_)
221 Пустое тело функции.
```

<a id="sym-1618275"></a>

## boost::asio::ip::basic_resolver_query::basic_resolver_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_query.hpp, строка 225 · function

```
boost::asio::ip::basic_resolver_query::basic_resolver_query(basic_resolver_query && other)
```

AST · строки 225–230

```
226 Инициализирует — : hints_(other.hints_), host_name_(static_cast<std::string&&>(other.host_name_)), service_name_(static_cast<std::string&&>(other.service_name_))
229 Пустое тело функции.
```

<a id="sym-1618276"></a>

## boost::asio::ip::basic_resolver_query::hints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_query.hpp, строка 233 · function

```
const boost::asio::detail::addrinfo_type & boost::asio::ip::basic_resolver_query::hints() const
```

Границы Ctags · строки 233–236

```
235 Возвращает hints_
```

<a id="sym-1618277"></a>

## boost::asio::ip::basic_resolver_query::host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_query.hpp, строка 239 · function

```
std::string boost::asio::ip::basic_resolver_query::host_name() const
```

AST · строки 239–242

```
241 Возвращает host_name_
```

<a id="sym-1618278"></a>

## boost::asio::ip::basic_resolver_query::service_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_query.hpp, строка 245 · function

```
std::string boost::asio::ip::basic_resolver_query::service_name() const
```

AST · строки 245–248

```
247 Возвращает service_name_
```

<a id="sym-1618279"></a>

## boost::asio::ip::basic_resolver_results::basic_resolver_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 83 · function

```
boost::asio::ip::basic_resolver_results::basic_resolver_results()
```

AST · строки 83–85

```
84 Пустое тело функции.
```

<a id="sym-1618280"></a>

## boost::asio::ip::basic_resolver_results::basic_resolver_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 88 · function

```
boost::asio::ip::basic_resolver_results::basic_resolver_results(const basic_resolver_results & other)
```

AST · строки 88–91

```
89 Инициализирует — : basic_resolver_iterator<InternetProtocol>(other)
90 Пустое тело функции.
```

<a id="sym-1618281"></a>

## boost::asio::ip::basic_resolver_results::basic_resolver_results

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 94 · function

```
boost::asio::ip::basic_resolver_results::basic_resolver_results(basic_resolver_results && other)
```

AST · строки 94–98

```
95 Инициализирует — : basic_resolver_iterator<InternetProtocol>( static_cast<basic_resolver_results&&>(other))
97 Пустое тело функции.
```

<a id="sym-1618282"></a>

## boost::asio::ip::basic_resolver_results::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 101 · function

```
basic_resolver_results & boost::asio::ip::basic_resolver_results::operator =(const basic_resolver_results & other)
```

Границы Ctags · строки 101–105

```
103 Вызывает basic_resolver_iterator<InternetProtocol>::operator=(other)
104 Возвращает *this
```

<a id="sym-1618283"></a>

## boost::asio::ip::basic_resolver_results::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 108 · function

```
basic_resolver_results & boost::asio::ip::basic_resolver_results::operator =(basic_resolver_results && other)
```

Границы Ctags · строки 108–113

```
110 Вызывает basic_resolver_iterator<InternetProtocol>::operator=( static_cast<basic_resolver_results&&>(other))
112 Возвращает *this
```

<a id="sym-1618284"></a>

## boost::asio::ip::basic_resolver_results::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 117 · function

```
basic_resolver_results boost::asio::ip::basic_resolver_results::create(boost::asio::detail::addrinfo_type * address_info,const std::string & host_name,const std::string & service_name)
```

AST · строки 117–149

```
121 Объявляет — basic_resolver_results results;
122 Если (!address_info)
123   Возвращает results
125 Объявляет — std::string actual_host_name = host_name;
126 Если (address_info->ai_canonname)
127   Записывает в actual_host_name значение address_info->ai_canonname
129 Вызывает results.values_.reset(new values_type)
131 Цикл с условием — while (address_info)
133   Если (address_info->ai_family == BOOST_ASIO_OS_DEF(AF_INET) || address_info->ai_family == BOOST_ASIO_OS_DEF(AF_INET6))
136     Объявляет — using namespace std;
137     Объявляет — typename InternetProtocol::endpoint endpoint;
138     Вызывает endpoint.resize(static_cast<std::size_t>(address_info->ai_addrlen))
139     Вызывает memcpy(endpoint.data(), address_info->ai_addr, address_info->ai_addrlen)
141     Вызывает results.values_->push_back( basic_resolver_entry<InternetProtocol>(endpoint, actual_host_name, service_name))
145   Записывает в address_info значение address_info->ai_next
148 Возвращает results
```

<a id="sym-1618285"></a>

## boost::asio::ip::basic_resolver_results::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 152 · function

```
basic_resolver_results boost::asio::ip::basic_resolver_results::create(const endpoint_type & endpoint,const std::string & host_name,const std::string & service_name)
```

AST · строки 152–161

```
155 Объявляет — basic_resolver_results results;
156 Вызывает results.values_.reset(new values_type)
157 Вызывает results.values_->push_back( basic_resolver_entry<InternetProtocol>( endpoint, host_name, service_name))
160 Возвращает results
```

<a id="sym-1618286"></a>

## boost::asio::ip::basic_resolver_results::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 165 · function

```
basic_resolver_results boost::asio::ip::basic_resolver_results::create(EndpointIterator begin,EndpointIterator end,const std::string & host_name,const std::string & service_name)
```

AST · строки 165–181

```
169 Объявляет — basic_resolver_results results;
170 Если (begin != end)
172   Вызывает results.values_.reset(new values_type)
173   Цикл — for (EndpointIterator ep_iter = begin; ep_iter != end; ++ep_iter)
175     Вызывает results.values_->push_back( basic_resolver_entry<InternetProtocol>( *ep_iter, host_name, service_name))
180 Возвращает results
```

<a id="sym-1618287"></a>

## boost::asio::ip::basic_resolver_results::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 194 · prototype

```
results.values_. boost::asio::ip::basic_resolver_results::reset(new values_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618288"></a>

## boost::asio::ip::basic_resolver_results::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 226 · function

```
size_type boost::asio::ip::basic_resolver_results::size() const
```

AST · строки 226–229

```
228 Возвращает this->values_ ? this->values_->size() : 0
```

<a id="sym-1618289"></a>

## boost::asio::ip::basic_resolver_results::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 232 · function

```
size_type boost::asio::ip::basic_resolver_results::max_size() const
```

AST · строки 232–235

```
234 Возвращает this->values_ ? this->values_->max_size() : values_type().max_size()
```

<a id="sym-1618290"></a>

## boost::asio::ip::basic_resolver_results::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 238 · function

```
bool boost::asio::ip::basic_resolver_results::empty() const
```

AST · строки 238–241

```
240 Возвращает this->values_ ? this->values_->empty() : true
```

<a id="sym-1618291"></a>

## boost::asio::ip::basic_resolver_results::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 244 · function

```
const_iterator boost::asio::ip::basic_resolver_results::begin() const
```

AST · строки 244–249

```
246 Объявляет — basic_resolver_results tmp(*this);
247 Записывает в tmp.index_ значение 0
248 Возвращает static_cast<basic_resolver_results&&>(tmp)
```

<a id="sym-1618292"></a>

## boost::asio::ip::basic_resolver_results::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 252 · function

```
const_iterator boost::asio::ip::basic_resolver_results::end() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает const_iterator()
```

<a id="sym-1618293"></a>

## boost::asio::ip::basic_resolver_results::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 258 · function

```
const_iterator boost::asio::ip::basic_resolver_results::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает begin()
```

<a id="sym-1618294"></a>

## boost::asio::ip::basic_resolver_results::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 264 · function

```
const_iterator boost::asio::ip::basic_resolver_results::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает end()
```

<a id="sym-1618295"></a>

## boost::asio::ip::basic_resolver_results::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 270 · function

```
void boost::asio::ip::basic_resolver_results::swap(basic_resolver_results & that)
```

AST · строки 270–279

```
272 Если (this != &that)
274   Вызывает this->values_.swap(that.values_)
275   Объявляет — std::size_t index = this->index_;
276   Записывает в this->index_ значение that.index_
277   Записывает в that.index_ значение index
```

<a id="sym-1618296"></a>

## boost::asio::ip::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 282 · function

```
bool boost::asio::ip::operator ==(const basic_resolver_results & a,const basic_resolver_results & b)
```

Возвращает результат a.equal с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–286

```
285 Возвращает a.equal(b)
```

<a id="sym-1618297"></a>

## boost::asio::ip::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/basic_resolver_results.hpp, строка 289 · function

```
bool boost::asio::ip::operator !=(const basic_resolver_results & a,const basic_resolver_results & b)
```

AST · строки 289–293

```
292 Возвращает !a.equal(b)
```

<a id="sym-1618298"></a>

## boost::asio::ip::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 37 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::detail::endpoint::endpoint()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1618299"></a>

## boost::asio::ip::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 40 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::detail::endpoint::endpoint(int family,unsigned short port_num)
```

Комментарий исходника

```
Construct an endpoint using a family and port number.
```

<a id="sym-1618300"></a>

## boost::asio::ip::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 44 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::detail::endpoint::endpoint(const boost::asio::ip::address & addr,unsigned short port_num)
```

Комментарий исходника

```
Construct an endpoint using an address and port number.
```

<a id="sym-1618301"></a>

## boost::asio::ip::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 48 · function

```
boost::asio::ip::detail::endpoint::endpoint(const endpoint & other)
```

AST · строки 48–51

```
49 Инициализирует — : data_(other.data_)
50 Пустое тело функции.
```

<a id="sym-1618302"></a>

## boost::asio::ip::detail::endpoint::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 54 · function

```
endpoint & boost::asio::ip::detail::endpoint::operator =(const endpoint & other)
```

Границы Ctags · строки 54–58

```
56 Записывает в data_ значение other.data_
57 Возвращает *this
```

<a id="sym-1618303"></a>

## boost::asio::ip::detail::endpoint::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 61 · function

```
boost::asio::detail::socket_addr_type * boost::asio::ip::detail::endpoint::data()
```

Применяет унарный оператор & к data_.base и возвращает результат.

AST · строки 61–64

```
63 Возвращает &data_.base
```

<a id="sym-1618304"></a>

## boost::asio::ip::detail::endpoint::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 67 · function

```
const boost::asio::detail::socket_addr_type * boost::asio::ip::detail::endpoint::data() const
```

Применяет унарный оператор & к data_.base и возвращает результат.

AST · строки 67–70

```
69 Возвращает &data_.base
```

<a id="sym-1618305"></a>

## boost::asio::ip::detail::endpoint::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 73 · function

```
std::size_t boost::asio::ip::detail::endpoint::size() const
```

AST · строки 73–79

```
75 Если (is_v4())
76   Возвращает sizeof(boost::asio::detail::sockaddr_in4_type)
77 Иначе
78   Возвращает sizeof(boost::asio::detail::sockaddr_in6_type)
```

<a id="sym-1618306"></a>

## boost::asio::ip::detail::endpoint::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 82 · prototype

```
BOOST_ASIO_DECL void boost::asio::ip::detail::endpoint::resize(std::size_t new_size)
```

Комментарий исходника

```
Set the underlying size of the endpoint in the native type.
```

<a id="sym-1618307"></a>

## boost::asio::ip::detail::endpoint::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 85 · function

```
std::size_t boost::asio::ip::detail::endpoint::capacity() const
```

Возвращает результат sizeof с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает sizeof(data_)
```

<a id="sym-1618308"></a>

## boost::asio::ip::detail::endpoint::port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 91 · prototype

```
BOOST_ASIO_DECL unsigned short boost::asio::ip::detail::endpoint::port() const
```

Комментарий исходника

```
Get the port associated with the endpoint.
```

<a id="sym-1618309"></a>

## boost::asio::ip::detail::endpoint::port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 94 · prototype

```
BOOST_ASIO_DECL void boost::asio::ip::detail::endpoint::port(unsigned short port_num)
```

Комментарий исходника

```
Set the port associated with the endpoint.
```

<a id="sym-1618310"></a>

## boost::asio::ip::detail::endpoint::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 97 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::address boost::asio::ip::detail::endpoint::address() const
```

Комментарий исходника

```
Get the IP address associated with the endpoint.
```

<a id="sym-1618311"></a>

## boost::asio::ip::detail::endpoint::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 100 · prototype

```
BOOST_ASIO_DECL void boost::asio::ip::detail::endpoint::address(const boost::asio::ip::address & addr)
```

Комментарий исходника

```
Set the IP address associated with the endpoint.
```

<a id="sym-1618312"></a>

## boost::asio::ip::detail::endpoint::is_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 112 · function

```
bool boost::asio::ip::detail::endpoint::is_v4() const
```

AST · строки 112–115

```
114 Возвращает data_.base.sa_family == BOOST_ASIO_OS_DEF(AF_INET)
```

<a id="sym-1618313"></a>

## boost::asio::ip::detail::endpoint::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/endpoint.hpp, строка 119 · prototype

```
BOOST_ASIO_DECL std::string boost::asio::ip::detail::endpoint::to_string() const
```

Комментарий исходника

```
Convert to a string.
```

<a id="sym-1618314"></a>

## boost::asio::ip::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/impl/endpoint.ipp, строка 35 · function

```
boost::asio::ip::detail::endpoint::endpoint()
```

AST · строки 35–41

```
36 Инициализирует — : data_()
38 Записывает в data_.v4.sin_family значение BOOST_ASIO_OS_DEF(AF_INET)
39 Записывает в data_.v4.sin_port значение 0
40 Записывает в data_.v4.sin_addr.s_addr значение BOOST_ASIO_OS_DEF(INADDR_ANY)
```

<a id="sym-1618315"></a>

## boost::asio::ip::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/impl/endpoint.ipp, строка 43 · function

```
boost::asio::ip::detail::endpoint::endpoint(int family,unsigned short port_num)
```

AST · строки 43–70

```
44 Инициализирует — : data_()
46 Объявляет — using namespace std;
47 Если (family == BOOST_ASIO_OS_DEF(AF_INET))
49   Записывает в data_.v4.sin_family значение BOOST_ASIO_OS_DEF(AF_INET)
50   Записывает в data_.v4.sin_port значение boost::asio::detail::socket_ops::host_to_network_short(port_num)
52   Записывает в data_.v4.sin_addr.s_addr значение BOOST_ASIO_OS_DEF(INADDR_ANY)
54 Иначе
56   Записывает в data_.v6.sin6_family значение BOOST_ASIO_OS_DEF(AF_INET6)
57   Записывает в data_.v6.sin6_port значение boost::asio::detail::socket_ops::host_to_network_short(port_num)
59   Записывает в data_.v6.sin6_flowinfo значение 0
60   Записывает в data_.v6.sin6_addr.s6_addr[0] значение 0
60   Записывает в data_.v6.sin6_addr.s6_addr[1] значение 0
61   Записывает в data_.v6.sin6_addr.s6_addr[2] значение 0
61   Записывает в data_.v6.sin6_addr.s6_addr[3] значение 0
62   Записывает в data_.v6.sin6_addr.s6_addr[4] значение 0
62   Записывает в data_.v6.sin6_addr.s6_addr[5] значение 0
63   Записывает в data_.v6.sin6_addr.s6_addr[6] значение 0
63   Записывает в data_.v6.sin6_addr.s6_addr[7] значение 0
64   Записывает в data_.v6.sin6_addr.s6_addr[8] значение 0
64   Записывает в data_.v6.sin6_addr.s6_addr[9] значение 0
65   Записывает в data_.v6.sin6_addr.s6_addr[10] значение 0
65   Записывает в data_.v6.sin6_addr.s6_addr[11] значение 0
66   Записывает в data_.v6.sin6_addr.s6_addr[12] значение 0
66   Записывает в data_.v6.sin6_addr.s6_addr[13] значение 0
67   Записывает в data_.v6.sin6_addr.s6_addr[14] значение 0
67   Записывает в data_.v6.sin6_addr.s6_addr[15] значение 0
68   Записывает в data_.v6.sin6_scope_id значение 0
```

<a id="sym-1618316"></a>

## boost::asio::ip::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/impl/endpoint.ipp, строка 72 · function

```
boost::asio::ip::detail::endpoint::endpoint(const boost::asio::ip::address & addr,unsigned short port_num)
```

AST · строки 72–99

```
74 Инициализирует — : data_()
76 Объявляет — using namespace std;
77 Если (addr.is_v4())
79   Записывает в data_.v4.sin_family значение BOOST_ASIO_OS_DEF(AF_INET)
80   Записывает в data_.v4.sin_port значение boost::asio::detail::socket_ops::host_to_network_short(port_num)
82   Записывает в data_.v4.sin_addr.s_addr значение boost::asio::detail::socket_ops::host_to_network_long( addr.to_v4().to_uint())
86 Иначе
88   Записывает в data_.v6.sin6_family значение BOOST_ASIO_OS_DEF(AF_INET6)
89   Записывает в data_.v6.sin6_port значение boost::asio::detail::socket_ops::host_to_network_short(port_num)
91   Записывает в data_.v6.sin6_flowinfo значение 0
92   Объявляет — boost::asio::ip::address_v6 v6_addr = addr.to_v6();
93   Объявляет — boost::asio::ip::address_v6::bytes_type bytes = v6_addr.to_bytes();
94   Вызывает memcpy(data_.v6.sin6_addr.s6_addr, bytes.data(), 16)
95   Записывает в data_.v6.sin6_scope_id значение static_cast<boost::asio::detail::u_long_type>( v6_addr.scope_id())
```

<a id="sym-1618317"></a>

## boost::asio::ip::detail::endpoint::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/impl/endpoint.ipp, строка 101 · function

```
void boost::asio::ip::detail::endpoint::resize(std::size_t new_size)
```

AST · строки 101–108

```
103 Если (new_size > sizeof(boost::asio::detail::sockaddr_storage_type))
105   Объявляет — boost::system::error_code ec(boost::asio::error::invalid_argument);
106   Вызывает boost::asio::detail::throw_error(ec)
```

<a id="sym-1618318"></a>

## boost::asio::ip::detail::endpoint::port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/impl/endpoint.ipp, строка 110 · function

```
unsigned short boost::asio::ip::detail::endpoint::port() const
```

AST · строки 110–122

```
112 Если (is_v4())
114   Возвращает boost::asio::detail::socket_ops::network_to_host_short( data_.v4.sin_port)
117 Иначе
119   Возвращает boost::asio::detail::socket_ops::network_to_host_short( data_.v6.sin6_port)
```

<a id="sym-1618319"></a>

## boost::asio::ip::detail::endpoint::port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/impl/endpoint.ipp, строка 124 · function

```
void boost::asio::ip::detail::endpoint::port(unsigned short port_num)
```

AST · строки 124–136

```
126 Если (is_v4())
128   Записывает в data_.v4.sin_port значение boost::asio::detail::socket_ops::host_to_network_short(port_num)
131 Иначе
133   Записывает в data_.v6.sin6_port значение boost::asio::detail::socket_ops::host_to_network_short(port_num)
```

<a id="sym-1618320"></a>

## boost::asio::ip::detail::endpoint::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/impl/endpoint.ipp, строка 138 · function

```
boost::asio::ip::address boost::asio::ip::detail::endpoint::address() const
```

AST · строки 138–153

```
140 Объявляет — using namespace std;
141 Если (is_v4())
143   Возвращает boost::asio::ip::address_v4( boost::asio::detail::socket_ops::network_to_host_long( data_.v4.sin_addr.s_addr))
147 Иначе
149   Объявляет — boost::asio::ip::address_v6::bytes_type bytes;
150   Вызывает memcpy(bytes.data(), data_.v6.sin6_addr.s6_addr, 16)
151   Возвращает boost::asio::ip::address_v6(bytes, data_.v6.sin6_scope_id)
```

<a id="sym-1618321"></a>

## boost::asio::ip::detail::endpoint::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/impl/endpoint.ipp, строка 155 · function

```
void boost::asio::ip::detail::endpoint::address(const boost::asio::ip::address & addr)
```

AST · строки 155–159

```
157 Объявляет — endpoint tmp_endpoint(addr, port());
158 Записывает в data_ значение tmp_endpoint.data_
```

<a id="sym-1618322"></a>

## boost::asio::ip::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/impl/endpoint.ipp, строка 161 · function

```
bool boost::asio::ip::detail::operator ==(const endpoint & e1,const endpoint & e2)
```

AST · строки 161–164

```
163 Возвращает e1.address() == e2.address() && e1.port() == e2.port()
```

<a id="sym-1618323"></a>

## boost::asio::ip::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/impl/endpoint.ipp, строка 166 · function

```
bool boost::asio::ip::detail::operator <(const endpoint & e1,const endpoint & e2)
```

AST · строки 166–173

```
168 Если (e1.address() < e2.address())
169   Возвращает true
170 Если (e1.address() != e2.address())
171   Возвращает false
172 Возвращает e1.port() < e2.port()
```

<a id="sym-1618324"></a>

## boost::asio::ip::detail::endpoint::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/impl/endpoint.ipp, строка 176 · function

```
std::string boost::asio::ip::detail::endpoint::to_string() const
```

AST · строки 176–187

```
178 Объявляет — std::ostringstream tmp_os;
179 Вызывает tmp_os.imbue(std::locale::classic())
180 Если (is_v4())
181   Операция — tmp_os << address()
182 Иначе
183   Операция — tmp_os << '[' << address() << ']'
184 Операция — tmp_os << ':' << port()
186 Возвращает tmp_os.str()
```

<a id="sym-1618325"></a>

## boost::asio::ip::detail::socket_option::multicast_enable_loopback::multicast_enable_loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 52 · function

```
boost::asio::ip::detail::socket_option::multicast_enable_loopback::multicast_enable_loopback()
```

AST · строки 52–56

```
53 Инициализирует — : ipv4_value_(0), ipv6_value_(0)
55 Пустое тело функции.
```

<a id="sym-1618326"></a>

## boost::asio::ip::detail::socket_option::multicast_enable_loopback::multicast_enable_loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 59 · function

```
boost::asio::ip::detail::socket_option::multicast_enable_loopback::multicast_enable_loopback(bool v)
```

AST · строки 59–63

```
60 Инициализирует — : ipv4_value_(v ? 1 : 0), ipv6_value_(v ? 1 : 0)
62 Пустое тело функции.
```

<a id="sym-1618327"></a>

## boost::asio::ip::detail::socket_option::multicast_enable_loopback::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 66 · function

```
multicast_enable_loopback & boost::asio::ip::detail::socket_option::multicast_enable_loopback::operator =(bool v)
```

Границы Ctags · строки 66–71

```
68 Записывает в ipv4_value_ значение v ? 1 : 0
69 Записывает в ipv6_value_ значение v ? 1 : 0
70 Возвращает *this
```

<a id="sym-1618328"></a>

## boost::asio::ip::detail::socket_option::multicast_enable_loopback::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 74 · function

```
bool boost::asio::ip::detail::socket_option::multicast_enable_loopback::value() const
```

AST · строки 74–77

```
76 Возвращает !!ipv4_value_
```

<a id="sym-1618329"></a>

## boost::asio::ip::detail::socket_option::multicast_enable_loopback::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 80 · function

```
boost::asio::ip::detail::socket_option::multicast_enable_loopback::operator bool() const
```

Границы Ctags · строки 80–83

```
82 Возвращает !!ipv4_value_
```

<a id="sym-1618330"></a>

## boost::asio::ip::detail::socket_option::multicast_enable_loopback::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 86 · function

```
bool boost::asio::ip::detail::socket_option::multicast_enable_loopback::operator !() const
```

Возвращает результат применения оператора ! к ipv4_value_.

AST · строки 86–89

```
88 Возвращает !ipv4_value_
```

<a id="sym-1618331"></a>

## boost::asio::ip::detail::socket_option::multicast_enable_loopback::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 93 · function

```
int boost::asio::ip::detail::socket_option::multicast_enable_loopback::level(const Protocol & protocol) const
```

AST · строки 93–98

```
95 Если (protocol.family() == PF_INET6)
96   Возвращает IPv6_Level
97 Возвращает IPv4_Level
```

<a id="sym-1618332"></a>

## boost::asio::ip::detail::socket_option::multicast_enable_loopback::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 102 · function

```
int boost::asio::ip::detail::socket_option::multicast_enable_loopback::name(const Protocol & protocol) const
```

AST · строки 102–107

```
104 Если (protocol.family() == PF_INET6)
105   Возвращает IPv6_Name
106 Возвращает IPv4_Name
```

<a id="sym-1618333"></a>

## boost::asio::ip::detail::socket_option::multicast_enable_loopback::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 111 · function

```
void * boost::asio::ip::detail::socket_option::multicast_enable_loopback::data(const Protocol & protocol)
```

AST · строки 111–116

```
113 Если (protocol.family() == PF_INET6)
114   Возвращает &ipv6_value_
115 Возвращает &ipv4_value_
```

<a id="sym-1618334"></a>

## boost::asio::ip::detail::socket_option::multicast_enable_loopback::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 120 · function

```
const void * boost::asio::ip::detail::socket_option::multicast_enable_loopback::data(const Protocol & protocol) const
```

AST · строки 120–125

```
122 Если (protocol.family() == PF_INET6)
123   Возвращает &ipv6_value_
124 Возвращает &ipv4_value_
```

<a id="sym-1618335"></a>

## boost::asio::ip::detail::socket_option::multicast_enable_loopback::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 129 · function

```
std::size_t boost::asio::ip::detail::socket_option::multicast_enable_loopback::size(const Protocol & protocol) const
```

AST · строки 129–134

```
131 Если (protocol.family() == PF_INET6)
132   Возвращает sizeof(ipv6_value_)
133 Возвращает sizeof(ipv4_value_)
```

<a id="sym-1618336"></a>

## boost::asio::ip::detail::socket_option::multicast_enable_loopback::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 138 · function

```
void boost::asio::ip::detail::socket_option::multicast_enable_loopback::resize(const Protocol & protocol,std::size_t s)
```

AST · строки 138–158

```
140 Если (protocol.family() == PF_INET6)
142   Если (s != sizeof(ipv6_value_))
144     Объявляет — std::length_error ex("multicast_enable_loopback socket option resize");
145     Вызывает boost::asio::detail::throw_exception(ex)
147   Записывает в ipv4_value_ значение ipv6_value_ ? 1 : 0
149 Иначе
151   Если (s != sizeof(ipv4_value_))
153     Объявляет — std::length_error ex("multicast_enable_loopback socket option resize");
154     Вызывает boost::asio::detail::throw_exception(ex)
156   Записывает в ipv6_value_ значение ipv4_value_ ? 1 : 0
```

<a id="sym-1618337"></a>

## boost::asio::ip::detail::socket_option::unicast_hops::unicast_hops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 171 · function

```
boost::asio::ip::detail::socket_option::unicast_hops::unicast_hops()
```

AST · строки 171–174

```
172 Инициализирует — : value_(0)
173 Пустое тело функции.
```

<a id="sym-1618338"></a>

## boost::asio::ip::detail::socket_option::unicast_hops::unicast_hops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 177 · function

```
boost::asio::ip::detail::socket_option::unicast_hops::unicast_hops(int v)
```

AST · строки 177–180

```
178 Инициализирует — : value_(v)
179 Пустое тело функции.
```

<a id="sym-1618339"></a>

## boost::asio::ip::detail::socket_option::unicast_hops::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 183 · function

```
unicast_hops & boost::asio::ip::detail::socket_option::unicast_hops::operator =(int v)
```

Границы Ctags · строки 183–187

```
185 Записывает в value_ значение v
186 Возвращает *this
```

<a id="sym-1618340"></a>

## boost::asio::ip::detail::socket_option::unicast_hops::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 190 · function

```
int boost::asio::ip::detail::socket_option::unicast_hops::value() const
```

AST · строки 190–193

```
192 Возвращает value_
```

<a id="sym-1618341"></a>

## boost::asio::ip::detail::socket_option::unicast_hops::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 197 · function

```
int boost::asio::ip::detail::socket_option::unicast_hops::level(const Protocol & protocol) const
```

AST · строки 197–202

```
199 Если (protocol.family() == PF_INET6)
200   Возвращает IPv6_Level
201 Возвращает IPv4_Level
```

<a id="sym-1618342"></a>

## boost::asio::ip::detail::socket_option::unicast_hops::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 206 · function

```
int boost::asio::ip::detail::socket_option::unicast_hops::name(const Protocol & protocol) const
```

AST · строки 206–211

```
208 Если (protocol.family() == PF_INET6)
209   Возвращает IPv6_Name
210 Возвращает IPv4_Name
```

<a id="sym-1618343"></a>

## boost::asio::ip::detail::socket_option::unicast_hops::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 215 · function

```
int * boost::asio::ip::detail::socket_option::unicast_hops::data(const Protocol &)
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 215–218

```
217 Возвращает &value_
```

<a id="sym-1618344"></a>

## boost::asio::ip::detail::socket_option::unicast_hops::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 222 · function

```
const int * boost::asio::ip::detail::socket_option::unicast_hops::data(const Protocol &) const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 222–225

```
224 Возвращает &value_
```

<a id="sym-1618345"></a>

## boost::asio::ip::detail::socket_option::unicast_hops::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 229 · function

```
std::size_t boost::asio::ip::detail::socket_option::unicast_hops::size(const Protocol &) const
```

Возвращает результат sizeof с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает sizeof(value_)
```

<a id="sym-1618346"></a>

## boost::asio::ip::detail::socket_option::unicast_hops::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 236 · function

```
void boost::asio::ip::detail::socket_option::unicast_hops::resize(const Protocol &,std::size_t s)
```

AST · строки 236–247

```
238 Если (s != sizeof(value_))
240   Объявляет — std::length_error ex("unicast hops socket option resize");
241   Вызывает boost::asio::detail::throw_exception(ex)
243 Ветка препроцессора — #if defined(__hpux)
244   Если (value_ < 0)
245     Записывает в value_ значение value_ & 0xFF
```

<a id="sym-1618347"></a>

## boost::asio::ip::detail::socket_option::multicast_hops::multicast_hops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 266 · function

```
boost::asio::ip::detail::socket_option::multicast_hops::multicast_hops()
```

AST · строки 266–270

```
267 Инициализирует — : ipv4_value_(0), ipv6_value_(0)
269 Пустое тело функции.
```

<a id="sym-1618348"></a>

## boost::asio::ip::detail::socket_option::multicast_hops::multicast_hops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 273 · function

```
boost::asio::ip::detail::socket_option::multicast_hops::multicast_hops(int v)
```

AST · строки 273–282

```
275 Если (v < 0 || v > 255)
277   Объявляет — std::out_of_range ex("multicast hops value out of range");
278   Вызывает boost::asio::detail::throw_exception(ex)
280 Записывает в ipv4_value_ значение (ipv4_value_type)v
281 Записывает в ipv6_value_ значение v
```

<a id="sym-1618349"></a>

## boost::asio::ip::detail::socket_option::multicast_hops::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 285 · function

```
multicast_hops & boost::asio::ip::detail::socket_option::multicast_hops::operator =(int v)
```

Границы Ctags · строки 285–295

```
287 Если (v < 0 || v > 255)
289   Объявляет — std::out_of_range ex("multicast hops value out of range");
290   Вызывает boost::asio::detail::throw_exception(ex)
292 Записывает в ipv4_value_ значение (ipv4_value_type)v
293 Записывает в ipv6_value_ значение v
294 Возвращает *this
```

<a id="sym-1618350"></a>

## boost::asio::ip::detail::socket_option::multicast_hops::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 298 · function

```
int boost::asio::ip::detail::socket_option::multicast_hops::value() const
```

AST · строки 298–301

```
300 Возвращает ipv6_value_
```

<a id="sym-1618351"></a>

## boost::asio::ip::detail::socket_option::multicast_hops::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 305 · function

```
int boost::asio::ip::detail::socket_option::multicast_hops::level(const Protocol & protocol) const
```

AST · строки 305–310

```
307 Если (protocol.family() == PF_INET6)
308   Возвращает IPv6_Level
309 Возвращает IPv4_Level
```

<a id="sym-1618352"></a>

## boost::asio::ip::detail::socket_option::multicast_hops::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 314 · function

```
int boost::asio::ip::detail::socket_option::multicast_hops::name(const Protocol & protocol) const
```

AST · строки 314–319

```
316 Если (protocol.family() == PF_INET6)
317   Возвращает IPv6_Name
318 Возвращает IPv4_Name
```

<a id="sym-1618353"></a>

## boost::asio::ip::detail::socket_option::multicast_hops::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 323 · function

```
void * boost::asio::ip::detail::socket_option::multicast_hops::data(const Protocol & protocol)
```

AST · строки 323–328

```
325 Если (protocol.family() == PF_INET6)
326   Возвращает &ipv6_value_
327 Возвращает &ipv4_value_
```

<a id="sym-1618354"></a>

## boost::asio::ip::detail::socket_option::multicast_hops::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 332 · function

```
const void * boost::asio::ip::detail::socket_option::multicast_hops::data(const Protocol & protocol) const
```

AST · строки 332–337

```
334 Если (protocol.family() == PF_INET6)
335   Возвращает &ipv6_value_
336 Возвращает &ipv4_value_
```

<a id="sym-1618355"></a>

## boost::asio::ip::detail::socket_option::multicast_hops::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 341 · function

```
std::size_t boost::asio::ip::detail::socket_option::multicast_hops::size(const Protocol & protocol) const
```

AST · строки 341–346

```
343 Если (protocol.family() == PF_INET6)
344   Возвращает sizeof(ipv6_value_)
345 Возвращает sizeof(ipv4_value_)
```

<a id="sym-1618356"></a>

## boost::asio::ip::detail::socket_option::multicast_hops::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 350 · function

```
void boost::asio::ip::detail::socket_option::multicast_hops::resize(const Protocol & protocol,std::size_t s)
```

AST · строки 350–375

```
352 Если (protocol.family() == PF_INET6)
354   Если (s != sizeof(ipv6_value_))
356     Объявляет — std::length_error ex("multicast hops socket option resize");
357     Вызывает boost::asio::detail::throw_exception(ex)
359   Если (ipv6_value_ < 0)
360     Записывает в ipv4_value_ значение 0
361   Иначе
361     Если (ipv6_value_ > 255)
362       Записывает в ipv4_value_ значение 255
363     Иначе
364       Записывает в ipv4_value_ значение (ipv4_value_type)ipv6_value_
366 Иначе
368   Если (s != sizeof(ipv4_value_))
370     Объявляет — std::length_error ex("multicast hops socket option resize");
371     Вызывает boost::asio::detail::throw_exception(ex)
373   Записывает в ipv6_value_ значение ipv4_value_
```

<a id="sym-1618357"></a>

## boost::asio::ip::detail::socket_option::multicast_request::multicast_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 388 · function

```
boost::asio::ip::detail::socket_option::multicast_request::multicast_request()
```

AST · строки 388–392

```
389 Инициализирует — : ipv4_value_(), // Zero-initialisation gives the "any" address. ipv6_value_()
391 Пустое тело функции.
```

<a id="sym-1618358"></a>

## boost::asio::ip::detail::socket_option::multicast_request::multicast_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 395 · function

```
boost::asio::ip::detail::socket_option::multicast_request::multicast_request(const address & multicast_address)
```

AST · строки 395–416

```
396 Инициализирует — : ipv4_value_(), // Zero-initialisation gives the "any" address. ipv6_value_()
399 Если (multicast_address.is_v6())
401   Объявляет — using namespace std;
402   Объявляет — address_v6 ipv6_address = multicast_address.to_v6();
403   Объявляет — address_v6::bytes_type bytes = ipv6_address.to_bytes();
404   Вызывает memcpy(ipv6_value_.ipv6mr_multiaddr.s6_addr, bytes.data(), 16)
405   Записывает в ipv6_value_.ipv6mr_interface значение ipv6_address.scope_id()
407 Иначе
409   Записывает в ipv4_value_.imr_multiaddr.s_addr значение boost::asio::detail::socket_ops::host_to_network_long( multicast_address.to_v4().to_uint())
412   Записывает в ipv4_value_.imr_interface.s_addr значение boost::asio::detail::socket_ops::host_to_network_long( address_v4::any().to_uint())
```

<a id="sym-1618359"></a>

## boost::asio::ip::detail::socket_option::multicast_request::multicast_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 419 · function

```
boost::asio::ip::detail::socket_option::multicast_request::multicast_request(const address_v4 & multicast_address,const address_v4 & network_interface=address_v4::any ())
```

AST · строки 419–429

```
421 Инициализирует — : ipv6_value_()
423 Записывает в ipv4_value_.imr_multiaddr.s_addr значение boost::asio::detail::socket_ops::host_to_network_long( multicast_address.to_uint())
426 Записывает в ipv4_value_.imr_interface.s_addr значение boost::asio::detail::socket_ops::host_to_network_long( network_interface.to_uint())
```

<a id="sym-1618360"></a>

## boost::asio::ip::detail::socket_option::multicast_request::multicast_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 432 · function

```
boost::asio::ip::detail::socket_option::multicast_request::multicast_request(const address_v6 & multicast_address,unsigned long network_interface=0)
```

AST · строки 432–444

```
435 Инициализирует — : ipv4_value_()
437 Объявляет — using namespace std;
438 Объявляет — address_v6::bytes_type bytes = multicast_address.to_bytes();
439 Вызывает memcpy(ipv6_value_.ipv6mr_multiaddr.s6_addr, bytes.data(), 16)
440 Если (network_interface)
441   Записывает в ipv6_value_.ipv6mr_interface значение network_interface
442 Иначе
443   Записывает в ipv6_value_.ipv6mr_interface значение multicast_address.scope_id()
```

<a id="sym-1618361"></a>

## boost::asio::ip::detail::socket_option::multicast_request::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 448 · function

```
int boost::asio::ip::detail::socket_option::multicast_request::level(const Protocol & protocol) const
```

AST · строки 448–453

```
450 Если (protocol.family() == PF_INET6)
451   Возвращает IPv6_Level
452 Возвращает IPv4_Level
```

<a id="sym-1618362"></a>

## boost::asio::ip::detail::socket_option::multicast_request::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 457 · function

```
int boost::asio::ip::detail::socket_option::multicast_request::name(const Protocol & protocol) const
```

AST · строки 457–462

```
459 Если (protocol.family() == PF_INET6)
460   Возвращает IPv6_Name
461 Возвращает IPv4_Name
```

<a id="sym-1618363"></a>

## boost::asio::ip::detail::socket_option::multicast_request::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 466 · function

```
const void * boost::asio::ip::detail::socket_option::multicast_request::data(const Protocol & protocol) const
```

AST · строки 466–471

```
468 Если (protocol.family() == PF_INET6)
469   Возвращает &ipv6_value_
470 Возвращает &ipv4_value_
```

<a id="sym-1618364"></a>

## boost::asio::ip::detail::socket_option::multicast_request::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 475 · function

```
std::size_t boost::asio::ip::detail::socket_option::multicast_request::size(const Protocol & protocol) const
```

AST · строки 475–480

```
477 Если (protocol.family() == PF_INET6)
478   Возвращает sizeof(ipv6_value_)
479 Возвращает sizeof(ipv4_value_)
```

<a id="sym-1618365"></a>

## boost::asio::ip::detail::socket_option::network_interface::network_interface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 493 · function

```
boost::asio::ip::detail::socket_option::network_interface::network_interface()
```

AST · строки 493–499

```
495 Записывает в ipv4_value_.s_addr значение boost::asio::detail::socket_ops::host_to_network_long( address_v4::any().to_uint())
498 Записывает в ipv6_value_ значение 0
```

<a id="sym-1618366"></a>

## boost::asio::ip::detail::socket_option::network_interface::network_interface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 502 · function

```
boost::asio::ip::detail::socket_option::network_interface::network_interface(const address_v4 & ipv4_interface)
```

AST · строки 502–508

```
504 Записывает в ipv4_value_.s_addr значение boost::asio::detail::socket_ops::host_to_network_long( ipv4_interface.to_uint())
507 Записывает в ipv6_value_ значение 0
```

<a id="sym-1618367"></a>

## boost::asio::ip::detail::socket_option::network_interface::network_interface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 511 · function

```
boost::asio::ip::detail::socket_option::network_interface::network_interface(unsigned int ipv6_interface)
```

AST · строки 511–517

```
513 Записывает в ipv4_value_.s_addr значение boost::asio::detail::socket_ops::host_to_network_long( address_v4::any().to_uint())
516 Записывает в ipv6_value_ значение ipv6_interface
```

<a id="sym-1618368"></a>

## boost::asio::ip::detail::socket_option::network_interface::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 521 · function

```
int boost::asio::ip::detail::socket_option::network_interface::level(const Protocol & protocol) const
```

AST · строки 521–526

```
523 Если (protocol.family() == PF_INET6)
524   Возвращает IPv6_Level
525 Возвращает IPv4_Level
```

<a id="sym-1618369"></a>

## boost::asio::ip::detail::socket_option::network_interface::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 530 · function

```
int boost::asio::ip::detail::socket_option::network_interface::name(const Protocol & protocol) const
```

AST · строки 530–535

```
532 Если (protocol.family() == PF_INET6)
533   Возвращает IPv6_Name
534 Возвращает IPv4_Name
```

<a id="sym-1618370"></a>

## boost::asio::ip::detail::socket_option::network_interface::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 539 · function

```
const void * boost::asio::ip::detail::socket_option::network_interface::data(const Protocol & protocol) const
```

AST · строки 539–544

```
541 Если (protocol.family() == PF_INET6)
542   Возвращает &ipv6_value_
543 Возвращает &ipv4_value_
```

<a id="sym-1618371"></a>

## boost::asio::ip::detail::socket_option::network_interface::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/detail/socket_option.hpp, строка 548 · function

```
std::size_t boost::asio::ip::detail::socket_option::network_interface::size(const Protocol & protocol) const
```

AST · строки 548–553

```
550 Если (protocol.family() == PF_INET6)
551   Возвращает sizeof(ipv6_value_)
552 Возвращает sizeof(ipv4_value_)
```

<a id="sym-1618372"></a>

## boost::asio::ip::host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/host_name.hpp, строка 29 · prototype

```
BOOST_ASIO_DECL std::string boost::asio::ip::host_name()
```

Комментарий исходника

```
Get the current host name.
```

<a id="sym-1618373"></a>

## boost::asio::ip::host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/host_name.hpp, строка 32 · prototype

```
BOOST_ASIO_DECL std::string boost::asio::ip::host_name(boost::system::error_code & ec)
```

Комментарий исходника

```
Get the current host name.
```

<a id="sym-1618374"></a>

## boost::asio::ip::icmp::v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/icmp.hpp, строка 50 · function

```
icmp boost::asio::ip::icmp::v4()
```

AST · строки 50–54

```
52 Возвращает icmp(BOOST_ASIO_OS_DEF(IPPROTO_ICMP), BOOST_ASIO_OS_DEF(AF_INET))
```

<a id="sym-1618375"></a>

## boost::asio::ip::icmp::v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/icmp.hpp, строка 57 · function

```
icmp boost::asio::ip::icmp::v6()
```

AST · строки 57–61

```
59 Возвращает icmp(BOOST_ASIO_OS_DEF(IPPROTO_ICMPV6), BOOST_ASIO_OS_DEF(AF_INET6))
```

<a id="sym-1618376"></a>

## boost::asio::ip::icmp::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/icmp.hpp, строка 64 · function

```
int boost::asio::ip::icmp::type() const
```

Возвращает результат BOOST_ASIO_OS_DEF с аргументами SOCK_RAW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает BOOST_ASIO_OS_DEF(SOCK_RAW)
```

<a id="sym-1618377"></a>

## boost::asio::ip::icmp::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/icmp.hpp, строка 70 · function

```
int boost::asio::ip::icmp::protocol() const
```

AST · строки 70–73

```
72 Возвращает protocol_
```

<a id="sym-1618378"></a>

## boost::asio::ip::icmp::family

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/icmp.hpp, строка 76 · function

```
int boost::asio::ip::icmp::family() const
```

AST · строки 76–79

```
78 Возвращает family_
```

<a id="sym-1618379"></a>

## boost::asio::ip::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/icmp.hpp, строка 88 · function

```
bool boost::asio::ip::operator ==(const icmp & p1,const icmp & p2)
```

AST · строки 88–91

```
90 Возвращает p1.protocol_ == p2.protocol_ && p1.family_ == p2.family_
```

<a id="sym-1618380"></a>

## boost::asio::ip::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/icmp.hpp, строка 94 · function

```
bool boost::asio::ip::operator !=(const icmp & p1,const icmp & p2)
```

AST · строки 94–97

```
96 Возвращает p1.protocol_ != p2.protocol_ || p1.family_ != p2.family_
```

<a id="sym-1618381"></a>

## boost::asio::ip::icmp::icmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/icmp.hpp, строка 101 · function

```
boost::asio::ip::icmp::icmp(int protocol_id,int protocol_family)
```

AST · строки 101–105

```
102 Инициализирует — : protocol_(protocol_id), family_(protocol_family)
104 Пустое тело функции.
```

<a id="sym-1618382"></a>

## boost::asio::ip::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.hpp, строка 27 · function

```
std::basic_ostream<Elem,Traits> & boost::asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const address & addr)
```

Границы Ctags · строки 27–31

```
30 Возвращает os << addr.to_string().c_str()
```

<a id="sym-1618383"></a>

## boost::asio::ip::address::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 33 · function

```
boost::asio::ip::address::address()
```

AST · строки 33–38

```
34 Инициализирует — : type_(ipv4), ipv4_address_(), ipv6_address_()
37 Пустое тело функции.
```

<a id="sym-1618384"></a>

## boost::asio::ip::address::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 40 · function

```
boost::asio::ip::address::address(const boost::asio::ip::address_v4 & ipv4_address)
```

AST · строки 40–46

```
42 Инициализирует — : type_(ipv4), ipv4_address_(ipv4_address), ipv6_address_()
45 Пустое тело функции.
```

<a id="sym-1618385"></a>

## boost::asio::ip::address::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 48 · function

```
boost::asio::ip::address::address(const boost::asio::ip::address_v6 & ipv6_address)
```

AST · строки 48–54

```
50 Инициализирует — : type_(ipv6), ipv4_address_(), ipv6_address_(ipv6_address)
53 Пустое тело функции.
```

<a id="sym-1618386"></a>

## boost::asio::ip::address::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 56 · function

```
boost::asio::ip::address::address(const address & other)
```

AST · строки 56–61

```
57 Инициализирует — : type_(other.type_), ipv4_address_(other.ipv4_address_), ipv6_address_(other.ipv6_address_)
60 Пустое тело функции.
```

<a id="sym-1618387"></a>

## boost::asio::ip::address::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 63 · function

```
boost::asio::ip::address::address(address && other)
```

AST · строки 63–68

```
64 Инициализирует — : type_(other.type_), ipv4_address_(other.ipv4_address_), ipv6_address_(other.ipv6_address_)
67 Пустое тело функции.
```

<a id="sym-1618388"></a>

## boost::asio::ip::address::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 70 · function

```
address & boost::asio::ip::address::operator =(const address & other)
```

Границы Ctags · строки 70–76

```
72 Записывает в type_ значение other.type_
73 Записывает в ipv4_address_ значение other.ipv4_address_
74 Записывает в ipv6_address_ значение other.ipv6_address_
75 Возвращает *this
```

<a id="sym-1618389"></a>

## boost::asio::ip::address::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 78 · function

```
address & boost::asio::ip::address::operator =(address && other)
```

Границы Ctags · строки 78–84

```
80 Записывает в type_ значение other.type_
81 Записывает в ipv4_address_ значение other.ipv4_address_
82 Записывает в ipv6_address_ значение other.ipv6_address_
83 Возвращает *this
```

<a id="sym-1618390"></a>

## boost::asio::ip::address::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 86 · function

```
address & boost::asio::ip::address::operator =(const boost::asio::ip::address_v4 & ipv4_address)
```

Границы Ctags · строки 86–93

```
89 Записывает в type_ значение ipv4
90 Записывает в ipv4_address_ значение ipv4_address
91 Записывает в ipv6_address_ значение boost::asio::ip::address_v6()
92 Возвращает *this
```

<a id="sym-1618391"></a>

## boost::asio::ip::address::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 95 · function

```
address & boost::asio::ip::address::operator =(const boost::asio::ip::address_v6 & ipv6_address)
```

Границы Ctags · строки 95–102

```
98 Записывает в type_ значение ipv6
99 Записывает в ipv4_address_ значение boost::asio::ip::address_v4()
100 Записывает в ipv6_address_ значение ipv6_address
101 Возвращает *this
```

<a id="sym-1618392"></a>

## boost::asio::ip::make_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 104 · function

```
address boost::asio::ip::make_address(const char * str)
```

AST · строки 104–110

```
106 Объявляет — boost::system::error_code ec;
107 Объявляет — address addr = make_address(str, ec);
108 Вызывает boost::asio::detail::throw_error(ec)
109 Возвращает addr
```

<a id="sym-1618393"></a>

## boost::asio::ip::make_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 112 · function

```
address boost::asio::ip::make_address(const char * str,boost::system::error_code & ec)
```

AST · строки 112–126

```
115 Объявляет — boost::asio::ip::address_v6 ipv6_address = boost::asio::ip::make_address_v6(str, ec);
117 Если (!ec)
118   Возвращает address(ipv6_address)
120 Объявляет — boost::asio::ip::address_v4 ipv4_address = boost::asio::ip::make_address_v4(str, ec);
122 Если (!ec)
123   Возвращает address(ipv4_address)
125 Возвращает address()
```

<a id="sym-1618394"></a>

## boost::asio::ip::make_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 128 · function

```
address boost::asio::ip::make_address(const std::string & str)
```

AST · строки 128–131

```
130 Возвращает make_address(str.c_str())
```

<a id="sym-1618395"></a>

## boost::asio::ip::make_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 133 · function

```
address boost::asio::ip::make_address(const std::string & str,boost::system::error_code & ec)
```

AST · строки 133–137

```
136 Возвращает make_address(str.c_str(), ec)
```

<a id="sym-1618396"></a>

## boost::asio::ip::make_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 141 · function

```
address boost::asio::ip::make_address(string_view str)
```

AST · строки 141–144

```
143 Возвращает make_address(static_cast<std::string>(str))
```

<a id="sym-1618397"></a>

## boost::asio::ip::make_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 146 · function

```
address boost::asio::ip::make_address(string_view str,boost::system::error_code & ec)
```

AST · строки 146–150

```
149 Возвращает make_address(static_cast<std::string>(str), ec)
```

<a id="sym-1618398"></a>

## boost::asio::ip::address::to_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 154 · function

```
boost::asio::ip::address_v4 boost::asio::ip::address::to_v4() const
```

AST · строки 154–162

```
156 Если (type_ != ipv4)
158   Объявляет — bad_address_cast ex;
159   Вызывает boost::asio::detail::throw_exception(ex)
161 Возвращает ipv4_address_
```

<a id="sym-1618399"></a>

## boost::asio::ip::address::to_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 164 · function

```
boost::asio::ip::address_v6 boost::asio::ip::address::to_v6() const
```

AST · строки 164–172

```
166 Если (type_ != ipv6)
168   Объявляет — bad_address_cast ex;
169   Вызывает boost::asio::detail::throw_exception(ex)
171 Возвращает ipv6_address_
```

<a id="sym-1618400"></a>

## boost::asio::ip::address::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 174 · function

```
std::string boost::asio::ip::address::to_string() const
```

AST · строки 174–179

```
176 Если (type_ == ipv6)
177   Возвращает ipv6_address_.to_string()
178 Возвращает ipv4_address_.to_string()
```

<a id="sym-1618401"></a>

## boost::asio::ip::address::is_loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 181 · function

```
bool boost::asio::ip::address::is_loopback() const
```

AST · строки 181–186

```
183 Возвращает (type_ == ipv4) ? ipv4_address_.is_loopback() : ipv6_address_.is_loopback()
```

<a id="sym-1618402"></a>

## boost::asio::ip::address::is_unspecified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 188 · function

```
bool boost::asio::ip::address::is_unspecified() const
```

AST · строки 188–193

```
190 Возвращает (type_ == ipv4) ? ipv4_address_.is_unspecified() : ipv6_address_.is_unspecified()
```

<a id="sym-1618403"></a>

## boost::asio::ip::address::is_multicast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 195 · function

```
bool boost::asio::ip::address::is_multicast() const
```

AST · строки 195–200

```
197 Возвращает (type_ == ipv4) ? ipv4_address_.is_multicast() : ipv6_address_.is_multicast()
```

<a id="sym-1618404"></a>

## boost::asio::ip::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 202 · function

```
bool boost::asio::ip::operator ==(const address & a1,const address & a2)
```

AST · строки 202–209

```
204 Если (a1.type_ != a2.type_)
205   Возвращает false
206 Если (a1.type_ == address::ipv6)
207   Возвращает a1.ipv6_address_ == a2.ipv6_address_
208 Возвращает a1.ipv4_address_ == a2.ipv4_address_
```

<a id="sym-1618405"></a>

## boost::asio::ip::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address.ipp, строка 211 · function

```
bool boost::asio::ip::operator <(const address & a1,const address & a2)
```

AST · строки 211–220

```
213 Если (a1.type_ < a2.type_)
214   Возвращает true
215 Если (a1.type_ > a2.type_)
216   Возвращает false
217 Если (a1.type_ == address::ipv6)
218   Возвращает a1.ipv6_address_ < a2.ipv6_address_
219 Возвращает a1.ipv4_address_ < a2.ipv4_address_
```

<a id="sym-1618406"></a>

## boost::asio::ip::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.hpp, строка 27 · function

```
std::basic_ostream<Elem,Traits> & boost::asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const address_v4 & addr)
```

Границы Ctags · строки 27–31

```
30 Возвращает os << addr.to_string().c_str()
```

<a id="sym-1618407"></a>

## boost::asio::ip::address_v4::address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 34 · function

```
boost::asio::ip::address_v4::address_v4(const address_v4::bytes_type & bytes)
```

AST · строки 34–47

```
36 Ветка препроцессора — #if UCHAR_MAX > 0xFF
37   Если (bytes[0] > 0xFF || bytes[1] > 0xFF || bytes[2] > 0xFF || bytes[3] > 0xFF)
40     Объявляет — std::out_of_range ex("address_v4 from bytes_type");
41     Вызывает boost::asio::detail::throw_exception(ex)
45 Объявляет — using namespace std;
46 Вызывает memcpy(&addr_.s_addr, bytes.data(), 4)
```

<a id="sym-1618408"></a>

## boost::asio::ip::address_v4::address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 49 · function

```
boost::asio::ip::address_v4::address_v4(address_v4::uint_type addr)
```

AST · строки 49–59

```
51 Если ((std::numeric_limits<uint_type>::max)() > 0xFFFFFFFF)
53   Объявляет — std::out_of_range ex("address_v4 from unsigned integer");
54   Вызывает boost::asio::detail::throw_exception(ex)
57 Записывает в addr_.s_addr значение boost::asio::detail::socket_ops::host_to_network_long( static_cast<boost::asio::detail::u_long_type>(addr))
```

<a id="sym-1618409"></a>

## boost::asio::ip::address_v4::to_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 61 · function

```
address_v4::bytes_type boost::asio::ip::address_v4::to_bytes() const
```

AST · строки 61–67

```
63 Объявляет — using namespace std;
64 Объявляет — bytes_type bytes;
65 Вызывает memcpy(bytes.data(), &addr_.s_addr, 4)
66 Возвращает bytes
```

<a id="sym-1618410"></a>

## boost::asio::ip::address_v4::to_uint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 69 · function

```
address_v4::uint_type boost::asio::ip::address_v4::to_uint() const
```

Возвращает результат boost::asio::detail::socket_ops::network_to_host_long с аргументами addr_.s_addr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает boost::asio::detail::socket_ops::network_to_host_long(addr_.s_addr)
```

<a id="sym-1618411"></a>

## boost::asio::ip::address_v4::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 74 · function

```
std::string boost::asio::ip::address_v4::to_string() const
```

AST · строки 74–85

```
76 Объявляет — boost::system::error_code ec;
77 Объявляет — char addr_str[boost::asio::detail::max_addr_v4_str_len];
78 Объявляет — const char* addr = boost::asio::detail::socket_ops::inet_ntop( BOOST_ASIO_OS_DEF(AF_INET), &addr_, addr_str, boost::asio::detail::max_addr_v4_str_len, 0, ec);
82 Если (addr == 0)
83   Вызывает boost::asio::detail::throw_error(ec)
84 Возвращает addr
```

<a id="sym-1618412"></a>

## boost::asio::ip::address_v4::is_loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 87 · function

```
bool boost::asio::ip::address_v4::is_loopback() const
```

AST · строки 87–90

```
89 Возвращает (to_uint() & 0xFF000000) == 0x7F000000
```

<a id="sym-1618413"></a>

## boost::asio::ip::address_v4::is_unspecified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 92 · function

```
bool boost::asio::ip::address_v4::is_unspecified() const
```

AST · строки 92–95

```
94 Возвращает to_uint() == 0
```

<a id="sym-1618414"></a>

## boost::asio::ip::address_v4::is_multicast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 97 · function

```
bool boost::asio::ip::address_v4::is_multicast() const
```

AST · строки 97–100

```
99 Возвращает (to_uint() & 0xF0000000) == 0xE0000000
```

<a id="sym-1618415"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 102 · function

```
address_v4 boost::asio::ip::make_address_v4(const char * str)
```

AST · строки 102–108

```
104 Объявляет — boost::system::error_code ec;
105 Объявляет — address_v4 addr = make_address_v4(str, ec);
106 Вызывает boost::asio::detail::throw_error(ec)
107 Возвращает addr
```

<a id="sym-1618416"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 110 · function

```
address_v4 boost::asio::ip::make_address_v4(const char * str,boost::system::error_code & ec)
```

AST · строки 110–118

```
113 Объявляет — address_v4::bytes_type bytes;
114 Если (boost::asio::detail::socket_ops::inet_pton( BOOST_ASIO_OS_DEF(AF_INET), str, &bytes, 0, ec) <= 0)
116   Возвращает address_v4()
117 Возвращает address_v4(bytes)
```

<a id="sym-1618417"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 120 · function

```
address_v4 boost::asio::ip::make_address_v4(const std::string & str)
```

AST · строки 120–123

```
122 Возвращает make_address_v4(str.c_str())
```

<a id="sym-1618418"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 125 · function

```
address_v4 boost::asio::ip::make_address_v4(const std::string & str,boost::system::error_code & ec)
```

AST · строки 125–129

```
128 Возвращает make_address_v4(str.c_str(), ec)
```

<a id="sym-1618419"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 133 · function

```
address_v4 boost::asio::ip::make_address_v4(string_view str)
```

AST · строки 133–136

```
135 Возвращает make_address_v4(static_cast<std::string>(str))
```

<a id="sym-1618420"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v4.ipp, строка 138 · function

```
address_v4 boost::asio::ip::make_address_v4(string_view str,boost::system::error_code & ec)
```

AST · строки 138–142

```
141 Возвращает make_address_v4(static_cast<std::string>(str), ec)
```

<a id="sym-1618421"></a>

## boost::asio::ip::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.hpp, строка 27 · function

```
std::basic_ostream<Elem,Traits> & boost::asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const address_v6 & addr)
```

Границы Ctags · строки 27–31

```
30 Возвращает os << addr.to_string().c_str()
```

<a id="sym-1618422"></a>

## boost::asio::ip::address_v6::address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 35 · function

```
boost::asio::ip::address_v6::address_v6()
```

AST · строки 35–39

```
36 Инициализирует — : addr_(), scope_id_(0)
38 Пустое тело функции.
```

<a id="sym-1618423"></a>

## boost::asio::ip::address_v6::address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 41 · function

```
boost::asio::ip::address_v6::address_v6(const address_v6::bytes_type & bytes,scope_id_type scope)
```

AST · строки 41–58

```
43 Инициализирует — : scope_id_(scope)
45 Ветка препроцессора — #if UCHAR_MAX > 0xFF
46   Цикл — for (std::size_t i = 0; i < bytes.size(); ++i)
48     Если (bytes[i] > 0xFF)
50       Объявляет — std::out_of_range ex("address_v6 from bytes_type");
51       Вызывает boost::asio::detail::throw_exception(ex)
56 Объявляет — using namespace std;
57 Вызывает memcpy(addr_.s6_addr, bytes.data(), 16)
```

<a id="sym-1618424"></a>

## boost::asio::ip::address_v6::address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 60 · function

```
boost::asio::ip::address_v6::address_v6(const address_v6 & other)
```

AST · строки 60–64

```
61 Инициализирует — : addr_(other.addr_), scope_id_(other.scope_id_)
63 Пустое тело функции.
```

<a id="sym-1618425"></a>

## boost::asio::ip::address_v6::address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 66 · function

```
boost::asio::ip::address_v6::address_v6(address_v6 && other)
```

AST · строки 66–70

```
67 Инициализирует — : addr_(other.addr_), scope_id_(other.scope_id_)
69 Пустое тело функции.
```

<a id="sym-1618426"></a>

## boost::asio::ip::address_v6::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 72 · function

```
address_v6 & boost::asio::ip::address_v6::operator =(const address_v6 & other)
```

Границы Ctags · строки 72–77

```
74 Записывает в addr_ значение other.addr_
75 Записывает в scope_id_ значение other.scope_id_
76 Возвращает *this
```

<a id="sym-1618427"></a>

## boost::asio::ip::address_v6::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 79 · function

```
address_v6 & boost::asio::ip::address_v6::operator =(address_v6 && other)
```

Границы Ctags · строки 79–84

```
81 Записывает в addr_ значение other.addr_
82 Записывает в scope_id_ значение other.scope_id_
83 Возвращает *this
```

<a id="sym-1618428"></a>

## boost::asio::ip::address_v6::to_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 86 · function

```
address_v6::bytes_type boost::asio::ip::address_v6::to_bytes() const
```

AST · строки 86–92

```
88 Объявляет — using namespace std;
89 Объявляет — bytes_type bytes;
90 Вызывает memcpy(bytes.data(), addr_.s6_addr, 16)
91 Возвращает bytes
```

<a id="sym-1618429"></a>

## boost::asio::ip::address_v6::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 94 · function

```
std::string boost::asio::ip::address_v6::to_string() const
```

AST · строки 94–105

```
96 Объявляет — boost::system::error_code ec;
97 Объявляет — char addr_str[boost::asio::detail::max_addr_v6_str_len];
98 Объявляет — const char* addr = boost::asio::detail::socket_ops::inet_ntop( BOOST_ASIO_OS_DEF(AF_INET6), &addr_, addr_str, boost::asio::detail::max_addr_v6_str_len, scope_id_, ec);
102 Если (addr == 0)
103   Вызывает boost::asio::detail::throw_error(ec)
104 Возвращает addr
```

<a id="sym-1618430"></a>

## boost::asio::ip::address_v6::is_loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 107 · function

```
bool boost::asio::ip::address_v6::is_loopback() const
```

AST · строки 107–117

```
109 Возвращает ((addr_.s6_addr[0] == 0) && (addr_.s6_addr[1] == 0) && (addr_.s6_addr[2] == 0) && (addr_.s6_addr[3] == 0) && (addr_.s6_addr[4] == 0) && (addr_.s6_addr[5] == 0) && (addr_.s6_addr[6] == 0) && (addr_.s6_addr[7] == 0) && (addr_.s6_addr[8] == 0) && (addr_.s6_addr[9] == 0) && (addr_.s6_addr[10] == 0) && (addr_.s6_addr[11] == 0) && (addr_.s6_addr[12] == 0) && (addr_.s6_addr[13] == 0) && (addr_.s6_addr[14] == 0) && (addr_.s6_addr[15] == 1))
```

<a id="sym-1618431"></a>

## boost::asio::ip::address_v6::is_unspecified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 119 · function

```
bool boost::asio::ip::address_v6::is_unspecified() const
```

AST · строки 119–129

```
121 Возвращает ((addr_.s6_addr[0] == 0) && (addr_.s6_addr[1] == 0) && (addr_.s6_addr[2] == 0) && (addr_.s6_addr[3] == 0) && (addr_.s6_addr[4] == 0) && (addr_.s6_addr[5] == 0) && (addr_.s6_addr[6] == 0) && (addr_.s6_addr[7] == 0) && (addr_.s6_addr[8] == 0) && (addr_.s6_addr[9] == 0) && (addr_.s6_addr[10] == 0) && (addr_.s6_addr[11] == 0) && (addr_.s6_addr[12] == 0) && (addr_.s6_addr[13] == 0) && (addr_.s6_addr[14] == 0) && (addr_.s6_addr[15] == 0))
```

<a id="sym-1618432"></a>

## boost::asio::ip::address_v6::is_link_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 131 · function

```
bool boost::asio::ip::address_v6::is_link_local() const
```

AST · строки 131–134

```
133 Возвращает ((addr_.s6_addr[0] == 0xfe) && ((addr_.s6_addr[1] & 0xc0) == 0x80))
```

<a id="sym-1618433"></a>

## boost::asio::ip::address_v6::is_site_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 136 · function

```
bool boost::asio::ip::address_v6::is_site_local() const
```

AST · строки 136–139

```
138 Возвращает ((addr_.s6_addr[0] == 0xfe) && ((addr_.s6_addr[1] & 0xc0) == 0xc0))
```

<a id="sym-1618434"></a>

## boost::asio::ip::address_v6::is_v4_mapped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 141 · function

```
bool boost::asio::ip::address_v6::is_v4_mapped() const
```

AST · строки 141–149

```
143 Возвращает ((addr_.s6_addr[0] == 0) && (addr_.s6_addr[1] == 0) && (addr_.s6_addr[2] == 0) && (addr_.s6_addr[3] == 0) && (addr_.s6_addr[4] == 0) && (addr_.s6_addr[5] == 0) && (addr_.s6_addr[6] == 0) && (addr_.s6_addr[7] == 0) && (addr_.s6_addr[8] == 0) && (addr_.s6_addr[9] == 0) && (addr_.s6_addr[10] == 0xff) && (addr_.s6_addr[11] == 0xff))
```

<a id="sym-1618435"></a>

## boost::asio::ip::address_v6::is_multicast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 151 · function

```
bool boost::asio::ip::address_v6::is_multicast() const
```

AST · строки 151–154

```
153 Возвращает (addr_.s6_addr[0] == 0xff)
```

<a id="sym-1618436"></a>

## boost::asio::ip::address_v6::is_multicast_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 156 · function

```
bool boost::asio::ip::address_v6::is_multicast_global() const
```

AST · строки 156–159

```
158 Возвращает ((addr_.s6_addr[0] == 0xff) && ((addr_.s6_addr[1] & 0x0f) == 0x0e))
```

<a id="sym-1618437"></a>

## boost::asio::ip::address_v6::is_multicast_link_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 161 · function

```
bool boost::asio::ip::address_v6::is_multicast_link_local() const
```

AST · строки 161–164

```
163 Возвращает ((addr_.s6_addr[0] == 0xff) && ((addr_.s6_addr[1] & 0x0f) == 0x02))
```

<a id="sym-1618438"></a>

## boost::asio::ip::address_v6::is_multicast_node_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 166 · function

```
bool boost::asio::ip::address_v6::is_multicast_node_local() const
```

AST · строки 166–169

```
168 Возвращает ((addr_.s6_addr[0] == 0xff) && ((addr_.s6_addr[1] & 0x0f) == 0x01))
```

<a id="sym-1618439"></a>

## boost::asio::ip::address_v6::is_multicast_org_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 171 · function

```
bool boost::asio::ip::address_v6::is_multicast_org_local() const
```

AST · строки 171–174

```
173 Возвращает ((addr_.s6_addr[0] == 0xff) && ((addr_.s6_addr[1] & 0x0f) == 0x08))
```

<a id="sym-1618440"></a>

## boost::asio::ip::address_v6::is_multicast_site_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 176 · function

```
bool boost::asio::ip::address_v6::is_multicast_site_local() const
```

AST · строки 176–179

```
178 Возвращает ((addr_.s6_addr[0] == 0xff) && ((addr_.s6_addr[1] & 0x0f) == 0x05))
```

<a id="sym-1618441"></a>

## boost::asio::ip::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 181 · function

```
bool boost::asio::ip::operator ==(const address_v6 & a1,const address_v6 & a2)
```

AST · строки 181–187

```
183 Объявляет — using namespace std;
184 Возвращает memcmp(&a1.addr_, &a2.addr_, sizeof(boost::asio::detail::in6_addr_type)) == 0 && a1.scope_id_ == a2.scope_id_
```

<a id="sym-1618442"></a>

## boost::asio::ip::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 189 · function

```
bool boost::asio::ip::operator <(const address_v6 & a1,const address_v6 & a2)
```

AST · строки 189–199

```
191 Объявляет — using namespace std;
192 Объявляет — int memcmp_result = memcmp(&a1.addr_, &a2.addr_, sizeof(boost::asio::detail::in6_addr_type));
194 Если (memcmp_result < 0)
195   Возвращает true
196 Если (memcmp_result > 0)
197   Возвращает false
198 Возвращает a1.scope_id_ < a2.scope_id_
```

<a id="sym-1618443"></a>

## boost::asio::ip::address_v6::loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 201 · function

```
address_v6 boost::asio::ip::address_v6::loopback()
```

AST · строки 201–206

```
203 Объявляет — address_v6 tmp;
204 Записывает в tmp.addr_.s6_addr[15] значение 1
205 Возвращает tmp
```

<a id="sym-1618444"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 208 · function

```
address_v6 boost::asio::ip::make_address_v6(const char * str)
```

AST · строки 208–214

```
210 Объявляет — boost::system::error_code ec;
211 Объявляет — address_v6 addr = make_address_v6(str, ec);
212 Вызывает boost::asio::detail::throw_error(ec)
213 Возвращает addr
```

<a id="sym-1618445"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 216 · function

```
address_v6 boost::asio::ip::make_address_v6(const char * str,boost::system::error_code & ec)
```

AST · строки 216–225

```
219 Объявляет — address_v6::bytes_type bytes;
220 Объявляет — unsigned long scope_id = 0;
221 Если (boost::asio::detail::socket_ops::inet_pton( BOOST_ASIO_OS_DEF(AF_INET6), str, &bytes[0], &scope_id, ec) <= 0)
223   Возвращает address_v6()
224 Возвращает address_v6(bytes, static_cast<scope_id_type>(scope_id))
```

<a id="sym-1618446"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 227 · function

```
address_v6 boost::asio::ip::make_address_v6(const std::string & str)
```

AST · строки 227–230

```
229 Возвращает make_address_v6(str.c_str())
```

<a id="sym-1618447"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 232 · function

```
address_v6 boost::asio::ip::make_address_v6(const std::string & str,boost::system::error_code & ec)
```

AST · строки 232–236

```
235 Возвращает make_address_v6(str.c_str(), ec)
```

<a id="sym-1618448"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 240 · function

```
address_v6 boost::asio::ip::make_address_v6(string_view str)
```

AST · строки 240–243

```
242 Возвращает make_address_v6(static_cast<std::string>(str))
```

<a id="sym-1618449"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 245 · function

```
address_v6 boost::asio::ip::make_address_v6(string_view str,boost::system::error_code & ec)
```

AST · строки 245–249

```
248 Возвращает make_address_v6(static_cast<std::string>(str), ec)
```

<a id="sym-1618450"></a>

## boost::asio::ip::make_address_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 253 · function

```
address_v4 boost::asio::ip::make_address_v4(v4_mapped_t,const address_v6 & v6_addr)
```

AST · строки 253–266

```
256 Если (!v6_addr.is_v4_mapped())
258   Объявляет — bad_address_cast ex;
259   Вызывает boost::asio::detail::throw_exception(ex)
262 Объявляет — address_v6::bytes_type v6_bytes = v6_addr.to_bytes();
263 Объявляет — address_v4::bytes_type v4_bytes = { { v6_bytes[12], v6_bytes[13], v6_bytes[14], v6_bytes[15] } };
265 Возвращает address_v4(v4_bytes)
```

<a id="sym-1618451"></a>

## boost::asio::ip::make_address_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/address_v6.ipp, строка 268 · function

```
address_v6 boost::asio::ip::make_address_v6(v4_mapped_t,const address_v4 & v4_addr)
```

AST · строки 268–275

```
271 Объявляет — address_v4::bytes_type v4_bytes = v4_addr.to_bytes();
272 Объявляет — address_v6::bytes_type v6_bytes = { { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, v4_bytes[0], v4_bytes[1], v4_bytes[2], v4_bytes[3] } };
274 Возвращает address_v6(v6_bytes)
```

<a id="sym-1618452"></a>

## boost::asio::ip::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/basic_endpoint.hpp, строка 29 · function

```
std::basic_ostream<Elem,Traits> & boost::asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const basic_endpoint<InternetProtocol> & endpoint)
```

Границы Ctags · строки 29–35

```
33 Объявляет — boost::asio::ip::detail::endpoint tmp_ep(endpoint.address(), endpoint.port());
34 Возвращает os << tmp_ep.to_string().c_str()
```

<a id="sym-1618453"></a>

## boost::asio::ip::host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/host_name.ipp, строка 30 · function

```
std::string boost::asio::ip::host_name()
```

AST · строки 30–40

```
32 Объявляет — char name[1024];
33 Объявляет — boost::system::error_code ec;
34 Если (boost::asio::detail::socket_ops::gethostname(name, sizeof(name), ec) != 0)
36   Вызывает boost::asio::detail::throw_error(ec)
37   Возвращает std::string()
39 Возвращает std::string(name)
```

<a id="sym-1618454"></a>

## boost::asio::ip::host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/host_name.ipp, строка 42 · function

```
std::string boost::asio::ip::host_name(boost::system::error_code & ec)
```

AST · строки 42–48

```
44 Объявляет — char name[1024];
45 Если (boost::asio::detail::socket_ops::gethostname(name, sizeof(name), ec) != 0)
46   Возвращает std::string()
47 Возвращает std::string(name)
```

<a id="sym-1618455"></a>

## boost::asio::ip::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.hpp, строка 30 · function

```
std::basic_ostream<Elem,Traits> & boost::asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const network_v4 & addr)
```

Границы Ctags · строки 30–46

```
33 Объявляет — boost::system::error_code ec;
34 Объявляет — std::string s = addr.to_string(ec);
35 Если (ec)
37   Если (os.exceptions() & std::basic_ostream<Elem, Traits>::failbit)
38     Вызывает boost::asio::detail::throw_error(ec)
39   Иначе
40     Вызывает os.setstate(std::basic_ostream<Elem, Traits>::failbit)
42 Иначе
43   Цикл — for (std::string::iterator i = s.begin(); i != s.end(); ++i)
44     Операция — os << os.widen(*i)
45 Возвращает os
```

<a id="sym-1618456"></a>

## boost::asio::ip::network_v4::network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.ipp, строка 35 · function

```
boost::asio::ip::network_v4::network_v4(const address_v4 & addr,unsigned short prefix_len)
```

AST · строки 35–44

```
36 Инициализирует — : address_(addr), prefix_length_(prefix_len)
39 Если (prefix_len > 32)
41   Объявляет — std::out_of_range ex("prefix length too large");
42   Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1618457"></a>

## boost::asio::ip::network_v4::network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.ipp, строка 46 · function

```
boost::asio::ip::network_v4::network_v4(const address_v4 & addr,const address_v4 & mask)
```

AST · строки 46–93

```
47 Инициализирует — : address_(addr), prefix_length_(0)
50 Объявляет — address_v4::bytes_type mask_bytes = mask.to_bytes();
51 Объявляет — bool finished = false;
52 Цикл — for (std::size_t i = 0; i < mask_bytes.size(); ++i)
54   Если (finished)
56     Если (mask_bytes[i])
58       Объявляет — std::invalid_argument ex("non-contiguous netmask");
59       Вызывает boost::asio::detail::throw_exception(ex)
61     Переходит к следующей итерации — continue;
63   Иначе
65     Выбор ветви — switch (mask_bytes[i])
67       Ветка 255
68         Обновляет prefix_length_ операцией += с 8
69         Выходит из ближайшего цикла или switch — break;
70       Ветка 254
71         Обновляет prefix_length_ операцией += с 1
72       Ветка 252
73         Обновляет prefix_length_ операцией += с 1
74       Ветка 248
75         Обновляет prefix_length_ операцией += с 1
76       Ветка 240
77         Обновляет prefix_length_ операцией += с 1
78       Ветка 224
79         Обновляет prefix_length_ операцией += с 1
80       Ветка 192
81         Обновляет prefix_length_ операцией += с 1
82       Ветка 128
83         Обновляет prefix_length_ операцией += с 1
84       Ветка 0
85         Записывает в finished значение true
86         Выходит из ближайшего цикла или switch — break;
87       Ветка default
88         Объявляет — std::out_of_range ex("non-contiguous netmask");
89         Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1618458"></a>

## boost::asio::ip::network_v4::netmask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.ipp, строка 95 · function

```
address_v4 boost::asio::ip::network_v4::netmask() const
```

AST · строки 95–103

```
97 Объявляет — uint32_t nmbits = 0xffffffff;
98 Если (prefix_length_ == 0)
99   Записывает в nmbits значение 0
100 Иначе
101   Записывает в nmbits значение nmbits << (32 - prefix_length_)
102 Возвращает address_v4(nmbits)
```

<a id="sym-1618459"></a>

## boost::asio::ip::network_v4::hosts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.ipp, строка 105 · function

```
address_v4_range boost::asio::ip::network_v4::hosts() const
```

AST · строки 105–110

```
107 Возвращает is_host() ? address_v4_range(address_, address_v4(address_.to_uint() + 1)) : address_v4_range(address_v4(network().to_uint() + 1), broadcast())
```

<a id="sym-1618460"></a>

## boost::asio::ip::network_v4::is_subnet_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.ipp, строка 112 · function

```
bool boost::asio::ip::network_v4::is_subnet_of(const network_v4 & other) const
```

AST · строки 112–118

```
114 Если (other.prefix_length_ >= prefix_length_)
115   Возвращает false
116 Объявляет — const network_v4 me(address_, other.prefix_length_);
117 Возвращает other.canonical() == me.canonical()
```

<a id="sym-1618461"></a>

## boost::asio::ip::network_v4::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.ipp, строка 120 · function

```
std::string boost::asio::ip::network_v4::to_string() const
```

AST · строки 120–126

```
122 Объявляет — boost::system::error_code ec;
123 Объявляет — std::string addr = to_string(ec);
124 Вызывает boost::asio::detail::throw_error(ec)
125 Возвращает addr
```

<a id="sym-1618462"></a>

## boost::asio::ip::network_v4::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.ipp, строка 128 · function

```
std::string boost::asio::ip::network_v4::to_string(boost::system::error_code & ec) const
```

AST · строки 128–141

```
130 Объявляет — using namespace std;
131 Записывает в ec значение boost::system::error_code()
132 Объявляет — char prefix_len[16];
133 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SNPRINTF)
134   Вызывает snprintf(prefix_len, sizeof(prefix_len), "/%u", prefix_length_)
135   Ветка препроцессора — #elif defined(BOOST_ASIO_HAS_SECURE_RTL)
136     Вызывает sprintf_s(prefix_len, sizeof(prefix_len), "/%u", prefix_length_)
137     Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_SECURE_RTL)
138       Вызывает sprintf(prefix_len, "/%u", prefix_length_)
140 Возвращает address_.to_string() + prefix_len
```

<a id="sym-1618463"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.ipp, строка 143 · function

```
network_v4 boost::asio::ip::make_network_v4(const char * str)
```

AST · строки 143–146

```
145 Возвращает make_network_v4(std::string(str))
```

<a id="sym-1618464"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.ipp, строка 148 · function

```
network_v4 boost::asio::ip::make_network_v4(const char * str,boost::system::error_code & ec)
```

AST · строки 148–151

```
150 Возвращает make_network_v4(std::string(str), ec)
```

<a id="sym-1618465"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.ipp, строка 153 · function

```
network_v4 boost::asio::ip::make_network_v4(const std::string & str)
```

AST · строки 153–159

```
155 Объявляет — boost::system::error_code ec;
156 Объявляет — network_v4 net = make_network_v4(str, ec);
157 Вызывает boost::asio::detail::throw_error(ec)
158 Возвращает net
```

<a id="sym-1618466"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.ipp, строка 161 · function

```
network_v4 boost::asio::ip::make_network_v4(const std::string & str,boost::system::error_code & ec)
```

AST · строки 161–197

```
164 Объявляет — std::string::size_type pos = str.find_first_of("/");
166 Если (pos == std::string::npos)
168   Записывает в ec значение boost::asio::error::invalid_argument
169   Возвращает network_v4()
172 Если (pos == str.size() - 1)
174   Записывает в ec значение boost::asio::error::invalid_argument
175   Возвращает network_v4()
178 Объявляет — std::string::size_type end = str.find_first_not_of("0123456789", pos + 1);
179 Если (end != std::string::npos)
181   Записывает в ec значение boost::asio::error::invalid_argument
182   Возвращает network_v4()
185 Объявляет — const address_v4 addr = make_address_v4(str.substr(0, pos), ec);
186 Если (ec)
187   Возвращает network_v4()
189 Объявляет — const int prefix_len = std::atoi(str.substr(pos + 1).c_str());
190 Если (prefix_len < 0 || prefix_len > 32)
192   Записывает в ec значение boost::asio::error::invalid_argument
193   Возвращает network_v4()
196 Возвращает network_v4(addr, static_cast<unsigned short>(prefix_len))
```

<a id="sym-1618467"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.ipp, строка 201 · function

```
network_v4 boost::asio::ip::make_network_v4(string_view str)
```

AST · строки 201–204

```
203 Возвращает make_network_v4(static_cast<std::string>(str))
```

<a id="sym-1618468"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v4.ipp, строка 206 · function

```
network_v4 boost::asio::ip::make_network_v4(string_view str,boost::system::error_code & ec)
```

AST · строки 206–210

```
209 Возвращает make_network_v4(static_cast<std::string>(str), ec)
```

<a id="sym-1618469"></a>

## boost::asio::ip::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v6.hpp, строка 29 · function

```
std::basic_ostream<Elem,Traits> & boost::asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const network_v6 & addr)
```

Границы Ctags · строки 29–45

```
32 Объявляет — boost::system::error_code ec;
33 Объявляет — std::string s = addr.to_string(ec);
34 Если (ec)
36   Если (os.exceptions() & std::basic_ostream<Elem, Traits>::failbit)
37     Вызывает boost::asio::detail::throw_error(ec)
38   Иначе
39     Вызывает os.setstate(std::basic_ostream<Elem, Traits>::failbit)
41 Иначе
42   Цикл — for (std::string::iterator i = s.begin(); i != s.end(); ++i)
43     Операция — os << os.widen(*i)
44 Возвращает os
```

<a id="sym-1618470"></a>

## boost::asio::ip::network_v6::network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v6.ipp, строка 35 · function

```
boost::asio::ip::network_v6::network_v6(const address_v6 & addr,unsigned short prefix_len)
```

AST · строки 35–44

```
36 Инициализирует — : address_(addr), prefix_length_(prefix_len)
39 Если (prefix_len > 128)
41   Объявляет — std::out_of_range ex("prefix length too large");
42   Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1618471"></a>

## boost::asio::ip::network_v6::network

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v6.ipp, строка 46 · function

```
BOOST_ASIO_DECL address_v6 boost::asio::ip::network_v6::network() const
```

AST · строки 46–57

```
48 Объявляет — address_v6::bytes_type bytes(address_.to_bytes());
49 Цикл — for (std::size_t i = 0; i < 16; ++i)
51   Если (prefix_length_ <= i * 8)
52     Записывает в bytes[i] значение 0
53   Иначе
53     Если (prefix_length_ < (i + 1) * 8)
54       Обновляет bytes[i] операцией &= с 0xFF00 >> (prefix_length_ % 8)
56 Возвращает address_v6(bytes, address_.scope_id())
```

<a id="sym-1618472"></a>

## boost::asio::ip::network_v6::hosts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v6.ipp, строка 59 · function

```
address_v6_range boost::asio::ip::network_v6::hosts() const
```

AST · строки 59–79

```
61 Объявляет — address_v6::bytes_type begin_bytes(address_.to_bytes());
62 Объявляет — address_v6::bytes_type end_bytes(address_.to_bytes());
63 Цикл — for (std::size_t i = 0; i < 16; ++i)
65   Если (prefix_length_ <= i * 8)
67     Записывает в begin_bytes[i] значение 0
68     Записывает в end_bytes[i] значение 0xFF
70   Иначе
70     Если (prefix_length_ < (i + 1) * 8)
72       Обновляет begin_bytes[i] операцией &= с 0xFF00 >> (prefix_length_ % 8)
73       Обновляет end_bytes[i] операцией |= с 0xFF >> (prefix_length_ % 8)
76 Возвращает address_v6_range( address_v6_iterator(address_v6(begin_bytes, address_.scope_id())), ++address_v6_iterator(address_v6(end_bytes, address_.scope_id())))
```

<a id="sym-1618473"></a>

## boost::asio::ip::network_v6::is_subnet_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v6.ipp, строка 81 · function

```
bool boost::asio::ip::network_v6::is_subnet_of(const network_v6 & other) const
```

AST · строки 81–87

```
83 Если (other.prefix_length_ >= prefix_length_)
84   Возвращает false
85 Объявляет — const network_v6 me(address_, other.prefix_length_);
86 Возвращает other.canonical() == me.canonical()
```

<a id="sym-1618474"></a>

## boost::asio::ip::network_v6::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v6.ipp, строка 89 · function

```
std::string boost::asio::ip::network_v6::to_string() const
```

AST · строки 89–95

```
91 Объявляет — boost::system::error_code ec;
92 Объявляет — std::string addr = to_string(ec);
93 Вызывает boost::asio::detail::throw_error(ec)
94 Возвращает addr
```

<a id="sym-1618475"></a>

## boost::asio::ip::network_v6::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v6.ipp, строка 97 · function

```
std::string boost::asio::ip::network_v6::to_string(boost::system::error_code & ec) const
```

AST · строки 97–110

```
99 Объявляет — using namespace std;
100 Записывает в ec значение boost::system::error_code()
101 Объявляет — char prefix_len[16];
102 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SNPRINTF)
103   Вызывает snprintf(prefix_len, sizeof(prefix_len), "/%u", prefix_length_)
104   Ветка препроцессора — #elif defined(BOOST_ASIO_HAS_SECURE_RTL)
105     Вызывает sprintf_s(prefix_len, sizeof(prefix_len), "/%u", prefix_length_)
106     Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_SECURE_RTL)
107       Вызывает sprintf(prefix_len, "/%u", prefix_length_)
109 Возвращает address_.to_string() + prefix_len
```

<a id="sym-1618476"></a>

## boost::asio::ip::make_network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v6.ipp, строка 112 · function

```
network_v6 boost::asio::ip::make_network_v6(const char * str)
```

AST · строки 112–115

```
114 Возвращает make_network_v6(std::string(str))
```

<a id="sym-1618477"></a>

## boost::asio::ip::make_network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v6.ipp, строка 117 · function

```
network_v6 boost::asio::ip::make_network_v6(const char * str,boost::system::error_code & ec)
```

AST · строки 117–120

```
119 Возвращает make_network_v6(std::string(str), ec)
```

<a id="sym-1618478"></a>

## boost::asio::ip::make_network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v6.ipp, строка 122 · function

```
network_v6 boost::asio::ip::make_network_v6(const std::string & str)
```

AST · строки 122–128

```
124 Объявляет — boost::system::error_code ec;
125 Объявляет — network_v6 net = make_network_v6(str, ec);
126 Вызывает boost::asio::detail::throw_error(ec)
127 Возвращает net
```

<a id="sym-1618479"></a>

## boost::asio::ip::make_network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v6.ipp, строка 130 · function

```
network_v6 boost::asio::ip::make_network_v6(const std::string & str,boost::system::error_code & ec)
```

AST · строки 130–166

```
133 Объявляет — std::string::size_type pos = str.find_first_of("/");
135 Если (pos == std::string::npos)
137   Записывает в ec значение boost::asio::error::invalid_argument
138   Возвращает network_v6()
141 Если (pos == str.size() - 1)
143   Записывает в ec значение boost::asio::error::invalid_argument
144   Возвращает network_v6()
147 Объявляет — std::string::size_type end = str.find_first_not_of("0123456789", pos + 1);
148 Если (end != std::string::npos)
150   Записывает в ec значение boost::asio::error::invalid_argument
151   Возвращает network_v6()
154 Объявляет — const address_v6 addr = make_address_v6(str.substr(0, pos), ec);
155 Если (ec)
156   Возвращает network_v6()
158 Объявляет — const int prefix_len = std::atoi(str.substr(pos + 1).c_str());
159 Если (prefix_len < 0 || prefix_len > 128)
161   Записывает в ec значение boost::asio::error::invalid_argument
162   Возвращает network_v6()
165 Возвращает network_v6(addr, static_cast<unsigned short>(prefix_len))
```

<a id="sym-1618480"></a>

## boost::asio::ip::make_network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v6.ipp, строка 170 · function

```
network_v6 boost::asio::ip::make_network_v6(string_view str)
```

AST · строки 170–173

```
172 Возвращает make_network_v6(static_cast<std::string>(str))
```

<a id="sym-1618481"></a>

## boost::asio::ip::make_network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/impl/network_v6.ipp, строка 175 · function

```
network_v6 boost::asio::ip::make_network_v6(string_view str,boost::system::error_code & ec)
```

AST · строки 175–179

```
178 Возвращает make_network_v6(static_cast<std::string>(str), ec)
```

<a id="sym-1618482"></a>

## boost::asio::ip::network_v4::network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 44 · function

```
boost::asio::ip::network_v4::network_v4()
```

AST · строки 44–48

```
45 Инициализирует — : address_(), prefix_length_(0)
47 Пустое тело функции.
```

<a id="sym-1618483"></a>

## boost::asio::ip::network_v4::network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 51 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::network_v4::network_v4(const address_v4 & addr,unsigned short prefix_len)
```

Комментарий исходника

```
Construct a network based on the specified address and prefix length.
```

<a id="sym-1618484"></a>

## boost::asio::ip::network_v4::network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 55 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::network_v4::network_v4(const address_v4 & addr,const address_v4 & mask)
```

Комментарий исходника

```
Construct network based on the specified address and netmask.
```

<a id="sym-1618485"></a>

## boost::asio::ip::network_v4::network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 59 · function

```
boost::asio::ip::network_v4::network_v4(const network_v4 & other)
```

AST · строки 59–63

```
60 Инициализирует — : address_(other.address_), prefix_length_(other.prefix_length_)
62 Пустое тело функции.
```

<a id="sym-1618486"></a>

## boost::asio::ip::network_v4::network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 66 · function

```
boost::asio::ip::network_v4::network_v4(network_v4 && other)
```

AST · строки 66–70

```
67 Инициализирует — : address_(static_cast<address_v4&&>(other.address_)), prefix_length_(other.prefix_length_)
69 Пустое тело функции.
```

<a id="sym-1618487"></a>

## boost::asio::ip::network_v4::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 73 · function

```
network_v4 & boost::asio::ip::network_v4::operator =(const network_v4 & other)
```

Границы Ctags · строки 73–78

```
75 Записывает в address_ значение other.address_
76 Записывает в prefix_length_ значение other.prefix_length_
77 Возвращает *this
```

<a id="sym-1618488"></a>

## boost::asio::ip::network_v4::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 81 · function

```
network_v4 & boost::asio::ip::network_v4::operator =(network_v4 && other)
```

Границы Ctags · строки 81–86

```
83 Записывает в address_ значение static_cast<address_v4&&>(other.address_)
84 Записывает в prefix_length_ значение other.prefix_length_
85 Возвращает *this
```

<a id="sym-1618489"></a>

## boost::asio::ip::network_v4::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 89 · function

```
address_v4 boost::asio::ip::network_v4::address() const
```

AST · строки 89–92

```
91 Возвращает address_
```

<a id="sym-1618490"></a>

## boost::asio::ip::network_v4::prefix_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 96 · function

```
unsigned short boost::asio::ip::network_v4::prefix_length() const
```

AST · строки 96–99

```
98 Возвращает prefix_length_
```

<a id="sym-1618491"></a>

## boost::asio::ip::network_v4::netmask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 102 · prototype

```
BOOST_ASIO_DECL address_v4 boost::asio::ip::network_v4::netmask() const
```

Комментарий исходника

```
Obtain the netmask that was specified when the network object was created.
```

<a id="sym-1618492"></a>

## boost::asio::ip::network_v4::network

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 105 · function

```
address_v4 boost::asio::ip::network_v4::network() const
```

AST · строки 105–108

```
107 Возвращает address_v4(address_.to_uint() & netmask().to_uint())
```

<a id="sym-1618493"></a>

## boost::asio::ip::network_v4::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 111 · function

```
address_v4 boost::asio::ip::network_v4::broadcast() const
```

AST · строки 111–114

```
113 Возвращает address_v4(network().to_uint() | (netmask().to_uint() ^ 0xFFFFFFFF))
```

<a id="sym-1618494"></a>

## boost::asio::ip::network_v4::hosts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 117 · prototype

```
BOOST_ASIO_DECL address_v4_range boost::asio::ip::network_v4::hosts() const
```

Комментарий исходника

```
Obtain an address range corresponding to the hosts in the network.
```

<a id="sym-1618495"></a>

## boost::asio::ip::network_v4::canonical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 120 · function

```
network_v4 boost::asio::ip::network_v4::canonical() const
```

AST · строки 120–123

```
122 Возвращает network_v4(network(), prefix_length())
```

<a id="sym-1618496"></a>

## boost::asio::ip::network_v4::is_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 126 · function

```
bool boost::asio::ip::network_v4::is_host() const
```

Результат определяет оператор == для левого операнда prefix_length_ и правого операнда 32.

AST · строки 126–129

```
128 Возвращает prefix_length_ == 32
```

<a id="sym-1618497"></a>

## boost::asio::ip::network_v4::is_subnet_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 132 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::network_v4::is_subnet_of(const network_v4 & other) const
```

Комментарий исходника

```
Test if a network is a real subnet of another network.
```

<a id="sym-1618498"></a>

## boost::asio::ip::network_v4::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 135 · prototype

```
BOOST_ASIO_DECL std::string boost::asio::ip::network_v4::to_string() const
```

Комментарий исходника

```
Get the network as an address in dotted decimal format.
```

<a id="sym-1618499"></a>

## boost::asio::ip::network_v4::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 138 · prototype

```
BOOST_ASIO_DECL std::string boost::asio::ip::network_v4::to_string(boost::system::error_code & ec) const
```

Комментарий исходника

```
Get the network as an address in dotted decimal format.
```

<a id="sym-1618500"></a>

## boost::asio::ip::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 141 · function

```
bool boost::asio::ip::operator ==(const network_v4 & a,const network_v4 & b)
```

AST · строки 141–144

```
143 Возвращает a.address_ == b.address_ && a.prefix_length_ == b.prefix_length_
```

<a id="sym-1618501"></a>

## boost::asio::ip::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 147 · function

```
bool boost::asio::ip::operator !=(const network_v4 & a,const network_v4 & b)
```

AST · строки 147–150

```
149 Возвращает !(a == b)
```

<a id="sym-1618502"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 161 · function

```
network_v4 boost::asio::ip::make_network_v4(const address_v4 & addr,unsigned short prefix_len)
```

Возвращает результат network_v4 с аргументами addr, prefix_len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–165

```
164 Возвращает network_v4(addr, prefix_len)
```

<a id="sym-1618503"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 171 · function

```
network_v4 boost::asio::ip::make_network_v4(const address_v4 & addr,const address_v4 & mask)
```

Возвращает результат network_v4 с аргументами addr, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–175

```
174 Возвращает network_v4(addr, mask)
```

<a id="sym-1618504"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 182 · prototype

```
BOOST_ASIO_DECL network_v4 boost::asio::ip::make_network_v4(const char * str)
```

Комментарий исходника

```
@relates network_v4
```

<a id="sym-1618505"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 189 · prototype

```
BOOST_ASIO_DECL network_v4 boost::asio::ip::make_network_v4(const char * str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates network_v4
```

<a id="sym-1618506"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 197 · prototype

```
BOOST_ASIO_DECL network_v4 boost::asio::ip::make_network_v4(const std::string & str)
```

Комментарий исходника

```
@relates network_v4
```

<a id="sym-1618507"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 204 · prototype

```
BOOST_ASIO_DECL network_v4 boost::asio::ip::make_network_v4(const std::string & str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates network_v4
```

<a id="sym-1618508"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 215 · prototype

```
BOOST_ASIO_DECL network_v4 boost::asio::ip::make_network_v4(string_view str)
```

Комментарий исходника

```
@relates network_v4
```

<a id="sym-1618509"></a>

## boost::asio::ip::make_network_v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 222 · prototype

```
BOOST_ASIO_DECL network_v4 boost::asio::ip::make_network_v4(string_view str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates network_v4
```

<a id="sym-1618510"></a>

## boost::asio::ip::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v4.hpp, строка 243 · prototype

```
std::basic_ostream<Elem,Traits> & boost::asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const network_v4 & net)
```

[Разбор связанной реализации](symbols-1619.md#sym-1618455)

Комментарий исходника

```
Used to output a human-readable string for a specified network.

@param os The output stream to which the string will be written.

@param net The network to be written.

@return The output stream.

@relates boost::asio::ip::address_v4
```

<a id="sym-1618511"></a>

## boost::asio::ip::network_v6::network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 44 · function

```
boost::asio::ip::network_v6::network_v6()
```

AST · строки 44–48

```
45 Инициализирует — : address_(), prefix_length_(0)
47 Пустое тело функции.
```

<a id="sym-1618512"></a>

## boost::asio::ip::network_v6::network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 51 · prototype

```
BOOST_ASIO_DECL boost::asio::ip::network_v6::network_v6(const address_v6 & addr,unsigned short prefix_len)
```

Комментарий исходника

```
Construct a network based on the specified address and prefix length.
```

<a id="sym-1618513"></a>

## boost::asio::ip::network_v6::network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 55 · function

```
boost::asio::ip::network_v6::network_v6(const network_v6 & other)
```

AST · строки 55–59

```
56 Инициализирует — : address_(other.address_), prefix_length_(other.prefix_length_)
58 Пустое тело функции.
```

<a id="sym-1618514"></a>

## boost::asio::ip::network_v6::network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 62 · function

```
boost::asio::ip::network_v6::network_v6(network_v6 && other)
```

AST · строки 62–66

```
63 Инициализирует — : address_(static_cast<address_v6&&>(other.address_)), prefix_length_(other.prefix_length_)
65 Пустое тело функции.
```

<a id="sym-1618515"></a>

## boost::asio::ip::network_v6::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 69 · function

```
network_v6 & boost::asio::ip::network_v6::operator =(const network_v6 & other)
```

Границы Ctags · строки 69–74

```
71 Записывает в address_ значение other.address_
72 Записывает в prefix_length_ значение other.prefix_length_
73 Возвращает *this
```

<a id="sym-1618516"></a>

## boost::asio::ip::network_v6::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 77 · function

```
network_v6 & boost::asio::ip::network_v6::operator =(network_v6 && other)
```

Границы Ctags · строки 77–82

```
79 Записывает в address_ значение static_cast<address_v6&&>(other.address_)
80 Записывает в prefix_length_ значение other.prefix_length_
81 Возвращает *this
```

<a id="sym-1618517"></a>

## boost::asio::ip::network_v6::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 85 · function

```
address_v6 boost::asio::ip::network_v6::address() const
```

AST · строки 85–88

```
87 Возвращает address_
```

<a id="sym-1618518"></a>

## boost::asio::ip::network_v6::prefix_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 92 · function

```
unsigned short boost::asio::ip::network_v6::prefix_length() const
```

AST · строки 92–95

```
94 Возвращает prefix_length_
```

<a id="sym-1618519"></a>

## boost::asio::ip::network_v6::network

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 98 · prototype

```
BOOST_ASIO_DECL address_v6 boost::asio::ip::network_v6::network() const
```

[Разбор связанной реализации](symbols-1619.md#sym-1618471)

Комментарий исходника

```
Obtain an address object that represents the network address.
```

<a id="sym-1618520"></a>

## boost::asio::ip::network_v6::hosts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 101 · prototype

```
BOOST_ASIO_DECL address_v6_range boost::asio::ip::network_v6::hosts() const
```

Комментарий исходника

```
Obtain an address range corresponding to the hosts in the network.
```

<a id="sym-1618521"></a>

## boost::asio::ip::network_v6::canonical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 104 · function

```
network_v6 boost::asio::ip::network_v6::canonical() const
```

AST · строки 104–107

```
106 Возвращает network_v6(network(), prefix_length())
```

<a id="sym-1618522"></a>

## boost::asio::ip::network_v6::is_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 110 · function

```
bool boost::asio::ip::network_v6::is_host() const
```

Результат определяет оператор == для левого операнда prefix_length_ и правого операнда 128.

AST · строки 110–113

```
112 Возвращает prefix_length_ == 128
```

<a id="sym-1618523"></a>

## boost::asio::ip::network_v6::is_subnet_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 116 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ip::network_v6::is_subnet_of(const network_v6 & other) const
```

Комментарий исходника

```
Test if a network is a real subnet of another network.
```

<a id="sym-1618524"></a>

## boost::asio::ip::network_v6::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 119 · prototype

```
BOOST_ASIO_DECL std::string boost::asio::ip::network_v6::to_string() const
```

Комментарий исходника

```
Get the network as an address in dotted decimal format.
```

<a id="sym-1618525"></a>

## boost::asio::ip::network_v6::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 122 · prototype

```
BOOST_ASIO_DECL std::string boost::asio::ip::network_v6::to_string(boost::system::error_code & ec) const
```

Комментарий исходника

```
Get the network as an address in dotted decimal format.
```

<a id="sym-1618526"></a>

## boost::asio::ip::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 125 · function

```
bool boost::asio::ip::operator ==(const network_v6 & a,const network_v6 & b)
```

AST · строки 125–128

```
127 Возвращает a.address_ == b.address_ && a.prefix_length_ == b.prefix_length_
```

<a id="sym-1618527"></a>

## boost::asio::ip::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 131 · function

```
bool boost::asio::ip::operator !=(const network_v6 & a,const network_v6 & b)
```

AST · строки 131–134

```
133 Возвращает !(a == b)
```

<a id="sym-1618528"></a>

## boost::asio::ip::make_network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 145 · function

```
network_v6 boost::asio::ip::make_network_v6(const address_v6 & addr,unsigned short prefix_len)
```

Возвращает результат network_v6 с аргументами addr, prefix_len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–149

```
148 Возвращает network_v6(addr, prefix_len)
```

<a id="sym-1618529"></a>

## boost::asio::ip::make_network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 156 · prototype

```
BOOST_ASIO_DECL network_v6 boost::asio::ip::make_network_v6(const char * str)
```

Комментарий исходника

```
@relates network_v6
```

<a id="sym-1618530"></a>

## boost::asio::ip::make_network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 163 · prototype

```
BOOST_ASIO_DECL network_v6 boost::asio::ip::make_network_v6(const char * str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates network_v6
```

<a id="sym-1618531"></a>

## boost::asio::ip::make_network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 171 · prototype

```
BOOST_ASIO_DECL network_v6 boost::asio::ip::make_network_v6(const std::string & str)
```

Комментарий исходника

```
@relates network_v6
```

<a id="sym-1618532"></a>

## boost::asio::ip::make_network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 178 · prototype

```
BOOST_ASIO_DECL network_v6 boost::asio::ip::make_network_v6(const std::string & str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates network_v6
```

<a id="sym-1618533"></a>

## boost::asio::ip::make_network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 189 · prototype

```
BOOST_ASIO_DECL network_v6 boost::asio::ip::make_network_v6(string_view str)
```

Комментарий исходника

```
@relates network_v6
```

<a id="sym-1618534"></a>

## boost::asio::ip::make_network_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 196 · prototype

```
BOOST_ASIO_DECL network_v6 boost::asio::ip::make_network_v6(string_view str,boost::system::error_code & ec)
```

Комментарий исходника

```
@relates network_v6
```

<a id="sym-1618535"></a>

## boost::asio::ip::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/network_v6.hpp, строка 217 · prototype

```
std::basic_ostream<Elem,Traits> & boost::asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const network_v6 & net)
```

[Разбор связанной реализации](symbols-1619.md#sym-1618469)

Комментарий исходника

```
Used to output a human-readable string for a specified network.

@param os The output stream to which the string will be written.

@param net The network to be written.

@return The output stream.

@relates boost::asio::ip::address_v6
```

<a id="sym-1618536"></a>

## boost::asio::ip::resolver_base::~resolver_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/resolver_base.hpp, строка 120 · function

```
boost::asio::ip::resolver_base::~resolver_base()
```

AST · строки 120–122

```
121 Пустое тело функции.
```

<a id="sym-1618537"></a>

## boost::asio::ip::resolver_query_base::~resolver_query_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/resolver_query_base.hpp, строка 34 · function

```
boost::asio::ip::resolver_query_base::~resolver_query_base()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1618538"></a>

## boost::asio::ip::tcp::v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/tcp.hpp, строка 53 · function

```
tcp boost::asio::ip::tcp::v4()
```

AST · строки 53–56

```
55 Возвращает tcp(BOOST_ASIO_OS_DEF(AF_INET))
```

<a id="sym-1618539"></a>

## boost::asio::ip::tcp::v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/tcp.hpp, строка 59 · function

```
tcp boost::asio::ip::tcp::v6()
```

AST · строки 59–62

```
61 Возвращает tcp(BOOST_ASIO_OS_DEF(AF_INET6))
```

<a id="sym-1618540"></a>

## boost::asio::ip::tcp::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/tcp.hpp, строка 65 · function

```
int boost::asio::ip::tcp::type() const
```

Возвращает результат BOOST_ASIO_OS_DEF с аргументами SOCK_STREAM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает BOOST_ASIO_OS_DEF(SOCK_STREAM)
```

<a id="sym-1618541"></a>

## boost::asio::ip::tcp::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/tcp.hpp, строка 71 · function

```
int boost::asio::ip::tcp::protocol() const
```

Возвращает результат BOOST_ASIO_OS_DEF с аргументами IPPROTO_TCP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает BOOST_ASIO_OS_DEF(IPPROTO_TCP)
```

<a id="sym-1618542"></a>

## boost::asio::ip::tcp::family

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/tcp.hpp, строка 77 · function

```
int boost::asio::ip::tcp::family() const
```

AST · строки 77–80

```
79 Возвращает family_
```

<a id="sym-1618543"></a>

## boost::asio::ip::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/tcp.hpp, строка 130 · function

```
bool boost::asio::ip::operator ==(const tcp & p1,const tcp & p2)
```

Результат определяет оператор == для левого операнда p1.family_ и правого операнда p2.family_.

AST · строки 130–133

```
132 Возвращает p1.family_ == p2.family_
```

<a id="sym-1618544"></a>

## boost::asio::ip::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/tcp.hpp, строка 136 · function

```
bool boost::asio::ip::operator !=(const tcp & p1,const tcp & p2)
```

Результат определяет оператор != для левого операнда p1.family_ и правого операнда p2.family_.

AST · строки 136–139

```
138 Возвращает p1.family_ != p2.family_
```

<a id="sym-1618545"></a>

## boost::asio::ip::tcp::tcp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/tcp.hpp, строка 143 · function

```
boost::asio::ip::tcp::tcp(int protocol_family)
```

AST · строки 143–146

```
144 Инициализирует — : family_(protocol_family)
145 Пустое тело функции.
```

<a id="sym-1618546"></a>

## boost::asio::ip::udp::v4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/udp.hpp, строка 50 · function

```
udp boost::asio::ip::udp::v4()
```

AST · строки 50–53

```
52 Возвращает udp(BOOST_ASIO_OS_DEF(AF_INET))
```

<a id="sym-1618547"></a>

## boost::asio::ip::udp::v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/udp.hpp, строка 56 · function

```
udp boost::asio::ip::udp::v6()
```

AST · строки 56–59

```
58 Возвращает udp(BOOST_ASIO_OS_DEF(AF_INET6))
```

<a id="sym-1618548"></a>

## boost::asio::ip::udp::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/udp.hpp, строка 62 · function

```
int boost::asio::ip::udp::type() const
```

Возвращает результат BOOST_ASIO_OS_DEF с аргументами SOCK_DGRAM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает BOOST_ASIO_OS_DEF(SOCK_DGRAM)
```

<a id="sym-1618549"></a>

## boost::asio::ip::udp::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/udp.hpp, строка 68 · function

```
int boost::asio::ip::udp::protocol() const
```

Возвращает результат BOOST_ASIO_OS_DEF с аргументами IPPROTO_UDP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает BOOST_ASIO_OS_DEF(IPPROTO_UDP)
```

<a id="sym-1618550"></a>

## boost::asio::ip::udp::family

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/udp.hpp, строка 74 · function

```
int boost::asio::ip::udp::family() const
```

AST · строки 74–77

```
76 Возвращает family_
```

<a id="sym-1618551"></a>

## boost::asio::ip::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/udp.hpp, строка 86 · function

```
bool boost::asio::ip::operator ==(const udp & p1,const udp & p2)
```

Результат определяет оператор == для левого операнда p1.family_ и правого операнда p2.family_.

AST · строки 86–89

```
88 Возвращает p1.family_ == p2.family_
```

<a id="sym-1618552"></a>

## boost::asio::ip::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/udp.hpp, строка 92 · function

```
bool boost::asio::ip::operator !=(const udp & p1,const udp & p2)
```

Результат определяет оператор != для левого операнда p1.family_ и правого операнда p2.family_.

AST · строки 92–95

```
94 Возвращает p1.family_ != p2.family_
```

<a id="sym-1618553"></a>

## boost::asio::ip::udp::udp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ip/udp.hpp, строка 99 · function

```
boost::asio::ip::udp::udp(int protocol_family)
```

AST · строки 99–102

```
100 Инициализирует — : family_(protocol_family)
101 Пустое тело функции.
```

<a id="sym-1618554"></a>

## boost::asio::detail::is_read_buffered_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/is_read_buffered.hpp, строка 30 · prototype

```
char boost::asio::detail::is_read_buffered_helper(buffered_stream<Stream> * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618555"></a>

## boost::asio::detail::is_read_buffered_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/is_read_buffered.hpp, строка 33 · prototype

```
char boost::asio::detail::is_read_buffered_helper(buffered_read_stream<Stream> * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618556"></a>

## boost::asio::detail::is_read_buffered_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/is_read_buffered.hpp, строка 36 · prototype

```
is_read_buffered_big_type boost::asio::detail::is_read_buffered_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618557"></a>

## boost::asio::detail::is_write_buffered_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/is_write_buffered.hpp, строка 30 · prototype

```
char boost::asio::detail::is_write_buffered_helper(buffered_stream<Stream> * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618558"></a>

## boost::asio::detail::is_write_buffered_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/is_write_buffered.hpp, строка 33 · prototype

```
char boost::asio::detail::is_write_buffered_helper(buffered_write_stream<Stream> * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618559"></a>

## boost::asio::detail::is_write_buffered_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/is_write_buffered.hpp, строка 36 · prototype

```
is_write_buffered_big_type boost::asio::detail::is_write_buffered_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618560"></a>

## boost::asio::local::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 64 · function

```
boost::asio::local::basic_endpoint::basic_endpoint()
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-1618561"></a>

## boost::asio::local::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 69 · function

```
boost::asio::local::basic_endpoint::basic_endpoint(const char * path_name)
```

AST · строки 69–72

```
70 Инициализирует — : impl_(path_name)
71 Пустое тело функции.
```

<a id="sym-1618562"></a>

## boost::asio::local::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 75 · function

```
boost::asio::local::basic_endpoint::basic_endpoint(const std::string & path_name)
```

AST · строки 75–78

```
76 Инициализирует — : impl_(path_name)
77 Пустое тело функции.
```

<a id="sym-1618563"></a>

## boost::asio::local::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 82 · function

```
boost::asio::local::basic_endpoint::basic_endpoint(string_view path_name)
```

AST · строки 82–85

```
83 Инициализирует — : impl_(path_name)
84 Пустое тело функции.
```

<a id="sym-1618564"></a>

## boost::asio::local::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 89 · function

```
boost::asio::local::basic_endpoint::basic_endpoint(const basic_endpoint & other)
```

AST · строки 89–92

```
90 Инициализирует — : impl_(other.impl_)
91 Пустое тело функции.
```

<a id="sym-1618565"></a>

## boost::asio::local::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 95 · function

```
boost::asio::local::basic_endpoint::basic_endpoint(basic_endpoint && other)
```

AST · строки 95–98

```
96 Инициализирует — : impl_(other.impl_)
97 Пустое тело функции.
```

<a id="sym-1618566"></a>

## boost::asio::local::basic_endpoint::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 101 · function

```
basic_endpoint & boost::asio::local::basic_endpoint::operator =(const basic_endpoint & other)
```

Границы Ctags · строки 101–105

```
103 Записывает в impl_ значение other.impl_
104 Возвращает *this
```

<a id="sym-1618567"></a>

## boost::asio::local::basic_endpoint::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 108 · function

```
basic_endpoint & boost::asio::local::basic_endpoint::operator =(basic_endpoint && other)
```

Границы Ctags · строки 108–112

```
110 Записывает в impl_ значение other.impl_
111 Возвращает *this
```

<a id="sym-1618568"></a>

## boost::asio::local::basic_endpoint::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 115 · function

```
protocol_type boost::asio::local::basic_endpoint::protocol() const
```

Возвращает результат protocol_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает protocol_type()
```

<a id="sym-1618569"></a>

## boost::asio::local::basic_endpoint::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 121 · function

```
data_type * boost::asio::local::basic_endpoint::data()
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает impl_.data()
```

<a id="sym-1618570"></a>

## boost::asio::local::basic_endpoint::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 127 · function

```
const data_type * boost::asio::local::basic_endpoint::data() const
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает impl_.data()
```

<a id="sym-1618571"></a>

## boost::asio::local::basic_endpoint::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 133 · function

```
std::size_t boost::asio::local::basic_endpoint::size() const
```

Возвращает результат impl_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает impl_.size()
```

<a id="sym-1618572"></a>

## boost::asio::local::basic_endpoint::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 139 · function

```
void boost::asio::local::basic_endpoint::resize(std::size_t new_size)
```

Передаёт управление impl_.resize с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает impl_.resize(new_size)
```

<a id="sym-1618573"></a>

## boost::asio::local::basic_endpoint::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 145 · function

```
std::size_t boost::asio::local::basic_endpoint::capacity() const
```

Возвращает результат impl_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает impl_.capacity()
```

<a id="sym-1618574"></a>

## boost::asio::local::basic_endpoint::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 151 · function

```
std::string boost::asio::local::basic_endpoint::path() const
```

Возвращает результат impl_.path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает impl_.path()
```

<a id="sym-1618575"></a>

## boost::asio::local::basic_endpoint::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 157 · function

```
void boost::asio::local::basic_endpoint::path(const char * p)
```

Передаёт управление impl_.path с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает impl_.path(p)
```

<a id="sym-1618576"></a>

## boost::asio::local::basic_endpoint::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 163 · function

```
void boost::asio::local::basic_endpoint::path(const std::string & p)
```

Передаёт управление impl_.path с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает impl_.path(p)
```

<a id="sym-1618577"></a>

## boost::asio::local::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 169 · function

```
bool boost::asio::local::operator ==(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

Результат определяет оператор == для левого операнда e1.impl_ и правого операнда e2.impl_.

AST · строки 169–173

```
172 Возвращает e1.impl_ == e2.impl_
```

<a id="sym-1618578"></a>

## boost::asio::local::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 176 · function

```
bool boost::asio::local::operator !=(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

AST · строки 176–180

```
179 Возвращает !(e1.impl_ == e2.impl_)
```

<a id="sym-1618579"></a>

## boost::asio::local::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 183 · function

```
bool boost::asio::local::operator <(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

Результат определяет оператор < для левого операнда e1.impl_ и правого операнда e2.impl_.

AST · строки 183–187

```
186 Возвращает e1.impl_ < e2.impl_
```

<a id="sym-1618580"></a>

## boost::asio::local::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 190 · function

```
bool boost::asio::local::operator >(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

Результат определяет оператор < для левого операнда e2.impl_ и правого операнда e1.impl_.

AST · строки 190–194

```
193 Возвращает e2.impl_ < e1.impl_
```

<a id="sym-1618581"></a>

## boost::asio::local::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 197 · function

```
bool boost::asio::local::operator <=(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

AST · строки 197–201

```
200 Возвращает !(e2 < e1)
```

<a id="sym-1618582"></a>

## boost::asio::local::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 204 · function

```
bool boost::asio::local::operator >=(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

AST · строки 204–208

```
207 Возвращает !(e1 < e2)
```

<a id="sym-1618583"></a>

## boost::asio::local::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/basic_endpoint.hpp, строка 228 · function

```
std::basic_ostream<Elem,Traits> & boost::asio::local::operator <<(std::basic_ostream<Elem,Traits> & os,const basic_endpoint<Protocol> & endpoint)
```

Границы Ctags · строки 228–234

```
232 Операция — os << endpoint.path()
233 Возвращает os
```

<a id="sym-1618584"></a>

## boost::asio::local::connect_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/connect_pair.hpp, строка 37 · prototype

```
void boost::asio::local::connect_pair(basic_socket<Protocol,Executor1> & socket1,basic_socket<Protocol,Executor2> & socket2)
```

[Разбор связанной реализации](symbols-1619.md#sym-1618586)

Комментарий исходника

```
Create a pair of connected sockets.
```

<a id="sym-1618585"></a>

## boost::asio::local::connect_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/connect_pair.hpp, строка 42 · prototype

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::local::connect_pair(basic_socket<Protocol,Executor1> & socket1,basic_socket<Protocol,Executor2> & socket2,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1619.md#sym-1618587)

Комментарий исходника

```
Create a pair of connected sockets.
```

<a id="sym-1618586"></a>

## boost::asio::local::connect_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/connect_pair.hpp, строка 46 · function

```
void boost::asio::local::connect_pair(basic_socket<Protocol,Executor1> & socket1,basic_socket<Protocol,Executor2> & socket2)
```

AST · строки 46–52

```
49 Объявляет — boost::system::error_code ec;
50 Вызывает connect_pair(socket1, socket2, ec)
51 Вызывает boost::asio::detail::throw_error(ec, "connect_pair")
```

<a id="sym-1618587"></a>

## boost::asio::local::connect_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/connect_pair.hpp, строка 55 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::local::connect_pair(basic_socket<Protocol,Executor1> & socket1,basic_socket<Protocol,Executor2> & socket2,boost::system::error_code & ec)
```

AST · строки 55–92

```
60 Объявляет — boost::asio::local::basic_endpoint<Protocol>* tmp = static_cast<typename Protocol::endpoint*>(0);
62 Операция — (void)tmp
64 Объявляет — Protocol protocol;
65 Объявляет — boost::asio::detail::socket_type sv[2];
66 Если (boost::asio::detail::socket_ops::socketpair(protocol.family(), protocol.type(), protocol.protocol(), sv, ec) == boost::asio::detail::socket_error_retval)
69   Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
71 Вызывает socket1.assign(protocol, sv[0], ec)
72 Если (ec)
74   Объявляет — boost::system::error_code temp_ec;
75   Объявляет — boost::asio::detail::socket_ops::state_type state[2] = { 0, 0 };
76   Вызывает boost::asio::detail::socket_ops::close(sv[0], state[0], true, temp_ec)
77   Вызывает boost::asio::detail::socket_ops::close(sv[1], state[1], true, temp_ec)
78   Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
81 Вызывает socket2.assign(protocol, sv[1], ec)
82 Если (ec)
84   Объявляет — boost::system::error_code temp_ec;
85   Вызывает socket1.close(temp_ec)
86   Объявляет — boost::asio::detail::socket_ops::state_type state = 0;
87   Вызывает boost::asio::detail::socket_ops::close(sv[1], state, true, temp_ec)
88   Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
91 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1618588"></a>

## boost::asio::local::datagram_protocol::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/datagram_protocol.hpp, строка 49 · function

```
int boost::asio::local::datagram_protocol::type() const
```

AST · строки 49–52

```
51 Возвращает SOCK_DGRAM
```

<a id="sym-1618589"></a>

## boost::asio::local::datagram_protocol::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/datagram_protocol.hpp, строка 55 · function

```
int boost::asio::local::datagram_protocol::protocol() const
```

AST · строки 55–58

```
57 Возвращает 0
```

<a id="sym-1618590"></a>

## boost::asio::local::datagram_protocol::family

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/datagram_protocol.hpp, строка 61 · function

```
int boost::asio::local::datagram_protocol::family() const
```

AST · строки 61–64

```
63 Возвращает AF_UNIX
```

<a id="sym-1618591"></a>

## boost::asio::local::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 40 · prototype

```
BOOST_ASIO_DECL boost::asio::local::detail::endpoint::endpoint()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1618592"></a>

## boost::asio::local::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 43 · prototype

```
BOOST_ASIO_DECL boost::asio::local::detail::endpoint::endpoint(const char * path_name)
```

Комментарий исходника

```
Construct an endpoint using the specified path name.
```

<a id="sym-1618593"></a>

## boost::asio::local::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 46 · prototype

```
BOOST_ASIO_DECL boost::asio::local::detail::endpoint::endpoint(const std::string & path_name)
```

Комментарий исходника

```
Construct an endpoint using the specified path name.
```

<a id="sym-1618594"></a>

## boost::asio::local::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 50 · prototype

```
BOOST_ASIO_DECL boost::asio::local::detail::endpoint::endpoint(string_view path_name)
```

Комментарий исходника

```
Construct an endpoint using the specified path name.
```

<a id="sym-1618595"></a>

## boost::asio::local::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 54 · function

```
boost::asio::local::detail::endpoint::endpoint(const endpoint & other)
```

AST · строки 54–58

```
55 Инициализирует — : data_(other.data_), path_length_(other.path_length_)
57 Пустое тело функции.
```

<a id="sym-1618596"></a>

## boost::asio::local::detail::endpoint::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 61 · function

```
endpoint & boost::asio::local::detail::endpoint::operator =(const endpoint & other)
```

Границы Ctags · строки 61–66

```
63 Записывает в data_ значение other.data_
64 Записывает в path_length_ значение other.path_length_
65 Возвращает *this
```

<a id="sym-1618597"></a>

## boost::asio::local::detail::endpoint::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 69 · function

```
boost::asio::detail::socket_addr_type * boost::asio::local::detail::endpoint::data()
```

Применяет унарный оператор & к data_.base и возвращает результат.

AST · строки 69–72

```
71 Возвращает &data_.base
```

<a id="sym-1618598"></a>

## boost::asio::local::detail::endpoint::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 75 · function

```
const boost::asio::detail::socket_addr_type * boost::asio::local::detail::endpoint::data() const
```

Применяет унарный оператор & к data_.base и возвращает результат.

AST · строки 75–78

```
77 Возвращает &data_.base
```

<a id="sym-1618599"></a>

## boost::asio::local::detail::endpoint::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 81 · function

```
std::size_t boost::asio::local::detail::endpoint::size() const
```

AST · строки 81–85

```
83 Возвращает path_length_ + offsetof(boost::asio::detail::sockaddr_un_type, sun_path)
```

<a id="sym-1618600"></a>

## boost::asio::local::detail::endpoint::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 88 · prototype

```
BOOST_ASIO_DECL void boost::asio::local::detail::endpoint::resize(std::size_t size)
```

Комментарий исходника

```
Set the underlying size of the endpoint in the native type.
```

<a id="sym-1618601"></a>

## boost::asio::local::detail::endpoint::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 91 · function

```
std::size_t boost::asio::local::detail::endpoint::capacity() const
```

Возвращает результат sizeof с аргументами boost::asio::detail::sockaddr_un_type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает sizeof(boost::asio::detail::sockaddr_un_type)
```

<a id="sym-1618602"></a>

## boost::asio::local::detail::endpoint::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 97 · prototype

```
BOOST_ASIO_DECL std::string boost::asio::local::detail::endpoint::path() const
```

Комментарий исходника

```
Get the path associated with the endpoint.
```

<a id="sym-1618603"></a>

## boost::asio::local::detail::endpoint::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 100 · prototype

```
BOOST_ASIO_DECL void boost::asio::local::detail::endpoint::path(const char * p)
```

Комментарий исходника

```
Set the path associated with the endpoint.
```

<a id="sym-1618604"></a>

## boost::asio::local::detail::endpoint::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 103 · prototype

```
BOOST_ASIO_DECL void boost::asio::local::detail::endpoint::path(const std::string & p)
```

Комментарий исходника

```
Set the path associated with the endpoint.
```

<a id="sym-1618605"></a>

## boost::asio::local::detail::endpoint::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/endpoint.hpp, строка 125 · prototype

```
BOOST_ASIO_DECL void boost::asio::local::detail::endpoint::init(const char * path,std::size_t path_length)
```

Комментарий исходника

```
Initialise with a specified path.
```

<a id="sym-1618606"></a>

## boost::asio::local::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/impl/endpoint.ipp, строка 36 · function

```
boost::asio::local::detail::endpoint::endpoint()
```

Передаёт управление init с аргументами "", 0. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает init("", 0)
```

<a id="sym-1618607"></a>

## boost::asio::local::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/impl/endpoint.ipp, строка 41 · function

```
boost::asio::local::detail::endpoint::endpoint(const char * path_name)
```

AST · строки 41–45

```
43 Объявляет — using namespace std;
44 Вызывает init(path_name, strlen(path_name))
```

<a id="sym-1618608"></a>

## boost::asio::local::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/impl/endpoint.ipp, строка 47 · function

```
boost::asio::local::detail::endpoint::endpoint(const std::string & path_name)
```

AST · строки 47–50

```
49 Вызывает init(path_name.data(), path_name.length())
```

<a id="sym-1618609"></a>

## boost::asio::local::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/impl/endpoint.ipp, строка 53 · function

```
boost::asio::local::detail::endpoint::endpoint(string_view path_name)
```

AST · строки 53–56

```
55 Вызывает init(path_name.data(), path_name.length())
```

<a id="sym-1618610"></a>

## boost::asio::local::detail::endpoint::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/impl/endpoint.ipp, строка 59 · function

```
void boost::asio::local::detail::endpoint::resize(std::size_t new_size)
```

AST · строки 59–79

```
61 Если (new_size > sizeof(boost::asio::detail::sockaddr_un_type))
63   Объявляет — boost::system::error_code ec(boost::asio::error::invalid_argument);
64   Вызывает boost::asio::detail::throw_error(ec)
66 Иначе
66   Если (new_size == 0)
68     Записывает в path_length_ значение 0
70   Иначе
72     Записывает в path_length_ значение new_size - offsetof(boost::asio::detail::sockaddr_un_type, sun_path)
76     Если (path_length_ > 0 && data_.local.sun_path[path_length_ - 1] == 0)
77       Операция — --path_length_
```

<a id="sym-1618611"></a>

## boost::asio::local::detail::endpoint::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/impl/endpoint.ipp, строка 81 · function

```
std::string boost::asio::local::detail::endpoint::path() const
```

Возвращает результат std::string с аргументами data_.local.sun_path, path_length_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает std::string(data_.local.sun_path, path_length_)
```

<a id="sym-1618612"></a>

## boost::asio::local::detail::endpoint::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/impl/endpoint.ipp, строка 86 · function

```
void boost::asio::local::detail::endpoint::path(const char * p)
```

AST · строки 86–90

```
88 Объявляет — using namespace std;
89 Вызывает init(p, strlen(p))
```

<a id="sym-1618613"></a>

## boost::asio::local::detail::endpoint::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/impl/endpoint.ipp, строка 92 · function

```
void boost::asio::local::detail::endpoint::path(const std::string & p)
```

AST · строки 92–95

```
94 Вызывает init(p.data(), p.length())
```

<a id="sym-1618614"></a>

## boost::asio::local::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/impl/endpoint.ipp, строка 97 · function

```
bool boost::asio::local::detail::operator ==(const endpoint & e1,const endpoint & e2)
```

AST · строки 97–100

```
99 Возвращает e1.path() == e2.path()
```

<a id="sym-1618615"></a>

## boost::asio::local::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/impl/endpoint.ipp, строка 102 · function

```
bool boost::asio::local::detail::operator <(const endpoint & e1,const endpoint & e2)
```

AST · строки 102–105

```
104 Возвращает e1.path() < e2.path()
```

<a id="sym-1618616"></a>

## boost::asio::local::detail::endpoint::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/detail/impl/endpoint.ipp, строка 107 · function

```
void boost::asio::local::detail::endpoint::init(const char * path_name,std::size_t path_length)
```

AST · строки 107–122

```
109 Если (path_length > sizeof(data_.local.sun_path) - 1)
112   Объявляет — boost::system::error_code ec(boost::asio::error::name_too_long);
113   Вызывает boost::asio::detail::throw_error(ec)
116 Объявляет — using namespace std;
117 Вызывает memset(&data_.local, 0, sizeof(boost::asio::detail::sockaddr_un_type))
118 Записывает в data_.local.sun_family значение AF_UNIX
119 Если (path_length > 0)
120   Вызывает memcpy(data_.local.sun_path, path_name, path_length)
121 Записывает в path_length_ значение path_length
```

<a id="sym-1618617"></a>

## boost::asio::local::seq_packet_protocol::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/seq_packet_protocol.hpp, строка 50 · function

```
int boost::asio::local::seq_packet_protocol::type() const
```

AST · строки 50–53

```
52 Возвращает SOCK_SEQPACKET
```

<a id="sym-1618618"></a>

## boost::asio::local::seq_packet_protocol::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/seq_packet_protocol.hpp, строка 56 · function

```
int boost::asio::local::seq_packet_protocol::protocol() const
```

AST · строки 56–59

```
58 Возвращает 0
```

<a id="sym-1618619"></a>

## boost::asio::local::seq_packet_protocol::family

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/seq_packet_protocol.hpp, строка 62 · function

```
int boost::asio::local::seq_packet_protocol::family() const
```

AST · строки 62–65

```
64 Возвращает AF_UNIX
```

<a id="sym-1618620"></a>

## boost::asio::local::stream_protocol::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/stream_protocol.hpp, строка 51 · function

```
int boost::asio::local::stream_protocol::type() const
```

AST · строки 51–54

```
53 Возвращает SOCK_STREAM
```

<a id="sym-1618621"></a>

## boost::asio::local::stream_protocol::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/stream_protocol.hpp, строка 57 · function

```
int boost::asio::local::stream_protocol::protocol() const
```

AST · строки 57–60

```
59 Возвращает 0
```

<a id="sym-1618622"></a>

## boost::asio::local::stream_protocol::family

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/local/stream_protocol.hpp, строка 63 · function

```
int boost::asio::local::stream_protocol::family() const
```

AST · строки 63–66

```
65 Возвращает AF_UNIX
```

<a id="sym-1618623"></a>

## boost::asio::multiple_exceptions::multiple_exceptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/multiple_exceptions.hpp, строка 31 · prototype

```
BOOST_ASIO_DECL boost::asio::multiple_exceptions::multiple_exceptions(std::exception_ptr first)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1618624"></a>

## boost::asio::multiple_exceptions::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/multiple_exceptions.hpp, строка 35 · prototype

```
BOOST_ASIO_DECL const char * boost::asio::multiple_exceptions::what() const
```

Комментарий исходника

```
Obtain message associated with exception.
```

<a id="sym-1618625"></a>

## boost::asio::multiple_exceptions::first_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/multiple_exceptions.hpp, строка 39 · prototype

```
BOOST_ASIO_DECL std::exception_ptr boost::asio::multiple_exceptions::first_exception() const
```

Комментарий исходника

```
Obtain a pointer to the first exception.
```

<a id="sym-1618626"></a>

## boost::asio::async_result::async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/packaged_task.hpp, строка 45 · function

```
boost::asio::async_result::async_result(completion_handler_type & h)
```

AST · строки 45–48

```
46 Инициализирует — : future_(h.get_future())
47 Пустое тело функции.
```

<a id="sym-1618627"></a>

## boost::asio::async_result::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/packaged_task.hpp, строка 51 · function

```
return_type boost::asio::async_result::get()
```

Возвращает результат std::move с аргументами future_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает std::move(future_)
```

<a id="sym-1618628"></a>

## boost::asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 96 · function

```
boost::asio::posix::basic_descriptor::basic_descriptor(const executor_type & ex)
```

AST · строки 96–99

```
97 Инициализирует — : impl_(0, ex)
98 Пустое тело функции.
```

<a id="sym-1618629"></a>

## boost::asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 110 · function

```
boost::asio::posix::basic_descriptor::basic_descriptor(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 110–117

```
115 Инициализирует — : impl_(0, 0, context)
116 Пустое тело функции.
```

<a id="sym-1618630"></a>

## boost::asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 132 · function

```
boost::asio::posix::basic_descriptor::basic_descriptor(const executor_type & ex,const native_handle_type & native_descriptor)
```

AST · строки 132–140

```
134 Инициализирует — : impl_(0, ex)
136 Объявляет — boost::system::error_code ec;
137 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_descriptor, ec)
139 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1618631"></a>

## boost::asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 156 · function

```
boost::asio::posix::basic_descriptor::basic_descriptor(ExecutionContext & context,const native_handle_type & native_descriptor,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 156–167

```
161 Инициализирует — : impl_(0, 0, context)
163 Объявляет — boost::system::error_code ec;
164 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_descriptor, ec)
166 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1618632"></a>

## boost::asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 180 · function

```
boost::asio::posix::basic_descriptor::basic_descriptor(basic_descriptor && other)
```

AST · строки 180–183

```
181 Инициализирует — : impl_(std::move(other.impl_))
182 Пустое тело функции.
```

<a id="sym-1618633"></a>

## boost::asio::posix::basic_descriptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 196 · function

```
basic_descriptor & boost::asio::posix::basic_descriptor::operator =(basic_descriptor && other)
```

Границы Ctags · строки 196–200

```
198 Записывает в impl_ значение std::move(other.impl_)
199 Возвращает *this
```

<a id="sym-1618634"></a>

## boost::asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 219 · function

```
boost::asio::posix::basic_descriptor::basic_descriptor(basic_descriptor<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 219–226

```
224 Инициализирует — : impl_(std::move(other.impl_))
225 Пустое тело функции.
```

<a id="sym-1618635"></a>

## boost::asio::posix::basic_descriptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 243 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_descriptor &> boost::asio::posix::basic_descriptor::operator =(basic_descriptor<Executor1> && other)
```

AST · строки 243–248

```
245 Объявляет — basic_descriptor tmp(std::move(other));
246 Записывает в impl_ значение std::move(tmp.impl_)
247 Возвращает *this
```

<a id="sym-1618636"></a>

## boost::asio::posix::basic_descriptor::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 251 · function

```
const executor_type & boost::asio::posix::basic_descriptor::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 251–254

```
253 Возвращает impl_.get_executor()
```

<a id="sym-1618637"></a>

## boost::asio::posix::basic_descriptor::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 265 · function

```
lowest_layer_type & boost::asio::posix::basic_descriptor::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 265–268

```
267 Возвращает *this
```

<a id="sym-1618638"></a>

## boost::asio::posix::basic_descriptor::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 279 · function

```
const lowest_layer_type & boost::asio::posix::basic_descriptor::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 279–282

```
281 Возвращает *this
```

<a id="sym-1618639"></a>

## boost::asio::posix::basic_descriptor::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 292 · function

```
void boost::asio::posix::basic_descriptor::assign(const native_handle_type & native_descriptor)
```

AST · строки 292–298

```
294 Объявляет — boost::system::error_code ec;
295 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_descriptor, ec)
297 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1618640"></a>

## boost::asio::posix::basic_descriptor::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 308 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::posix::basic_descriptor::assign(const native_handle_type & native_descriptor,boost::system::error_code & ec)
```

AST · строки 308–314

```
311 Вызывает impl_.get_service().assign( impl_.get_implementation(), native_descriptor, ec)
313 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1618641"></a>

## boost::asio::posix::basic_descriptor::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 317 · function

```
bool boost::asio::posix::basic_descriptor::is_open() const
```

AST · строки 317–320

```
319 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-1618642"></a>

## boost::asio::posix::basic_descriptor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 331 · function

```
void boost::asio::posix::basic_descriptor::close()
```

AST · строки 331–336

```
333 Объявляет — boost::system::error_code ec;
334 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
335 Вызывает boost::asio::detail::throw_error(ec, "close")
```

<a id="sym-1618643"></a>

## boost::asio::posix::basic_descriptor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 347 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::posix::basic_descriptor::close(boost::system::error_code & ec)
```

AST · строки 347–351

```
349 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
350 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1618644"></a>

## boost::asio::posix::basic_descriptor::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 359 · function

```
native_handle_type boost::asio::posix::basic_descriptor::native_handle()
```

AST · строки 359–362

```
361 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-1618645"></a>

## boost::asio::posix::basic_descriptor::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 374 · function

```
native_handle_type boost::asio::posix::basic_descriptor::release()
```

AST · строки 374–377

```
376 Возвращает impl_.get_service().release(impl_.get_implementation())
```

<a id="sym-1618646"></a>

## boost::asio::posix::basic_descriptor::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 387 · function

```
void boost::asio::posix::basic_descriptor::cancel()
```

AST · строки 387–392

```
389 Объявляет — boost::system::error_code ec;
390 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
391 Вызывает boost::asio::detail::throw_error(ec, "cancel")
```

<a id="sym-1618647"></a>

## boost::asio::posix::basic_descriptor::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 402 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::posix::basic_descriptor::cancel(boost::system::error_code & ec)
```

AST · строки 402–406

```
404 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
405 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1618648"></a>

## boost::asio::posix::basic_descriptor::io_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 431 · function

```
void boost::asio::posix::basic_descriptor::io_control(IoControlCommand & command)
```

AST · строки 431–436

```
433 Объявляет — boost::system::error_code ec;
434 Вызывает impl_.get_service().io_control(impl_.get_implementation(), command, ec)
435 Вызывает boost::asio::detail::throw_error(ec, "io_control")
```

<a id="sym-1618649"></a>

## boost::asio::posix::basic_descriptor::io_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 466 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::posix::basic_descriptor::io_control(IoControlCommand & command,boost::system::error_code & ec)
```

AST · строки 466–471

```
469 Вызывает impl_.get_service().io_control(impl_.get_implementation(), command, ec)
470 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1618650"></a>

## boost::asio::posix::basic_descriptor::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 484 · function

```
bool boost::asio::posix::basic_descriptor::non_blocking() const
```

AST · строки 484–487

```
486 Возвращает impl_.get_service().non_blocking(impl_.get_implementation())
```

<a id="sym-1618651"></a>

## boost::asio::posix::basic_descriptor::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 502 · function

```
void boost::asio::posix::basic_descriptor::non_blocking(bool mode)
```

AST · строки 502–507

```
504 Объявляет — boost::system::error_code ec;
505 Вызывает impl_.get_service().non_blocking(impl_.get_implementation(), mode, ec)
506 Вызывает boost::asio::detail::throw_error(ec, "non_blocking")
```

<a id="sym-1618652"></a>

## boost::asio::posix::basic_descriptor::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 522 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::posix::basic_descriptor::non_blocking(bool mode,boost::system::error_code & ec)
```

AST · строки 522–527

```
525 Вызывает impl_.get_service().non_blocking(impl_.get_implementation(), mode, ec)
526 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1618653"></a>

## boost::asio::posix::basic_descriptor::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 543 · function

```
bool boost::asio::posix::basic_descriptor::native_non_blocking() const
```

AST · строки 543–547

```
545 Возвращает impl_.get_service().native_non_blocking( impl_.get_implementation())
```

<a id="sym-1618654"></a>

## boost::asio::posix::basic_descriptor::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 564 · function

```
void boost::asio::posix::basic_descriptor::native_non_blocking(bool mode)
```

AST · строки 564–570

```
566 Объявляет — boost::system::error_code ec;
567 Вызывает impl_.get_service().native_non_blocking( impl_.get_implementation(), mode, ec)
569 Вызывает boost::asio::detail::throw_error(ec, "native_non_blocking")
```

<a id="sym-1618655"></a>

## boost::asio::posix::basic_descriptor::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 587 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::posix::basic_descriptor::native_non_blocking(bool mode,boost::system::error_code & ec)
```

AST · строки 587–593

```
590 Вызывает impl_.get_service().native_non_blocking( impl_.get_implementation(), mode, ec)
592 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1618656"></a>

## boost::asio::posix::basic_descriptor::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 611 · function

```
void boost::asio::posix::basic_descriptor::wait(wait_type w)
```

AST · строки 611–616

```
613 Объявляет — boost::system::error_code ec;
614 Вызывает impl_.get_service().wait(impl_.get_implementation(), w, ec)
615 Вызывает boost::asio::detail::throw_error(ec, "wait")
```

<a id="sym-1618657"></a>

## boost::asio::posix::basic_descriptor::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 637 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::posix::basic_descriptor::wait(wait_type w,boost::system::error_code & ec)
```

AST · строки 637–641

```
639 Вызывает impl_.get_service().wait(impl_.get_implementation(), w, ec)
640 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1618658"></a>

## boost::asio::posix::basic_descriptor::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 701 · function

```
decltype(async_initiate<WaitToken,void (boost::system::error_code)> (declval<initiate_async_wait> (),token,w)) boost::asio::posix::basic_descriptor::async_wait(wait_type w,WaitToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 701–709

```
707 Возвращает async_initiate<WaitToken, void (boost::system::error_code)>( initiate_async_wait(this), token, w)
```

<a id="sym-1618659"></a>

## boost::asio::posix::basic_descriptor::~basic_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 718 · function

```
boost::asio::posix::basic_descriptor::~basic_descriptor()
```

AST · строки 718–720

```
719 Пустое тело функции.
```

<a id="sym-1618660"></a>

## boost::asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 730 · prototype

```
boost::asio::posix::basic_descriptor::basic_descriptor(const basic_descriptor &)
```

Явное объявление · строки 730–730

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1618661"></a>

## boost::asio::posix::basic_descriptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 731 · prototype

```
basic_descriptor & boost::asio::posix::basic_descriptor::operator =(const basic_descriptor &)
```

Явное объявление · строки 731–731

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1618662"></a>

## boost::asio::posix::basic_descriptor::initiate_async_wait::initiate_async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 738 · function

```
boost::asio::posix::basic_descriptor::initiate_async_wait::initiate_async_wait(basic_descriptor * self)
```

AST · строки 738–741

```
739 Инициализирует — : self_(self)
740 Пустое тело функции.
```

<a id="sym-1618663"></a>

## boost::asio::posix::basic_descriptor::initiate_async_wait::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 743 · function

```
const executor_type & boost::asio::posix::basic_descriptor::initiate_async_wait::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 743–746

```
745 Возвращает self_->get_executor()
```

<a id="sym-1618664"></a>

## boost::asio::posix::basic_descriptor::initiate_async_wait::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_descriptor.hpp, строка 749 · function

```
void boost::asio::posix::basic_descriptor::initiate_async_wait::operator ()(WaitHandler && handler,wait_type w) const
```

AST с фрагментами · строки 749–759

```
753 Вызывает BOOST_ASIO_WAIT_HANDLER_CHECK(WaitHandler, handler)
753 Операция — type_check
755 Объявляет — detail::non_const_lvalue<WaitHandler> handler2(handler);
756 Вызывает self_->impl_.get_service().async_wait( self_->impl_.get_implementation(), w, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1618665"></a>

## boost::asio::posix::basic_stream_descriptor::basic_stream_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 82 · function

```
boost::asio::posix::basic_stream_descriptor::basic_stream_descriptor(const executor_type & ex)
```

AST · строки 82–85

```
83 Инициализирует — : basic_descriptor<Executor>(ex)
84 Пустое тело функции.
```

<a id="sym-1618666"></a>

## boost::asio::posix::basic_stream_descriptor::basic_stream_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 98 · function

```
boost::asio::posix::basic_stream_descriptor::basic_stream_descriptor(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 98–105

```
103 Инициализирует — : basic_descriptor<Executor>(context)
104 Пустое тело функции.
```

<a id="sym-1618667"></a>

## boost::asio::posix::basic_stream_descriptor::basic_stream_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 120 · function

```
boost::asio::posix::basic_stream_descriptor::basic_stream_descriptor(const executor_type & ex,const native_handle_type & native_descriptor)
```

AST · строки 120–124

```
122 Инициализирует — : basic_descriptor<Executor>(ex, native_descriptor)
123 Пустое тело функции.
```

<a id="sym-1618668"></a>

## boost::asio::posix::basic_stream_descriptor::basic_stream_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 140 · function

```
boost::asio::posix::basic_stream_descriptor::basic_stream_descriptor(ExecutionContext & context,const native_handle_type & native_descriptor,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 140–147

```
145 Инициализирует — : basic_descriptor<Executor>(context, native_descriptor)
146 Пустое тело функции.
```

<a id="sym-1618669"></a>

## boost::asio::posix::basic_stream_descriptor::basic_stream_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 160 · function

```
boost::asio::posix::basic_stream_descriptor::basic_stream_descriptor(basic_stream_descriptor && other)
```

AST · строки 160–163

```
161 Инициализирует — : basic_descriptor<Executor>(std::move(other))
162 Пустое тело функции.
```

<a id="sym-1618670"></a>

## boost::asio::posix::basic_stream_descriptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 177 · function

```
basic_stream_descriptor & boost::asio::posix::basic_stream_descriptor::operator =(basic_stream_descriptor && other)
```

Границы Ctags · строки 177–181

```
179 Вызывает basic_descriptor<Executor>::operator=(std::move(other))
180 Возвращает *this
```

<a id="sym-1618671"></a>

## boost::asio::posix::basic_stream_descriptor::basic_stream_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 196 · function

```
boost::asio::posix::basic_stream_descriptor::basic_stream_descriptor(basic_stream_descriptor<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 196–203

```
201 Инициализирует — : basic_descriptor<Executor>(std::move(other))
202 Пустое тело функции.
```

<a id="sym-1618672"></a>

## boost::asio::posix::basic_stream_descriptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 221 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_stream_descriptor &> boost::asio::posix::basic_stream_descriptor::operator =(basic_stream_descriptor<Executor1> && other)
```

AST · строки 221–225

```
223 Вызывает basic_descriptor<Executor>::operator=(std::move(other))
224 Возвращает *this
```

<a id="sym-1618673"></a>

## boost::asio::posix::basic_stream_descriptor::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 255 · function

```
std::size_t boost::asio::posix::basic_stream_descriptor::write_some(const ConstBufferSequence & buffers)
```

AST · строки 255–262

```
257 Объявляет — boost::system::error_code ec;
258 Объявляет — std::size_t s = this->impl_.get_service().write_some( this->impl_.get_implementation(), buffers, ec);
260 Вызывает boost::asio::detail::throw_error(ec, "write_some")
261 Возвращает s
```

<a id="sym-1618674"></a>

## boost::asio::posix::basic_stream_descriptor::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 281 · function

```
std::size_t boost::asio::posix::basic_stream_descriptor::write_some(const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 281–286

```
284 Возвращает this->impl_.get_service().write_some( this->impl_.get_implementation(), buffers, ec)
```

<a id="sym-1618675"></a>

## boost::asio::posix::basic_stream_descriptor::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 342 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (initiate_async_write_some (this),token,buffers)) boost::asio::posix::basic_stream_descriptor::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 342–352

```
349 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( initiate_async_write_some(this), token, buffers)
```

<a id="sym-1618676"></a>

## boost::asio::posix::basic_stream_descriptor::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 383 · function

```
std::size_t boost::asio::posix::basic_stream_descriptor::read_some(const MutableBufferSequence & buffers)
```

AST · строки 383–390

```
385 Объявляет — boost::system::error_code ec;
386 Объявляет — std::size_t s = this->impl_.get_service().read_some( this->impl_.get_implementation(), buffers, ec);
388 Вызывает boost::asio::detail::throw_error(ec, "read_some")
389 Возвращает s
```

<a id="sym-1618677"></a>

## boost::asio::posix::basic_stream_descriptor::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 410 · function

```
std::size_t boost::asio::posix::basic_stream_descriptor::read_some(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 410–415

```
413 Возвращает this->impl_.get_service().read_some( this->impl_.get_implementation(), buffers, ec)
```

<a id="sym-1618678"></a>

## boost::asio::posix::basic_stream_descriptor::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 472 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_read_some> (),token,buffers)) boost::asio::posix::basic_stream_descriptor::async_read_some(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 472–482

```
479 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( initiate_async_read_some(this), token, buffers)
```

<a id="sym-1618679"></a>

## boost::asio::posix::basic_stream_descriptor::initiate_async_write_some::initiate_async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 490 · function

```
boost::asio::posix::basic_stream_descriptor::initiate_async_write_some::initiate_async_write_some(basic_stream_descriptor * self)
```

AST · строки 490–493

```
491 Инициализирует — : self_(self)
492 Пустое тело функции.
```

<a id="sym-1618680"></a>

## boost::asio::posix::basic_stream_descriptor::initiate_async_write_some::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 495 · function

```
const executor_type & boost::asio::posix::basic_stream_descriptor::initiate_async_write_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 495–498

```
497 Возвращает self_->get_executor()
```

<a id="sym-1618681"></a>

## boost::asio::posix::basic_stream_descriptor::initiate_async_write_some::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 501 · function

```
void boost::asio::posix::basic_stream_descriptor::initiate_async_write_some::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 501–512

```
506 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
506 Операция — type_check
508 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
509 Вызывает self_->impl_.get_service().async_write_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1618682"></a>

## boost::asio::posix::basic_stream_descriptor::initiate_async_read_some::initiate_async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 523 · function

```
boost::asio::posix::basic_stream_descriptor::initiate_async_read_some::initiate_async_read_some(basic_stream_descriptor * self)
```

AST · строки 523–526

```
524 Инициализирует — : self_(self)
525 Пустое тело функции.
```

<a id="sym-1618683"></a>

## boost::asio::posix::basic_stream_descriptor::initiate_async_read_some::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 528 · function

```
const executor_type & boost::asio::posix::basic_stream_descriptor::initiate_async_read_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 528–531

```
530 Возвращает self_->get_executor()
```

<a id="sym-1618684"></a>

## boost::asio::posix::basic_stream_descriptor::initiate_async_read_some::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/basic_stream_descriptor.hpp, строка 534 · function

```
void boost::asio::posix::basic_stream_descriptor::initiate_async_read_some::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 534–545

```
539 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
539 Операция — type_check
541 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
542 Вызывает self_->impl_.get_service().async_read_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1618685"></a>

## boost::asio::posix::descriptor_base::~descriptor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/posix/descriptor_base.hpp, строка 78 · function

```
boost::asio::posix::descriptor_base::~descriptor_base()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1618686"></a>

## boost::asio::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/post.hpp, строка 81 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_post> (),token)) boost::asio::post(NullaryToken && token)
```

AST · строки 81–88

```
86 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_post(), token)
```

<a id="sym-1618687"></a>

## boost::asio::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/post.hpp, строка 162 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_post_with_executor<Executor>> (),token)) boost::asio::post(const Executor & ex,NullaryToken && token=default_completion_token_t<Executor> (),constraint_t<(execution::is_executor<Executor>::value && can_require<Executor,execution::blocking_t::never_t>::value)||is_executor<Executor>::value>=0)
```

AST · строки 162–175

```
173 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_post_with_executor<Executor>(ex), token)
```

<a id="sym-1618688"></a>

## boost::asio::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/post.hpp, строка 193 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_post_with_executor<typename ExecutionContext::executor_type>> (),token)) boost::asio::post(ExecutionContext & ctx,NullaryToken && token=default_completion_token_t<typename ExecutionContext::executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 193–208

```
204 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_post_with_executor< typename ExecutionContext::executor_type>( ctx.get_executor()), token)
```

<a id="sym-1618689"></a>

## boost_asio_prefer_fn::prefer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/prefer.hpp, строка 134 · prototype

```
void boost_asio_prefer_fn::prefer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1618690"></a>

## boost_asio_prefer_fn::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/prefer.hpp, строка 135 · prototype

```
void boost_asio_prefer_fn::require()
```

Реализация для этой записи пока не установлена.

<a id="sym-1618691"></a>

## boost_asio_prefer_fn::impl::proxy::type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/prefer.hpp, строка 400 · prototype

```
auto boost_asio_prefer_fn::impl::proxy::type::require(P && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618692"></a>

## boost_asio_prefer_fn::impl::proxy::type::prefer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/prefer.hpp, строка 411 · prototype

```
auto boost_asio_prefer_fn::impl::proxy::type::prefer(P && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618693"></a>

## boost_asio_prefer_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/prefer.hpp, строка 433 · function

```
boost_asio_prefer_fn::impl::operator ()(T && t,Property &&) const
```

AST · строки 433–437

```
436 Возвращает static_cast<T&&>(t)
```

<a id="sym-1618694"></a>

## boost_asio_prefer_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/prefer.hpp, строка 444 · function

```
boost_asio_prefer_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 444–448

```
447 Возвращает static_cast<T&&>(t).require(static_cast<Property&&>(p))
```

<a id="sym-1618695"></a>

## boost_asio_prefer_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/prefer.hpp, строка 455 · function

```
boost_asio_prefer_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 455–459

```
458 Возвращает require(static_cast<T&&>(t), static_cast<Property&&>(p))
```

<a id="sym-1618696"></a>

## boost_asio_prefer_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/prefer.hpp, строка 466 · function

```
boost_asio_prefer_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 466–470

```
469 Возвращает static_cast<T&&>(t).prefer(static_cast<Property&&>(p))
```

<a id="sym-1618697"></a>

## boost_asio_prefer_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/prefer.hpp, строка 477 · function

```
boost_asio_prefer_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 477–481

```
480 Возвращает prefer(static_cast<T&&>(t), static_cast<Property&&>(p))
```

<a id="sym-1618698"></a>

## boost_asio_prefer_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/prefer.hpp, строка 488 · function

```
boost_asio_prefer_fn::impl::operator ()(T && t,P0 && p0,P1 && p1) const
```

AST · строки 488–494

```
491 Возвращает (*this)( (*this)(static_cast<T&&>(t), static_cast<P0&&>(p0)), static_cast<P1&&>(p1))
```

<a id="sym-1618699"></a>

## boost_asio_prefer_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/prefer.hpp, строка 502 · function

```
boost_asio_prefer_fn::impl::operator ()(T && t,P0 && p0,P1 && p1,PN &&...pn) const
```

AST · строки 502–508

```
505 Возвращает (*this)( (*this)(static_cast<T&&>(t), static_cast<P0&&>(p0)), static_cast<P1&&>(p1), static_cast<PN&&>(pn)...)
```

<a id="sym-1618700"></a>

## boost::asio::prepend_t::prepend_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/prepend.hpp, строка 36 · function

```
boost::asio::prepend_t::prepend_t(T && completion_token,V &&...values)
```

AST · строки 36–40

```
37 Инициализирует — : token_(static_cast<T&&>(completion_token)), values_(static_cast<V&&>(values)...)
39 Пустое тело функции.
```

<a id="sym-1618701"></a>

## boost::asio::prepend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/prepend.hpp, строка 53 · function

```
BOOST_ASIO_NODISCARD prepend_t<decay_t<CompletionToken>,decay_t<Values>...> boost::asio::prepend(CompletionToken && completion_token,Values &&...values)
```

AST · строки 53–59

```
56 Возвращает prepend_t<decay_t<CompletionToken>, decay_t<Values>...>( static_cast<CompletionToken&&>(completion_token), static_cast<Values&&>(values)...)
```

<a id="sym-1618702"></a>

## boost_asio_query_fn::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/query.hpp, строка 114 · prototype

```
void boost_asio_query_fn::query()
```

Реализация для этой записи пока не установлена.

<a id="sym-1618703"></a>

## boost_asio_query_fn::impl::proxy::type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/query.hpp, строка 199 · prototype

```
auto boost_asio_query_fn::impl::proxy::type::query(P && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618704"></a>

## boost_asio_query_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/query.hpp, строка 219 · function

```
boost_asio_query_fn::impl::operator ()(T &&,Property &&) const
```

AST · строки 219–223

```
222 Возвращает static_query<decay_t<T>, decay_t<Property>>::value()
```

<a id="sym-1618705"></a>

## boost_asio_query_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/query.hpp, строка 230 · function

```
boost_asio_query_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 230–234

```
233 Возвращает static_cast<T&&>(t).query(static_cast<Property&&>(p))
```

<a id="sym-1618706"></a>

## boost_asio_query_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/query.hpp, строка 241 · function

```
boost_asio_query_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 241–245

```
244 Возвращает query(static_cast<T&&>(t), static_cast<Property&&>(p))
```

<a id="sym-1618707"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 88 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617501)

Комментарий исходника

```
This function is used to read a certain number of bytes of data from a
stream. The call will block until one of the following conditions is true:

@li The supplied buffers are full. That is, the bytes transferred is equal to
the sum of the buffer sizes.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers One or more buffers into which the data will be read. The sum
of the buffer sizes indicates the maximum number of bytes to read from the
stream.

@returns The number of bytes transferred.

@throws boost::system::system_error Thrown on failure.

@par Example
To read into a single data buffer use the @ref buffer function as follows:
@code boost::asio::read(s, boost::asio::buffer(data, size)); @endcode
See the @ref buffer documentation for information on reading into multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code boost::asio::read(
    s, buffers,
    boost::asio::transfer_all()); @endcode
```

<a id="sym-1618708"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 130 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,boost::system::error_code & ec,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617502)

Комментарий исходника

```
This function is used to read a certain number of bytes of data from a
stream. The call will block until one of the following conditions is true:

@li The supplied buffers are full. That is, the bytes transferred is equal to
the sum of the buffer sizes.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers One or more buffers into which the data will be read. The sum
of the buffer sizes indicates the maximum number of bytes to read from the
stream.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes transferred.

@par Example
To read into a single data buffer use the @ref buffer function as follows:
@code boost::asio::read(s, boost::asio::buffer(data, size), ec); @endcode
See the @ref buffer documentation for information on reading into multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code boost::asio::read(
    s, buffers,
    boost::asio::transfer_all(), ec); @endcode
```

<a id="sym-1618709"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 184 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,CompletionCondition completion_condition,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617503)

<a id="sym-1618710"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 234 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617500)

<a id="sym-1618711"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 273 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617505)

Комментарий исходника

```
This function is used to read a certain number of bytes of data from a
stream. The call will block until one of the following conditions is true:

@li The specified dynamic buffer sequence is full (that is, it has reached
maximum size).

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers The dynamic buffer sequence into which the data will be read.

@returns The number of bytes transferred.

@throws boost::system::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code boost::asio::read(
    s, buffers,
    boost::asio::transfer_all()); @endcode
```

<a id="sym-1618712"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 309 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617506)

Комментарий исходника

```
This function is used to read a certain number of bytes of data from a
stream. The call will block until one of the following conditions is true:

@li The supplied buffer is full (that is, it has reached maximum size).

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers The dynamic buffer sequence into which the data will be read.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes transferred.

@note This overload is equivalent to calling:
@code boost::asio::read(
    s, buffers,
    boost::asio::transfer_all(), ec); @endcode
```

<a id="sym-1618713"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 357 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617507)

<a id="sym-1618714"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 409 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617504)

<a id="sym-1618715"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 452 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,basic_streambuf<Allocator> & b)
```

Комментарий исходника

```
This function is used to read a certain number of bytes of data from a
stream. The call will block until one of the following conditions is true:

@li The supplied buffer is full (that is, it has reached maximum size).

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param b The basic_streambuf object into which the data will be read.

@returns The number of bytes transferred.

@throws boost::system::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code boost::asio::read(
    s, b,
    boost::asio::transfer_all()); @endcode
```

<a id="sym-1618716"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 481 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,basic_streambuf<Allocator> & b,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to read a certain number of bytes of data from a
stream. The call will block until one of the following conditions is true:

@li The supplied buffer is full (that is, it has reached maximum size).

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param b The basic_streambuf object into which the data will be read.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes transferred.

@note This overload is equivalent to calling:
@code boost::asio::read(
    s, b,
    boost::asio::transfer_all(), ec); @endcode
```

<a id="sym-1618717"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 521 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618718"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 565 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618719"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 603 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617513)

Комментарий исходника

```
This function is used to read a certain number of bytes of data from a
stream. The call will block until one of the following conditions is true:

@li The specified dynamic buffer sequence is full (that is, it has reached
maximum size).

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers The dynamic buffer sequence into which the data will be read.

@returns The number of bytes transferred.

@throws boost::system::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code boost::asio::read(
    s, buffers,
    boost::asio::transfer_all()); @endcode
```

<a id="sym-1618720"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 635 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617514)

Комментарий исходника

```
This function is used to read a certain number of bytes of data from a
stream. The call will block until one of the following conditions is true:

@li The supplied buffer is full (that is, it has reached maximum size).

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers The dynamic buffer sequence into which the data will be read.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes transferred.

@note This overload is equivalent to calling:
@code boost::asio::read(
    s, buffers,
    boost::asio::transfer_all(), ec); @endcode
```

<a id="sym-1618721"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 679 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617515)

<a id="sym-1618722"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 727 · prototype

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617512)

<a id="sym-1618723"></a>

## boost::asio::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 825 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read<AsyncReadStream>> (),token,buffers,transfer_all ())) boost::asio::async_read(AsyncReadStream & s,const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>=0,constraint_t<!is_completion_condition<ReadToken>::value>=0)
```

AST · строки 825–844

```
840 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read<AsyncReadStream>(s), token, buffers, transfer_all())
```

<a id="sym-1618724"></a>

## boost::asio::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 930 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read<AsyncReadStream>> (),token,buffers,static_cast<CompletionCondition &&> (completion_condition))) boost::asio::async_read(AsyncReadStream & s,const MutableBufferSequence & buffers,CompletionCondition completion_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

AST · строки 930–951

```
947 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read<AsyncReadStream>(s), token, buffers, static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1618725"></a>

## boost::asio::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 1025 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),transfer_all ())) boost::asio::async_read(AsyncReadStream & s,DynamicBuffer_v1 && buffers,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_completion_condition<ReadToken>::value>=0)
```

AST · строки 1025–1047

```
1043 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_dynbuf_v1<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), transfer_all())
```

<a id="sym-1618726"></a>

## boost::asio::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 1128 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),static_cast<CompletionCondition &&> (completion_condition))) boost::asio::async_read(AsyncReadStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

AST · строки 1128–1153

```
1148 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_dynbuf_v1<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1618727"></a>

## boost::asio::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 1226 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),transfer_all ())) boost::asio::async_read(AsyncReadStream & s,basic_streambuf<Allocator> & b,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<!is_completion_condition<ReadToken>::value>=0)
```

AST · строки 1226–1242

```
1238 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_dynbuf_v1<AsyncReadStream>(s), token, basic_streambuf_ref<Allocator>(b), transfer_all())
```

<a id="sym-1618728"></a>

## boost::asio::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 1321 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),static_cast<CompletionCondition &&> (completion_condition))) boost::asio::async_read(AsyncReadStream & s,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

AST · строки 1321–1340

```
1335 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_dynbuf_v1<AsyncReadStream>(s), token, basic_streambuf_ref<Allocator>(b), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1618729"></a>

## boost::asio::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 1416 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),transfer_all ())) boost::asio::async_read(AsyncReadStream & s,DynamicBuffer_v2 buffers,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0,constraint_t<!is_completion_condition<ReadToken>::value>=0)
```

AST · строки 1416–1435

```
1431 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_dynbuf_v2<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), transfer_all())
```

<a id="sym-1618730"></a>

## boost::asio::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read.hpp, строка 1516 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),static_cast<CompletionCondition &&> (completion_condition))) boost::asio::async_read(AsyncReadStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

AST · строки 1516–1538

```
1533 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_dynbuf_v2<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1618731"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_at.hpp, строка 91 · prototype

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617549)

Комментарий исходника

```
This function is used to read a certain number of bytes of data from a
random access device at the specified offset. The call will block until one
of the following conditions is true:

@li The supplied buffers are full. That is, the bytes transferred is equal to
the sum of the buffer sizes.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the device's
read_some_at function.

@param d The device from which the data is to be read. The type must support
the SyncRandomAccessReadDevice concept.

@param offset The offset at which the data will be read.

@param buffers One or more buffers into which the data will be read. The sum
of the buffer sizes indicates the maximum number of bytes to read from the
device.

@returns The number of bytes transferred.

@throws boost::system::system_error Thrown on failure.

@par Example
To read into a single data buffer use the @ref buffer function as follows:
@code boost::asio::read_at(d, 42, boost::asio::buffer(data, size)); @endcode
See the @ref buffer documentation for information on reading into multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code boost::asio::read_at(
    d, 42, buffers,
    boost::asio::transfer_all()); @endcode
```

<a id="sym-1618732"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_at.hpp, строка 136 · prototype

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617550)

Комментарий исходника

```
This function is used to read a certain number of bytes of data from a
random access device at the specified offset. The call will block until one
of the following conditions is true:

@li The supplied buffers are full. That is, the bytes transferred is equal to
the sum of the buffer sizes.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the device's
read_some_at function.

@param d The device from which the data is to be read. The type must support
the SyncRandomAccessReadDevice concept.

@param offset The offset at which the data will be read.

@param buffers One or more buffers into which the data will be read. The sum
of the buffer sizes indicates the maximum number of bytes to read from the
device.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes transferred.

@par Example
To read into a single data buffer use the @ref buffer function as follows:
@code boost::asio::read_at(d, 42,
    boost::asio::buffer(data, size), ec); @endcode
See the @ref buffer documentation for information on reading into multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code boost::asio::read_at(
    d, 42, buffers,
    boost::asio::transfer_all(), ec); @endcode
```

<a id="sym-1618733"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_at.hpp, строка 192 · prototype

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition completion_condition,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617551)

<a id="sym-1618734"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_at.hpp, строка 244 · prototype

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617548)

<a id="sym-1618735"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_at.hpp, строка 283 · prototype

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,basic_streambuf<Allocator> & b)
```

Комментарий исходника

```
This function is used to read a certain number of bytes of data from a
random access device at the specified offset. The call will block until one
of the following conditions is true:

@li An error occurred.

This operation is implemented in terms of zero or more calls to the device's
read_some_at function.

@param d The device from which the data is to be read. The type must support
the SyncRandomAccessReadDevice concept.

@param offset The offset at which the data will be read.

@param b The basic_streambuf object into which the data will be read.

@returns The number of bytes transferred.

@throws boost::system::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code boost::asio::read_at(
    d, 42, b,
    boost::asio::transfer_all()); @endcode
```

<a id="sym-1618736"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_at.hpp, строка 315 · prototype

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to read a certain number of bytes of data from a
random access device at the specified offset. The call will block until one
of the following conditions is true:

@li An error occurred.

This operation is implemented in terms of zero or more calls to the device's
read_some_at function.

@param d The device from which the data is to be read. The type must support
the SyncRandomAccessReadDevice concept.

@param offset The offset at which the data will be read.

@param b The basic_streambuf object into which the data will be read.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes transferred.

@note This overload is equivalent to calling:
@code boost::asio::read_at(
    d, 42, b,
    boost::asio::transfer_all(), ec); @endcode
```

<a id="sym-1618737"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_at.hpp, строка 358 · prototype

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618738"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_at.hpp, строка 405 · prototype

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618739"></a>

## boost::asio::async_read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_at.hpp, строка 504 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_at<AsyncRandomAccessReadDevice>> (),token,offset,buffers,transfer_all ())) boost::asio::async_read_at(AsyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<typename AsyncRandomAccessReadDevice::executor_type> (),constraint_t<!is_completion_condition<ReadToken>::value>=0)
```

AST · строки 504–521

```
517 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_at<AsyncRandomAccessReadDevice>(d), token, offset, buffers, transfer_all())
```

<a id="sym-1618740"></a>

## boost::asio::async_read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_at.hpp, строка 610 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_at<AsyncRandomAccessReadDevice>> (),token,offset,buffers,static_cast<CompletionCondition &&> (completion_condition))) boost::asio::async_read_at(AsyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition completion_condition,ReadToken && token=default_completion_token_t<typename AsyncRandomAccessReadDevice::executor_type> (),constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

AST · строки 610–630

```
625 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_at<AsyncRandomAccessReadDevice>(d), token, offset, buffers, static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1618741"></a>

## boost::asio::async_read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_at.hpp, строка 701 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_at_streambuf<AsyncRandomAccessReadDevice>> (),token,offset,& b,transfer_all ())) boost::asio::async_read_at(AsyncRandomAccessReadDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,ReadToken && token=default_completion_token_t<typename AsyncRandomAccessReadDevice::executor_type> (),constraint_t<!is_completion_condition<ReadToken>::value>=0)
```

AST · строки 701–719

```
715 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_at_streambuf<AsyncRandomAccessReadDevice>(d), token, offset, &b, transfer_all())
```

<a id="sym-1618742"></a>

## boost::asio::async_read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_at.hpp, строка 796 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_at_streambuf<AsyncRandomAccessReadDevice>> (),token,offset,& b,static_cast<CompletionCondition &&> (completion_condition))) boost::asio::async_read_at(AsyncRandomAccessReadDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,ReadToken && token=default_completion_token_t<typename AsyncRandomAccessReadDevice::executor_type> (),constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

AST · строки 796–816

```
811 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_at_streambuf<AsyncRandomAccessReadDevice>(d), token, offset, &b, static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1618743"></a>

## boost::asio::detail::has_result_type_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 38 · prototype

```
char (&)[2] boost::asio::detail::has_result_type_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618744"></a>

## boost::asio::detail::has_result_type_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 41 · prototype

```
char boost::asio::detail::has_result_type_helper(T *,typename T::result_type * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618745"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 149 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,char delim,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617579)

Комментарий исходника

```
This function is used to read data into the specified dynamic buffer
sequence until the dynamic buffer sequence's get area contains the specified
delimiter. The call will block until one of the following conditions is
true:

@li The get area of the dynamic buffer sequence contains the specified
delimiter.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the dynamic buffer sequence's get area already
contains the delimiter, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers The dynamic buffer sequence into which the data will be read.

@param delim The delimiter character.

@returns The number of bytes in the dynamic buffer sequence's get area up to
and including the delimiter.

@throws boost::system::system_error Thrown on failure.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond the delimiter. An application will
typically leave that data in the dynamic buffer sequence for a subsequent
read_until operation to examine.

@par Example
To read data into a @c std::string until a newline is encountered:
@code std::string data;
std::size_t n = boost::asio::read_until(s,
    boost::asio::dynamic_buffer(data), '\n');
std::string line = data.substr(0, n);
data.erase(0, n); @endcode
After the @c read_until operation completes successfully, the string @c data
contains the delimiter:
@code { 'a', 'b', ..., 'c', '\n', 'd', 'e', ... } @endcode
The call to @c substr then extracts the data up to and including the
delimiter, so that the string @c line contains:
@code { 'a', 'b', ..., 'c', '\n' } @endcode
After the call to @c erase, the remaining data is left in the buffer @c b as
follows:
@code { 'd', 'e', ... } @endcode
This data may be the start of a new line, to be extracted by a subsequent
@c read_until operation.
```

<a id="sym-1618746"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 193 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,char delim,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617580)

Комментарий исходника

```
This function is used to read data into the specified dynamic buffer
sequence until the dynamic buffer sequence's get area contains the specified
delimiter. The call will block until one of the following conditions is
true:

@li The get area of the dynamic buffer sequence contains the specified
delimiter.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the dynamic buffer sequence's get area already
contains the delimiter, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers The dynamic buffer sequence into which the data will be read.

@param delim The delimiter character.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes in the dynamic buffer sequence's get area up to
and including the delimiter. Returns 0 if an error occurred.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond the delimiter. An application will
typically leave that data in the dynamic buffer sequence for a subsequent
read_until operation to examine.
```

<a id="sym-1618747"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 255 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,BOOST_ASIO_STRING_VIEW_PARAM delim,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617581)

Комментарий исходника

```
This function is used to read data into the specified dynamic buffer
sequence until the dynamic buffer sequence's get area contains the specified
delimiter. The call will block until one of the following conditions is
true:

@li The get area of the dynamic buffer sequence contains the specified
delimiter.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the dynamic buffer sequence's get area already
contains the delimiter, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers The dynamic buffer sequence into which the data will be read.

@param delim The delimiter string.

@returns The number of bytes in the dynamic buffer sequence's get area up to
and including the delimiter.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond the delimiter. An application will
typically leave that data in the dynamic buffer sequence for a subsequent
read_until operation to examine.

@par Example
To read data into a @c std::string until a CR-LF sequence is encountered:
@code std::string data;
std::size_t n = boost::asio::read_until(s,
    boost::asio::dynamic_buffer(data), "\r\n");
std::string line = data.substr(0, n);
data.erase(0, n); @endcode
After the @c read_until operation completes successfully, the string @c data
contains the delimiter:
@code { 'a', 'b', ..., 'c', '\r', '\n', 'd', 'e', ... } @endcode
The call to @c substr then extracts the data up to and including the
delimiter, so that the string @c line contains:
@code { 'a', 'b', ..., 'c', '\r', '\n' } @endcode
After the call to @c erase, the remaining data is left in the buffer @c b as
follows:
@code { 'd', 'e', ... } @endcode
This data may be the start of a new line, to be extracted by a subsequent
@c read_until operation.
```

<a id="sym-1618748"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 300 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,BOOST_ASIO_STRING_VIEW_PARAM delim,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617582)

Комментарий исходника

```
This function is used to read data into the specified dynamic buffer
sequence until the dynamic buffer sequence's get area contains the specified
delimiter. The call will block until one of the following conditions is
true:

@li The get area of the dynamic buffer sequence contains the specified
delimiter.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the dynamic buffer sequence's get area already
contains the delimiter, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers The dynamic buffer sequence into which the data will be read.

@param delim The delimiter string.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes in the dynamic buffer sequence's get area up to
and including the delimiter. Returns 0 if an error occurred.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond the delimiter. An application will
typically leave that data in the dynamic buffer sequence for a subsequent
read_until operation to examine.
```

<a id="sym-1618749"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 370 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,const boost::basic_regex<char,Traits> & expr,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617583)

Комментарий исходника

```
This function is used to read data into the specified dynamic buffer
sequence until the dynamic buffer sequence's get area contains some data
that matches a regular expression. The call will block until one of the
following conditions is true:

@li A substring of the dynamic buffer sequence's get area matches the
regular expression.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the dynamic buffer sequence's get area already
contains data that matches the regular expression, the function returns
immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers A dynamic buffer sequence into which the data will be read.

@param expr The regular expression.

@returns The number of bytes in the dynamic buffer sequence's get area up to
and including the substring that matches the regular expression.

@throws boost::system::system_error Thrown on failure.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond that which matched the regular
expression. An application will typically leave that data in the dynamic
buffer sequence for a subsequent read_until operation to examine.

@par Example
To read data into a @c std::string until a CR-LF sequence is encountered:
@code std::string data;
std::size_t n = boost::asio::read_until(s,
    boost::asio::dynamic_buffer(data), boost::regex("\r\n"));
std::string line = data.substr(0, n);
data.erase(0, n); @endcode
After the @c read_until operation completes successfully, the string @c data
contains the delimiter:
@code { 'a', 'b', ..., 'c', '\r', '\n', 'd', 'e', ... } @endcode
The call to @c substr then extracts the data up to and including the
delimiter, so that the string @c line contains:
@code { 'a', 'b', ..., 'c', '\r', '\n' } @endcode
After the call to @c erase, the remaining data is left in the buffer @c b as
follows:
@code { 'd', 'e', ... } @endcode
This data may be the start of a new line, to be extracted by a subsequent
@c read_until operation.
```

<a id="sym-1618750"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 416 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,const boost::basic_regex<char,Traits> & expr,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617584)

Комментарий исходника

```
This function is used to read data into the specified dynamic buffer
sequence until the dynamic buffer sequence's get area contains some data
that matches a regular expression. The call will block until one of the
following conditions is true:

@li A substring of the dynamic buffer sequence's get area matches the
regular expression.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the dynamic buffer sequence's get area already
contains data that matches the regular expression, the function returns
immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers A dynamic buffer sequence into which the data will be read.

@param expr The regular expression.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes in the dynamic buffer sequence's get area up to
and including the substring that matches the regular expression. Returns 0
if an error occurred.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond that which matched the regular
expression. An application will typically leave that data in the dynamic
buffer sequence for a subsequent read_until operation to examine.
```

<a id="sym-1618751"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 532 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,MatchCondition match_condition,constraint_t<is_match_condition<MatchCondition>::value>=0,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617585)

<a id="sym-1618752"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 600 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,MatchCondition match_condition,boost::system::error_code & ec,constraint_t<is_match_condition<MatchCondition>::value>=0,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617586)

<a id="sym-1618753"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 664 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,char delim)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617587)

Комментарий исходника

```
This function is used to read data into the specified streambuf until the
streambuf's get area contains the specified delimiter. The call will block
until one of the following conditions is true:

@li The get area of the streambuf contains the specified delimiter.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the streambuf's get area already contains the
delimiter, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param b A streambuf object into which the data will be read.

@param delim The delimiter character.

@returns The number of bytes in the streambuf's get area up to and including
the delimiter.

@throws boost::system::system_error Thrown on failure.

@note After a successful read_until operation, the streambuf may contain
additional data beyond the delimiter. An application will typically leave
that data in the streambuf for a subsequent read_until operation to examine.

@par Example
To read data into a streambuf until a newline is encountered:
@code boost::asio::streambuf b;
boost::asio::read_until(s, b, '\n');
std::istream is(&b);
std::string line;
std::getline(is, line); @endcode
After the @c read_until operation completes successfully, the buffer @c b
contains the delimiter:
@code { 'a', 'b', ..., 'c', '\n', 'd', 'e', ... } @endcode
The call to @c std::getline then extracts the data up to and including the
newline (which is discarded), so that the string @c line contains:
@code { 'a', 'b', ..., 'c' } @endcode
The remaining data is left in the buffer @c b as follows:
@code { 'd', 'e', ... } @endcode
This data may be the start of a new line, to be extracted by a subsequent
@c read_until operation.
```

<a id="sym-1618754"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 698 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,char delim,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617588)

Комментарий исходника

```
This function is used to read data into the specified streambuf until the
streambuf's get area contains the specified delimiter. The call will block
until one of the following conditions is true:

@li The get area of the streambuf contains the specified delimiter.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the streambuf's get area already contains the
delimiter, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param b A streambuf object into which the data will be read.

@param delim The delimiter character.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes in the streambuf's get area up to and including
the delimiter. Returns 0 if an error occurred.

@note After a successful read_until operation, the streambuf may contain
additional data beyond the delimiter. An application will typically leave
that data in the streambuf for a subsequent read_until operation to examine.
```

<a id="sym-1618755"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 751 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,BOOST_ASIO_STRING_VIEW_PARAM delim)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617589)

Комментарий исходника

```
This function is used to read data into the specified streambuf until the
streambuf's get area contains the specified delimiter. The call will block
until one of the following conditions is true:

@li The get area of the streambuf contains the specified delimiter.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the streambuf's get area already contains the
delimiter, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param b A streambuf object into which the data will be read.

@param delim The delimiter string.

@returns The number of bytes in the streambuf's get area up to and including
the delimiter.

@throws boost::system::system_error Thrown on failure.

@note After a successful read_until operation, the streambuf may contain
additional data beyond the delimiter. An application will typically leave
that data in the streambuf for a subsequent read_until operation to examine.

@par Example
To read data into a streambuf until a newline is encountered:
@code boost::asio::streambuf b;
boost::asio::read_until(s, b, "\r\n");
std::istream is(&b);
std::string line;
std::getline(is, line); @endcode
After the @c read_until operation completes successfully, the buffer @c b
contains the delimiter:
@code { 'a', 'b', ..., 'c', '\r', '\n', 'd', 'e', ... } @endcode
The call to @c std::getline then extracts the data up to and including the
newline (which is discarded), so that the string @c line contains:
@code { 'a', 'b', ..., 'c', '\r' } @endcode
The remaining data is left in the buffer @c b as follows:
@code { 'd', 'e', ... } @endcode
This data may be the start of a new line, to be extracted by a subsequent
@c read_until operation.
```

<a id="sym-1618756"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 786 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,BOOST_ASIO_STRING_VIEW_PARAM delim,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617590)

Комментарий исходника

```
This function is used to read data into the specified streambuf until the
streambuf's get area contains the specified delimiter. The call will block
until one of the following conditions is true:

@li The get area of the streambuf contains the specified delimiter.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the streambuf's get area already contains the
delimiter, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param b A streambuf object into which the data will be read.

@param delim The delimiter string.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes in the streambuf's get area up to and including
the delimiter. Returns 0 if an error occurred.

@note After a successful read_until operation, the streambuf may contain
additional data beyond the delimiter. An application will typically leave
that data in the streambuf for a subsequent read_until operation to examine.
```

<a id="sym-1618757"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 844 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,const boost::basic_regex<char,Traits> & expr)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617591)

Комментарий исходника

```
This function is used to read data into the specified streambuf until the
streambuf's get area contains some data that matches a regular expression.
The call will block until one of the following conditions is true:

@li A substring of the streambuf's get area matches the regular expression.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the streambuf's get area already contains data that
matches the regular expression, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param b A streambuf object into which the data will be read.

@param expr The regular expression.

@returns The number of bytes in the streambuf's get area up to and including
the substring that matches the regular expression.

@throws boost::system::system_error Thrown on failure.

@note After a successful read_until operation, the streambuf may contain
additional data beyond that which matched the regular expression. An
application will typically leave that data in the streambuf for a subsequent
read_until operation to examine.

@par Example
To read data into a streambuf until a CR-LF sequence is encountered:
@code boost::asio::streambuf b;
boost::asio::read_until(s, b, boost::regex("\r\n"));
std::istream is(&b);
std::string line;
std::getline(is, line); @endcode
After the @c read_until operation completes successfully, the buffer @c b
contains the data which matched the regular expression:
@code { 'a', 'b', ..., 'c', '\r', '\n', 'd', 'e', ... } @endcode
The call to @c std::getline then extracts the data up to and including the
newline (which is discarded), so that the string @c line contains:
@code { 'a', 'b', ..., 'c', '\r' } @endcode
The remaining data is left in the buffer @c b as follows:
@code { 'd', 'e', ... } @endcode
This data may be the start of a new line, to be extracted by a subsequent
@c read_until operation.
```

<a id="sym-1618758"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 882 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,const boost::basic_regex<char,Traits> & expr,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617592)

Комментарий исходника

```
This function is used to read data into the specified streambuf until the
streambuf's get area contains some data that matches a regular expression.
The call will block until one of the following conditions is true:

@li A substring of the streambuf's get area matches the regular expression.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the streambuf's get area already contains data that
matches the regular expression, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param b A streambuf object into which the data will be read.

@param expr The regular expression.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes in the streambuf's get area up to and including
the substring that matches the regular expression. Returns 0 if an error
occurred.

@note After a successful read_until operation, the streambuf may contain
additional data beyond that which matched the regular expression. An
application will typically leave that data in the streambuf for a subsequent
read_until operation to examine.
```

<a id="sym-1618759"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 991 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,MatchCondition match_condition,constraint_t<is_match_condition<MatchCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617593)

Комментарий исходника

```
This function is used to read data into the specified streambuf until a
user-defined match condition function object, when applied to the data
contained in the streambuf, indicates a successful match. The call will
block until one of the following conditions is true:

@li The match condition function object returns a std::pair where the second
element evaluates to true.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the match condition function object already indicates
a match, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param b A streambuf object into which the data will be read.

@param match_condition The function object to be called to determine whether
a match exists. The signature of the function object must be:
@code pair<iterator, bool> match_condition(iterator begin, iterator end);
@endcode
where @c iterator represents the type:
@code buffers_iterator<basic_streambuf<Allocator>::const_buffers_type>
@endcode
The iterator parameters @c begin and @c end define the range of bytes to be
scanned to determine whether there is a match. The @c first member of the
return value is an iterator marking one-past-the-end of the bytes that have
been consumed by the match function. This iterator is used to calculate the
@c begin parameter for any subsequent invocation of the match condition. The
@c second member of the return value is true if a match has been found, false
otherwise.

@returns The number of bytes in the streambuf's get area that have been fully
consumed by the match function.

@throws boost::system::system_error Thrown on failure.

@note After a successful read_until operation, the streambuf may contain
additional data beyond that which matched the function object. An application
will typically leave that data in the streambuf for a subsequent read_until
operation to examine.

@note The default implementation of the @c is_match_condition type trait
evaluates to true for function pointers and function objects with a
@c result_type typedef. It must be specialised for other user-defined
function objects.

@par Examples
To read data into a streambuf until whitespace is encountered:
@code typedef boost::asio::buffers_iterator<
    boost::asio::streambuf::const_buffers_type> iterator;

std::pair<iterator, bool>
match_whitespace(iterator begin, iterator end)
{
  iterator i = begin;
  while (i != end)
    if (std::isspace(*i++))
      return std::make_pair(i, true);
  return std::make_pair(i, false);
}
...
boost::asio::streambuf b;
boost::asio::read_until(s, b, match_whitespace);
@endcode

To read data into a streambuf until a matching character is found:
@code class match_char
{
public:
  explicit match_char(char c) : c_(c) {}

  template <typename Iterator>
  std::pair<Iterator, bool> operator()(
      Iterator begin, Iterator end) const
  {
    Iterator i = begin;
    while (i != end)
      if (c_ == *i++)
        return std::make_pair(i, true);
    return std::make_pair(i, false);
  }

private:
  char c_;
};

namespace asio {
  template <> struct is_match_condition<match_char>
    : public boost::true_type {};
} // namespace asio
...
boost::asio::streambuf b;
boost::asio::read_until(s, b, match_char('a'));
@endcode
```

<a id="sym-1618760"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 1047 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,MatchCondition match_condition,boost::system::error_code & ec,constraint_t<is_match_condition<MatchCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617594)

Комментарий исходника

```
This function is used to read data into the specified streambuf until a
user-defined match condition function object, when applied to the data
contained in the streambuf, indicates a successful match. The call will
block until one of the following conditions is true:

@li The match condition function object returns a std::pair where the second
element evaluates to true.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the match condition function object already indicates
a match, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param b A streambuf object into which the data will be read.

@param match_condition The function object to be called to determine whether
a match exists. The signature of the function object must be:
@code pair<iterator, bool> match_condition(iterator begin, iterator end);
@endcode
where @c iterator represents the type:
@code buffers_iterator<basic_streambuf<Allocator>::const_buffers_type>
@endcode
The iterator parameters @c begin and @c end define the range of bytes to be
scanned to determine whether there is a match. The @c first member of the
return value is an iterator marking one-past-the-end of the bytes that have
been consumed by the match function. This iterator is used to calculate the
@c begin parameter for any subsequent invocation of the match condition. The
@c second member of the return value is true if a match has been found, false
otherwise.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes in the streambuf's get area that have been fully
consumed by the match function. Returns 0 if an error occurred.

@note After a successful read_until operation, the streambuf may contain
additional data beyond that which matched the function object. An application
will typically leave that data in the streambuf for a subsequent read_until
operation to examine.

@note The default implementation of the @c is_match_condition type trait
evaluates to true for function pointers and function objects with a
@c result_type typedef. It must be specialised for other user-defined
function objects.
```

<a id="sym-1618761"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 1110 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,char delim,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617595)

Комментарий исходника

```
This function is used to read data into the specified dynamic buffer
sequence until the dynamic buffer sequence's get area contains the specified
delimiter. The call will block until one of the following conditions is
true:

@li The get area of the dynamic buffer sequence contains the specified
delimiter.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the dynamic buffer sequence's get area already
contains the delimiter, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers The dynamic buffer sequence into which the data will be read.

@param delim The delimiter character.

@returns The number of bytes in the dynamic buffer sequence's get area up to
and including the delimiter.

@throws boost::system::system_error Thrown on failure.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond the delimiter. An application will
typically leave that data in the dynamic buffer sequence for a subsequent
read_until operation to examine.

@par Example
To read data into a @c std::string until a newline is encountered:
@code std::string data;
std::size_t n = boost::asio::read_until(s,
    boost::asio::dynamic_buffer(data), '\n');
std::string line = data.substr(0, n);
data.erase(0, n); @endcode
After the @c read_until operation completes successfully, the string @c data
contains the delimiter:
@code { 'a', 'b', ..., 'c', '\n', 'd', 'e', ... } @endcode
The call to @c substr then extracts the data up to and including the
delimiter, so that the string @c line contains:
@code { 'a', 'b', ..., 'c', '\n' } @endcode
After the call to @c erase, the remaining data is left in the buffer @c b as
follows:
@code { 'd', 'e', ... } @endcode
This data may be the start of a new line, to be extracted by a subsequent
@c read_until operation.
```

<a id="sym-1618762"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 1150 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,char delim,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617596)

Комментарий исходника

```
This function is used to read data into the specified dynamic buffer
sequence until the dynamic buffer sequence's get area contains the specified
delimiter. The call will block until one of the following conditions is
true:

@li The get area of the dynamic buffer sequence contains the specified
delimiter.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the dynamic buffer sequence's get area already
contains the delimiter, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers The dynamic buffer sequence into which the data will be read.

@param delim The delimiter character.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes in the dynamic buffer sequence's get area up to
and including the delimiter. Returns 0 if an error occurred.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond the delimiter. An application will
typically leave that data in the dynamic buffer sequence for a subsequent
read_until operation to examine.
```

<a id="sym-1618763"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 1208 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,BOOST_ASIO_STRING_VIEW_PARAM delim,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617597)

Комментарий исходника

```
This function is used to read data into the specified dynamic buffer
sequence until the dynamic buffer sequence's get area contains the specified
delimiter. The call will block until one of the following conditions is
true:

@li The get area of the dynamic buffer sequence contains the specified
delimiter.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the dynamic buffer sequence's get area already
contains the delimiter, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers The dynamic buffer sequence into which the data will be read.

@param delim The delimiter string.

@returns The number of bytes in the dynamic buffer sequence's get area up to
and including the delimiter.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond the delimiter. An application will
typically leave that data in the dynamic buffer sequence for a subsequent
read_until operation to examine.

@par Example
To read data into a @c std::string until a CR-LF sequence is encountered:
@code std::string data;
std::size_t n = boost::asio::read_until(s,
    boost::asio::dynamic_buffer(data), "\r\n");
std::string line = data.substr(0, n);
data.erase(0, n); @endcode
After the @c read_until operation completes successfully, the string @c data
contains the delimiter:
@code { 'a', 'b', ..., 'c', '\r', '\n', 'd', 'e', ... } @endcode
The call to @c substr then extracts the data up to and including the
delimiter, so that the string @c line contains:
@code { 'a', 'b', ..., 'c', '\r', '\n' } @endcode
After the call to @c erase, the remaining data is left in the buffer @c b as
follows:
@code { 'd', 'e', ... } @endcode
This data may be the start of a new line, to be extracted by a subsequent
@c read_until operation.
```

<a id="sym-1618764"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 1249 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,BOOST_ASIO_STRING_VIEW_PARAM delim,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617598)

Комментарий исходника

```
This function is used to read data into the specified dynamic buffer
sequence until the dynamic buffer sequence's get area contains the specified
delimiter. The call will block until one of the following conditions is
true:

@li The get area of the dynamic buffer sequence contains the specified
delimiter.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the dynamic buffer sequence's get area already
contains the delimiter, the function returns immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers The dynamic buffer sequence into which the data will be read.

@param delim The delimiter string.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes in the dynamic buffer sequence's get area up to
and including the delimiter. Returns 0 if an error occurred.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond the delimiter. An application will
typically leave that data in the dynamic buffer sequence for a subsequent
read_until operation to examine.
```

<a id="sym-1618765"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 1314 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,const boost::basic_regex<char,Traits> & expr,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617599)

Комментарий исходника

```
This function is used to read data into the specified dynamic buffer
sequence until the dynamic buffer sequence's get area contains some data
that matches a regular expression. The call will block until one of the
following conditions is true:

@li A substring of the dynamic buffer sequence's get area matches the
regular expression.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the dynamic buffer sequence's get area already
contains data that matches the regular expression, the function returns
immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers A dynamic buffer sequence into which the data will be read.

@param expr The regular expression.

@returns The number of bytes in the dynamic buffer sequence's get area up to
and including the substring that matches the regular expression.

@throws boost::system::system_error Thrown on failure.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond that which matched the regular
expression. An application will typically leave that data in the dynamic
buffer sequence for a subsequent read_until operation to examine.

@par Example
To read data into a @c std::string until a CR-LF sequence is encountered:
@code std::string data;
std::size_t n = boost::asio::read_until(s,
    boost::asio::dynamic_buffer(data), boost::regex("\r\n"));
std::string line = data.substr(0, n);
data.erase(0, n); @endcode
After the @c read_until operation completes successfully, the string @c data
contains the delimiter:
@code { 'a', 'b', ..., 'c', '\r', '\n', 'd', 'e', ... } @endcode
The call to @c substr then extracts the data up to and including the
delimiter, so that the string @c line contains:
@code { 'a', 'b', ..., 'c', '\r', '\n' } @endcode
After the call to @c erase, the remaining data is left in the buffer @c b as
follows:
@code { 'd', 'e', ... } @endcode
This data may be the start of a new line, to be extracted by a subsequent
@c read_until operation.
```

<a id="sym-1618766"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 1357 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,const boost::basic_regex<char,Traits> & expr,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617600)

Комментарий исходника

```
This function is used to read data into the specified dynamic buffer
sequence until the dynamic buffer sequence's get area contains some data
that matches a regular expression. The call will block until one of the
following conditions is true:

@li A substring of the dynamic buffer sequence's get area matches the
regular expression.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
read_some function. If the dynamic buffer sequence's get area already
contains data that matches the regular expression, the function returns
immediately.

@param s The stream from which the data is to be read. The type must support
the SyncReadStream concept.

@param buffers A dynamic buffer sequence into which the data will be read.

@param expr The regular expression.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes in the dynamic buffer sequence's get area up to
and including the substring that matches the regular expression. Returns 0
if an error occurred.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond that which matched the regular
expression. An application will typically leave that data in the dynamic
buffer sequence for a subsequent read_until operation to examine.
```

<a id="sym-1618767"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 1470 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,MatchCondition match_condition,constraint_t<is_match_condition<MatchCondition>::value>=0,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617601)

<a id="sym-1618768"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 1534 · prototype

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,MatchCondition match_condition,boost::system::error_code & ec,constraint_t<is_match_condition<MatchCondition>::value>=0,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617602)

<a id="sym-1618769"></a>

## boost::asio::async_read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 1659 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),delim)) boost::asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v1 && buffers,char delim,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

AST · строки 1659–1679

```
1675 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_until_delim_v1<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), delim)
```

<a id="sym-1618770"></a>

## boost::asio::async_read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 1782 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_string_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),static_cast<std::string> (delim))) boost::asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v1 && buffers,BOOST_ASIO_STRING_VIEW_PARAM delim,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

AST · строки 1782–1806

```
1801 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_until_delim_string_v1<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), static_cast<std::string>(delim))
```

<a id="sym-1618771"></a>

## boost::asio::async_read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 1918 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_until_expr_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),expr)) boost::asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v1 && buffers,const boost::basic_regex<char,Traits> & expr,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

AST · строки 1918–1938

```
1934 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_until_expr_v1<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), expr)
```

<a id="sym-1618772"></a>

## boost::asio::async_read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 2092 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_until_match_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),match_condition)) boost::asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v1 && buffers,MatchCondition match_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_match_condition<MatchCondition>::value>=0,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

AST · строки 2092–2117

```
2112 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_until_match_v1<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), match_condition)
```

<a id="sym-1618773"></a>

## boost::asio::async_read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 2220 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),delim)) boost::asio::async_read_until(AsyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,char delim,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> ())
```

AST · строки 2220–2234

```
2230 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_until_delim_v1<AsyncReadStream>(s), token, basic_streambuf_ref<Allocator>(b), delim)
```

<a id="sym-1618774"></a>

## boost::asio::async_read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 2335 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_string_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),static_cast<std::string> (delim))) boost::asio::async_read_until(AsyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,BOOST_ASIO_STRING_VIEW_PARAM delim,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> ())
```

AST · строки 2335–2353

```
2348 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_until_delim_string_v1<AsyncReadStream>(s), token, basic_streambuf_ref<Allocator>(b), static_cast<std::string>(delim))
```

<a id="sym-1618775"></a>

## boost::asio::async_read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 2460 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_until_expr_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),expr)) boost::asio::async_read_until(AsyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,const boost::basic_regex<char,Traits> & expr,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> ())
```

AST · строки 2460–2475

```
2471 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_until_expr_v1<AsyncReadStream>(s), token, basic_streambuf_ref<Allocator>(b), expr)
```

<a id="sym-1618776"></a>

## boost::asio::async_read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 2624 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_until_match_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),match_condition)) boost::asio::async_read_until(AsyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,MatchCondition match_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_match_condition<MatchCondition>::value>=0)
```

AST · строки 2624–2639

```
2635 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_until_match_v1<AsyncReadStream>(s), token, basic_streambuf_ref<Allocator>(b), match_condition)
```

<a id="sym-1618777"></a>

## boost::asio::async_read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 2747 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),delim)) boost::asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v2 buffers,char delim,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

AST · строки 2747–2764

```
2760 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_until_delim_v2<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), delim)
```

<a id="sym-1618778"></a>

## boost::asio::async_read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 2867 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_string_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),static_cast<std::string> (delim))) boost::asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v2 buffers,BOOST_ASIO_STRING_VIEW_PARAM delim,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

AST · строки 2867–2887

```
2882 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_until_delim_string_v2<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), static_cast<std::string>(delim))
```

<a id="sym-1618779"></a>

## boost::asio::async_read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 2999 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_until_expr_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),expr)) boost::asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v2 buffers,const boost::basic_regex<char,Traits> & expr,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

AST · строки 2999–3016

```
3012 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_until_expr_v2<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), expr)
```

<a id="sym-1618780"></a>

## boost::asio::async_read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/read_until.hpp, строка 3170 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_read_until_match_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),match_condition)) boost::asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v2 buffers,MatchCondition match_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_match_condition<MatchCondition>::value>=0,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

AST · строки 3170–3191

```
3186 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_read_until_match_v2<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), match_condition)
```

<a id="sym-1618781"></a>

## boost::asio::recycling_allocator::recycling_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/recycling_allocator.hpp, строка 48 · function

```
boost::asio::recycling_allocator::recycling_allocator()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1618782"></a>

## boost::asio::recycling_allocator::recycling_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/recycling_allocator.hpp, строка 54 · function

```
boost::asio::recycling_allocator::recycling_allocator(const recycling_allocator<U> &)
```

AST · строки 54–57

```
56 Пустое тело функции.
```

<a id="sym-1618783"></a>

## boost::asio::recycling_allocator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/recycling_allocator.hpp, строка 60 · function

```
bool boost::asio::recycling_allocator::operator ==(const recycling_allocator &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–64

```
63 Возвращает true
```

<a id="sym-1618784"></a>

## boost::asio::recycling_allocator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/recycling_allocator.hpp, строка 67 · function

```
bool boost::asio::recycling_allocator::operator !=(const recycling_allocator &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–71

```
70 Возвращает false
```

<a id="sym-1618785"></a>

## boost::asio::recycling_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/recycling_allocator.hpp, строка 74 · function

```
T * boost::asio::recycling_allocator::allocate(std::size_t n)
```

AST · строки 74–77

```
76 Возвращает detail::recycling_allocator<T>().allocate(n)
```

<a id="sym-1618786"></a>

## boost::asio::recycling_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/recycling_allocator.hpp, строка 80 · function

```
void boost::asio::recycling_allocator::deallocate(T * p,std::size_t n)
```

AST · строки 80–83

```
82 Вызывает detail::recycling_allocator<T>().deallocate(p, n)
```

<a id="sym-1618787"></a>

## boost::asio::recycling_allocator::recycling_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/recycling_allocator.hpp, строка 109 · function

```
boost::asio::recycling_allocator::recycling_allocator()
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-1618788"></a>

## boost::asio::recycling_allocator::recycling_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/recycling_allocator.hpp, строка 115 · function

```
boost::asio::recycling_allocator::recycling_allocator(const recycling_allocator<U> &)
```

AST · строки 115–118

```
117 Пустое тело функции.
```

<a id="sym-1618789"></a>

## boost::asio::recycling_allocator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/recycling_allocator.hpp, строка 121 · function

```
bool boost::asio::recycling_allocator::operator ==(const recycling_allocator &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 121–125

```
124 Возвращает true
```

<a id="sym-1618790"></a>

## boost::asio::recycling_allocator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/recycling_allocator.hpp, строка 128 · function

```
bool boost::asio::recycling_allocator::operator !=(const recycling_allocator &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–132

```
131 Возвращает false
```

<a id="sym-1618791"></a>

## boost::asio::redirect_error_t::redirect_error_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/redirect_error.hpp, строка 39 · function

```
boost::asio::redirect_error_t::redirect_error_t(T && completion_token,boost::system::error_code & ec)
```

AST · строки 39–43

```
40 Инициализирует — : token_(static_cast<T&&>(completion_token)), ec_(ec)
42 Пустое тело функции.
```

<a id="sym-1618792"></a>

## boost::asio::partial_redirect_error::partial_redirect_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/redirect_error.hpp, строка 61 · function

```
boost::asio::partial_redirect_error::partial_redirect_error(boost::system::error_code & ec)
```

AST · строки 61–64

```
62 Инициализирует — : ec_(ec)
63 Пустое тело функции.
```

<a id="sym-1618793"></a>

## boost::asio::partial_redirect_error::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/redirect_error.hpp, строка 71 · function

```
BOOST_ASIO_NODISCARD redirect_error_t<decay_t<CompletionToken>> boost::asio::partial_redirect_error::operator ()(CompletionToken && completion_token) const
```

AST · строки 71–75

```
73 Возвращает redirect_error_t<decay_t<CompletionToken>>( static_cast<CompletionToken&&>(completion_token), ec_)
```

<a id="sym-1618794"></a>

## boost::asio::redirect_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/redirect_error.hpp, строка 84 · function

```
BOOST_ASIO_NODISCARD partial_redirect_error boost::asio::redirect_error(boost::system::error_code & ec)
```

Возвращает результат partial_redirect_error с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает partial_redirect_error(ec)
```

<a id="sym-1618795"></a>

## boost::asio::redirect_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/redirect_error.hpp, строка 92 · function

```
BOOST_ASIO_NODISCARD redirect_error_t<decay_t<CompletionToken>> boost::asio::redirect_error(CompletionToken && completion_token,boost::system::error_code & ec)
```

AST · строки 92–97

```
95 Возвращает redirect_error_t<decay_t<CompletionToken>>( static_cast<CompletionToken&&>(completion_token), ec)
```

<a id="sym-1618796"></a>

## boost::asio::registered_buffer_id::registered_buffer_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 41 · function

```
boost::asio::registered_buffer_id::registered_buffer_id()
```

AST · строки 41–45

```
42 Инициализирует — : scope_(0), index_(-1)
44 Пустое тело функции.
```

<a id="sym-1618797"></a>

## boost::asio::registered_buffer_id::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 48 · function

```
native_handle_type boost::asio::registered_buffer_id::native_handle() const
```

AST · строки 48–51

```
50 Возвращает index_
```

<a id="sym-1618798"></a>

## boost::asio::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 54 · function

```
bool boost::asio::operator ==(const registered_buffer_id & lhs,const registered_buffer_id & rhs)
```

AST · строки 54–58

```
57 Возвращает lhs.scope_ == rhs.scope_ && lhs.index_ == rhs.index_
```

<a id="sym-1618799"></a>

## boost::asio::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 61 · function

```
bool boost::asio::operator !=(const registered_buffer_id & lhs,const registered_buffer_id & rhs)
```

AST · строки 61–65

```
64 Возвращает lhs.scope_ != rhs.scope_ || lhs.index_ != rhs.index_
```

<a id="sym-1618800"></a>

## boost::asio::registered_buffer_id::registered_buffer_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 71 · function

```
boost::asio::registered_buffer_id::registered_buffer_id(const void * scope,int index)
```

AST · строки 71–75

```
72 Инициализирует — : scope_(scope), index_(index)
74 Пустое тело функции.
```

<a id="sym-1618801"></a>

## boost::asio::mutable_registered_buffer::mutable_registered_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 89 · function

```
boost::asio::mutable_registered_buffer::mutable_registered_buffer()
```

AST · строки 89–93

```
90 Инициализирует — : buffer_(), id_()
92 Пустое тело функции.
```

<a id="sym-1618802"></a>

## boost::asio::mutable_registered_buffer::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 96 · function

```
const mutable_buffer & boost::asio::mutable_registered_buffer::buffer() const
```

Границы Ctags · строки 96–99

```
98 Возвращает buffer_
```

<a id="sym-1618803"></a>

## boost::asio::mutable_registered_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 105 · function

```
void * boost::asio::mutable_registered_buffer::data() const
```

Возвращает результат buffer_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает buffer_.data()
```

<a id="sym-1618804"></a>

## boost::asio::mutable_registered_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 114 · function

```
std::size_t boost::asio::mutable_registered_buffer::size() const
```

Возвращает результат buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает buffer_.size()
```

<a id="sym-1618805"></a>

## boost::asio::mutable_registered_buffer::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 120 · function

```
const registered_buffer_id & boost::asio::mutable_registered_buffer::id() const
```

Границы Ctags · строки 120–123

```
122 Возвращает id_
```

<a id="sym-1618806"></a>

## boost::asio::mutable_registered_buffer::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 126 · function

```
mutable_registered_buffer & boost::asio::mutable_registered_buffer::operator +=(std::size_t n)
```

Границы Ctags · строки 126–130

```
128 Обновляет buffer_ операцией += с n
129 Возвращает *this
```

<a id="sym-1618807"></a>

## boost::asio::mutable_registered_buffer::mutable_registered_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 136 · function

```
boost::asio::mutable_registered_buffer::mutable_registered_buffer(const mutable_buffer & b,const registered_buffer_id & i)
```

AST · строки 136–141

```
138 Инициализирует — : buffer_(b), id_(i)
140 Пустое тело функции.
```

<a id="sym-1618808"></a>

## boost::asio::const_registered_buffer::const_registered_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 160 · function

```
boost::asio::const_registered_buffer::const_registered_buffer()
```

AST · строки 160–164

```
161 Инициализирует — : buffer_(), id_()
163 Пустое тело функции.
```

<a id="sym-1618809"></a>

## boost::asio::const_registered_buffer::const_registered_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 167 · function

```
boost::asio::const_registered_buffer::const_registered_buffer(const mutable_registered_buffer & b)
```

AST · строки 167–172

```
169 Инициализирует — : buffer_(b.buffer()), id_(b.id())
171 Пустое тело функции.
```

<a id="sym-1618810"></a>

## boost::asio::const_registered_buffer::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 175 · function

```
const const_buffer & boost::asio::const_registered_buffer::buffer() const
```

Границы Ctags · строки 175–178

```
177 Возвращает buffer_
```

<a id="sym-1618811"></a>

## boost::asio::const_registered_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 184 · function

```
const void * boost::asio::const_registered_buffer::data() const
```

Возвращает результат buffer_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает buffer_.data()
```

<a id="sym-1618812"></a>

## boost::asio::const_registered_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 193 · function

```
std::size_t boost::asio::const_registered_buffer::size() const
```

Возвращает результат buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает buffer_.size()
```

<a id="sym-1618813"></a>

## boost::asio::const_registered_buffer::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 199 · function

```
const registered_buffer_id & boost::asio::const_registered_buffer::id() const
```

Границы Ctags · строки 199–202

```
201 Возвращает id_
```

<a id="sym-1618814"></a>

## boost::asio::const_registered_buffer::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 205 · function

```
const_registered_buffer & boost::asio::const_registered_buffer::operator +=(std::size_t n)
```

Границы Ctags · строки 205–209

```
207 Обновляет buffer_ операцией += с n
208 Возвращает *this
```

<a id="sym-1618815"></a>

## boost::asio::const_registered_buffer::const_registered_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 213 · function

```
boost::asio::const_registered_buffer::const_registered_buffer(const const_buffer & b,const registered_buffer_id & i)
```

AST · строки 213–218

```
215 Инициализирует — : buffer_(b), id_(i)
217 Пустое тело функции.
```

<a id="sym-1618816"></a>

## boost::asio::buffer_sequence_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 232 · function

```
const mutable_buffer * boost::asio::buffer_sequence_begin(const mutable_registered_buffer & b)
```

AST · строки 232–236

```
235 Возвращает &b.buffer()
```

<a id="sym-1618817"></a>

## boost::asio::buffer_sequence_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 239 · function

```
const const_buffer * boost::asio::buffer_sequence_begin(const const_registered_buffer & b)
```

AST · строки 239–243

```
242 Возвращает &b.buffer()
```

<a id="sym-1618818"></a>

## boost::asio::buffer_sequence_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 249 · function

```
const mutable_buffer * boost::asio::buffer_sequence_end(const mutable_registered_buffer & b)
```

AST · строки 249–253

```
252 Возвращает &b.buffer() + 1
```

<a id="sym-1618819"></a>

## boost::asio::buffer_sequence_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 256 · function

```
const const_buffer * boost::asio::buffer_sequence_end(const const_registered_buffer & b)
```

AST · строки 256–260

```
259 Возвращает &b.buffer() + 1
```

<a id="sym-1618820"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 266 · function

```
mutable_registered_buffer boost::asio::buffer(const mutable_registered_buffer & b)
```

AST · строки 266–270

```
269 Возвращает b
```

<a id="sym-1618821"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 273 · function

```
const_registered_buffer boost::asio::buffer(const const_registered_buffer & b)
```

AST · строки 273–277

```
276 Возвращает b
```

<a id="sym-1618822"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 280 · function

```
mutable_registered_buffer boost::asio::buffer(const mutable_registered_buffer & b,std::size_t n)
```

AST · строки 280–284

```
283 Возвращает mutable_registered_buffer(buffer(b.buffer_, n), b.id_)
```

<a id="sym-1618823"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 287 · function

```
const_registered_buffer boost::asio::buffer(const const_registered_buffer & b,std::size_t n)
```

AST · строки 287–291

```
290 Возвращает const_registered_buffer(buffer(b.buffer_, n), b.id_)
```

<a id="sym-1618824"></a>

## boost::asio::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 300 · function

```
mutable_registered_buffer boost::asio::operator +(const mutable_registered_buffer & b,std::size_t n)
```

AST · строки 300–306

```
303 Объявляет — mutable_registered_buffer tmp(b);
304 Обновляет tmp операцией += с n
305 Возвращает tmp
```

<a id="sym-1618825"></a>

## boost::asio::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 312 · function

```
mutable_registered_buffer boost::asio::operator +(std::size_t n,const mutable_registered_buffer & b)
```

AST · строки 312–316

```
315 Возвращает b + n
```

<a id="sym-1618826"></a>

## boost::asio::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 323 · function

```
const_registered_buffer boost::asio::operator +(const const_registered_buffer & b,std::size_t n)
```

AST · строки 323–329

```
326 Объявляет — const_registered_buffer tmp(b);
327 Обновляет tmp операцией += с n
328 Возвращает tmp
```

<a id="sym-1618827"></a>

## boost::asio::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/registered_buffer.hpp, строка 335 · function

```
const_registered_buffer boost::asio::operator +(std::size_t n,const const_registered_buffer & b)
```

AST · строки 335–339

```
338 Возвращает b + n
```

<a id="sym-1618828"></a>

## boost_asio_require_fn::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/require.hpp, строка 121 · prototype

```
void boost_asio_require_fn::require()
```

Реализация для этой записи пока не установлена.

<a id="sym-1618829"></a>

## boost_asio_require_fn::impl::proxy::type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/require.hpp, строка 290 · prototype

```
auto boost_asio_require_fn::impl::proxy::type::require(P && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618830"></a>

## boost_asio_require_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/require.hpp, строка 310 · function

```
boost_asio_require_fn::impl::operator ()(T && t,Property &&) const
```

AST · строки 310–314

```
313 Возвращает static_cast<T&&>(t)
```

<a id="sym-1618831"></a>

## boost_asio_require_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/require.hpp, строка 321 · function

```
boost_asio_require_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 321–325

```
324 Возвращает static_cast<T&&>(t).require(static_cast<Property&&>(p))
```

<a id="sym-1618832"></a>

## boost_asio_require_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/require.hpp, строка 332 · function

```
boost_asio_require_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 332–336

```
335 Возвращает require(static_cast<T&&>(t), static_cast<Property&&>(p))
```

<a id="sym-1618833"></a>

## boost_asio_require_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/require.hpp, строка 343 · function

```
boost_asio_require_fn::impl::operator ()(T && t,P0 && p0,P1 && p1) const
```

AST · строки 343–349

```
346 Возвращает (*this)( (*this)(static_cast<T&&>(t), static_cast<P0&&>(p0)), static_cast<P1&&>(p1))
```

<a id="sym-1618834"></a>

## boost_asio_require_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/require.hpp, строка 357 · function

```
boost_asio_require_fn::impl::operator ()(T && t,P0 && p0,P1 && p1,PN &&...pn) const
```

AST · строки 357–363

```
360 Возвращает (*this)( (*this)(static_cast<T&&>(t), static_cast<P0&&>(p0)), static_cast<P1&&>(p1), static_cast<PN&&>(pn)...)
```

<a id="sym-1618835"></a>

## boost_asio_require_concept_fn::require_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/require_concept.hpp, строка 121 · prototype

```
void boost_asio_require_concept_fn::require_concept()
```

Реализация для этой записи пока не установлена.

<a id="sym-1618836"></a>

## boost_asio_require_concept_fn::impl::proxy::type::require_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/require_concept.hpp, строка 225 · prototype

```
auto boost_asio_require_concept_fn::impl::proxy::type::require_concept(P && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618837"></a>

## boost_asio_require_concept_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/require_concept.hpp, строка 247 · function

```
boost_asio_require_concept_fn::impl::operator ()(T && t,Property &&) const
```

AST · строки 247–251

```
250 Возвращает static_cast<T&&>(t)
```

<a id="sym-1618838"></a>

## boost_asio_require_concept_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/require_concept.hpp, строка 258 · function

```
boost_asio_require_concept_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 258–262

```
261 Возвращает static_cast<T&&>(t).require_concept(static_cast<Property&&>(p))
```

<a id="sym-1618839"></a>

## boost_asio_require_concept_fn::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/require_concept.hpp, строка 269 · function

```
boost_asio_require_concept_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 269–273

```
272 Возвращает require_concept(static_cast<T&&>(t), static_cast<Property&&>(p))
```

<a id="sym-1618840"></a>

## boost::asio::serial_port_base::baud_rate::baud_rate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 56 · prototype

```
boost::asio::serial_port_base::baud_rate::baud_rate(unsigned int rate=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617695)

<a id="sym-1618841"></a>

## boost::asio::serial_port_base::baud_rate::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 57 · prototype

```
unsigned int boost::asio::serial_port_base::baud_rate::value() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617696)

<a id="sym-1618842"></a>

## boost::asio::serial_port_base::baud_rate::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 58 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::baud_rate::store(BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1618843"></a>

## boost::asio::serial_port_base::baud_rate::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 61 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::baud_rate::load(const BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618844"></a>

## boost::asio::serial_port_base::flow_control::flow_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 76 · prototype

```
BOOST_ASIO_DECL boost::asio::serial_port_base::flow_control::flow_control(type t=none)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618845"></a>

## boost::asio::serial_port_base::flow_control::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 77 · prototype

```
type boost::asio::serial_port_base::flow_control::value() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617697)

<a id="sym-1618846"></a>

## boost::asio::serial_port_base::flow_control::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 78 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::flow_control::store(BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1618847"></a>

## boost::asio::serial_port_base::flow_control::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 81 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::flow_control::load(const BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618848"></a>

## boost::asio::serial_port_base::parity::parity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 96 · prototype

```
BOOST_ASIO_DECL boost::asio::serial_port_base::parity::parity(type t=none)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618849"></a>

## boost::asio::serial_port_base::parity::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 97 · prototype

```
type boost::asio::serial_port_base::parity::value() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617698)

<a id="sym-1618850"></a>

## boost::asio::serial_port_base::parity::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 98 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::parity::store(BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1618851"></a>

## boost::asio::serial_port_base::parity::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 101 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::parity::load(const BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618852"></a>

## boost::asio::serial_port_base::stop_bits::stop_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 116 · prototype

```
BOOST_ASIO_DECL boost::asio::serial_port_base::stop_bits::stop_bits(type t=one)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618853"></a>

## boost::asio::serial_port_base::stop_bits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 117 · prototype

```
type boost::asio::serial_port_base::stop_bits::value() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617699)

<a id="sym-1618854"></a>

## boost::asio::serial_port_base::stop_bits::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 118 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::stop_bits::store(BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1618855"></a>

## boost::asio::serial_port_base::stop_bits::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 121 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::stop_bits::load(const BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618856"></a>

## boost::asio::serial_port_base::character_size::character_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 135 · prototype

```
BOOST_ASIO_DECL boost::asio::serial_port_base::character_size::character_size(unsigned int t=8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618857"></a>

## boost::asio::serial_port_base::character_size::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 136 · prototype

```
unsigned int boost::asio::serial_port_base::character_size::value() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617700)

<a id="sym-1618858"></a>

## boost::asio::serial_port_base::character_size::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 137 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::character_size::store(BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1618859"></a>

## boost::asio::serial_port_base::character_size::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 140 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::character_size::load(const BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1618860"></a>

## boost::asio::serial_port_base::~serial_port_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/serial_port_base.hpp, строка 149 · function

```
boost::asio::serial_port_base::~serial_port_base()
```

AST · строки 149–151

```
150 Пустое тело функции.
```

<a id="sym-1618861"></a>

## boost::asio::signal_set_base::~signal_set_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/signal_set_base.hpp, строка 78 · function

```
boost::asio::signal_set_base::~signal_set_base()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1618862"></a>

## boost::asio::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/signal_set_base.hpp, строка 87 · function

```
bool boost::asio::operator !(signal_set_base::flags_t x)
```

AST · строки 87–90

```
89 Возвращает static_cast<int>(x) == 0
```

<a id="sym-1618863"></a>

## boost::asio::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/signal_set_base.hpp, строка 96 · function

```
signal_set_base::flags_t boost::asio::operator &(signal_set_base::flags_t x,signal_set_base::flags_t y)
```

AST · строки 96–101

```
99 Возвращает static_cast<signal_set_base::flags_t>( static_cast<int>(x) & static_cast<int>(y))
```

<a id="sym-1618864"></a>

## boost::asio::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/signal_set_base.hpp, строка 107 · function

```
signal_set_base::flags_t boost::asio::operator |(signal_set_base::flags_t x,signal_set_base::flags_t y)
```

AST · строки 107–112

```
110 Возвращает static_cast<signal_set_base::flags_t>( static_cast<int>(x) | static_cast<int>(y))
```

<a id="sym-1618865"></a>

## boost::asio::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/signal_set_base.hpp, строка 118 · function

```
signal_set_base::flags_t boost::asio::operator ^(signal_set_base::flags_t x,signal_set_base::flags_t y)
```

AST · строки 118–123

```
121 Возвращает static_cast<signal_set_base::flags_t>( static_cast<int>(x) ^ static_cast<int>(y))
```

<a id="sym-1618866"></a>

## boost::asio::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/signal_set_base.hpp, строка 129 · function

```
signal_set_base::flags_t boost::asio::operator ~(signal_set_base::flags_t x)
```

AST · строки 129–133

```
132 Возвращает static_cast<signal_set_base::flags_t>(~static_cast<int>(x))
```

<a id="sym-1618867"></a>

## boost::asio::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/signal_set_base.hpp, строка 139 · function

```
signal_set_base::flags_t & boost::asio::operator &=(signal_set_base::flags_t & x,signal_set_base::flags_t y)
```

Границы Ctags · строки 139–144

```
142 Записывает в x значение x & y
143 Возвращает x
```

<a id="sym-1618868"></a>

## boost::asio::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/signal_set_base.hpp, строка 150 · function

```
signal_set_base::flags_t & boost::asio::operator |=(signal_set_base::flags_t & x,signal_set_base::flags_t y)
```

Границы Ctags · строки 150–155

```
153 Записывает в x значение x | y
154 Возвращает x
```

<a id="sym-1618869"></a>

## boost::asio::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/signal_set_base.hpp, строка 161 · function

```
signal_set_base::flags_t & boost::asio::operator ^=(signal_set_base::flags_t & x,signal_set_base::flags_t y)
```

Границы Ctags · строки 161–166

```
164 Записывает в x значение x ^ y
165 Возвращает x
```

<a id="sym-1618870"></a>

## boost::asio::socket_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/socket_base.hpp, строка 69 · prototype

```
boost::asio::socket_base::BOOST_ASIO_STATIC_CONSTANT(int,message_peek=BOOST_ASIO_OS_DEF (MSG_PEEK))
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618871"></a>

## boost::asio::socket_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/socket_base.hpp, строка 71 · prototype

```
boost::asio::socket_base::BOOST_ASIO_STATIC_CONSTANT(int,message_out_of_band=BOOST_ASIO_OS_DEF (MSG_OOB))
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618872"></a>

## boost::asio::socket_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/socket_base.hpp, строка 73 · prototype

```
boost::asio::socket_base::BOOST_ASIO_STATIC_CONSTANT(int,message_do_not_route=BOOST_ASIO_OS_DEF (MSG_DONTROUTE))
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618873"></a>

## boost::asio::socket_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/socket_base.hpp, строка 75 · prototype

```
boost::asio::socket_base::BOOST_ASIO_STATIC_CONSTANT(int,message_end_of_record=BOOST_ASIO_OS_DEF (MSG_EOR))
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618874"></a>

## boost::asio::socket_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/socket_base.hpp, строка 534 · prototype

```
boost::asio::socket_base::BOOST_ASIO_STATIC_CONSTANT(int,max_listen_connections=BOOST_ASIO_OS_DEF (SOMAXCONN))
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618875"></a>

## boost::asio::socket_base::~socket_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/socket_base.hpp, строка 540 · function

```
boost::asio::socket_base::~socket_base()
```

AST · строки 540–542

```
541 Пустое тело функции.
```

<a id="sym-1618876"></a>

## boost::asio::detail::spawned_thread_base::spawned_thread_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 39 · function

```
boost::asio::detail::spawned_thread_base::spawned_thread_base()
```

AST · строки 39–45

```
40 Инициализирует — : owner_(0), has_context_switched_(false), throw_if_cancelled_(false), terminal_(false)
44 Пустое тело функции.
```

<a id="sym-1618877"></a>

## boost::asio::detail::spawned_thread_base::~spawned_thread_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 47 · function

```
boost::asio::detail::spawned_thread_base::~spawned_thread_base()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1618878"></a>

## boost::asio::detail::spawned_thread_base::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 48 · prototype

```
void boost::asio::detail::spawned_thread_base::resume()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1618879"></a>

## boost::asio::detail::spawned_thread_base::suspend_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 49 · prototype

```
void boost::asio::detail::spawned_thread_base::suspend_with(void (* fn)(void *),void * arg)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1618880"></a>

## boost::asio::detail::spawned_thread_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 50 · prototype

```
void boost::asio::detail::spawned_thread_base::destroy()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1618881"></a>

## boost::asio::detail::spawned_thread_base::attach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 52 · function

```
void boost::asio::detail::spawned_thread_base::attach(spawned_thread_base ** owner)
```

AST · строки 52–56

```
54 Записывает в owner_ значение owner
55 Записывает в *owner_ значение this
```

<a id="sym-1618882"></a>

## boost::asio::detail::spawned_thread_base::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 58 · function

```
void boost::asio::detail::spawned_thread_base::detach()
```

AST · строки 58–63

```
60 Если (owner_)
61   Записывает в *owner_ значение 0
62 Записывает в owner_ значение 0
```

<a id="sym-1618883"></a>

## boost::asio::detail::spawned_thread_base::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 65 · function

```
void boost::asio::detail::spawned_thread_base::suspend()
```

Передаёт управление suspend_with с аргументами 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает suspend_with(0, 0)
```

<a id="sym-1618884"></a>

## boost::asio::detail::spawned_thread_base::suspend_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 71 · function

```
void boost::asio::detail::spawned_thread_base::suspend_with(F f)
```

Передаёт управление suspend_with с аргументами &spawned_thread_base::call<F>, &f. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает suspend_with(&spawned_thread_base::call<F>, &f)
```

<a id="sym-1618885"></a>

## boost::asio::detail::spawned_thread_base::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 76 · function

```
cancellation_slot boost::asio::detail::spawned_thread_base::get_cancellation_slot() const
```

Возвращает результат cancellation_state_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает cancellation_state_.slot()
```

<a id="sym-1618886"></a>

## boost::asio::detail::spawned_thread_base::get_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 81 · function

```
cancellation_state boost::asio::detail::spawned_thread_base::get_cancellation_state() const
```

AST · строки 81–84

```
83 Возвращает cancellation_state_
```

<a id="sym-1618887"></a>

## boost::asio::detail::spawned_thread_base::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 86 · function

```
void boost::asio::detail::spawned_thread_base::reset_cancellation_state()
```

AST · строки 86–89

```
88 Записывает в cancellation_state_ значение cancellation_state(parent_cancellation_slot_)
```

<a id="sym-1618888"></a>

## boost::asio::detail::spawned_thread_base::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 92 · function

```
void boost::asio::detail::spawned_thread_base::reset_cancellation_state(Filter filter)
```

AST · строки 92–96

```
94 Записывает в cancellation_state_ значение cancellation_state( parent_cancellation_slot_, filter, filter)
```

<a id="sym-1618889"></a>

## boost::asio::detail::spawned_thread_base::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 99 · function

```
void boost::asio::detail::spawned_thread_base::reset_cancellation_state(InFilter in_filter,OutFilter out_filter)
```

AST · строки 99–103

```
101 Записывает в cancellation_state_ значение cancellation_state( parent_cancellation_slot_, in_filter, out_filter)
```

<a id="sym-1618890"></a>

## boost::asio::detail::spawned_thread_base::cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 105 · function

```
cancellation_type_t boost::asio::detail::spawned_thread_base::cancelled() const
```

Возвращает результат cancellation_state_.cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает cancellation_state_.cancelled()
```

<a id="sym-1618891"></a>

## boost::asio::detail::spawned_thread_base::has_context_switched

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 110 · function

```
bool boost::asio::detail::spawned_thread_base::has_context_switched() const
```

AST · строки 110–113

```
112 Возвращает has_context_switched_
```

<a id="sym-1618892"></a>

## boost::asio::detail::spawned_thread_base::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 115 · function

```
bool boost::asio::detail::spawned_thread_base::throw_if_cancelled() const
```

AST · строки 115–118

```
117 Возвращает throw_if_cancelled_
```

<a id="sym-1618893"></a>

## boost::asio::detail::spawned_thread_base::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 120 · function

```
void boost::asio::detail::spawned_thread_base::throw_if_cancelled(bool value)
```

Выполняет присваивание throw_if_cancelled_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–123

```
122 Записывает в throw_if_cancelled_ значение value
```

<a id="sym-1618894"></a>

## boost::asio::detail::spawned_thread_base::spawned_thread_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 135 · prototype

```
boost::asio::detail::spawned_thread_base::spawned_thread_base(const spawned_thread_base &)
```

Явное объявление · строки 135–135

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1618895"></a>

## boost::asio::detail::spawned_thread_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 136 · prototype

```
spawned_thread_base & boost::asio::detail::spawned_thread_base::operator =(const spawned_thread_base &)
```

Явное объявление · строки 136–136

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1618896"></a>

## boost::asio::detail::spawned_thread_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 139 · function

```
void boost::asio::detail::spawned_thread_base::call(void * f)
```

AST · строки 139–142

```
141 Вызывает (*static_cast<F*>(f))()
```

<a id="sym-1618897"></a>

## boost::asio::basic_yield_context::basic_yield_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 196 · function

```
boost::asio::basic_yield_context::basic_yield_context(const basic_yield_context<OtherExecutor> & other,constraint_t<is_convertible<OtherExecutor,Executor>::value>=0)
```

AST · строки 196–204

```
200 Инициализирует — : spawned_thread_(other.spawned_thread_), executor_(other.executor_), ec_(other.ec_)
203 Пустое тело функции.
```

<a id="sym-1618898"></a>

## boost::asio::basic_yield_context::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 207 · function

```
executor_type boost::asio::basic_yield_context::get_executor() const
```

AST · строки 207–210

```
209 Возвращает executor_
```

<a id="sym-1618899"></a>

## boost::asio::basic_yield_context::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 213 · function

```
cancellation_slot_type boost::asio::basic_yield_context::get_cancellation_slot() const
```

Возвращает результат spawned_thread_->get_cancellation_slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает spawned_thread_->get_cancellation_slot()
```

<a id="sym-1618900"></a>

## boost::asio::basic_yield_context::get_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 219 · function

```
cancellation_state boost::asio::basic_yield_context::get_cancellation_state() const
```

Возвращает результат spawned_thread_->get_cancellation_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает spawned_thread_->get_cancellation_state()
```

<a id="sym-1618901"></a>

## boost::asio::basic_yield_context::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 231 · function

```
void boost::asio::basic_yield_context::reset_cancellation_state() const
```

Передаёт управление spawned_thread_->reset_cancellation_state без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает spawned_thread_->reset_cancellation_state()
```

<a id="sym-1618902"></a>

## boost::asio::basic_yield_context::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 245 · function

```
void boost::asio::basic_yield_context::reset_cancellation_state(Filter && filter) const
```

AST · строки 245–249

```
247 Вызывает spawned_thread_->reset_cancellation_state( static_cast<Filter&&>(filter))
```

<a id="sym-1618903"></a>

## boost::asio::basic_yield_context::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 261 · function

```
void boost::asio::basic_yield_context::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter) const
```

AST · строки 261–267

```
264 Вызывает spawned_thread_->reset_cancellation_state( static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
```

<a id="sym-1618904"></a>

## boost::asio::basic_yield_context::cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 270 · function

```
cancellation_type_t boost::asio::basic_yield_context::cancelled() const
```

Возвращает результат spawned_thread_->cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает spawned_thread_->cancelled()
```

<a id="sym-1618905"></a>

## boost::asio::basic_yield_context::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 277 · function

```
bool boost::asio::basic_yield_context::throw_if_cancelled() const
```

Возвращает результат spawned_thread_->throw_if_cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает spawned_thread_->throw_if_cancelled()
```

<a id="sym-1618906"></a>

## boost::asio::basic_yield_context::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 284 · function

```
void boost::asio::basic_yield_context::throw_if_cancelled(bool value) const
```

Передаёт управление spawned_thread_->throw_if_cancelled с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает spawned_thread_->throw_if_cancelled(value)
```

<a id="sym-1618907"></a>

## boost::asio::basic_yield_context::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 308 · function

```
basic_yield_context boost::asio::basic_yield_context::operator [](boost::system::error_code & ec) const
```

AST · строки 308–313

```
310 Объявляет — basic_yield_context tmp(*this);
311 Записывает в tmp.ec_ значение &ec
312 Возвращает tmp
```

<a id="sym-1618908"></a>

## boost::asio::basic_yield_context::basic_yield_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 317 · function

```
boost::asio::basic_yield_context::basic_yield_context(detail::spawned_thread_base * spawned_thread,const Executor & ex)
```

AST · строки 317–323

```
319 Инициализирует — : spawned_thread_(spawned_thread), executor_(ex), ec_(0)
322 Пустое тело функции.
```

<a id="sym-1618909"></a>

## boost::asio::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 403 · prototype

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,static_cast<F &&> (function))) boost::asio::spawn(const Executor & ex,F && function,CompletionToken && token=default_completion_token_t<Executor> (),constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617786)

<a id="sym-1618910"></a>

## boost::asio::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 450 · prototype

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<typename ExecutionContext::executor_type>)>>::type> (declval<detail::initiate_spawn<typename ExecutionContext::executor_type>> (),token,static_cast<F &&> (function))) boost::asio::spawn(ExecutionContext & ctx,F && function,CompletionToken && token=default_completion_token_t<typename ExecutionContext::executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617787)

<a id="sym-1618911"></a>

## boost::asio::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 500 · prototype

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,static_cast<F &&> (function))) boost::asio::spawn(const basic_yield_context<Executor> & ctx,F && function,CompletionToken && token=default_completion_token_t<Executor> (),constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617788)

<a id="sym-1618912"></a>

## boost::asio::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 552 · prototype

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,allocator_arg_t (),static_cast<StackAllocator &&> (stack_allocator),static_cast<F &&> (function))) boost::asio::spawn(const Executor & ex,allocator_arg_t,StackAllocator && stack_allocator,F && function,CompletionToken && token=default_completion_token_t<Executor> (),constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617789)

<a id="sym-1618913"></a>

## boost::asio::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 606 · prototype

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<typename ExecutionContext::executor_type>)>>::type> (declval<detail::initiate_spawn<typename ExecutionContext::executor_type>> (),token,allocator_arg_t (),static_cast<StackAllocator &&> (stack_allocator),static_cast<F &&> (function))) boost::asio::spawn(ExecutionContext & ctx,allocator_arg_t,StackAllocator && stack_allocator,F && function,CompletionToken && token=default_completion_token_t<typename ExecutionContext::executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617790)

<a id="sym-1618914"></a>

## boost::asio::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/spawn.hpp, строка 665 · prototype

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,allocator_arg_t (),static_cast<StackAllocator &&> (stack_allocator),static_cast<F &&> (function))) boost::asio::spawn(const basic_yield_context<Executor> & ctx,allocator_arg_t,StackAllocator && stack_allocator,F && function,CompletionToken && token=default_completion_token_t<Executor> (),constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617791)

<a id="sym-1618915"></a>

## boost::asio::ssl::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 45 · prototype

```
BOOST_ASIO_DECL boost::asio::ssl::context::context(method m)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1618916"></a>

## boost::asio::ssl::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 48 · prototype

```
BOOST_ASIO_DECL boost::asio::ssl::context::context(native_handle_type native_handle)
```

Комментарий исходника

```
Construct to take ownership of a native handle.
```

<a id="sym-1618917"></a>

## boost::asio::ssl::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 61 · prototype

```
BOOST_ASIO_DECL boost::asio::ssl::context::context(context && other)
```

Комментарий исходника

```
This constructor moves an SSL context from one object to another.

@param other The other context object from which the move will occur.

@note Following the move, the following operations only are valid for the
moved-from object:
@li Destruction.
@li As a target for move-assignment.
```

<a id="sym-1618918"></a>

## boost::asio::ssl::context::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 74 · prototype

```
BOOST_ASIO_DECL context & boost::asio::ssl::context::operator =(context && other)
```

Комментарий исходника

```
This assignment operator moves an SSL context from one object to another.

@param other The other context object from which the move will occur.

@note Following the move, the following operations only are valid for the
moved-from object:
@li Destruction.
@li As a target for move-assignment.
```

<a id="sym-1618919"></a>

## boost::asio::ssl::context::~context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 77 · prototype

```
BOOST_ASIO_DECL boost::asio::ssl::context::~context()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1618920"></a>

## boost::asio::ssl::context::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 85 · prototype

```
BOOST_ASIO_DECL native_handle_type boost::asio::ssl::context::native_handle()
```

Комментарий исходника

```
This function may be used to obtain the underlying implementation of the
context. This is intended to allow access to context functionality that is
not otherwise provided.
```

<a id="sym-1618921"></a>

## boost::asio::ssl::context::clear_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 99 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::clear_options(options o)
```

Комментарий исходника

```
This function may be used to configure the SSL options used by the context.

@param o A bitmask of options. The available option values are defined in
the context_base class. The specified options, if currently enabled on the
context, are cleared.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_clear_options.
```

<a id="sym-1618922"></a>

## boost::asio::ssl::context::clear_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 113 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::clear_options(options o,boost::system::error_code & ec)
```

Комментарий исходника

```
This function may be used to configure the SSL options used by the context.

@param o A bitmask of options. The available option values are defined in
the context_base class. The specified options, if currently enabled on the
context, are cleared.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_clear_options.
```

<a id="sym-1618923"></a>

## boost::asio::ssl::context::set_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 128 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::set_options(options o)
```

Комментарий исходника

```
This function may be used to configure the SSL options used by the context.

@param o A bitmask of options. The available option values are defined in
the context_base class. The options are bitwise-ored with any existing
value for the options.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_options.
```

<a id="sym-1618924"></a>

## boost::asio::ssl::context::set_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 142 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::set_options(options o,boost::system::error_code & ec)
```

Комментарий исходника

```
This function may be used to configure the SSL options used by the context.

@param o A bitmask of options. The available option values are defined in
the context_base class. The options are bitwise-ored with any existing
value for the options.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_set_options.
```

<a id="sym-1618925"></a>

## boost::asio::ssl::context::set_verify_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 157 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::set_verify_mode(verify_mode v)
```

Комментарий исходника

```
This function may be used to configure the peer verification mode used by
the context.

@param v A bitmask of peer verification modes. See @ref verify_mode for
available values.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_verify.
```

<a id="sym-1618926"></a>

## boost::asio::ssl::context::set_verify_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 171 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::set_verify_mode(verify_mode v,boost::system::error_code & ec)
```

Комментарий исходника

```
This function may be used to configure the peer verification mode used by
the context.

@param v A bitmask of peer verification modes. See @ref verify_mode for
available values.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_set_verify.
```

<a id="sym-1618927"></a>

## boost::asio::ssl::context::set_verify_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 186 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::set_verify_depth(int depth)
```

Комментарий исходника

```
This function may be used to configure the maximum verification depth
allowed by the context.

@param depth Maximum depth for the certificate chain verification that
shall be allowed.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_verify_depth.
```

<a id="sym-1618928"></a>

## boost::asio::ssl::context::set_verify_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 200 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::set_verify_depth(int depth,boost::system::error_code & ec)
```

Комментарий исходника

```
This function may be used to configure the maximum verification depth
allowed by the context.

@param depth Maximum depth for the certificate chain verification that
shall be allowed.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_set_verify_depth.
```

<a id="sym-1618929"></a>

## boost::asio::ssl::context::set_verify_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 222 · prototype

```
void boost::asio::ssl::context::set_verify_callback(VerifyCallback callback)
```

[Разбор связанной реализации](symbols-1620.md#sym-1619099)

Комментарий исходника

```
This function is used to specify a callback function that will be called
by the implementation when it needs to verify a peer certificate.

@param callback The function object to be used for verifying a certificate.
The function signature of the handler must be:
@code bool verify_callback(
  bool preverified, // True if the certificate passed pre-verification.
  verify_context& ctx // The peer certificate and other context.
); @endcode
The return value of the callback is true if the certificate has passed
verification, false otherwise.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_verify.
```

<a id="sym-1618930"></a>

## boost::asio::ssl::context::set_verify_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 243 · prototype

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::set_verify_callback(VerifyCallback callback,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1620.md#sym-1619100)

Комментарий исходника

```
This function is used to specify a callback function that will be called
by the implementation when it needs to verify a peer certificate.

@param callback The function object to be used for verifying a certificate.
The function signature of the handler must be:
@code bool verify_callback(
  bool preverified, // True if the certificate passed pre-verification.
  verify_context& ctx // The peer certificate and other context.
); @endcode
The return value of the callback is true if the certificate has passed
verification, false otherwise.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_set_verify.
```

<a id="sym-1618931"></a>

## boost::asio::ssl::context::load_verify_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 258 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::load_verify_file(const std::string & filename)
```

Комментарий исходника

```
This function is used to load one or more trusted certification authorities
from a file.

@param filename The name of a file containing certification authority
certificates in PEM format.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_load_verify_locations.
```

<a id="sym-1618932"></a>

## boost::asio::ssl::context::load_verify_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 272 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::load_verify_file(const std::string & filename,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to load the certificates for one or more trusted
certification authorities from a file.

@param filename The name of a file containing certification authority
certificates in PEM format.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_load_verify_locations.
```

<a id="sym-1618933"></a>

## boost::asio::ssl::context::add_certificate_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 287 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::add_certificate_authority(const const_buffer & ca)
```

Комментарий исходника

```
This function is used to add one trusted certification authority
from a memory buffer.

@param ca The buffer containing the certification authority certificate.
The certificate must use the PEM format.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_get_cert_store and @c X509_STORE_add_cert.
```

<a id="sym-1618934"></a>

## boost::asio::ssl::context::add_certificate_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 301 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::add_certificate_authority(const const_buffer & ca,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to add one trusted certification authority
from a memory buffer.

@param ca The buffer containing the certification authority certificate.
The certificate must use the PEM format.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_get_cert_store and @c X509_STORE_add_cert.
```

<a id="sym-1618935"></a>

## boost::asio::ssl::context::set_default_verify_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 315 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::set_default_verify_paths()
```

Комментарий исходника

```
This function specifies that the context should use the default,
system-dependent directories for locating certification authority
certificates.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_default_verify_paths.
```

<a id="sym-1618936"></a>

## boost::asio::ssl::context::set_default_verify_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 328 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::set_default_verify_paths(boost::system::error_code & ec)
```

Комментарий исходника

```
This function specifies that the context should use the default,
system-dependent directories for locating certification authority
certificates.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_set_default_verify_paths.
```

<a id="sym-1618937"></a>

## boost::asio::ssl::context::add_verify_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 345 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::add_verify_path(const std::string & path)
```

Комментарий исходника

```
This function is used to specify the name of a directory containing
certification authority certificates. Each file in the directory must
contain a single certificate. The files must be named using the subject
name's hash and an extension of ".0".

@param path The name of a directory containing the certificates.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_load_verify_locations.
```

<a id="sym-1618938"></a>

## boost::asio::ssl::context::add_verify_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 361 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::add_verify_path(const std::string & path,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to specify the name of a directory containing
certification authority certificates. Each file in the directory must
contain a single certificate. The files must be named using the subject
name's hash and an extension of ".0".

@param path The name of a directory containing the certificates.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_load_verify_locations.
```

<a id="sym-1618939"></a>

## boost::asio::ssl::context::use_certificate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 376 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::use_certificate(const const_buffer & certificate,file_format format)
```

Комментарий исходника

```
This function is used to load a certificate into the context from a buffer.

@param certificate The buffer containing the certificate.

@param format The certificate format (ASN.1 or PEM).

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_certificate or SSL_CTX_use_certificate_ASN1.
```

<a id="sym-1618940"></a>

## boost::asio::ssl::context::use_certificate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 391 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_certificate(const const_buffer & certificate,file_format format,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to load a certificate into the context from a buffer.

@param certificate The buffer containing the certificate.

@param format The certificate format (ASN.1 or PEM).

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_use_certificate or SSL_CTX_use_certificate_ASN1.
```

<a id="sym-1618941"></a>

## boost::asio::ssl::context::use_certificate_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 407 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::use_certificate_file(const std::string & filename,file_format format)
```

Комментарий исходника

```
This function is used to load a certificate into the context from a file.

@param filename The name of the file containing the certificate.

@param format The file format (ASN.1 or PEM).

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_certificate_file.
```

<a id="sym-1618942"></a>

## boost::asio::ssl::context::use_certificate_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 422 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_certificate_file(const std::string & filename,file_format format,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to load a certificate into the context from a file.

@param filename The name of the file containing the certificate.

@param format The file format (ASN.1 or PEM).

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_use_certificate_file.
```

<a id="sym-1618943"></a>

## boost::asio::ssl::context::use_certificate_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 438 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::use_certificate_chain(const const_buffer & chain)
```

Комментарий исходника

```
This function is used to load a certificate chain into the context from a
buffer.

@param chain The buffer containing the certificate chain. The certificate
chain must use the PEM format.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_certificate and SSL_CTX_add_extra_chain_cert.
```

<a id="sym-1618944"></a>

## boost::asio::ssl::context::use_certificate_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 452 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_certificate_chain(const const_buffer & chain,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to load a certificate chain into the context from a
buffer.

@param chain The buffer containing the certificate chain. The certificate
chain must use the PEM format.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_use_certificate and SSL_CTX_add_extra_chain_cert.
```

<a id="sym-1618945"></a>

## boost::asio::ssl::context::use_certificate_chain_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 467 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::use_certificate_chain_file(const std::string & filename)
```

Комментарий исходника

```
This function is used to load a certificate chain into the context from a
file.

@param filename The name of the file containing the certificate. The file
must use the PEM format.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_certificate_chain_file.
```

<a id="sym-1618946"></a>

## boost::asio::ssl::context::use_certificate_chain_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 481 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_certificate_chain_file(const std::string & filename,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to load a certificate chain into the context from a
file.

@param filename The name of the file containing the certificate. The file
must use the PEM format.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_use_certificate_chain_file.
```

<a id="sym-1618947"></a>

## boost::asio::ssl::context::use_private_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 496 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::use_private_key(const const_buffer & private_key,file_format format)
```

Комментарий исходника

```
This function is used to load a private key into the context from a buffer.

@param private_key The buffer containing the private key.

@param format The private key format (ASN.1 or PEM).

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_PrivateKey or SSL_CTX_use_PrivateKey_ASN1.
```

<a id="sym-1618948"></a>

## boost::asio::ssl::context::use_private_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 511 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_private_key(const const_buffer & private_key,file_format format,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to load a private key into the context from a buffer.

@param private_key The buffer containing the private key.

@param format The private key format (ASN.1 or PEM).

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_use_PrivateKey or SSL_CTX_use_PrivateKey_ASN1.
```

<a id="sym-1618949"></a>

## boost::asio::ssl::context::use_private_key_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 527 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::use_private_key_file(const std::string & filename,file_format format)
```

Комментарий исходника

```
This function is used to load a private key into the context from a file.

@param filename The name of the file containing the private key.

@param format The file format (ASN.1 or PEM).

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_PrivateKey_file.
```

<a id="sym-1618950"></a>

## boost::asio::ssl::context::use_private_key_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 542 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_private_key_file(const std::string & filename,file_format format,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to load a private key into the context from a file.

@param filename The name of the file containing the private key.

@param format The file format (ASN.1 or PEM).

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_use_PrivateKey_file.
```

<a id="sym-1618951"></a>

## boost::asio::ssl::context::use_rsa_private_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 559 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::use_rsa_private_key(const const_buffer & private_key,file_format format)
```

Комментарий исходника

```
This function is used to load an RSA private key into the context from a
buffer.

@param private_key The buffer containing the RSA private key.

@param format The private key format (ASN.1 or PEM).

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_RSAPrivateKey or SSL_CTX_use_RSAPrivateKey_ASN1.
```

<a id="sym-1618952"></a>

## boost::asio::ssl::context::use_rsa_private_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 575 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_rsa_private_key(const const_buffer & private_key,file_format format,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to load an RSA private key into the context from a
buffer.

@param private_key The buffer containing the RSA private key.

@param format The private key format (ASN.1 or PEM).

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_use_RSAPrivateKey or SSL_CTX_use_RSAPrivateKey_ASN1.
```

<a id="sym-1618953"></a>

## boost::asio::ssl::context::use_rsa_private_key_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 592 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::use_rsa_private_key_file(const std::string & filename,file_format format)
```

Комментарий исходника

```
This function is used to load an RSA private key into the context from a
file.

@param filename The name of the file containing the RSA private key.

@param format The file format (ASN.1 or PEM).

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_RSAPrivateKey_file.
```

<a id="sym-1618954"></a>

## boost::asio::ssl::context::use_rsa_private_key_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 608 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_rsa_private_key_file(const std::string & filename,file_format format,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to load an RSA private key into the context from a
file.

@param filename The name of the file containing the RSA private key.

@param format The file format (ASN.1 or PEM).

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_use_RSAPrivateKey_file.
```

<a id="sym-1618955"></a>

## boost::asio::ssl::context::use_tmp_dh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 625 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::use_tmp_dh(const const_buffer & dh)
```

Комментарий исходника

```
This function is used to load Diffie-Hellman parameters into the context
from a buffer.

@param dh The memory buffer containing the Diffie-Hellman parameters. The
buffer must use the PEM format.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_tmp_dh.
```

<a id="sym-1618956"></a>

## boost::asio::ssl::context::use_tmp_dh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 640 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_tmp_dh(const const_buffer & dh,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to load Diffie-Hellman parameters into the context
from a buffer.

@param dh The memory buffer containing the Diffie-Hellman parameters. The
buffer must use the PEM format.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_set_tmp_dh.
```

<a id="sym-1618957"></a>

## boost::asio::ssl::context::use_tmp_dh_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 655 · prototype

```
BOOST_ASIO_DECL void boost::asio::ssl::context::use_tmp_dh_file(const std::string & filename)
```

Комментарий исходника

```
This function is used to load Diffie-Hellman parameters into the context
from a file.

@param filename The name of the file containing the Diffie-Hellman
parameters. The file must use the PEM format.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_tmp_dh.
```

<a id="sym-1618958"></a>

## boost::asio::ssl::context::use_tmp_dh_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 669 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_tmp_dh_file(const std::string & filename,boost::system::error_code & ec)
```

Комментарий исходника

```
This function is used to load Diffie-Hellman parameters into the context
from a file.

@param filename The name of the file containing the Diffie-Hellman
parameters. The file must use the PEM format.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_set_tmp_dh.
```

<a id="sym-1618959"></a>

## boost::asio::ssl::context::set_password_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 690 · prototype

```
void boost::asio::ssl::context::set_password_callback(PasswordCallback callback)
```

[Разбор связанной реализации](symbols-1620.md#sym-1619101)

Комментарий исходника

```
This function is used to specify a callback function to obtain password
information about an encrypted key in PEM format.

@param callback The function object to be used for obtaining the password.
The function signature of the handler must be:
@code std::string password_callback(
  std::size_t max_length,  // The maximum size for a password.
  password_purpose purpose // Whether password is for reading or writing.
); @endcode
The return value of the callback is a string containing the password.

@throws boost::system::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_default_passwd_cb.
```

<a id="sym-1618960"></a>

## boost::asio::ssl::context::set_password_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 710 · prototype

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::set_password_callback(PasswordCallback callback,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1620.md#sym-1619102)

Комментарий исходника

```
This function is used to specify a callback function to obtain password
information about an encrypted key in PEM format.

@param callback The function object to be used for obtaining the password.
The function signature of the handler must be:
@code std::string password_callback(
  std::size_t max_length,  // The maximum size for a password.
  password_purpose purpose // Whether password is for reading or writing.
); @endcode
The return value of the callback is a string containing the password.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_set_default_passwd_cb.
```

<a id="sym-1618961"></a>

## boost::asio::ssl::context::do_set_verify_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 721 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::do_set_verify_callback(detail::verify_callback_base * callback,boost::system::error_code & ec)
```

Комментарий исходника

```
Helper function used to set a peer certificate verification callback.
```

<a id="sym-1618962"></a>

## boost::asio::ssl::context::verify_callback_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 725 · prototype

```
BOOST_ASIO_DECL int boost::asio::ssl::context::verify_callback_function(int preverified,X509_STORE_CTX * ctx)
```

Комментарий исходника

```
Callback used when the SSL implementation wants to verify a certificate.
```

<a id="sym-1618963"></a>

## boost::asio::ssl::context::do_set_password_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 729 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::do_set_password_callback(detail::password_callback_base * callback,boost::system::error_code & ec)
```

Комментарий исходника

```
Helper function used to set a password callback.
```

<a id="sym-1618964"></a>

## boost::asio::ssl::context::password_callback_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 733 · prototype

```
BOOST_ASIO_DECL int boost::asio::ssl::context::password_callback_function(char * buf,int size,int purpose,void * data)
```

Комментарий исходника

```
Callback used when the SSL implementation wants a password.
```

<a id="sym-1618965"></a>

## boost::asio::ssl::context::do_use_tmp_dh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 737 · prototype

```
BOOST_ASIO_DECL BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::do_use_tmp_dh(BIO * bio,boost::system::error_code & ec)
```

Комментарий исходника

```
Helper function to set the temporary Diffie-Hellman parameters from a BIO.
```

<a id="sym-1618966"></a>

## boost::asio::ssl::context::make_buffer_bio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 741 · prototype

```
BOOST_ASIO_DECL BIO * boost::asio::ssl::context::make_buffer_bio(const const_buffer & b)
```

Комментарий исходника

```
Helper function to make a BIO from a memory buffer.
```

<a id="sym-1618967"></a>

## boost::asio::ssl::context::translate_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context.hpp, строка 744 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::ssl::context::translate_error(long error)
```

Комментарий исходника

```
Translate an SSL error into an error code.
```

<a id="sym-1618968"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 139 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(uint64_t,default_workarounds=SSL_OP_ALL)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618969"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 140 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(uint64_t,single_dh_use=SSL_OP_SINGLE_DH_USE)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618970"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 141 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(uint64_t,no_sslv2=SSL_OP_NO_SSLv2)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618971"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 142 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(uint64_t,no_sslv3=SSL_OP_NO_SSLv3)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618972"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 143 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1=SSL_OP_NO_TLSv1)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618973"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 145 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1_1=SSL_OP_NO_TLSv1_1)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618974"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 147 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1_1=0x10000000L)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618975"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 150 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1_2=SSL_OP_NO_TLSv1_2)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618976"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 152 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1_2=0x08000000L)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618977"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 155 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1_3=SSL_OP_NO_TLSv1_3)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618978"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 157 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1_3=0x20000000L)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618979"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 160 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(uint64_t,no_compression=SSL_OP_NO_COMPRESSION)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618980"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 162 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(uint64_t,no_compression=0x20000L)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618981"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 181 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(int,verify_none=SSL_VERIFY_NONE)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618982"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 182 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(int,verify_peer=SSL_VERIFY_PEER)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618983"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 183 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(int,verify_fail_if_no_peer_cert=SSL_VERIFY_FAIL_IF_NO_PEER_CERT)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618984"></a>

## boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 185 · prototype

```
boost::asio::ssl::context_base::BOOST_ASIO_STATIC_CONSTANT(int,verify_client_once=SSL_VERIFY_CLIENT_ONCE)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1618985"></a>

## boost::asio::ssl::context_base::~context_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/context_base.hpp, строка 200 · function

```
boost::asio::ssl::context_base::~context_base()
```

AST · строки 200–202

```
201 Пустое тело функции.
```

<a id="sym-1618986"></a>

## boost::asio::ssl::detail::buffered_handshake_op::tracking_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/buffered_handshake_op.hpp, строка 33 · function

```
const char * boost::asio::ssl::detail::buffered_handshake_op::tracking_name()
```

AST · строки 33–36

```
35 Возвращает "ssl::stream<>::async_buffered_handshake"
```

<a id="sym-1618987"></a>

## boost::asio::ssl::detail::buffered_handshake_op::buffered_handshake_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/buffered_handshake_op.hpp, строка 38 · function

```
boost::asio::ssl::detail::buffered_handshake_op::buffered_handshake_op(stream_base::handshake_type type,const ConstBufferSequence & buffers)
```

AST · строки 38–44

```
40 Инициализирует — : type_(type), buffers_(buffers), total_buffer_size_(boost::asio::buffer_size(buffers_))
43 Пустое тело функции.
```

<a id="sym-1618988"></a>

## boost::asio::ssl::detail::buffered_handshake_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/buffered_handshake_op.hpp, строка 46 · function

```
engine::want boost::asio::ssl::detail::buffered_handshake_op::operator ()(engine & eng,boost::system::error_code & ec,std::size_t & bytes_transferred) const
```

AST · строки 46–53

```
50 Возвращает this->process(eng, ec, bytes_transferred, boost::asio::buffer_sequence_begin(buffers_), boost::asio::buffer_sequence_end(buffers_))
```

<a id="sym-1618989"></a>

## boost::asio::ssl::detail::buffered_handshake_op::call_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/buffered_handshake_op.hpp, строка 56 · function

```
void boost::asio::ssl::detail::buffered_handshake_op::call_handler(Handler & handler,const boost::system::error_code & ec,const std::size_t & bytes_transferred) const
```

AST · строки 56–61

```
60 Вызывает static_cast<Handler&&>(handler)(ec, bytes_transferred)
```

<a id="sym-1618990"></a>

## boost::asio::ssl::detail::buffered_handshake_op::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/buffered_handshake_op.hpp, строка 65 · function

```
engine::want boost::asio::ssl::detail::buffered_handshake_op::process(engine & eng,boost::system::error_code & ec,std::size_t & bytes_transferred,Iterator begin,Iterator end) const
```

AST · строки 65–107

```
70 Объявляет — Iterator iter = begin;
71 Объявляет — std::size_t accumulated_size = 0;
73 Цикл — for (;;)
75   Объявляет — engine::want want = eng.handshake(type_, ec);
76   Если (want != engine::want_input_and_retry || bytes_transferred == total_buffer_size_)
78     Возвращает want
81   Цикл с условием — while (iter != end)
83     Объявляет — const_buffer buffer(*iter);
86     Если (bytes_transferred >= accumulated_size + buffer.size())
88       Обновляет accumulated_size операцией += с buffer.size()
89       Операция — ++iter
90       Переходит к следующей итерации — continue;
96     Если (bytes_transferred > accumulated_size)
97       Записывает в buffer значение buffer + (bytes_transferred - accumulated_size)
101     Обновляет bytes_transferred операцией += с buffer.size()
102     Записывает в buffer значение eng.put_input(buffer)
103     Обновляет bytes_transferred операцией -= с buffer.size()
104     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1618991"></a>

## boost::asio::ssl::detail::engine::engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 60 · prototype

```
BOOST_ASIO_DECL boost::asio::ssl::detail::engine::engine(SSL_CTX * context)
```

Комментарий исходника

```
Construct a new engine for the specified context.
```

<a id="sym-1618992"></a>

## boost::asio::ssl::detail::engine::engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 63 · prototype

```
BOOST_ASIO_DECL boost::asio::ssl::detail::engine::engine(SSL * ssl_impl)
```

Комментарий исходника

```
Construct a new engine for an existing native SSL implementation.
```

<a id="sym-1618993"></a>

## boost::asio::ssl::detail::engine::engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 66 · prototype

```
BOOST_ASIO_DECL boost::asio::ssl::detail::engine::engine(engine && other)
```

Комментарий исходника

```
Move construct from another engine.
```

<a id="sym-1618994"></a>

## boost::asio::ssl::detail::engine::~engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 69 · prototype

```
BOOST_ASIO_DECL boost::asio::ssl::detail::engine::~engine()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1618995"></a>

## boost::asio::ssl::detail::engine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 72 · prototype

```
BOOST_ASIO_DECL engine & boost::asio::ssl::detail::engine::operator =(engine && other)
```

Комментарий исходника

```
Move assign from another engine.
```

<a id="sym-1618996"></a>

## boost::asio::ssl::detail::engine::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 75 · prototype

```
BOOST_ASIO_DECL SSL * boost::asio::ssl::detail::engine::native_handle()
```

Комментарий исходника

```
Get the underlying implementation in the native type.
```

<a id="sym-1618997"></a>

## boost::asio::ssl::detail::engine::set_verify_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 78 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::ssl::detail::engine::set_verify_mode(verify_mode v,boost::system::error_code & ec)
```

Комментарий исходника

```
Set the peer verification mode.
```

<a id="sym-1618998"></a>

## boost::asio::ssl::detail::engine::set_verify_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 82 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::ssl::detail::engine::set_verify_depth(int depth,boost::system::error_code & ec)
```

Комментарий исходника

```
Set the peer verification depth.
```

<a id="sym-1618999"></a>

## boost::asio::ssl::detail::engine::set_verify_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 86 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::ssl::detail::engine::set_verify_callback(verify_callback_base * callback,boost::system::error_code & ec)
```

Комментарий исходника

```
Set a peer certificate verification callback.
```

<a id="sym-1619000"></a>

## boost::asio::ssl::detail::engine::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 91 · prototype

```
BOOST_ASIO_DECL want boost::asio::ssl::detail::engine::handshake(stream_base::handshake_type type,boost::system::error_code & ec)
```

Комментарий исходника

```
Perform an SSL handshake using either SSL_connect (client-side) or
SSL_accept (server-side).
```

