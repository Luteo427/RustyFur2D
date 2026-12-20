# Записи 2072001–2073000

[По модулям](README.md) · [Предыдущий том](symbols-2072.md) · [Следующий том](symbols-2074.md)

<a id="sym-2072001"></a>

## asio::detail::associated_immediate_executor_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 138 · function

```
auto asio::detail::associated_immediate_executor_impl::get(const T & t,const E &)
```

Возвращает результат t.get_immediate_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–142

```
141 Возвращает t.get_immediate_executor()
```

<a id="sym-2072002"></a>

## asio::associated_immediate_executor::get

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 193 · prototype

```
decltype(auto) asio::associated_immediate_executor::get(const T & t,const Executor & ex)
```

Комментарий исходника

```
If @c T has a nested type @c immediate_executor_type, returns
<tt>t.get_immediate_executor()</tt>. Otherwise returns
<tt>asio::require(ex, asio::execution::blocking.never)</tt>.
```

<a id="sym-2072003"></a>

## asio::get_associated_immediate_executor

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 202 · function

```
ASIO_NODISCARD auto asio::get_associated_immediate_executor(const T & t,const Executor & ex,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 202–210

```
209 Возвращает associated_immediate_executor<T, Executor>::get(t, ex)
```

<a id="sym-2072004"></a>

## asio::get_associated_immediate_executor

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 220 · function

```
ASIO_NODISCARD typename associated_immediate_executor<T,typename ExecutionContext::executor_type>::type asio::get_associated_immediate_executor(const T & t,ExecutionContext & ctx,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 220–227

```
225 Возвращает associated_immediate_executor<T, typename ExecutionContext::executor_type>::get(t, ctx.get_executor())
```

<a id="sym-2072005"></a>

## asio::associated_immediate_executor::get

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 269 · function

```
auto asio::associated_immediate_executor::get(reference_wrapper<T> t,const Executor & ex)
```

AST · строки 269–273

```
272 Возвращает associated_immediate_executor<T, Executor>::get(t.get(), ex)
```

<a id="sym-2072006"></a>

## asio::detail::completion_handler_async_result::completion_handler_async_result

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 305 · function

```
asio::detail::completion_handler_async_result::completion_handler_async_result(completion_handler_type &)
```

AST · строки 305–307

```
306 Пустое тело функции.
```

<a id="sym-2072007"></a>

## asio::detail::completion_handler_async_result::get

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 309 · function

```
return_type asio::detail::completion_handler_async_result::get()
```

AST · строки 309–311

```
310 Пустое тело функции.
```

<a id="sym-2072008"></a>

## asio::detail::completion_handler_async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 316 · function

```
return_type asio::detail::completion_handler_async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 316–322

```
319 Вызывает static_cast<Initiation&&>(initiation)( static_cast<RawCompletionToken&&>(token), static_cast<Args&&>(args)...)
```

<a id="sym-2072009"></a>

## asio::detail::completion_handler_async_result::completion_handler_async_result

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 325 · prototype

```
asio::detail::completion_handler_async_result::completion_handler_async_result(const completion_handler_async_result &)
```

Явное объявление · строки 325–325

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072010"></a>

## asio::detail::completion_handler_async_result::operator =

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 327 · prototype

```
completion_handler_async_result & asio::detail::completion_handler_async_result::operator =(const completion_handler_async_result &)
```

Явное объявление · строки 327–327

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072011"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 370 · prototype

```
asio::async_result::async_result(completion_handler_type & h)
```

[Разбор связанной реализации](symbols-2080.md#sym-2079007)

Комментарий исходника

```
When using a specalised async_result, the constructor has an opportunity
to initialise some state associated with the completion handler, which is
then returned from the initiating function.
```

<a id="sym-2072012"></a>

## asio::async_result::get

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 373 · prototype

```
return_type asio::async_result::get()
```

[Разбор связанной реализации](symbols-2080.md#sym-2079008)

Комментарий исходника

```
Obtain the value to be returned from the initiating function.
```

<a id="sym-2072013"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 378 · prototype

```
return_type asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077615)

Комментарий исходника

```
Initiate the asynchronous operation that will produce the result, and
obtain the value to be returned from the initiating function.
```

<a id="sym-2072014"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 384 · prototype

```
asio::async_result::async_result(const async_result &)
```

Явное объявление · строки 384–384

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072015"></a>

## asio::async_result::operator =

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 385 · prototype

```
async_result & asio::async_result::operator =(const async_result &)
```

Явное объявление · строки 385–385

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072016"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 413 · prototype

```
asio::async_result::async_result(const async_result &)
```

Явное объявление · строки 413–413

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072017"></a>

## asio::async_result::operator =

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 414 · prototype

```
async_result & asio::async_result::operator =(const async_result &)
```

Явное объявление · строки 414–414

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072018"></a>

## asio::async_completion::async_completion

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 442 · function

```
asio::async_completion::async_completion(CompletionToken & token)
```

AST · строки 442–448

```
443 Инициализирует — : completion_handler(static_cast<conditional_t< is_same<CompletionToken, completion_handler_type>::value, completion_handler_type&, CompletionToken&&>>(token)), result(completion_handler)
447 Пустое тело функции.
```

<a id="sym-2072019"></a>

## asio::detail::async_result_memfns_base::initiate

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 463 · prototype

```
void asio::detail::async_result_memfns_base::initiate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2072020"></a>

## asio::detail::async_result_initiate_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 478 · prototype

```
char (&)[2] asio::detail::async_result_initiate_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2072021"></a>

## asio::detail::async_result_initiate_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 481 · prototype

```
char asio::detail::async_result_initiate_memfn_helper(async_result_memfns_check<void (async_result_memfns_base::*)(),& async_result_memfns_derived<T>::initiate> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2072022"></a>

## asio::async_initiate

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 597 · prototype

```
void_or_deduced asio::async_initiate(Initiation && initiation,type_identity_t<CompletionToken> & token,Args &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2072023"></a>

## asio::async_initiate

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 607 · function

```
constraint_t<detail::async_result_has_initiate_memfn<CompletionToken,Signatures...>::value,decltype(async_result<decay_t<CompletionToken>,Signatures...>::initiate (static_cast<Initiation &&> (initiation),static_cast<CompletionToken &&> (token),static_cast<Args &&> (args)...)) > asio::async_initiate(Initiation && initiation,type_identity_t<CompletionToken> & token,Args &&...args)
```

AST · строки 607–622

```
618 Возвращает async_result<decay_t<CompletionToken>, Signatures...>::initiate( static_cast<Initiation&&>(initiation), static_cast<CompletionToken&&>(token), static_cast<Args&&>(args)...)
```

<a id="sym-2072024"></a>

## asio::async_initiate

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 631 · function

```
constraint_t<!detail::async_result_has_initiate_memfn<CompletionToken,Signatures...>::value,typename async_result<decay_t<CompletionToken>,Signatures...>::return_type> asio::async_initiate(Initiation && initiation,type_identity_t<CompletionToken> & token,Args &&...args)
```

AST · строки 631–644

```
634 Объявляет — async_completion<CompletionToken, Signatures...> completion(token);
636 Вызывает static_cast<Initiation&&>(initiation)( static_cast< typename async_result<decay_t<CompletionToken>, Signatures...>::completion_handler_type&&>( completion.completion_handler), static_cast<Args&&>(args)...)
643 Возвращает completion.result.get()
```

<a id="sym-2072025"></a>

## asio::detail::initiation_archetype::operator ()

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 656 · function

```
void asio::detail::initiation_archetype::operator ()(CompletionHandler &&) const
```

AST · строки 656–658

```
657 Пустое тело функции.
```

<a id="sym-2072026"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 723 · function

```
return_type asio::async_result::initiate(Initiation &&,detail::async_operation_probe,InitArgs &&...)
```

Возвращает результат return_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–727

```
726 Возвращает return_type()
```

<a id="sym-2072027"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 828 · function

```
return_type asio::async_result::initiate(Initiation &&,detail::completion_signature_probe,InitArgs &&...)
```

Возвращает результат return_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–832

```
831 Возвращает return_type()
```

<a id="sym-2072028"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/async_result.hpp, строка 842 · function

```
return_type asio::async_result::initiate(Initiation &&,detail::completion_signature_probe,InitArgs &&...)
```

Возвращает результат return_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 842–846

```
845 Возвращает return_type()
```

<a id="sym-2072029"></a>

## asio::awaitable::awaitable

Source/ThirdParty/asio/1.30.2/asio/awaitable.hpp, строка 61 · function

```
asio::awaitable::awaitable()
```

AST · строки 61–64

```
62 Инициализирует — : frame_(nullptr)
63 Пустое тело функции.
```

<a id="sym-2072030"></a>

## asio::awaitable::awaitable

Source/ThirdParty/asio/1.30.2/asio/awaitable.hpp, строка 67 · function

```
asio::awaitable::awaitable(awaitable && other)
```

AST · строки 67–70

```
68 Инициализирует — : frame_(std::exchange(other.frame_, nullptr))
69 Пустое тело функции.
```

<a id="sym-2072031"></a>

## asio::awaitable::~awaitable

Source/ThirdParty/asio/1.30.2/asio/awaitable.hpp, строка 73 · function

```
asio::awaitable::~awaitable()
```

AST · строки 73–77

```
75 Если (frame_)
76   Вызывает frame_->destroy()
```

<a id="sym-2072032"></a>

## asio::awaitable::operator =

Source/ThirdParty/asio/1.30.2/asio/awaitable.hpp, строка 80 · function

```
awaitable & asio::awaitable::operator =(awaitable && other)
```

Границы Ctags · строки 80–85

```
82 Если (this != &other)
83   Записывает в frame_ значение std::exchange(other.frame_, nullptr)
84 Возвращает *this
```

<a id="sym-2072033"></a>

## asio::awaitable::valid

Source/ThirdParty/asio/1.30.2/asio/awaitable.hpp, строка 88 · function

```
bool asio::awaitable::valid() const
```

AST · строки 88–91

```
90 Возвращает !!frame_
```

<a id="sym-2072034"></a>

## asio::awaitable::await_ready

Source/ThirdParty/asio/1.30.2/asio/awaitable.hpp, строка 96 · function

```
bool asio::awaitable::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-2072035"></a>

## asio::awaitable::await_suspend

Source/ThirdParty/asio/1.30.2/asio/awaitable.hpp, строка 103 · function

```
void asio::awaitable::await_suspend(detail::coroutine_handle<detail::awaitable_frame<U,Executor>> h)
```

AST · строки 103–107

```
106 Вызывает frame_->push_frame(&h.promise())
```

<a id="sym-2072036"></a>

## asio::awaitable::await_resume

Source/ThirdParty/asio/1.30.2/asio/awaitable.hpp, строка 110 · function

```
T asio::awaitable::await_resume()
```

AST · строки 110–113

```
112 Возвращает awaitable(static_cast<awaitable&&>(*this)).frame_->get()
```

<a id="sym-2072037"></a>

## asio::awaitable::awaitable

Source/ThirdParty/asio/1.30.2/asio/awaitable.hpp, строка 122 · prototype

```
asio::awaitable::awaitable(const awaitable &)
```

Явное объявление · строки 122–122

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072038"></a>

## asio::awaitable::operator =

Source/ThirdParty/asio/1.30.2/asio/awaitable.hpp, строка 123 · prototype

```
awaitable & asio::awaitable::operator =(const awaitable &)
```

Явное объявление · строки 123–123

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072039"></a>

## asio::awaitable::awaitable

Source/ThirdParty/asio/1.30.2/asio/awaitable.hpp, строка 126 · function

```
asio::awaitable::awaitable(detail::awaitable_frame<T,Executor> * a)
```

AST · строки 126–129

```
127 Инициализирует — : frame_(a)
128 Пустое тело функции.
```

<a id="sym-2072040"></a>

## asio::basic_datagram_socket::basic_datagram_socket

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 100 · function

```
asio::basic_datagram_socket::basic_datagram_socket(const executor_type & ex)
```

AST · строки 100–103

```
101 Инициализирует — : basic_socket<Protocol, Executor>(ex)
102 Пустое тело функции.
```

<a id="sym-2072041"></a>

## asio::basic_datagram_socket::basic_datagram_socket

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 115 · function

```
asio::basic_datagram_socket::basic_datagram_socket(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 115–121

```
119 Инициализирует — : basic_socket<Protocol, Executor>(context)
120 Пустое тело функции.
```

<a id="sym-2072042"></a>

## asio::basic_datagram_socket::basic_datagram_socket

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 134 · function

```
asio::basic_datagram_socket::basic_datagram_socket(const executor_type & ex,const protocol_type & protocol)
```

AST · строки 134–137

```
135 Инициализирует — : basic_socket<Protocol, Executor>(ex, protocol)
136 Пустое тело функции.
```

<a id="sym-2072043"></a>

## asio::basic_datagram_socket::basic_datagram_socket

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 152 · function

```
asio::basic_datagram_socket::basic_datagram_socket(ExecutionContext & context,const protocol_type & protocol,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 152–160

```
158 Инициализирует — : basic_socket<Protocol, Executor>(context, protocol)
159 Пустое тело функции.
```

<a id="sym-2072044"></a>

## asio::basic_datagram_socket::basic_datagram_socket

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 177 · function

```
asio::basic_datagram_socket::basic_datagram_socket(const executor_type & ex,const endpoint_type & endpoint)
```

AST · строки 177–180

```
178 Инициализирует — : basic_socket<Protocol, Executor>(ex, endpoint)
179 Пустое тело функции.
```

<a id="sym-2072045"></a>

## asio::basic_datagram_socket::basic_datagram_socket

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 199 · function

```
asio::basic_datagram_socket::basic_datagram_socket(ExecutionContext & context,const endpoint_type & endpoint,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 199–206

```
204 Инициализирует — : basic_socket<Protocol, Executor>(context, endpoint)
205 Пустое тело функции.
```

<a id="sym-2072046"></a>

## asio::basic_datagram_socket::basic_datagram_socket

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 222 · function

```
asio::basic_datagram_socket::basic_datagram_socket(const executor_type & ex,const protocol_type & protocol,const native_handle_type & native_socket)
```

AST · строки 222–226

```
224 Инициализирует — : basic_socket<Protocol, Executor>(ex, protocol, native_socket)
225 Пустое тело функции.
```

<a id="sym-2072047"></a>

## asio::basic_datagram_socket::basic_datagram_socket

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 244 · function

```
asio::basic_datagram_socket::basic_datagram_socket(ExecutionContext & context,const protocol_type & protocol,const native_handle_type & native_socket,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 244–251

```
249 Инициализирует — : basic_socket<Protocol, Executor>(context, protocol, native_socket)
250 Пустое тело функции.
```

<a id="sym-2072048"></a>

## asio::basic_datagram_socket::basic_datagram_socket

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 264 · function

```
asio::basic_datagram_socket::basic_datagram_socket(basic_datagram_socket && other)
```

AST · строки 264–267

```
265 Инициализирует — : basic_socket<Protocol, Executor>(std::move(other))
266 Пустое тело функции.
```

<a id="sym-2072049"></a>

## asio::basic_datagram_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 281 · function

```
basic_datagram_socket & asio::basic_datagram_socket::operator =(basic_datagram_socket && other)
```

Границы Ctags · строки 281–285

```
283 Вызывает basic_socket<Protocol, Executor>::operator=(std::move(other))
284 Возвращает *this
```

<a id="sym-2072050"></a>

## asio::basic_datagram_socket::basic_datagram_socket

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 300 · function

```
asio::basic_datagram_socket::basic_datagram_socket(basic_datagram_socket<Protocol1,Executor1> && other,constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 300–307

```
305 Инициализирует — : basic_socket<Protocol, Executor>(std::move(other))
306 Пустое тело функции.
```

<a id="sym-2072051"></a>

## asio::basic_datagram_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 327 · function

```
constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value,basic_datagram_socket &> asio::basic_datagram_socket::operator =(basic_datagram_socket<Protocol1,Executor1> && other)
```

AST · строки 327–331

```
329 Вызывает basic_socket<Protocol, Executor>::operator=(std::move(other))
330 Возвращает *this
```

<a id="sym-2072052"></a>

## asio::basic_datagram_socket::~basic_datagram_socket

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 338 · function

```
asio::basic_datagram_socket::~basic_datagram_socket()
```

AST · строки 338–340

```
339 Пустое тело функции.
```

<a id="sym-2072053"></a>

## asio::basic_datagram_socket::send

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 365 · function

```
std::size_t asio::basic_datagram_socket::send(const ConstBufferSequence & buffers)
```

AST · строки 365–372

```
367 Объявляет — asio::error_code ec;
368 Объявляет — std::size_t s = this->impl_.get_service().send( this->impl_.get_implementation(), buffers, 0, ec);
370 Вызывает asio::detail::throw_error(ec, "send")
371 Возвращает s
```

<a id="sym-2072054"></a>

## asio::basic_datagram_socket::send

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 392 · function

```
std::size_t asio::basic_datagram_socket::send(const ConstBufferSequence & buffers,socket_base::message_flags flags)
```

AST · строки 392–400

```
395 Объявляет — asio::error_code ec;
396 Объявляет — std::size_t s = this->impl_.get_service().send( this->impl_.get_implementation(), buffers, flags, ec);
398 Вызывает asio::detail::throw_error(ec, "send")
399 Возвращает s
```

<a id="sym-2072055"></a>

## asio::basic_datagram_socket::send

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 420 · function

```
std::size_t asio::basic_datagram_socket::send(const ConstBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 420–425

```
423 Возвращает this->impl_.get_service().send( this->impl_.get_implementation(), buffers, flags, ec)
```

<a id="sym-2072056"></a>

## asio::basic_datagram_socket::async_send

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 481 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_send> (),token,buffers,socket_base::message_flags (0))) asio::basic_datagram_socket::async_send(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 481–493

```
489 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_send(this), token, buffers, socket_base::message_flags(0))
```

<a id="sym-2072057"></a>

## asio::basic_datagram_socket::async_send

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 542 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_send> (),token,buffers,flags)) asio::basic_datagram_socket::async_send(const ConstBufferSequence & buffers,socket_base::message_flags flags,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 542–553

```
550 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_send(this), token, buffers, flags)
```

<a id="sym-2072058"></a>

## asio::basic_datagram_socket::send_to

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 581 · function

```
std::size_t asio::basic_datagram_socket::send_to(const ConstBufferSequence & buffers,const endpoint_type & destination)
```

AST · строки 581–589

```
584 Объявляет — asio::error_code ec;
585 Объявляет — std::size_t s = this->impl_.get_service().send_to( this->impl_.get_implementation(), buffers, destination, 0, ec);
587 Вызывает asio::detail::throw_error(ec, "send_to")
588 Возвращает s
```

<a id="sym-2072059"></a>

## asio::basic_datagram_socket::send_to

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 608 · function

```
std::size_t asio::basic_datagram_socket::send_to(const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags)
```

AST · строки 608–616

```
611 Объявляет — asio::error_code ec;
612 Объявляет — std::size_t s = this->impl_.get_service().send_to( this->impl_.get_implementation(), buffers, destination, flags, ec);
614 Вызывает asio::detail::throw_error(ec, "send_to")
615 Возвращает s
```

<a id="sym-2072060"></a>

## asio::basic_datagram_socket::send_to

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 635 · function

```
std::size_t asio::basic_datagram_socket::send_to(const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 635–641

```
639 Возвращает this->impl_.get_service().send_to(this->impl_.get_implementation(), buffers, destination, flags, ec)
```

<a id="sym-2072061"></a>

## asio::basic_datagram_socket::async_send_to

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 699 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_send_to> (),token,buffers,destination,socket_base::message_flags (0))) asio::basic_datagram_socket::async_send_to(const ConstBufferSequence & buffers,const endpoint_type & destination,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 699–712

```
708 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_send_to(this), token, buffers, destination, socket_base::message_flags(0))
```

<a id="sym-2072062"></a>

## asio::basic_datagram_socket::async_send_to

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 760 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_send_to> (),token,buffers,destination,flags)) asio::basic_datagram_socket::async_send_to(const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 760–773

```
769 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_send_to(this), token, buffers, destination, flags)
```

<a id="sym-2072063"></a>

## asio::basic_datagram_socket::receive

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 800 · function

```
std::size_t asio::basic_datagram_socket::receive(const MutableBufferSequence & buffers)
```

AST · строки 800–807

```
802 Объявляет — asio::error_code ec;
803 Объявляет — std::size_t s = this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, 0, ec);
805 Вызывает asio::detail::throw_error(ec, "receive")
806 Возвращает s
```

<a id="sym-2072064"></a>

## asio::basic_datagram_socket::receive

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 828 · function

```
std::size_t asio::basic_datagram_socket::receive(const MutableBufferSequence & buffers,socket_base::message_flags flags)
```

AST · строки 828–836

```
831 Объявляет — asio::error_code ec;
832 Объявляет — std::size_t s = this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, flags, ec);
834 Вызывает asio::detail::throw_error(ec, "receive")
835 Возвращает s
```

<a id="sym-2072065"></a>

## asio::basic_datagram_socket::receive

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 857 · function

```
std::size_t asio::basic_datagram_socket::receive(const MutableBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 857–862

```
860 Возвращает this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, flags, ec)
```

<a id="sym-2072066"></a>

## asio::basic_datagram_socket::async_receive

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 919 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_receive> (),token,buffers,socket_base::message_flags (0))) asio::basic_datagram_socket::async_receive(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 919–931

```
927 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_receive(this), token, buffers, socket_base::message_flags(0))
```

<a id="sym-2072067"></a>

## asio::basic_datagram_socket::async_receive

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 980 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_receive> (),token,buffers,flags)) asio::basic_datagram_socket::async_receive(const MutableBufferSequence & buffers,socket_base::message_flags flags,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 980–991

```
988 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_receive(this), token, buffers, flags)
```

<a id="sym-2072068"></a>

## asio::basic_datagram_socket::receive_from

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1020 · function

```
std::size_t asio::basic_datagram_socket::receive_from(const MutableBufferSequence & buffers,endpoint_type & sender_endpoint)
```

AST · строки 1020–1028

```
1023 Объявляет — asio::error_code ec;
1024 Объявляет — std::size_t s = this->impl_.get_service().receive_from( this->impl_.get_implementation(), buffers, sender_endpoint, 0, ec);
1026 Вызывает asio::detail::throw_error(ec, "receive_from")
1027 Возвращает s
```

<a id="sym-2072069"></a>

## asio::basic_datagram_socket::receive_from

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1047 · function

```
std::size_t asio::basic_datagram_socket::receive_from(const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags)
```

AST · строки 1047–1055

```
1050 Объявляет — asio::error_code ec;
1051 Объявляет — std::size_t s = this->impl_.get_service().receive_from( this->impl_.get_implementation(), buffers, sender_endpoint, flags, ec);
1053 Вызывает asio::detail::throw_error(ec, "receive_from")
1054 Возвращает s
```

<a id="sym-2072070"></a>

## asio::basic_datagram_socket::receive_from

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1074 · function

```
std::size_t asio::basic_datagram_socket::receive_from(const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 1074–1080

```
1078 Возвращает this->impl_.get_service().receive_from( this->impl_.get_implementation(), buffers, sender_endpoint, flags, ec)
```

<a id="sym-2072071"></a>

## asio::basic_datagram_socket::async_receive_from

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1137 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_receive_from> (),token,buffers,& sender_endpoint,socket_base::message_flags (0))) asio::basic_datagram_socket::async_receive_from(const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1137–1150

```
1146 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_receive_from(this), token, buffers, &sender_endpoint, socket_base::message_flags(0))
```

<a id="sym-2072072"></a>

## asio::basic_datagram_socket::async_receive_from

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1200 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_receive_from> (),token,buffers,& sender_endpoint,flags)) asio::basic_datagram_socket::async_receive_from(const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1200–1213

```
1209 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_receive_from(this), token, buffers, &sender_endpoint, flags)
```

<a id="sym-2072073"></a>

## asio::basic_datagram_socket::basic_datagram_socket

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1217 · prototype

```
asio::basic_datagram_socket::basic_datagram_socket(const basic_datagram_socket &)
```

Явное объявление · строки 1217–1217

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072074"></a>

## asio::basic_datagram_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1218 · prototype

```
basic_datagram_socket & asio::basic_datagram_socket::operator =(const basic_datagram_socket &)
```

Явное объявление · строки 1218–1218

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072075"></a>

## asio::basic_datagram_socket::initiate_async_send::initiate_async_send

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1226 · function

```
asio::basic_datagram_socket::initiate_async_send::initiate_async_send(basic_datagram_socket * self)
```

AST · строки 1226–1229

```
1227 Инициализирует — : self_(self)
1228 Пустое тело функции.
```

<a id="sym-2072076"></a>

## asio::basic_datagram_socket::initiate_async_send::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1231 · function

```
const executor_type & asio::basic_datagram_socket::initiate_async_send::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1231–1234

```
1233 Возвращает self_->get_executor()
```

<a id="sym-2072077"></a>

## asio::basic_datagram_socket::initiate_async_send::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1237 · function

```
void asio::basic_datagram_socket::initiate_async_send::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers,socket_base::message_flags flags) const
```

AST с фрагментами · строки 1237–1249

```
1243 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
1243 Операция — type_check
1245 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
1246 Вызывает self_->impl_.get_service().async_send( self_->impl_.get_implementation(), buffers, flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072078"></a>

## asio::basic_datagram_socket::initiate_async_send_to::initiate_async_send_to

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1260 · function

```
asio::basic_datagram_socket::initiate_async_send_to::initiate_async_send_to(basic_datagram_socket * self)
```

AST · строки 1260–1263

```
1261 Инициализирует — : self_(self)
1262 Пустое тело функции.
```

<a id="sym-2072079"></a>

## asio::basic_datagram_socket::initiate_async_send_to::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1265 · function

```
const executor_type & asio::basic_datagram_socket::initiate_async_send_to::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1265–1268

```
1267 Возвращает self_->get_executor()
```

<a id="sym-2072080"></a>

## asio::basic_datagram_socket::initiate_async_send_to::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1271 · function

```
void asio::basic_datagram_socket::initiate_async_send_to::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags) const
```

AST с фрагментами · строки 1271–1283

```
1277 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
1277 Операция — type_check
1279 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
1280 Вызывает self_->impl_.get_service().async_send_to( self_->impl_.get_implementation(), buffers, destination, flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072081"></a>

## asio::basic_datagram_socket::initiate_async_receive::initiate_async_receive

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1294 · function

```
asio::basic_datagram_socket::initiate_async_receive::initiate_async_receive(basic_datagram_socket * self)
```

AST · строки 1294–1297

```
1295 Инициализирует — : self_(self)
1296 Пустое тело функции.
```

<a id="sym-2072082"></a>

## asio::basic_datagram_socket::initiate_async_receive::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1299 · function

```
const executor_type & asio::basic_datagram_socket::initiate_async_receive::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1299–1302

```
1301 Возвращает self_->get_executor()
```

<a id="sym-2072083"></a>

## asio::basic_datagram_socket::initiate_async_receive::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1305 · function

```
void asio::basic_datagram_socket::initiate_async_receive::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers,socket_base::message_flags flags) const
```

AST с фрагментами · строки 1305–1317

```
1311 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1311 Операция — type_check
1313 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
1314 Вызывает self_->impl_.get_service().async_receive( self_->impl_.get_implementation(), buffers, flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072084"></a>

## asio::basic_datagram_socket::initiate_async_receive_from::initiate_async_receive_from

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1328 · function

```
asio::basic_datagram_socket::initiate_async_receive_from::initiate_async_receive_from(basic_datagram_socket * self)
```

AST · строки 1328–1331

```
1329 Инициализирует — : self_(self)
1330 Пустое тело функции.
```

<a id="sym-2072085"></a>

## asio::basic_datagram_socket::initiate_async_receive_from::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1333 · function

```
const executor_type & asio::basic_datagram_socket::initiate_async_receive_from::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1333–1336

```
1335 Возвращает self_->get_executor()
```

<a id="sym-2072086"></a>

## asio::basic_datagram_socket::initiate_async_receive_from::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_datagram_socket.hpp, строка 1339 · function

```
void asio::basic_datagram_socket::initiate_async_receive_from::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers,endpoint_type * sender_endpoint,socket_base::message_flags flags) const
```

AST с фрагментами · строки 1339–1351

```
1345 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1345 Операция — type_check
1347 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
1348 Вызывает self_->impl_.get_service().async_receive_from( self_->impl_.get_implementation(), buffers, *sender_endpoint, flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072087"></a>

## asio::basic_deadline_timer::basic_deadline_timer

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 164 · function

```
asio::basic_deadline_timer::basic_deadline_timer(const executor_type & ex)
```

AST · строки 164–167

```
165 Инициализирует — : impl_(0, ex)
166 Пустое тело функции.
```

<a id="sym-2072088"></a>

## asio::basic_deadline_timer::basic_deadline_timer

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 180 · function

```
asio::basic_deadline_timer::basic_deadline_timer(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 180–186

```
184 Инициализирует — : impl_(0, 0, context)
185 Пустое тело функции.
```

<a id="sym-2072089"></a>

## asio::basic_deadline_timer::basic_deadline_timer

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 198 · function

```
asio::basic_deadline_timer::basic_deadline_timer(const executor_type & ex,const time_type & expiry_time)
```

AST · строки 198–204

```
199 Инициализирует — : impl_(0, ex)
201 Объявляет — asio::error_code ec;
202 Вызывает impl_.get_service().expires_at(impl_.get_implementation(), expiry_time, ec)
203 Вызывает asio::detail::throw_error(ec, "expires_at")
```

<a id="sym-2072090"></a>

## asio::basic_deadline_timer::basic_deadline_timer

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 218 · function

```
asio::basic_deadline_timer::basic_deadline_timer(ExecutionContext & context,const time_type & expiry_time,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 218–227

```
222 Инициализирует — : impl_(0, 0, context)
224 Объявляет — asio::error_code ec;
225 Вызывает impl_.get_service().expires_at(impl_.get_implementation(), expiry_time, ec)
226 Вызывает asio::detail::throw_error(ec, "expires_at")
```

<a id="sym-2072091"></a>

## asio::basic_deadline_timer::basic_deadline_timer

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 239 · function

```
asio::basic_deadline_timer::basic_deadline_timer(const executor_type & ex,const duration_type & expiry_time)
```

AST · строки 239–247

```
241 Инициализирует — : impl_(0, ex)
243 Объявляет — asio::error_code ec;
244 Вызывает impl_.get_service().expires_from_now( impl_.get_implementation(), expiry_time, ec)
246 Вызывает asio::detail::throw_error(ec, "expires_from_now")
```

<a id="sym-2072092"></a>

## asio::basic_deadline_timer::basic_deadline_timer

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 261 · function

```
asio::basic_deadline_timer::basic_deadline_timer(ExecutionContext & context,const duration_type & expiry_time,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 261–272

```
266 Инициализирует — : impl_(0, 0, context)
268 Объявляет — asio::error_code ec;
269 Вызывает impl_.get_service().expires_from_now( impl_.get_implementation(), expiry_time, ec)
271 Вызывает asio::detail::throw_error(ec, "expires_from_now")
```

<a id="sym-2072093"></a>

## asio::basic_deadline_timer::basic_deadline_timer

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 285 · function

```
asio::basic_deadline_timer::basic_deadline_timer(basic_deadline_timer && other)
```

AST · строки 285–288

```
286 Инициализирует — : impl_(std::move(other.impl_))
287 Пустое тело функции.
```

<a id="sym-2072094"></a>

## asio::basic_deadline_timer::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 302 · function

```
basic_deadline_timer & asio::basic_deadline_timer::operator =(basic_deadline_timer && other)
```

Границы Ctags · строки 302–306

```
304 Записывает в impl_ значение std::move(other.impl_)
305 Возвращает *this
```

<a id="sym-2072095"></a>

## asio::basic_deadline_timer::~basic_deadline_timer

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 313 · function

```
asio::basic_deadline_timer::~basic_deadline_timer()
```

AST · строки 313–315

```
314 Пустое тело функции.
```

<a id="sym-2072096"></a>

## asio::basic_deadline_timer::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 318 · function

```
const executor_type & asio::basic_deadline_timer::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 318–321

```
320 Возвращает impl_.get_executor()
```

<a id="sym-2072097"></a>

## asio::basic_deadline_timer::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 345 · function

```
std::size_t asio::basic_deadline_timer::cancel()
```

AST · строки 345–351

```
347 Объявляет — asio::error_code ec;
348 Объявляет — std::size_t s = impl_.get_service().cancel(impl_.get_implementation(), ec);
349 Вызывает asio::detail::throw_error(ec, "cancel")
350 Возвращает s
```

<a id="sym-2072098"></a>

## asio::basic_deadline_timer::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 375 · function

```
std::size_t asio::basic_deadline_timer::cancel(asio::error_code & ec)
```

AST · строки 375–378

```
377 Возвращает impl_.get_service().cancel(impl_.get_implementation(), ec)
```

<a id="sym-2072099"></a>

## asio::basic_deadline_timer::cancel_one

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 404 · function

```
std::size_t asio::basic_deadline_timer::cancel_one()
```

AST · строки 404–411

```
406 Объявляет — asio::error_code ec;
407 Объявляет — std::size_t s = impl_.get_service().cancel_one( impl_.get_implementation(), ec);
409 Вызывает asio::detail::throw_error(ec, "cancel_one")
410 Возвращает s
```

<a id="sym-2072100"></a>

## asio::basic_deadline_timer::cancel_one

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 437 · function

```
std::size_t asio::basic_deadline_timer::cancel_one(asio::error_code & ec)
```

AST · строки 437–440

```
439 Возвращает impl_.get_service().cancel_one(impl_.get_implementation(), ec)
```

<a id="sym-2072101"></a>

## asio::basic_deadline_timer::expires_at

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 447 · function

```
time_type asio::basic_deadline_timer::expires_at() const
```

AST · строки 447–450

```
449 Возвращает impl_.get_service().expires_at(impl_.get_implementation())
```

<a id="sym-2072102"></a>

## asio::basic_deadline_timer::expires_at

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 474 · function

```
std::size_t asio::basic_deadline_timer::expires_at(const time_type & expiry_time)
```

AST · строки 474–481

```
476 Объявляет — asio::error_code ec;
477 Объявляет — std::size_t s = impl_.get_service().expires_at( impl_.get_implementation(), expiry_time, ec);
479 Вызывает asio::detail::throw_error(ec, "expires_at")
480 Возвращает s
```

<a id="sym-2072103"></a>

## asio::basic_deadline_timer::expires_at

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 505 · function

```
std::size_t asio::basic_deadline_timer::expires_at(const time_type & expiry_time,asio::error_code & ec)
```

AST · строки 505–510

```
508 Возвращает impl_.get_service().expires_at( impl_.get_implementation(), expiry_time, ec)
```

<a id="sym-2072104"></a>

## asio::basic_deadline_timer::expires_from_now

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 517 · function

```
duration_type asio::basic_deadline_timer::expires_from_now() const
```

AST · строки 517–520

```
519 Возвращает impl_.get_service().expires_from_now(impl_.get_implementation())
```

<a id="sym-2072105"></a>

## asio::basic_deadline_timer::expires_from_now

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 544 · function

```
std::size_t asio::basic_deadline_timer::expires_from_now(const duration_type & expiry_time)
```

AST · строки 544–551

```
546 Объявляет — asio::error_code ec;
547 Объявляет — std::size_t s = impl_.get_service().expires_from_now( impl_.get_implementation(), expiry_time, ec);
549 Вызывает asio::detail::throw_error(ec, "expires_from_now")
550 Возвращает s
```

<a id="sym-2072106"></a>

## asio::basic_deadline_timer::expires_from_now

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 575 · function

```
std::size_t asio::basic_deadline_timer::expires_from_now(const duration_type & expiry_time,asio::error_code & ec)
```

AST · строки 575–580

```
578 Возвращает impl_.get_service().expires_from_now( impl_.get_implementation(), expiry_time, ec)
```

<a id="sym-2072107"></a>

## asio::basic_deadline_timer::wait

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 589 · function

```
void asio::basic_deadline_timer::wait()
```

AST · строки 589–594

```
591 Объявляет — asio::error_code ec;
592 Вызывает impl_.get_service().wait(impl_.get_implementation(), ec)
593 Вызывает asio::detail::throw_error(ec, "wait")
```

<a id="sym-2072108"></a>

## asio::basic_deadline_timer::wait

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 603 · function

```
void asio::basic_deadline_timer::wait(asio::error_code & ec)
```

AST · строки 603–606

```
605 Вызывает impl_.get_service().wait(impl_.get_implementation(), ec)
```

<a id="sym-2072109"></a>

## asio::basic_deadline_timer::async_wait

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 651 · function

```
decltype(async_initiate<WaitToken,void (asio::error_code)> (declval<initiate_async_wait> (),token)) asio::basic_deadline_timer::async_wait(WaitToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 651–659

```
657 Возвращает async_initiate<WaitToken, void (asio::error_code)>( initiate_async_wait(this), token)
```

<a id="sym-2072110"></a>

## asio::basic_deadline_timer::basic_deadline_timer

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 663 · prototype

```
asio::basic_deadline_timer::basic_deadline_timer(const basic_deadline_timer &)
```

Явное объявление · строки 663–663

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072111"></a>

## asio::basic_deadline_timer::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 664 · prototype

```
basic_deadline_timer & asio::basic_deadline_timer::operator =(const basic_deadline_timer &)
```

Явное объявление · строки 664–664

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072112"></a>

## asio::basic_deadline_timer::initiate_async_wait::initiate_async_wait

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 672 · function

```
asio::basic_deadline_timer::initiate_async_wait::initiate_async_wait(basic_deadline_timer * self)
```

AST · строки 672–675

```
673 Инициализирует — : self_(self)
674 Пустое тело функции.
```

<a id="sym-2072113"></a>

## asio::basic_deadline_timer::initiate_async_wait::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 677 · function

```
const executor_type & asio::basic_deadline_timer::initiate_async_wait::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 677–680

```
679 Возвращает self_->get_executor()
```

<a id="sym-2072114"></a>

## asio::basic_deadline_timer::initiate_async_wait::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_deadline_timer.hpp, строка 683 · function

```
void asio::basic_deadline_timer::initiate_async_wait::operator ()(WaitHandler && handler) const
```

AST с фрагментами · строки 683–693

```
687 Вызывает ASIO_WAIT_HANDLER_CHECK(WaitHandler, handler)
687 Операция — type_check
689 Объявляет — detail::non_const_lvalue<WaitHandler> handler2(handler);
690 Вызывает self_->impl_.get_service().async_wait( self_->impl_.get_implementation(), handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072115"></a>

## asio::basic_file::basic_file

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 97 · function

```
asio::basic_file::basic_file(const executor_type & ex)
```

AST · строки 97–100

```
98 Инициализирует — : impl_(0, ex)
99 Пустое тело функции.
```

<a id="sym-2072116"></a>

## asio::basic_file::basic_file

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 111 · function

```
asio::basic_file::basic_file(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 111–118

```
116 Инициализирует — : impl_(0, 0, context)
117 Пустое тело функции.
```

<a id="sym-2072117"></a>

## asio::basic_file::basic_file

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 132 · function

```
asio::basic_file::basic_file(const executor_type & ex,const char * path,file_base::flags open_flags)
```

AST · строки 132–139

```
134 Инициализирует — : impl_(0, ex)
136 Объявляет — asio::error_code ec;
137 Вызывает impl_.get_service().open(impl_.get_implementation(), path, open_flags, ec)
138 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072118"></a>

## asio::basic_file::basic_file

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 155 · function

```
asio::basic_file::basic_file(ExecutionContext & context,const char * path,file_base::flags open_flags,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 155–166

```
161 Инициализирует — : impl_(0, 0, context)
163 Объявляет — asio::error_code ec;
164 Вызывает impl_.get_service().open(impl_.get_implementation(), path, open_flags, ec)
165 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072119"></a>

## asio::basic_file::basic_file

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 180 · function

```
asio::basic_file::basic_file(const executor_type & ex,const std::string & path,file_base::flags open_flags)
```

AST · строки 180–188

```
182 Инициализирует — : impl_(0, ex)
184 Объявляет — asio::error_code ec;
185 Вызывает impl_.get_service().open(impl_.get_implementation(), path.c_str(), open_flags, ec)
187 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072120"></a>

## asio::basic_file::basic_file

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 204 · function

```
asio::basic_file::basic_file(ExecutionContext & context,const std::string & path,file_base::flags open_flags,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 204–216

```
210 Инициализирует — : impl_(0, 0, context)
212 Объявляет — asio::error_code ec;
213 Вызывает impl_.get_service().open(impl_.get_implementation(), path.c_str(), open_flags, ec)
215 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072121"></a>

## asio::basic_file::basic_file

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 229 · function

```
asio::basic_file::basic_file(const executor_type & ex,const native_handle_type & native_file)
```

AST · строки 229–236

```
230 Инициализирует — : impl_(0, ex)
232 Объявляет — asio::error_code ec;
233 Вызывает impl_.get_service().assign( impl_.get_implementation(), native_file, ec)
235 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072122"></a>

## asio::basic_file::basic_file

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 251 · function

```
asio::basic_file::basic_file(ExecutionContext & context,const native_handle_type & native_file,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 251–262

```
256 Инициализирует — : impl_(0, 0, context)
258 Объявляет — asio::error_code ec;
259 Вызывает impl_.get_service().assign( impl_.get_implementation(), native_file, ec)
261 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072123"></a>

## asio::basic_file::basic_file

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 274 · function

```
asio::basic_file::basic_file(basic_file && other)
```

AST · строки 274–277

```
275 Инициализирует — : impl_(std::move(other.impl_))
276 Пустое тело функции.
```

<a id="sym-2072124"></a>

## asio::basic_file::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 289 · function

```
basic_file & asio::basic_file::operator =(basic_file && other)
```

Границы Ctags · строки 289–293

```
291 Записывает в impl_ значение std::move(other.impl_)
292 Возвращает *this
```

<a id="sym-2072125"></a>

## asio::basic_file::basic_file

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 310 · function

```
asio::basic_file::basic_file(basic_file<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 310–317

```
315 Инициализирует — : impl_(std::move(other.impl_))
316 Пустое тело функции.
```

<a id="sym-2072126"></a>

## asio::basic_file::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 333 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_file &> asio::basic_file::operator =(basic_file<Executor1> && other)
```

AST · строки 333–338

```
335 Объявляет — basic_file tmp(std::move(other));
336 Записывает в impl_ значение std::move(tmp.impl_)
337 Возвращает *this
```

<a id="sym-2072127"></a>

## asio::basic_file::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 341 · function

```
const executor_type & asio::basic_file::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 341–344

```
343 Возвращает impl_.get_executor()
```

<a id="sym-2072128"></a>

## asio::basic_file::open

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 363 · function

```
void asio::basic_file::open(const char * path,file_base::flags open_flags)
```

AST · строки 363–368

```
365 Объявляет — asio::error_code ec;
366 Вызывает impl_.get_service().open(impl_.get_implementation(), path, open_flags, ec)
367 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072129"></a>

## asio::basic_file::open

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 392 · function

```
ASIO_SYNC_OP_VOID asio::basic_file::open(const char * path,file_base::flags open_flags,asio::error_code & ec)
```

AST · строки 392–397

```
395 Вызывает impl_.get_service().open(impl_.get_implementation(), path, open_flags, ec)
396 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072130"></a>

## asio::basic_file::open

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 416 · function

```
void asio::basic_file::open(const std::string & path,file_base::flags open_flags)
```

AST · строки 416–422

```
418 Объявляет — asio::error_code ec;
419 Вызывает impl_.get_service().open(impl_.get_implementation(), path.c_str(), open_flags, ec)
421 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072131"></a>

## asio::basic_file::open

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 446 · function

```
ASIO_SYNC_OP_VOID asio::basic_file::open(const std::string & path,file_base::flags open_flags,asio::error_code & ec)
```

AST · строки 446–452

```
449 Вызывает impl_.get_service().open(impl_.get_implementation(), path.c_str(), open_flags, ec)
451 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072132"></a>

## asio::basic_file::assign

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 462 · function

```
void asio::basic_file::assign(const native_handle_type & native_file)
```

AST · строки 462–468

```
464 Объявляет — asio::error_code ec;
465 Вызывает impl_.get_service().assign( impl_.get_implementation(), native_file, ec)
467 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072133"></a>

## asio::basic_file::assign

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 478 · function

```
ASIO_SYNC_OP_VOID asio::basic_file::assign(const native_handle_type & native_file,asio::error_code & ec)
```

AST · строки 478–484

```
481 Вызывает impl_.get_service().assign( impl_.get_implementation(), native_file, ec)
483 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072134"></a>

## asio::basic_file::is_open

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 487 · function

```
bool asio::basic_file::is_open() const
```

AST · строки 487–490

```
489 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-2072135"></a>

## asio::basic_file::close

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 501 · function

```
void asio::basic_file::close()
```

AST · строки 501–506

```
503 Объявляет — asio::error_code ec;
504 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
505 Вызывает asio::detail::throw_error(ec, "close")
```

<a id="sym-2072136"></a>

## asio::basic_file::close

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 529 · function

```
ASIO_SYNC_OP_VOID asio::basic_file::close(asio::error_code & ec)
```

AST · строки 529–533

```
531 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
532 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072137"></a>

## asio::basic_file::release

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 554 · function

```
native_handle_type asio::basic_file::release()
```

AST · строки 554–561

```
556 Объявляет — asio::error_code ec;
557 Объявляет — native_handle_type s = impl_.get_service().release( impl_.get_implementation(), ec);
559 Вызывает asio::detail::throw_error(ec, "release")
560 Возвращает s
```

<a id="sym-2072138"></a>

## asio::basic_file::release

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 582 · function

```
native_handle_type asio::basic_file::release(asio::error_code & ec)
```

AST · строки 582–585

```
584 Возвращает impl_.get_service().release(impl_.get_implementation(), ec)
```

<a id="sym-2072139"></a>

## asio::basic_file::native_handle

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 593 · function

```
native_handle_type asio::basic_file::native_handle()
```

AST · строки 593–596

```
595 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-2072140"></a>

## asio::basic_file::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 633 · function

```
void asio::basic_file::cancel()
```

AST · строки 633–638

```
635 Объявляет — asio::error_code ec;
636 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
637 Вызывает asio::detail::throw_error(ec, "cancel")
```

<a id="sym-2072141"></a>

## asio::basic_file::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 675 · function

```
ASIO_SYNC_OP_VOID asio::basic_file::cancel(asio::error_code & ec)
```

AST · строки 675–679

```
677 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
678 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072142"></a>

## asio::basic_file::size

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 687 · function

```
uint64_t asio::basic_file::size() const
```

AST · строки 687–693

```
689 Объявляет — asio::error_code ec;
690 Объявляет — uint64_t s = impl_.get_service().size(impl_.get_implementation(), ec);
691 Вызывает asio::detail::throw_error(ec, "size")
692 Возвращает s
```

<a id="sym-2072143"></a>

## asio::basic_file::size

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 701 · function

```
uint64_t asio::basic_file::size(asio::error_code & ec) const
```

AST · строки 701–704

```
703 Возвращает impl_.get_service().size(impl_.get_implementation(), ec)
```

<a id="sym-2072144"></a>

## asio::basic_file::resize

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 717 · function

```
void asio::basic_file::resize(uint64_t n)
```

AST · строки 717–722

```
719 Объявляет — asio::error_code ec;
720 Вызывает impl_.get_service().resize(impl_.get_implementation(), n, ec)
721 Вызывает asio::detail::throw_error(ec, "resize")
```

<a id="sym-2072145"></a>

## asio::basic_file::resize

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 735 · function

```
ASIO_SYNC_OP_VOID asio::basic_file::resize(uint64_t n,asio::error_code & ec)
```

AST · строки 735–739

```
737 Вызывает impl_.get_service().resize(impl_.get_implementation(), n, ec)
738 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072146"></a>

## asio::basic_file::sync_all

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 748 · function

```
void asio::basic_file::sync_all()
```

AST · строки 748–753

```
750 Объявляет — asio::error_code ec;
751 Вызывает impl_.get_service().sync_all(impl_.get_implementation(), ec)
752 Вызывает asio::detail::throw_error(ec, "sync_all")
```

<a id="sym-2072147"></a>

## asio::basic_file::sync_all

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 762 · function

```
ASIO_SYNC_OP_VOID asio::basic_file::sync_all(asio::error_code & ec)
```

AST · строки 762–766

```
764 Вызывает impl_.get_service().sync_all(impl_.get_implementation(), ec)
765 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072148"></a>

## asio::basic_file::sync_data

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 775 · function

```
void asio::basic_file::sync_data()
```

AST · строки 775–780

```
777 Объявляет — asio::error_code ec;
778 Вызывает impl_.get_service().sync_data(impl_.get_implementation(), ec)
779 Вызывает asio::detail::throw_error(ec, "sync_data")
```

<a id="sym-2072149"></a>

## asio::basic_file::sync_data

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 789 · function

```
ASIO_SYNC_OP_VOID asio::basic_file::sync_data(asio::error_code & ec)
```

AST · строки 789–793

```
791 Вызывает impl_.get_service().sync_data(impl_.get_implementation(), ec)
792 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072150"></a>

## asio::basic_file::~basic_file

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 801 · function

```
asio::basic_file::~basic_file()
```

AST · строки 801–803

```
802 Пустое тело функции.
```

<a id="sym-2072151"></a>

## asio::basic_file::basic_file

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 813 · prototype

```
asio::basic_file::basic_file(const basic_file &)
```

Явное объявление · строки 813–813

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072152"></a>

## asio::basic_file::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_file.hpp, строка 814 · prototype

```
basic_file & asio::basic_file::operator =(const basic_file &)
```

Явное объявление · строки 814–814

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072153"></a>

## asio::detail::service_has_move::asio_service_has_move_eval

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 36 · prototype

```
decltype(t->move_construct (* u,* u),char ()) asio::detail::service_has_move::asio_service_has_move_eval(T * t,U * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-2072154"></a>

## asio::detail::service_has_move::asio_service_has_move_eval

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 38 · prototype

```
char (&)[2] asio::detail::service_has_move::asio_service_has_move_eval(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2072155"></a>

## asio::basic_io_object::get_io_context

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 78 · function

```
asio::io_context & asio::basic_io_object::get_io_context()
```

Возвращает результат service_.get_io_context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–81

```
80 Возвращает service_.get_io_context()
```

<a id="sym-2072156"></a>

## asio::basic_io_object::get_io_service

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 92 · function

```
asio::io_context & asio::basic_io_object::get_io_service()
```

Возвращает результат service_.get_io_context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92–95

```
94 Возвращает service_.get_io_context()
```

<a id="sym-2072157"></a>

## asio::basic_io_object::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 102 · function

```
executor_type asio::basic_io_object::get_executor()
```

AST · строки 102–105

```
104 Возвращает service_.get_io_context().get_executor()
```

<a id="sym-2072158"></a>

## asio::basic_io_object::basic_io_object

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 113 · function

```
asio::basic_io_object::basic_io_object(asio::io_context & io_context)
```

AST · строки 113–117

```
114 Инициализирует — : service_(asio::use_service<IoObjectService>(io_context))
116 Вызывает service_.construct(implementation_)
```

<a id="sym-2072159"></a>

## asio::basic_io_object::basic_io_object

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 128 · prototype

```
asio::basic_io_object::basic_io_object(basic_io_object && other)
```

[Разбор связанной реализации](symbols-2073.md#sym-2072173)

Комментарий исходника

```
Performs:
@code get_service().move_construct(
    get_implementation(), other.get_implementation()); @endcode

@note Available only for services that support movability,
```

<a id="sym-2072160"></a>

## asio::basic_io_object::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 138 · prototype

```
basic_io_object & asio::basic_io_object::operator =(basic_io_object && other)
```

[Разбор связанной реализации](symbols-2073.md#sym-2072176)

Комментарий исходника

```
Performs:
@code get_service().move_assign(get_implementation(),
    other.get_service(), other.get_implementation()); @endcode

@note Available only for services that support movability,
```

<a id="sym-2072161"></a>

## asio::basic_io_object::basic_io_object

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 142 · prototype

```
asio::basic_io_object::basic_io_object(IoObjectService1 & other_service,typename IoObjectService1::implementation_type & other_implementation)
```

[Разбор связанной реализации](symbols-2073.md#sym-2072174)

Комментарий исходника

```
Perform a converting move-construction of a basic_io_object.
```

<a id="sym-2072162"></a>

## asio::basic_io_object::~basic_io_object

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 151 · function

```
asio::basic_io_object::~basic_io_object()
```

Передаёт управление service_.destroy с аргументами implementation_. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает service_.destroy(implementation_)
```

<a id="sym-2072163"></a>

## asio::basic_io_object::get_service

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 157 · function

```
service_type & asio::basic_io_object::get_service()
```

Границы Ctags · строки 157–160

```
159 Возвращает service_
```

<a id="sym-2072164"></a>

## asio::basic_io_object::get_service

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 163 · function

```
const service_type & asio::basic_io_object::get_service() const
```

Границы Ctags · строки 163–166

```
165 Возвращает service_
```

<a id="sym-2072165"></a>

## asio::basic_io_object::get_implementation

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 169 · function

```
implementation_type & asio::basic_io_object::get_implementation()
```

Границы Ctags · строки 169–172

```
171 Возвращает implementation_
```

<a id="sym-2072166"></a>

## asio::basic_io_object::get_implementation

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 175 · function

```
const implementation_type & asio::basic_io_object::get_implementation() const
```

Границы Ctags · строки 175–178

```
177 Возвращает implementation_
```

<a id="sym-2072167"></a>

## asio::basic_io_object::basic_io_object

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 181 · prototype

```
asio::basic_io_object::basic_io_object(const basic_io_object &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2072168"></a>

## asio::basic_io_object::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 182 · prototype

```
basic_io_object & asio::basic_io_object::operator =(const basic_io_object &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2072169"></a>

## asio::basic_io_object::get_io_context

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 200 · function

```
asio::io_context & asio::basic_io_object::get_io_context()
```

Возвращает результат service_->get_io_context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 200–203

```
202 Возвращает service_->get_io_context()
```

<a id="sym-2072170"></a>

## asio::basic_io_object::get_io_service

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 205 · function

```
asio::io_context & asio::basic_io_object::get_io_service()
```

Возвращает результат service_->get_io_context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205–208

```
207 Возвращает service_->get_io_context()
```

<a id="sym-2072171"></a>

## asio::basic_io_object::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 213 · function

```
executor_type asio::basic_io_object::get_executor()
```

AST · строки 213–216

```
215 Возвращает service_->get_io_context().get_executor()
```

<a id="sym-2072172"></a>

## asio::basic_io_object::basic_io_object

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 219 · function

```
asio::basic_io_object::basic_io_object(asio::io_context & io_context)
```

AST · строки 219–223

```
220 Инициализирует — : service_(&asio::use_service<IoObjectService>(io_context))
222 Вызывает service_->construct(implementation_)
```

<a id="sym-2072173"></a>

## asio::basic_io_object::basic_io_object

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 225 · function

```
asio::basic_io_object::basic_io_object(basic_io_object && other)
```

AST · строки 225–229

```
226 Инициализирует — : service_(&other.get_service())
228 Вызывает service_->move_construct(implementation_, other.implementation_)
```

<a id="sym-2072174"></a>

## asio::basic_io_object::basic_io_object

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 232 · function

```
asio::basic_io_object::basic_io_object(IoObjectService1 & other_service,typename IoObjectService1::implementation_type & other_implementation)
```

AST · строки 232–239

```
234 Инициализирует — : service_(&asio::use_service<IoObjectService>( other_service.get_io_context()))
237 Вызывает service_->converting_move_construct(implementation_, other_service, other_implementation)
```

<a id="sym-2072175"></a>

## asio::basic_io_object::~basic_io_object

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 241 · function

```
asio::basic_io_object::~basic_io_object()
```

Передаёт управление service_->destroy с аргументами implementation_. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает service_->destroy(implementation_)
```

<a id="sym-2072176"></a>

## asio::basic_io_object::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 246 · function

```
basic_io_object & asio::basic_io_object::operator =(basic_io_object && other)
```

Границы Ctags · строки 246–252

```
248 Вызывает service_->move_assign(implementation_, *other.service_, other.implementation_)
250 Записывает в service_ значение other.service_
251 Возвращает *this
```

<a id="sym-2072177"></a>

## asio::basic_io_object::get_service

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 254 · function

```
service_type & asio::basic_io_object::get_service()
```

Границы Ctags · строки 254–257

```
256 Возвращает *service_
```

<a id="sym-2072178"></a>

## asio::basic_io_object::get_service

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 259 · function

```
const service_type & asio::basic_io_object::get_service() const
```

Границы Ctags · строки 259–262

```
261 Возвращает *service_
```

<a id="sym-2072179"></a>

## asio::basic_io_object::get_implementation

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 264 · function

```
implementation_type & asio::basic_io_object::get_implementation()
```

Границы Ctags · строки 264–267

```
266 Возвращает implementation_
```

<a id="sym-2072180"></a>

## asio::basic_io_object::get_implementation

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 269 · function

```
const implementation_type & asio::basic_io_object::get_implementation() const
```

Границы Ctags · строки 269–272

```
271 Возвращает implementation_
```

<a id="sym-2072181"></a>

## asio::basic_io_object::basic_io_object

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 275 · prototype

```
asio::basic_io_object::basic_io_object(const basic_io_object &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2072182"></a>

## asio::basic_io_object::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_io_object.hpp, строка 276 · prototype

```
void asio::basic_io_object::operator =(const basic_io_object &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2072183"></a>

## asio::basic_random_access_file::basic_random_access_file

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 94 · function

```
asio::basic_random_access_file::basic_random_access_file(const executor_type & ex)
```

AST · строки 94–97

```
95 Инициализирует — : basic_file<Executor>(ex)
96 Пустое тело функции.
```

<a id="sym-2072184"></a>

## asio::basic_random_access_file::basic_random_access_file

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 109 · function

```
asio::basic_random_access_file::basic_random_access_file(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 109–116

```
114 Инициализирует — : basic_file<Executor>(context)
115 Пустое тело функции.
```

<a id="sym-2072185"></a>

## asio::basic_random_access_file::basic_random_access_file

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 132 · function

```
asio::basic_random_access_file::basic_random_access_file(const executor_type & ex,const char * path,file_base::flags open_flags)
```

AST · строки 132–136

```
134 Инициализирует — : basic_file<Executor>(ex, path, open_flags)
135 Пустое тело функции.
```

<a id="sym-2072186"></a>

## asio::basic_random_access_file::basic_random_access_file

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 154 · function

```
asio::basic_random_access_file::basic_random_access_file(ExecutionContext & context,const char * path,file_base::flags open_flags,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 154–162

```
160 Инициализирует — : basic_file<Executor>(context, path, open_flags)
161 Пустое тело функции.
```

<a id="sym-2072187"></a>

## asio::basic_random_access_file::basic_random_access_file

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 178 · function

```
asio::basic_random_access_file::basic_random_access_file(const executor_type & ex,const std::string & path,file_base::flags open_flags)
```

AST · строки 178–182

```
180 Инициализирует — : basic_file<Executor>(ex, path, open_flags)
181 Пустое тело функции.
```

<a id="sym-2072188"></a>

## asio::basic_random_access_file::basic_random_access_file

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 200 · function

```
asio::basic_random_access_file::basic_random_access_file(ExecutionContext & context,const std::string & path,file_base::flags open_flags,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 200–208

```
206 Инициализирует — : basic_file<Executor>(context, path, open_flags)
207 Пустое тело функции.
```

<a id="sym-2072189"></a>

## asio::basic_random_access_file::basic_random_access_file

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 222 · function

```
asio::basic_random_access_file::basic_random_access_file(const executor_type & ex,const native_handle_type & native_file)
```

AST · строки 222–226

```
224 Инициализирует — : basic_file<Executor>(ex, native_file)
225 Пустое тело функции.
```

<a id="sym-2072190"></a>

## asio::basic_random_access_file::basic_random_access_file

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 242 · function

```
asio::basic_random_access_file::basic_random_access_file(ExecutionContext & context,const native_handle_type & native_file,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 242–250

```
248 Инициализирует — : basic_file<Executor>(context, native_file)
249 Пустое тело функции.
```

<a id="sym-2072191"></a>

## asio::basic_random_access_file::basic_random_access_file

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 263 · function

```
asio::basic_random_access_file::basic_random_access_file(basic_random_access_file && other)
```

AST · строки 263–266

```
264 Инициализирует — : basic_file<Executor>(std::move(other))
265 Пустое тело функции.
```

<a id="sym-2072192"></a>

## asio::basic_random_access_file::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 280 · function

```
basic_random_access_file & asio::basic_random_access_file::operator =(basic_random_access_file && other)
```

Границы Ctags · строки 280–284

```
282 Вызывает basic_file<Executor>::operator=(std::move(other))
283 Возвращает *this
```

<a id="sym-2072193"></a>

## asio::basic_random_access_file::basic_random_access_file

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 299 · function

```
asio::basic_random_access_file::basic_random_access_file(basic_random_access_file<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 299–306

```
304 Инициализирует — : basic_file<Executor>(std::move(other))
305 Пустое тело функции.
```

<a id="sym-2072194"></a>

## asio::basic_random_access_file::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 325 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_random_access_file &> asio::basic_random_access_file::operator =(basic_random_access_file<Executor1> && other)
```

AST · строки 325–329

```
327 Вызывает basic_file<Executor>::operator=(std::move(other))
328 Возвращает *this
```

<a id="sym-2072195"></a>

## asio::basic_random_access_file::~basic_random_access_file

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 336 · function

```
asio::basic_random_access_file::~basic_random_access_file()
```

AST · строки 336–338

```
337 Пустое тело функции.
```

<a id="sym-2072196"></a>

## asio::basic_random_access_file::write_some_at

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 369 · function

```
std::size_t asio::basic_random_access_file::write_some_at(uint64_t offset,const ConstBufferSequence & buffers)
```

AST · строки 369–377

```
372 Объявляет — asio::error_code ec;
373 Объявляет — std::size_t s = this->impl_.get_service().write_some_at( this->impl_.get_implementation(), offset, buffers, ec);
375 Вызывает asio::detail::throw_error(ec, "write_some_at")
376 Возвращает s
```

<a id="sym-2072197"></a>

## asio::basic_random_access_file::write_some_at

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 398 · function

```
std::size_t asio::basic_random_access_file::write_some_at(uint64_t offset,const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 398–403

```
401 Возвращает this->impl_.get_service().write_some_at( this->impl_.get_implementation(), offset, buffers, ec)
```

<a id="sym-2072198"></a>

## asio::basic_random_access_file::async_write_some_at

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 461 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_write_some_at> (),token,offset,buffers)) asio::basic_random_access_file::async_write_some_at(uint64_t offset,const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 461–471

```
468 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_write_some_at(this), token, offset, buffers)
```

<a id="sym-2072199"></a>

## asio::basic_random_access_file::read_some_at

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 503 · function

```
std::size_t asio::basic_random_access_file::read_some_at(uint64_t offset,const MutableBufferSequence & buffers)
```

AST · строки 503–511

```
506 Объявляет — asio::error_code ec;
507 Объявляет — std::size_t s = this->impl_.get_service().read_some_at( this->impl_.get_implementation(), offset, buffers, ec);
509 Вызывает asio::detail::throw_error(ec, "read_some_at")
510 Возвращает s
```

<a id="sym-2072200"></a>

## asio::basic_random_access_file::read_some_at

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 533 · function

```
std::size_t asio::basic_random_access_file::read_some_at(uint64_t offset,const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 533–538

```
536 Возвращает this->impl_.get_service().read_some_at( this->impl_.get_implementation(), offset, buffers, ec)
```

<a id="sym-2072201"></a>

## asio::basic_random_access_file::async_read_some_at

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 597 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_read_some_at> (),token,offset,buffers)) asio::basic_random_access_file::async_read_some_at(uint64_t offset,const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 597–607

```
604 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_read_some_at(this), token, offset, buffers)
```

<a id="sym-2072202"></a>

## asio::basic_random_access_file::basic_random_access_file

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 611 · prototype

```
asio::basic_random_access_file::basic_random_access_file(const basic_random_access_file &)
```

Явное объявление · строки 611–611

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072203"></a>

## asio::basic_random_access_file::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 612 · prototype

```
basic_random_access_file & asio::basic_random_access_file::operator =(const basic_random_access_file &)
```

Явное объявление · строки 612–612

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072204"></a>

## asio::basic_random_access_file::initiate_async_write_some_at::initiate_async_write_some_at

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 620 · function

```
asio::basic_random_access_file::initiate_async_write_some_at::initiate_async_write_some_at(basic_random_access_file * self)
```

AST · строки 620–623

```
621 Инициализирует — : self_(self)
622 Пустое тело функции.
```

<a id="sym-2072205"></a>

## asio::basic_random_access_file::initiate_async_write_some_at::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 625 · function

```
const executor_type & asio::basic_random_access_file::initiate_async_write_some_at::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 625–628

```
627 Возвращает self_->get_executor()
```

<a id="sym-2072206"></a>

## asio::basic_random_access_file::initiate_async_write_some_at::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 631 · function

```
void asio::basic_random_access_file::initiate_async_write_some_at::operator ()(WriteHandler && handler,uint64_t offset,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 631–642

```
636 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
636 Операция — type_check
638 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
639 Вызывает self_->impl_.get_service().async_write_some_at( self_->impl_.get_implementation(), offset, buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072207"></a>

## asio::basic_random_access_file::initiate_async_read_some_at::initiate_async_read_some_at

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 653 · function

```
asio::basic_random_access_file::initiate_async_read_some_at::initiate_async_read_some_at(basic_random_access_file * self)
```

AST · строки 653–656

```
654 Инициализирует — : self_(self)
655 Пустое тело функции.
```

<a id="sym-2072208"></a>

## asio::basic_random_access_file::initiate_async_read_some_at::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 658 · function

```
const executor_type & asio::basic_random_access_file::initiate_async_read_some_at::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 658–661

```
660 Возвращает self_->get_executor()
```

<a id="sym-2072209"></a>

## asio::basic_random_access_file::initiate_async_read_some_at::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_random_access_file.hpp, строка 664 · function

```
void asio::basic_random_access_file::initiate_async_read_some_at::operator ()(ReadHandler && handler,uint64_t offset,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 664–675

```
669 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
669 Операция — type_check
671 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
672 Вызывает self_->impl_.get_service().async_read_some_at( self_->impl_.get_implementation(), offset, buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072210"></a>

## asio::basic_raw_socket::basic_raw_socket

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 100 · function

```
asio::basic_raw_socket::basic_raw_socket(const executor_type & ex)
```

AST · строки 100–103

```
101 Инициализирует — : basic_socket<Protocol, Executor>(ex)
102 Пустое тело функции.
```

<a id="sym-2072211"></a>

## asio::basic_raw_socket::basic_raw_socket

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 115 · function

```
asio::basic_raw_socket::basic_raw_socket(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 115–121

```
119 Инициализирует — : basic_socket<Protocol, Executor>(context)
120 Пустое тело функции.
```

<a id="sym-2072212"></a>

## asio::basic_raw_socket::basic_raw_socket

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 134 · function

```
asio::basic_raw_socket::basic_raw_socket(const executor_type & ex,const protocol_type & protocol)
```

AST · строки 134–137

```
135 Инициализирует — : basic_socket<Protocol, Executor>(ex, protocol)
136 Пустое тело функции.
```

<a id="sym-2072213"></a>

## asio::basic_raw_socket::basic_raw_socket

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 152 · function

```
asio::basic_raw_socket::basic_raw_socket(ExecutionContext & context,const protocol_type & protocol,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 152–159

```
157 Инициализирует — : basic_socket<Protocol, Executor>(context, protocol)
158 Пустое тело функции.
```

<a id="sym-2072214"></a>

## asio::basic_raw_socket::basic_raw_socket

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 176 · function

```
asio::basic_raw_socket::basic_raw_socket(const executor_type & ex,const endpoint_type & endpoint)
```

AST · строки 176–179

```
177 Инициализирует — : basic_socket<Protocol, Executor>(ex, endpoint)
178 Пустое тело функции.
```

<a id="sym-2072215"></a>

## asio::basic_raw_socket::basic_raw_socket

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 198 · function

```
asio::basic_raw_socket::basic_raw_socket(ExecutionContext & context,const endpoint_type & endpoint,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 198–204

```
202 Инициализирует — : basic_socket<Protocol, Executor>(context, endpoint)
203 Пустое тело функции.
```

<a id="sym-2072216"></a>

## asio::basic_raw_socket::basic_raw_socket

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 220 · function

```
asio::basic_raw_socket::basic_raw_socket(const executor_type & ex,const protocol_type & protocol,const native_handle_type & native_socket)
```

AST · строки 220–224

```
222 Инициализирует — : basic_socket<Protocol, Executor>(ex, protocol, native_socket)
223 Пустое тело функции.
```

<a id="sym-2072217"></a>

## asio::basic_raw_socket::basic_raw_socket

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 242 · function

```
asio::basic_raw_socket::basic_raw_socket(ExecutionContext & context,const protocol_type & protocol,const native_handle_type & native_socket,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 242–249

```
247 Инициализирует — : basic_socket<Protocol, Executor>(context, protocol, native_socket)
248 Пустое тело функции.
```

<a id="sym-2072218"></a>

## asio::basic_raw_socket::basic_raw_socket

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 262 · function

```
asio::basic_raw_socket::basic_raw_socket(basic_raw_socket && other)
```

AST · строки 262–265

```
263 Инициализирует — : basic_socket<Protocol, Executor>(std::move(other))
264 Пустое тело функции.
```

<a id="sym-2072219"></a>

## asio::basic_raw_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 278 · function

```
basic_raw_socket & asio::basic_raw_socket::operator =(basic_raw_socket && other)
```

Границы Ctags · строки 278–282

```
280 Вызывает basic_socket<Protocol, Executor>::operator=(std::move(other))
281 Возвращает *this
```

<a id="sym-2072220"></a>

## asio::basic_raw_socket::basic_raw_socket

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 297 · function

```
asio::basic_raw_socket::basic_raw_socket(basic_raw_socket<Protocol1,Executor1> && other,constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 297–304

```
302 Инициализирует — : basic_socket<Protocol, Executor>(std::move(other))
303 Пустое тело функции.
```

<a id="sym-2072221"></a>

## asio::basic_raw_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 322 · function

```
constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value,basic_raw_socket &> asio::basic_raw_socket::operator =(basic_raw_socket<Protocol1,Executor1> && other)
```

AST · строки 322–326

```
324 Вызывает basic_socket<Protocol, Executor>::operator=(std::move(other))
325 Возвращает *this
```

<a id="sym-2072222"></a>

## asio::basic_raw_socket::~basic_raw_socket

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 333 · function

```
asio::basic_raw_socket::~basic_raw_socket()
```

AST · строки 333–335

```
334 Пустое тело функции.
```

<a id="sym-2072223"></a>

## asio::basic_raw_socket::send

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 359 · function

```
std::size_t asio::basic_raw_socket::send(const ConstBufferSequence & buffers)
```

AST · строки 359–366

```
361 Объявляет — asio::error_code ec;
362 Объявляет — std::size_t s = this->impl_.get_service().send( this->impl_.get_implementation(), buffers, 0, ec);
364 Вызывает asio::detail::throw_error(ec, "send")
365 Возвращает s
```

<a id="sym-2072224"></a>

## asio::basic_raw_socket::send

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 385 · function

```
std::size_t asio::basic_raw_socket::send(const ConstBufferSequence & buffers,socket_base::message_flags flags)
```

AST · строки 385–393

```
388 Объявляет — asio::error_code ec;
389 Объявляет — std::size_t s = this->impl_.get_service().send( this->impl_.get_implementation(), buffers, flags, ec);
391 Вызывает asio::detail::throw_error(ec, "send")
392 Возвращает s
```

<a id="sym-2072225"></a>

## asio::basic_raw_socket::send

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 412 · function

```
std::size_t asio::basic_raw_socket::send(const ConstBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 412–417

```
415 Возвращает this->impl_.get_service().send( this->impl_.get_implementation(), buffers, flags, ec)
```

<a id="sym-2072226"></a>

## asio::basic_raw_socket::async_send

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 473 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_send> (),token,buffers,socket_base::message_flags (0))) asio::basic_raw_socket::async_send(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 473–485

```
481 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_send(this), token, buffers, socket_base::message_flags(0))
```

<a id="sym-2072227"></a>

## asio::basic_raw_socket::async_send

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 534 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_send> (),token,buffers,flags)) asio::basic_raw_socket::async_send(const ConstBufferSequence & buffers,socket_base::message_flags flags,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 534–545

```
542 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_send(this), token, buffers, flags)
```

<a id="sym-2072228"></a>

## asio::basic_raw_socket::send_to

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 573 · function

```
std::size_t asio::basic_raw_socket::send_to(const ConstBufferSequence & buffers,const endpoint_type & destination)
```

AST · строки 573–581

```
576 Объявляет — asio::error_code ec;
577 Объявляет — std::size_t s = this->impl_.get_service().send_to( this->impl_.get_implementation(), buffers, destination, 0, ec);
579 Вызывает asio::detail::throw_error(ec, "send_to")
580 Возвращает s
```

<a id="sym-2072229"></a>

## asio::basic_raw_socket::send_to

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 600 · function

```
std::size_t asio::basic_raw_socket::send_to(const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags)
```

AST · строки 600–608

```
603 Объявляет — asio::error_code ec;
604 Объявляет — std::size_t s = this->impl_.get_service().send_to( this->impl_.get_implementation(), buffers, destination, flags, ec);
606 Вызывает asio::detail::throw_error(ec, "send_to")
607 Возвращает s
```

<a id="sym-2072230"></a>

## asio::basic_raw_socket::send_to

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 627 · function

```
std::size_t asio::basic_raw_socket::send_to(const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 627–633

```
631 Возвращает this->impl_.get_service().send_to(this->impl_.get_implementation(), buffers, destination, flags, ec)
```

<a id="sym-2072231"></a>

## asio::basic_raw_socket::async_send_to

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 691 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_send_to> (),token,buffers,destination,socket_base::message_flags (0))) asio::basic_raw_socket::async_send_to(const ConstBufferSequence & buffers,const endpoint_type & destination,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 691–704

```
700 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_send_to(this), token, buffers, destination, socket_base::message_flags(0))
```

<a id="sym-2072232"></a>

## asio::basic_raw_socket::async_send_to

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 752 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_send_to> (),token,buffers,destination,flags)) asio::basic_raw_socket::async_send_to(const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 752–765

```
761 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_send_to(this), token, buffers, destination, flags)
```

<a id="sym-2072233"></a>

## asio::basic_raw_socket::receive

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 792 · function

```
std::size_t asio::basic_raw_socket::receive(const MutableBufferSequence & buffers)
```

AST · строки 792–799

```
794 Объявляет — asio::error_code ec;
795 Объявляет — std::size_t s = this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, 0, ec);
797 Вызывает asio::detail::throw_error(ec, "receive")
798 Возвращает s
```

<a id="sym-2072234"></a>

## asio::basic_raw_socket::receive

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 820 · function

```
std::size_t asio::basic_raw_socket::receive(const MutableBufferSequence & buffers,socket_base::message_flags flags)
```

AST · строки 820–828

```
823 Объявляет — asio::error_code ec;
824 Объявляет — std::size_t s = this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, flags, ec);
826 Вызывает asio::detail::throw_error(ec, "receive")
827 Возвращает s
```

<a id="sym-2072235"></a>

## asio::basic_raw_socket::receive

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 849 · function

```
std::size_t asio::basic_raw_socket::receive(const MutableBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 849–854

```
852 Возвращает this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, flags, ec)
```

<a id="sym-2072236"></a>

## asio::basic_raw_socket::async_receive

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 911 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_receive> (),token,buffers,socket_base::message_flags (0))) asio::basic_raw_socket::async_receive(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 911–923

```
919 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_receive(this), token, buffers, socket_base::message_flags(0))
```

<a id="sym-2072237"></a>

## asio::basic_raw_socket::async_receive

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 973 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_receive> (),token,buffers,flags)) asio::basic_raw_socket::async_receive(const MutableBufferSequence & buffers,socket_base::message_flags flags,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 973–984

```
981 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_receive(this), token, buffers, flags)
```

<a id="sym-2072238"></a>

## asio::basic_raw_socket::receive_from

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1013 · function

```
std::size_t asio::basic_raw_socket::receive_from(const MutableBufferSequence & buffers,endpoint_type & sender_endpoint)
```

AST · строки 1013–1021

```
1016 Объявляет — asio::error_code ec;
1017 Объявляет — std::size_t s = this->impl_.get_service().receive_from( this->impl_.get_implementation(), buffers, sender_endpoint, 0, ec);
1019 Вызывает asio::detail::throw_error(ec, "receive_from")
1020 Возвращает s
```

<a id="sym-2072239"></a>

## asio::basic_raw_socket::receive_from

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1040 · function

```
std::size_t asio::basic_raw_socket::receive_from(const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags)
```

AST · строки 1040–1048

```
1043 Объявляет — asio::error_code ec;
1044 Объявляет — std::size_t s = this->impl_.get_service().receive_from( this->impl_.get_implementation(), buffers, sender_endpoint, flags, ec);
1046 Вызывает asio::detail::throw_error(ec, "receive_from")
1047 Возвращает s
```

<a id="sym-2072240"></a>

## asio::basic_raw_socket::receive_from

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1067 · function

```
std::size_t asio::basic_raw_socket::receive_from(const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 1067–1073

```
1071 Возвращает this->impl_.get_service().receive_from( this->impl_.get_implementation(), buffers, sender_endpoint, flags, ec)
```

<a id="sym-2072241"></a>

## asio::basic_raw_socket::async_receive_from

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1130 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_receive_from> (),token,buffers,& sender_endpoint,socket_base::message_flags (0))) asio::basic_raw_socket::async_receive_from(const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1130–1144

```
1140 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_receive_from(this), token, buffers, &sender_endpoint, socket_base::message_flags(0))
```

<a id="sym-2072242"></a>

## asio::basic_raw_socket::async_receive_from

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1195 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_receive_from> (),token,buffers,& sender_endpoint,flags)) asio::basic_raw_socket::async_receive_from(const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1195–1208

```
1204 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_receive_from(this), token, buffers, &sender_endpoint, flags)
```

<a id="sym-2072243"></a>

## asio::basic_raw_socket::basic_raw_socket

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1212 · prototype

```
asio::basic_raw_socket::basic_raw_socket(const basic_raw_socket &)
```

Явное объявление · строки 1212–1212

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072244"></a>

## asio::basic_raw_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1213 · prototype

```
basic_raw_socket & asio::basic_raw_socket::operator =(const basic_raw_socket &)
```

Явное объявление · строки 1213–1213

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072245"></a>

## asio::basic_raw_socket::initiate_async_send::initiate_async_send

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1220 · function

```
asio::basic_raw_socket::initiate_async_send::initiate_async_send(basic_raw_socket * self)
```

AST · строки 1220–1223

```
1221 Инициализирует — : self_(self)
1222 Пустое тело функции.
```

<a id="sym-2072246"></a>

## asio::basic_raw_socket::initiate_async_send::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1225 · function

```
const executor_type & asio::basic_raw_socket::initiate_async_send::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1225–1228

```
1227 Возвращает self_->get_executor()
```

<a id="sym-2072247"></a>

## asio::basic_raw_socket::initiate_async_send::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1231 · function

```
void asio::basic_raw_socket::initiate_async_send::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers,socket_base::message_flags flags) const
```

AST с фрагментами · строки 1231–1243

```
1237 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
1237 Операция — type_check
1239 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
1240 Вызывает self_->impl_.get_service().async_send( self_->impl_.get_implementation(), buffers, flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072248"></a>

## asio::basic_raw_socket::initiate_async_send_to::initiate_async_send_to

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1254 · function

```
asio::basic_raw_socket::initiate_async_send_to::initiate_async_send_to(basic_raw_socket * self)
```

AST · строки 1254–1257

```
1255 Инициализирует — : self_(self)
1256 Пустое тело функции.
```

<a id="sym-2072249"></a>

## asio::basic_raw_socket::initiate_async_send_to::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1259 · function

```
const executor_type & asio::basic_raw_socket::initiate_async_send_to::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1259–1262

```
1261 Возвращает self_->get_executor()
```

<a id="sym-2072250"></a>

## asio::basic_raw_socket::initiate_async_send_to::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1265 · function

```
void asio::basic_raw_socket::initiate_async_send_to::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags) const
```

AST с фрагментами · строки 1265–1277

```
1271 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
1271 Операция — type_check
1273 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
1274 Вызывает self_->impl_.get_service().async_send_to( self_->impl_.get_implementation(), buffers, destination, flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072251"></a>

## asio::basic_raw_socket::initiate_async_receive::initiate_async_receive

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1288 · function

```
asio::basic_raw_socket::initiate_async_receive::initiate_async_receive(basic_raw_socket * self)
```

AST · строки 1288–1291

```
1289 Инициализирует — : self_(self)
1290 Пустое тело функции.
```

<a id="sym-2072252"></a>

## asio::basic_raw_socket::initiate_async_receive::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1293 · function

```
const executor_type & asio::basic_raw_socket::initiate_async_receive::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1293–1296

```
1295 Возвращает self_->get_executor()
```

<a id="sym-2072253"></a>

## asio::basic_raw_socket::initiate_async_receive::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1299 · function

```
void asio::basic_raw_socket::initiate_async_receive::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers,socket_base::message_flags flags) const
```

AST с фрагментами · строки 1299–1311

```
1305 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1305 Операция — type_check
1307 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
1308 Вызывает self_->impl_.get_service().async_receive( self_->impl_.get_implementation(), buffers, flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072254"></a>

## asio::basic_raw_socket::initiate_async_receive_from::initiate_async_receive_from

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1322 · function

```
asio::basic_raw_socket::initiate_async_receive_from::initiate_async_receive_from(basic_raw_socket * self)
```

AST · строки 1322–1325

```
1323 Инициализирует — : self_(self)
1324 Пустое тело функции.
```

<a id="sym-2072255"></a>

## asio::basic_raw_socket::initiate_async_receive_from::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1327 · function

```
const executor_type & asio::basic_raw_socket::initiate_async_receive_from::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1327–1330

```
1329 Возвращает self_->get_executor()
```

<a id="sym-2072256"></a>

## asio::basic_raw_socket::initiate_async_receive_from::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_raw_socket.hpp, строка 1333 · function

```
void asio::basic_raw_socket::initiate_async_receive_from::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers,endpoint_type * sender_endpoint,socket_base::message_flags flags) const
```

AST с фрагментами · строки 1333–1345

```
1339 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1339 Операция — type_check
1341 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
1342 Вызывает self_->impl_.get_service().async_receive_from( self_->impl_.get_implementation(), buffers, *sender_endpoint, flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072257"></a>

## asio::basic_readable_pipe::basic_readable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 97 · function

```
asio::basic_readable_pipe::basic_readable_pipe(const executor_type & ex)
```

AST · строки 97–100

```
98 Инициализирует — : impl_(0, ex)
99 Пустое тело функции.
```

<a id="sym-2072258"></a>

## asio::basic_readable_pipe::basic_readable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 111 · function

```
asio::basic_readable_pipe::basic_readable_pipe(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 111–118

```
116 Инициализирует — : impl_(0, 0, context)
117 Пустое тело функции.
```

<a id="sym-2072259"></a>

## asio::basic_readable_pipe::basic_readable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 133 · function

```
asio::basic_readable_pipe::basic_readable_pipe(const executor_type & ex,const native_handle_type & native_pipe)
```

AST · строки 133–141

```
135 Инициализирует — : impl_(0, ex)
137 Объявляет — asio::error_code ec;
138 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_pipe, ec)
140 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072260"></a>

## asio::basic_readable_pipe::basic_readable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 157 · function

```
asio::basic_readable_pipe::basic_readable_pipe(ExecutionContext & context,const native_handle_type & native_pipe,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 157–168

```
162 Инициализирует — : impl_(0, 0, context)
164 Объявляет — asio::error_code ec;
165 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_pipe, ec)
167 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072261"></a>

## asio::basic_readable_pipe::basic_readable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 181 · function

```
asio::basic_readable_pipe::basic_readable_pipe(basic_readable_pipe && other)
```

AST · строки 181–184

```
182 Инициализирует — : impl_(std::move(other.impl_))
183 Пустое тело функции.
```

<a id="sym-2072262"></a>

## asio::basic_readable_pipe::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 197 · function

```
basic_readable_pipe & asio::basic_readable_pipe::operator =(basic_readable_pipe && other)
```

Границы Ctags · строки 197–201

```
199 Записывает в impl_ значение std::move(other.impl_)
200 Возвращает *this
```

<a id="sym-2072263"></a>

## asio::basic_readable_pipe::basic_readable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 219 · function

```
asio::basic_readable_pipe::basic_readable_pipe(basic_readable_pipe<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 219–226

```
224 Инициализирует — : impl_(std::move(other.impl_))
225 Пустое тело функции.
```

<a id="sym-2072264"></a>

## asio::basic_readable_pipe::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 243 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_readable_pipe &> asio::basic_readable_pipe::operator =(basic_readable_pipe<Executor1> && other)
```

AST · строки 243–248

```
245 Объявляет — basic_readable_pipe tmp(std::move(other));
246 Записывает в impl_ значение std::move(tmp.impl_)
247 Возвращает *this
```

<a id="sym-2072265"></a>

## asio::basic_readable_pipe::~basic_readable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 256 · function

```
asio::basic_readable_pipe::~basic_readable_pipe()
```

AST · строки 256–258

```
257 Пустое тело функции.
```

<a id="sym-2072266"></a>

## asio::basic_readable_pipe::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 261 · function

```
const executor_type & asio::basic_readable_pipe::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 261–264

```
263 Возвращает impl_.get_executor()
```

<a id="sym-2072267"></a>

## asio::basic_readable_pipe::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 275 · function

```
lowest_layer_type & asio::basic_readable_pipe::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 275–278

```
277 Возвращает *this
```

<a id="sym-2072268"></a>

## asio::basic_readable_pipe::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 289 · function

```
const lowest_layer_type & asio::basic_readable_pipe::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 289–292

```
291 Возвращает *this
```

<a id="sym-2072269"></a>

## asio::basic_readable_pipe::assign

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 302 · function

```
void asio::basic_readable_pipe::assign(const native_handle_type & native_pipe)
```

AST · строки 302–307

```
304 Объявляет — asio::error_code ec;
305 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_pipe, ec)
306 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072270"></a>

## asio::basic_readable_pipe::assign

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 317 · function

```
ASIO_SYNC_OP_VOID asio::basic_readable_pipe::assign(const native_handle_type & native_pipe,asio::error_code & ec)
```

AST · строки 317–322

```
320 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_pipe, ec)
321 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072271"></a>

## asio::basic_readable_pipe::is_open

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 325 · function

```
bool asio::basic_readable_pipe::is_open() const
```

AST · строки 325–328

```
327 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-2072272"></a>

## asio::basic_readable_pipe::close

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 338 · function

```
void asio::basic_readable_pipe::close()
```

AST · строки 338–343

```
340 Объявляет — asio::error_code ec;
341 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
342 Вызывает asio::detail::throw_error(ec, "close")
```

<a id="sym-2072273"></a>

## asio::basic_readable_pipe::close

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 353 · function

```
ASIO_SYNC_OP_VOID asio::basic_readable_pipe::close(asio::error_code & ec)
```

AST · строки 353–357

```
355 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
356 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072274"></a>

## asio::basic_readable_pipe::release

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 378 · function

```
native_handle_type asio::basic_readable_pipe::release()
```

AST · строки 378–385

```
380 Объявляет — asio::error_code ec;
381 Объявляет — native_handle_type s = impl_.get_service().release( impl_.get_implementation(), ec);
383 Вызывает asio::detail::throw_error(ec, "release")
384 Возвращает s
```

<a id="sym-2072275"></a>

## asio::basic_readable_pipe::release

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 406 · function

```
native_handle_type asio::basic_readable_pipe::release(asio::error_code & ec)
```

AST · строки 406–409

```
408 Возвращает impl_.get_service().release(impl_.get_implementation(), ec)
```

<a id="sym-2072276"></a>

## asio::basic_readable_pipe::native_handle

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 417 · function

```
native_handle_type asio::basic_readable_pipe::native_handle()
```

AST · строки 417–420

```
419 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-2072277"></a>

## asio::basic_readable_pipe::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 430 · function

```
void asio::basic_readable_pipe::cancel()
```

AST · строки 430–435

```
432 Объявляет — asio::error_code ec;
433 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
434 Вызывает asio::detail::throw_error(ec, "cancel")
```

<a id="sym-2072278"></a>

## asio::basic_readable_pipe::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 445 · function

```
ASIO_SYNC_OP_VOID asio::basic_readable_pipe::cancel(asio::error_code & ec)
```

AST · строки 445–449

```
447 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
448 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072279"></a>

## asio::basic_readable_pipe::read_some

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 480 · function

```
std::size_t asio::basic_readable_pipe::read_some(const MutableBufferSequence & buffers)
```

AST · строки 480–487

```
482 Объявляет — asio::error_code ec;
483 Объявляет — std::size_t s = impl_.get_service().read_some( impl_.get_implementation(), buffers, ec);
485 Вызывает asio::detail::throw_error(ec, "read_some")
486 Возвращает s
```

<a id="sym-2072280"></a>

## asio::basic_readable_pipe::read_some

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 507 · function

```
std::size_t asio::basic_readable_pipe::read_some(const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 507–512

```
510 Возвращает impl_.get_service().read_some( impl_.get_implementation(), buffers, ec)
```

<a id="sym-2072281"></a>

## asio::basic_readable_pipe::async_read_some

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 560 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_read_some> (),token,buffers)) asio::basic_readable_pipe::async_read_some(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 560–570

```
567 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_read_some(this), token, buffers)
```

<a id="sym-2072282"></a>

## asio::basic_readable_pipe::basic_readable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 574 · prototype

```
asio::basic_readable_pipe::basic_readable_pipe(const basic_readable_pipe &)
```

Явное объявление · строки 574–574

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072283"></a>

## asio::basic_readable_pipe::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 575 · prototype

```
basic_readable_pipe & asio::basic_readable_pipe::operator =(const basic_readable_pipe &)
```

Явное объявление · строки 575–575

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072284"></a>

## asio::basic_readable_pipe::initiate_async_read_some::initiate_async_read_some

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 582 · function

```
asio::basic_readable_pipe::initiate_async_read_some::initiate_async_read_some(basic_readable_pipe * self)
```

AST · строки 582–585

```
583 Инициализирует — : self_(self)
584 Пустое тело функции.
```

<a id="sym-2072285"></a>

## asio::basic_readable_pipe::initiate_async_read_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 587 · function

```
const executor_type & asio::basic_readable_pipe::initiate_async_read_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 587–590

```
589 Возвращает self_->get_executor()
```

<a id="sym-2072286"></a>

## asio::basic_readable_pipe::initiate_async_read_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_readable_pipe.hpp, строка 593 · function

```
void asio::basic_readable_pipe::initiate_async_read_some::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 593–604

```
598 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
598 Операция — type_check
600 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
601 Вызывает self_->impl_.get_service().async_read_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072287"></a>

## asio::basic_seq_packet_socket::basic_seq_packet_socket

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 97 · function

```
asio::basic_seq_packet_socket::basic_seq_packet_socket(const executor_type & ex)
```

AST · строки 97–100

```
98 Инициализирует — : basic_socket<Protocol, Executor>(ex)
99 Пустое тело функции.
```

<a id="sym-2072288"></a>

## asio::basic_seq_packet_socket::basic_seq_packet_socket

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 113 · function

```
asio::basic_seq_packet_socket::basic_seq_packet_socket(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 113–119

```
117 Инициализирует — : basic_socket<Protocol, Executor>(context)
118 Пустое тело функции.
```

<a id="sym-2072289"></a>

## asio::basic_seq_packet_socket::basic_seq_packet_socket

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 134 · function

```
asio::basic_seq_packet_socket::basic_seq_packet_socket(const executor_type & ex,const protocol_type & protocol)
```

AST · строки 134–138

```
136 Инициализирует — : basic_socket<Protocol, Executor>(ex, protocol)
137 Пустое тело функции.
```

<a id="sym-2072290"></a>

## asio::basic_seq_packet_socket::basic_seq_packet_socket

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 155 · function

```
asio::basic_seq_packet_socket::basic_seq_packet_socket(ExecutionContext & context,const protocol_type & protocol,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 155–163

```
161 Инициализирует — : basic_socket<Protocol, Executor>(context, protocol)
162 Пустое тело функции.
```

<a id="sym-2072291"></a>

## asio::basic_seq_packet_socket::basic_seq_packet_socket

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 180 · function

```
asio::basic_seq_packet_socket::basic_seq_packet_socket(const executor_type & ex,const endpoint_type & endpoint)
```

AST · строки 180–184

```
182 Инициализирует — : basic_socket<Protocol, Executor>(ex, endpoint)
183 Пустое тело функции.
```

<a id="sym-2072292"></a>

## asio::basic_seq_packet_socket::basic_seq_packet_socket

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 203 · function

```
asio::basic_seq_packet_socket::basic_seq_packet_socket(ExecutionContext & context,const endpoint_type & endpoint,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 203–210

```
208 Инициализирует — : basic_socket<Protocol, Executor>(context, endpoint)
209 Пустое тело функции.
```

<a id="sym-2072293"></a>

## asio::basic_seq_packet_socket::basic_seq_packet_socket

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 226 · function

```
asio::basic_seq_packet_socket::basic_seq_packet_socket(const executor_type & ex,const protocol_type & protocol,const native_handle_type & native_socket)
```

AST · строки 226–230

```
228 Инициализирует — : basic_socket<Protocol, Executor>(ex, protocol, native_socket)
229 Пустое тело функции.
```

<a id="sym-2072294"></a>

## asio::basic_seq_packet_socket::basic_seq_packet_socket

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 248 · function

```
asio::basic_seq_packet_socket::basic_seq_packet_socket(ExecutionContext & context,const protocol_type & protocol,const native_handle_type & native_socket,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 248–255

```
253 Инициализирует — : basic_socket<Protocol, Executor>(context, protocol, native_socket)
254 Пустое тело функции.
```

<a id="sym-2072295"></a>

## asio::basic_seq_packet_socket::basic_seq_packet_socket

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 269 · function

```
asio::basic_seq_packet_socket::basic_seq_packet_socket(basic_seq_packet_socket && other)
```

AST · строки 269–272

```
270 Инициализирует — : basic_socket<Protocol, Executor>(std::move(other))
271 Пустое тело функции.
```

<a id="sym-2072296"></a>

## asio::basic_seq_packet_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 286 · function

```
basic_seq_packet_socket & asio::basic_seq_packet_socket::operator =(basic_seq_packet_socket && other)
```

Границы Ctags · строки 286–290

```
288 Вызывает basic_socket<Protocol, Executor>::operator=(std::move(other))
289 Возвращает *this
```

<a id="sym-2072297"></a>

## asio::basic_seq_packet_socket::basic_seq_packet_socket

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 306 · function

```
asio::basic_seq_packet_socket::basic_seq_packet_socket(basic_seq_packet_socket<Protocol1,Executor1> && other,constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 306–313

```
311 Инициализирует — : basic_socket<Protocol, Executor>(std::move(other))
312 Пустое тело функции.
```

<a id="sym-2072298"></a>

## asio::basic_seq_packet_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 333 · function

```
constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value,basic_seq_packet_socket &> asio::basic_seq_packet_socket::operator =(basic_seq_packet_socket<Protocol1,Executor1> && other)
```

AST · строки 333–337

```
335 Вызывает basic_socket<Protocol, Executor>::operator=(std::move(other))
336 Возвращает *this
```

<a id="sym-2072299"></a>

## asio::basic_seq_packet_socket::~basic_seq_packet_socket

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 344 · function

```
asio::basic_seq_packet_socket::~basic_seq_packet_socket()
```

AST · строки 344–346

```
345 Пустое тело функции.
```

<a id="sym-2072300"></a>

## asio::basic_seq_packet_socket::send

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 372 · function

```
std::size_t asio::basic_seq_packet_socket::send(const ConstBufferSequence & buffers,socket_base::message_flags flags)
```

AST · строки 372–380

```
375 Объявляет — asio::error_code ec;
376 Объявляет — std::size_t s = this->impl_.get_service().send( this->impl_.get_implementation(), buffers, flags, ec);
378 Вызывает asio::detail::throw_error(ec, "send")
379 Возвращает s
```

<a id="sym-2072301"></a>

## asio::basic_seq_packet_socket::send

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 401 · function

```
std::size_t asio::basic_seq_packet_socket::send(const ConstBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 401–406

```
404 Возвращает this->impl_.get_service().send( this->impl_.get_implementation(), buffers, flags, ec)
```

<a id="sym-2072302"></a>

## asio::basic_seq_packet_socket::async_send

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 461 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_send> (),token,buffers,flags)) asio::basic_seq_packet_socket::async_send(const ConstBufferSequence & buffers,socket_base::message_flags flags,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 461–473

```
470 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_send(this), token, buffers, flags)
```

<a id="sym-2072303"></a>

## asio::basic_seq_packet_socket::receive

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 505 · function

```
std::size_t asio::basic_seq_packet_socket::receive(const MutableBufferSequence & buffers,socket_base::message_flags & out_flags)
```

AST · строки 505–513

```
508 Объявляет — asio::error_code ec;
509 Объявляет — std::size_t s = this->impl_.get_service().receive_with_flags( this->impl_.get_implementation(), buffers, 0, out_flags, ec);
511 Вызывает asio::detail::throw_error(ec, "receive")
512 Возвращает s
```

<a id="sym-2072304"></a>

## asio::basic_seq_packet_socket::receive

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 551 · function

```
std::size_t asio::basic_seq_packet_socket::receive(const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags)
```

AST · строки 551–560

```
555 Объявляет — asio::error_code ec;
556 Объявляет — std::size_t s = this->impl_.get_service().receive_with_flags( this->impl_.get_implementation(), buffers, in_flags, out_flags, ec);
558 Вызывает asio::detail::throw_error(ec, "receive")
559 Возвращает s
```

<a id="sym-2072305"></a>

## asio::basic_seq_packet_socket::receive

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 586 · function

```
std::size_t asio::basic_seq_packet_socket::receive(const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,asio::error_code & ec)
```

AST · строки 586–592

```
590 Возвращает this->impl_.get_service().receive_with_flags( this->impl_.get_implementation(), buffers, in_flags, out_flags, ec)
```

<a id="sym-2072306"></a>

## asio::basic_seq_packet_socket::async_receive

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 651 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_receive_with_flags> (),token,buffers,socket_base::message_flags (0),& out_flags)) asio::basic_seq_packet_socket::async_receive(const MutableBufferSequence & buffers,socket_base::message_flags & out_flags,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 651–664

```
660 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_receive_with_flags(this), token, buffers, socket_base::message_flags(0), &out_flags)
```

<a id="sym-2072307"></a>

## asio::basic_seq_packet_socket::async_receive

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 727 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_receive_with_flags> (),token,buffers,in_flags,& out_flags)) asio::basic_seq_packet_socket::async_receive(const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 727–741

```
737 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_receive_with_flags(this), token, buffers, in_flags, &out_flags)
```

<a id="sym-2072308"></a>

## asio::basic_seq_packet_socket::basic_seq_packet_socket

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 745 · prototype

```
asio::basic_seq_packet_socket::basic_seq_packet_socket(const basic_seq_packet_socket &)
```

Явное объявление · строки 745–745

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072309"></a>

## asio::basic_seq_packet_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 746 · prototype

```
basic_seq_packet_socket & asio::basic_seq_packet_socket::operator =(const basic_seq_packet_socket &)
```

Явное объявление · строки 746–746

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072310"></a>

## asio::basic_seq_packet_socket::initiate_async_send::initiate_async_send

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 754 · function

```
asio::basic_seq_packet_socket::initiate_async_send::initiate_async_send(basic_seq_packet_socket * self)
```

AST · строки 754–757

```
755 Инициализирует — : self_(self)
756 Пустое тело функции.
```

<a id="sym-2072311"></a>

## asio::basic_seq_packet_socket::initiate_async_send::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 759 · function

```
const executor_type & asio::basic_seq_packet_socket::initiate_async_send::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 759–762

```
761 Возвращает self_->get_executor()
```

<a id="sym-2072312"></a>

## asio::basic_seq_packet_socket::initiate_async_send::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 765 · function

```
void asio::basic_seq_packet_socket::initiate_async_send::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers,socket_base::message_flags flags) const
```

AST с фрагментами · строки 765–777

```
771 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
771 Операция — type_check
773 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
774 Вызывает self_->impl_.get_service().async_send( self_->impl_.get_implementation(), buffers, flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072313"></a>

## asio::basic_seq_packet_socket::initiate_async_receive_with_flags::initiate_async_receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 788 · function

```
asio::basic_seq_packet_socket::initiate_async_receive_with_flags::initiate_async_receive_with_flags(basic_seq_packet_socket * self)
```

AST · строки 788–791

```
789 Инициализирует — : self_(self)
790 Пустое тело функции.
```

<a id="sym-2072314"></a>

## asio::basic_seq_packet_socket::initiate_async_receive_with_flags::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 793 · function

```
const executor_type & asio::basic_seq_packet_socket::initiate_async_receive_with_flags::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 793–796

```
795 Возвращает self_->get_executor()
```

<a id="sym-2072315"></a>

## asio::basic_seq_packet_socket::initiate_async_receive_with_flags::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_seq_packet_socket.hpp, строка 799 · function

```
void asio::basic_seq_packet_socket::initiate_async_receive_with_flags::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags * out_flags) const
```

AST с фрагментами · строки 799–812

```
806 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
806 Операция — type_check
808 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
809 Вызывает self_->impl_.get_service().async_receive_with_flags( self_->impl_.get_implementation(), buffers, in_flags, *out_flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072316"></a>

## asio::basic_serial_port::basic_serial_port

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 97 · function

```
asio::basic_serial_port::basic_serial_port(const executor_type & ex)
```

AST · строки 97–100

```
98 Инициализирует — : impl_(0, ex)
99 Пустое тело функции.
```

<a id="sym-2072317"></a>

## asio::basic_serial_port::basic_serial_port

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 111 · function

```
asio::basic_serial_port::basic_serial_port(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 111–118

```
116 Инициализирует — : impl_(0, 0, context)
117 Пустое тело функции.
```

<a id="sym-2072318"></a>

## asio::basic_serial_port::basic_serial_port

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 132 · function

```
asio::basic_serial_port::basic_serial_port(const executor_type & ex,const char * device)
```

AST · строки 132–138

```
133 Инициализирует — : impl_(0, ex)
135 Объявляет — asio::error_code ec;
136 Вызывает impl_.get_service().open(impl_.get_implementation(), device, ec)
137 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072319"></a>

## asio::basic_serial_port::basic_serial_port

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 153 · function

```
asio::basic_serial_port::basic_serial_port(ExecutionContext & context,const char * device,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 153–162

```
157 Инициализирует — : impl_(0, 0, context)
159 Объявляет — asio::error_code ec;
160 Вызывает impl_.get_service().open(impl_.get_implementation(), device, ec)
161 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072320"></a>

## asio::basic_serial_port::basic_serial_port

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 176 · function

```
asio::basic_serial_port::basic_serial_port(const executor_type & ex,const std::string & device)
```

AST · строки 176–182

```
177 Инициализирует — : impl_(0, ex)
179 Объявляет — asio::error_code ec;
180 Вызывает impl_.get_service().open(impl_.get_implementation(), device, ec)
181 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072321"></a>

## asio::basic_serial_port::basic_serial_port

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 197 · function

```
asio::basic_serial_port::basic_serial_port(ExecutionContext & context,const std::string & device,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 197–206

```
201 Инициализирует — : impl_(0, 0, context)
203 Объявляет — asio::error_code ec;
204 Вызывает impl_.get_service().open(impl_.get_implementation(), device, ec)
205 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072322"></a>

## asio::basic_serial_port::basic_serial_port

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 221 · function

```
asio::basic_serial_port::basic_serial_port(const executor_type & ex,const native_handle_type & native_serial_port)
```

AST · строки 221–229

```
223 Инициализирует — : impl_(0, ex)
225 Объявляет — asio::error_code ec;
226 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_serial_port, ec)
228 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072323"></a>

## asio::basic_serial_port::basic_serial_port

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 245 · function

```
asio::basic_serial_port::basic_serial_port(ExecutionContext & context,const native_handle_type & native_serial_port,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 245–256

```
250 Инициализирует — : impl_(0, 0, context)
252 Объявляет — asio::error_code ec;
253 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_serial_port, ec)
255 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072324"></a>

## asio::basic_serial_port::basic_serial_port

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 269 · function

```
asio::basic_serial_port::basic_serial_port(basic_serial_port && other)
```

AST · строки 269–272

```
270 Инициализирует — : impl_(std::move(other.impl_))
271 Пустое тело функции.
```

<a id="sym-2072325"></a>

## asio::basic_serial_port::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 285 · function

```
basic_serial_port & asio::basic_serial_port::operator =(basic_serial_port && other)
```

Границы Ctags · строки 285–289

```
287 Записывает в impl_ значение std::move(other.impl_)
288 Возвращает *this
```

<a id="sym-2072326"></a>

## asio::basic_serial_port::basic_serial_port

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 308 · function

```
asio::basic_serial_port::basic_serial_port(basic_serial_port<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 308–315

```
313 Инициализирует — : impl_(std::move(other.impl_))
314 Пустое тело функции.
```

<a id="sym-2072327"></a>

## asio::basic_serial_port::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 333 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_serial_port &> asio::basic_serial_port::operator =(basic_serial_port<Executor1> && other)
```

AST · строки 333–338

```
335 Объявляет — basic_serial_port tmp(std::move(other));
336 Записывает в impl_ значение std::move(tmp.impl_)
337 Возвращает *this
```

<a id="sym-2072328"></a>

## asio::basic_serial_port::~basic_serial_port

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 346 · function

```
asio::basic_serial_port::~basic_serial_port()
```

AST · строки 346–348

```
347 Пустое тело функции.
```

<a id="sym-2072329"></a>

## asio::basic_serial_port::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 351 · function

```
const executor_type & asio::basic_serial_port::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 351–354

```
353 Возвращает impl_.get_executor()
```

<a id="sym-2072330"></a>

## asio::basic_serial_port::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 365 · function

```
lowest_layer_type & asio::basic_serial_port::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 365–368

```
367 Возвращает *this
```

<a id="sym-2072331"></a>

## asio::basic_serial_port::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 379 · function

```
const lowest_layer_type & asio::basic_serial_port::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 379–382

```
381 Возвращает *this
```

<a id="sym-2072332"></a>

## asio::basic_serial_port::open

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 392 · function

```
void asio::basic_serial_port::open(const std::string & device)
```

AST · строки 392–397

```
394 Объявляет — asio::error_code ec;
395 Вызывает impl_.get_service().open(impl_.get_implementation(), device, ec)
396 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072333"></a>

## asio::basic_serial_port::open

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 408 · function

```
ASIO_SYNC_OP_VOID asio::basic_serial_port::open(const std::string & device,asio::error_code & ec)
```

AST · строки 408–413

```
411 Вызывает impl_.get_service().open(impl_.get_implementation(), device, ec)
412 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072334"></a>

## asio::basic_serial_port::assign

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 423 · function

```
void asio::basic_serial_port::assign(const native_handle_type & native_serial_port)
```

AST · строки 423–429

```
425 Объявляет — asio::error_code ec;
426 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_serial_port, ec)
428 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072335"></a>

## asio::basic_serial_port::assign

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 439 · function

```
ASIO_SYNC_OP_VOID asio::basic_serial_port::assign(const native_handle_type & native_serial_port,asio::error_code & ec)
```

AST · строки 439–445

```
442 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_serial_port, ec)
444 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072336"></a>

## asio::basic_serial_port::is_open

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 448 · function

```
bool asio::basic_serial_port::is_open() const
```

AST · строки 448–451

```
450 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-2072337"></a>

## asio::basic_serial_port::close

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 461 · function

```
void asio::basic_serial_port::close()
```

AST · строки 461–466

```
463 Объявляет — asio::error_code ec;
464 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
465 Вызывает asio::detail::throw_error(ec, "close")
```

<a id="sym-2072338"></a>

## asio::basic_serial_port::close

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 476 · function

```
ASIO_SYNC_OP_VOID asio::basic_serial_port::close(asio::error_code & ec)
```

AST · строки 476–480

```
478 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
479 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072339"></a>

## asio::basic_serial_port::native_handle

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 488 · function

```
native_handle_type asio::basic_serial_port::native_handle()
```

AST · строки 488–491

```
490 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-2072340"></a>

## asio::basic_serial_port::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 501 · function

```
void asio::basic_serial_port::cancel()
```

AST · строки 501–506

```
503 Объявляет — asio::error_code ec;
504 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
505 Вызывает asio::detail::throw_error(ec, "cancel")
```

<a id="sym-2072341"></a>

## asio::basic_serial_port::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 516 · function

```
ASIO_SYNC_OP_VOID asio::basic_serial_port::cancel(asio::error_code & ec)
```

AST · строки 516–520

```
518 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
519 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072342"></a>

## asio::basic_serial_port::send_break

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 529 · function

```
void asio::basic_serial_port::send_break()
```

AST · строки 529–534

```
531 Объявляет — asio::error_code ec;
532 Вызывает impl_.get_service().send_break(impl_.get_implementation(), ec)
533 Вызывает asio::detail::throw_error(ec, "send_break")
```

<a id="sym-2072343"></a>

## asio::basic_serial_port::send_break

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 543 · function

```
ASIO_SYNC_OP_VOID asio::basic_serial_port::send_break(asio::error_code & ec)
```

AST · строки 543–547

```
545 Вызывает impl_.get_service().send_break(impl_.get_implementation(), ec)
546 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072344"></a>

## asio::basic_serial_port::set_option

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 565 · function

```
void asio::basic_serial_port::set_option(const SettableSerialPortOption & option)
```

AST · строки 565–570

```
567 Объявляет — asio::error_code ec;
568 Вызывает impl_.get_service().set_option(impl_.get_implementation(), option, ec)
569 Вызывает asio::detail::throw_error(ec, "set_option")
```

<a id="sym-2072345"></a>

## asio::basic_serial_port::set_option

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 588 · function

```
ASIO_SYNC_OP_VOID asio::basic_serial_port::set_option(const SettableSerialPortOption & option,asio::error_code & ec)
```

AST · строки 588–593

```
591 Вызывает impl_.get_service().set_option(impl_.get_implementation(), option, ec)
592 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072346"></a>

## asio::basic_serial_port::get_option

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 612 · function

```
void asio::basic_serial_port::get_option(GettableSerialPortOption & option) const
```

AST · строки 612–617

```
614 Объявляет — asio::error_code ec;
615 Вызывает impl_.get_service().get_option(impl_.get_implementation(), option, ec)
616 Вызывает asio::detail::throw_error(ec, "get_option")
```

<a id="sym-2072347"></a>

## asio::basic_serial_port::get_option

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 636 · function

```
ASIO_SYNC_OP_VOID asio::basic_serial_port::get_option(GettableSerialPortOption & option,asio::error_code & ec) const
```

AST · строки 636–641

```
639 Вызывает impl_.get_service().get_option(impl_.get_implementation(), option, ec)
640 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072348"></a>

## asio::basic_serial_port::write_some

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 671 · function

```
std::size_t asio::basic_serial_port::write_some(const ConstBufferSequence & buffers)
```

AST · строки 671–678

```
673 Объявляет — asio::error_code ec;
674 Объявляет — std::size_t s = impl_.get_service().write_some( impl_.get_implementation(), buffers, ec);
676 Вызывает asio::detail::throw_error(ec, "write_some")
677 Возвращает s
```

<a id="sym-2072349"></a>

## asio::basic_serial_port::write_some

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 697 · function

```
std::size_t asio::basic_serial_port::write_some(const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 697–702

```
700 Возвращает impl_.get_service().write_some( impl_.get_implementation(), buffers, ec)
```

<a id="sym-2072350"></a>

## asio::basic_serial_port::async_write_some

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 759 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_write_some> (),token,buffers)) asio::basic_serial_port::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 759–769

```
766 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_write_some(this), token, buffers)
```

<a id="sym-2072351"></a>

## asio::basic_serial_port::read_some

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 800 · function

```
std::size_t asio::basic_serial_port::read_some(const MutableBufferSequence & buffers)
```

AST · строки 800–807

```
802 Объявляет — asio::error_code ec;
803 Объявляет — std::size_t s = impl_.get_service().read_some( impl_.get_implementation(), buffers, ec);
805 Вызывает asio::detail::throw_error(ec, "read_some")
806 Возвращает s
```

<a id="sym-2072352"></a>

## asio::basic_serial_port::read_some

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 827 · function

```
std::size_t asio::basic_serial_port::read_some(const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 827–832

```
830 Возвращает impl_.get_service().read_some( impl_.get_implementation(), buffers, ec)
```

<a id="sym-2072353"></a>

## asio::basic_serial_port::async_read_some

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 890 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_read_some> (),token,buffers)) asio::basic_serial_port::async_read_some(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 890–900

```
897 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_read_some(this), token, buffers)
```

<a id="sym-2072354"></a>

## asio::basic_serial_port::basic_serial_port

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 904 · prototype

```
asio::basic_serial_port::basic_serial_port(const basic_serial_port &)
```

Явное объявление · строки 904–904

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072355"></a>

## asio::basic_serial_port::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 905 · prototype

```
basic_serial_port & asio::basic_serial_port::operator =(const basic_serial_port &)
```

Явное объявление · строки 905–905

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072356"></a>

## asio::basic_serial_port::initiate_async_write_some::initiate_async_write_some

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 912 · function

```
asio::basic_serial_port::initiate_async_write_some::initiate_async_write_some(basic_serial_port * self)
```

AST · строки 912–915

```
913 Инициализирует — : self_(self)
914 Пустое тело функции.
```

<a id="sym-2072357"></a>

## asio::basic_serial_port::initiate_async_write_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 917 · function

```
const executor_type & asio::basic_serial_port::initiate_async_write_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 917–920

```
919 Возвращает self_->get_executor()
```

<a id="sym-2072358"></a>

## asio::basic_serial_port::initiate_async_write_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 923 · function

```
void asio::basic_serial_port::initiate_async_write_some::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 923–934

```
928 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
928 Операция — type_check
930 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
931 Вызывает self_->impl_.get_service().async_write_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072359"></a>

## asio::basic_serial_port::initiate_async_read_some::initiate_async_read_some

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 945 · function

```
asio::basic_serial_port::initiate_async_read_some::initiate_async_read_some(basic_serial_port * self)
```

AST · строки 945–948

```
946 Инициализирует — : self_(self)
947 Пустое тело функции.
```

<a id="sym-2072360"></a>

## asio::basic_serial_port::initiate_async_read_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 950 · function

```
const executor_type & asio::basic_serial_port::initiate_async_read_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 950–953

```
952 Возвращает self_->get_executor()
```

<a id="sym-2072361"></a>

## asio::basic_serial_port::initiate_async_read_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_serial_port.hpp, строка 956 · function

```
void asio::basic_serial_port::initiate_async_read_some::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 956–967

```
961 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
961 Операция — type_check
963 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
964 Вызывает self_->impl_.get_service().async_read_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072362"></a>

## asio::basic_signal_set::basic_signal_set

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 122 · function

```
asio::basic_signal_set::basic_signal_set(const executor_type & ex)
```

AST · строки 122–125

```
123 Инициализирует — : impl_(0, ex)
124 Пустое тело функции.
```

<a id="sym-2072363"></a>

## asio::basic_signal_set::basic_signal_set

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 136 · function

```
asio::basic_signal_set::basic_signal_set(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 136–143

```
141 Инициализирует — : impl_(0, 0, context)
142 Пустое тело функции.
```

<a id="sym-2072364"></a>

## asio::basic_signal_set::basic_signal_set

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 159 · function

```
asio::basic_signal_set::basic_signal_set(const executor_type & ex,int signal_number_1)
```

AST · строки 159–165

```
160 Инициализирует — : impl_(0, ex)
162 Объявляет — asio::error_code ec;
163 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_1, ec)
164 Вызывает asio::detail::throw_error(ec, "add")
```

<a id="sym-2072365"></a>

## asio::basic_signal_set::basic_signal_set

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 182 · function

```
asio::basic_signal_set::basic_signal_set(ExecutionContext & context,int signal_number_1,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 182–192

```
187 Инициализирует — : impl_(0, 0, context)
189 Объявляет — asio::error_code ec;
190 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_1, ec)
191 Вызывает asio::detail::throw_error(ec, "add")
```

<a id="sym-2072366"></a>

## asio::basic_signal_set::basic_signal_set

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 211 · function

```
asio::basic_signal_set::basic_signal_set(const executor_type & ex,int signal_number_1,int signal_number_2)
```

AST · строки 211–220

```
213 Инициализирует — : impl_(0, ex)
215 Объявляет — asio::error_code ec;
216 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_1, ec)
217 Вызывает asio::detail::throw_error(ec, "add")
218 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_2, ec)
219 Вызывает asio::detail::throw_error(ec, "add")
```

<a id="sym-2072367"></a>

## asio::basic_signal_set::basic_signal_set

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 240 · function

```
asio::basic_signal_set::basic_signal_set(ExecutionContext & context,int signal_number_1,int signal_number_2,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 240–253

```
246 Инициализирует — : impl_(0, 0, context)
248 Объявляет — asio::error_code ec;
249 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_1, ec)
250 Вызывает asio::detail::throw_error(ec, "add")
251 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_2, ec)
252 Вызывает asio::detail::throw_error(ec, "add")
```

<a id="sym-2072368"></a>

## asio::basic_signal_set::basic_signal_set

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 275 · function

```
asio::basic_signal_set::basic_signal_set(const executor_type & ex,int signal_number_1,int signal_number_2,int signal_number_3)
```

AST · строки 275–286

```
277 Инициализирует — : impl_(0, ex)
279 Объявляет — asio::error_code ec;
280 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_1, ec)
281 Вызывает asio::detail::throw_error(ec, "add")
282 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_2, ec)
283 Вызывает asio::detail::throw_error(ec, "add")
284 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_3, ec)
285 Вызывает asio::detail::throw_error(ec, "add")
```

<a id="sym-2072369"></a>

## asio::basic_signal_set::basic_signal_set

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 309 · function

```
asio::basic_signal_set::basic_signal_set(ExecutionContext & context,int signal_number_1,int signal_number_2,int signal_number_3,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 309–324

```
315 Инициализирует — : impl_(0, 0, context)
317 Объявляет — asio::error_code ec;
318 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_1, ec)
319 Вызывает asio::detail::throw_error(ec, "add")
320 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_2, ec)
321 Вызывает asio::detail::throw_error(ec, "add")
322 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_3, ec)
323 Вызывает asio::detail::throw_error(ec, "add")
```

<a id="sym-2072370"></a>

## asio::basic_signal_set::~basic_signal_set

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 332 · function

```
asio::basic_signal_set::~basic_signal_set()
```

AST · строки 332–334

```
333 Пустое тело функции.
```

<a id="sym-2072371"></a>

## asio::basic_signal_set::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 337 · function

```
const executor_type & asio::basic_signal_set::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 337–340

```
339 Возвращает impl_.get_executor()
```

<a id="sym-2072372"></a>

## asio::basic_signal_set::add

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 351 · function

```
void asio::basic_signal_set::add(int signal_number)
```

AST · строки 351–356

```
353 Объявляет — asio::error_code ec;
354 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number, ec)
355 Вызывает asio::detail::throw_error(ec, "add")
```

<a id="sym-2072373"></a>

## asio::basic_signal_set::add

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 367 · function

```
ASIO_SYNC_OP_VOID asio::basic_signal_set::add(int signal_number,asio::error_code & ec)
```

AST · строки 367–372

```
370 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number, ec)
371 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072374"></a>

## asio::basic_signal_set::add

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 393 · function

```
void asio::basic_signal_set::add(int signal_number,flags_t f)
```

AST · строки 393–398

```
395 Объявляет — asio::error_code ec;
396 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number, f, ec)
397 Вызывает asio::detail::throw_error(ec, "add")
```

<a id="sym-2072375"></a>

## asio::basic_signal_set::add

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 419 · function

```
ASIO_SYNC_OP_VOID asio::basic_signal_set::add(int signal_number,flags_t f,asio::error_code & ec)
```

AST · строки 419–424

```
422 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number, f, ec)
423 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072376"></a>

## asio::basic_signal_set::remove

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 438 · function

```
void asio::basic_signal_set::remove(int signal_number)
```

AST · строки 438–443

```
440 Объявляет — asio::error_code ec;
441 Вызывает impl_.get_service().remove(impl_.get_implementation(), signal_number, ec)
442 Вызывает asio::detail::throw_error(ec, "remove")
```

<a id="sym-2072377"></a>

## asio::basic_signal_set::remove

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 457 · function

```
ASIO_SYNC_OP_VOID asio::basic_signal_set::remove(int signal_number,asio::error_code & ec)
```

AST · строки 457–462

```
460 Вызывает impl_.get_service().remove(impl_.get_implementation(), signal_number, ec)
461 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072378"></a>

## asio::basic_signal_set::clear

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 473 · function

```
void asio::basic_signal_set::clear()
```

AST · строки 473–478

```
475 Объявляет — asio::error_code ec;
476 Вызывает impl_.get_service().clear(impl_.get_implementation(), ec)
477 Вызывает asio::detail::throw_error(ec, "clear")
```

<a id="sym-2072379"></a>

## asio::basic_signal_set::clear

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 489 · function

```
ASIO_SYNC_OP_VOID asio::basic_signal_set::clear(asio::error_code & ec)
```

AST · строки 489–493

```
491 Вызывает impl_.get_service().clear(impl_.get_implementation(), ec)
492 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072380"></a>

## asio::basic_signal_set::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 516 · function

```
void asio::basic_signal_set::cancel()
```

AST · строки 516–521

```
518 Объявляет — asio::error_code ec;
519 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
520 Вызывает asio::detail::throw_error(ec, "cancel")
```

<a id="sym-2072381"></a>

## asio::basic_signal_set::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 544 · function

```
ASIO_SYNC_OP_VOID asio::basic_signal_set::cancel(asio::error_code & ec)
```

AST · строки 544–548

```
546 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
547 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072382"></a>

## asio::basic_signal_set::async_wait

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 594 · function

```
decltype(async_initiate<SignalToken,void (asio::error_code,int)> (declval<initiate_async_wait> (),token)) asio::basic_signal_set::async_wait(SignalToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 594–602

```
600 Возвращает async_initiate<SignalToken, void (asio::error_code, int)>( initiate_async_wait(this), token)
```

<a id="sym-2072383"></a>

## asio::basic_signal_set::basic_signal_set

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 606 · prototype

```
asio::basic_signal_set::basic_signal_set(const basic_signal_set &)
```

Явное объявление · строки 606–606

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072384"></a>

## asio::basic_signal_set::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 607 · prototype

```
basic_signal_set & asio::basic_signal_set::operator =(const basic_signal_set &)
```

Явное объявление · строки 607–607

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072385"></a>

## asio::basic_signal_set::initiate_async_wait::initiate_async_wait

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 614 · function

```
asio::basic_signal_set::initiate_async_wait::initiate_async_wait(basic_signal_set * self)
```

AST · строки 614–617

```
615 Инициализирует — : self_(self)
616 Пустое тело функции.
```

<a id="sym-2072386"></a>

## asio::basic_signal_set::initiate_async_wait::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 619 · function

```
const executor_type & asio::basic_signal_set::initiate_async_wait::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 619–622

```
621 Возвращает self_->get_executor()
```

<a id="sym-2072387"></a>

## asio::basic_signal_set::initiate_async_wait::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_signal_set.hpp, строка 625 · function

```
void asio::basic_signal_set::initiate_async_wait::operator ()(SignalHandler && handler) const
```

AST с фрагментами · строки 625–635

```
629 Вызывает ASIO_SIGNAL_HANDLER_CHECK(SignalHandler, handler)
629 Операция — type_check
631 Объявляет — detail::non_const_lvalue<SignalHandler> handler2(handler);
632 Вызывает self_->impl_.get_service().async_wait( self_->impl_.get_implementation(), handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072388"></a>

## asio::basic_socket::basic_socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 119 · function

```
asio::basic_socket::basic_socket(const executor_type & ex)
```

AST · строки 119–122

```
120 Инициализирует — : impl_(0, ex)
121 Пустое тело функции.
```

<a id="sym-2072389"></a>

## asio::basic_socket::basic_socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 133 · function

```
asio::basic_socket::basic_socket(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 133–139

```
137 Инициализирует — : impl_(0, 0, context)
138 Пустое тело функции.
```

<a id="sym-2072390"></a>

## asio::basic_socket::basic_socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 152 · function

```
asio::basic_socket::basic_socket(const executor_type & ex,const protocol_type & protocol)
```

AST · строки 152–158

```
153 Инициализирует — : impl_(0, ex)
155 Объявляет — asio::error_code ec;
156 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
157 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072391"></a>

## asio::basic_socket::basic_socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 173 · function

```
asio::basic_socket::basic_socket(ExecutionContext & context,const protocol_type & protocol,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 173–183

```
178 Инициализирует — : impl_(0, 0, context)
180 Объявляет — asio::error_code ec;
181 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
182 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072392"></a>

## asio::basic_socket::basic_socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 200 · function

```
asio::basic_socket::basic_socket(const executor_type & ex,const endpoint_type & endpoint)
```

AST · строки 200–209

```
201 Инициализирует — : impl_(0, ex)
203 Объявляет — asio::error_code ec;
204 Объявляет — const protocol_type protocol = endpoint.protocol();
205 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
206 Вызывает asio::detail::throw_error(ec, "open")
207 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
208 Вызывает asio::detail::throw_error(ec, "bind")
```

<a id="sym-2072393"></a>

## asio::basic_socket::basic_socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 228 · function

```
asio::basic_socket::basic_socket(ExecutionContext & context,const endpoint_type & endpoint,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 228–240

```
232 Инициализирует — : impl_(0, 0, context)
234 Объявляет — asio::error_code ec;
235 Объявляет — const protocol_type protocol = endpoint.protocol();
236 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
237 Вызывает asio::detail::throw_error(ec, "open")
238 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
239 Вызывает asio::detail::throw_error(ec, "bind")
```

<a id="sym-2072394"></a>

## asio::basic_socket::basic_socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 255 · function

```
asio::basic_socket::basic_socket(const executor_type & ex,const protocol_type & protocol,const native_handle_type & native_socket)
```

AST · строки 255–263

```
257 Инициализирует — : impl_(0, ex)
259 Объявляет — asio::error_code ec;
260 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_socket, ec)
262 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072395"></a>

## asio::basic_socket::basic_socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 280 · function

```
asio::basic_socket::basic_socket(ExecutionContext & context,const protocol_type & protocol,const native_handle_type & native_socket,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 280–291

```
285 Инициализирует — : impl_(0, 0, context)
287 Объявляет — asio::error_code ec;
288 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_socket, ec)
290 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072396"></a>

## asio::basic_socket::basic_socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 303 · function

```
asio::basic_socket::basic_socket(basic_socket && other)
```

AST · строки 303–306

```
304 Инициализирует — : impl_(std::move(other.impl_))
305 Пустое тело функции.
```

<a id="sym-2072397"></a>

## asio::basic_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 318 · function

```
basic_socket & asio::basic_socket::operator =(basic_socket && other)
```

Границы Ctags · строки 318–322

```
320 Записывает в impl_ значение std::move(other.impl_)
321 Возвращает *this
```

<a id="sym-2072398"></a>

## asio::basic_socket::basic_socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 339 · function

```
asio::basic_socket::basic_socket(basic_socket<Protocol1,Executor1> && other,constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 339–346

```
344 Инициализирует — : impl_(std::move(other.impl_))
345 Пустое тело функции.
```

<a id="sym-2072399"></a>

## asio::basic_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 363 · function

```
constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value,basic_socket &> asio::basic_socket::operator =(basic_socket<Protocol1,Executor1> && other)
```

AST · строки 363–368

```
365 Объявляет — basic_socket tmp(std::move(other));
366 Записывает в impl_ значение std::move(tmp.impl_)
367 Возвращает *this
```

<a id="sym-2072400"></a>

## asio::basic_socket::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 371 · function

```
const executor_type & asio::basic_socket::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 371–374

```
373 Возвращает impl_.get_executor()
```

<a id="sym-2072401"></a>

## asio::basic_socket::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 386 · function

```
lowest_layer_type & asio::basic_socket::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 386–389

```
388 Возвращает *this
```

<a id="sym-2072402"></a>

## asio::basic_socket::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 400 · function

```
const lowest_layer_type & asio::basic_socket::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 400–403

```
402 Возвращает *this
```

<a id="sym-2072403"></a>

## asio::basic_socket::open

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 420 · function

```
void asio::basic_socket::open(const protocol_type & protocol=protocol_type ())
```

AST · строки 420–425

```
422 Объявляет — asio::error_code ec;
423 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
424 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072404"></a>

## asio::basic_socket::open

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 446 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket::open(const protocol_type & protocol,asio::error_code & ec)
```

AST · строки 446–451

```
449 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
450 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072405"></a>

## asio::basic_socket::assign

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 463 · function

```
void asio::basic_socket::assign(const protocol_type & protocol,const native_handle_type & native_socket)
```

AST · строки 463–470

```
466 Объявляет — asio::error_code ec;
467 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_socket, ec)
469 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072406"></a>

## asio::basic_socket::assign

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 482 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket::assign(const protocol_type & protocol,const native_handle_type & native_socket,asio::error_code & ec)
```

AST · строки 482–488

```
485 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_socket, ec)
487 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072407"></a>

## asio::basic_socket::is_open

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 491 · function

```
bool asio::basic_socket::is_open() const
```

AST · строки 491–494

```
493 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-2072408"></a>

## asio::basic_socket::close

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 508 · function

```
void asio::basic_socket::close()
```

AST · строки 508–513

```
510 Объявляет — asio::error_code ec;
511 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
512 Вызывает asio::detail::throw_error(ec, "close")
```

<a id="sym-2072409"></a>

## asio::basic_socket::close

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 539 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket::close(asio::error_code & ec)
```

AST · строки 539–543

```
541 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
542 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072410"></a>

## asio::basic_socket::release

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 564 · function

```
native_handle_type asio::basic_socket::release()
```

AST · строки 564–571

```
566 Объявляет — asio::error_code ec;
567 Объявляет — native_handle_type s = impl_.get_service().release( impl_.get_implementation(), ec);
569 Вызывает asio::detail::throw_error(ec, "release")
570 Возвращает s
```

<a id="sym-2072411"></a>

## asio::basic_socket::release

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 592 · function

```
native_handle_type asio::basic_socket::release(asio::error_code & ec)
```

AST · строки 592–595

```
594 Возвращает impl_.get_service().release(impl_.get_implementation(), ec)
```

<a id="sym-2072412"></a>

## asio::basic_socket::native_handle

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 603 · function

```
native_handle_type asio::basic_socket::native_handle()
```

AST · строки 603–606

```
605 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-2072413"></a>

## asio::basic_socket::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 649 · function

```
void asio::basic_socket::cancel()
```

AST · строки 649–654

```
651 Объявляет — asio::error_code ec;
652 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
653 Вызывает asio::detail::throw_error(ec, "cancel")
```

<a id="sym-2072414"></a>

## asio::basic_socket::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 697 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket::cancel(asio::error_code & ec)
```

AST · строки 697–701

```
699 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
700 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072415"></a>

## asio::basic_socket::at_mark

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 713 · function

```
bool asio::basic_socket::at_mark() const
```

AST · строки 713–719

```
715 Объявляет — asio::error_code ec;
716 Объявляет — bool b = impl_.get_service().at_mark(impl_.get_implementation(), ec);
717 Вызывает asio::detail::throw_error(ec, "at_mark")
718 Возвращает b
```

<a id="sym-2072416"></a>

## asio::basic_socket::at_mark

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 731 · function

```
bool asio::basic_socket::at_mark(asio::error_code & ec) const
```

AST · строки 731–734

```
733 Возвращает impl_.get_service().at_mark(impl_.get_implementation(), ec)
```

<a id="sym-2072417"></a>

## asio::basic_socket::available

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 746 · function

```
std::size_t asio::basic_socket::available() const
```

AST · строки 746–753

```
748 Объявляет — asio::error_code ec;
749 Объявляет — std::size_t s = impl_.get_service().available( impl_.get_implementation(), ec);
751 Вызывает asio::detail::throw_error(ec, "available")
752 Возвращает s
```

<a id="sym-2072418"></a>

## asio::basic_socket::available

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 765 · function

```
std::size_t asio::basic_socket::available(asio::error_code & ec) const
```

AST · строки 765–768

```
767 Возвращает impl_.get_service().available(impl_.get_implementation(), ec)
```

<a id="sym-2072419"></a>

## asio::basic_socket::bind

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 788 · function

```
void asio::basic_socket::bind(const endpoint_type & endpoint)
```

AST · строки 788–793

```
790 Объявляет — asio::error_code ec;
791 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
792 Вызывает asio::detail::throw_error(ec, "bind")
```

<a id="sym-2072420"></a>

## asio::basic_socket::bind

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 818 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket::bind(const endpoint_type & endpoint,asio::error_code & ec)
```

AST · строки 818–823

```
821 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
822 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072421"></a>

## asio::basic_socket::connect

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 848 · function

```
void asio::basic_socket::connect(const endpoint_type & peer_endpoint)
```

AST · строки 848–859

```
850 Объявляет — asio::error_code ec;
851 Если (!is_open())
853   Вызывает impl_.get_service().open(impl_.get_implementation(), peer_endpoint.protocol(), ec)
855   Вызывает asio::detail::throw_error(ec, "connect")
857 Вызывает impl_.get_service().connect(impl_.get_implementation(), peer_endpoint, ec)
858 Вызывает asio::detail::throw_error(ec, "connect")
```

<a id="sym-2072422"></a>

## asio::basic_socket::connect

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 889 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket::connect(const endpoint_type & peer_endpoint,asio::error_code & ec)
```

AST · строки 889–904

```
892 Если (!is_open())
894   Вызывает impl_.get_service().open(impl_.get_implementation(), peer_endpoint.protocol(), ec)
896   Если (ec)
898     Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
902 Вызывает impl_.get_service().connect(impl_.get_implementation(), peer_endpoint, ec)
903 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072423"></a>

## asio::basic_socket::async_connect

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 966 · function

```
decltype(async_initiate<ConnectToken,void (asio::error_code)> (declval<initiate_async_connect> (),token,peer_endpoint,declval<asio::error_code &> ())) asio::basic_socket::async_connect(const endpoint_type & peer_endpoint,ConnectToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 966–982

```
973 Объявляет — asio::error_code open_ec;
974 Если (!is_open())
976   Объявляет — const protocol_type protocol = peer_endpoint.protocol();
977   Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, open_ec)
980 Возвращает async_initiate<ConnectToken, void (asio::error_code)>( initiate_async_connect(this), token, peer_endpoint, open_ec)
```

<a id="sym-2072424"></a>

## asio::basic_socket::set_option

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1019 · function

```
void asio::basic_socket::set_option(const SettableSocketOption & option)
```

AST · строки 1019–1024

```
1021 Объявляет — asio::error_code ec;
1022 Вызывает impl_.get_service().set_option(impl_.get_implementation(), option, ec)
1023 Вызывает asio::detail::throw_error(ec, "set_option")
```

<a id="sym-2072425"></a>

## asio::basic_socket::set_option

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1066 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket::set_option(const SettableSocketOption & option,asio::error_code & ec)
```

AST · строки 1066–1071

```
1069 Вызывает impl_.get_service().set_option(impl_.get_implementation(), option, ec)
1070 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072426"></a>

## asio::basic_socket::get_option

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1109 · function

```
void asio::basic_socket::get_option(GettableSocketOption & option) const
```

AST · строки 1109–1114

```
1111 Объявляет — asio::error_code ec;
1112 Вызывает impl_.get_service().get_option(impl_.get_implementation(), option, ec)
1113 Вызывает asio::detail::throw_error(ec, "get_option")
```

<a id="sym-2072427"></a>

## asio::basic_socket::get_option

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1157 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket::get_option(GettableSocketOption & option,asio::error_code & ec) const
```

AST · строки 1157–1162

```
1160 Вызывает impl_.get_service().get_option(impl_.get_implementation(), option, ec)
1161 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072428"></a>

## asio::basic_socket::io_control

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1187 · function

```
void asio::basic_socket::io_control(IoControlCommand & command)
```

AST · строки 1187–1192

```
1189 Объявляет — asio::error_code ec;
1190 Вызывает impl_.get_service().io_control(impl_.get_implementation(), command, ec)
1191 Вызывает asio::detail::throw_error(ec, "io_control")
```

<a id="sym-2072429"></a>

## asio::basic_socket::io_control

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1222 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket::io_control(IoControlCommand & command,asio::error_code & ec)
```

AST · строки 1222–1227

```
1225 Вызывает impl_.get_service().io_control(impl_.get_implementation(), command, ec)
1226 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072430"></a>

## asio::basic_socket::non_blocking

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1240 · function

```
bool asio::basic_socket::non_blocking() const
```

AST · строки 1240–1243

```
1242 Возвращает impl_.get_service().non_blocking(impl_.get_implementation())
```

<a id="sym-2072431"></a>

## asio::basic_socket::non_blocking

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1258 · function

```
void asio::basic_socket::non_blocking(bool mode)
```

AST · строки 1258–1263

```
1260 Объявляет — asio::error_code ec;
1261 Вызывает impl_.get_service().non_blocking(impl_.get_implementation(), mode, ec)
1262 Вызывает asio::detail::throw_error(ec, "non_blocking")
```

<a id="sym-2072432"></a>

## asio::basic_socket::non_blocking

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1278 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket::non_blocking(bool mode,asio::error_code & ec)
```

AST · строки 1278–1283

```
1281 Вызывает impl_.get_service().non_blocking(impl_.get_implementation(), mode, ec)
1282 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072433"></a>

## asio::basic_socket::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1369 · function

```
bool asio::basic_socket::native_non_blocking() const
```

AST · строки 1369–1372

```
1371 Возвращает impl_.get_service().native_non_blocking(impl_.get_implementation())
```

<a id="sym-2072434"></a>

## asio::basic_socket::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1459 · function

```
void asio::basic_socket::native_non_blocking(bool mode)
```

AST · строки 1459–1465

```
1461 Объявляет — asio::error_code ec;
1462 Вызывает impl_.get_service().native_non_blocking( impl_.get_implementation(), mode, ec)
1464 Вызывает asio::detail::throw_error(ec, "native_non_blocking")
```

<a id="sym-2072435"></a>

## asio::basic_socket::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1552 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket::native_non_blocking(bool mode,asio::error_code & ec)
```

AST · строки 1552–1558

```
1555 Вызывает impl_.get_service().native_non_blocking( impl_.get_implementation(), mode, ec)
1557 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072436"></a>

## asio::basic_socket::local_endpoint

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1575 · function

```
endpoint_type asio::basic_socket::local_endpoint() const
```

AST · строки 1575–1582

```
1577 Объявляет — asio::error_code ec;
1578 Объявляет — endpoint_type ep = impl_.get_service().local_endpoint( impl_.get_implementation(), ec);
1580 Вызывает asio::detail::throw_error(ec, "local_endpoint")
1581 Возвращает ep
```

<a id="sym-2072437"></a>

## asio::basic_socket::local_endpoint

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1605 · function

```
endpoint_type asio::basic_socket::local_endpoint(asio::error_code & ec) const
```

AST · строки 1605–1608

```
1607 Возвращает impl_.get_service().local_endpoint(impl_.get_implementation(), ec)
```

<a id="sym-2072438"></a>

## asio::basic_socket::remote_endpoint

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1625 · function

```
endpoint_type asio::basic_socket::remote_endpoint() const
```

AST · строки 1625–1632

```
1627 Объявляет — asio::error_code ec;
1628 Объявляет — endpoint_type ep = impl_.get_service().remote_endpoint( impl_.get_implementation(), ec);
1630 Вызывает asio::detail::throw_error(ec, "remote_endpoint")
1631 Возвращает ep
```

<a id="sym-2072439"></a>

## asio::basic_socket::remote_endpoint

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1655 · function

```
endpoint_type asio::basic_socket::remote_endpoint(asio::error_code & ec) const
```

AST · строки 1655–1658

```
1657 Возвращает impl_.get_service().remote_endpoint(impl_.get_implementation(), ec)
```

<a id="sym-2072440"></a>

## asio::basic_socket::shutdown

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1677 · function

```
void asio::basic_socket::shutdown(shutdown_type what)
```

AST · строки 1677–1682

```
1679 Объявляет — asio::error_code ec;
1680 Вызывает impl_.get_service().shutdown(impl_.get_implementation(), what, ec)
1681 Вызывает asio::detail::throw_error(ec, "shutdown")
```

<a id="sym-2072441"></a>

## asio::basic_socket::shutdown

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1706 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket::shutdown(shutdown_type what,asio::error_code & ec)
```

AST · строки 1706–1711

```
1709 Вызывает impl_.get_service().shutdown(impl_.get_implementation(), what, ec)
1710 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072442"></a>

## asio::basic_socket::wait

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1729 · function

```
void asio::basic_socket::wait(wait_type w)
```

AST · строки 1729–1734

```
1731 Объявляет — asio::error_code ec;
1732 Вызывает impl_.get_service().wait(impl_.get_implementation(), w, ec)
1733 Вызывает asio::detail::throw_error(ec, "wait")
```

<a id="sym-2072443"></a>

## asio::basic_socket::wait

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1755 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket::wait(wait_type w,asio::error_code & ec)
```

AST · строки 1755–1759

```
1757 Вызывает impl_.get_service().wait(impl_.get_implementation(), w, ec)
1758 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072444"></a>

## asio::basic_socket::async_wait

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1817 · function

```
decltype(async_initiate<WaitToken,void (asio::error_code)> (declval<initiate_async_wait> (),token,w)) asio::basic_socket::async_wait(wait_type w,WaitToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1817–1825

```
1823 Возвращает async_initiate<WaitToken, void (asio::error_code)>( initiate_async_wait(this), token, w)
```

<a id="sym-2072445"></a>

## asio::basic_socket::~basic_socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1833 · function

```
asio::basic_socket::~basic_socket()
```

AST · строки 1833–1835

```
1834 Пустое тело функции.
```

<a id="sym-2072446"></a>

## asio::basic_socket::basic_socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1853 · prototype

```
asio::basic_socket::basic_socket(const basic_socket &)
```

Явное объявление · строки 1853–1853

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072447"></a>

## asio::basic_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1854 · prototype

```
basic_socket & asio::basic_socket::operator =(const basic_socket &)
```

Явное объявление · строки 1854–1854

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072448"></a>

## asio::basic_socket::initiate_async_connect::initiate_async_connect

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1861 · function

```
asio::basic_socket::initiate_async_connect::initiate_async_connect(basic_socket * self)
```

AST · строки 1861–1864

```
1862 Инициализирует — : self_(self)
1863 Пустое тело функции.
```

<a id="sym-2072449"></a>

## asio::basic_socket::initiate_async_connect::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1866 · function

```
const executor_type & asio::basic_socket::initiate_async_connect::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1866–1869

```
1868 Возвращает self_->get_executor()
```

<a id="sym-2072450"></a>

## asio::basic_socket::initiate_async_connect::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1872 · function

```
void asio::basic_socket::initiate_async_connect::operator ()(ConnectHandler && handler,const endpoint_type & peer_endpoint,const asio::error_code & open_ec) const
```

AST с фрагментами · строки 1872–1893

```
1878 Вызывает ASIO_CONNECT_HANDLER_CHECK(ConnectHandler, handler)
1878 Операция — type_check
1880 Если (open_ec)
1882   Вызывает asio::post(self_->impl_.get_executor(), asio::detail::bind_handler( static_cast<ConnectHandler&&>(handler), open_ec))
1886 Иначе
1888   Объявляет — detail::non_const_lvalue<ConnectHandler> handler2(handler);
1889   Вызывает self_->impl_.get_service().async_connect( self_->impl_.get_implementation(), peer_endpoint, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072451"></a>

## asio::basic_socket::initiate_async_wait::initiate_async_wait

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1904 · function

```
asio::basic_socket::initiate_async_wait::initiate_async_wait(basic_socket * self)
```

AST · строки 1904–1907

```
1905 Инициализирует — : self_(self)
1906 Пустое тело функции.
```

<a id="sym-2072452"></a>

## asio::basic_socket::initiate_async_wait::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1909 · function

```
const executor_type & asio::basic_socket::initiate_async_wait::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1909–1912

```
1911 Возвращает self_->get_executor()
```

<a id="sym-2072453"></a>

## asio::basic_socket::initiate_async_wait::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_socket.hpp, строка 1915 · function

```
void asio::basic_socket::initiate_async_wait::operator ()(WaitHandler && handler,wait_type w) const
```

AST с фрагментами · строки 1915–1925

```
1919 Вызывает ASIO_WAIT_HANDLER_CHECK(WaitHandler, handler)
1919 Операция — type_check
1921 Объявляет — detail::non_const_lvalue<WaitHandler> handler2(handler);
1922 Вызывает self_->impl_.get_service().async_wait( self_->impl_.get_implementation(), w, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072454"></a>

## asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 134 · function

```
asio::basic_socket_acceptor::basic_socket_acceptor(const executor_type & ex)
```

AST · строки 134–137

```
135 Инициализирует — : impl_(0, ex)
136 Пустое тело функции.
```

<a id="sym-2072455"></a>

## asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 150 · function

```
asio::basic_socket_acceptor::basic_socket_acceptor(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 150–156

```
154 Инициализирует — : impl_(0, 0, context)
155 Пустое тело функции.
```

<a id="sym-2072456"></a>

## asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 170 · function

```
asio::basic_socket_acceptor::basic_socket_acceptor(const executor_type & ex,const protocol_type & protocol)
```

AST · строки 170–176

```
171 Инициализирует — : impl_(0, ex)
173 Объявляет — asio::error_code ec;
174 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
175 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072457"></a>

## asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 191 · function

```
asio::basic_socket_acceptor::basic_socket_acceptor(ExecutionContext & context,const protocol_type & protocol,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 191–202

```
197 Инициализирует — : impl_(0, 0, context)
199 Объявляет — asio::error_code ec;
200 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
201 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072458"></a>

## asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 231 · function

```
asio::basic_socket_acceptor::basic_socket_acceptor(const executor_type & ex,const endpoint_type & endpoint,bool reuse_addr=true)
```

AST · строки 231–250

```
233 Инициализирует — : impl_(0, ex)
235 Объявляет — asio::error_code ec;
236 Объявляет — const protocol_type protocol = endpoint.protocol();
237 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
238 Вызывает asio::detail::throw_error(ec, "open")
239 Если (reuse_addr)
241   Вызывает impl_.get_service().set_option(impl_.get_implementation(), socket_base::reuse_address(true), ec)
243   Вызывает asio::detail::throw_error(ec, "set_option")
245 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
246 Вызывает asio::detail::throw_error(ec, "bind")
247 Вызывает impl_.get_service().listen(impl_.get_implementation(), socket_base::max_listen_connections, ec)
249 Вызывает asio::detail::throw_error(ec, "listen")
```

<a id="sym-2072459"></a>

## asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 280 · function

```
asio::basic_socket_acceptor::basic_socket_acceptor(ExecutionContext & context,const endpoint_type & endpoint,bool reuse_addr=true,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 280–302

```
285 Инициализирует — : impl_(0, 0, context)
287 Объявляет — asio::error_code ec;
288 Объявляет — const protocol_type protocol = endpoint.protocol();
289 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
290 Вызывает asio::detail::throw_error(ec, "open")
291 Если (reuse_addr)
293   Вызывает impl_.get_service().set_option(impl_.get_implementation(), socket_base::reuse_address(true), ec)
295   Вызывает asio::detail::throw_error(ec, "set_option")
297 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
298 Вызывает asio::detail::throw_error(ec, "bind")
299 Вызывает impl_.get_service().listen(impl_.get_implementation(), socket_base::max_listen_connections, ec)
301 Вызывает asio::detail::throw_error(ec, "listen")
```

<a id="sym-2072460"></a>

## asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 319 · function

```
asio::basic_socket_acceptor::basic_socket_acceptor(const executor_type & ex,const protocol_type & protocol,const native_handle_type & native_acceptor)
```

AST · строки 319–327

```
321 Инициализирует — : impl_(0, ex)
323 Объявляет — asio::error_code ec;
324 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_acceptor, ec)
326 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072461"></a>

## asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 345 · function

```
asio::basic_socket_acceptor::basic_socket_acceptor(ExecutionContext & context,const protocol_type & protocol,const native_handle_type & native_acceptor,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 345–356

```
350 Инициализирует — : impl_(0, 0, context)
352 Объявляет — asio::error_code ec;
353 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_acceptor, ec)
355 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072462"></a>

## asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 369 · function

```
asio::basic_socket_acceptor::basic_socket_acceptor(basic_socket_acceptor && other)
```

AST · строки 369–372

```
370 Инициализирует — : impl_(std::move(other.impl_))
371 Пустое тело функции.
```

<a id="sym-2072463"></a>

## asio::basic_socket_acceptor::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 385 · function

```
basic_socket_acceptor & asio::basic_socket_acceptor::operator =(basic_socket_acceptor && other)
```

Границы Ctags · строки 385–389

```
387 Записывает в impl_ значение std::move(other.impl_)
388 Возвращает *this
```

<a id="sym-2072464"></a>

## asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 408 · function

```
asio::basic_socket_acceptor::basic_socket_acceptor(basic_socket_acceptor<Protocol1,Executor1> && other,constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 408–415

```
413 Инициализирует — : impl_(std::move(other.impl_))
414 Пустое тело функции.
```

<a id="sym-2072465"></a>

## asio::basic_socket_acceptor::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 434 · function

```
constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value,basic_socket_acceptor &> asio::basic_socket_acceptor::operator =(basic_socket_acceptor<Protocol1,Executor1> && other)
```

AST · строки 434–439

```
436 Объявляет — basic_socket_acceptor tmp(std::move(other));
437 Записывает в impl_ значение std::move(tmp.impl_)
438 Возвращает *this
```

<a id="sym-2072466"></a>

## asio::basic_socket_acceptor::~basic_socket_acceptor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 447 · function

```
asio::basic_socket_acceptor::~basic_socket_acceptor()
```

AST · строки 447–449

```
448 Пустое тело функции.
```

<a id="sym-2072467"></a>

## asio::basic_socket_acceptor::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 452 · function

```
const executor_type & asio::basic_socket_acceptor::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 452–455

```
454 Возвращает impl_.get_executor()
```

<a id="sym-2072468"></a>

## asio::basic_socket_acceptor::open

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 472 · function

```
void asio::basic_socket_acceptor::open(const protocol_type & protocol=protocol_type ())
```

AST · строки 472–477

```
474 Объявляет — asio::error_code ec;
475 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
476 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072469"></a>

## asio::basic_socket_acceptor::open

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 499 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::open(const protocol_type & protocol,asio::error_code & ec)
```

AST · строки 499–504

```
502 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
503 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072470"></a>

## asio::basic_socket_acceptor::assign

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 516 · function

```
void asio::basic_socket_acceptor::assign(const protocol_type & protocol,const native_handle_type & native_acceptor)
```

AST · строки 516–523

```
519 Объявляет — asio::error_code ec;
520 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_acceptor, ec)
522 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072471"></a>

## asio::basic_socket_acceptor::assign

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 535 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::assign(const protocol_type & protocol,const native_handle_type & native_acceptor,asio::error_code & ec)
```

AST · строки 535–541

```
538 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_acceptor, ec)
540 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072472"></a>

## asio::basic_socket_acceptor::is_open

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 544 · function

```
bool asio::basic_socket_acceptor::is_open() const
```

AST · строки 544–547

```
546 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-2072473"></a>

## asio::basic_socket_acceptor::bind

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 567 · function

```
void asio::basic_socket_acceptor::bind(const endpoint_type & endpoint)
```

AST · строки 567–572

```
569 Объявляет — asio::error_code ec;
570 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
571 Вызывает asio::detail::throw_error(ec, "bind")
```

<a id="sym-2072474"></a>

## asio::basic_socket_acceptor::bind

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 597 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::bind(const endpoint_type & endpoint,asio::error_code & ec)
```

AST · строки 597–602

```
600 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
601 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072475"></a>

## asio::basic_socket_acceptor::listen

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 614 · function

```
void asio::basic_socket_acceptor::listen(int backlog=socket_base::max_listen_connections)
```

AST · строки 614–619

```
616 Объявляет — asio::error_code ec;
617 Вызывает impl_.get_service().listen(impl_.get_implementation(), backlog, ec)
618 Вызывает asio::detail::throw_error(ec, "listen")
```

<a id="sym-2072476"></a>

## asio::basic_socket_acceptor::listen

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 643 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::listen(int backlog,asio::error_code & ec)
```

AST · строки 643–647

```
645 Вызывает impl_.get_service().listen(impl_.get_implementation(), backlog, ec)
646 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072477"></a>

## asio::basic_socket_acceptor::close

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 659 · function

```
void asio::basic_socket_acceptor::close()
```

AST · строки 659–664

```
661 Объявляет — asio::error_code ec;
662 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
663 Вызывает asio::detail::throw_error(ec, "close")
```

<a id="sym-2072478"></a>

## asio::basic_socket_acceptor::close

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 688 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::close(asio::error_code & ec)
```

AST · строки 688–692

```
690 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
691 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072479"></a>

## asio::basic_socket_acceptor::release

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 713 · function

```
native_handle_type asio::basic_socket_acceptor::release()
```

AST · строки 713–720

```
715 Объявляет — asio::error_code ec;
716 Объявляет — native_handle_type s = impl_.get_service().release( impl_.get_implementation(), ec);
718 Вызывает asio::detail::throw_error(ec, "release")
719 Возвращает s
```

<a id="sym-2072480"></a>

## asio::basic_socket_acceptor::release

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 741 · function

```
native_handle_type asio::basic_socket_acceptor::release(asio::error_code & ec)
```

AST · строки 741–744

```
743 Возвращает impl_.get_service().release(impl_.get_implementation(), ec)
```

<a id="sym-2072481"></a>

## asio::basic_socket_acceptor::native_handle

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 752 · function

```
native_handle_type asio::basic_socket_acceptor::native_handle()
```

AST · строки 752–755

```
754 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-2072482"></a>

## asio::basic_socket_acceptor::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 765 · function

```
void asio::basic_socket_acceptor::cancel()
```

AST · строки 765–770

```
767 Объявляет — asio::error_code ec;
768 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
769 Вызывает asio::detail::throw_error(ec, "cancel")
```

<a id="sym-2072483"></a>

## asio::basic_socket_acceptor::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 780 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::cancel(asio::error_code & ec)
```

AST · строки 780–784

```
782 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
783 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072484"></a>

## asio::basic_socket_acceptor::set_option

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 808 · function

```
void asio::basic_socket_acceptor::set_option(const SettableSocketOption & option)
```

AST · строки 808–813

```
810 Объявляет — asio::error_code ec;
811 Вызывает impl_.get_service().set_option(impl_.get_implementation(), option, ec)
812 Вызывает asio::detail::throw_error(ec, "set_option")
```

<a id="sym-2072485"></a>

## asio::basic_socket_acceptor::set_option

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 842 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::set_option(const SettableSocketOption & option,asio::error_code & ec)
```

AST · строки 842–847

```
845 Вызывает impl_.get_service().set_option(impl_.get_implementation(), option, ec)
846 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072486"></a>

## asio::basic_socket_acceptor::get_option

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 872 · function

```
void asio::basic_socket_acceptor::get_option(GettableSocketOption & option) const
```

AST · строки 872–877

```
874 Объявляет — asio::error_code ec;
875 Вызывает impl_.get_service().get_option(impl_.get_implementation(), option, ec)
876 Вызывает asio::detail::throw_error(ec, "get_option")
```

<a id="sym-2072487"></a>

## asio::basic_socket_acceptor::get_option

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 907 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::get_option(GettableSocketOption & option,asio::error_code & ec) const
```

AST · строки 907–912

```
910 Вызывает impl_.get_service().get_option(impl_.get_implementation(), option, ec)
911 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072488"></a>

## asio::basic_socket_acceptor::io_control

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 935 · function

```
void asio::basic_socket_acceptor::io_control(IoControlCommand & command)
```

AST · строки 935–940

```
937 Объявляет — asio::error_code ec;
938 Вызывает impl_.get_service().io_control(impl_.get_implementation(), command, ec)
939 Вызывает asio::detail::throw_error(ec, "io_control")
```

<a id="sym-2072489"></a>

## asio::basic_socket_acceptor::io_control

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 968 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::io_control(IoControlCommand & command,asio::error_code & ec)
```

AST · строки 968–973

```
971 Вызывает impl_.get_service().io_control(impl_.get_implementation(), command, ec)
972 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072490"></a>

## asio::basic_socket_acceptor::non_blocking

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 986 · function

```
bool asio::basic_socket_acceptor::non_blocking() const
```

AST · строки 986–989

```
988 Возвращает impl_.get_service().non_blocking(impl_.get_implementation())
```

<a id="sym-2072491"></a>

## asio::basic_socket_acceptor::non_blocking

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1004 · function

```
void asio::basic_socket_acceptor::non_blocking(bool mode)
```

AST · строки 1004–1009

```
1006 Объявляет — asio::error_code ec;
1007 Вызывает impl_.get_service().non_blocking(impl_.get_implementation(), mode, ec)
1008 Вызывает asio::detail::throw_error(ec, "non_blocking")
```

<a id="sym-2072492"></a>

## asio::basic_socket_acceptor::non_blocking

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1024 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::non_blocking(bool mode,asio::error_code & ec)
```

AST · строки 1024–1029

```
1027 Вызывает impl_.get_service().non_blocking(impl_.get_implementation(), mode, ec)
1028 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072493"></a>

## asio::basic_socket_acceptor::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1045 · function

```
bool asio::basic_socket_acceptor::native_non_blocking() const
```

AST · строки 1045–1048

```
1047 Возвращает impl_.get_service().native_non_blocking(impl_.get_implementation())
```

<a id="sym-2072494"></a>

## asio::basic_socket_acceptor::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1065 · function

```
void asio::basic_socket_acceptor::native_non_blocking(bool mode)
```

AST · строки 1065–1071

```
1067 Объявляет — asio::error_code ec;
1068 Вызывает impl_.get_service().native_non_blocking( impl_.get_implementation(), mode, ec)
1070 Вызывает asio::detail::throw_error(ec, "native_non_blocking")
```

<a id="sym-2072495"></a>

## asio::basic_socket_acceptor::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1088 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::native_non_blocking(bool mode,asio::error_code & ec)
```

AST · строки 1088–1094

```
1091 Вызывает impl_.get_service().native_non_blocking( impl_.get_implementation(), mode, ec)
1093 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072496"></a>

## asio::basic_socket_acceptor::local_endpoint

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1111 · function

```
endpoint_type asio::basic_socket_acceptor::local_endpoint() const
```

AST · строки 1111–1118

```
1113 Объявляет — asio::error_code ec;
1114 Объявляет — endpoint_type ep = impl_.get_service().local_endpoint( impl_.get_implementation(), ec);
1116 Вызывает asio::detail::throw_error(ec, "local_endpoint")
1117 Возвращает ep
```

<a id="sym-2072497"></a>

## asio::basic_socket_acceptor::local_endpoint

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1142 · function

```
endpoint_type asio::basic_socket_acceptor::local_endpoint(asio::error_code & ec) const
```

AST · строки 1142–1145

```
1144 Возвращает impl_.get_service().local_endpoint(impl_.get_implementation(), ec)
```

<a id="sym-2072498"></a>

## asio::basic_socket_acceptor::wait

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1163 · function

```
void asio::basic_socket_acceptor::wait(wait_type w)
```

AST · строки 1163–1168

```
1165 Объявляет — asio::error_code ec;
1166 Вызывает impl_.get_service().wait(impl_.get_implementation(), w, ec)
1167 Вызывает asio::detail::throw_error(ec, "wait")
```

<a id="sym-2072499"></a>

## asio::basic_socket_acceptor::wait

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1189 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::wait(wait_type w,asio::error_code & ec)
```

AST · строки 1189–1193

```
1191 Вызывает impl_.get_service().wait(impl_.get_implementation(), w, ec)
1192 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072500"></a>

## asio::basic_socket_acceptor::async_wait

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1253 · function

```
decltype(async_initiate<WaitToken,void (asio::error_code)> (declval<initiate_async_wait> (),token,w)) asio::basic_socket_acceptor::async_wait(wait_type w,WaitToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1253–1261

```
1259 Возвращает async_initiate<WaitToken, void (asio::error_code)>( initiate_async_wait(this), token, w)
```

<a id="sym-2072501"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1283 · function

```
void asio::basic_socket_acceptor::accept(basic_socket<Protocol1,Executor1> & peer,constraint_t<is_convertible<Protocol,Protocol1>::value>=0)
```

AST · строки 1283–1292

```
1288 Объявляет — asio::error_code ec;
1289 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, static_cast<endpoint_type*>(0), ec)
1291 Вызывает asio::detail::throw_error(ec, "accept")
```

<a id="sym-2072502"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1318 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::accept(basic_socket<Protocol1,Executor1> & peer,asio::error_code & ec,constraint_t<is_convertible<Protocol,Protocol1>::value>=0)
```

AST · строки 1318–1327

```
1324 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, static_cast<endpoint_type*>(0), ec)
1326 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072503"></a>

## asio::basic_socket_acceptor::async_accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1387 · function

```
decltype(async_initiate<AcceptToken,void (asio::error_code)> (declval<initiate_async_accept> (),token,& peer,static_cast<endpoint_type * > (0))) asio::basic_socket_acceptor::async_accept(basic_socket<Protocol1,Executor1> & peer,AcceptToken && token=default_completion_token_t<executor_type> (),constraint_t<is_convertible<Protocol,Protocol1>::value>=0)
```

AST · строки 1387–1400

```
1397 Возвращает async_initiate<AcceptToken, void (asio::error_code)>( initiate_async_accept(this), token, &peer, static_cast<endpoint_type*>(0))
```

<a id="sym-2072504"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1426 · function

```
void asio::basic_socket_acceptor::accept(basic_socket<protocol_type,Executor1> & peer,endpoint_type & peer_endpoint)
```

AST · строки 1426–1433

```
1429 Объявляет — asio::error_code ec;
1430 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
1432 Вызывает asio::detail::throw_error(ec, "accept")
```

<a id="sym-2072505"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1464 · function

```
ASIO_SYNC_OP_VOID asio::basic_socket_acceptor::accept(basic_socket<protocol_type,Executor1> & peer,endpoint_type & peer_endpoint,asio::error_code & ec)
```

AST · строки 1464–1470

```
1467 Вызывает impl_.get_service().accept( impl_.get_implementation(), peer, &peer_endpoint, ec)
1469 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072506"></a>

## asio::basic_socket_acceptor::async_accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1517 · function

```
decltype(async_initiate<AcceptToken,void (asio::error_code)> (declval<initiate_async_accept> (),token,& peer,& peer_endpoint)) asio::basic_socket_acceptor::async_accept(basic_socket<protocol_type,Executor1> & peer,endpoint_type & peer_endpoint,AcceptToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1517–1526

```
1524 Возвращает async_initiate<AcceptToken, void (asio::error_code)>( initiate_async_accept(this), token, &peer, &peer_endpoint)
```

<a id="sym-2072507"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1550 · function

```
Protocol::socket::rebind_executor::other asio::basic_socket_acceptor::accept()
```

AST · строки 1550–1558

```
1552 Объявляет — asio::error_code ec;
1553 Объявляет — typename Protocol::socket::template rebind_executor< executor_type>::other peer(impl_.get_executor());
1555 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, 0, ec)
1556 Вызывает asio::detail::throw_error(ec, "accept")
1557 Возвращает peer
```

<a id="sym-2072508"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1586 · function

```
Protocol::socket::rebind_executor::other asio::basic_socket_acceptor::accept(asio::error_code & ec)
```

AST · строки 1586–1592

```
1588 Объявляет — typename Protocol::socket::template rebind_executor< executor_type>::other peer(impl_.get_executor());
1590 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, 0, ec)
1591 Возвращает peer
```

<a id="sym-2072509"></a>

## asio::basic_socket_acceptor::async_accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1659 · function

```
decltype(async_initiate<MoveAcceptToken,void (asio::error_code,typename Protocol::socket::template rebind_executor<executor_type>::other)> (declval<initiate_async_move_accept> (),token,declval<const executor_type &> (),static_cast<endpoint_type * > (0),static_cast<typename Protocol::socket::template rebind_executor<executor_type>::other * > (0))) asio::basic_socket_acceptor::async_accept(MoveAcceptToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1659–1677

```
1670 Возвращает async_initiate<MoveAcceptToken, void (asio::error_code, typename Protocol::socket::template rebind_executor<executor_type>::other)>( initiate_async_move_accept(this), token, impl_.get_executor(), static_cast<endpoint_type*>(0), static_cast<typename Protocol::socket::template rebind_executor<executor_type>::other*>(0))
```

<a id="sym-2072510"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1704 · function

```
Protocol::socket::rebind_executor::other asio::basic_socket_acceptor::accept(const Executor1 & ex,constraint_t<is_executor<Executor1>::value||execution::is_executor<Executor1>::value>=0)
```

AST · строки 1704–1716

```
1710 Объявляет — asio::error_code ec;
1711 Объявляет — typename Protocol::socket::template rebind_executor<Executor1>::other peer(ex);
1713 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, 0, ec)
1714 Вызывает asio::detail::throw_error(ec, "accept")
1715 Возвращает peer
```

<a id="sym-2072511"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1744 · function

```
Protocol::socket::rebind_executor::other asio::basic_socket_acceptor::accept(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 1744–1755

```
1749 Объявляет — asio::error_code ec;
1750 Объявляет — typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other peer(context);
1752 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, 0, ec)
1753 Вызывает asio::detail::throw_error(ec, "accept")
1754 Возвращает peer
```

<a id="sym-2072512"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1787 · function

```
Protocol::socket::rebind_executor::other asio::basic_socket_acceptor::accept(const Executor1 & ex,asio::error_code & ec,constraint_t<is_executor<Executor1>::value||execution::is_executor<Executor1>::value>=0)
```

AST · строки 1787–1797

```
1793 Объявляет — typename Protocol::socket::template rebind_executor<Executor1>::other peer(ex);
1795 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, 0, ec)
1796 Возвращает peer
```

<a id="sym-2072513"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1830 · function

```
Protocol::socket::rebind_executor::other asio::basic_socket_acceptor::accept(ExecutionContext & context,asio::error_code & ec,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 1830–1839

```
1835 Объявляет — typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other peer(context);
1837 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, 0, ec)
1838 Возвращает peer
```

<a id="sym-2072514"></a>

## asio::basic_socket_acceptor::async_accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 1911 · function

```
decltype(async_initiate<MoveAcceptToken,void (asio::error_code,typename Protocol::socket::template rebind_executor<Executor1>::other)> (declval<initiate_async_move_accept> (),token,ex,static_cast<endpoint_type * > (0),static_cast<typename Protocol::socket::template rebind_executor<Executor1>::other * > (0))) asio::basic_socket_acceptor::async_accept(const Executor1 & ex,MoveAcceptToken && token=default_completion_token_t<executor_type> (),constraint_t<is_executor<Executor1>::value||execution::is_executor<Executor1>::value>=0)
```

AST · строки 1911–1935

```
1927 Возвращает async_initiate<MoveAcceptToken, void (asio::error_code, typename Protocol::socket::template rebind_executor< Executor1>::other)>( initiate_async_move_accept(this), token, ex, static_cast<endpoint_type*>(0), static_cast<typename Protocol::socket::template rebind_executor<Executor1>::other*>(0))
```

<a id="sym-2072515"></a>

## asio::basic_socket_acceptor::async_accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2005 · function

```
decltype(async_initiate<MoveAcceptToken,void (asio::error_code,typename Protocol::socket::template rebind_executor<typename ExecutionContext::executor_type>::other)> (declval<initiate_async_move_accept> (),token,context.get_executor (),static_cast<endpoint_type * > (0),static_cast<typename Protocol::socket::template rebind_executor<typename ExecutionContext::executor_type>::other * > (0))) asio::basic_socket_acceptor::async_accept(ExecutionContext & context,MoveAcceptToken && token=default_completion_token_t<executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 2005–2028

```
2020 Возвращает async_initiate<MoveAcceptToken, void (asio::error_code, typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other)>( initiate_async_move_accept(this), token, context.get_executor(), static_cast<endpoint_type*>(0), static_cast<typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other*>(0))
```

<a id="sym-2072516"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2055 · function

```
Protocol::socket::rebind_executor::other asio::basic_socket_acceptor::accept(endpoint_type & peer_endpoint)
```

AST · строки 2055–2064

```
2057 Объявляет — asio::error_code ec;
2058 Объявляет — typename Protocol::socket::template rebind_executor< executor_type>::other peer(impl_.get_executor());
2060 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
2062 Вызывает asio::detail::throw_error(ec, "accept")
2063 Возвращает peer
```

<a id="sym-2072517"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2096 · function

```
Protocol::socket::rebind_executor::other asio::basic_socket_acceptor::accept(endpoint_type & peer_endpoint,asio::error_code & ec)
```

AST · строки 2096–2103

```
2098 Объявляет — typename Protocol::socket::template rebind_executor< executor_type>::other peer(impl_.get_executor());
2100 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
2102 Возвращает peer
```

<a id="sym-2072518"></a>

## asio::basic_socket_acceptor::async_accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2176 · function

```
decltype(async_initiate<MoveAcceptToken,void (asio::error_code,typename Protocol::socket::template rebind_executor<executor_type>::other)> (declval<initiate_async_move_accept> (),token,declval<const executor_type &> (),& peer_endpoint,static_cast<typename Protocol::socket::template rebind_executor<executor_type>::other * > (0))) asio::basic_socket_acceptor::async_accept(endpoint_type & peer_endpoint,MoveAcceptToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 2176–2194

```
2187 Возвращает async_initiate<MoveAcceptToken, void (asio::error_code, typename Protocol::socket::template rebind_executor<executor_type>::other)>( initiate_async_move_accept(this), token, impl_.get_executor(), &peer_endpoint, static_cast<typename Protocol::socket::template rebind_executor<executor_type>::other*>(0))
```

<a id="sym-2072519"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2226 · function

```
Protocol::socket::rebind_executor::other asio::basic_socket_acceptor::accept(const Executor1 & ex,endpoint_type & peer_endpoint,constraint_t<is_executor<Executor1>::value||execution::is_executor<Executor1>::value>=0)
```

AST · строки 2226–2239

```
2232 Объявляет — asio::error_code ec;
2233 Объявляет — typename Protocol::socket::template rebind_executor<Executor1>::other peer(ex);
2235 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
2237 Вызывает asio::detail::throw_error(ec, "accept")
2238 Возвращает peer
```

<a id="sym-2072520"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2272 · function

```
Protocol::socket::rebind_executor::other asio::basic_socket_acceptor::accept(ExecutionContext & context,endpoint_type & peer_endpoint,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 2272–2284

```
2277 Объявляет — asio::error_code ec;
2278 Объявляет — typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other peer(context);
2280 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
2282 Вызывает asio::detail::throw_error(ec, "accept")
2283 Возвращает peer
```

<a id="sym-2072521"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2321 · function

```
Protocol::socket::rebind_executor::other asio::basic_socket_acceptor::accept(const executor_type & ex,endpoint_type & peer_endpoint,asio::error_code & ec,constraint_t<is_executor<Executor1>::value||execution::is_executor<Executor1>::value>=0)
```

AST · строки 2321–2333

```
2328 Объявляет — typename Protocol::socket::template rebind_executor<Executor1>::other peer(ex);
2330 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
2332 Возвращает peer
```

<a id="sym-2072522"></a>

## asio::basic_socket_acceptor::accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2371 · function

```
Protocol::socket::rebind_executor::other asio::basic_socket_acceptor::accept(ExecutionContext & context,endpoint_type & peer_endpoint,asio::error_code & ec,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 2371–2382

```
2377 Объявляет — typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other peer(context);
2379 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
2381 Возвращает peer
```

<a id="sym-2072523"></a>

## asio::basic_socket_acceptor::async_accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2460 · function

```
decltype(async_initiate<MoveAcceptToken,void (asio::error_code,typename Protocol::socket::template rebind_executor<Executor1>::other)> (declval<initiate_async_move_accept> (),token,ex,& peer_endpoint,static_cast<typename Protocol::socket::template rebind_executor<Executor1>::other * > (0))) asio::basic_socket_acceptor::async_accept(const Executor1 & ex,endpoint_type & peer_endpoint,MoveAcceptToken && token=default_completion_token_t<executor_type> (),constraint_t<is_executor<Executor1>::value||execution::is_executor<Executor1>::value>=0)
```

AST · строки 2460–2482

```
2475 Возвращает async_initiate<MoveAcceptToken, void (asio::error_code, typename Protocol::socket::template rebind_executor< Executor1>::other)>( initiate_async_move_accept(this), token, ex, &peer_endpoint, static_cast<typename Protocol::socket::template rebind_executor<Executor1>::other*>(0))
```

<a id="sym-2072524"></a>

## asio::basic_socket_acceptor::async_accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2558 · function

```
decltype(async_initiate<MoveAcceptToken,void (asio::error_code,typename Protocol::socket::template rebind_executor<typename ExecutionContext::executor_type>::other)> (declval<initiate_async_move_accept> (),token,context.get_executor (),& peer_endpoint,static_cast<typename Protocol::socket::template rebind_executor<typename ExecutionContext::executor_type>::other * > (0))) asio::basic_socket_acceptor::async_accept(ExecutionContext & context,endpoint_type & peer_endpoint,MoveAcceptToken && token=default_completion_token_t<executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 2558–2581

```
2573 Возвращает async_initiate<MoveAcceptToken, void (asio::error_code, typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other)>( initiate_async_move_accept(this), token, context.get_executor(), &peer_endpoint, static_cast<typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other*>(0))
```

<a id="sym-2072525"></a>

## asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2585 · prototype

```
asio::basic_socket_acceptor::basic_socket_acceptor(const basic_socket_acceptor &)
```

Явное объявление · строки 2585–2585

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072526"></a>

## asio::basic_socket_acceptor::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2586 · prototype

```
basic_socket_acceptor & asio::basic_socket_acceptor::operator =(const basic_socket_acceptor &)
```

Явное объявление · строки 2586–2586

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072527"></a>

## asio::basic_socket_acceptor::initiate_async_wait::initiate_async_wait

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2594 · function

```
asio::basic_socket_acceptor::initiate_async_wait::initiate_async_wait(basic_socket_acceptor * self)
```

AST · строки 2594–2597

```
2595 Инициализирует — : self_(self)
2596 Пустое тело функции.
```

<a id="sym-2072528"></a>

## asio::basic_socket_acceptor::initiate_async_wait::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2599 · function

```
const executor_type & asio::basic_socket_acceptor::initiate_async_wait::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2599–2602

```
2601 Возвращает self_->get_executor()
```

<a id="sym-2072529"></a>

## asio::basic_socket_acceptor::initiate_async_wait::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2605 · function

```
void asio::basic_socket_acceptor::initiate_async_wait::operator ()(WaitHandler && handler,wait_type w) const
```

AST с фрагментами · строки 2605–2615

```
2609 Вызывает ASIO_WAIT_HANDLER_CHECK(WaitHandler, handler)
2609 Операция — type_check
2611 Объявляет — detail::non_const_lvalue<WaitHandler> handler2(handler);
2612 Вызывает self_->impl_.get_service().async_wait( self_->impl_.get_implementation(), w, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072530"></a>

## asio::basic_socket_acceptor::initiate_async_accept::initiate_async_accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2626 · function

```
asio::basic_socket_acceptor::initiate_async_accept::initiate_async_accept(basic_socket_acceptor * self)
```

AST · строки 2626–2629

```
2627 Инициализирует — : self_(self)
2628 Пустое тело функции.
```

<a id="sym-2072531"></a>

## asio::basic_socket_acceptor::initiate_async_accept::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2631 · function

```
const executor_type & asio::basic_socket_acceptor::initiate_async_accept::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2631–2634

```
2633 Возвращает self_->get_executor()
```

<a id="sym-2072532"></a>

## asio::basic_socket_acceptor::initiate_async_accept::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2637 · function

```
void asio::basic_socket_acceptor::initiate_async_accept::operator ()(AcceptHandler && handler,basic_socket<Protocol1,Executor1> * peer,endpoint_type * peer_endpoint) const
```

AST с фрагментами · строки 2637–2649

```
2643 Вызывает ASIO_ACCEPT_HANDLER_CHECK(AcceptHandler, handler)
2643 Операция — type_check
2645 Объявляет — detail::non_const_lvalue<AcceptHandler> handler2(handler);
2646 Вызывает self_->impl_.get_service().async_accept( self_->impl_.get_implementation(), *peer, peer_endpoint, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072533"></a>

## asio::basic_socket_acceptor::initiate_async_move_accept::initiate_async_move_accept

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2660 · function

```
asio::basic_socket_acceptor::initiate_async_move_accept::initiate_async_move_accept(basic_socket_acceptor * self)
```

AST · строки 2660–2663

```
2661 Инициализирует — : self_(self)
2662 Пустое тело функции.
```

<a id="sym-2072534"></a>

## asio::basic_socket_acceptor::initiate_async_move_accept::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2665 · function

```
const executor_type & asio::basic_socket_acceptor::initiate_async_move_accept::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2665–2668

```
2667 Возвращает self_->get_executor()
```

<a id="sym-2072535"></a>

## asio::basic_socket_acceptor::initiate_async_move_accept::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_socket_acceptor.hpp, строка 2671 · function

```
void asio::basic_socket_acceptor::initiate_async_move_accept::operator ()(MoveAcceptHandler && handler,const Executor1 & peer_ex,endpoint_type * peer_endpoint,Socket *) const
```

AST с фрагментами · строки 2671–2683

```
2676 Вызывает ASIO_MOVE_ACCEPT_HANDLER_CHECK( MoveAcceptHandler, handler, Socket)
2677 Операция — type_check
2679 Объявляет — detail::non_const_lvalue<MoveAcceptHandler> handler2(handler);
2680 Вызывает self_->impl_.get_service().async_move_accept( self_->impl_.get_implementation(), peer_ex, peer_endpoint, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072536"></a>

## asio::detail::socket_iostream_base::socket_iostream_base

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 37 · function

```
asio::detail::socket_iostream_base::socket_iostream_base()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-2072537"></a>

## asio::detail::socket_iostream_base::socket_iostream_base

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 41 · function

```
asio::detail::socket_iostream_base::socket_iostream_base(socket_iostream_base && other)
```

AST · строки 41–44

```
42 Инициализирует — : streambuf_(std::move(other.streambuf_))
43 Пустое тело функции.
```

<a id="sym-2072538"></a>

## asio::detail::socket_iostream_base::socket_iostream_base

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 46 · function

```
asio::detail::socket_iostream_base::socket_iostream_base(basic_stream_socket<Protocol> s)
```

AST · строки 46–49

```
47 Инициализирует — : streambuf_(std::move(s))
48 Пустое тело функции.
```

<a id="sym-2072539"></a>

## asio::detail::socket_iostream_base::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 51 · function

```
socket_iostream_base & asio::detail::socket_iostream_base::operator =(socket_iostream_base && other)
```

Границы Ctags · строки 51–55

```
53 Записывает в streambuf_ значение std::move(other.streambuf_)
54 Возвращает *this
```

<a id="sym-2072540"></a>

## asio::basic_socket_iostream::basic_socket_iostream

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 137 · function

```
asio::basic_socket_iostream::basic_socket_iostream()
```

AST · строки 137–143

```
138 Инициализирует — : std::basic_iostream<char>( &this->detail::socket_iostream_base< Protocol, Clock, WaitTraits>::streambuf_)
142 Вызывает this->setf(std::ios_base::unitbuf)
```

<a id="sym-2072541"></a>

## asio::basic_socket_iostream::basic_socket_iostream

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 146 · function

```
asio::basic_socket_iostream::basic_socket_iostream(basic_stream_socket<protocol_type> s)
```

AST · строки 146–154

```
147 Инициализирует — : detail::socket_iostream_base< Protocol, Clock, WaitTraits>(std::move(s)), std::basic_iostream<char>( &this->detail::socket_iostream_base< Protocol, Clock, WaitTraits>::streambuf_)
153 Вызывает this->setf(std::ios_base::unitbuf)
```

<a id="sym-2072542"></a>

## asio::basic_socket_iostream::basic_socket_iostream

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 157 · function

```
asio::basic_socket_iostream::basic_socket_iostream(basic_socket_iostream && other)
```

AST · строки 157–164

```
158 Инициализирует — : detail::socket_iostream_base< Protocol, Clock, WaitTraits>(std::move(other)), std::basic_iostream<char>(std::move(other))
162 Вызывает this->set_rdbuf(&this->detail::socket_iostream_base< Protocol, Clock, WaitTraits>::streambuf_)
```

<a id="sym-2072543"></a>

## asio::basic_socket_iostream::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 167 · function

```
basic_socket_iostream & asio::basic_socket_iostream::operator =(basic_socket_iostream && other)
```

Границы Ctags · строки 167–173

```
169 Вызывает std::basic_iostream<char>::operator=(std::move(other))
170 Вызывает detail::socket_iostream_base< Protocol, Clock, WaitTraits>::operator=(std::move(other))
172 Возвращает *this
```

<a id="sym-2072544"></a>

## asio::basic_socket_iostream::basic_socket_iostream

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 182 · function

```
asio::basic_socket_iostream::basic_socket_iostream(T...x)
```

AST · строки 182–190

```
183 Инициализирует — : std::basic_iostream<char>( &this->detail::socket_iostream_base< Protocol, Clock, WaitTraits>::streambuf_)
187 Вызывает this->setf(std::ios_base::unitbuf)
188 Если (rdbuf()->connect(x...) == 0)
189   Вызывает this->setstate(std::ios_base::failbit)
```

<a id="sym-2072545"></a>

## asio::basic_socket_iostream::connect

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 199 · function

```
void asio::basic_socket_iostream::connect(T...x)
```

AST · строки 199–203

```
201 Если (rdbuf()->connect(x...) == 0)
202   Вызывает this->setstate(std::ios_base::failbit)
```

<a id="sym-2072546"></a>

## asio::basic_socket_iostream::close

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 206 · function

```
void asio::basic_socket_iostream::close()
```

AST · строки 206–210

```
208 Если (rdbuf()->close() == 0)
209   Вызывает this->setstate(std::ios_base::failbit)
```

<a id="sym-2072547"></a>

## asio::basic_socket_iostream::rdbuf

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 213 · function

```
basic_socket_streambuf<Protocol,Clock,WaitTraits> * asio::basic_socket_iostream::rdbuf() const
```

AST · строки 213–218

```
215 Возвращает const_cast<basic_socket_streambuf<Protocol, Clock, WaitTraits>*>( &this->detail::socket_iostream_base< Protocol, Clock, WaitTraits>::streambuf_)
```

<a id="sym-2072548"></a>

## asio::basic_socket_iostream::socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 221 · function

```
basic_socket<Protocol> & asio::basic_socket_iostream::socket()
```

Границы Ctags · строки 221–224

```
223 Возвращает rdbuf()->socket()
```

<a id="sym-2072549"></a>

## asio::basic_socket_iostream::error

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 238 · function

```
const asio::error_code & asio::basic_socket_iostream::error() const
```

Границы Ctags · строки 238–241

```
240 Возвращает rdbuf()->error()
```

<a id="sym-2072550"></a>

## asio::basic_socket_iostream::expires_at

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 249 · function

```
time_point asio::basic_socket_iostream::expires_at() const
```

AST · строки 249–252

```
251 Возвращает rdbuf()->expires_at()
```

<a id="sym-2072551"></a>

## asio::basic_socket_iostream::expiry

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 259 · function

```
time_point asio::basic_socket_iostream::expiry() const
```

AST · строки 259–262

```
261 Возвращает rdbuf()->expiry()
```

<a id="sym-2072552"></a>

## asio::basic_socket_iostream::expires_at

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 273 · function

```
void asio::basic_socket_iostream::expires_at(const time_point & expiry_time)
```

AST · строки 273–276

```
275 Вызывает rdbuf()->expires_at(expiry_time)
```

<a id="sym-2072553"></a>

## asio::basic_socket_iostream::expires_after

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 287 · function

```
void asio::basic_socket_iostream::expires_after(const duration & expiry_time)
```

AST · строки 287–290

```
289 Вызывает rdbuf()->expires_after(expiry_time)
```

<a id="sym-2072554"></a>

## asio::basic_socket_iostream::expires_from_now

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 297 · function

```
duration asio::basic_socket_iostream::expires_from_now() const
```

AST · строки 297–300

```
299 Возвращает rdbuf()->expires_from_now()
```

<a id="sym-2072555"></a>

## asio::basic_socket_iostream::expires_from_now

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 312 · function

```
void asio::basic_socket_iostream::expires_from_now(const duration & expiry_time)
```

AST · строки 312–315

```
314 Вызывает rdbuf()->expires_from_now(expiry_time)
```

<a id="sym-2072556"></a>

## asio::basic_socket_iostream::basic_socket_iostream

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 320 · prototype

```
asio::basic_socket_iostream::basic_socket_iostream(const basic_socket_iostream &)
```

Явное объявление · строки 320–320

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072557"></a>

## asio::basic_socket_iostream::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_socket_iostream.hpp, строка 321 · prototype

```
basic_socket_iostream & asio::basic_socket_iostream::operator =(const basic_socket_iostream &)
```

Явное объявление · строки 321–321

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072558"></a>

## asio::detail::socket_streambuf_io_context::socket_streambuf_io_context

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 50 · function

```
asio::detail::socket_streambuf_io_context::socket_streambuf_io_context(io_context * ctx)
```

AST · строки 50–53

```
51 Инициализирует — : default_io_context_(ctx)
52 Пустое тело функции.
```

<a id="sym-2072559"></a>

## asio::detail::socket_streambuf_buffers::socket_streambuf_buffers

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 66 · function

```
asio::detail::socket_streambuf_buffers::socket_streambuf_buffers()
```

AST · строки 66–70

```
67 Инициализирует — : get_buffer_(buffer_size), put_buffer_(buffer_size)
69 Пустое тело функции.
```

<a id="sym-2072560"></a>

## asio::basic_socket_streambuf::basic_socket_streambuf

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 160 · function

```
asio::basic_socket_streambuf::basic_socket_streambuf()
```

AST · строки 160–166

```
161 Инициализирует — : detail::socket_streambuf_io_context(new io_context), basic_socket<Protocol>(*default_io_context_), expiry_time_(max_expiry_time())
165 Вызывает init_buffers()
```

<a id="sym-2072561"></a>

## asio::basic_socket_streambuf::basic_socket_streambuf

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 169 · function

```
asio::basic_socket_streambuf::basic_socket_streambuf(basic_stream_socket<protocol_type> s)
```

AST · строки 169–175

```
170 Инициализирует — : detail::socket_streambuf_io_context(0), basic_socket<Protocol>(std::move(s)), expiry_time_(max_expiry_time())
174 Вызывает init_buffers()
```

<a id="sym-2072562"></a>

## asio::basic_socket_streambuf::basic_socket_streambuf

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 178 · function

```
asio::basic_socket_streambuf::basic_socket_streambuf(basic_socket_streambuf && other)
```

AST · строки 178–191

```
179 Инициализирует — : detail::socket_streambuf_io_context(other), basic_socket<Protocol>(std::move(other.socket())), ec_(other.ec_), expiry_time_(other.expiry_time_)
184 Вызывает get_buffer_.swap(other.get_buffer_)
185 Вызывает put_buffer_.swap(other.put_buffer_)
186 Вызывает setg(other.eback(), other.gptr(), other.egptr())
187 Вызывает setp(other.pptr(), other.epptr())
188 Записывает в other.ec_ значение asio::error_code()
189 Записывает в other.expiry_time_ значение max_expiry_time()
190 Вызывает other.init_buffers()
```

<a id="sym-2072563"></a>

## asio::basic_socket_streambuf::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 194 · function

```
basic_socket_streambuf & asio::basic_socket_streambuf::operator =(basic_socket_streambuf && other)
```

Границы Ctags · строки 194–210

```
196 Вызывает this->close()
197 Записывает в socket() значение std::move(other.socket())
198 Вызывает detail::socket_streambuf_io_context::operator=(other)
199 Записывает в ec_ значение other.ec_
200 Записывает в expiry_time_ значение other.expiry_time_
201 Вызывает get_buffer_.swap(other.get_buffer_)
202 Вызывает put_buffer_.swap(other.put_buffer_)
203 Вызывает setg(other.eback(), other.gptr(), other.egptr())
204 Вызывает setp(other.pptr(), other.epptr())
205 Записывает в other.ec_ значение asio::error_code()
206 Записывает в other.expiry_time_ значение max_expiry_time()
207 Вызывает other.put_buffer_.resize(buffer_size)
208 Вызывает other.init_buffers()
209 Возвращает *this
```

<a id="sym-2072564"></a>

## asio::basic_socket_streambuf::~basic_socket_streambuf

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 213 · function

```
asio::basic_socket_streambuf::~basic_socket_streambuf()
```

AST · строки 213–217

```
215 Если (pptr() != pbase())
216   Вызывает overflow(traits_type::eof())
```

<a id="sym-2072565"></a>

## asio::basic_socket_streambuf::connect

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 226 · function

```
basic_socket_streambuf * asio::basic_socket_streambuf::connect(const endpoint_type & endpoint)
```

AST · строки 226–232

```
228 Вызывает init_buffers()
229 Записывает в ec_ значение asio::error_code()
230 Вызывает this->connect_to_endpoints(&endpoint, &endpoint + 1)
231 Возвращает !ec_ ? this : 0
```

<a id="sym-2072566"></a>

## asio::basic_socket_streambuf::connect

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 244 · function

```
basic_socket_streambuf * asio::basic_socket_streambuf::connect(T...x)
```

AST · строки 244–251

```
246 Вызывает init_buffers()
247 Операция — typedef typename Protocol::resolver resolver_type;
248 Объявляет — resolver_type resolver(socket().get_executor());
249 Вызывает connect_to_endpoints(resolver.resolve(x..., ec_))
250 Возвращает !ec_ ? this : 0
```

<a id="sym-2072567"></a>

## asio::basic_socket_streambuf::close

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 258 · function

```
basic_socket_streambuf * asio::basic_socket_streambuf::close()
```

AST · строки 258–265

```
260 Вызывает sync()
261 Вызывает socket().close(ec_)
262 Если (!ec_)
263   Вызывает init_buffers()
264 Возвращает !ec_ ? this : 0
```

<a id="sym-2072568"></a>

## asio::basic_socket_streambuf::socket

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 268 · function

```
basic_socket<Protocol> & asio::basic_socket_streambuf::socket()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 268–271

```
270 Возвращает *this
```

<a id="sym-2072569"></a>

## asio::basic_socket_streambuf::error

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 278 · function

```
const asio::error_code & asio::basic_socket_streambuf::error() const
```

Границы Ctags · строки 278–281

```
280 Возвращает ec_
```

<a id="sym-2072570"></a>

## asio::basic_socket_streambuf::puberror

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 290 · function

```
const asio::error_code & asio::basic_socket_streambuf::puberror() const
```

Возвращает результат error без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 290–293

```
292 Возвращает error()
```

<a id="sym-2072571"></a>

## asio::basic_socket_streambuf::expires_at

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 301 · function

```
time_point asio::basic_socket_streambuf::expires_at() const
```

AST · строки 301–304

```
303 Возвращает expiry_time_
```

<a id="sym-2072572"></a>

## asio::basic_socket_streambuf::expiry

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 312 · function

```
time_point asio::basic_socket_streambuf::expiry() const
```

AST · строки 312–315

```
314 Возвращает expiry_time_
```

<a id="sym-2072573"></a>

## asio::basic_socket_streambuf::expires_at

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 326 · function

```
void asio::basic_socket_streambuf::expires_at(const time_point & expiry_time)
```

Выполняет присваивание expiry_time_ из expiry_time. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 326–329

```
328 Записывает в expiry_time_ значение expiry_time
```

<a id="sym-2072574"></a>

## asio::basic_socket_streambuf::expires_after

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 340 · function

```
void asio::basic_socket_streambuf::expires_after(const duration & expiry_time)
```

AST · строки 340–343

```
342 Записывает в expiry_time_ значение traits_helper::add(traits_helper::now(), expiry_time)
```

<a id="sym-2072575"></a>

## asio::basic_socket_streambuf::expires_from_now

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 351 · function

```
duration asio::basic_socket_streambuf::expires_from_now() const
```

AST · строки 351–354

```
353 Возвращает traits_helper::subtract(expires_at(), traits_helper::now())
```

<a id="sym-2072576"></a>

## asio::basic_socket_streambuf::expires_from_now

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 366 · function

```
void asio::basic_socket_streambuf::expires_from_now(const duration & expiry_time)
```

AST · строки 366–369

```
368 Записывает в expiry_time_ значение traits_helper::add(traits_helper::now(), expiry_time)
```

<a id="sym-2072577"></a>

## asio::basic_socket_streambuf::underflow

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 373 · function

```
int_type asio::basic_socket_streambuf::underflow()
```

AST · строки 373–425

```
375 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
376   Записывает в ec_ значение asio::error::operation_not_supported
377   Возвращает traits_type::eof()
378   Ветка препроцессора — #else // defined(ASIO_WINDOWS_RUNTIME)
379     Если (gptr() != egptr())
380       Возвращает traits_type::eof()
382     Цикл — for (;;)
385       Если (traits_helper::less_than(expiry_time_, traits_helper::now()))
387         Записывает в ec_ значение asio::error::timed_out
388         Возвращает traits_type::eof()
392       Если (!socket().native_non_blocking())
393         Вызывает socket().native_non_blocking(true, ec_)
394       Объявляет — detail::buffer_sequence_adapter<mutable_buffer, mutable_buffer> bufs(asio::buffer(get_buffer_) + putback_max);
396       Объявляет — detail::signed_size_type bytes = detail::socket_ops::recv( socket().native_handle(), bufs.buffers(), bufs.count(), 0, ec_);
400       Если (bytes > 0)
402         Вызывает setg(&get_buffer_[0], &get_buffer_[0] + putback_max, &get_buffer_[0] + putback_max + bytes)
404         Возвращает traits_type::to_int_type(*gptr())
408       Если (bytes == 0)
410         Записывает в ec_ значение asio::error::eof
411         Возвращает traits_type::eof()
415       Если (ec_ != asio::error::would_block && ec_ != asio::error::try_again)
417         Возвращает traits_type::eof()
420       Если (detail::socket_ops::poll_read( socket().native_handle(), 0, timeout(), ec_) < 0)
422         Возвращает traits_type::eof()
```

<a id="sym-2072578"></a>

## asio::basic_socket_streambuf::overflow

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 427 · function

```
int_type asio::basic_socket_streambuf::overflow(int_type c)
```

AST · строки 427–499

```
429 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
430   Записывает в ec_ значение asio::error::operation_not_supported
431   Возвращает traits_type::eof()
432   Ветка препроцессора — #else // defined(ASIO_WINDOWS_RUNTIME)
433     Объявляет — char_type ch = traits_type::to_char_type(c);
436     Объявляет — const_buffer output_buffer;
437     Если (put_buffer_.empty())
439       Если (traits_type::eq_int_type(c, traits_type::eof()))
440         Возвращает traits_type::not_eof(c)
441       Записывает в output_buffer значение asio::buffer(&ch, sizeof(char_type))
443     Иначе
445       Записывает в output_buffer значение asio::buffer(pbase(), (pptr() - pbase()) * sizeof(char_type))
449     Цикл с условием — while (output_buffer.size() > 0)
452       Если (traits_helper::less_than(expiry_time_, traits_helper::now()))
454         Записывает в ec_ значение asio::error::timed_out
455         Возвращает traits_type::eof()
459       Если (!socket().native_non_blocking())
460         Вызывает socket().native_non_blocking(true, ec_)
461       Объявляет — detail::buffer_sequence_adapter< const_buffer, const_buffer> bufs(output_buffer);
463       Объявляет — detail::signed_size_type bytes = detail::socket_ops::send( socket().native_handle(), bufs.buffers(), bufs.count(), 0, ec_);
467       Если (bytes > 0)
469         Обновляет output_buffer операцией += с static_cast<std::size_t>(bytes)
470         Переходит к следующей итерации — continue;
474       Если (ec_ != asio::error::would_block && ec_ != asio::error::try_again)
476         Возвращает traits_type::eof()
479       Если (detail::socket_ops::poll_write( socket().native_handle(), 0, timeout(), ec_) < 0)
481         Возвращает traits_type::eof()
484     Если (!put_buffer_.empty())
486       Вызывает setp(&put_buffer_[0], &put_buffer_[0] + put_buffer_.size())
489       Если (traits_type::eq_int_type(c, traits_type::eof()))
490         Возвращает traits_type::not_eof(c)
493       Записывает в *pptr() значение ch
494       Вызывает pbump(1)
497     Возвращает c
```

<a id="sym-2072579"></a>

## asio::basic_socket_streambuf::sync

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 501 · function

```
int asio::basic_socket_streambuf::sync()
```

AST · строки 501–504

```
503 Возвращает overflow(traits_type::eof())
```

<a id="sym-2072580"></a>

## asio::basic_socket_streambuf::setbuf

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 506 · function

```
std::streambuf * asio::basic_socket_streambuf::setbuf(char_type * s,std::streamsize n)
```

AST · строки 506–517

```
508 Если (pptr() == pbase() && s == 0 && n == 0)
510   Вызывает put_buffer_.clear()
511   Вызывает setp(0, 0)
512   Вызывает sync()
513   Возвращает this
516 Возвращает 0
```

<a id="sym-2072581"></a>

## asio::basic_socket_streambuf::basic_socket_streambuf

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 521 · prototype

```
asio::basic_socket_streambuf::basic_socket_streambuf(const basic_socket_streambuf &)
```

Явное объявление · строки 521–521

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072582"></a>

## asio::basic_socket_streambuf::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 522 · prototype

```
basic_socket_streambuf & asio::basic_socket_streambuf::operator =(const basic_socket_streambuf &)
```

Явное объявление · строки 522–522

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072583"></a>

## asio::basic_socket_streambuf::init_buffers

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 525 · function

```
void asio::basic_socket_streambuf::init_buffers()
```

AST · строки 525–535

```
527 Вызывает setg(&get_buffer_[0], &get_buffer_[0] + putback_max, &get_buffer_[0] + putback_max)
531 Если (put_buffer_.empty())
532   Вызывает setp(0, 0)
533 Иначе
534   Вызывает setp(&put_buffer_[0], &put_buffer_[0] + put_buffer_.size())
```

<a id="sym-2072584"></a>

## asio::basic_socket_streambuf::timeout

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 537 · function

```
int asio::basic_socket_streambuf::timeout() const
```

AST · строки 537–547

```
539 Объявляет — int64_t msec = traits_helper::to_posix_duration( traits_helper::subtract(expiry_time_, traits_helper::now())).total_milliseconds();
542 Если (msec > (std::numeric_limits<int>::max)())
543   Записывает в msec значение (std::numeric_limits<int>::max)()
544 Иначе
544   Если (msec < 0)
545     Записывает в msec значение 0
546 Возвращает static_cast<int>(msec)
```

<a id="sym-2072585"></a>

## asio::basic_socket_streambuf::connect_to_endpoints

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 550 · function

```
void asio::basic_socket_streambuf::connect_to_endpoints(const EndpointSequence & endpoints)
```

AST · строки 550–553

```
552 Вызывает this->connect_to_endpoints(endpoints.begin(), endpoints.end())
```

<a id="sym-2072586"></a>

## asio::basic_socket_streambuf::connect_to_endpoints

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 556 · function

```
void asio::basic_socket_streambuf::connect_to_endpoints(EndpointIterator begin,EndpointIterator end)
```

AST · строки 556–616

```
558 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
559   Записывает в ec_ значение asio::error::operation_not_supported
560   Ветка препроцессора — #else // defined(ASIO_WINDOWS_RUNTIME)
561     Если (ec_)
562       Завершает вызов без значения
564     Записывает в ec_ значение asio::error::not_found
565     Цикл — for (EndpointIterator i = begin; i != end; ++i)
568       Если (traits_helper::less_than(expiry_time_, traits_helper::now()))
570         Записывает в ec_ значение asio::error::timed_out
571         Завершает вызов без значения
575       Объявляет — typename Protocol::endpoint ep(*i);
576       Вызывает socket().close(ec_)
577       Вызывает socket().open(ep.protocol(), ec_)
578       Если (ec_)
579         Переходит к следующей итерации — continue;
582       Если (!socket().native_non_blocking())
583         Вызывает socket().native_non_blocking(true, ec_)
584       Вызывает detail::socket_ops::connect(socket().native_handle(), ep.data(), ep.size(), ec_)
588       Если (!ec_)
589         Завершает вызов без значения
592       Если (ec_ != asio::error::in_progress && ec_ != asio::error::would_block)
594         Переходит к следующей итерации — continue;
597       Если (detail::socket_ops::poll_connect( socket().native_handle(), timeout(), ec_) < 0)
599         Переходит к следующей итерации — continue;
602       Объявляет — int connect_error = 0;
603       Объявляет — size_t connect_error_len = sizeof(connect_error);
604       Если (detail::socket_ops::getsockopt(socket().native_handle(), 0, SOL_SOCKET, SO_ERROR, &connect_error, &connect_error_len, ec_) == detail::socket_error_retval)
607         Завершает вызов без значения
610       Записывает в ec_ значение asio::error_code(connect_error, asio::error::get_system_category())
612       Если (!ec_)
613         Завершает вызов без значения
```

<a id="sym-2072587"></a>

## asio::basic_socket_streambuf::max_expiry_time

Source/ThirdParty/asio/1.30.2/asio/basic_socket_streambuf.hpp, строка 619 · function

```
time_point asio::basic_socket_streambuf::max_expiry_time()
```

AST · строки 619–629

```
621 Ветка препроцессора — #if defined(ASIO_HAS_BOOST_DATE_TIME) \
623   Возвращает boost::posix_time::pos_infin
624   Ветка препроцессора — #else // defined(ASIO_HAS_BOOST_DATE_TIME)
626     Возвращает (time_point::max)()
```

<a id="sym-2072588"></a>

## asio::basic_stream_file::basic_stream_file

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 91 · function

```
asio::basic_stream_file::basic_stream_file(const executor_type & ex)
```

AST · строки 91–96

```
92 Инициализирует — : basic_file<Executor>(ex)
94 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
```

<a id="sym-2072589"></a>

## asio::basic_stream_file::basic_stream_file

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 108 · function

```
asio::basic_stream_file::basic_stream_file(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 108–117

```
113 Инициализирует — : basic_file<Executor>(context)
115 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
```

<a id="sym-2072590"></a>

## asio::basic_stream_file::basic_stream_file

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 133 · function

```
asio::basic_stream_file::basic_stream_file(const executor_type & ex,const char * path,file_base::flags open_flags)
```

AST · строки 133–144

```
135 Инициализирует — : basic_file<Executor>(ex)
137 Объявляет — asio::error_code ec;
138 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
140 Вызывает this->impl_.get_service().open( this->impl_.get_implementation(), path, open_flags, ec)
143 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072591"></a>

## asio::basic_stream_file::basic_stream_file

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 162 · function

```
asio::basic_stream_file::basic_stream_file(ExecutionContext & context,const char * path,file_base::flags open_flags,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 162–177

```
168 Инициализирует — : basic_file<Executor>(context)
170 Объявляет — asio::error_code ec;
171 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
173 Вызывает this->impl_.get_service().open( this->impl_.get_implementation(), path, open_flags, ec)
176 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072592"></a>

## asio::basic_stream_file::basic_stream_file

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 193 · function

```
asio::basic_stream_file::basic_stream_file(const executor_type & ex,const std::string & path,file_base::flags open_flags)
```

AST · строки 193–204

```
195 Инициализирует — : basic_file<Executor>(ex)
197 Объявляет — asio::error_code ec;
198 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
200 Вызывает this->impl_.get_service().open( this->impl_.get_implementation(), path.c_str(), open_flags, ec)
203 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072593"></a>

## asio::basic_stream_file::basic_stream_file

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 222 · function

```
asio::basic_stream_file::basic_stream_file(ExecutionContext & context,const std::string & path,file_base::flags open_flags,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 222–237

```
228 Инициализирует — : basic_file<Executor>(context)
230 Объявляет — asio::error_code ec;
231 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
233 Вызывает this->impl_.get_service().open( this->impl_.get_implementation(), path.c_str(), open_flags, ec)
236 Вызывает asio::detail::throw_error(ec, "open")
```

<a id="sym-2072594"></a>

## asio::basic_stream_file::basic_stream_file

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 251 · function

```
asio::basic_stream_file::basic_stream_file(const executor_type & ex,const native_handle_type & native_file)
```

AST · строки 251–257

```
253 Инициализирует — : basic_file<Executor>(ex, native_file)
255 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
```

<a id="sym-2072595"></a>

## asio::basic_stream_file::basic_stream_file

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 273 · function

```
asio::basic_stream_file::basic_stream_file(ExecutionContext & context,const native_handle_type & native_file,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 273–283

```
279 Инициализирует — : basic_file<Executor>(context, native_file)
281 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
```

<a id="sym-2072596"></a>

## asio::basic_stream_file::basic_stream_file

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 296 · function

```
asio::basic_stream_file::basic_stream_file(basic_stream_file && other)
```

AST · строки 296–299

```
297 Инициализирует — : basic_file<Executor>(std::move(other))
298 Пустое тело функции.
```

<a id="sym-2072597"></a>

## asio::basic_stream_file::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 312 · function

```
basic_stream_file & asio::basic_stream_file::operator =(basic_stream_file && other)
```

Границы Ctags · строки 312–316

```
314 Вызывает basic_file<Executor>::operator=(std::move(other))
315 Возвращает *this
```

<a id="sym-2072598"></a>

## asio::basic_stream_file::basic_stream_file

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 331 · function

```
asio::basic_stream_file::basic_stream_file(basic_stream_file<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 331–338

```
336 Инициализирует — : basic_file<Executor>(std::move(other))
337 Пустое тело функции.
```

<a id="sym-2072599"></a>

## asio::basic_stream_file::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 355 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_stream_file &> asio::basic_stream_file::operator =(basic_stream_file<Executor1> && other)
```

AST · строки 355–359

```
357 Вызывает basic_file<Executor>::operator=(std::move(other))
358 Возвращает *this
```

<a id="sym-2072600"></a>

## asio::basic_stream_file::~basic_stream_file

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 366 · function

```
asio::basic_stream_file::~basic_stream_file()
```

AST · строки 366–368

```
367 Пустое тело функции.
```

<a id="sym-2072601"></a>

## asio::basic_stream_file::seek

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 382 · function

```
uint64_t asio::basic_stream_file::seek(int64_t offset,file_base::seek_basis whence)
```

AST · строки 382–389

```
384 Объявляет — asio::error_code ec;
385 Объявляет — uint64_t n = this->impl_.get_service().seek( this->impl_.get_implementation(), offset, whence, ec);
387 Вызывает asio::detail::throw_error(ec, "seek")
388 Возвращает n
```

<a id="sym-2072602"></a>

## asio::basic_stream_file::seek

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 403 · function

```
uint64_t asio::basic_stream_file::seek(int64_t offset,file_base::seek_basis whence,asio::error_code & ec)
```

AST · строки 403–408

```
406 Возвращает this->impl_.get_service().seek( this->impl_.get_implementation(), offset, whence, ec)
```

<a id="sym-2072603"></a>

## asio::basic_stream_file::write_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 437 · function

```
std::size_t asio::basic_stream_file::write_some(const ConstBufferSequence & buffers)
```

AST · строки 437–444

```
439 Объявляет — asio::error_code ec;
440 Объявляет — std::size_t s = this->impl_.get_service().write_some( this->impl_.get_implementation(), buffers, ec);
442 Вызывает asio::detail::throw_error(ec, "write_some")
443 Возвращает s
```

<a id="sym-2072604"></a>

## asio::basic_stream_file::write_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 463 · function

```
std::size_t asio::basic_stream_file::write_some(const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 463–468

```
466 Возвращает this->impl_.get_service().write_some( this->impl_.get_implementation(), buffers, ec)
```

<a id="sym-2072605"></a>

## asio::basic_stream_file::async_write_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 524 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_write_some> (),token,buffers)) asio::basic_stream_file::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 524–534

```
531 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_write_some(this), token, buffers)
```

<a id="sym-2072606"></a>

## asio::basic_stream_file::read_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 564 · function

```
std::size_t asio::basic_stream_file::read_some(const MutableBufferSequence & buffers)
```

AST · строки 564–571

```
566 Объявляет — asio::error_code ec;
567 Объявляет — std::size_t s = this->impl_.get_service().read_some( this->impl_.get_implementation(), buffers, ec);
569 Вызывает asio::detail::throw_error(ec, "read_some")
570 Возвращает s
```

<a id="sym-2072607"></a>

## asio::basic_stream_file::read_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 591 · function

```
std::size_t asio::basic_stream_file::read_some(const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 591–596

```
594 Возвращает this->impl_.get_service().read_some( this->impl_.get_implementation(), buffers, ec)
```

<a id="sym-2072608"></a>

## asio::basic_stream_file::async_read_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 653 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_read_some> (),token,buffers)) asio::basic_stream_file::async_read_some(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 653–663

```
660 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_read_some(this), token, buffers)
```

<a id="sym-2072609"></a>

## asio::basic_stream_file::basic_stream_file

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 667 · prototype

```
asio::basic_stream_file::basic_stream_file(const basic_stream_file &)
```

Явное объявление · строки 667–667

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072610"></a>

## asio::basic_stream_file::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 668 · prototype

```
basic_stream_file & asio::basic_stream_file::operator =(const basic_stream_file &)
```

Явное объявление · строки 668–668

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072611"></a>

## asio::basic_stream_file::initiate_async_write_some::initiate_async_write_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 675 · function

```
asio::basic_stream_file::initiate_async_write_some::initiate_async_write_some(basic_stream_file * self)
```

AST · строки 675–678

```
676 Инициализирует — : self_(self)
677 Пустое тело функции.
```

<a id="sym-2072612"></a>

## asio::basic_stream_file::initiate_async_write_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 680 · function

```
const executor_type & asio::basic_stream_file::initiate_async_write_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 680–683

```
682 Возвращает self_->get_executor()
```

<a id="sym-2072613"></a>

## asio::basic_stream_file::initiate_async_write_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 686 · function

```
void asio::basic_stream_file::initiate_async_write_some::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 686–697

```
691 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
691 Операция — type_check
693 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
694 Вызывает self_->impl_.get_service().async_write_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072614"></a>

## asio::basic_stream_file::initiate_async_read_some::initiate_async_read_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 708 · function

```
asio::basic_stream_file::initiate_async_read_some::initiate_async_read_some(basic_stream_file * self)
```

AST · строки 708–711

```
709 Инициализирует — : self_(self)
710 Пустое тело функции.
```

<a id="sym-2072615"></a>

## asio::basic_stream_file::initiate_async_read_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 713 · function

```
const executor_type & asio::basic_stream_file::initiate_async_read_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 713–716

```
715 Возвращает self_->get_executor()
```

<a id="sym-2072616"></a>

## asio::basic_stream_file::initiate_async_read_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_stream_file.hpp, строка 719 · function

```
void asio::basic_stream_file::initiate_async_read_some::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 719–730

```
724 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
724 Операция — type_check
726 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
727 Вызывает self_->impl_.get_service().async_read_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072617"></a>

## asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 102 · function

```
asio::basic_stream_socket::basic_stream_socket(const executor_type & ex)
```

AST · строки 102–105

```
103 Инициализирует — : basic_socket<Protocol, Executor>(ex)
104 Пустое тело функции.
```

<a id="sym-2072618"></a>

## asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 118 · function

```
asio::basic_stream_socket::basic_stream_socket(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 118–124

```
122 Инициализирует — : basic_socket<Protocol, Executor>(context)
123 Пустое тело функции.
```

<a id="sym-2072619"></a>

## asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 138 · function

```
asio::basic_stream_socket::basic_stream_socket(const executor_type & ex,const protocol_type & protocol)
```

AST · строки 138–141

```
139 Инициализирует — : basic_socket<Protocol, Executor>(ex, protocol)
140 Пустое тело функции.
```

<a id="sym-2072620"></a>

## asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 157 · function

```
asio::basic_stream_socket::basic_stream_socket(ExecutionContext & context,const protocol_type & protocol,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 157–164

```
162 Инициализирует — : basic_socket<Protocol, Executor>(context, protocol)
163 Пустое тело функции.
```

<a id="sym-2072621"></a>

## asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 181 · function

```
asio::basic_stream_socket::basic_stream_socket(const executor_type & ex,const endpoint_type & endpoint)
```

AST · строки 181–184

```
182 Инициализирует — : basic_socket<Protocol, Executor>(ex, endpoint)
183 Пустое тело функции.
```

<a id="sym-2072622"></a>

## asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 203 · function

```
asio::basic_stream_socket::basic_stream_socket(ExecutionContext & context,const endpoint_type & endpoint,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 203–209

```
207 Инициализирует — : basic_socket<Protocol, Executor>(context, endpoint)
208 Пустое тело функции.
```

<a id="sym-2072623"></a>

## asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 225 · function

```
asio::basic_stream_socket::basic_stream_socket(const executor_type & ex,const protocol_type & protocol,const native_handle_type & native_socket)
```

AST · строки 225–229

```
227 Инициализирует — : basic_socket<Protocol, Executor>(ex, protocol, native_socket)
228 Пустое тело функции.
```

<a id="sym-2072624"></a>

## asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 247 · function

```
asio::basic_stream_socket::basic_stream_socket(ExecutionContext & context,const protocol_type & protocol,const native_handle_type & native_socket,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 247–254

```
252 Инициализирует — : basic_socket<Protocol, Executor>(context, protocol, native_socket)
253 Пустое тело функции.
```

<a id="sym-2072625"></a>

## asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 267 · function

```
asio::basic_stream_socket::basic_stream_socket(basic_stream_socket && other)
```

AST · строки 267–270

```
268 Инициализирует — : basic_socket<Protocol, Executor>(std::move(other))
269 Пустое тело функции.
```

<a id="sym-2072626"></a>

## asio::basic_stream_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 283 · function

```
basic_stream_socket & asio::basic_stream_socket::operator =(basic_stream_socket && other)
```

Границы Ctags · строки 283–287

```
285 Вызывает basic_socket<Protocol, Executor>::operator=(std::move(other))
286 Возвращает *this
```

<a id="sym-2072627"></a>

## asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 302 · function

```
asio::basic_stream_socket::basic_stream_socket(basic_stream_socket<Protocol1,Executor1> && other,constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 302–309

```
307 Инициализирует — : basic_socket<Protocol, Executor>(std::move(other))
308 Пустое тело функции.
```

<a id="sym-2072628"></a>

## asio::basic_stream_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 327 · function

```
constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value,basic_stream_socket &> asio::basic_stream_socket::operator =(basic_stream_socket<Protocol1,Executor1> && other)
```

AST · строки 327–331

```
329 Вызывает basic_socket<Protocol, Executor>::operator=(std::move(other))
330 Возвращает *this
```

<a id="sym-2072629"></a>

## asio::basic_stream_socket::~basic_stream_socket

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 338 · function

```
asio::basic_stream_socket::~basic_stream_socket()
```

AST · строки 338–340

```
339 Пустое тело функции.
```

<a id="sym-2072630"></a>

## asio::basic_stream_socket::send

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 368 · function

```
std::size_t asio::basic_stream_socket::send(const ConstBufferSequence & buffers)
```

AST · строки 368–375

```
370 Объявляет — asio::error_code ec;
371 Объявляет — std::size_t s = this->impl_.get_service().send( this->impl_.get_implementation(), buffers, 0, ec);
373 Вызывает asio::detail::throw_error(ec, "send")
374 Возвращает s
```

<a id="sym-2072631"></a>

## asio::basic_stream_socket::send

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 405 · function

```
std::size_t asio::basic_stream_socket::send(const ConstBufferSequence & buffers,socket_base::message_flags flags)
```

AST · строки 405–413

```
408 Объявляет — asio::error_code ec;
409 Объявляет — std::size_t s = this->impl_.get_service().send( this->impl_.get_implementation(), buffers, flags, ec);
411 Вызывает asio::detail::throw_error(ec, "send")
412 Возвращает s
```

<a id="sym-2072632"></a>

## asio::basic_stream_socket::send

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 434 · function

```
std::size_t asio::basic_stream_socket::send(const ConstBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 434–439

```
437 Возвращает this->impl_.get_service().send( this->impl_.get_implementation(), buffers, flags, ec)
```

<a id="sym-2072633"></a>

## asio::basic_stream_socket::async_send

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 495 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_send> (),token,buffers,socket_base::message_flags (0))) asio::basic_stream_socket::async_send(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 495–507

```
503 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_send(this), token, buffers, socket_base::message_flags(0))
```

<a id="sym-2072634"></a>

## asio::basic_stream_socket::async_send

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 565 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_send> (),token,buffers,flags)) asio::basic_stream_socket::async_send(const ConstBufferSequence & buffers,socket_base::message_flags flags,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 565–576

```
573 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_send(this), token, buffers, flags)
```

<a id="sym-2072635"></a>

## asio::basic_stream_socket::receive

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 607 · function

```
std::size_t asio::basic_stream_socket::receive(const MutableBufferSequence & buffers)
```

AST · строки 607–614

```
609 Объявляет — asio::error_code ec;
610 Объявляет — std::size_t s = this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, 0, ec);
612 Вызывает asio::detail::throw_error(ec, "receive")
613 Возвращает s
```

<a id="sym-2072636"></a>

## asio::basic_stream_socket::receive

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 647 · function

```
std::size_t asio::basic_stream_socket::receive(const MutableBufferSequence & buffers,socket_base::message_flags flags)
```

AST · строки 647–655

```
650 Объявляет — asio::error_code ec;
651 Объявляет — std::size_t s = this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, flags, ec);
653 Вызывает asio::detail::throw_error(ec, "receive")
654 Возвращает s
```

<a id="sym-2072637"></a>

## asio::basic_stream_socket::receive

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 676 · function

```
std::size_t asio::basic_stream_socket::receive(const MutableBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 676–681

```
679 Возвращает this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, flags, ec)
```

<a id="sym-2072638"></a>

## asio::basic_stream_socket::async_receive

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 739 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_receive> (),token,buffers,socket_base::message_flags (0))) asio::basic_stream_socket::async_receive(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 739–751

```
747 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_receive(this), token, buffers, socket_base::message_flags(0))
```

<a id="sym-2072639"></a>

## asio::basic_stream_socket::async_receive

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 811 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_receive> (),token,buffers,flags)) asio::basic_stream_socket::async_receive(const MutableBufferSequence & buffers,socket_base::message_flags flags,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 811–822

```
819 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_receive(this), token, buffers, flags)
```

<a id="sym-2072640"></a>

## asio::basic_stream_socket::write_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 852 · function

```
std::size_t asio::basic_stream_socket::write_some(const ConstBufferSequence & buffers)
```

AST · строки 852–859

```
854 Объявляет — asio::error_code ec;
855 Объявляет — std::size_t s = this->impl_.get_service().send( this->impl_.get_implementation(), buffers, 0, ec);
857 Вызывает asio::detail::throw_error(ec, "write_some")
858 Возвращает s
```

<a id="sym-2072641"></a>

## asio::basic_stream_socket::write_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 878 · function

```
std::size_t asio::basic_stream_socket::write_some(const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 878–883

```
881 Возвращает this->impl_.get_service().send( this->impl_.get_implementation(), buffers, 0, ec)
```

<a id="sym-2072642"></a>

## asio::basic_stream_socket::async_write_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 939 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_send> (),token,buffers,socket_base::message_flags (0))) asio::basic_stream_socket::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 939–951

```
947 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_send(this), token, buffers, socket_base::message_flags(0))
```

<a id="sym-2072643"></a>

## asio::basic_stream_socket::read_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 982 · function

```
std::size_t asio::basic_stream_socket::read_some(const MutableBufferSequence & buffers)
```

AST · строки 982–989

```
984 Объявляет — asio::error_code ec;
985 Объявляет — std::size_t s = this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, 0, ec);
987 Вызывает asio::detail::throw_error(ec, "read_some")
988 Возвращает s
```

<a id="sym-2072644"></a>

## asio::basic_stream_socket::read_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 1009 · function

```
std::size_t asio::basic_stream_socket::read_some(const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 1009–1014

```
1012 Возвращает this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, 0, ec)
```

<a id="sym-2072645"></a>

## asio::basic_stream_socket::async_read_some

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 1071 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_receive> (),token,buffers,socket_base::message_flags (0))) asio::basic_stream_socket::async_read_some(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1071–1083

```
1079 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_receive(this), token, buffers, socket_base::message_flags(0))
```

<a id="sym-2072646"></a>

## asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 1087 · prototype

```
asio::basic_stream_socket::basic_stream_socket(const basic_stream_socket &)
```

Явное объявление · строки 1087–1087

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072647"></a>

## asio::basic_stream_socket::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 1088 · prototype

```
basic_stream_socket & asio::basic_stream_socket::operator =(const basic_stream_socket &)
```

Явное объявление · строки 1088–1088

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072648"></a>

## asio::basic_stream_socket::initiate_async_send::initiate_async_send

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 1095 · function

```
asio::basic_stream_socket::initiate_async_send::initiate_async_send(basic_stream_socket * self)
```

AST · строки 1095–1098

```
1096 Инициализирует — : self_(self)
1097 Пустое тело функции.
```

<a id="sym-2072649"></a>

## asio::basic_stream_socket::initiate_async_send::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 1100 · function

```
const executor_type & asio::basic_stream_socket::initiate_async_send::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1100–1103

```
1102 Возвращает self_->get_executor()
```

<a id="sym-2072650"></a>

## asio::basic_stream_socket::initiate_async_send::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 1106 · function

```
void asio::basic_stream_socket::initiate_async_send::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers,socket_base::message_flags flags) const
```

AST с фрагментами · строки 1106–1118

```
1112 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
1112 Операция — type_check
1114 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
1115 Вызывает self_->impl_.get_service().async_send( self_->impl_.get_implementation(), buffers, flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072651"></a>

## asio::basic_stream_socket::initiate_async_receive::initiate_async_receive

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 1129 · function

```
asio::basic_stream_socket::initiate_async_receive::initiate_async_receive(basic_stream_socket * self)
```

AST · строки 1129–1132

```
1130 Инициализирует — : self_(self)
1131 Пустое тело функции.
```

<a id="sym-2072652"></a>

## asio::basic_stream_socket::initiate_async_receive::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 1134 · function

```
const executor_type & asio::basic_stream_socket::initiate_async_receive::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1134–1137

```
1136 Возвращает self_->get_executor()
```

<a id="sym-2072653"></a>

## asio::basic_stream_socket::initiate_async_receive::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_stream_socket.hpp, строка 1140 · function

```
void asio::basic_stream_socket::initiate_async_receive::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers,socket_base::message_flags flags) const
```

AST с фрагментами · строки 1140–1152

```
1146 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1146 Операция — type_check
1148 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
1149 Вызывает self_->impl_.get_service().async_receive( self_->impl_.get_implementation(), buffers, flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072654"></a>

## asio::basic_streambuf::basic_streambuf

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 131 · function

```
asio::basic_streambuf::basic_streambuf(std::size_t maximum_size=(std::numeric_limits<std::size_t>::max)(),const Allocator & allocator=Allocator ())
```

AST · строки 131–141

```
134 Инициализирует — : max_size_(maximum_size), buffer_(allocator)
137 Объявляет — std::size_t pend = (std::min<std::size_t>)(max_size_, buffer_delta);
138 Вызывает buffer_.resize((std::max<std::size_t>)(pend, 1))
139 Вызывает setg(&buffer_[0], &buffer_[0], &buffer_[0])
140 Вызывает setp(&buffer_[0], &buffer_[0] + pend)
```

<a id="sym-2072655"></a>

## asio::basic_streambuf::size

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 158 · function

```
std::size_t asio::basic_streambuf::size() const
```

AST · строки 158–161

```
160 Возвращает pptr() - gptr()
```

<a id="sym-2072656"></a>

## asio::basic_streambuf::max_size

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 168 · function

```
std::size_t asio::basic_streambuf::max_size() const
```

AST · строки 168–171

```
170 Возвращает max_size_
```

<a id="sym-2072657"></a>

## asio::basic_streambuf::capacity

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 178 · function

```
std::size_t asio::basic_streambuf::capacity() const
```

Возвращает результат buffer_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает buffer_.capacity()
```

<a id="sym-2072658"></a>

## asio::basic_streambuf::data

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 192 · function

```
const_buffers_type asio::basic_streambuf::data() const
```

AST · строки 192–196

```
194 Возвращает asio::buffer(asio::const_buffer(gptr(), (pptr() - gptr()) * sizeof(char_type)))
```

<a id="sym-2072659"></a>

## asio::basic_streambuf::prepare

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 214 · function

```
mutable_buffers_type asio::basic_streambuf::prepare(std::size_t n)
```

AST · строки 214–219

```
216 Вызывает reserve(n)
217 Возвращает asio::buffer(asio::mutable_buffer( pptr(), n * sizeof(char_type)))
```

<a id="sym-2072660"></a>

## asio::basic_streambuf::commit

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 233 · function

```
void asio::basic_streambuf::commit(std::size_t n)
```

AST · строки 233–238

```
235 Записывает в n значение std::min<std::size_t>(n, epptr() - pptr())
236 Вызывает pbump(static_cast<int>(n))
237 Вызывает setg(eback(), gptr(), pptr())
```

<a id="sym-2072661"></a>

## asio::basic_streambuf::consume

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 247 · function

```
void asio::basic_streambuf::consume(std::size_t n)
```

AST · строки 247–254

```
249 Если (egptr() < pptr())
250   Вызывает setg(&buffer_[0], gptr(), pptr())
251 Если (gptr() + n > pptr())
252   Записывает в n значение pptr() - gptr()
253 Вызывает gbump(static_cast<int>(n))
```

<a id="sym-2072662"></a>

## asio::basic_streambuf::underflow

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 263 · function

```
int_type asio::basic_streambuf::underflow()
```

AST · строки 263–274

```
265 Если (gptr() < pptr())
267   Вызывает setg(&buffer_[0], gptr(), pptr())
268   Возвращает traits_type::to_int_type(*gptr())
270 Иначе
272   Возвращает traits_type::eof()
```

<a id="sym-2072663"></a>

## asio::basic_streambuf::overflow

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 283 · function

```
int_type asio::basic_streambuf::overflow(int_type c)
```

AST · строки 283–306

```
285 Если (!traits_type::eq_int_type(c, traits_type::eof()))
287   Если (pptr() == epptr())
289     Объявляет — std::size_t buffer_size = pptr() - gptr();
290     Если (buffer_size < max_size_ && max_size_ - buffer_size < buffer_delta)
292       Вызывает reserve(max_size_ - buffer_size)
294     Иначе
296       Вызывает reserve(buffer_delta)
300   Записывает в *pptr() значение traits_type::to_char_type(c)
301   Вызывает pbump(1)
302   Возвращает c
305 Возвращает traits_type::not_eof(c)
```

<a id="sym-2072664"></a>

## asio::basic_streambuf::reserve

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 308 · function

```
void asio::basic_streambuf::reserve(std::size_t n)
```

AST · строки 308–346

```
311 Объявляет — std::size_t gnext = gptr() - &buffer_[0];
312 Объявляет — std::size_t pnext = pptr() - &buffer_[0];
313 Объявляет — std::size_t pend = epptr() - &buffer_[0];
316 Если (n <= pend - pnext)
318   Завершает вызов без значения
322 Если (gnext > 0)
324   Обновляет pnext операцией -= с gnext
325   Вызывает std::memmove(&buffer_[0], &buffer_[0] + gnext, pnext)
329 Если (n > pend - pnext)
331   Если (n <= max_size_ && pnext <= max_size_ - n)
333     Записывает в pend значение pnext + n
334     Вызывает buffer_.resize((std::max<std::size_t>)(pend, 1))
336   Иначе
338     Объявляет — std::length_error ex("asio::streambuf too long");
339     Вызывает asio::detail::throw_exception(ex)
344 Вызывает setg(&buffer_[0], &buffer_[0], &buffer_[0] + pnext)
345 Вызывает setp(&buffer_[0] + pnext, &buffer_[0] + pend)
```

<a id="sym-2072665"></a>

## asio::read_size_helper

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 353 · function

```
std::size_t asio::read_size_helper(basic_streambuf & sb,std::size_t max_size)
```

Границы Ctags · строки 353–359

```
356 Возвращает std::min<std::size_t>( std::max<std::size_t>(512, sb.buffer_.capacity() - sb.size()), std::min<std::size_t>(max_size, sb.max_size() - sb.size()))
```

<a id="sym-2072666"></a>

## asio::basic_streambuf_ref::basic_streambuf_ref

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 380 · function

```
asio::basic_streambuf_ref::basic_streambuf_ref(basic_streambuf<Allocator> & sb)
```

AST · строки 380–383

```
381 Инициализирует — : sb_(sb)
382 Пустое тело функции.
```

<a id="sym-2072667"></a>

## asio::basic_streambuf_ref::basic_streambuf_ref

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 386 · function

```
asio::basic_streambuf_ref::basic_streambuf_ref(const basic_streambuf_ref & other)
```

AST · строки 386–389

```
387 Инициализирует — : sb_(other.sb_)
388 Пустое тело функции.
```

<a id="sym-2072668"></a>

## asio::basic_streambuf_ref::basic_streambuf_ref

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 392 · function

```
asio::basic_streambuf_ref::basic_streambuf_ref(basic_streambuf_ref && other)
```

AST · строки 392–395

```
393 Инициализирует — : sb_(other.sb_)
394 Пустое тело функции.
```

<a id="sym-2072669"></a>

## asio::basic_streambuf_ref::size

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 398 · function

```
std::size_t asio::basic_streambuf_ref::size() const
```

Возвращает результат sb_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает sb_.size()
```

<a id="sym-2072670"></a>

## asio::basic_streambuf_ref::max_size

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 404 · function

```
std::size_t asio::basic_streambuf_ref::max_size() const
```

Возвращает результат sb_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает sb_.max_size()
```

<a id="sym-2072671"></a>

## asio::basic_streambuf_ref::capacity

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 410 · function

```
std::size_t asio::basic_streambuf_ref::capacity() const
```

Возвращает результат sb_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает sb_.capacity()
```

<a id="sym-2072672"></a>

## asio::basic_streambuf_ref::data

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 416 · function

```
const_buffers_type asio::basic_streambuf_ref::data() const
```

Возвращает результат sb_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает sb_.data()
```

<a id="sym-2072673"></a>

## asio::basic_streambuf_ref::prepare

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 423 · function

```
mutable_buffers_type asio::basic_streambuf_ref::prepare(std::size_t n)
```

Возвращает результат sb_.prepare с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает sb_.prepare(n)
```

<a id="sym-2072674"></a>

## asio::basic_streambuf_ref::commit

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 429 · function

```
void asio::basic_streambuf_ref::commit(std::size_t n)
```

Возвращает результат sb_.commit с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает sb_.commit(n)
```

<a id="sym-2072675"></a>

## asio::basic_streambuf_ref::consume

Source/ThirdParty/asio/1.30.2/asio/basic_streambuf.hpp, строка 435 · function

```
void asio::basic_streambuf_ref::consume(std::size_t n)
```

Возвращает результат sb_.consume с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает sb_.consume(n)
```

<a id="sym-2072676"></a>

## asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 177 · function

```
asio::basic_waitable_timer::basic_waitable_timer(const executor_type & ex)
```

AST · строки 177–180

```
178 Инициализирует — : impl_(0, ex)
179 Пустое тело функции.
```

<a id="sym-2072677"></a>

## asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 193 · function

```
asio::basic_waitable_timer::basic_waitable_timer(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 193–199

```
197 Инициализирует — : impl_(0, 0, context)
198 Пустое тело функции.
```

<a id="sym-2072678"></a>

## asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 211 · function

```
asio::basic_waitable_timer::basic_waitable_timer(const executor_type & ex,const time_point & expiry_time)
```

AST · строки 211–217

```
212 Инициализирует — : impl_(0, ex)
214 Объявляет — asio::error_code ec;
215 Вызывает impl_.get_service().expires_at(impl_.get_implementation(), expiry_time, ec)
216 Вызывает asio::detail::throw_error(ec, "expires_at")
```

<a id="sym-2072679"></a>

## asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 231 · function

```
asio::basic_waitable_timer::basic_waitable_timer(ExecutionContext & context,const time_point & expiry_time,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 231–241

```
236 Инициализирует — : impl_(0, 0, context)
238 Объявляет — asio::error_code ec;
239 Вызывает impl_.get_service().expires_at(impl_.get_implementation(), expiry_time, ec)
240 Вызывает asio::detail::throw_error(ec, "expires_at")
```

<a id="sym-2072680"></a>

## asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 253 · function

```
asio::basic_waitable_timer::basic_waitable_timer(const executor_type & ex,const duration & expiry_time)
```

AST · строки 253–260

```
254 Инициализирует — : impl_(0, ex)
256 Объявляет — asio::error_code ec;
257 Вызывает impl_.get_service().expires_after( impl_.get_implementation(), expiry_time, ec)
259 Вызывает asio::detail::throw_error(ec, "expires_after")
```

<a id="sym-2072681"></a>

## asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 274 · function

```
asio::basic_waitable_timer::basic_waitable_timer(ExecutionContext & context,const duration & expiry_time,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 274–285

```
279 Инициализирует — : impl_(0, 0, context)
281 Объявляет — asio::error_code ec;
282 Вызывает impl_.get_service().expires_after( impl_.get_implementation(), expiry_time, ec)
284 Вызывает asio::detail::throw_error(ec, "expires_after")
```

<a id="sym-2072682"></a>

## asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 298 · function

```
asio::basic_waitable_timer::basic_waitable_timer(basic_waitable_timer && other)
```

AST · строки 298–301

```
299 Инициализирует — : impl_(std::move(other.impl_))
300 Пустое тело функции.
```

<a id="sym-2072683"></a>

## asio::basic_waitable_timer::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 315 · function

```
basic_waitable_timer & asio::basic_waitable_timer::operator =(basic_waitable_timer && other)
```

Границы Ctags · строки 315–319

```
317 Записывает в impl_ значение std::move(other.impl_)
318 Возвращает *this
```

<a id="sym-2072684"></a>

## asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 337 · function

```
asio::basic_waitable_timer::basic_waitable_timer(basic_waitable_timer<Clock,WaitTraits,Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 337–344

```
342 Инициализирует — : impl_(std::move(other.impl_))
343 Пустое тело функции.
```

<a id="sym-2072685"></a>

## asio::basic_waitable_timer::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 362 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_waitable_timer &> asio::basic_waitable_timer::operator =(basic_waitable_timer<Clock,WaitTraits,Executor1> && other)
```

AST · строки 362–367

```
364 Объявляет — basic_waitable_timer tmp(std::move(other));
365 Записывает в impl_ значение std::move(tmp.impl_)
366 Возвращает *this
```

<a id="sym-2072686"></a>

## asio::basic_waitable_timer::~basic_waitable_timer

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 374 · function

```
asio::basic_waitable_timer::~basic_waitable_timer()
```

AST · строки 374–376

```
375 Пустое тело функции.
```

<a id="sym-2072687"></a>

## asio::basic_waitable_timer::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 379 · function

```
const executor_type & asio::basic_waitable_timer::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 379–382

```
381 Возвращает impl_.get_executor()
```

<a id="sym-2072688"></a>

## asio::basic_waitable_timer::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 406 · function

```
std::size_t asio::basic_waitable_timer::cancel()
```

AST · строки 406–412

```
408 Объявляет — asio::error_code ec;
409 Объявляет — std::size_t s = impl_.get_service().cancel(impl_.get_implementation(), ec);
410 Вызывает asio::detail::throw_error(ec, "cancel")
411 Возвращает s
```

<a id="sym-2072689"></a>

## asio::basic_waitable_timer::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 438 · function

```
std::size_t asio::basic_waitable_timer::cancel(asio::error_code & ec)
```

AST · строки 438–441

```
440 Возвращает impl_.get_service().cancel(impl_.get_implementation(), ec)
```

<a id="sym-2072690"></a>

## asio::basic_waitable_timer::cancel_one

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 468 · function

```
std::size_t asio::basic_waitable_timer::cancel_one()
```

AST · строки 468–475

```
470 Объявляет — asio::error_code ec;
471 Объявляет — std::size_t s = impl_.get_service().cancel_one( impl_.get_implementation(), ec);
473 Вызывает asio::detail::throw_error(ec, "cancel_one")
474 Возвращает s
```

<a id="sym-2072691"></a>

## asio::basic_waitable_timer::cancel_one

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 503 · function

```
std::size_t asio::basic_waitable_timer::cancel_one(asio::error_code & ec)
```

AST · строки 503–506

```
505 Возвращает impl_.get_service().cancel_one(impl_.get_implementation(), ec)
```

<a id="sym-2072692"></a>

## asio::basic_waitable_timer::expires_at

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 514 · function

```
time_point asio::basic_waitable_timer::expires_at() const
```

AST · строки 514–517

```
516 Возвращает impl_.get_service().expires_at(impl_.get_implementation())
```

<a id="sym-2072693"></a>

## asio::basic_waitable_timer::expiry

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 525 · function

```
time_point asio::basic_waitable_timer::expiry() const
```

AST · строки 525–528

```
527 Возвращает impl_.get_service().expiry(impl_.get_implementation())
```

<a id="sym-2072694"></a>

## asio::basic_waitable_timer::expires_at

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 552 · function

```
std::size_t asio::basic_waitable_timer::expires_at(const time_point & expiry_time)
```

AST · строки 552–559

```
554 Объявляет — asio::error_code ec;
555 Объявляет — std::size_t s = impl_.get_service().expires_at( impl_.get_implementation(), expiry_time, ec);
557 Вызывает asio::detail::throw_error(ec, "expires_at")
558 Возвращает s
```

<a id="sym-2072695"></a>

## asio::basic_waitable_timer::expires_at

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 585 · function

```
std::size_t asio::basic_waitable_timer::expires_at(const time_point & expiry_time,asio::error_code & ec)
```

AST · строки 585–590

```
588 Возвращает impl_.get_service().expires_at( impl_.get_implementation(), expiry_time, ec)
```

<a id="sym-2072696"></a>

## asio::basic_waitable_timer::expires_after

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 615 · function

```
std::size_t asio::basic_waitable_timer::expires_after(const duration & expiry_time)
```

AST · строки 615–622

```
617 Объявляет — asio::error_code ec;
618 Объявляет — std::size_t s = impl_.get_service().expires_after( impl_.get_implementation(), expiry_time, ec);
620 Вызывает asio::detail::throw_error(ec, "expires_after")
621 Возвращает s
```

<a id="sym-2072697"></a>

## asio::basic_waitable_timer::expires_from_now

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 630 · function

```
duration asio::basic_waitable_timer::expires_from_now() const
```

AST · строки 630–633

```
632 Возвращает impl_.get_service().expires_from_now(impl_.get_implementation())
```

<a id="sym-2072698"></a>

## asio::basic_waitable_timer::expires_from_now

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 658 · function

```
std::size_t asio::basic_waitable_timer::expires_from_now(const duration & expiry_time)
```

AST · строки 658–665

```
660 Объявляет — asio::error_code ec;
661 Объявляет — std::size_t s = impl_.get_service().expires_from_now( impl_.get_implementation(), expiry_time, ec);
663 Вызывает asio::detail::throw_error(ec, "expires_from_now")
664 Возвращает s
```

<a id="sym-2072699"></a>

## asio::basic_waitable_timer::expires_from_now

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 690 · function

```
std::size_t asio::basic_waitable_timer::expires_from_now(const duration & expiry_time,asio::error_code & ec)
```

AST · строки 690–695

```
693 Возвращает impl_.get_service().expires_from_now( impl_.get_implementation(), expiry_time, ec)
```

<a id="sym-2072700"></a>

## asio::basic_waitable_timer::wait

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 705 · function

```
void asio::basic_waitable_timer::wait()
```

AST · строки 705–710

```
707 Объявляет — asio::error_code ec;
708 Вызывает impl_.get_service().wait(impl_.get_implementation(), ec)
709 Вызывает asio::detail::throw_error(ec, "wait")
```

<a id="sym-2072701"></a>

## asio::basic_waitable_timer::wait

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 719 · function

```
void asio::basic_waitable_timer::wait(asio::error_code & ec)
```

AST · строки 719–722

```
721 Вызывает impl_.get_service().wait(impl_.get_implementation(), ec)
```

<a id="sym-2072702"></a>

## asio::basic_waitable_timer::async_wait

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 767 · function

```
decltype(async_initiate<WaitToken,void (asio::error_code)> (declval<initiate_async_wait> (),token)) asio::basic_waitable_timer::async_wait(WaitToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 767–775

```
773 Возвращает async_initiate<WaitToken, void (asio::error_code)>( initiate_async_wait(this), token)
```

<a id="sym-2072703"></a>

## asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 779 · prototype

```
asio::basic_waitable_timer::basic_waitable_timer(const basic_waitable_timer &)
```

Явное объявление · строки 779–779

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072704"></a>

## asio::basic_waitable_timer::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 780 · prototype

```
basic_waitable_timer & asio::basic_waitable_timer::operator =(const basic_waitable_timer &)
```

Явное объявление · строки 780–780

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072705"></a>

## asio::basic_waitable_timer::initiate_async_wait::initiate_async_wait

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 787 · function

```
asio::basic_waitable_timer::initiate_async_wait::initiate_async_wait(basic_waitable_timer * self)
```

AST · строки 787–790

```
788 Инициализирует — : self_(self)
789 Пустое тело функции.
```

<a id="sym-2072706"></a>

## asio::basic_waitable_timer::initiate_async_wait::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 792 · function

```
const executor_type & asio::basic_waitable_timer::initiate_async_wait::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 792–795

```
794 Возвращает self_->get_executor()
```

<a id="sym-2072707"></a>

## asio::basic_waitable_timer::initiate_async_wait::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_waitable_timer.hpp, строка 798 · function

```
void asio::basic_waitable_timer::initiate_async_wait::operator ()(WaitHandler && handler) const
```

AST с фрагментами · строки 798–808

```
802 Вызывает ASIO_WAIT_HANDLER_CHECK(WaitHandler, handler)
802 Операция — type_check
804 Объявляет — detail::non_const_lvalue<WaitHandler> handler2(handler);
805 Вызывает self_->impl_.get_service().async_wait( self_->impl_.get_implementation(), handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072708"></a>

## asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 97 · function

```
asio::basic_writable_pipe::basic_writable_pipe(const executor_type & ex)
```

AST · строки 97–100

```
98 Инициализирует — : impl_(0, ex)
99 Пустое тело функции.
```

<a id="sym-2072709"></a>

## asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 111 · function

```
asio::basic_writable_pipe::basic_writable_pipe(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 111–118

```
116 Инициализирует — : impl_(0, 0, context)
117 Пустое тело функции.
```

<a id="sym-2072710"></a>

## asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 133 · function

```
asio::basic_writable_pipe::basic_writable_pipe(const executor_type & ex,const native_handle_type & native_pipe)
```

AST · строки 133–141

```
135 Инициализирует — : impl_(0, ex)
137 Объявляет — asio::error_code ec;
138 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_pipe, ec)
140 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072711"></a>

## asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 157 · function

```
asio::basic_writable_pipe::basic_writable_pipe(ExecutionContext & context,const native_handle_type & native_pipe,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 157–168

```
162 Инициализирует — : impl_(0, 0, context)
164 Объявляет — asio::error_code ec;
165 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_pipe, ec)
167 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072712"></a>

## asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 181 · function

```
asio::basic_writable_pipe::basic_writable_pipe(basic_writable_pipe && other)
```

AST · строки 181–184

```
182 Инициализирует — : impl_(std::move(other.impl_))
183 Пустое тело функции.
```

<a id="sym-2072713"></a>

## asio::basic_writable_pipe::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 197 · function

```
basic_writable_pipe & asio::basic_writable_pipe::operator =(basic_writable_pipe && other)
```

Границы Ctags · строки 197–201

```
199 Записывает в impl_ значение std::move(other.impl_)
200 Возвращает *this
```

<a id="sym-2072714"></a>

## asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 219 · function

```
asio::basic_writable_pipe::basic_writable_pipe(basic_writable_pipe<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 219–226

```
224 Инициализирует — : impl_(std::move(other.impl_))
225 Пустое тело функции.
```

<a id="sym-2072715"></a>

## asio::basic_writable_pipe::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 243 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_writable_pipe &> asio::basic_writable_pipe::operator =(basic_writable_pipe<Executor1> && other)
```

AST · строки 243–248

```
245 Объявляет — basic_writable_pipe tmp(std::move(other));
246 Записывает в impl_ значение std::move(tmp.impl_)
247 Возвращает *this
```

<a id="sym-2072716"></a>

## asio::basic_writable_pipe::~basic_writable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 256 · function

```
asio::basic_writable_pipe::~basic_writable_pipe()
```

AST · строки 256–258

```
257 Пустое тело функции.
```

<a id="sym-2072717"></a>

## asio::basic_writable_pipe::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 261 · function

```
const executor_type & asio::basic_writable_pipe::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 261–264

```
263 Возвращает impl_.get_executor()
```

<a id="sym-2072718"></a>

## asio::basic_writable_pipe::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 275 · function

```
lowest_layer_type & asio::basic_writable_pipe::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 275–278

```
277 Возвращает *this
```

<a id="sym-2072719"></a>

## asio::basic_writable_pipe::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 289 · function

```
const lowest_layer_type & asio::basic_writable_pipe::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 289–292

```
291 Возвращает *this
```

<a id="sym-2072720"></a>

## asio::basic_writable_pipe::assign

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 302 · function

```
void asio::basic_writable_pipe::assign(const native_handle_type & native_pipe)
```

AST · строки 302–307

```
304 Объявляет — asio::error_code ec;
305 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_pipe, ec)
306 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2072721"></a>

## asio::basic_writable_pipe::assign

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 317 · function

```
ASIO_SYNC_OP_VOID asio::basic_writable_pipe::assign(const native_handle_type & native_pipe,asio::error_code & ec)
```

AST · строки 317–322

```
320 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_pipe, ec)
321 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072722"></a>

## asio::basic_writable_pipe::is_open

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 325 · function

```
bool asio::basic_writable_pipe::is_open() const
```

AST · строки 325–328

```
327 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-2072723"></a>

## asio::basic_writable_pipe::close

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 338 · function

```
void asio::basic_writable_pipe::close()
```

AST · строки 338–343

```
340 Объявляет — asio::error_code ec;
341 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
342 Вызывает asio::detail::throw_error(ec, "close")
```

<a id="sym-2072724"></a>

## asio::basic_writable_pipe::close

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 353 · function

```
ASIO_SYNC_OP_VOID asio::basic_writable_pipe::close(asio::error_code & ec)
```

AST · строки 353–357

```
355 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
356 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072725"></a>

## asio::basic_writable_pipe::release

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 378 · function

```
native_handle_type asio::basic_writable_pipe::release()
```

AST · строки 378–385

```
380 Объявляет — asio::error_code ec;
381 Объявляет — native_handle_type s = impl_.get_service().release( impl_.get_implementation(), ec);
383 Вызывает asio::detail::throw_error(ec, "release")
384 Возвращает s
```

<a id="sym-2072726"></a>

## asio::basic_writable_pipe::release

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 406 · function

```
native_handle_type asio::basic_writable_pipe::release(asio::error_code & ec)
```

AST · строки 406–409

```
408 Возвращает impl_.get_service().release(impl_.get_implementation(), ec)
```

<a id="sym-2072727"></a>

## asio::basic_writable_pipe::native_handle

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 417 · function

```
native_handle_type asio::basic_writable_pipe::native_handle()
```

AST · строки 417–420

```
419 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-2072728"></a>

## asio::basic_writable_pipe::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 430 · function

```
void asio::basic_writable_pipe::cancel()
```

AST · строки 430–435

```
432 Объявляет — asio::error_code ec;
433 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
434 Вызывает asio::detail::throw_error(ec, "cancel")
```

<a id="sym-2072729"></a>

## asio::basic_writable_pipe::cancel

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 445 · function

```
ASIO_SYNC_OP_VOID asio::basic_writable_pipe::cancel(asio::error_code & ec)
```

AST · строки 445–449

```
447 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
448 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2072730"></a>

## asio::basic_writable_pipe::write_some

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 479 · function

```
std::size_t asio::basic_writable_pipe::write_some(const ConstBufferSequence & buffers)
```

AST · строки 479–486

```
481 Объявляет — asio::error_code ec;
482 Объявляет — std::size_t s = impl_.get_service().write_some( impl_.get_implementation(), buffers, ec);
484 Вызывает asio::detail::throw_error(ec, "write_some")
485 Возвращает s
```

<a id="sym-2072731"></a>

## asio::basic_writable_pipe::write_some

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 505 · function

```
std::size_t asio::basic_writable_pipe::write_some(const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 505–510

```
508 Возвращает impl_.get_service().write_some( impl_.get_implementation(), buffers, ec)
```

<a id="sym-2072732"></a>

## asio::basic_writable_pipe::async_write_some

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 556 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_write_some> (),token,buffers)) asio::basic_writable_pipe::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 556–566

```
563 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_write_some(this), token, buffers)
```

<a id="sym-2072733"></a>

## asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 570 · prototype

```
asio::basic_writable_pipe::basic_writable_pipe(const basic_writable_pipe &)
```

Явное объявление · строки 570–570

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072734"></a>

## asio::basic_writable_pipe::operator =

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 571 · prototype

```
basic_writable_pipe & asio::basic_writable_pipe::operator =(const basic_writable_pipe &)
```

Явное объявление · строки 571–571

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072735"></a>

## asio::basic_writable_pipe::initiate_async_write_some::initiate_async_write_some

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 578 · function

```
asio::basic_writable_pipe::initiate_async_write_some::initiate_async_write_some(basic_writable_pipe * self)
```

AST · строки 578–581

```
579 Инициализирует — : self_(self)
580 Пустое тело функции.
```

<a id="sym-2072736"></a>

## asio::basic_writable_pipe::initiate_async_write_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 583 · function

```
const executor_type & asio::basic_writable_pipe::initiate_async_write_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 583–586

```
585 Возвращает self_->get_executor()
```

<a id="sym-2072737"></a>

## asio::basic_writable_pipe::initiate_async_write_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/basic_writable_pipe.hpp, строка 589 · function

```
void asio::basic_writable_pipe::initiate_async_write_some::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 589–600

```
594 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
594 Операция — type_check
596 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
597 Вызывает self_->impl_.get_service().async_write_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2072738"></a>

## asio::allocator_binder::allocator_binder

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 232 · function

```
asio::allocator_binder::allocator_binder(const allocator_type & s,U && u)
```

AST · строки 232–236

```
233 Инициализирует — : allocator_(s), target_(static_cast<U&&>(u))
235 Пустое тело функции.
```

<a id="sym-2072739"></a>

## asio::allocator_binder::allocator_binder

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 239 · function

```
asio::allocator_binder::allocator_binder(const allocator_binder & other)
```

AST · строки 239–243

```
240 Инициализирует — : allocator_(other.get_allocator()), target_(other.get())
242 Пустое тело функции.
```

<a id="sym-2072740"></a>

## asio::allocator_binder::allocator_binder

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 246 · function

```
asio::allocator_binder::allocator_binder(const allocator_type & s,const allocator_binder & other)
```

AST · строки 246–250

```
247 Инициализирует — : allocator_(s), target_(other.get())
249 Пустое тело функции.
```

<a id="sym-2072741"></a>

## asio::allocator_binder::allocator_binder

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 259 · function

```
asio::allocator_binder::allocator_binder(const allocator_binder<U,OtherAllocator> & other,constraint_t<is_constructible<Allocator,OtherAllocator>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 259–265

```
262 Инициализирует — : allocator_(other.get_allocator()), target_(other.get())
264 Пустое тело функции.
```

<a id="sym-2072742"></a>

## asio::allocator_binder::allocator_binder

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 274 · function

```
asio::allocator_binder::allocator_binder(const allocator_type & s,const allocator_binder<U,OtherAllocator> & other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 274–280

```
277 Инициализирует — : allocator_(s), target_(other.get())
279 Пустое тело функции.
```

<a id="sym-2072743"></a>

## asio::allocator_binder::allocator_binder

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 283 · function

```
asio::allocator_binder::allocator_binder(allocator_binder && other)
```

AST · строки 283–288

```
284 Инициализирует — : allocator_(static_cast<allocator_type&&>( other.get_allocator())), target_(static_cast<T&&>(other.get()))
287 Пустое тело функции.
```

<a id="sym-2072744"></a>

## asio::allocator_binder::allocator_binder

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 291 · function

```
asio::allocator_binder::allocator_binder(const allocator_type & s,allocator_binder && other)
```

AST · строки 291–296

```
293 Инициализирует — : allocator_(s), target_(static_cast<T&&>(other.get()))
295 Пустое тело функции.
```

<a id="sym-2072745"></a>

## asio::allocator_binder::allocator_binder

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 300 · function

```
asio::allocator_binder::allocator_binder(allocator_binder<U,OtherAllocator> && other,constraint_t<is_constructible<Allocator,OtherAllocator>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 300–308

```
304 Инициализирует — : allocator_(static_cast<OtherAllocator&&>( other.get_allocator())), target_(static_cast<U&&>(other.get()))
307 Пустое тело функции.
```

<a id="sym-2072746"></a>

## asio::allocator_binder::allocator_binder

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 313 · function

```
asio::allocator_binder::allocator_binder(const allocator_type & s,allocator_binder<U,OtherAllocator> && other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 313–319

```
316 Инициализирует — : allocator_(s), target_(static_cast<U&&>(other.get()))
318 Пустое тело функции.
```

<a id="sym-2072747"></a>

## asio::allocator_binder::~allocator_binder

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 322 · function

```
asio::allocator_binder::~allocator_binder()
```

AST · строки 322–324

```
323 Пустое тело функции.
```

<a id="sym-2072748"></a>

## asio::allocator_binder::get

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 327 · function

```
target_type & asio::allocator_binder::get()
```

Границы Ctags · строки 327–330

```
329 Возвращает target_
```

<a id="sym-2072749"></a>

## asio::allocator_binder::get

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 333 · function

```
const target_type & asio::allocator_binder::get() const
```

Границы Ctags · строки 333–336

```
335 Возвращает target_
```

<a id="sym-2072750"></a>

## asio::allocator_binder::get_allocator

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 339 · function

```
allocator_type asio::allocator_binder::get_allocator() const
```

AST · строки 339–342

```
341 Возвращает allocator_
```

<a id="sym-2072751"></a>

## asio::allocator_binder::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 346 · function

```
result_of_t<T (Args...)> asio::allocator_binder::operator ()(Args &&...args)
```

AST · строки 346–349

```
348 Возвращает target_(static_cast<Args&&>(args)...)
```

<a id="sym-2072752"></a>

## asio::allocator_binder::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 353 · function

```
result_of_t<T (Args...)> asio::allocator_binder::operator ()(Args &&...args) const
```

AST · строки 353–356

```
355 Возвращает target_(static_cast<Args&&>(args)...)
```

<a id="sym-2072753"></a>

## asio::bind_allocator

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 367 · function

```
ASIO_NODISCARD allocator_binder<decay_t<T>,Allocator> asio::bind_allocator(const Allocator & s,T && t)
```

AST · строки 367–370

```
369 Возвращает allocator_binder<decay_t<T>, Allocator>(s, static_cast<T&&>(t))
```

<a id="sym-2072754"></a>

## asio::detail::allocator_binder_completion_handler_async_result::allocator_binder_completion_handler_async_result

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 381 · function

```
asio::detail::allocator_binder_completion_handler_async_result::allocator_binder_completion_handler_async_result(T &)
```

AST · строки 381–383

```
382 Пустое тело функции.
```

<a id="sym-2072755"></a>

## asio::detail::allocator_binder_completion_handler_async_result::allocator_binder_completion_handler_async_result

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 399 · function

```
asio::detail::allocator_binder_completion_handler_async_result::allocator_binder_completion_handler_async_result(typename TargetAsyncResult::completion_handler_type & handler)
```

AST · строки 399–403

```
401 Инициализирует — : target_(handler)
402 Пустое тело функции.
```

<a id="sym-2072756"></a>

## asio::detail::allocator_binder_completion_handler_async_result::get

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 405 · function

```
decltype(target_.get ()) asio::detail::allocator_binder_completion_handler_async_result::get()
```

Возвращает результат target_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает target_.get()
```

<a id="sym-2072757"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 433 · function

```
asio::async_result::async_result(allocator_binder<T,Allocator> & b)
```

AST · строки 433–437

```
434 Инициализирует — : detail::allocator_binder_completion_handler_async_result< async_result<T, Signature>, Allocator>(b.get())
436 Пустое тело функции.
```

<a id="sym-2072758"></a>

## asio::async_result::init_wrapper::init_wrapper

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 443 · function

```
asio::async_result::init_wrapper::init_wrapper(const Allocator & allocator,Init && init)
```

AST · строки 443–447

```
444 Инициализирует — : allocator_(allocator), initiation_(static_cast<Init&&>(init))
446 Пустое тело функции.
```

<a id="sym-2072759"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 450 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args)
```

AST · строки 450–456

```
452 Вызывает static_cast<Initiation&&>(initiation_)( allocator_binder<decay_t<Handler>, Allocator>( allocator_, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-2072760"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 459 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args) const
```

AST · строки 459–465

```
461 Вызывает initiation_( allocator_binder<decay_t<Handler>, Allocator>( allocator_, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-2072761"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 472 · function

```
decltype(async_initiate<T,Signature> (declval<init_wrapper<decay_t<Initiation>>> (),token.get (),static_cast<Args &&> (args)...)) asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 472–483

```
479 Возвращает async_initiate<T, Signature>( init_wrapper<decay_t<Initiation>>(token.get_allocator(), static_cast<Initiation&&>(initiation)), token.get(), static_cast<Args&&>(args)...)
```

<a id="sym-2072762"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 486 · prototype

```
asio::async_result::async_result(const async_result &)
```

Явное объявление · строки 486–486

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072763"></a>

## asio::async_result::operator =

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 487 · prototype

```
async_result & asio::async_result::operator =(const async_result &)
```

Явное объявление · строки 487–487

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072764"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 497 · function

```
Associator<T,DefaultCandidate>::type asio::associator::get(const allocator_binder<T,Allocator> & b)
```

AST · строки 497–501

```
500 Возвращает Associator<T, DefaultCandidate>::get(b.get())
```

<a id="sym-2072765"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 503 · function

```
auto asio::associator::get(const allocator_binder<T,Allocator> & b,const DefaultCandidate & c)
```

AST · строки 503–508

```
507 Возвращает Associator<T, DefaultCandidate>::get(b.get(), c)
```

<a id="sym-2072766"></a>

## asio::associated_allocator::get

Source/ThirdParty/asio/1.30.2/asio/bind_allocator.hpp, строка 516 · function

```
auto asio::associated_allocator::get(const allocator_binder<T,Allocator> & b,const Allocator1 &=Allocator1 ())
```

Возвращает результат b.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–521

```
520 Возвращает b.get_allocator()
```

<a id="sym-2072767"></a>

## asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 233 · function

```
asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_type & s,U && u)
```

AST · строки 233–237

```
234 Инициализирует — : slot_(s), target_(static_cast<U&&>(u))
236 Пустое тело функции.
```

<a id="sym-2072768"></a>

## asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 240 · function

```
asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_binder & other)
```

AST · строки 240–244

```
241 Инициализирует — : slot_(other.get_cancellation_slot()), target_(other.get())
243 Пустое тело функции.
```

<a id="sym-2072769"></a>

## asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 247 · function

```
asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_type & s,const cancellation_slot_binder & other)
```

AST · строки 247–252

```
249 Инициализирует — : slot_(s), target_(other.get())
251 Пустое тело функции.
```

<a id="sym-2072770"></a>

## asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 261 · function

```
asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_binder<U,OtherCancellationSlot> & other,constraint_t<is_constructible<CancellationSlot,OtherCancellationSlot>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 261–269

```
266 Инициализирует — : slot_(other.get_cancellation_slot()), target_(other.get())
268 Пустое тело функции.
```

<a id="sym-2072771"></a>

## asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 278 · function

```
asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_type & s,const cancellation_slot_binder<U,OtherCancellationSlot> & other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 278–284

```
281 Инициализирует — : slot_(s), target_(other.get())
283 Пустое тело функции.
```

<a id="sym-2072772"></a>

## asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 287 · function

```
asio::cancellation_slot_binder::cancellation_slot_binder(cancellation_slot_binder && other)
```

AST · строки 287–292

```
288 Инициализирует — : slot_(static_cast<cancellation_slot_type&&>( other.get_cancellation_slot())), target_(static_cast<T&&>(other.get()))
291 Пустое тело функции.
```

<a id="sym-2072773"></a>

## asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 296 · function

```
asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_type & s,cancellation_slot_binder && other)
```

AST · строки 296–301

```
298 Инициализирует — : slot_(s), target_(static_cast<T&&>(other.get()))
300 Пустое тело функции.
```

<a id="sym-2072774"></a>

## asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 305 · function

```
asio::cancellation_slot_binder::cancellation_slot_binder(cancellation_slot_binder<U,OtherCancellationSlot> && other,constraint_t<is_constructible<CancellationSlot,OtherCancellationSlot>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 305–314

```
310 Инициализирует — : slot_(static_cast<OtherCancellationSlot&&>( other.get_cancellation_slot())), target_(static_cast<U&&>(other.get()))
313 Пустое тело функции.
```

<a id="sym-2072775"></a>

## asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 319 · function

```
asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_type & s,cancellation_slot_binder<U,OtherCancellationSlot> && other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 319–325

```
322 Инициализирует — : slot_(s), target_(static_cast<U&&>(other.get()))
324 Пустое тело функции.
```

<a id="sym-2072776"></a>

## asio::cancellation_slot_binder::~cancellation_slot_binder

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 328 · function

```
asio::cancellation_slot_binder::~cancellation_slot_binder()
```

AST · строки 328–330

```
329 Пустое тело функции.
```

<a id="sym-2072777"></a>

## asio::cancellation_slot_binder::get

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 333 · function

```
target_type & asio::cancellation_slot_binder::get()
```

Границы Ctags · строки 333–336

```
335 Возвращает target_
```

<a id="sym-2072778"></a>

## asio::cancellation_slot_binder::get

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 339 · function

```
const target_type & asio::cancellation_slot_binder::get() const
```

Границы Ctags · строки 339–342

```
341 Возвращает target_
```

<a id="sym-2072779"></a>

## asio::cancellation_slot_binder::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 345 · function

```
cancellation_slot_type asio::cancellation_slot_binder::get_cancellation_slot() const
```

AST · строки 345–348

```
347 Возвращает slot_
```

<a id="sym-2072780"></a>

## asio::cancellation_slot_binder::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 352 · function

```
result_of_t<T (Args...)> asio::cancellation_slot_binder::operator ()(Args &&...args)
```

AST · строки 352–355

```
354 Возвращает target_(static_cast<Args&&>(args)...)
```

<a id="sym-2072781"></a>

## asio::cancellation_slot_binder::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 359 · function

```
result_of_t<T (Args...)> asio::cancellation_slot_binder::operator ()(Args &&...args) const
```

AST · строки 359–362

```
361 Возвращает target_(static_cast<Args&&>(args)...)
```

<a id="sym-2072782"></a>

## asio::bind_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 374 · function

```
ASIO_NODISCARD cancellation_slot_binder<decay_t<T>,CancellationSlot> asio::bind_cancellation_slot(const CancellationSlot & s,T && t)
```

AST · строки 374–378

```
376 Возвращает cancellation_slot_binder<decay_t<T>, CancellationSlot>( s, static_cast<T&&>(t))
```

<a id="sym-2072783"></a>

## asio::detail::cancellation_slot_binder_completion_handler_async_result::cancellation_slot_binder_completion_handler_async_result

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 390 · function

```
asio::detail::cancellation_slot_binder_completion_handler_async_result::cancellation_slot_binder_completion_handler_async_result(T &)
```

AST · строки 390–392

```
391 Пустое тело функции.
```

<a id="sym-2072784"></a>

## asio::detail::cancellation_slot_binder_completion_handler_async_result::cancellation_slot_binder_completion_handler_async_result

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 408 · function

```
asio::detail::cancellation_slot_binder_completion_handler_async_result::cancellation_slot_binder_completion_handler_async_result(typename TargetAsyncResult::completion_handler_type & handler)
```

AST · строки 408–412

```
410 Инициализирует — : target_(handler)
411 Пустое тело функции.
```

<a id="sym-2072785"></a>

## asio::detail::cancellation_slot_binder_completion_handler_async_result::get

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 414 · function

```
decltype(target_.get ()) asio::detail::cancellation_slot_binder_completion_handler_async_result::get()
```

Возвращает результат target_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает target_.get()
```

<a id="sym-2072786"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 442 · function

```
asio::async_result::async_result(cancellation_slot_binder<T,CancellationSlot> & b)
```

AST · строки 442–446

```
443 Инициализирует — : detail::cancellation_slot_binder_completion_handler_async_result< async_result<T, Signature>, CancellationSlot>(b.get())
445 Пустое тело функции.
```

<a id="sym-2072787"></a>

## asio::async_result::init_wrapper::init_wrapper

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 452 · function

```
asio::async_result::init_wrapper::init_wrapper(const CancellationSlot & slot,Init && init)
```

AST · строки 452–456

```
453 Инициализирует — : slot_(slot), initiation_(static_cast<Init&&>(init))
455 Пустое тело функции.
```

<a id="sym-2072788"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 459 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args)
```

AST · строки 459–465

```
461 Вызывает static_cast<Initiation&&>(initiation_)( cancellation_slot_binder<decay_t<Handler>, CancellationSlot>( slot_, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-2072789"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 468 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args) const
```

AST · строки 468–474

```
470 Вызывает initiation_( cancellation_slot_binder<decay_t<Handler>, CancellationSlot>( slot_, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-2072790"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 481 · function

```
decltype(async_initiate<T,Signature> (declval<init_wrapper<decay_t<Initiation>>> (),token.get (),static_cast<Args &&> (args)...)) asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 481–493

```
488 Возвращает async_initiate<T, Signature>( init_wrapper<decay_t<Initiation>>( token.get_cancellation_slot(), static_cast<Initiation&&>(initiation)), token.get(), static_cast<Args&&>(args)...)
```

<a id="sym-2072791"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 496 · prototype

```
asio::async_result::async_result(const async_result &)
```

Явное объявление · строки 496–496

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072792"></a>

## asio::async_result::operator =

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 497 · prototype

```
async_result & asio::async_result::operator =(const async_result &)
```

Явное объявление · строки 497–497

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072793"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 509 · function

```
Associator<T,DefaultCandidate>::type asio::associator::get(const cancellation_slot_binder<T,CancellationSlot> & b)
```

AST · строки 509–513

```
512 Возвращает Associator<T, DefaultCandidate>::get(b.get())
```

<a id="sym-2072794"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 515 · function

```
auto asio::associator::get(const cancellation_slot_binder<T,CancellationSlot> & b,const DefaultCandidate & c)
```

AST · строки 515–520

```
519 Возвращает Associator<T, DefaultCandidate>::get(b.get(), c)
```

<a id="sym-2072795"></a>

## asio::associated_cancellation_slot::get

Source/ThirdParty/asio/1.30.2/asio/bind_cancellation_slot.hpp, строка 530 · function

```
auto asio::associated_cancellation_slot::get(const cancellation_slot_binder<T,CancellationSlot> & b,const CancellationSlot1 &=CancellationSlot1 ())
```

Возвращает результат b.get_cancellation_slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–535

```
534 Возвращает b.get_cancellation_slot()
```

<a id="sym-2072796"></a>

## asio::detail::executor_binder_base::executor_binder_base

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 160 · function

```
asio::detail::executor_binder_base::executor_binder_base(E && e,U && u)
```

AST · строки 160–164

```
161 Инициализирует — : executor_(static_cast<E&&>(e)), target_(executor_arg_t(), executor_, static_cast<U&&>(u))
163 Пустое тело функции.
```

<a id="sym-2072797"></a>

## asio::detail::executor_binder_base::executor_binder_base

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 175 · function

```
asio::detail::executor_binder_base::executor_binder_base(E && e,U && u)
```

AST · строки 175–179

```
176 Инициализирует — : executor_(static_cast<E&&>(e)), target_(static_cast<U&&>(u))
178 Пустое тело функции.
```

<a id="sym-2072798"></a>

## asio::executor_binder::executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 274 · function

```
asio::executor_binder::executor_binder(executor_arg_t,const executor_type & e,U && u)
```

AST · строки 274–278

```
276 Инициализирует — : base_type(e, static_cast<U&&>(u))
277 Пустое тело функции.
```

<a id="sym-2072799"></a>

## asio::executor_binder::executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 281 · function

```
asio::executor_binder::executor_binder(const executor_binder & other)
```

AST · строки 281–284

```
282 Инициализирует — : base_type(other.get_executor(), other.get())
283 Пустое тело функции.
```

<a id="sym-2072800"></a>

## asio::executor_binder::executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 287 · function

```
asio::executor_binder::executor_binder(executor_arg_t,const executor_type & e,const executor_binder & other)
```

AST · строки 287–291

```
289 Инициализирует — : base_type(e, other.get())
290 Пустое тело функции.
```

<a id="sym-2072801"></a>

## asio::executor_binder::executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 300 · function

```
asio::executor_binder::executor_binder(const executor_binder<U,OtherExecutor> & other,constraint_t<is_constructible<Executor,OtherExecutor>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 300–305

```
303 Инициализирует — : base_type(other.get_executor(), other.get())
304 Пустое тело функции.
```

<a id="sym-2072802"></a>

## asio::executor_binder::executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 314 · function

```
asio::executor_binder::executor_binder(executor_arg_t,const executor_type & e,const executor_binder<U,OtherExecutor> & other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 314–319

```
317 Инициализирует — : base_type(e, other.get())
318 Пустое тело функции.
```

<a id="sym-2072803"></a>

## asio::executor_binder::executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 322 · function

```
asio::executor_binder::executor_binder(executor_binder && other)
```

AST · строки 322–326

```
323 Инициализирует — : base_type(static_cast<executor_type&&>(other.get_executor()), static_cast<T&&>(other.get()))
325 Пустое тело функции.
```

<a id="sym-2072804"></a>

## asio::executor_binder::executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 329 · function

```
asio::executor_binder::executor_binder(executor_arg_t,const executor_type & e,executor_binder && other)
```

AST · строки 329–333

```
331 Инициализирует — : base_type(e, static_cast<T&&>(other.get()))
332 Пустое тело функции.
```

<a id="sym-2072805"></a>

## asio::executor_binder::executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 337 · function

```
asio::executor_binder::executor_binder(executor_binder<U,OtherExecutor> && other,constraint_t<is_constructible<Executor,OtherExecutor>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 337–343

```
340 Инициализирует — : base_type(static_cast<OtherExecutor&&>(other.get_executor()), static_cast<U&&>(other.get()))
342 Пустое тело функции.
```

<a id="sym-2072806"></a>

## asio::executor_binder::executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 348 · function

```
asio::executor_binder::executor_binder(executor_arg_t,const executor_type & e,executor_binder<U,OtherExecutor> && other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 348–353

```
351 Инициализирует — : base_type(e, static_cast<U&&>(other.get()))
352 Пустое тело функции.
```

<a id="sym-2072807"></a>

## asio::executor_binder::~executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 356 · function

```
asio::executor_binder::~executor_binder()
```

AST · строки 356–358

```
357 Пустое тело функции.
```

<a id="sym-2072808"></a>

## asio::executor_binder::get

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 361 · function

```
target_type & asio::executor_binder::get()
```

Границы Ctags · строки 361–364

```
363 Возвращает this->target_
```

<a id="sym-2072809"></a>

## asio::executor_binder::get

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 367 · function

```
const target_type & asio::executor_binder::get() const
```

Границы Ctags · строки 367–370

```
369 Возвращает this->target_
```

<a id="sym-2072810"></a>

## asio::executor_binder::get_executor

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 373 · function

```
executor_type asio::executor_binder::get_executor() const
```

AST · строки 373–376

```
375 Возвращает this->executor_
```

<a id="sym-2072811"></a>

## asio::executor_binder::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 380 · function

```
result_of_t<T (Args...)> asio::executor_binder::operator ()(Args &&...args)
```

AST · строки 380–383

```
382 Возвращает this->target_(static_cast<Args&&>(args)...)
```

<a id="sym-2072812"></a>

## asio::executor_binder::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 387 · function

```
result_of_t<T (Args...)> asio::executor_binder::operator ()(Args &&...args) const
```

AST · строки 387–390

```
389 Возвращает this->target_(static_cast<Args&&>(args)...)
```

<a id="sym-2072813"></a>

## asio::bind_executor

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 400 · function

```
ASIO_NODISCARD executor_binder<decay_t<T>,Executor> asio::bind_executor(const Executor & ex,T && t,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 400–407

```
405 Возвращает executor_binder<decay_t<T>, Executor>( executor_arg_t(), ex, static_cast<T&&>(t))
```

<a id="sym-2072814"></a>

## asio::bind_executor

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 413 · function

```
ASIO_NODISCARD executor_binder<decay_t<T>,typename ExecutionContext::executor_type> asio::bind_executor(ExecutionContext & ctx,T && t,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 413–420

```
418 Возвращает executor_binder<decay_t<T>, typename ExecutionContext::executor_type>( executor_arg_t(), ctx.get_executor(), static_cast<T&&>(t))
```

<a id="sym-2072815"></a>

## asio::detail::executor_binder_completion_handler_async_result::executor_binder_completion_handler_async_result

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 435 · function

```
asio::detail::executor_binder_completion_handler_async_result::executor_binder_completion_handler_async_result(T &)
```

AST · строки 435–437

```
436 Пустое тело функции.
```

<a id="sym-2072816"></a>

## asio::detail::executor_binder_completion_handler_async_result::executor_binder_completion_handler_async_result

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 453 · function

```
asio::detail::executor_binder_completion_handler_async_result::executor_binder_completion_handler_async_result(typename TargetAsyncResult::completion_handler_type & handler)
```

AST · строки 453–457

```
455 Инициализирует — : target_(handler)
456 Пустое тело функции.
```

<a id="sym-2072817"></a>

## asio::detail::executor_binder_completion_handler_async_result::get

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 459 · function

```
decltype(target_.get ()) asio::detail::executor_binder_completion_handler_async_result::get()
```

Возвращает результат target_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает target_.get()
```

<a id="sym-2072818"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 487 · function

```
asio::async_result::async_result(executor_binder<T,Executor> & b)
```

AST · строки 487–491

```
488 Инициализирует — : detail::executor_binder_completion_handler_async_result< async_result<T, Signature>, Executor>(b.get())
490 Пустое тело функции.
```

<a id="sym-2072819"></a>

## asio::async_result::init_wrapper::init_wrapper

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 497 · function

```
asio::async_result::init_wrapper::init_wrapper(const Executor & ex,Init && init)
```

AST · строки 497–501

```
498 Инициализирует — : ex_(ex), initiation_(static_cast<Init&&>(init))
500 Пустое тело функции.
```

<a id="sym-2072820"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 504 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args)
```

AST · строки 504–510

```
506 Вызывает static_cast<Initiation&&>(initiation_)( executor_binder<decay_t<Handler>, Executor>( executor_arg_t(), ex_, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-2072821"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 513 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args) const
```

AST · строки 513–519

```
515 Вызывает initiation_( executor_binder<decay_t<Handler>, Executor>( executor_arg_t(), ex_, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-2072822"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 526 · function

```
decltype(async_initiate<T,Signature> (declval<init_wrapper<decay_t<Initiation>>> (),token.get (),static_cast<Args &&> (args)...)) asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 526–537

```
533 Возвращает async_initiate<T, Signature>( init_wrapper<decay_t<Initiation>>( token.get_executor(), static_cast<Initiation&&>(initiation)), token.get(), static_cast<Args&&>(args)...)
```

<a id="sym-2072823"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 540 · prototype

```
asio::async_result::async_result(const async_result &)
```

Явное объявление · строки 540–540

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072824"></a>

## asio::async_result::operator =

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 541 · prototype

```
async_result & asio::async_result::operator =(const async_result &)
```

Явное объявление · строки 541–541

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072825"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 549 · function

```
Associator<T,DefaultCandidate>::type asio::associator::get(const executor_binder<T,Executor> & b)
```

AST · строки 549–553

```
552 Возвращает Associator<T, DefaultCandidate>::get(b.get())
```

<a id="sym-2072826"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 555 · function

```
auto asio::associator::get(const executor_binder<T,Executor> & b,const DefaultCandidate & c)
```

AST · строки 555–560

```
559 Возвращает Associator<T, DefaultCandidate>::get(b.get(), c)
```

<a id="sym-2072827"></a>

## asio::associated_executor::get

Source/ThirdParty/asio/1.30.2/asio/bind_executor.hpp, строка 568 · function

```
auto asio::associated_executor::get(const executor_binder<T,Executor> & b,const Executor1 &=Executor1 ())
```

Возвращает результат b.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–573

```
572 Возвращает b.get_executor()
```

<a id="sym-2072828"></a>

## asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 233 · function

```
asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_type & e,U && u)
```

AST · строки 233–238

```
235 Инициализирует — : executor_(e), target_(static_cast<U&&>(u))
237 Пустое тело функции.
```

<a id="sym-2072829"></a>

## asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 241 · function

```
asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_binder & other)
```

AST · строки 241–245

```
242 Инициализирует — : executor_(other.get_immediate_executor()), target_(other.get())
244 Пустое тело функции.
```

<a id="sym-2072830"></a>

## asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 248 · function

```
asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_type & e,const immediate_executor_binder & other)
```

AST · строки 248–253

```
250 Инициализирует — : executor_(e), target_(other.get())
252 Пустое тело функции.
```

<a id="sym-2072831"></a>

## asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 262 · function

```
asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_binder<U,OtherExecutor> & other,constraint_t<is_constructible<Executor,OtherExecutor>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 262–269

```
266 Инициализирует — : executor_(other.get_immediate_executor()), target_(other.get())
268 Пустое тело функции.
```

<a id="sym-2072832"></a>

## asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 278 · function

```
asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_type & e,const immediate_executor_binder<U,OtherExecutor> & other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 278–284

```
281 Инициализирует — : executor_(e), target_(other.get())
283 Пустое тело функции.
```

<a id="sym-2072833"></a>

## asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 287 · function

```
asio::immediate_executor_binder::immediate_executor_binder(immediate_executor_binder && other)
```

AST · строки 287–292

```
288 Инициализирует — : executor_(static_cast<immediate_executor_type&&>( other.get_immediate_executor())), target_(static_cast<T&&>(other.get()))
291 Пустое тело функции.
```

<a id="sym-2072834"></a>

## asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 296 · function

```
asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_type & e,immediate_executor_binder && other)
```

AST · строки 296–301

```
298 Инициализирует — : executor_(e), target_(static_cast<T&&>(other.get()))
300 Пустое тело функции.
```

<a id="sym-2072835"></a>

## asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 305 · function

```
asio::immediate_executor_binder::immediate_executor_binder(immediate_executor_binder<U,OtherExecutor> && other,constraint_t<is_constructible<Executor,OtherExecutor>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 305–313

```
309 Инициализирует — : executor_(static_cast<OtherExecutor&&>( other.get_immediate_executor())), target_(static_cast<U&&>(other.get()))
312 Пустое тело функции.
```

<a id="sym-2072836"></a>

## asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 318 · function

```
asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_type & e,immediate_executor_binder<U,OtherExecutor> && other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 318–324

```
321 Инициализирует — : executor_(e), target_(static_cast<U&&>(other.get()))
323 Пустое тело функции.
```

<a id="sym-2072837"></a>

## asio::immediate_executor_binder::~immediate_executor_binder

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 327 · function

```
asio::immediate_executor_binder::~immediate_executor_binder()
```

AST · строки 327–329

```
328 Пустое тело функции.
```

<a id="sym-2072838"></a>

## asio::immediate_executor_binder::get

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 332 · function

```
target_type & asio::immediate_executor_binder::get()
```

Границы Ctags · строки 332–335

```
334 Возвращает target_
```

<a id="sym-2072839"></a>

## asio::immediate_executor_binder::get

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 338 · function

```
const target_type & asio::immediate_executor_binder::get() const
```

Границы Ctags · строки 338–341

```
340 Возвращает target_
```

<a id="sym-2072840"></a>

## asio::immediate_executor_binder::get_immediate_executor

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 344 · function

```
immediate_executor_type asio::immediate_executor_binder::get_immediate_executor() const
```

AST · строки 344–347

```
346 Возвращает executor_
```

<a id="sym-2072841"></a>

## asio::immediate_executor_binder::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 351 · function

```
result_of_t<T (Args...)> asio::immediate_executor_binder::operator ()(Args &&...args)
```

AST · строки 351–354

```
353 Возвращает target_(static_cast<Args&&>(args)...)
```

<a id="sym-2072842"></a>

## asio::immediate_executor_binder::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 358 · function

```
result_of_t<T (Args...)> asio::immediate_executor_binder::operator ()(Args &&...args) const
```

AST · строки 358–361

```
360 Возвращает target_(static_cast<Args&&>(args)...)
```

<a id="sym-2072843"></a>

## asio::bind_immediate_executor

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 372 · function

```
ASIO_NODISCARD immediate_executor_binder<decay_t<T>,Executor> asio::bind_immediate_executor(const Executor & e,T && t)
```

AST · строки 372–377

```
374 Возвращает immediate_executor_binder< decay_t<T>, Executor>( e, static_cast<T&&>(t))
```

<a id="sym-2072844"></a>

## asio::detail::immediate_executor_binder_completion_handler_async_result::immediate_executor_binder_completion_handler_async_result

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 388 · function

```
asio::detail::immediate_executor_binder_completion_handler_async_result::immediate_executor_binder_completion_handler_async_result(T &)
```

AST · строки 388–390

```
389 Пустое тело функции.
```

<a id="sym-2072845"></a>

## asio::detail::immediate_executor_binder_completion_handler_async_result::immediate_executor_binder_completion_handler_async_result

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 408 · function

```
asio::detail::immediate_executor_binder_completion_handler_async_result::immediate_executor_binder_completion_handler_async_result(typename TargetAsyncResult::completion_handler_type & handler)
```

AST · строки 408–412

```
410 Инициализирует — : target_(handler)
411 Пустое тело функции.
```

<a id="sym-2072846"></a>

## asio::detail::immediate_executor_binder_completion_handler_async_result::get

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 414 · function

```
decltype(target_.get ()) asio::detail::immediate_executor_binder_completion_handler_async_result::get()
```

Возвращает результат target_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает target_.get()
```

<a id="sym-2072847"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 445 · function

```
asio::async_result::async_result(immediate_executor_binder<T,Executor> & b)
```

AST · строки 445–449

```
446 Инициализирует — : detail::immediate_executor_binder_completion_handler_async_result< async_result<T, Signature>, Executor>(b.get())
448 Пустое тело функции.
```

<a id="sym-2072848"></a>

## asio::async_result::init_wrapper::init_wrapper

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 455 · function

```
asio::async_result::init_wrapper::init_wrapper(const Executor & e,Init && init)
```

AST · строки 455–459

```
456 Инициализирует — : executor_(e), initiation_(static_cast<Init&&>(init))
458 Пустое тело функции.
```

<a id="sym-2072849"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 462 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args)
```

AST · строки 462–469

```
464 Вызывает static_cast<Initiation&&>(initiation_)( immediate_executor_binder< decay_t<Handler>, Executor>( executor_, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-2072850"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 472 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args) const
```

AST · строки 472–479

```
474 Вызывает initiation_( immediate_executor_binder< decay_t<Handler>, Executor>( executor_, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-2072851"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 486 · function

```
decltype(async_initiate<T,Signature> (declval<init_wrapper<decay_t<Initiation>>> (),token.get (),static_cast<Args &&> (args)...)) asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 486–498

```
493 Возвращает async_initiate<T, Signature>( init_wrapper<decay_t<Initiation>>( token.get_immediate_executor(), static_cast<Initiation&&>(initiation)), token.get(), static_cast<Args&&>(args)...)
```

<a id="sym-2072852"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 501 · prototype

```
asio::async_result::async_result(const async_result &)
```

Явное объявление · строки 501–501

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072853"></a>

## asio::async_result::operator =

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 502 · prototype

```
async_result & asio::async_result::operator =(const async_result &)
```

Явное объявление · строки 502–502

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2072854"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 514 · function

```
Associator<T,DefaultCandidate>::type asio::associator::get(const immediate_executor_binder<T,Executor> & b)
```

AST · строки 514–518

```
517 Возвращает Associator<T, DefaultCandidate>::get(b.get())
```

<a id="sym-2072855"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 520 · function

```
auto asio::associator::get(const immediate_executor_binder<T,Executor> & b,const DefaultCandidate & c)
```

AST · строки 520–525

```
524 Возвращает Associator<T, DefaultCandidate>::get(b.get(), c)
```

<a id="sym-2072856"></a>

## asio::associated_immediate_executor::get

Source/ThirdParty/asio/1.30.2/asio/bind_immediate_executor.hpp, строка 535 · function

```
auto asio::associated_immediate_executor::get(const immediate_executor_binder<T,Executor> & b,const Executor1 &=Executor1 ())
```

Возвращает результат b.get_immediate_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–540

```
539 Возвращает b.get_immediate_executor()
```

<a id="sym-2072857"></a>

## asio::mutable_buffer::mutable_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 82 · function

```
asio::mutable_buffer::mutable_buffer()
```

AST · строки 82–86

```
83 Инициализирует — : data_(0), size_(0)
85 Пустое тело функции.
```

<a id="sym-2072858"></a>

## asio::mutable_buffer::mutable_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 89 · function

```
asio::mutable_buffer::mutable_buffer(void * data,std::size_t size)
```

AST · строки 89–93

```
90 Инициализирует — : data_(data), size_(size)
92 Пустое тело функции.
```

<a id="sym-2072859"></a>

## asio::mutable_buffer::mutable_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 96 · function

```
asio::mutable_buffer::mutable_buffer(void * data,std::size_t size,asio::detail::function<void ()> debug_check)
```

AST · строки 96–102

```
98 Инициализирует — : data_(data), size_(size), debug_check_(debug_check)
101 Пустое тело функции.
```

<a id="sym-2072860"></a>

## asio::mutable_buffer::get_debug_check

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 104 · function

```
const asio::detail::function<void ()> & asio::mutable_buffer::get_debug_check() const
```

Границы Ctags · строки 104–107

```
106 Возвращает debug_check_
```

<a id="sym-2072861"></a>

## asio::mutable_buffer::data

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 111 · function

```
void * asio::mutable_buffer::data() const
```

AST · строки 111–118

```
113 Ветка препроцессора — #if defined(ASIO_ENABLE_BUFFER_DEBUGGING)
114   Если (size_ && debug_check_)
115     Вызывает debug_check_()
117 Возвращает data_
```

<a id="sym-2072862"></a>

## asio::mutable_buffer::size

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 121 · function

```
std::size_t asio::mutable_buffer::size() const
```

AST · строки 121–124

```
123 Возвращает size_
```

<a id="sym-2072863"></a>

## asio::mutable_buffer::operator +=

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 127 · function

```
mutable_buffer & asio::mutable_buffer::operator +=(std::size_t n)
```

Границы Ctags · строки 127–133

```
129 Объявляет — std::size_t offset = n < size_ ? n : size_;
130 Записывает в data_ значение static_cast<char*>(data_) + offset
131 Обновляет size_ операцией -= с offset
132 Возвращает *this
```

<a id="sym-2072864"></a>

## asio::mutable_buffers_1::mutable_buffers_1

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 159 · function

```
asio::mutable_buffers_1::mutable_buffers_1(void * data,std::size_t size)
```

AST · строки 159–162

```
160 Инициализирует — : mutable_buffer(data, size)
161 Пустое тело функции.
```

<a id="sym-2072865"></a>

## asio::mutable_buffers_1::mutable_buffers_1

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 165 · function

```
asio::mutable_buffers_1::mutable_buffers_1(void * data,std::size_t size,asio::detail::function<void ()> debug_check)
```

AST · строки 165–169

```
167 Инициализирует — : mutable_buffer(data, size, debug_check)
168 Пустое тело функции.
```

<a id="sym-2072866"></a>

## asio::mutable_buffers_1::mutable_buffers_1

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 173 · function

```
asio::mutable_buffers_1::mutable_buffers_1(const mutable_buffer & b)
```

AST · строки 173–176

```
174 Инициализирует — : mutable_buffer(b)
175 Пустое тело функции.
```

<a id="sym-2072867"></a>

## asio::mutable_buffers_1::begin

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 179 · function

```
const_iterator asio::mutable_buffers_1::begin() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 179–182

```
181 Возвращает this
```

<a id="sym-2072868"></a>

## asio::mutable_buffers_1::end

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 185 · function

```
const_iterator asio::mutable_buffers_1::end() const
```

AST · строки 185–188

```
187 Возвращает begin() + 1
```

<a id="sym-2072869"></a>

## asio::const_buffer::const_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 216 · function

```
asio::const_buffer::const_buffer()
```

AST · строки 216–220

```
217 Инициализирует — : data_(0), size_(0)
219 Пустое тело функции.
```

<a id="sym-2072870"></a>

## asio::const_buffer::const_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 223 · function

```
asio::const_buffer::const_buffer(const void * data,std::size_t size)
```

AST · строки 223–227

```
224 Инициализирует — : data_(data), size_(size)
226 Пустое тело функции.
```

<a id="sym-2072871"></a>

## asio::const_buffer::const_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 230 · function

```
asio::const_buffer::const_buffer(const mutable_buffer & b)
```

Границы Ctags · строки 230–237

```
236 Пустое тело функции.
```

<a id="sym-2072872"></a>

## asio::const_buffer::const_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 240 · function

```
asio::const_buffer::const_buffer(const void * data,std::size_t size,asio::detail::function<void ()> debug_check)
```

AST · строки 240–246

```
242 Инициализирует — : data_(data), size_(size), debug_check_(debug_check)
245 Пустое тело функции.
```

<a id="sym-2072873"></a>

## asio::const_buffer::get_debug_check

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 248 · function

```
const asio::detail::function<void ()> & asio::const_buffer::get_debug_check() const
```

Границы Ctags · строки 248–251

```
250 Возвращает debug_check_
```

<a id="sym-2072874"></a>

## asio::const_buffer::data

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 255 · function

```
const void * asio::const_buffer::data() const
```

AST · строки 255–262

```
257 Ветка препроцессора — #if defined(ASIO_ENABLE_BUFFER_DEBUGGING)
258   Если (size_ && debug_check_)
259     Вызывает debug_check_()
261 Возвращает data_
```

<a id="sym-2072875"></a>

## asio::const_buffer::size

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 265 · function

```
std::size_t asio::const_buffer::size() const
```

AST · строки 265–268

```
267 Возвращает size_
```

<a id="sym-2072876"></a>

## asio::const_buffer::operator +=

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 271 · function

```
const_buffer & asio::const_buffer::operator +=(std::size_t n)
```

Границы Ctags · строки 271–277

```
273 Объявляет — std::size_t offset = n < size_ ? n : size_;
274 Записывает в data_ значение static_cast<const char*>(data_) + offset
275 Обновляет size_ операцией -= с offset
276 Возвращает *this
```

<a id="sym-2072877"></a>

## asio::const_buffers_1::const_buffers_1

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 303 · function

```
asio::const_buffers_1::const_buffers_1(const void * data,std::size_t size)
```

AST · строки 303–306

```
304 Инициализирует — : const_buffer(data, size)
305 Пустое тело функции.
```

<a id="sym-2072878"></a>

## asio::const_buffers_1::const_buffers_1

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 309 · function

```
asio::const_buffers_1::const_buffers_1(const void * data,std::size_t size,asio::detail::function<void ()> debug_check)
```

AST · строки 309–313

```
311 Инициализирует — : const_buffer(data, size, debug_check)
312 Пустое тело функции.
```

<a id="sym-2072879"></a>

## asio::const_buffers_1::const_buffers_1

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 317 · function

```
asio::const_buffers_1::const_buffers_1(const const_buffer & b)
```

AST · строки 317–320

```
318 Инициализирует — : const_buffer(b)
319 Пустое тело функции.
```

<a id="sym-2072880"></a>

## asio::const_buffers_1::begin

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 323 · function

```
const_iterator asio::const_buffers_1::begin() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 323–326

```
325 Возвращает this
```

<a id="sym-2072881"></a>

## asio::const_buffers_1::end

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 329 · function

```
const_iterator asio::const_buffers_1::end() const
```

AST · строки 329–332

```
331 Возвращает begin() + 1
```

<a id="sym-2072882"></a>

## asio::null_buffers::begin

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 350 · function

```
const_iterator asio::null_buffers::begin() const
```

Применяет унарный оператор & к buf_ и возвращает результат.

AST · строки 350–353

```
352 Возвращает &buf_
```

<a id="sym-2072883"></a>

## asio::null_buffers::end

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 356 · function

```
const_iterator asio::null_buffers::end() const
```

Применяет унарный оператор & к buf_ и возвращает результат.

AST · строки 356–359

```
358 Возвращает &buf_
```

<a id="sym-2072884"></a>

## asio::buffer_sequence_begin

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 374 · function

```
const mutable_buffer * asio::buffer_sequence_begin(const MutableBuffer & b,constraint_t<is_convertible<const MutableBuffer *,const mutable_buffer * >::value>=0)
```

AST · строки 374–380

```
379 Возвращает static_cast<const mutable_buffer*>(detail::addressof(b))
```

<a id="sym-2072885"></a>

## asio::buffer_sequence_begin

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 384 · function

```
const const_buffer * asio::buffer_sequence_begin(const ConstBuffer & b,constraint_t<is_convertible<const ConstBuffer *,const const_buffer * >::value>=0)
```

AST · строки 384–390

```
389 Возвращает static_cast<const const_buffer*>(detail::addressof(b))
```

<a id="sym-2072886"></a>

## asio::buffer_sequence_begin

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 394 · function

```
auto asio::buffer_sequence_begin(C & c,constraint_t<!is_convertible<const C *,const mutable_buffer * >::value &&!is_convertible<const C *,const const_buffer * >::value>=0)
```

Возвращает результат c.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–401

```
400 Возвращает c.begin()
```

<a id="sym-2072887"></a>

## asio::buffer_sequence_begin

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 405 · function

```
auto asio::buffer_sequence_begin(const C & c,constraint_t<!is_convertible<const C *,const mutable_buffer * >::value &&!is_convertible<const C *,const const_buffer * >::value>=0)
```

Возвращает результат c.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–412

```
411 Возвращает c.begin()
```

<a id="sym-2072888"></a>

## asio::buffer_sequence_end

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 425 · function

```
const mutable_buffer * asio::buffer_sequence_end(const MutableBuffer & b,constraint_t<is_convertible<const MutableBuffer *,const mutable_buffer * >::value>=0)
```

AST · строки 425–431

```
430 Возвращает static_cast<const mutable_buffer*>(detail::addressof(b)) + 1
```

<a id="sym-2072889"></a>

## asio::buffer_sequence_end

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 435 · function

```
const const_buffer * asio::buffer_sequence_end(const ConstBuffer & b,constraint_t<is_convertible<const ConstBuffer *,const const_buffer * >::value>=0)
```

AST · строки 435–441

```
440 Возвращает static_cast<const const_buffer*>(detail::addressof(b)) + 1
```

<a id="sym-2072890"></a>

## asio::buffer_sequence_end

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 445 · function

```
auto asio::buffer_sequence_end(C & c,constraint_t<!is_convertible<const C *,const mutable_buffer * >::value &&!is_convertible<const C *,const const_buffer * >::value>=0)
```

Возвращает результат c.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–452

```
451 Возвращает c.end()
```

<a id="sym-2072891"></a>

## asio::buffer_sequence_end

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 456 · function

```
auto asio::buffer_sequence_end(const C & c,constraint_t<!is_convertible<const C *,const mutable_buffer * >::value &&!is_convertible<const C *,const const_buffer * >::value>=0)
```

Возвращает результат c.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–463

```
462 Возвращает c.end()
```

<a id="sym-2072892"></a>

## asio::detail::buffer_size

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 486 · function

```
std::size_t asio::detail::buffer_size(one_buffer,Iterator begin,Iterator)
```

AST · строки 486–490

```
489 Возвращает const_buffer(*begin).size()
```

<a id="sym-2072893"></a>

## asio::detail::buffer_size

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 493 · function

```
std::size_t asio::detail::buffer_size(multiple_buffers,Iterator begin,Iterator end)
```

AST · строки 493–506

```
496 Объявляет — std::size_t total_buffer_size = 0;
498 Объявляет — Iterator iter = begin;
499 Цикл — for (; iter != end; ++iter)
501   Объявляет — const_buffer b(*iter);
502   Обновляет total_buffer_size операцией += с b.size()
505 Возвращает total_buffer_size
```

<a id="sym-2072894"></a>

## asio::buffer_size

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 529 · function

```
std::size_t asio::buffer_size(const BufferSequence & b)
```

AST · строки 529–535

```
531 Возвращает detail::buffer_size( detail::buffer_sequence_cardinality<BufferSequence>(), asio::buffer_sequence_begin(b), asio::buffer_sequence_end(b))
```

<a id="sym-2072895"></a>

## asio::buffer_cast

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 564 · function

```
PointerToPodType asio::buffer_cast(const mutable_buffer & b)
```

AST · строки 564–567

```
566 Возвращает static_cast<PointerToPodType>(b.data())
```

<a id="sym-2072896"></a>

## asio::buffer_cast

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 571 · function

```
PointerToPodType asio::buffer_cast(const const_buffer & b)
```

AST · строки 571–574

```
573 Возвращает static_cast<PointerToPodType>(b.data())
```

<a id="sym-2072897"></a>

## asio::operator +

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 584 · function

```
mutable_buffer asio::operator +(const mutable_buffer & b,std::size_t n)
```

AST с фрагментами · строки 584–595

```
587 Объявляет — std::size_t offset = n < b.size() ? n : b.size();
588 Объявляет — char* new_data = static_cast<char*>(b.data()) + offset;
589 Объявляет — std::size_t new_size = b.size() - offset;
590 Возвращает mutable_buffer(new_data, new_size #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , b.get_debug_check() #endif // ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-2072898"></a>

## asio::operator +

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 601 · function

```
mutable_buffer asio::operator +(std::size_t n,const mutable_buffer & b)
```

AST · строки 601–605

```
604 Возвращает b + n
```

<a id="sym-2072899"></a>

## asio::operator +

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 611 · function

```
const_buffer asio::operator +(const const_buffer & b,std::size_t n)
```

AST с фрагментами · строки 611–622

```
614 Объявляет — std::size_t offset = n < b.size() ? n : b.size();
615 Объявляет — const char* new_data = static_cast<const char*>(b.data()) + offset;
616 Объявляет — std::size_t new_size = b.size() - offset;
617 Возвращает const_buffer(new_data, new_size #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , b.get_debug_check() #endif // ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-2072900"></a>

## asio::operator +

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 628 · function

```
const_buffer asio::operator +(std::size_t n,const const_buffer & b)
```

AST · строки 628–632

```
631 Возвращает b + n
```

<a id="sym-2072901"></a>

## asio::detail::buffer_debug_check::buffer_debug_check

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 641 · function

```
asio::detail::buffer_debug_check::buffer_debug_check(Iterator iter)
```

AST · строки 641–644

```
642 Инициализирует — : iter_(iter)
643 Пустое тело функции.
```

<a id="sym-2072902"></a>

## asio::detail::buffer_debug_check::~buffer_debug_check

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 646 · function

```
asio::detail::buffer_debug_check::~buffer_debug_check()
```

AST · строки 646–654

```
648 Ветка препроцессора — #if defined(ASIO_MSVC) && (ASIO_MSVC == 1400)
652   Записывает в iter_ значение Iterator()
```

<a id="sym-2072903"></a>

## asio::detail::buffer_debug_check::operator ()

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 656 · function

```
void asio::detail::buffer_debug_check::operator ()()
```

AST · строки 656–659

```
658 Операция — (void)*iter_
```

<a id="sym-2072904"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 862 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(const mutable_buffer & b)
```

Возвращает результат ASIO_MUTABLE_BUFFER с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–866

```
865 Возвращает ASIO_MUTABLE_BUFFER(b)
```

<a id="sym-2072905"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 875 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(const mutable_buffer & b,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 875–887

```
879 Возвращает ASIO_MUTABLE_BUFFER( mutable_buffer(b.data(), b.size() < max_size_in_bytes ? b.size() : max_size_in_bytes #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , b.get_debug_check() #endif // ASIO_ENABLE_BUFFER_DEBUGGING ))
```

<a id="sym-2072906"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 893 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const const_buffer & b)
```

Возвращает результат ASIO_CONST_BUFFER с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–897

```
896 Возвращает ASIO_CONST_BUFFER(b)
```

<a id="sym-2072907"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 906 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const const_buffer & b,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 906–917

```
910 Возвращает ASIO_CONST_BUFFER(b.data(), b.size() < max_size_in_bytes ? b.size() : max_size_in_bytes #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , b.get_debug_check() #endif // ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-2072908"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 923 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(void * data,std::size_t size_in_bytes)
```

Возвращает результат ASIO_MUTABLE_BUFFER с аргументами data, size_in_bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 923–927

```
926 Возвращает ASIO_MUTABLE_BUFFER(data, size_in_bytes)
```

<a id="sym-2072909"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 933 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const void * data,std::size_t size_in_bytes)
```

Возвращает результат ASIO_CONST_BUFFER с аргументами data, size_in_bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 933–937

```
936 Возвращает ASIO_CONST_BUFFER(data, size_in_bytes)
```

<a id="sym-2072910"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 947 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(PodType (& data)[N])
```

AST · строки 947–951

```
950 Возвращает ASIO_MUTABLE_BUFFER(data, N * sizeof(PodType))
```

<a id="sym-2072911"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 961 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(PodType (& data)[N],std::size_t max_size_in_bytes)
```

AST · строки 961–968

```
965 Возвращает ASIO_MUTABLE_BUFFER(data, N * sizeof(PodType) < max_size_in_bytes ? N * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-2072912"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 978 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const PodType (& data)[N])
```

AST · строки 978–982

```
981 Возвращает ASIO_CONST_BUFFER(data, N * sizeof(PodType))
```

<a id="sym-2072913"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 992 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const PodType (& data)[N],std::size_t max_size_in_bytes)
```

AST · строки 992–999

```
996 Возвращает ASIO_CONST_BUFFER(data, N * sizeof(PodType) < max_size_in_bytes ? N * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-2072914"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1009 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(boost::array<PodType,N> & data)
```

AST · строки 1009–1014

```
1012 Возвращает ASIO_MUTABLE_BUFFER( data.c_array(), data.size() * sizeof(PodType))
```

<a id="sym-2072915"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1024 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(boost::array<PodType,N> & data,std::size_t max_size_in_bytes)
```

AST · строки 1024–1031

```
1028 Возвращает ASIO_MUTABLE_BUFFER(data.c_array(), data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-2072916"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1041 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(boost::array<const PodType,N> & data)
```

AST · строки 1041–1045

```
1044 Возвращает ASIO_CONST_BUFFER(data.data(), data.size() * sizeof(PodType))
```

<a id="sym-2072917"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1055 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(boost::array<const PodType,N> & data,std::size_t max_size_in_bytes)
```

AST · строки 1055–1062

```
1059 Возвращает ASIO_CONST_BUFFER(data.data(), data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-2072918"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1072 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const boost::array<PodType,N> & data)
```

AST · строки 1072–1076

```
1075 Возвращает ASIO_CONST_BUFFER(data.data(), data.size() * sizeof(PodType))
```

<a id="sym-2072919"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1086 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const boost::array<PodType,N> & data,std::size_t max_size_in_bytes)
```

AST · строки 1086–1093

```
1090 Возвращает ASIO_CONST_BUFFER(data.data(), data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-2072920"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1103 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(std::array<PodType,N> & data)
```

AST · строки 1103–1107

```
1106 Возвращает ASIO_MUTABLE_BUFFER(data.data(), data.size() * sizeof(PodType))
```

<a id="sym-2072921"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1117 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(std::array<PodType,N> & data,std::size_t max_size_in_bytes)
```

AST · строки 1117–1124

```
1121 Возвращает ASIO_MUTABLE_BUFFER(data.data(), data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-2072922"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1134 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(std::array<const PodType,N> & data)
```

AST · строки 1134–1138

```
1137 Возвращает ASIO_CONST_BUFFER(data.data(), data.size() * sizeof(PodType))
```

<a id="sym-2072923"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1148 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(std::array<const PodType,N> & data,std::size_t max_size_in_bytes)
```

AST · строки 1148–1155

```
1152 Возвращает ASIO_CONST_BUFFER(data.data(), data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-2072924"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1165 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const std::array<PodType,N> & data)
```

AST · строки 1165–1169

```
1168 Возвращает ASIO_CONST_BUFFER(data.data(), data.size() * sizeof(PodType))
```

<a id="sym-2072925"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1179 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const std::array<PodType,N> & data,std::size_t max_size_in_bytes)
```

AST · строки 1179–1186

```
1183 Возвращает ASIO_CONST_BUFFER(data.data(), data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-2072926"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1199 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(std::vector<PodType,Allocator> & data)
```

AST с фрагментами · строки 1199–1210

```
1202 Возвращает ASIO_MUTABLE_BUFFER( data.size() ? &data[0] : 0, data.size() * sizeof(PodType) #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::vector<PodType, Allocator>::iterator >(data.begin()) #endif // ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-2072927"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1223 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(std::vector<PodType,Allocator> & data,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 1223–1236

```
1227 Возвращает ASIO_MUTABLE_BUFFER(data.size() ? &data[0] : 0, data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::vector<PodType, Allocator>::iterator >(data.begin()) #endif // ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-2072928"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1249 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const std::vector<PodType,Allocator> & data)
```

AST с фрагментами · строки 1249–1260

```
1252 Возвращает ASIO_CONST_BUFFER( data.size() ? &data[0] : 0, data.size() * sizeof(PodType) #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::vector<PodType, Allocator>::const_iterator >(data.begin()) #endif // ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-2072929"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1273 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const std::vector<PodType,Allocator> & data,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 1273–1286

```
1277 Возвращает ASIO_CONST_BUFFER(data.size() ? &data[0] : 0, data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::vector<PodType, Allocator>::const_iterator >(data.begin()) #endif // ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-2072930"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1297 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(std::basic_string<Elem,Traits,Allocator> & data)
```

AST с фрагментами · строки 1297–1308

```
1300 Возвращает ASIO_MUTABLE_BUFFER(data.size() ? &data[0] : 0, data.size() * sizeof(Elem) #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::basic_string<Elem, Traits, Allocator>::iterator >(data.begin()) #endif // ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-2072931"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1321 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(std::basic_string<Elem,Traits,Allocator> & data,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 1321–1334

```
1325 Возвращает ASIO_MUTABLE_BUFFER(data.size() ? &data[0] : 0, data.size() * sizeof(Elem) < max_size_in_bytes ? data.size() * sizeof(Elem) : max_size_in_bytes #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::basic_string<Elem, Traits, Allocator>::iterator >(data.begin()) #endif // ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-2072932"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1344 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const std::basic_string<Elem,Traits,Allocator> & data)
```

AST с фрагментами · строки 1344–1354

```
1347 Возвращает ASIO_CONST_BUFFER(data.data(), data.size() * sizeof(Elem) #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::basic_string<Elem, Traits, Allocator>::const_iterator >(data.begin()) #endif // ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-2072933"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1367 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const std::basic_string<Elem,Traits,Allocator> & data,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 1367–1380

```
1371 Возвращает ASIO_CONST_BUFFER(data.data(), data.size() * sizeof(Elem) < max_size_in_bytes ? data.size() * sizeof(Elem) : max_size_in_bytes #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::basic_string<Elem, Traits, Allocator>::const_iterator >(data.begin()) #endif // ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-2072934"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1391 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(basic_string_view<Elem,Traits> data)
```

AST с фрагментами · строки 1391–1402

```
1394 Возвращает ASIO_CONST_BUFFER(data.size() ? &data[0] : 0, data.size() * sizeof(Elem) #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename basic_string_view<Elem, Traits>::iterator >(data.begin()) #endif // ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-2072935"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1412 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(basic_string_view<Elem,Traits> data,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 1412–1425

```
1416 Возвращает ASIO_CONST_BUFFER(data.size() ? &data[0] : 0, data.size() * sizeof(Elem) < max_size_in_bytes ? data.size() * sizeof(Elem) : max_size_in_bytes #if defined(ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename basic_string_view<Elem, Traits>::iterator >(data.begin()) #endif // ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-2072936"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1438 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(T & data,constraint_t<is_contiguous_iterator<typename T::iterator>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,const_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,mutable_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_const<remove_reference_t<typename std::iterator_traits<typename T::iterator>::reference>>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1438–1464

```
1461 Возвращает ASIO_MUTABLE_BUFFER( data.size() ? detail::to_address(data.begin()) : 0, data.size() * sizeof(typename T::value_type))
```

<a id="sym-2072937"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1476 · function

```
ASIO_NODISCARD ASIO_MUTABLE_BUFFER asio::buffer(T & data,std::size_t max_size_in_bytes,constraint_t<is_contiguous_iterator<typename T::iterator>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,const_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,mutable_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_const<remove_reference_t<typename std::iterator_traits<typename T::iterator>::reference>>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1476–1503

```
1499 Возвращает ASIO_MUTABLE_BUFFER( data.size() ? detail::to_address(data.begin()) : 0, data.size() * sizeof(typename T::value_type) < max_size_in_bytes ? data.size() * sizeof(typename T::value_type) : max_size_in_bytes)
```

<a id="sym-2072938"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1513 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(T & data,constraint_t<is_contiguous_iterator<typename T::iterator>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,const_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,mutable_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<is_const<remove_reference_t<typename std::iterator_traits<typename T::iterator>::reference>>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1513–1539

```
1536 Возвращает ASIO_CONST_BUFFER( data.size() ? detail::to_address(data.begin()) : 0, data.size() * sizeof(typename T::value_type))
```

<a id="sym-2072939"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1551 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(T & data,std::size_t max_size_in_bytes,constraint_t<is_contiguous_iterator<typename T::iterator>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,const_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,mutable_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<is_const<remove_reference_t<typename std::iterator_traits<typename T::iterator>::reference>>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1551–1578

```
1574 Возвращает ASIO_CONST_BUFFER( data.size() ? detail::to_address(data.begin()) : 0, data.size() * sizeof(typename T::value_type) < max_size_in_bytes ? data.size() * sizeof(typename T::value_type) : max_size_in_bytes)
```

<a id="sym-2072940"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1588 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const T & data,constraint_t<is_contiguous_iterator<typename T::const_iterator>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,const_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,mutable_buffer>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1588–1606

```
1603 Возвращает ASIO_CONST_BUFFER( data.size() ? detail::to_address(data.begin()) : 0, data.size() * sizeof(typename T::value_type))
```

<a id="sym-2072941"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1618 · function

```
ASIO_NODISCARD ASIO_CONST_BUFFER asio::buffer(const T & data,std::size_t max_size_in_bytes,constraint_t<is_contiguous_iterator<typename T::const_iterator>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,const_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,mutable_buffer>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1618–1637

```
1633 Возвращает ASIO_CONST_BUFFER( data.size() ? detail::to_address(data.begin()) : 0, data.size() * sizeof(typename T::value_type) < max_size_in_bytes ? data.size() * sizeof(typename T::value_type) : max_size_in_bytes)
```

<a id="sym-2072942"></a>

## asio::dynamic_string_buffer::dynamic_string_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1669 · function

```
asio::dynamic_string_buffer::dynamic_string_buffer(std::basic_string<Elem,Traits,Allocator> & s,std::size_t maximum_size=(std::numeric_limits<std::size_t>::max)())
```

AST · строки 1669–1678

```
1672 Инициализирует — : string_(s), #if !defined(ASIO_NO_DYNAMIC_BUFFER_V1) size_((std::numeric_limits<std::size_t>::max)()), #endif // !defined(ASIO_NO_DYNAMIC_BUFFER_V1) max_size_(maximum_size)
1677 Пустое тело функции.
```

<a id="sym-2072943"></a>

## asio::dynamic_string_buffer::dynamic_string_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1681 · function

```
asio::dynamic_string_buffer::dynamic_string_buffer(const dynamic_string_buffer & other)
```

Границы Ctags · строки 1681–1688

```
1687 Пустое тело функции.
```

<a id="sym-2072944"></a>

## asio::dynamic_string_buffer::dynamic_string_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1691 · function

```
asio::dynamic_string_buffer::dynamic_string_buffer(dynamic_string_buffer && other)
```

Границы Ctags · строки 1691–1698

```
1697 Пустое тело функции.
```

<a id="sym-2072945"></a>

## asio::dynamic_string_buffer::size

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1707 · function

```
std::size_t asio::dynamic_string_buffer::size() const
```

AST · строки 1707–1714

```
1709 Ветка препроцессора — #if !defined(ASIO_NO_DYNAMIC_BUFFER_V1)
1710   Если (size_ != (std::numeric_limits<std::size_t>::max)())
1711     Возвращает size_
1713 Возвращает (std::min)(string_.size(), max_size())
```

<a id="sym-2072946"></a>

## asio::dynamic_string_buffer::max_size

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1720 · function

```
std::size_t asio::dynamic_string_buffer::max_size() const
```

AST · строки 1720–1723

```
1722 Возвращает max_size_
```

<a id="sym-2072947"></a>

## asio::dynamic_string_buffer::capacity

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1731 · function

```
std::size_t asio::dynamic_string_buffer::capacity() const
```

AST · строки 1731–1734

```
1733 Возвращает (std::min)(string_.capacity(), max_size())
```

<a id="sym-2072948"></a>

## asio::dynamic_string_buffer::data

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1747 · function

```
const_buffers_type asio::dynamic_string_buffer::data() const
```

AST · строки 1747–1750

```
1749 Возвращает const_buffers_type(asio::buffer(string_, size_))
```

<a id="sym-2072949"></a>

## asio::dynamic_string_buffer::data

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1768 · function

```
mutable_buffers_type asio::dynamic_string_buffer::data(std::size_t pos,std::size_t n)
```

AST · строки 1768–1772

```
1770 Возвращает mutable_buffers_type(asio::buffer( asio::buffer(string_, max_size_) + pos, n))
```

<a id="sym-2072950"></a>

## asio::dynamic_string_buffer::data

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1786 · function

```
const_buffers_type asio::dynamic_string_buffer::data(std::size_t pos,std::size_t n) const
```

AST · строки 1786–1791

```
1789 Возвращает const_buffers_type(asio::buffer( asio::buffer(string_, max_size_) + pos, n))
```

<a id="sym-2072951"></a>

## asio::dynamic_string_buffer::prepare

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1810 · function

```
mutable_buffers_type asio::dynamic_string_buffer::prepare(std::size_t n)
```

AST · строки 1810–1824

```
1812 Если (size() > max_size() || max_size() - size() < n)
1814   Объявляет — std::length_error ex("dynamic_string_buffer too long");
1815   Вызывает asio::detail::throw_exception(ex)
1818 Если (size_ == (std::numeric_limits<std::size_t>::max)())
1819   Записывает в size_ значение string_.size()
1821 Вызывает string_.resize(size_ + n)
1823 Возвращает asio::buffer(asio::buffer(string_) + size_, n)
```

<a id="sym-2072952"></a>

## asio::dynamic_string_buffer::commit

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1839 · function

```
void asio::dynamic_string_buffer::commit(std::size_t n)
```

AST · строки 1839–1843

```
1841 Обновляет size_ операцией += с (std::min)(n, string_.size() - size_)
1842 Вызывает string_.resize(size_)
```

<a id="sym-2072953"></a>

## asio::dynamic_string_buffer::grow

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1853 · function

```
void asio::dynamic_string_buffer::grow(std::size_t n)
```

AST · строки 1853–1862

```
1855 Если (size() > max_size() || max_size() - size() < n)
1857   Объявляет — std::length_error ex("dynamic_string_buffer too long");
1858   Вызывает asio::detail::throw_exception(ex)
1861 Вызывает string_.resize(size() + n)
```

<a id="sym-2072954"></a>

## asio::dynamic_string_buffer::shrink

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1871 · function

```
void asio::dynamic_string_buffer::shrink(std::size_t n)
```

AST · строки 1871–1874

```
1873 Вызывает string_.resize(n > size() ? 0 : size() - n)
```

<a id="sym-2072955"></a>

## asio::dynamic_string_buffer::consume

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1888 · function

```
void asio::dynamic_string_buffer::consume(std::size_t n)
```

AST · строки 1888–1900

```
1890 Ветка препроцессора — #if !defined(ASIO_NO_DYNAMIC_BUFFER_V1)
1891   Если (size_ != (std::numeric_limits<std::size_t>::max)())
1893     Объявляет — std::size_t consume_length = (std::min)(n, size_);
1894     Вызывает string_.erase(0, consume_length)
1895     Обновляет size_ операцией -= с consume_length
1896     Завершает вызов без значения
1899 Вызывает string_.erase(0, n)
```

<a id="sym-2072956"></a>

## asio::dynamic_vector_buffer::dynamic_vector_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1935 · function

```
asio::dynamic_vector_buffer::dynamic_vector_buffer(std::vector<Elem,Allocator> & v,std::size_t maximum_size=(std::numeric_limits<std::size_t>::max)())
```

AST · строки 1935–1944

```
1938 Инициализирует — : vector_(v), #if !defined(ASIO_NO_DYNAMIC_BUFFER_V1) size_((std::numeric_limits<std::size_t>::max)()), #endif // !defined(ASIO_NO_DYNAMIC_BUFFER_V1) max_size_(maximum_size)
1943 Пустое тело функции.
```

<a id="sym-2072957"></a>

## asio::dynamic_vector_buffer::dynamic_vector_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1947 · function

```
asio::dynamic_vector_buffer::dynamic_vector_buffer(const dynamic_vector_buffer & other)
```

Границы Ctags · строки 1947–1954

```
1953 Пустое тело функции.
```

<a id="sym-2072958"></a>

## asio::dynamic_vector_buffer::dynamic_vector_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1957 · function

```
asio::dynamic_vector_buffer::dynamic_vector_buffer(dynamic_vector_buffer && other)
```

Границы Ctags · строки 1957–1964

```
1963 Пустое тело функции.
```

<a id="sym-2072959"></a>

## asio::dynamic_vector_buffer::size

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1973 · function

```
std::size_t asio::dynamic_vector_buffer::size() const
```

AST · строки 1973–1980

```
1975 Ветка препроцессора — #if !defined(ASIO_NO_DYNAMIC_BUFFER_V1)
1976   Если (size_ != (std::numeric_limits<std::size_t>::max)())
1977     Возвращает size_
1979 Возвращает (std::min)(vector_.size(), max_size())
```

<a id="sym-2072960"></a>

## asio::dynamic_vector_buffer::max_size

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 1988 · function

```
std::size_t asio::dynamic_vector_buffer::max_size() const
```

AST · строки 1988–1991

```
1990 Возвращает max_size_
```

<a id="sym-2072961"></a>

## asio::dynamic_vector_buffer::capacity

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2001 · function

```
std::size_t asio::dynamic_vector_buffer::capacity() const
```

AST · строки 2001–2004

```
2003 Возвращает (std::min)(vector_.capacity(), max_size())
```

<a id="sym-2072962"></a>

## asio::dynamic_vector_buffer::data

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2018 · function

```
const_buffers_type asio::dynamic_vector_buffer::data() const
```

AST · строки 2018–2021

```
2020 Возвращает const_buffers_type(asio::buffer(vector_, size_))
```

<a id="sym-2072963"></a>

## asio::dynamic_vector_buffer::data

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2039 · function

```
mutable_buffers_type asio::dynamic_vector_buffer::data(std::size_t pos,std::size_t n)
```

AST · строки 2039–2043

```
2041 Возвращает mutable_buffers_type(asio::buffer( asio::buffer(vector_, max_size_) + pos, n))
```

<a id="sym-2072964"></a>

## asio::dynamic_vector_buffer::data

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2057 · function

```
const_buffers_type asio::dynamic_vector_buffer::data(std::size_t pos,std::size_t n) const
```

AST · строки 2057–2062

```
2060 Возвращает const_buffers_type(asio::buffer( asio::buffer(vector_, max_size_) + pos, n))
```

<a id="sym-2072965"></a>

## asio::dynamic_vector_buffer::prepare

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2081 · function

```
mutable_buffers_type asio::dynamic_vector_buffer::prepare(std::size_t n)
```

AST · строки 2081–2095

```
2083 Если (size () > max_size() || max_size() - size() < n)
2085   Объявляет — std::length_error ex("dynamic_vector_buffer too long");
2086   Вызывает asio::detail::throw_exception(ex)
2089 Если (size_ == (std::numeric_limits<std::size_t>::max)())
2090   Записывает в size_ значение vector_.size()
2092 Вызывает vector_.resize(size_ + n)
2094 Возвращает asio::buffer(asio::buffer(vector_) + size_, n)
```

<a id="sym-2072966"></a>

## asio::dynamic_vector_buffer::commit

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2110 · function

```
void asio::dynamic_vector_buffer::commit(std::size_t n)
```

AST · строки 2110–2114

```
2112 Обновляет size_ операцией += с (std::min)(n, vector_.size() - size_)
2113 Вызывает vector_.resize(size_)
```

<a id="sym-2072967"></a>

## asio::dynamic_vector_buffer::grow

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2124 · function

```
void asio::dynamic_vector_buffer::grow(std::size_t n)
```

AST · строки 2124–2133

```
2126 Если (size() > max_size() || max_size() - size() < n)
2128   Объявляет — std::length_error ex("dynamic_vector_buffer too long");
2129   Вызывает asio::detail::throw_exception(ex)
2132 Вызывает vector_.resize(size() + n)
```

<a id="sym-2072968"></a>

## asio::dynamic_vector_buffer::shrink

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2142 · function

```
void asio::dynamic_vector_buffer::shrink(std::size_t n)
```

AST · строки 2142–2145

```
2144 Вызывает vector_.resize(n > size() ? 0 : size() - n)
```

<a id="sym-2072969"></a>

## asio::dynamic_vector_buffer::consume

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2159 · function

```
void asio::dynamic_vector_buffer::consume(std::size_t n)
```

AST · строки 2159–2171

```
2161 Ветка препроцессора — #if !defined(ASIO_NO_DYNAMIC_BUFFER_V1)
2162   Если (size_ != (std::numeric_limits<std::size_t>::max)())
2164     Объявляет — std::size_t consume_length = (std::min)(n, size_);
2165     Вызывает vector_.erase(vector_.begin(), vector_.begin() + consume_length)
2166     Обновляет size_ операцией -= с consume_length
2167     Завершает вызов без значения
2170 Вызывает vector_.erase(vector_.begin(), vector_.begin() + (std::min)(size(), n))
```

<a id="sym-2072970"></a>

## asio::dynamic_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2194 · function

```
ASIO_NODISCARD dynamic_string_buffer<Elem,Traits,Allocator> asio::dynamic_buffer(std::basic_string<Elem,Traits,Allocator> & data)
```

AST · строки 2194–2198

```
2197 Возвращает dynamic_string_buffer<Elem, Traits, Allocator>(data)
```

<a id="sym-2072971"></a>

## asio::dynamic_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2207 · function

```
ASIO_NODISCARD dynamic_string_buffer<Elem,Traits,Allocator> asio::dynamic_buffer(std::basic_string<Elem,Traits,Allocator> & data,std::size_t max_size)
```

AST · строки 2207–2212

```
2211 Возвращает dynamic_string_buffer<Elem, Traits, Allocator>(data, max_size)
```

<a id="sym-2072972"></a>

## asio::dynamic_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2220 · function

```
ASIO_NODISCARD dynamic_vector_buffer<Elem,Allocator> asio::dynamic_buffer(std::vector<Elem,Allocator> & data)
```

AST · строки 2220–2224

```
2223 Возвращает dynamic_vector_buffer<Elem, Allocator>(data)
```

<a id="sym-2072973"></a>

## asio::dynamic_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2232 · function

```
ASIO_NODISCARD dynamic_vector_buffer<Elem,Allocator> asio::dynamic_buffer(std::vector<Elem,Allocator> & data,std::size_t max_size)
```

AST · строки 2232–2237

```
2236 Возвращает dynamic_vector_buffer<Elem, Allocator>(data, max_size)
```

<a id="sym-2072974"></a>

## asio::detail::buffer_copy_1

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2271 · function

```
std::size_t asio::detail::buffer_copy_1(const mutable_buffer & target,const const_buffer & source)
```

AST · строки 2271–2281

```
2274 Объявляет — using namespace std;
2275 Объявляет — std::size_t target_size = target.size();
2276 Объявляет — std::size_t source_size = source.size();
2277 Объявляет — std::size_t n = target_size < source_size ? target_size : source_size;
2278 Если (n > 0)
2279   Вызывает memcpy(target.data(), source.data(), n)
2280 Возвращает n
```

<a id="sym-2072975"></a>

## asio::detail::buffer_copy

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2284 · function

```
std::size_t asio::detail::buffer_copy(one_buffer,one_buffer,TargetIterator target_begin,TargetIterator,SourceIterator source_begin,SourceIterator)
```

AST · строки 2284–2289

```
2288 Возвращает (buffer_copy_1)(*target_begin, *source_begin)
```

<a id="sym-2072976"></a>

## asio::detail::buffer_copy

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2292 · function

```
std::size_t asio::detail::buffer_copy(one_buffer,one_buffer,TargetIterator target_begin,TargetIterator,SourceIterator source_begin,SourceIterator,std::size_t max_bytes_to_copy)
```

AST · строки 2292–2299

```
2297 Возвращает (buffer_copy_1)(*target_begin, asio::buffer(*source_begin, max_bytes_to_copy))
```

<a id="sym-2072977"></a>

## asio::detail::buffer_copy

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2302 · function

```
std::size_t asio::detail::buffer_copy(one_buffer,multiple_buffers,TargetIterator target_begin,TargetIterator,SourceIterator source_begin,SourceIterator source_end,std::size_t max_bytes_to_copy=(std::numeric_limits<std::size_t>::max)())
```

AST · строки 2302–2322

```
2308 Объявляет — std::size_t total_bytes_copied = 0;
2309 Объявляет — SourceIterator source_iter = source_begin;
2311 Цикл — for (mutable_buffer target_buffer( asio::buffer(*target_begin, max_bytes_to_copy)); target_buffer.size() && source_iter != source_end; ++source_iter)
2315   Объявляет — const_buffer source_buffer(*source_iter);
2316   Объявляет — std::size_t bytes_copied = (buffer_copy_1)(target_buffer, source_buffer);
2317   Обновляет total_bytes_copied операцией += с bytes_copied
2318   Обновляет target_buffer операцией += с bytes_copied
2321 Возвращает total_bytes_copied
```

<a id="sym-2072978"></a>

## asio::detail::buffer_copy

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2325 · function

```
std::size_t asio::detail::buffer_copy(multiple_buffers,one_buffer,TargetIterator target_begin,TargetIterator target_end,SourceIterator source_begin,SourceIterator,std::size_t max_bytes_to_copy=(std::numeric_limits<std::size_t>::max)())
```

AST · строки 2325–2345

```
2331 Объявляет — std::size_t total_bytes_copied = 0;
2332 Объявляет — TargetIterator target_iter = target_begin;
2334 Цикл — for (const_buffer source_buffer( asio::buffer(*source_begin, max_bytes_to_copy)); source_buffer.size() && target_iter != target_end; ++target_iter)
2338   Объявляет — mutable_buffer target_buffer(*target_iter);
2339   Объявляет — std::size_t bytes_copied = (buffer_copy_1)(target_buffer, source_buffer);
2340   Обновляет total_bytes_copied операцией += с bytes_copied
2341   Обновляет source_buffer операцией += с bytes_copied
2344 Возвращает total_bytes_copied
```

<a id="sym-2072979"></a>

## asio::detail::buffer_copy

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2348 · function

```
std::size_t asio::detail::buffer_copy(multiple_buffers,multiple_buffers,TargetIterator target_begin,TargetIterator target_end,SourceIterator source_begin,SourceIterator source_end)
```

AST · строки 2348–2389

```
2352 Объявляет — std::size_t total_bytes_copied = 0;
2354 Объявляет — TargetIterator target_iter = target_begin;
2355 Объявляет — std::size_t target_buffer_offset = 0;
2357 Объявляет — SourceIterator source_iter = source_begin;
2358 Объявляет — std::size_t source_buffer_offset = 0;
2360 Цикл с условием — while (target_iter != target_end && source_iter != source_end)
2362   Объявляет — mutable_buffer target_buffer = mutable_buffer(*target_iter) + target_buffer_offset;
2365   Объявляет — const_buffer source_buffer = const_buffer(*source_iter) + source_buffer_offset;
2368   Объявляет — std::size_t bytes_copied = (buffer_copy_1)(target_buffer, source_buffer);
2369   Обновляет total_bytes_copied операцией += с bytes_copied
2371   Если (bytes_copied == target_buffer.size())
2373     Операция — ++target_iter
2374     Записывает в target_buffer_offset значение 0
2376   Иначе
2377     Обновляет target_buffer_offset операцией += с bytes_copied
2379   Если (bytes_copied == source_buffer.size())
2381     Операция — ++source_iter
2382     Записывает в source_buffer_offset значение 0
2384   Иначе
2385     Обновляет source_buffer_offset операцией += с bytes_copied
2388 Возвращает total_bytes_copied
```

<a id="sym-2072980"></a>

## asio::detail::buffer_copy

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2392 · function

```
std::size_t asio::detail::buffer_copy(multiple_buffers,multiple_buffers,TargetIterator target_begin,TargetIterator target_end,SourceIterator source_begin,SourceIterator source_end,std::size_t max_bytes_to_copy)
```

AST · строки 2392–2437

```
2397 Объявляет — std::size_t total_bytes_copied = 0;
2399 Объявляет — TargetIterator target_iter = target_begin;
2400 Объявляет — std::size_t target_buffer_offset = 0;
2402 Объявляет — SourceIterator source_iter = source_begin;
2403 Объявляет — std::size_t source_buffer_offset = 0;
2405 Цикл с условием — while (total_bytes_copied != max_bytes_to_copy && target_iter != target_end && source_iter != source_end)
2408   Объявляет — mutable_buffer target_buffer = mutable_buffer(*target_iter) + target_buffer_offset;
2411   Объявляет — const_buffer source_buffer = const_buffer(*source_iter) + source_buffer_offset;
2414   Объявляет — std::size_t bytes_copied = (buffer_copy_1)( target_buffer, asio::buffer(source_buffer, max_bytes_to_copy - total_bytes_copied));
2417   Обновляет total_bytes_copied операцией += с bytes_copied
2419   Если (bytes_copied == target_buffer.size())
2421     Операция — ++target_iter
2422     Записывает в target_buffer_offset значение 0
2424   Иначе
2425     Обновляет target_buffer_offset операцией += с bytes_copied
2427   Если (bytes_copied == source_buffer.size())
2429     Операция — ++source_iter
2430     Записывает в source_buffer_offset значение 0
2432   Иначе
2433     Обновляет source_buffer_offset операцией += с bytes_copied
2436 Возвращает total_bytes_copied
```

<a id="sym-2072981"></a>

## asio::buffer_copy

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2461 · function

```
std::size_t asio::buffer_copy(const MutableBufferSequence & target,const ConstBufferSequence & source)
```

AST · строки 2461–2471

```
2464 Возвращает detail::buffer_copy( detail::buffer_sequence_cardinality<MutableBufferSequence>(), detail::buffer_sequence_cardinality<ConstBufferSequence>(), asio::buffer_sequence_begin(target), asio::buffer_sequence_end(target), asio::buffer_sequence_begin(source), asio::buffer_sequence_end(source))
```

<a id="sym-2072982"></a>

## asio::buffer_copy

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2498 · function

```
std::size_t asio::buffer_copy(const MutableBufferSequence & target,const ConstBufferSequence & source,std::size_t max_bytes_to_copy)
```

AST · строки 2498–2509

```
2502 Возвращает detail::buffer_copy( detail::buffer_sequence_cardinality<MutableBufferSequence>(), detail::buffer_sequence_cardinality<ConstBufferSequence>(), asio::buffer_sequence_begin(target), asio::buffer_sequence_end(target), asio::buffer_sequence_begin(source), asio::buffer_sequence_end(source), max_bytes_to_copy)
```

<a id="sym-2072983"></a>

## asio::buffer_literals::operator ""_buf

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2731 · function

```
ASIO_CONST_BUFFER asio::buffer_literals::operator ""_buf(const char * data,std::size_t n)
```

Возвращает результат ASIO_CONST_BUFFER с аргументами data, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2731–2734

```
2733 Возвращает ASIO_CONST_BUFFER(data, n)
```

<a id="sym-2072984"></a>

## asio::buffer_literals::operator ""_buf

Source/ThirdParty/asio/1.30.2/asio/buffer.hpp, строка 2739 · function

```
ASIO_CONST_BUFFER asio::buffer_literals::operator ""_buf()
```

Возвращает результат ASIO_CONST_BUFFER с аргументами  +detail::literal<Chars...>::data, detail::literal<Chars...>::size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2739–2744

```
2741 Возвращает ASIO_CONST_BUFFER( +detail::literal<Chars...>::data, detail::literal<Chars...>::size)
```

<a id="sym-2072985"></a>

## asio::detail::buffer_registration_base::make_buffer

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 43 · function

```
mutable_registered_buffer asio::detail::buffer_registration_base::make_buffer(const mutable_buffer & b,const void * scope,int index)
```

AST · строки 43–47

```
46 Возвращает mutable_registered_buffer(b, registered_buffer_id(scope, index))
```

<a id="sym-2072986"></a>

## asio::buffer_registration::buffer_registration

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 79 · function

```
asio::buffer_registration::buffer_registration(const Executor & ex,const MutableBufferSequence & buffer_sequence,const allocator_type & alloc=allocator_type (),constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 79–93

```
85 Инициализирует — : buffer_sequence_(buffer_sequence), buffers_( ASIO_REBIND_ALLOC(allocator_type, mutable_registered_buffer)(alloc))
90 Вызывает init_buffers(buffer_registration::get_context(ex), asio::buffer_sequence_begin(buffer_sequence_), asio::buffer_sequence_end(buffer_sequence_))
```

<a id="sym-2072987"></a>

## asio::buffer_registration::buffer_registration

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 97 · function

```
asio::buffer_registration::buffer_registration(ExecutionContext & ctx,const MutableBufferSequence & buffer_sequence,const allocator_type & alloc=allocator_type (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 97–111

```
103 Инициализирует — : buffer_sequence_(buffer_sequence), buffers_( ASIO_REBIND_ALLOC(allocator_type, mutable_registered_buffer)(alloc))
108 Вызывает init_buffers(ctx, asio::buffer_sequence_begin(buffer_sequence_), asio::buffer_sequence_end(buffer_sequence_))
```

<a id="sym-2072988"></a>

## asio::buffer_registration::buffer_registration

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 114 · function

```
asio::buffer_registration::buffer_registration(buffer_registration && other)
```

AST · строки 114–122

```
115 Инициализирует — : buffer_sequence_(std::move(other.buffer_sequence_)), buffers_(std::move(other.buffers_))
118 Ветка препроцессора — #if defined(ASIO_HAS_IO_URING)
119   Записывает в service_ значение other.service_
120   Записывает в other.service_ значение 0
```

<a id="sym-2072989"></a>

## asio::buffer_registration::~buffer_registration

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 125 · function

```
asio::buffer_registration::~buffer_registration()
```

AST · строки 125–131

```
127 Ветка препроцессора — #if defined(ASIO_HAS_IO_URING)
128   Если (service_)
129     Вызывает service_->unregister_buffers()
```

<a id="sym-2072990"></a>

## asio::buffer_registration::operator =

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 134 · function

```
buffer_registration & asio::buffer_registration::operator =(buffer_registration && other)
```

Границы Ctags · строки 134–148

```
136 Если (this != &other)
138   Записывает в buffer_sequence_ значение std::move(other.buffer_sequence_)
139   Записывает в buffers_ значение std::move(other.buffers_)
140   Ветка препроцессора — #if defined(ASIO_HAS_IO_URING)
141     Если (service_)
142       Вызывает service_->unregister_buffers()
143     Записывает в service_ значение other.service_
144     Записывает в other.service_ значение 0
147 Возвращает *this
```

<a id="sym-2072991"></a>

## asio::buffer_registration::size

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 151 · function

```
std::size_t asio::buffer_registration::size() const
```

Возвращает результат buffers_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает buffers_.size()
```

<a id="sym-2072992"></a>

## asio::buffer_registration::begin

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 157 · function

```
const_iterator asio::buffer_registration::begin() const
```

Возвращает результат buffers_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает buffers_.begin()
```

<a id="sym-2072993"></a>

## asio::buffer_registration::cbegin

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 163 · function

```
const_iterator asio::buffer_registration::cbegin() const
```

Возвращает результат buffers_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает buffers_.cbegin()
```

<a id="sym-2072994"></a>

## asio::buffer_registration::end

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 169 · function

```
const_iterator asio::buffer_registration::end() const
```

Возвращает результат buffers_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает buffers_.end()
```

<a id="sym-2072995"></a>

## asio::buffer_registration::cend

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 175 · function

```
const_iterator asio::buffer_registration::cend() const
```

Возвращает результат buffers_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает buffers_.cend()
```

<a id="sym-2072996"></a>

## asio::buffer_registration::operator []

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 181 · function

```
const mutable_registered_buffer & asio::buffer_registration::operator [](std::size_t i)
```

Возвращает результат индексирования buffers_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа buffers_.

Границы Ctags · строки 181–184

```
183 Возвращает buffers_[i]
```

<a id="sym-2072997"></a>

## asio::buffer_registration::at

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 187 · function

```
const mutable_registered_buffer & asio::buffer_registration::at(std::size_t i)
```

Возвращает результат buffers_.at с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 187–190

```
189 Возвращает buffers_.at(i)
```

<a id="sym-2072998"></a>

## asio::buffer_registration::buffer_registration

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 194 · prototype

```
asio::buffer_registration::buffer_registration(const buffer_registration &)
```

Явное объявление · строки 194–194

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2072999"></a>

## asio::buffer_registration::operator =

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 195 · prototype

```
buffer_registration & asio::buffer_registration::operator =(const buffer_registration &)
```

Явное объявление · строки 195–195

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2073000"></a>

## asio::buffer_registration::get_context

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 199 · function

```
execution_context & asio::buffer_registration::get_context(const T & t,enable_if_t<execution::is_executor<T>::value> * =0)
```

Возвращает результат asio::query с аргументами t, execution::context. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 199–203

```
202 Возвращает asio::query(t, execution::context)
```

