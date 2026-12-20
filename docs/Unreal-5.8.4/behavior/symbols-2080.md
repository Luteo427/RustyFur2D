# Записи 2079001–2080000

[По модулям](README.md) · [Предыдущий том](symbols-2079.md) · [Следующий том](symbols-2081.md)

<a id="sym-2079001"></a>

## asio::local::stream_protocol::type

Source/ThirdParty/asio/1.30.2/asio/local/stream_protocol.hpp, строка 50 · function

```
int asio::local::stream_protocol::type() const
```

AST · строки 50–53

```
52 Возвращает SOCK_STREAM
```

<a id="sym-2079002"></a>

## asio::local::stream_protocol::protocol

Source/ThirdParty/asio/1.30.2/asio/local/stream_protocol.hpp, строка 56 · function

```
int asio::local::stream_protocol::protocol() const
```

AST · строки 56–59

```
58 Возвращает 0
```

<a id="sym-2079003"></a>

## asio::local::stream_protocol::family

Source/ThirdParty/asio/1.30.2/asio/local/stream_protocol.hpp, строка 62 · function

```
int asio::local::stream_protocol::family() const
```

AST · строки 62–65

```
64 Возвращает AF_UNIX
```

<a id="sym-2079004"></a>

## asio::multiple_exceptions::multiple_exceptions

Source/ThirdParty/asio/1.30.2/asio/multiple_exceptions.hpp, строка 30 · prototype

```
ASIO_DECL asio::multiple_exceptions::multiple_exceptions(std::exception_ptr first)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2079005"></a>

## asio::multiple_exceptions::what

Source/ThirdParty/asio/1.30.2/asio/multiple_exceptions.hpp, строка 34 · prototype

```
ASIO_DECL const char * asio::multiple_exceptions::what() const
```

Комментарий исходника

```
Obtain message associated with exception.
```

<a id="sym-2079006"></a>

## asio::multiple_exceptions::first_exception

Source/ThirdParty/asio/1.30.2/asio/multiple_exceptions.hpp, строка 38 · prototype

```
ASIO_DECL std::exception_ptr asio::multiple_exceptions::first_exception() const
```

Комментарий исходника

```
Obtain a pointer to the first exception.
```

<a id="sym-2079007"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/packaged_task.hpp, строка 44 · function

```
asio::async_result::async_result(completion_handler_type & h)
```

AST · строки 44–47

```
45 Инициализирует — : future_(h.get_future())
46 Пустое тело функции.
```

<a id="sym-2079008"></a>

## asio::async_result::get

Source/ThirdParty/asio/1.30.2/asio/packaged_task.hpp, строка 50 · function

```
return_type asio::async_result::get()
```

Возвращает результат std::move с аргументами future_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает std::move(future_)
```

<a id="sym-2079009"></a>

## asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 95 · function

```
asio::posix::basic_descriptor::basic_descriptor(const executor_type & ex)
```

AST · строки 95–98

```
96 Инициализирует — : impl_(0, ex)
97 Пустое тело функции.
```

<a id="sym-2079010"></a>

## asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 109 · function

```
asio::posix::basic_descriptor::basic_descriptor(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 109–116

```
114 Инициализирует — : impl_(0, 0, context)
115 Пустое тело функции.
```

<a id="sym-2079011"></a>

## asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 131 · function

```
asio::posix::basic_descriptor::basic_descriptor(const executor_type & ex,const native_handle_type & native_descriptor)
```

AST · строки 131–139

```
133 Инициализирует — : impl_(0, ex)
135 Объявляет — asio::error_code ec;
136 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_descriptor, ec)
138 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2079012"></a>

## asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 155 · function

```
asio::posix::basic_descriptor::basic_descriptor(ExecutionContext & context,const native_handle_type & native_descriptor,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 155–166

```
160 Инициализирует — : impl_(0, 0, context)
162 Объявляет — asio::error_code ec;
163 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_descriptor, ec)
165 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2079013"></a>

## asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 179 · function

```
asio::posix::basic_descriptor::basic_descriptor(basic_descriptor && other)
```

AST · строки 179–182

```
180 Инициализирует — : impl_(std::move(other.impl_))
181 Пустое тело функции.
```

<a id="sym-2079014"></a>

## asio::posix::basic_descriptor::operator =

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 195 · function

```
basic_descriptor & asio::posix::basic_descriptor::operator =(basic_descriptor && other)
```

Границы Ctags · строки 195–199

```
197 Записывает в impl_ значение std::move(other.impl_)
198 Возвращает *this
```

<a id="sym-2079015"></a>

## asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 218 · function

```
asio::posix::basic_descriptor::basic_descriptor(basic_descriptor<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 218–225

```
223 Инициализирует — : impl_(std::move(other.impl_))
224 Пустое тело функции.
```

<a id="sym-2079016"></a>

## asio::posix::basic_descriptor::operator =

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 242 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_descriptor &> asio::posix::basic_descriptor::operator =(basic_descriptor<Executor1> && other)
```

AST · строки 242–247

```
244 Объявляет — basic_descriptor tmp(std::move(other));
245 Записывает в impl_ значение std::move(tmp.impl_)
246 Возвращает *this
```

<a id="sym-2079017"></a>

## asio::posix::basic_descriptor::get_executor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 250 · function

```
const executor_type & asio::posix::basic_descriptor::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 250–253

```
252 Возвращает impl_.get_executor()
```

<a id="sym-2079018"></a>

## asio::posix::basic_descriptor::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 264 · function

```
lowest_layer_type & asio::posix::basic_descriptor::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 264–267

```
266 Возвращает *this
```

<a id="sym-2079019"></a>

## asio::posix::basic_descriptor::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 278 · function

```
const lowest_layer_type & asio::posix::basic_descriptor::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 278–281

```
280 Возвращает *this
```

<a id="sym-2079020"></a>

## asio::posix::basic_descriptor::assign

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 291 · function

```
void asio::posix::basic_descriptor::assign(const native_handle_type & native_descriptor)
```

AST · строки 291–297

```
293 Объявляет — asio::error_code ec;
294 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_descriptor, ec)
296 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2079021"></a>

## asio::posix::basic_descriptor::assign

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 307 · function

```
ASIO_SYNC_OP_VOID asio::posix::basic_descriptor::assign(const native_handle_type & native_descriptor,asio::error_code & ec)
```

AST · строки 307–313

```
310 Вызывает impl_.get_service().assign( impl_.get_implementation(), native_descriptor, ec)
312 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079022"></a>

## asio::posix::basic_descriptor::is_open

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 316 · function

```
bool asio::posix::basic_descriptor::is_open() const
```

AST · строки 316–319

```
318 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-2079023"></a>

## asio::posix::basic_descriptor::close

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 330 · function

```
void asio::posix::basic_descriptor::close()
```

AST · строки 330–335

```
332 Объявляет — asio::error_code ec;
333 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
334 Вызывает asio::detail::throw_error(ec, "close")
```

<a id="sym-2079024"></a>

## asio::posix::basic_descriptor::close

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 346 · function

```
ASIO_SYNC_OP_VOID asio::posix::basic_descriptor::close(asio::error_code & ec)
```

AST · строки 346–350

```
348 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
349 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079025"></a>

## asio::posix::basic_descriptor::native_handle

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 358 · function

```
native_handle_type asio::posix::basic_descriptor::native_handle()
```

AST · строки 358–361

```
360 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-2079026"></a>

## asio::posix::basic_descriptor::release

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 373 · function

```
native_handle_type asio::posix::basic_descriptor::release()
```

AST · строки 373–376

```
375 Возвращает impl_.get_service().release(impl_.get_implementation())
```

<a id="sym-2079027"></a>

## asio::posix::basic_descriptor::cancel

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 386 · function

```
void asio::posix::basic_descriptor::cancel()
```

AST · строки 386–391

```
388 Объявляет — asio::error_code ec;
389 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
390 Вызывает asio::detail::throw_error(ec, "cancel")
```

<a id="sym-2079028"></a>

## asio::posix::basic_descriptor::cancel

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 401 · function

```
ASIO_SYNC_OP_VOID asio::posix::basic_descriptor::cancel(asio::error_code & ec)
```

AST · строки 401–405

```
403 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
404 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079029"></a>

## asio::posix::basic_descriptor::io_control

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 430 · function

```
void asio::posix::basic_descriptor::io_control(IoControlCommand & command)
```

AST · строки 430–435

```
432 Объявляет — asio::error_code ec;
433 Вызывает impl_.get_service().io_control(impl_.get_implementation(), command, ec)
434 Вызывает asio::detail::throw_error(ec, "io_control")
```

<a id="sym-2079030"></a>

## asio::posix::basic_descriptor::io_control

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 465 · function

```
ASIO_SYNC_OP_VOID asio::posix::basic_descriptor::io_control(IoControlCommand & command,asio::error_code & ec)
```

AST · строки 465–470

```
468 Вызывает impl_.get_service().io_control(impl_.get_implementation(), command, ec)
469 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079031"></a>

## asio::posix::basic_descriptor::non_blocking

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 483 · function

```
bool asio::posix::basic_descriptor::non_blocking() const
```

AST · строки 483–486

```
485 Возвращает impl_.get_service().non_blocking(impl_.get_implementation())
```

<a id="sym-2079032"></a>

## asio::posix::basic_descriptor::non_blocking

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 501 · function

```
void asio::posix::basic_descriptor::non_blocking(bool mode)
```

AST · строки 501–506

```
503 Объявляет — asio::error_code ec;
504 Вызывает impl_.get_service().non_blocking(impl_.get_implementation(), mode, ec)
505 Вызывает asio::detail::throw_error(ec, "non_blocking")
```

<a id="sym-2079033"></a>

## asio::posix::basic_descriptor::non_blocking

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 521 · function

```
ASIO_SYNC_OP_VOID asio::posix::basic_descriptor::non_blocking(bool mode,asio::error_code & ec)
```

AST · строки 521–526

```
524 Вызывает impl_.get_service().non_blocking(impl_.get_implementation(), mode, ec)
525 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079034"></a>

## asio::posix::basic_descriptor::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 542 · function

```
bool asio::posix::basic_descriptor::native_non_blocking() const
```

AST · строки 542–546

```
544 Возвращает impl_.get_service().native_non_blocking( impl_.get_implementation())
```

<a id="sym-2079035"></a>

## asio::posix::basic_descriptor::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 563 · function

```
void asio::posix::basic_descriptor::native_non_blocking(bool mode)
```

AST · строки 563–569

```
565 Объявляет — asio::error_code ec;
566 Вызывает impl_.get_service().native_non_blocking( impl_.get_implementation(), mode, ec)
568 Вызывает asio::detail::throw_error(ec, "native_non_blocking")
```

<a id="sym-2079036"></a>

## asio::posix::basic_descriptor::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 586 · function

```
ASIO_SYNC_OP_VOID asio::posix::basic_descriptor::native_non_blocking(bool mode,asio::error_code & ec)
```

AST · строки 586–592

```
589 Вызывает impl_.get_service().native_non_blocking( impl_.get_implementation(), mode, ec)
591 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079037"></a>

## asio::posix::basic_descriptor::wait

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 610 · function

```
void asio::posix::basic_descriptor::wait(wait_type w)
```

AST · строки 610–615

```
612 Объявляет — asio::error_code ec;
613 Вызывает impl_.get_service().wait(impl_.get_implementation(), w, ec)
614 Вызывает asio::detail::throw_error(ec, "wait")
```

<a id="sym-2079038"></a>

## asio::posix::basic_descriptor::wait

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 636 · function

```
ASIO_SYNC_OP_VOID asio::posix::basic_descriptor::wait(wait_type w,asio::error_code & ec)
```

AST · строки 636–640

```
638 Вызывает impl_.get_service().wait(impl_.get_implementation(), w, ec)
639 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079039"></a>

## asio::posix::basic_descriptor::async_wait

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 700 · function

```
decltype(async_initiate<WaitToken,void (asio::error_code)> (declval<initiate_async_wait> (),token,w)) asio::posix::basic_descriptor::async_wait(wait_type w,WaitToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 700–708

```
706 Возвращает async_initiate<WaitToken, void (asio::error_code)>( initiate_async_wait(this), token, w)
```

<a id="sym-2079040"></a>

## asio::posix::basic_descriptor::~basic_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 717 · function

```
asio::posix::basic_descriptor::~basic_descriptor()
```

AST · строки 717–719

```
718 Пустое тело функции.
```

<a id="sym-2079041"></a>

## asio::posix::basic_descriptor::basic_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 729 · prototype

```
asio::posix::basic_descriptor::basic_descriptor(const basic_descriptor &)
```

Явное объявление · строки 729–729

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2079042"></a>

## asio::posix::basic_descriptor::operator =

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 730 · prototype

```
basic_descriptor & asio::posix::basic_descriptor::operator =(const basic_descriptor &)
```

Явное объявление · строки 730–730

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2079043"></a>

## asio::posix::basic_descriptor::initiate_async_wait::initiate_async_wait

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 737 · function

```
asio::posix::basic_descriptor::initiate_async_wait::initiate_async_wait(basic_descriptor * self)
```

AST · строки 737–740

```
738 Инициализирует — : self_(self)
739 Пустое тело функции.
```

<a id="sym-2079044"></a>

## asio::posix::basic_descriptor::initiate_async_wait::get_executor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 742 · function

```
const executor_type & asio::posix::basic_descriptor::initiate_async_wait::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 742–745

```
744 Возвращает self_->get_executor()
```

<a id="sym-2079045"></a>

## asio::posix::basic_descriptor::initiate_async_wait::operator ()

Source/ThirdParty/asio/1.30.2/asio/posix/basic_descriptor.hpp, строка 748 · function

```
void asio::posix::basic_descriptor::initiate_async_wait::operator ()(WaitHandler && handler,wait_type w) const
```

AST с фрагментами · строки 748–758

```
752 Вызывает ASIO_WAIT_HANDLER_CHECK(WaitHandler, handler)
752 Операция — type_check
754 Объявляет — detail::non_const_lvalue<WaitHandler> handler2(handler);
755 Вызывает self_->impl_.get_service().async_wait( self_->impl_.get_implementation(), w, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2079046"></a>

## asio::posix::basic_stream_descriptor::basic_stream_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 81 · function

```
asio::posix::basic_stream_descriptor::basic_stream_descriptor(const executor_type & ex)
```

AST · строки 81–84

```
82 Инициализирует — : basic_descriptor<Executor>(ex)
83 Пустое тело функции.
```

<a id="sym-2079047"></a>

## asio::posix::basic_stream_descriptor::basic_stream_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 97 · function

```
asio::posix::basic_stream_descriptor::basic_stream_descriptor(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 97–104

```
102 Инициализирует — : basic_descriptor<Executor>(context)
103 Пустое тело функции.
```

<a id="sym-2079048"></a>

## asio::posix::basic_stream_descriptor::basic_stream_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 119 · function

```
asio::posix::basic_stream_descriptor::basic_stream_descriptor(const executor_type & ex,const native_handle_type & native_descriptor)
```

AST · строки 119–123

```
121 Инициализирует — : basic_descriptor<Executor>(ex, native_descriptor)
122 Пустое тело функции.
```

<a id="sym-2079049"></a>

## asio::posix::basic_stream_descriptor::basic_stream_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 139 · function

```
asio::posix::basic_stream_descriptor::basic_stream_descriptor(ExecutionContext & context,const native_handle_type & native_descriptor,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 139–146

```
144 Инициализирует — : basic_descriptor<Executor>(context, native_descriptor)
145 Пустое тело функции.
```

<a id="sym-2079050"></a>

## asio::posix::basic_stream_descriptor::basic_stream_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 159 · function

```
asio::posix::basic_stream_descriptor::basic_stream_descriptor(basic_stream_descriptor && other)
```

AST · строки 159–162

```
160 Инициализирует — : basic_descriptor<Executor>(std::move(other))
161 Пустое тело функции.
```

<a id="sym-2079051"></a>

## asio::posix::basic_stream_descriptor::operator =

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 176 · function

```
basic_stream_descriptor & asio::posix::basic_stream_descriptor::operator =(basic_stream_descriptor && other)
```

Границы Ctags · строки 176–180

```
178 Вызывает basic_descriptor<Executor>::operator=(std::move(other))
179 Возвращает *this
```

<a id="sym-2079052"></a>

## asio::posix::basic_stream_descriptor::basic_stream_descriptor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 195 · function

```
asio::posix::basic_stream_descriptor::basic_stream_descriptor(basic_stream_descriptor<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 195–202

```
200 Инициализирует — : basic_descriptor<Executor>(std::move(other))
201 Пустое тело функции.
```

<a id="sym-2079053"></a>

## asio::posix::basic_stream_descriptor::operator =

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 220 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_stream_descriptor &> asio::posix::basic_stream_descriptor::operator =(basic_stream_descriptor<Executor1> && other)
```

AST · строки 220–224

```
222 Вызывает basic_descriptor<Executor>::operator=(std::move(other))
223 Возвращает *this
```

<a id="sym-2079054"></a>

## asio::posix::basic_stream_descriptor::write_some

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 254 · function

```
std::size_t asio::posix::basic_stream_descriptor::write_some(const ConstBufferSequence & buffers)
```

AST · строки 254–261

```
256 Объявляет — asio::error_code ec;
257 Объявляет — std::size_t s = this->impl_.get_service().write_some( this->impl_.get_implementation(), buffers, ec);
259 Вызывает asio::detail::throw_error(ec, "write_some")
260 Возвращает s
```

<a id="sym-2079055"></a>

## asio::posix::basic_stream_descriptor::write_some

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 280 · function

```
std::size_t asio::posix::basic_stream_descriptor::write_some(const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 280–285

```
283 Возвращает this->impl_.get_service().write_some( this->impl_.get_implementation(), buffers, ec)
```

<a id="sym-2079056"></a>

## asio::posix::basic_stream_descriptor::async_write_some

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 341 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (initiate_async_write_some (this),token,buffers)) asio::posix::basic_stream_descriptor::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 341–351

```
348 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_write_some(this), token, buffers)
```

<a id="sym-2079057"></a>

## asio::posix::basic_stream_descriptor::read_some

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 382 · function

```
std::size_t asio::posix::basic_stream_descriptor::read_some(const MutableBufferSequence & buffers)
```

AST · строки 382–389

```
384 Объявляет — asio::error_code ec;
385 Объявляет — std::size_t s = this->impl_.get_service().read_some( this->impl_.get_implementation(), buffers, ec);
387 Вызывает asio::detail::throw_error(ec, "read_some")
388 Возвращает s
```

<a id="sym-2079058"></a>

## asio::posix::basic_stream_descriptor::read_some

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 409 · function

```
std::size_t asio::posix::basic_stream_descriptor::read_some(const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 409–414

```
412 Возвращает this->impl_.get_service().read_some( this->impl_.get_implementation(), buffers, ec)
```

<a id="sym-2079059"></a>

## asio::posix::basic_stream_descriptor::async_read_some

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 471 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_read_some> (),token,buffers)) asio::posix::basic_stream_descriptor::async_read_some(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 471–481

```
478 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_read_some(this), token, buffers)
```

<a id="sym-2079060"></a>

## asio::posix::basic_stream_descriptor::initiate_async_write_some::initiate_async_write_some

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 489 · function

```
asio::posix::basic_stream_descriptor::initiate_async_write_some::initiate_async_write_some(basic_stream_descriptor * self)
```

AST · строки 489–492

```
490 Инициализирует — : self_(self)
491 Пустое тело функции.
```

<a id="sym-2079061"></a>

## asio::posix::basic_stream_descriptor::initiate_async_write_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 494 · function

```
const executor_type & asio::posix::basic_stream_descriptor::initiate_async_write_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 494–497

```
496 Возвращает self_->get_executor()
```

<a id="sym-2079062"></a>

## asio::posix::basic_stream_descriptor::initiate_async_write_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 500 · function

```
void asio::posix::basic_stream_descriptor::initiate_async_write_some::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 500–511

```
505 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
505 Операция — type_check
507 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
508 Вызывает self_->impl_.get_service().async_write_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2079063"></a>

## asio::posix::basic_stream_descriptor::initiate_async_read_some::initiate_async_read_some

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 522 · function

```
asio::posix::basic_stream_descriptor::initiate_async_read_some::initiate_async_read_some(basic_stream_descriptor * self)
```

AST · строки 522–525

```
523 Инициализирует — : self_(self)
524 Пустое тело функции.
```

<a id="sym-2079064"></a>

## asio::posix::basic_stream_descriptor::initiate_async_read_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 527 · function

```
const executor_type & asio::posix::basic_stream_descriptor::initiate_async_read_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 527–530

```
529 Возвращает self_->get_executor()
```

<a id="sym-2079065"></a>

## asio::posix::basic_stream_descriptor::initiate_async_read_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/posix/basic_stream_descriptor.hpp, строка 533 · function

```
void asio::posix::basic_stream_descriptor::initiate_async_read_some::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 533–544

```
538 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
538 Операция — type_check
540 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
541 Вызывает self_->impl_.get_service().async_read_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2079066"></a>

## asio::posix::descriptor_base::~descriptor_base

Source/ThirdParty/asio/1.30.2/asio/posix/descriptor_base.hpp, строка 77 · function

```
asio::posix::descriptor_base::~descriptor_base()
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-2079067"></a>

## asio::post

Source/ThirdParty/asio/1.30.2/asio/post.hpp, строка 80 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_post> (),token)) asio::post(NullaryToken && token)
```

AST · строки 80–87

```
85 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_post(), token)
```

<a id="sym-2079068"></a>

## asio::post

Source/ThirdParty/asio/1.30.2/asio/post.hpp, строка 161 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_post_with_executor<Executor>> (),token)) asio::post(const Executor & ex,NullaryToken && token=default_completion_token_t<Executor> (),constraint_t<(execution::is_executor<Executor>::value && can_require<Executor,execution::blocking_t::never_t>::value)||is_executor<Executor>::value>=0)
```

AST · строки 161–174

```
172 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_post_with_executor<Executor>(ex), token)
```

<a id="sym-2079069"></a>

## asio::post

Source/ThirdParty/asio/1.30.2/asio/post.hpp, строка 192 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_post_with_executor<typename ExecutionContext::executor_type>> (),token)) asio::post(ExecutionContext & ctx,NullaryToken && token=default_completion_token_t<typename ExecutionContext::executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 192–207

```
203 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_post_with_executor< typename ExecutionContext::executor_type>( ctx.get_executor()), token)
```

<a id="sym-2079070"></a>

## asio_prefer_fn::prefer

Source/ThirdParty/asio/1.30.2/asio/prefer.hpp, строка 132 · prototype

```
void asio_prefer_fn::prefer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2079071"></a>

## asio_prefer_fn::require

Source/ThirdParty/asio/1.30.2/asio/prefer.hpp, строка 133 · prototype

```
void asio_prefer_fn::require()
```

Реализация для этой записи пока не установлена.

<a id="sym-2079072"></a>

## asio_prefer_fn::impl::proxy::type::require

Source/ThirdParty/asio/1.30.2/asio/prefer.hpp, строка 398 · prototype

```
auto asio_prefer_fn::impl::proxy::type::require(P && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079073"></a>

## asio_prefer_fn::impl::proxy::type::prefer

Source/ThirdParty/asio/1.30.2/asio/prefer.hpp, строка 409 · prototype

```
auto asio_prefer_fn::impl::proxy::type::prefer(P && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079074"></a>

## asio_prefer_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/prefer.hpp, строка 431 · function

```
asio_prefer_fn::impl::operator ()(T && t,Property &&) const
```

AST · строки 431–435

```
434 Возвращает static_cast<T&&>(t)
```

<a id="sym-2079075"></a>

## asio_prefer_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/prefer.hpp, строка 442 · function

```
asio_prefer_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 442–446

```
445 Возвращает static_cast<T&&>(t).require(static_cast<Property&&>(p))
```

<a id="sym-2079076"></a>

## asio_prefer_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/prefer.hpp, строка 453 · function

```
asio_prefer_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 453–457

```
456 Возвращает require(static_cast<T&&>(t), static_cast<Property&&>(p))
```

<a id="sym-2079077"></a>

## asio_prefer_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/prefer.hpp, строка 464 · function

```
asio_prefer_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 464–468

```
467 Возвращает static_cast<T&&>(t).prefer(static_cast<Property&&>(p))
```

<a id="sym-2079078"></a>

## asio_prefer_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/prefer.hpp, строка 475 · function

```
asio_prefer_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 475–479

```
478 Возвращает prefer(static_cast<T&&>(t), static_cast<Property&&>(p))
```

<a id="sym-2079079"></a>

## asio_prefer_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/prefer.hpp, строка 486 · function

```
asio_prefer_fn::impl::operator ()(T && t,P0 && p0,P1 && p1) const
```

AST · строки 486–492

```
489 Возвращает (*this)( (*this)(static_cast<T&&>(t), static_cast<P0&&>(p0)), static_cast<P1&&>(p1))
```

<a id="sym-2079080"></a>

## asio_prefer_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/prefer.hpp, строка 500 · function

```
asio_prefer_fn::impl::operator ()(T && t,P0 && p0,P1 && p1,PN &&...pn) const
```

AST · строки 500–506

```
503 Возвращает (*this)( (*this)(static_cast<T&&>(t), static_cast<P0&&>(p0)), static_cast<P1&&>(p1), static_cast<PN&&>(pn)...)
```

<a id="sym-2079081"></a>

## asio::prepend_t::prepend_t

Source/ThirdParty/asio/1.30.2/asio/prepend.hpp, строка 35 · function

```
asio::prepend_t::prepend_t(T && completion_token,V &&...values)
```

AST · строки 35–39

```
36 Инициализирует — : token_(static_cast<T&&>(completion_token)), values_(static_cast<V&&>(values)...)
38 Пустое тело функции.
```

<a id="sym-2079082"></a>

## asio::prepend

Source/ThirdParty/asio/1.30.2/asio/prepend.hpp, строка 52 · function

```
ASIO_NODISCARD prepend_t<decay_t<CompletionToken>,decay_t<Values>...> asio::prepend(CompletionToken && completion_token,Values &&...values)
```

AST · строки 52–58

```
55 Возвращает prepend_t<decay_t<CompletionToken>, decay_t<Values>...>( static_cast<CompletionToken&&>(completion_token), static_cast<Values&&>(values)...)
```

<a id="sym-2079083"></a>

## asio_query_fn::query

Source/ThirdParty/asio/1.30.2/asio/query.hpp, строка 112 · prototype

```
void asio_query_fn::query()
```

Реализация для этой записи пока не установлена.

<a id="sym-2079084"></a>

## asio_query_fn::impl::proxy::type::query

Source/ThirdParty/asio/1.30.2/asio/query.hpp, строка 197 · prototype

```
auto asio_query_fn::impl::proxy::type::query(P && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079085"></a>

## asio_query_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/query.hpp, строка 217 · function

```
asio_query_fn::impl::operator ()(T &&,Property &&) const
```

AST · строки 217–221

```
220 Возвращает static_query<decay_t<T>, decay_t<Property>>::value()
```

<a id="sym-2079086"></a>

## asio_query_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/query.hpp, строка 228 · function

```
asio_query_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 228–232

```
231 Возвращает static_cast<T&&>(t).query(static_cast<Property&&>(p))
```

<a id="sym-2079087"></a>

## asio_query_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/query.hpp, строка 239 · function

```
asio_query_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 239–243

```
242 Возвращает query(static_cast<T&&>(t), static_cast<Property&&>(p))
```

<a id="sym-2079088"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 87 · prototype

```
std::size_t asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077750)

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

@throws asio::system_error Thrown on failure.

@par Example
To read into a single data buffer use the @ref buffer function as follows:
@code asio::read(s, asio::buffer(data, size)); @endcode
See the @ref buffer documentation for information on reading into multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code asio::read(
    s, buffers,
    asio::transfer_all()); @endcode
```

<a id="sym-2079089"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 129 · prototype

```
std::size_t asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,asio::error_code & ec,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077751)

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
@code asio::read(s, asio::buffer(data, size), ec); @endcode
See the @ref buffer documentation for information on reading into multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code asio::read(
    s, buffers,
    asio::transfer_all(), ec); @endcode
```

<a id="sym-2079090"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 183 · prototype

```
std::size_t asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,CompletionCondition completion_condition,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077752)

<a id="sym-2079091"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 230 · prototype

```
std::size_t asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,CompletionCondition completion_condition,asio::error_code & ec,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077749)

<a id="sym-2079092"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 266 · prototype

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077754)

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

@throws asio::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code asio::read(
    s, buffers,
    asio::transfer_all()); @endcode
```

<a id="sym-2079093"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 302 · prototype

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077755)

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
@code asio::read(
    s, buffers,
    asio::transfer_all(), ec); @endcode
```

<a id="sym-2079094"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 350 · prototype

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077756)

<a id="sym-2079095"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 399 · prototype

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077753)

<a id="sym-2079096"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 439 · prototype

```
std::size_t asio::read(SyncReadStream & s,basic_streambuf<Allocator> & b)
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

@throws asio::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code asio::read(
    s, b,
    asio::transfer_all()); @endcode
```

<a id="sym-2079097"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 468 · prototype

```
std::size_t asio::read(SyncReadStream & s,basic_streambuf<Allocator> & b,asio::error_code & ec)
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
@code asio::read(
    s, b,
    asio::transfer_all(), ec); @endcode
```

<a id="sym-2079098"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 508 · prototype

```
std::size_t asio::read(SyncReadStream & s,basic_streambuf<Allocator> & b,CompletionCondition completion_condition)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079099"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 549 · prototype

```
std::size_t asio::read(SyncReadStream & s,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079100"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 584 · prototype

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077762)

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

@throws asio::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code asio::read(
    s, buffers,
    asio::transfer_all()); @endcode
```

<a id="sym-2079101"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 616 · prototype

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077763)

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
@code asio::read(
    s, buffers,
    asio::transfer_all(), ec); @endcode
```

<a id="sym-2079102"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 660 · prototype

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077764)

<a id="sym-2079103"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 705 · prototype

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077761)

<a id="sym-2079104"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 800 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read<AsyncReadStream>> (),token,buffers,transfer_all ())) asio::async_read(AsyncReadStream & s,const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077777)

<a id="sym-2079105"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 896 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read<AsyncReadStream>> (),token,buffers,static_cast<CompletionCondition &&> (completion_condition))) asio::async_read(AsyncReadStream & s,const MutableBufferSequence & buffers,CompletionCondition completion_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077776)

<a id="sym-2079106"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 982 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),transfer_all ())) asio::async_read(AsyncReadStream & s,DynamicBuffer_v1 && buffers,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077788)

<a id="sym-2079107"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 1076 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),static_cast<CompletionCondition &&> (completion_condition))) asio::async_read(AsyncReadStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077789)

<a id="sym-2079108"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 1164 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),transfer_all ())) asio::async_read(AsyncReadStream & s,basic_streambuf<Allocator> & b,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> ())
```

[Разбор связанной реализации](symbols-2078.md#sym-2077790)

<a id="sym-2079109"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 1250 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),static_cast<CompletionCondition &&> (completion_condition))) asio::async_read(AsyncReadStream & s,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> ())
```

[Разбор связанной реализации](symbols-2078.md#sym-2077791)

<a id="sym-2079110"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 1335 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),transfer_all ())) asio::async_read(AsyncReadStream & s,DynamicBuffer_v2 buffers,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077802)

<a id="sym-2079111"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/read.hpp, строка 1426 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),static_cast<CompletionCondition &&> (completion_condition))) asio::async_read(AsyncReadStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077803)

<a id="sym-2079112"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/read_at.hpp, строка 90 · prototype

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077806)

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

@throws asio::system_error Thrown on failure.

@par Example
To read into a single data buffer use the @ref buffer function as follows:
@code asio::read_at(d, 42, asio::buffer(data, size)); @endcode
See the @ref buffer documentation for information on reading into multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code asio::read_at(
    d, 42, buffers,
    asio::transfer_all()); @endcode
```

<a id="sym-2079113"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/read_at.hpp, строка 135 · prototype

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077807)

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
@code asio::read_at(d, 42,
    asio::buffer(data, size), ec); @endcode
See the @ref buffer documentation for information on reading into multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code asio::read_at(
    d, 42, buffers,
    asio::transfer_all(), ec); @endcode
```

<a id="sym-2079114"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/read_at.hpp, строка 191 · prototype

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition completion_condition)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077808)

<a id="sym-2079115"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/read_at.hpp, строка 240 · prototype

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition completion_condition,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077805)

<a id="sym-2079116"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/read_at.hpp, строка 276 · prototype

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,basic_streambuf<Allocator> & b)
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

@throws asio::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code asio::read_at(
    d, 42, b,
    asio::transfer_all()); @endcode
```

<a id="sym-2079117"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/read_at.hpp, строка 308 · prototype

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,asio::error_code & ec)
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
@code asio::read_at(
    d, 42, b,
    asio::transfer_all(), ec); @endcode
```

<a id="sym-2079118"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/read_at.hpp, строка 351 · prototype

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,CompletionCondition completion_condition)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079119"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/read_at.hpp, строка 395 · prototype

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079120"></a>

## asio::async_read_at

Source/ThirdParty/asio/1.30.2/asio/read_at.hpp, строка 491 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_at<AsyncRandomAccessReadDevice>> (),token,offset,buffers,transfer_all ())) asio::async_read_at(AsyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<typename AsyncRandomAccessReadDevice::executor_type> ())
```

[Разбор связанной реализации](symbols-2078.md#sym-2077825)

<a id="sym-2079121"></a>

## asio::async_read_at

Source/ThirdParty/asio/1.30.2/asio/read_at.hpp, строка 588 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_at<AsyncRandomAccessReadDevice>> (),token,offset,buffers,static_cast<CompletionCondition &&> (completion_condition))) asio::async_read_at(AsyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition completion_condition,ReadToken && token=default_completion_token_t<typename AsyncRandomAccessReadDevice::executor_type> ())
```

[Разбор связанной реализации](symbols-2078.md#sym-2077824)

<a id="sym-2079122"></a>

## asio::async_read_at

Source/ThirdParty/asio/1.30.2/asio/read_at.hpp, строка 669 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_at_streambuf<AsyncRandomAccessReadDevice>> (),token,offset,& b,transfer_all ())) asio::async_read_at(AsyncRandomAccessReadDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,ReadToken && token=default_completion_token_t<typename AsyncRandomAccessReadDevice::executor_type> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2079123"></a>

## asio::async_read_at

Source/ThirdParty/asio/1.30.2/asio/read_at.hpp, строка 755 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_at_streambuf<AsyncRandomAccessReadDevice>> (),token,offset,& b,static_cast<CompletionCondition &&> (completion_condition))) asio::async_read_at(AsyncRandomAccessReadDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,ReadToken && token=default_completion_token_t<typename AsyncRandomAccessReadDevice::executor_type> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2079124"></a>

## asio::detail::has_result_type_helper

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 37 · prototype

```
char (&)[2] asio::detail::has_result_type_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079125"></a>

## asio::detail::has_result_type_helper

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 40 · prototype

```
char asio::detail::has_result_type_helper(T *,typename T::result_type * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079126"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 148 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,char delim,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077839)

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

@throws asio::system_error Thrown on failure.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond the delimiter. An application will
typically leave that data in the dynamic buffer sequence for a subsequent
read_until operation to examine.

@par Example
To read data into a @c std::string until a newline is encountered:
@code std::string data;
std::size_t n = asio::read_until(s,
    asio::dynamic_buffer(data), '\n');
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

<a id="sym-2079127"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 192 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,char delim,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077840)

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

<a id="sym-2079128"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 254 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,ASIO_STRING_VIEW_PARAM delim,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077841)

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
std::size_t n = asio::read_until(s,
    asio::dynamic_buffer(data), "\r\n");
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

<a id="sym-2079129"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 299 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,ASIO_STRING_VIEW_PARAM delim,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077842)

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

<a id="sym-2079130"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 369 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,const boost::basic_regex<char,Traits> & expr,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077844)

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

@throws asio::system_error Thrown on failure.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond that which matched the regular
expression. An application will typically leave that data in the dynamic
buffer sequence for a subsequent read_until operation to examine.

@par Example
To read data into a @c std::string until a CR-LF sequence is encountered:
@code std::string data;
std::size_t n = asio::read_until(s,
    asio::dynamic_buffer(data), boost::regex("\r\n"));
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

<a id="sym-2079131"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 415 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,const boost::basic_regex<char,Traits> & expr,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077845)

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

<a id="sym-2079132"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 531 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,MatchCondition match_condition,constraint_t<is_match_condition<MatchCondition>::value>=0,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077846)

<a id="sym-2079133"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 599 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,MatchCondition match_condition,asio::error_code & ec,constraint_t<is_match_condition<MatchCondition>::value>=0,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077847)

<a id="sym-2079134"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 663 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,char delim)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077848)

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

@throws asio::system_error Thrown on failure.

@note After a successful read_until operation, the streambuf may contain
additional data beyond the delimiter. An application will typically leave
that data in the streambuf for a subsequent read_until operation to examine.

@par Example
To read data into a streambuf until a newline is encountered:
@code asio::streambuf b;
asio::read_until(s, b, '\n');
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

<a id="sym-2079135"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 697 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,char delim,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077849)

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

<a id="sym-2079136"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 750 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,ASIO_STRING_VIEW_PARAM delim)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077850)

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

@throws asio::system_error Thrown on failure.

@note After a successful read_until operation, the streambuf may contain
additional data beyond the delimiter. An application will typically leave
that data in the streambuf for a subsequent read_until operation to examine.

@par Example
To read data into a streambuf until a newline is encountered:
@code asio::streambuf b;
asio::read_until(s, b, "\r\n");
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

<a id="sym-2079137"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 785 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,ASIO_STRING_VIEW_PARAM delim,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077851)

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

<a id="sym-2079138"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 843 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,const boost::basic_regex<char,Traits> & expr)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077852)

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

@throws asio::system_error Thrown on failure.

@note After a successful read_until operation, the streambuf may contain
additional data beyond that which matched the regular expression. An
application will typically leave that data in the streambuf for a subsequent
read_until operation to examine.

@par Example
To read data into a streambuf until a CR-LF sequence is encountered:
@code asio::streambuf b;
asio::read_until(s, b, boost::regex("\r\n"));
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

<a id="sym-2079139"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 881 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,const boost::basic_regex<char,Traits> & expr,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077853)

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

<a id="sym-2079140"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 990 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,MatchCondition match_condition,constraint_t<is_match_condition<MatchCondition>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077854)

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

@throws asio::system_error Thrown on failure.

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
@code typedef asio::buffers_iterator<
    asio::streambuf::const_buffers_type> iterator;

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
asio::streambuf b;
asio::read_until(s, b, match_whitespace);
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
asio::streambuf b;
asio::read_until(s, b, match_char('a'));
@endcode
```

<a id="sym-2079141"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 1046 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,MatchCondition match_condition,asio::error_code & ec,constraint_t<is_match_condition<MatchCondition>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077855)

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

<a id="sym-2079142"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 1109 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,char delim,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077856)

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

@throws asio::system_error Thrown on failure.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond the delimiter. An application will
typically leave that data in the dynamic buffer sequence for a subsequent
read_until operation to examine.

@par Example
To read data into a @c std::string until a newline is encountered:
@code std::string data;
std::size_t n = asio::read_until(s,
    asio::dynamic_buffer(data), '\n');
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

<a id="sym-2079143"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 1149 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,char delim,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077857)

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

<a id="sym-2079144"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 1207 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,ASIO_STRING_VIEW_PARAM delim,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077858)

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
std::size_t n = asio::read_until(s,
    asio::dynamic_buffer(data), "\r\n");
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

<a id="sym-2079145"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 1248 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,ASIO_STRING_VIEW_PARAM delim,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077859)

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

<a id="sym-2079146"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 1313 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,const boost::basic_regex<char,Traits> & expr,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077860)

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

@throws asio::system_error Thrown on failure.

@note After a successful read_until operation, the dynamic buffer sequence
may contain additional data beyond that which matched the regular
expression. An application will typically leave that data in the dynamic
buffer sequence for a subsequent read_until operation to examine.

@par Example
To read data into a @c std::string until a CR-LF sequence is encountered:
@code std::string data;
std::size_t n = asio::read_until(s,
    asio::dynamic_buffer(data), boost::regex("\r\n"));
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

<a id="sym-2079147"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 1356 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,const boost::basic_regex<char,Traits> & expr,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077861)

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

<a id="sym-2079148"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 1469 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,MatchCondition match_condition,constraint_t<is_match_condition<MatchCondition>::value>=0,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077862)

<a id="sym-2079149"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 1533 · prototype

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,MatchCondition match_condition,asio::error_code & ec,constraint_t<is_match_condition<MatchCondition>::value>=0,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077863)

<a id="sym-2079150"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 1658 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),delim)) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v1 && buffers,char delim,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077874)

<a id="sym-2079151"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 1775 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_string_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),static_cast<std::string> (delim))) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v1 && buffers,ASIO_STRING_VIEW_PARAM delim,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077885)

<a id="sym-2079152"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 1904 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_expr_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),expr)) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v1 && buffers,const boost::basic_regex<char,Traits> & expr,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077896)

<a id="sym-2079153"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 2072 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_match_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),match_condition)) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v1 && buffers,MatchCondition match_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_match_condition<MatchCondition>::value>=0,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077907)

<a id="sym-2079154"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 2193 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),delim)) asio::async_read_until(AsyncReadStream & s,asio::basic_streambuf<Allocator> & b,char delim,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> ())
```

[Разбор связанной реализации](symbols-2078.md#sym-2077908)

<a id="sym-2079155"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 2302 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_string_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),static_cast<std::string> (delim))) asio::async_read_until(AsyncReadStream & s,asio::basic_streambuf<Allocator> & b,ASIO_STRING_VIEW_PARAM delim,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> ())
```

[Разбор связанной реализации](symbols-2078.md#sym-2077909)

<a id="sym-2079156"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 2420 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_expr_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),expr)) asio::async_read_until(AsyncReadStream & s,asio::basic_streambuf<Allocator> & b,const boost::basic_regex<char,Traits> & expr,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> ())
```

[Разбор связанной реализации](symbols-2078.md#sym-2077910)

<a id="sym-2079157"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 2578 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_match_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),match_condition)) asio::async_read_until(AsyncReadStream & s,asio::basic_streambuf<Allocator> & b,MatchCondition match_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_match_condition<MatchCondition>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077911)

<a id="sym-2079158"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 2695 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),delim)) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v2 buffers,char delim,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077922)

<a id="sym-2079159"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 2808 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_string_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),static_cast<std::string> (delim))) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v2 buffers,ASIO_STRING_VIEW_PARAM delim,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077933)

<a id="sym-2079160"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 2933 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_expr_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),expr)) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v2 buffers,const boost::basic_regex<char,Traits> & expr,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077944)

<a id="sym-2079161"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/read_until.hpp, строка 3098 · prototype

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_match_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),match_condition)) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v2 buffers,MatchCondition match_condition,ReadToken && token=default_completion_token_t<typename AsyncReadStream::executor_type> (),constraint_t<is_match_condition<MatchCondition>::value>=0,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077955)

<a id="sym-2079162"></a>

## asio::recycling_allocator::recycling_allocator

Source/ThirdParty/asio/1.30.2/asio/recycling_allocator.hpp, строка 47 · function

```
asio::recycling_allocator::recycling_allocator()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-2079163"></a>

## asio::recycling_allocator::recycling_allocator

Source/ThirdParty/asio/1.30.2/asio/recycling_allocator.hpp, строка 53 · function

```
asio::recycling_allocator::recycling_allocator(const recycling_allocator<U> &)
```

AST · строки 53–56

```
55 Пустое тело функции.
```

<a id="sym-2079164"></a>

## asio::recycling_allocator::operator ==

Source/ThirdParty/asio/1.30.2/asio/recycling_allocator.hpp, строка 59 · function

```
bool asio::recycling_allocator::operator ==(const recycling_allocator &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–63

```
62 Возвращает true
```

<a id="sym-2079165"></a>

## asio::recycling_allocator::operator !=

Source/ThirdParty/asio/1.30.2/asio/recycling_allocator.hpp, строка 66 · function

```
bool asio::recycling_allocator::operator !=(const recycling_allocator &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–70

```
69 Возвращает false
```

<a id="sym-2079166"></a>

## asio::recycling_allocator::allocate

Source/ThirdParty/asio/1.30.2/asio/recycling_allocator.hpp, строка 73 · function

```
T * asio::recycling_allocator::allocate(std::size_t n)
```

AST · строки 73–76

```
75 Возвращает detail::recycling_allocator<T>().allocate(n)
```

<a id="sym-2079167"></a>

## asio::recycling_allocator::deallocate

Source/ThirdParty/asio/1.30.2/asio/recycling_allocator.hpp, строка 79 · function

```
void asio::recycling_allocator::deallocate(T * p,std::size_t n)
```

AST · строки 79–82

```
81 Вызывает detail::recycling_allocator<T>().deallocate(p, n)
```

<a id="sym-2079168"></a>

## asio::recycling_allocator::recycling_allocator

Source/ThirdParty/asio/1.30.2/asio/recycling_allocator.hpp, строка 108 · function

```
asio::recycling_allocator::recycling_allocator()
```

AST · строки 108–110

```
109 Пустое тело функции.
```

<a id="sym-2079169"></a>

## asio::recycling_allocator::recycling_allocator

Source/ThirdParty/asio/1.30.2/asio/recycling_allocator.hpp, строка 114 · function

```
asio::recycling_allocator::recycling_allocator(const recycling_allocator<U> &)
```

AST · строки 114–117

```
116 Пустое тело функции.
```

<a id="sym-2079170"></a>

## asio::recycling_allocator::operator ==

Source/ThirdParty/asio/1.30.2/asio/recycling_allocator.hpp, строка 120 · function

```
bool asio::recycling_allocator::operator ==(const recycling_allocator &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 120–124

```
123 Возвращает true
```

<a id="sym-2079171"></a>

## asio::recycling_allocator::operator !=

Source/ThirdParty/asio/1.30.2/asio/recycling_allocator.hpp, строка 127 · function

```
bool asio::recycling_allocator::operator !=(const recycling_allocator &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–131

```
130 Возвращает false
```

<a id="sym-2079172"></a>

## asio::redirect_error_t::redirect_error_t

Source/ThirdParty/asio/1.30.2/asio/redirect_error.hpp, строка 38 · function

```
asio::redirect_error_t::redirect_error_t(T && completion_token,asio::error_code & ec)
```

AST · строки 38–42

```
39 Инициализирует — : token_(static_cast<T&&>(completion_token)), ec_(ec)
41 Пустое тело функции.
```

<a id="sym-2079173"></a>

## asio::redirect_error

Source/ThirdParty/asio/1.30.2/asio/redirect_error.hpp, строка 51 · function

```
redirect_error_t<decay_t<CompletionToken>> asio::redirect_error(CompletionToken && completion_token,asio::error_code & ec)
```

AST · строки 51–56

```
54 Возвращает redirect_error_t<decay_t<CompletionToken>>( static_cast<CompletionToken&&>(completion_token), ec)
```

<a id="sym-2079174"></a>

## asio::registered_buffer_id::registered_buffer_id

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 40 · function

```
asio::registered_buffer_id::registered_buffer_id()
```

AST · строки 40–44

```
41 Инициализирует — : scope_(0), index_(-1)
43 Пустое тело функции.
```

<a id="sym-2079175"></a>

## asio::registered_buffer_id::native_handle

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 47 · function

```
native_handle_type asio::registered_buffer_id::native_handle() const
```

AST · строки 47–50

```
49 Возвращает index_
```

<a id="sym-2079176"></a>

## asio::operator ==

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 53 · function

```
bool asio::operator ==(const registered_buffer_id & lhs,const registered_buffer_id & rhs)
```

AST · строки 53–57

```
56 Возвращает lhs.scope_ == rhs.scope_ && lhs.index_ == rhs.index_
```

<a id="sym-2079177"></a>

## asio::operator !=

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 60 · function

```
bool asio::operator !=(const registered_buffer_id & lhs,const registered_buffer_id & rhs)
```

AST · строки 60–64

```
63 Возвращает lhs.scope_ != rhs.scope_ || lhs.index_ != rhs.index_
```

<a id="sym-2079178"></a>

## asio::registered_buffer_id::registered_buffer_id

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 70 · function

```
asio::registered_buffer_id::registered_buffer_id(const void * scope,int index)
```

AST · строки 70–74

```
71 Инициализирует — : scope_(scope), index_(index)
73 Пустое тело функции.
```

<a id="sym-2079179"></a>

## asio::mutable_registered_buffer::mutable_registered_buffer

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 88 · function

```
asio::mutable_registered_buffer::mutable_registered_buffer()
```

AST · строки 88–92

```
89 Инициализирует — : buffer_(), id_()
91 Пустое тело функции.
```

<a id="sym-2079180"></a>

## asio::mutable_registered_buffer::buffer

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 95 · function

```
const mutable_buffer & asio::mutable_registered_buffer::buffer() const
```

Границы Ctags · строки 95–98

```
97 Возвращает buffer_
```

<a id="sym-2079181"></a>

## asio::mutable_registered_buffer::data

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 104 · function

```
void * asio::mutable_registered_buffer::data() const
```

Возвращает результат buffer_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает buffer_.data()
```

<a id="sym-2079182"></a>

## asio::mutable_registered_buffer::size

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 113 · function

```
std::size_t asio::mutable_registered_buffer::size() const
```

Возвращает результат buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает buffer_.size()
```

<a id="sym-2079183"></a>

## asio::mutable_registered_buffer::id

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 119 · function

```
const registered_buffer_id & asio::mutable_registered_buffer::id() const
```

Границы Ctags · строки 119–122

```
121 Возвращает id_
```

<a id="sym-2079184"></a>

## asio::mutable_registered_buffer::operator +=

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 125 · function

```
mutable_registered_buffer & asio::mutable_registered_buffer::operator +=(std::size_t n)
```

Границы Ctags · строки 125–129

```
127 Обновляет buffer_ операцией += с n
128 Возвращает *this
```

<a id="sym-2079185"></a>

## asio::mutable_registered_buffer::mutable_registered_buffer

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 135 · function

```
asio::mutable_registered_buffer::mutable_registered_buffer(const mutable_buffer & b,const registered_buffer_id & i)
```

AST · строки 135–140

```
137 Инициализирует — : buffer_(b), id_(i)
139 Пустое тело функции.
```

<a id="sym-2079186"></a>

## asio::const_registered_buffer::const_registered_buffer

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 159 · function

```
asio::const_registered_buffer::const_registered_buffer()
```

AST · строки 159–163

```
160 Инициализирует — : buffer_(), id_()
162 Пустое тело функции.
```

<a id="sym-2079187"></a>

## asio::const_registered_buffer::const_registered_buffer

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 166 · function

```
asio::const_registered_buffer::const_registered_buffer(const mutable_registered_buffer & b)
```

AST · строки 166–171

```
168 Инициализирует — : buffer_(b.buffer()), id_(b.id())
170 Пустое тело функции.
```

<a id="sym-2079188"></a>

## asio::const_registered_buffer::buffer

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 174 · function

```
const const_buffer & asio::const_registered_buffer::buffer() const
```

Границы Ctags · строки 174–177

```
176 Возвращает buffer_
```

<a id="sym-2079189"></a>

## asio::const_registered_buffer::data

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 183 · function

```
const void * asio::const_registered_buffer::data() const
```

Возвращает результат buffer_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает buffer_.data()
```

<a id="sym-2079190"></a>

## asio::const_registered_buffer::size

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 192 · function

```
std::size_t asio::const_registered_buffer::size() const
```

Возвращает результат buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает buffer_.size()
```

<a id="sym-2079191"></a>

## asio::const_registered_buffer::id

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 198 · function

```
const registered_buffer_id & asio::const_registered_buffer::id() const
```

Границы Ctags · строки 198–201

```
200 Возвращает id_
```

<a id="sym-2079192"></a>

## asio::const_registered_buffer::operator +=

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 204 · function

```
const_registered_buffer & asio::const_registered_buffer::operator +=(std::size_t n)
```

Границы Ctags · строки 204–208

```
206 Обновляет buffer_ операцией += с n
207 Возвращает *this
```

<a id="sym-2079193"></a>

## asio::const_registered_buffer::const_registered_buffer

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 212 · function

```
asio::const_registered_buffer::const_registered_buffer(const const_buffer & b,const registered_buffer_id & i)
```

AST · строки 212–217

```
214 Инициализирует — : buffer_(b), id_(i)
216 Пустое тело функции.
```

<a id="sym-2079194"></a>

## asio::buffer_sequence_begin

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 231 · function

```
const mutable_buffer * asio::buffer_sequence_begin(const mutable_registered_buffer & b)
```

AST · строки 231–235

```
234 Возвращает &b.buffer()
```

<a id="sym-2079195"></a>

## asio::buffer_sequence_begin

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 238 · function

```
const const_buffer * asio::buffer_sequence_begin(const const_registered_buffer & b)
```

AST · строки 238–242

```
241 Возвращает &b.buffer()
```

<a id="sym-2079196"></a>

## asio::buffer_sequence_end

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 248 · function

```
const mutable_buffer * asio::buffer_sequence_end(const mutable_registered_buffer & b)
```

AST · строки 248–252

```
251 Возвращает &b.buffer() + 1
```

<a id="sym-2079197"></a>

## asio::buffer_sequence_end

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 255 · function

```
const const_buffer * asio::buffer_sequence_end(const const_registered_buffer & b)
```

AST · строки 255–259

```
258 Возвращает &b.buffer() + 1
```

<a id="sym-2079198"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 265 · function

```
mutable_registered_buffer asio::buffer(const mutable_registered_buffer & b)
```

AST · строки 265–269

```
268 Возвращает b
```

<a id="sym-2079199"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 272 · function

```
const_registered_buffer asio::buffer(const const_registered_buffer & b)
```

AST · строки 272–276

```
275 Возвращает b
```

<a id="sym-2079200"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 279 · function

```
mutable_registered_buffer asio::buffer(const mutable_registered_buffer & b,std::size_t n)
```

AST · строки 279–283

```
282 Возвращает mutable_registered_buffer(buffer(b.buffer_, n), b.id_)
```

<a id="sym-2079201"></a>

## asio::buffer

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 286 · function

```
const_registered_buffer asio::buffer(const const_registered_buffer & b,std::size_t n)
```

AST · строки 286–290

```
289 Возвращает const_registered_buffer(buffer(b.buffer_, n), b.id_)
```

<a id="sym-2079202"></a>

## asio::operator +

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 299 · function

```
mutable_registered_buffer asio::operator +(const mutable_registered_buffer & b,std::size_t n)
```

AST · строки 299–305

```
302 Объявляет — mutable_registered_buffer tmp(b);
303 Обновляет tmp операцией += с n
304 Возвращает tmp
```

<a id="sym-2079203"></a>

## asio::operator +

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 311 · function

```
mutable_registered_buffer asio::operator +(std::size_t n,const mutable_registered_buffer & b)
```

AST · строки 311–315

```
314 Возвращает b + n
```

<a id="sym-2079204"></a>

## asio::operator +

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 322 · function

```
const_registered_buffer asio::operator +(const const_registered_buffer & b,std::size_t n)
```

AST · строки 322–328

```
325 Объявляет — const_registered_buffer tmp(b);
326 Обновляет tmp операцией += с n
327 Возвращает tmp
```

<a id="sym-2079205"></a>

## asio::operator +

Source/ThirdParty/asio/1.30.2/asio/registered_buffer.hpp, строка 334 · function

```
const_registered_buffer asio::operator +(std::size_t n,const const_registered_buffer & b)
```

AST · строки 334–338

```
337 Возвращает b + n
```

<a id="sym-2079206"></a>

## asio_require_fn::require

Source/ThirdParty/asio/1.30.2/asio/require.hpp, строка 119 · prototype

```
void asio_require_fn::require()
```

Реализация для этой записи пока не установлена.

<a id="sym-2079207"></a>

## asio_require_fn::impl::proxy::type::require

Source/ThirdParty/asio/1.30.2/asio/require.hpp, строка 288 · prototype

```
auto asio_require_fn::impl::proxy::type::require(P && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079208"></a>

## asio_require_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/require.hpp, строка 308 · function

```
asio_require_fn::impl::operator ()(T && t,Property &&) const
```

AST · строки 308–312

```
311 Возвращает static_cast<T&&>(t)
```

<a id="sym-2079209"></a>

## asio_require_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/require.hpp, строка 319 · function

```
asio_require_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 319–323

```
322 Возвращает static_cast<T&&>(t).require(static_cast<Property&&>(p))
```

<a id="sym-2079210"></a>

## asio_require_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/require.hpp, строка 330 · function

```
asio_require_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 330–334

```
333 Возвращает require(static_cast<T&&>(t), static_cast<Property&&>(p))
```

<a id="sym-2079211"></a>

## asio_require_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/require.hpp, строка 341 · function

```
asio_require_fn::impl::operator ()(T && t,P0 && p0,P1 && p1) const
```

AST · строки 341–347

```
344 Возвращает (*this)( (*this)(static_cast<T&&>(t), static_cast<P0&&>(p0)), static_cast<P1&&>(p1))
```

<a id="sym-2079212"></a>

## asio_require_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/require.hpp, строка 355 · function

```
asio_require_fn::impl::operator ()(T && t,P0 && p0,P1 && p1,PN &&...pn) const
```

AST · строки 355–361

```
358 Возвращает (*this)( (*this)(static_cast<T&&>(t), static_cast<P0&&>(p0)), static_cast<P1&&>(p1), static_cast<PN&&>(pn)...)
```

<a id="sym-2079213"></a>

## asio_require_concept_fn::require_concept

Source/ThirdParty/asio/1.30.2/asio/require_concept.hpp, строка 119 · prototype

```
void asio_require_concept_fn::require_concept()
```

Реализация для этой записи пока не установлена.

<a id="sym-2079214"></a>

## asio_require_concept_fn::impl::proxy::type::require_concept

Source/ThirdParty/asio/1.30.2/asio/require_concept.hpp, строка 223 · prototype

```
auto asio_require_concept_fn::impl::proxy::type::require_concept(P && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079215"></a>

## asio_require_concept_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/require_concept.hpp, строка 245 · function

```
asio_require_concept_fn::impl::operator ()(T && t,Property &&) const
```

AST · строки 245–249

```
248 Возвращает static_cast<T&&>(t)
```

<a id="sym-2079216"></a>

## asio_require_concept_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/require_concept.hpp, строка 256 · function

```
asio_require_concept_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 256–260

```
259 Возвращает static_cast<T&&>(t).require_concept(static_cast<Property&&>(p))
```

<a id="sym-2079217"></a>

## asio_require_concept_fn::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/require_concept.hpp, строка 267 · function

```
asio_require_concept_fn::impl::operator ()(T && t,Property && p) const
```

AST · строки 267–271

```
270 Возвращает require_concept(static_cast<T&&>(t), static_cast<Property&&>(p))
```

<a id="sym-2079218"></a>

## asio::serial_port_base::baud_rate::baud_rate

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 55 · prototype

```
asio::serial_port_base::baud_rate::baud_rate(unsigned int rate=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077967)

<a id="sym-2079219"></a>

## asio::serial_port_base::baud_rate::value

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 56 · prototype

```
unsigned int asio::serial_port_base::baud_rate::value() const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077968)

<a id="sym-2079220"></a>

## asio::serial_port_base::baud_rate::store

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 57 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::serial_port_base::baud_rate::store(ASIO_OPTION_STORAGE & storage,asio::error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2079221"></a>

## asio::serial_port_base::baud_rate::load

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 60 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::serial_port_base::baud_rate::load(const ASIO_OPTION_STORAGE & storage,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079222"></a>

## asio::serial_port_base::flow_control::flow_control

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 75 · prototype

```
ASIO_DECL asio::serial_port_base::flow_control::flow_control(type t=none)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079223"></a>

## asio::serial_port_base::flow_control::value

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 76 · prototype

```
type asio::serial_port_base::flow_control::value() const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077969)

<a id="sym-2079224"></a>

## asio::serial_port_base::flow_control::store

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 77 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::serial_port_base::flow_control::store(ASIO_OPTION_STORAGE & storage,asio::error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2079225"></a>

## asio::serial_port_base::flow_control::load

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 80 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::serial_port_base::flow_control::load(const ASIO_OPTION_STORAGE & storage,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079226"></a>

## asio::serial_port_base::parity::parity

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 95 · prototype

```
ASIO_DECL asio::serial_port_base::parity::parity(type t=none)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079227"></a>

## asio::serial_port_base::parity::value

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 96 · prototype

```
type asio::serial_port_base::parity::value() const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077970)

<a id="sym-2079228"></a>

## asio::serial_port_base::parity::store

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 97 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::serial_port_base::parity::store(ASIO_OPTION_STORAGE & storage,asio::error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2079229"></a>

## asio::serial_port_base::parity::load

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 100 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::serial_port_base::parity::load(const ASIO_OPTION_STORAGE & storage,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079230"></a>

## asio::serial_port_base::stop_bits::stop_bits

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 115 · prototype

```
ASIO_DECL asio::serial_port_base::stop_bits::stop_bits(type t=one)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079231"></a>

## asio::serial_port_base::stop_bits::value

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 116 · prototype

```
type asio::serial_port_base::stop_bits::value() const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077971)

<a id="sym-2079232"></a>

## asio::serial_port_base::stop_bits::store

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 117 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::serial_port_base::stop_bits::store(ASIO_OPTION_STORAGE & storage,asio::error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2079233"></a>

## asio::serial_port_base::stop_bits::load

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 120 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::serial_port_base::stop_bits::load(const ASIO_OPTION_STORAGE & storage,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079234"></a>

## asio::serial_port_base::character_size::character_size

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 134 · prototype

```
ASIO_DECL asio::serial_port_base::character_size::character_size(unsigned int t=8)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079235"></a>

## asio::serial_port_base::character_size::value

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 135 · prototype

```
unsigned int asio::serial_port_base::character_size::value() const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077972)

<a id="sym-2079236"></a>

## asio::serial_port_base::character_size::store

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 136 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::serial_port_base::character_size::store(ASIO_OPTION_STORAGE & storage,asio::error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2079237"></a>

## asio::serial_port_base::character_size::load

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 139 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::serial_port_base::character_size::load(const ASIO_OPTION_STORAGE & storage,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079238"></a>

## asio::serial_port_base::~serial_port_base

Source/ThirdParty/asio/1.30.2/asio/serial_port_base.hpp, строка 148 · function

```
asio::serial_port_base::~serial_port_base()
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-2079239"></a>

## asio::signal_set_base::~signal_set_base

Source/ThirdParty/asio/1.30.2/asio/signal_set_base.hpp, строка 77 · function

```
asio::signal_set_base::~signal_set_base()
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-2079240"></a>

## asio::operator !

Source/ThirdParty/asio/1.30.2/asio/signal_set_base.hpp, строка 86 · function

```
bool asio::operator !(signal_set_base::flags_t x)
```

AST · строки 86–89

```
88 Возвращает static_cast<int>(x) == 0
```

<a id="sym-2079241"></a>

## asio::operator &

Source/ThirdParty/asio/1.30.2/asio/signal_set_base.hpp, строка 95 · function

```
signal_set_base::flags_t asio::operator &(signal_set_base::flags_t x,signal_set_base::flags_t y)
```

AST · строки 95–100

```
98 Возвращает static_cast<signal_set_base::flags_t>( static_cast<int>(x) & static_cast<int>(y))
```

<a id="sym-2079242"></a>

## asio::operator |

Source/ThirdParty/asio/1.30.2/asio/signal_set_base.hpp, строка 106 · function

```
signal_set_base::flags_t asio::operator |(signal_set_base::flags_t x,signal_set_base::flags_t y)
```

AST · строки 106–111

```
109 Возвращает static_cast<signal_set_base::flags_t>( static_cast<int>(x) | static_cast<int>(y))
```

<a id="sym-2079243"></a>

## asio::operator ^

Source/ThirdParty/asio/1.30.2/asio/signal_set_base.hpp, строка 117 · function

```
signal_set_base::flags_t asio::operator ^(signal_set_base::flags_t x,signal_set_base::flags_t y)
```

AST · строки 117–122

```
120 Возвращает static_cast<signal_set_base::flags_t>( static_cast<int>(x) ^ static_cast<int>(y))
```

<a id="sym-2079244"></a>

## asio::operator ~

Source/ThirdParty/asio/1.30.2/asio/signal_set_base.hpp, строка 128 · function

```
signal_set_base::flags_t asio::operator ~(signal_set_base::flags_t x)
```

AST · строки 128–132

```
131 Возвращает static_cast<signal_set_base::flags_t>(~static_cast<int>(x))
```

<a id="sym-2079245"></a>

## asio::operator &=

Source/ThirdParty/asio/1.30.2/asio/signal_set_base.hpp, строка 138 · function

```
signal_set_base::flags_t & asio::operator &=(signal_set_base::flags_t & x,signal_set_base::flags_t y)
```

Границы Ctags · строки 138–143

```
141 Записывает в x значение x & y
142 Возвращает x
```

<a id="sym-2079246"></a>

## asio::operator |=

Source/ThirdParty/asio/1.30.2/asio/signal_set_base.hpp, строка 149 · function

```
signal_set_base::flags_t & asio::operator |=(signal_set_base::flags_t & x,signal_set_base::flags_t y)
```

Границы Ctags · строки 149–154

```
152 Записывает в x значение x | y
153 Возвращает x
```

<a id="sym-2079247"></a>

## asio::operator ^=

Source/ThirdParty/asio/1.30.2/asio/signal_set_base.hpp, строка 160 · function

```
signal_set_base::flags_t & asio::operator ^=(signal_set_base::flags_t & x,signal_set_base::flags_t y)
```

Границы Ctags · строки 160–165

```
163 Записывает в x значение x ^ y
164 Возвращает x
```

<a id="sym-2079248"></a>

## asio::socket_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/socket_base.hpp, строка 68 · prototype

```
asio::socket_base::ASIO_STATIC_CONSTANT(int,message_peek=ASIO_OS_DEF (MSG_PEEK))
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079249"></a>

## asio::socket_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/socket_base.hpp, строка 70 · prototype

```
asio::socket_base::ASIO_STATIC_CONSTANT(int,message_out_of_band=ASIO_OS_DEF (MSG_OOB))
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079250"></a>

## asio::socket_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/socket_base.hpp, строка 72 · prototype

```
asio::socket_base::ASIO_STATIC_CONSTANT(int,message_do_not_route=ASIO_OS_DEF (MSG_DONTROUTE))
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079251"></a>

## asio::socket_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/socket_base.hpp, строка 74 · prototype

```
asio::socket_base::ASIO_STATIC_CONSTANT(int,message_end_of_record=ASIO_OS_DEF (MSG_EOR))
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079252"></a>

## asio::socket_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/socket_base.hpp, строка 533 · prototype

```
asio::socket_base::ASIO_STATIC_CONSTANT(int,max_listen_connections=ASIO_OS_DEF (SOMAXCONN))
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079253"></a>

## asio::socket_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/socket_base.hpp, строка 543 · prototype

```
asio::socket_base::ASIO_STATIC_CONSTANT(int,max_connections=ASIO_OS_DEF (SOMAXCONN))
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079254"></a>

## asio::socket_base::~socket_base

Source/ThirdParty/asio/1.30.2/asio/socket_base.hpp, строка 550 · function

```
asio::socket_base::~socket_base()
```

AST · строки 550–552

```
551 Пустое тело функции.
```

<a id="sym-2079255"></a>

## asio::detail::spawned_thread_base::spawned_thread_base

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 42 · function

```
asio::detail::spawned_thread_base::spawned_thread_base()
```

AST · строки 42–48

```
43 Инициализирует — : owner_(0), has_context_switched_(false), throw_if_cancelled_(false), terminal_(false)
47 Пустое тело функции.
```

<a id="sym-2079256"></a>

## asio::detail::spawned_thread_base::~spawned_thread_base

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 50 · function

```
asio::detail::spawned_thread_base::~spawned_thread_base()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-2079257"></a>

## asio::detail::spawned_thread_base::resume

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 51 · prototype

```
void asio::detail::spawned_thread_base::resume()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2079258"></a>

## asio::detail::spawned_thread_base::suspend_with

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 52 · prototype

```
void asio::detail::spawned_thread_base::suspend_with(void (* fn)(void *),void * arg)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2079259"></a>

## asio::detail::spawned_thread_base::destroy

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 53 · prototype

```
void asio::detail::spawned_thread_base::destroy()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2079260"></a>

## asio::detail::spawned_thread_base::attach

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 55 · function

```
void asio::detail::spawned_thread_base::attach(spawned_thread_base ** owner)
```

AST · строки 55–59

```
57 Записывает в owner_ значение owner
58 Записывает в *owner_ значение this
```

<a id="sym-2079261"></a>

## asio::detail::spawned_thread_base::detach

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 61 · function

```
void asio::detail::spawned_thread_base::detach()
```

AST · строки 61–66

```
63 Если (owner_)
64   Записывает в *owner_ значение 0
65 Записывает в owner_ значение 0
```

<a id="sym-2079262"></a>

## asio::detail::spawned_thread_base::suspend

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 68 · function

```
void asio::detail::spawned_thread_base::suspend()
```

Передаёт управление suspend_with с аргументами 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает suspend_with(0, 0)
```

<a id="sym-2079263"></a>

## asio::detail::spawned_thread_base::suspend_with

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 74 · function

```
void asio::detail::spawned_thread_base::suspend_with(F f)
```

Передаёт управление suspend_with с аргументами &spawned_thread_base::call<F>, &f. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает suspend_with(&spawned_thread_base::call<F>, &f)
```

<a id="sym-2079264"></a>

## asio::detail::spawned_thread_base::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 79 · function

```
cancellation_slot asio::detail::spawned_thread_base::get_cancellation_slot() const
```

Возвращает результат cancellation_state_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает cancellation_state_.slot()
```

<a id="sym-2079265"></a>

## asio::detail::spawned_thread_base::get_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 84 · function

```
cancellation_state asio::detail::spawned_thread_base::get_cancellation_state() const
```

AST · строки 84–87

```
86 Возвращает cancellation_state_
```

<a id="sym-2079266"></a>

## asio::detail::spawned_thread_base::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 89 · function

```
void asio::detail::spawned_thread_base::reset_cancellation_state()
```

AST · строки 89–92

```
91 Записывает в cancellation_state_ значение cancellation_state(parent_cancellation_slot_)
```

<a id="sym-2079267"></a>

## asio::detail::spawned_thread_base::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 95 · function

```
void asio::detail::spawned_thread_base::reset_cancellation_state(Filter filter)
```

AST · строки 95–99

```
97 Записывает в cancellation_state_ значение cancellation_state( parent_cancellation_slot_, filter, filter)
```

<a id="sym-2079268"></a>

## asio::detail::spawned_thread_base::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 102 · function

```
void asio::detail::spawned_thread_base::reset_cancellation_state(InFilter in_filter,OutFilter out_filter)
```

AST · строки 102–106

```
104 Записывает в cancellation_state_ значение cancellation_state( parent_cancellation_slot_, in_filter, out_filter)
```

<a id="sym-2079269"></a>

## asio::detail::spawned_thread_base::cancelled

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 108 · function

```
cancellation_type_t asio::detail::spawned_thread_base::cancelled() const
```

Возвращает результат cancellation_state_.cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает cancellation_state_.cancelled()
```

<a id="sym-2079270"></a>

## asio::detail::spawned_thread_base::has_context_switched

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 113 · function

```
bool asio::detail::spawned_thread_base::has_context_switched() const
```

AST · строки 113–116

```
115 Возвращает has_context_switched_
```

<a id="sym-2079271"></a>

## asio::detail::spawned_thread_base::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 118 · function

```
bool asio::detail::spawned_thread_base::throw_if_cancelled() const
```

AST · строки 118–121

```
120 Возвращает throw_if_cancelled_
```

<a id="sym-2079272"></a>

## asio::detail::spawned_thread_base::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 123 · function

```
void asio::detail::spawned_thread_base::throw_if_cancelled(bool value)
```

Выполняет присваивание throw_if_cancelled_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в throw_if_cancelled_ значение value
```

<a id="sym-2079273"></a>

## asio::detail::spawned_thread_base::spawned_thread_base

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 138 · prototype

```
asio::detail::spawned_thread_base::spawned_thread_base(const spawned_thread_base &)
```

Явное объявление · строки 138–138

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2079274"></a>

## asio::detail::spawned_thread_base::operator =

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 139 · prototype

```
spawned_thread_base & asio::detail::spawned_thread_base::operator =(const spawned_thread_base &)
```

Явное объявление · строки 139–139

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2079275"></a>

## asio::detail::spawned_thread_base::call

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 142 · function

```
void asio::detail::spawned_thread_base::call(void * f)
```

AST · строки 142–145

```
144 Вызывает (*static_cast<F*>(f))()
```

<a id="sym-2079276"></a>

## asio::basic_yield_context::basic_yield_context

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 200 · function

```
asio::basic_yield_context::basic_yield_context(const basic_yield_context<OtherExecutor> & other,constraint_t<is_convertible<OtherExecutor,Executor>::value>=0)
```

AST · строки 200–208

```
204 Инициализирует — : spawned_thread_(other.spawned_thread_), executor_(other.executor_), ec_(other.ec_)
207 Пустое тело функции.
```

<a id="sym-2079277"></a>

## asio::basic_yield_context::get_executor

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 211 · function

```
executor_type asio::basic_yield_context::get_executor() const
```

AST · строки 211–214

```
213 Возвращает executor_
```

<a id="sym-2079278"></a>

## asio::basic_yield_context::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 217 · function

```
cancellation_slot_type asio::basic_yield_context::get_cancellation_slot() const
```

Возвращает результат spawned_thread_->get_cancellation_slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает spawned_thread_->get_cancellation_slot()
```

<a id="sym-2079279"></a>

## asio::basic_yield_context::get_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 223 · function

```
cancellation_state asio::basic_yield_context::get_cancellation_state() const
```

Возвращает результат spawned_thread_->get_cancellation_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает spawned_thread_->get_cancellation_state()
```

<a id="sym-2079280"></a>

## asio::basic_yield_context::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 235 · function

```
void asio::basic_yield_context::reset_cancellation_state() const
```

Передаёт управление spawned_thread_->reset_cancellation_state без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает spawned_thread_->reset_cancellation_state()
```

<a id="sym-2079281"></a>

## asio::basic_yield_context::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 249 · function

```
void asio::basic_yield_context::reset_cancellation_state(Filter && filter) const
```

AST · строки 249–253

```
251 Вызывает spawned_thread_->reset_cancellation_state( static_cast<Filter&&>(filter))
```

<a id="sym-2079282"></a>

## asio::basic_yield_context::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 265 · function

```
void asio::basic_yield_context::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter) const
```

AST · строки 265–271

```
268 Вызывает spawned_thread_->reset_cancellation_state( static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
```

<a id="sym-2079283"></a>

## asio::basic_yield_context::cancelled

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 274 · function

```
cancellation_type_t asio::basic_yield_context::cancelled() const
```

Возвращает результат spawned_thread_->cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает spawned_thread_->cancelled()
```

<a id="sym-2079284"></a>

## asio::basic_yield_context::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 281 · function

```
bool asio::basic_yield_context::throw_if_cancelled() const
```

Возвращает результат spawned_thread_->throw_if_cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает spawned_thread_->throw_if_cancelled()
```

<a id="sym-2079285"></a>

## asio::basic_yield_context::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 288 · function

```
void asio::basic_yield_context::throw_if_cancelled(bool value) const
```

Передаёт управление spawned_thread_->throw_if_cancelled с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает spawned_thread_->throw_if_cancelled(value)
```

<a id="sym-2079286"></a>

## asio::basic_yield_context::operator []

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 312 · function

```
basic_yield_context asio::basic_yield_context::operator [](asio::error_code & ec) const
```

AST · строки 312–317

```
314 Объявляет — basic_yield_context tmp(*this);
315 Записывает в tmp.ec_ значение &ec
316 Возвращает tmp
```

<a id="sym-2079287"></a>

## asio::basic_yield_context::basic_yield_context

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 321 · function

```
asio::basic_yield_context::basic_yield_context(detail::spawned_thread_base * spawned_thread,const Executor & ex)
```

AST · строки 321–327

```
323 Инициализирует — : spawned_thread_(spawned_thread), executor_(ex), ec_(0)
326 Пустое тело функции.
```

<a id="sym-2079288"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 407 · prototype

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,static_cast<F &&> (function))) asio::spawn(const Executor & ex,F && function,CompletionToken && token=default_completion_token_t<Executor> (),constraint_t<!is_same<decay_t<CompletionToken>,boost::coroutines::attributes>::value>=0,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078066)

<a id="sym-2079289"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 462 · prototype

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<typename ExecutionContext::executor_type>)>>::type> (declval<detail::initiate_spawn<typename ExecutionContext::executor_type>> (),token,static_cast<F &&> (function))) asio::spawn(ExecutionContext & ctx,F && function,CompletionToken && token=default_completion_token_t<typename ExecutionContext::executor_type> (),constraint_t<!is_same<decay_t<CompletionToken>,boost::coroutines::attributes>::value>=0,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078067)

<a id="sym-2079290"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 520 · prototype

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,static_cast<F &&> (function))) asio::spawn(const basic_yield_context<Executor> & ctx,F && function,CompletionToken && token=default_completion_token_t<Executor> (),constraint_t<!is_same<decay_t<CompletionToken>,boost::coroutines::attributes>::value>=0,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078068)

<a id="sym-2079291"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 580 · prototype

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,allocator_arg_t (),static_cast<StackAllocator &&> (stack_allocator),static_cast<F &&> (function))) asio::spawn(const Executor & ex,allocator_arg_t,StackAllocator && stack_allocator,F && function,CompletionToken && token=default_completion_token_t<Executor> (),constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078069)

<a id="sym-2079292"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 634 · prototype

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<typename ExecutionContext::executor_type>)>>::type> (declval<detail::initiate_spawn<typename ExecutionContext::executor_type>> (),token,allocator_arg_t (),static_cast<StackAllocator &&> (stack_allocator),static_cast<F &&> (function))) asio::spawn(ExecutionContext & ctx,allocator_arg_t,StackAllocator && stack_allocator,F && function,CompletionToken && token=default_completion_token_t<typename ExecutionContext::executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078070)

<a id="sym-2079293"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 693 · prototype

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,allocator_arg_t (),static_cast<StackAllocator &&> (stack_allocator),static_cast<F &&> (function))) asio::spawn(const basic_yield_context<Executor> & ctx,allocator_arg_t,StackAllocator && stack_allocator,F && function,CompletionToken && token=default_completion_token_t<Executor> (),constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078071)

<a id="sym-2079294"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 726 · prototype

```
void asio::spawn(Function && function,const boost::coroutines::attributes & attributes=boost::coroutines::attributes ())
```

[Разбор связанной реализации](symbols-2079.md#sym-2078077)

Комментарий исходника

```
This function is used to launch a new coroutine.

@param function The coroutine function. The function must have the signature:
@code void function(basic_yield_context<Executor> yield); @endcode
where Executor is the associated executor type of @c Function.

@param attributes Boost.Coroutine attributes used to customise the coroutine.
```

<a id="sym-2079295"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 747 · prototype

```
void asio::spawn(Handler && handler,Function && function,const boost::coroutines::attributes & attributes=boost::coroutines::attributes (),constraint_t<!is_executor<decay_t<Handler>>::value &&!execution::is_executor<decay_t<Handler>>::value &&!is_convertible<Handler &,execution_context &>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078078)

Комментарий исходника

```
This function is used to launch a new coroutine.

@param handler A handler to be called when the coroutine exits. More
importantly, the handler provides an execution context (via the the handler
invocation hook) for the coroutine. The handler must have the signature:
@code void handler(); @endcode

@param function The coroutine function. The function must have the signature:
@code void function(basic_yield_context<Executor> yield); @endcode
where Executor is the associated executor type of @c Handler.

@param attributes Boost.Coroutine attributes used to customise the coroutine.
```

<a id="sym-2079296"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 773 · prototype

```
void asio::spawn(basic_yield_context<Executor> ctx,Function && function,const boost::coroutines::attributes & attributes=boost::coroutines::attributes ())
```

[Разбор связанной реализации](symbols-2079.md#sym-2078079)

Комментарий исходника

```
This function is used to launch a new coroutine.

@param ctx Identifies the current coroutine as a parent of the new
coroutine. This specifies that the new coroutine should inherit the
execution context of the parent. For example, if the parent coroutine is
executing in a particular strand, then the new coroutine will execute in the
same strand.

@param function The coroutine function. The function must have the signature:
@code void function(basic_yield_context<Executor> yield); @endcode

@param attributes Boost.Coroutine attributes used to customise the coroutine.
```

<a id="sym-2079297"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 792 · prototype

```
void asio::spawn(const Executor & ex,Function && function,const boost::coroutines::attributes & attributes=boost::coroutines::attributes (),constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078080)

Комментарий исходника

```
This function is used to launch a new coroutine.

@param ex Identifies the executor that will run the coroutine. The new
coroutine is automatically given its own explicit strand within this
executor.

@param function The coroutine function. The function must have the signature:
@code void function(yield_context yield); @endcode

@param attributes Boost.Coroutine attributes used to customise the coroutine.
```

<a id="sym-2079298"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 812 · prototype

```
void asio::spawn(const strand<Executor> & ex,Function && function,const boost::coroutines::attributes & attributes=boost::coroutines::attributes ())
```

[Разбор связанной реализации](symbols-2079.md#sym-2078081)

Комментарий исходника

```
This function is used to launch a new coroutine.

@param ex Identifies the strand that will run the coroutine.

@param function The coroutine function. The function must have the signature:
@code void function(yield_context yield); @endcode

@param attributes Boost.Coroutine attributes used to customise the coroutine.
```

<a id="sym-2079299"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 833 · prototype

```
void asio::spawn(const asio::io_context::strand & s,Function && function,const boost::coroutines::attributes & attributes=boost::coroutines::attributes ())
```

[Разбор связанной реализации](symbols-2079.md#sym-2078082)

Комментарий исходника

```
This function is used to launch a new coroutine.

@param s Identifies a strand. By starting multiple coroutines on the same
strand, the implementation ensures that none of those coroutines can execute
simultaneously.

@param function The coroutine function. The function must have the signature:
@code void function(yield_context yield); @endcode

@param attributes Boost.Coroutine attributes used to customise the coroutine.
```

<a id="sym-2079300"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/spawn.hpp, строка 854 · prototype

```
void asio::spawn(ExecutionContext & ctx,Function && function,const boost::coroutines::attributes & attributes=boost::coroutines::attributes (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078083)

Комментарий исходника

```
This function is used to launch a new coroutine.

@param ctx Identifies the execution context that will run the coroutine. The
new coroutine is implicitly given its own strand within this execution
context.

@param function The coroutine function. The function must have the signature:
@code void function(yield_context yield); @endcode

@param attributes Boost.Coroutine attributes used to customise the coroutine.
```

<a id="sym-2079301"></a>

## asio::ssl::context::context

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 44 · prototype

```
ASIO_DECL asio::ssl::context::context(method m)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2079302"></a>

## asio::ssl::context::context

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 47 · prototype

```
ASIO_DECL asio::ssl::context::context(native_handle_type native_handle)
```

Комментарий исходника

```
Construct to take ownership of a native handle.
```

<a id="sym-2079303"></a>

## asio::ssl::context::context

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 60 · prototype

```
ASIO_DECL asio::ssl::context::context(context && other)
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

<a id="sym-2079304"></a>

## asio::ssl::context::operator =

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 73 · prototype

```
ASIO_DECL context & asio::ssl::context::operator =(context && other)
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

<a id="sym-2079305"></a>

## asio::ssl::context::~context

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 76 · prototype

```
ASIO_DECL asio::ssl::context::~context()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2079306"></a>

## asio::ssl::context::native_handle

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 84 · prototype

```
ASIO_DECL native_handle_type asio::ssl::context::native_handle()
```

Комментарий исходника

```
This function may be used to obtain the underlying implementation of the
context. This is intended to allow access to context functionality that is
not otherwise provided.
```

<a id="sym-2079307"></a>

## asio::ssl::context::clear_options

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 98 · prototype

```
ASIO_DECL void asio::ssl::context::clear_options(options o)
```

Комментарий исходника

```
This function may be used to configure the SSL options used by the context.

@param o A bitmask of options. The available option values are defined in
the context_base class. The specified options, if currently enabled on the
context, are cleared.

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_clear_options.
```

<a id="sym-2079308"></a>

## asio::ssl::context::clear_options

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 112 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::clear_options(options o,asio::error_code & ec)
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

<a id="sym-2079309"></a>

## asio::ssl::context::set_options

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 127 · prototype

```
ASIO_DECL void asio::ssl::context::set_options(options o)
```

Комментарий исходника

```
This function may be used to configure the SSL options used by the context.

@param o A bitmask of options. The available option values are defined in
the context_base class. The options are bitwise-ored with any existing
value for the options.

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_options.
```

<a id="sym-2079310"></a>

## asio::ssl::context::set_options

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 141 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::set_options(options o,asio::error_code & ec)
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

<a id="sym-2079311"></a>

## asio::ssl::context::set_verify_mode

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 156 · prototype

```
ASIO_DECL void asio::ssl::context::set_verify_mode(verify_mode v)
```

Комментарий исходника

```
This function may be used to configure the peer verification mode used by
the context.

@param v A bitmask of peer verification modes. See @ref verify_mode for
available values.

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_verify.
```

<a id="sym-2079312"></a>

## asio::ssl::context::set_verify_mode

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 170 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::set_verify_mode(verify_mode v,asio::error_code & ec)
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

<a id="sym-2079313"></a>

## asio::ssl::context::set_verify_depth

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 185 · prototype

```
ASIO_DECL void asio::ssl::context::set_verify_depth(int depth)
```

Комментарий исходника

```
This function may be used to configure the maximum verification depth
allowed by the context.

@param depth Maximum depth for the certificate chain verification that
shall be allowed.

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_verify_depth.
```

<a id="sym-2079314"></a>

## asio::ssl::context::set_verify_depth

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 199 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::set_verify_depth(int depth,asio::error_code & ec)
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

<a id="sym-2079315"></a>

## asio::ssl::context::set_verify_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 221 · prototype

```
void asio::ssl::context::set_verify_callback(VerifyCallback callback)
```

[Разбор связанной реализации](symbols-2080.md#sym-2079488)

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

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_verify.
```

<a id="sym-2079316"></a>

## asio::ssl::context::set_verify_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 242 · prototype

```
ASIO_SYNC_OP_VOID asio::ssl::context::set_verify_callback(VerifyCallback callback,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2080.md#sym-2079489)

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

<a id="sym-2079317"></a>

## asio::ssl::context::load_verify_file

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 257 · prototype

```
ASIO_DECL void asio::ssl::context::load_verify_file(const std::string & filename)
```

Комментарий исходника

```
This function is used to load one or more trusted certification authorities
from a file.

@param filename The name of a file containing certification authority
certificates in PEM format.

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_load_verify_locations.
```

<a id="sym-2079318"></a>

## asio::ssl::context::load_verify_file

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 271 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::load_verify_file(const std::string & filename,asio::error_code & ec)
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

<a id="sym-2079319"></a>

## asio::ssl::context::add_certificate_authority

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 286 · prototype

```
ASIO_DECL void asio::ssl::context::add_certificate_authority(const const_buffer & ca)
```

Комментарий исходника

```
This function is used to add one trusted certification authority
from a memory buffer.

@param ca The buffer containing the certification authority certificate.
The certificate must use the PEM format.

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_get_cert_store and @c X509_STORE_add_cert.
```

<a id="sym-2079320"></a>

## asio::ssl::context::add_certificate_authority

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 300 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::add_certificate_authority(const const_buffer & ca,asio::error_code & ec)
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

<a id="sym-2079321"></a>

## asio::ssl::context::set_default_verify_paths

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 314 · prototype

```
ASIO_DECL void asio::ssl::context::set_default_verify_paths()
```

Комментарий исходника

```
This function specifies that the context should use the default,
system-dependent directories for locating certification authority
certificates.

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_default_verify_paths.
```

<a id="sym-2079322"></a>

## asio::ssl::context::set_default_verify_paths

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 327 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::set_default_verify_paths(asio::error_code & ec)
```

Комментарий исходника

```
This function specifies that the context should use the default,
system-dependent directories for locating certification authority
certificates.

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_set_default_verify_paths.
```

<a id="sym-2079323"></a>

## asio::ssl::context::add_verify_path

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 344 · prototype

```
ASIO_DECL void asio::ssl::context::add_verify_path(const std::string & path)
```

Комментарий исходника

```
This function is used to specify the name of a directory containing
certification authority certificates. Each file in the directory must
contain a single certificate. The files must be named using the subject
name's hash and an extension of ".0".

@param path The name of a directory containing the certificates.

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_load_verify_locations.
```

<a id="sym-2079324"></a>

## asio::ssl::context::add_verify_path

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 360 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::add_verify_path(const std::string & path,asio::error_code & ec)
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

<a id="sym-2079325"></a>

## asio::ssl::context::use_certificate

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 375 · prototype

```
ASIO_DECL void asio::ssl::context::use_certificate(const const_buffer & certificate,file_format format)
```

Комментарий исходника

```
This function is used to load a certificate into the context from a buffer.

@param certificate The buffer containing the certificate.

@param format The certificate format (ASN.1 or PEM).

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_certificate or SSL_CTX_use_certificate_ASN1.
```

<a id="sym-2079326"></a>

## asio::ssl::context::use_certificate

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 390 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::use_certificate(const const_buffer & certificate,file_format format,asio::error_code & ec)
```

Комментарий исходника

```
This function is used to load a certificate into the context from a buffer.

@param certificate The buffer containing the certificate.

@param format The certificate format (ASN.1 or PEM).

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_use_certificate or SSL_CTX_use_certificate_ASN1.
```

<a id="sym-2079327"></a>

## asio::ssl::context::use_certificate_file

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 406 · prototype

```
ASIO_DECL void asio::ssl::context::use_certificate_file(const std::string & filename,file_format format)
```

Комментарий исходника

```
This function is used to load a certificate into the context from a file.

@param filename The name of the file containing the certificate.

@param format The file format (ASN.1 or PEM).

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_certificate_file.
```

<a id="sym-2079328"></a>

## asio::ssl::context::use_certificate_file

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 421 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::use_certificate_file(const std::string & filename,file_format format,asio::error_code & ec)
```

Комментарий исходника

```
This function is used to load a certificate into the context from a file.

@param filename The name of the file containing the certificate.

@param format The file format (ASN.1 or PEM).

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_use_certificate_file.
```

<a id="sym-2079329"></a>

## asio::ssl::context::use_certificate_chain

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 437 · prototype

```
ASIO_DECL void asio::ssl::context::use_certificate_chain(const const_buffer & chain)
```

Комментарий исходника

```
This function is used to load a certificate chain into the context from a
buffer.

@param chain The buffer containing the certificate chain. The certificate
chain must use the PEM format.

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_certificate and SSL_CTX_add_extra_chain_cert.
```

<a id="sym-2079330"></a>

## asio::ssl::context::use_certificate_chain

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 451 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::use_certificate_chain(const const_buffer & chain,asio::error_code & ec)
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

<a id="sym-2079331"></a>

## asio::ssl::context::use_certificate_chain_file

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 466 · prototype

```
ASIO_DECL void asio::ssl::context::use_certificate_chain_file(const std::string & filename)
```

Комментарий исходника

```
This function is used to load a certificate chain into the context from a
file.

@param filename The name of the file containing the certificate. The file
must use the PEM format.

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_certificate_chain_file.
```

<a id="sym-2079332"></a>

## asio::ssl::context::use_certificate_chain_file

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 480 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::use_certificate_chain_file(const std::string & filename,asio::error_code & ec)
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

<a id="sym-2079333"></a>

## asio::ssl::context::use_private_key

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 495 · prototype

```
ASIO_DECL void asio::ssl::context::use_private_key(const const_buffer & private_key,file_format format)
```

Комментарий исходника

```
This function is used to load a private key into the context from a buffer.

@param private_key The buffer containing the private key.

@param format The private key format (ASN.1 or PEM).

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_PrivateKey or SSL_CTX_use_PrivateKey_ASN1.
```

<a id="sym-2079334"></a>

## asio::ssl::context::use_private_key

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 510 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::use_private_key(const const_buffer & private_key,file_format format,asio::error_code & ec)
```

Комментарий исходника

```
This function is used to load a private key into the context from a buffer.

@param private_key The buffer containing the private key.

@param format The private key format (ASN.1 or PEM).

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_use_PrivateKey or SSL_CTX_use_PrivateKey_ASN1.
```

<a id="sym-2079335"></a>

## asio::ssl::context::use_private_key_file

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 526 · prototype

```
ASIO_DECL void asio::ssl::context::use_private_key_file(const std::string & filename,file_format format)
```

Комментарий исходника

```
This function is used to load a private key into the context from a file.

@param filename The name of the file containing the private key.

@param format The file format (ASN.1 or PEM).

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_PrivateKey_file.
```

<a id="sym-2079336"></a>

## asio::ssl::context::use_private_key_file

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 541 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::use_private_key_file(const std::string & filename,file_format format,asio::error_code & ec)
```

Комментарий исходника

```
This function is used to load a private key into the context from a file.

@param filename The name of the file containing the private key.

@param format The file format (ASN.1 or PEM).

@param ec Set to indicate what error occurred, if any.

@note Calls @c SSL_CTX_use_PrivateKey_file.
```

<a id="sym-2079337"></a>

## asio::ssl::context::use_rsa_private_key

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 558 · prototype

```
ASIO_DECL void asio::ssl::context::use_rsa_private_key(const const_buffer & private_key,file_format format)
```

Комментарий исходника

```
This function is used to load an RSA private key into the context from a
buffer.

@param private_key The buffer containing the RSA private key.

@param format The private key format (ASN.1 or PEM).

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_RSAPrivateKey or SSL_CTX_use_RSAPrivateKey_ASN1.
```

<a id="sym-2079338"></a>

## asio::ssl::context::use_rsa_private_key

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 574 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::use_rsa_private_key(const const_buffer & private_key,file_format format,asio::error_code & ec)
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

<a id="sym-2079339"></a>

## asio::ssl::context::use_rsa_private_key_file

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 591 · prototype

```
ASIO_DECL void asio::ssl::context::use_rsa_private_key_file(const std::string & filename,file_format format)
```

Комментарий исходника

```
This function is used to load an RSA private key into the context from a
file.

@param filename The name of the file containing the RSA private key.

@param format The file format (ASN.1 or PEM).

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_use_RSAPrivateKey_file.
```

<a id="sym-2079340"></a>

## asio::ssl::context::use_rsa_private_key_file

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 607 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::use_rsa_private_key_file(const std::string & filename,file_format format,asio::error_code & ec)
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

<a id="sym-2079341"></a>

## asio::ssl::context::use_tmp_dh

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 624 · prototype

```
ASIO_DECL void asio::ssl::context::use_tmp_dh(const const_buffer & dh)
```

Комментарий исходника

```
This function is used to load Diffie-Hellman parameters into the context
from a buffer.

@param dh The memory buffer containing the Diffie-Hellman parameters. The
buffer must use the PEM format.

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_tmp_dh.
```

<a id="sym-2079342"></a>

## asio::ssl::context::use_tmp_dh

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 639 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::use_tmp_dh(const const_buffer & dh,asio::error_code & ec)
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

<a id="sym-2079343"></a>

## asio::ssl::context::use_tmp_dh_file

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 654 · prototype

```
ASIO_DECL void asio::ssl::context::use_tmp_dh_file(const std::string & filename)
```

Комментарий исходника

```
This function is used to load Diffie-Hellman parameters into the context
from a file.

@param filename The name of the file containing the Diffie-Hellman
parameters. The file must use the PEM format.

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_tmp_dh.
```

<a id="sym-2079344"></a>

## asio::ssl::context::use_tmp_dh_file

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 668 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::use_tmp_dh_file(const std::string & filename,asio::error_code & ec)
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

<a id="sym-2079345"></a>

## asio::ssl::context::set_password_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 689 · prototype

```
void asio::ssl::context::set_password_callback(PasswordCallback callback)
```

[Разбор связанной реализации](symbols-2080.md#sym-2079490)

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

@throws asio::system_error Thrown on failure.

@note Calls @c SSL_CTX_set_default_passwd_cb.
```

<a id="sym-2079346"></a>

## asio::ssl::context::set_password_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 709 · prototype

```
ASIO_SYNC_OP_VOID asio::ssl::context::set_password_callback(PasswordCallback callback,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2080.md#sym-2079491)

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

<a id="sym-2079347"></a>

## asio::ssl::context::do_set_verify_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 720 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::do_set_verify_callback(detail::verify_callback_base * callback,asio::error_code & ec)
```

Комментарий исходника

```
Helper function used to set a peer certificate verification callback.
```

<a id="sym-2079348"></a>

## asio::ssl::context::verify_callback_function

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 724 · prototype

```
ASIO_DECL int asio::ssl::context::verify_callback_function(int preverified,X509_STORE_CTX * ctx)
```

Комментарий исходника

```
Callback used when the SSL implementation wants to verify a certificate.
```

<a id="sym-2079349"></a>

## asio::ssl::context::do_set_password_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 728 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::do_set_password_callback(detail::password_callback_base * callback,asio::error_code & ec)
```

Комментарий исходника

```
Helper function used to set a password callback.
```

<a id="sym-2079350"></a>

## asio::ssl::context::password_callback_function

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 732 · prototype

```
ASIO_DECL int asio::ssl::context::password_callback_function(char * buf,int size,int purpose,void * data)
```

Комментарий исходника

```
Callback used when the SSL implementation wants a password.
```

<a id="sym-2079351"></a>

## asio::ssl::context::do_use_tmp_dh

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 736 · prototype

```
ASIO_DECL ASIO_SYNC_OP_VOID asio::ssl::context::do_use_tmp_dh(BIO * bio,asio::error_code & ec)
```

Комментарий исходника

```
Helper function to set the temporary Diffie-Hellman parameters from a BIO.
```

<a id="sym-2079352"></a>

## asio::ssl::context::make_buffer_bio

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 740 · prototype

```
ASIO_DECL BIO * asio::ssl::context::make_buffer_bio(const const_buffer & b)
```

Комментарий исходника

```
Helper function to make a BIO from a memory buffer.
```

<a id="sym-2079353"></a>

## asio::ssl::context::translate_error

Source/ThirdParty/asio/1.30.2/asio/ssl/context.hpp, строка 743 · prototype

```
ASIO_DECL asio::error_code asio::ssl::context::translate_error(long error)
```

Комментарий исходника

```
Translate an SSL error into an error code.
```

<a id="sym-2079354"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 138 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(uint64_t,default_workarounds=SSL_OP_ALL)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079355"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 139 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(uint64_t,single_dh_use=SSL_OP_SINGLE_DH_USE)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079356"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 140 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(uint64_t,no_sslv2=SSL_OP_NO_SSLv2)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079357"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 141 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(uint64_t,no_sslv3=SSL_OP_NO_SSLv3)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079358"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 142 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1=SSL_OP_NO_TLSv1)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079359"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 144 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1_1=SSL_OP_NO_TLSv1_1)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079360"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 146 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1_1=0x10000000L)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079361"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 149 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1_2=SSL_OP_NO_TLSv1_2)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079362"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 151 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1_2=0x08000000L)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079363"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 154 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1_3=SSL_OP_NO_TLSv1_3)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079364"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 156 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(uint64_t,no_tlsv1_3=0x20000000L)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079365"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 159 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(uint64_t,no_compression=SSL_OP_NO_COMPRESSION)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079366"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 161 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(uint64_t,no_compression=0x20000L)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079367"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 180 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(int,verify_none=SSL_VERIFY_NONE)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079368"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 181 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(int,verify_peer=SSL_VERIFY_PEER)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079369"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 182 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(int,verify_fail_if_no_peer_cert=SSL_VERIFY_FAIL_IF_NO_PEER_CERT)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079370"></a>

## asio::ssl::context_base::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 184 · prototype

```
asio::ssl::context_base::ASIO_STATIC_CONSTANT(int,verify_client_once=SSL_VERIFY_CLIENT_ONCE)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2079371"></a>

## asio::ssl::context_base::~context_base

Source/ThirdParty/asio/1.30.2/asio/ssl/context_base.hpp, строка 199 · function

```
asio::ssl::context_base::~context_base()
```

AST · строки 199–201

```
200 Пустое тело функции.
```

<a id="sym-2079372"></a>

## asio::ssl::detail::buffered_handshake_op::tracking_name

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/buffered_handshake_op.hpp, строка 32 · function

```
const char * asio::ssl::detail::buffered_handshake_op::tracking_name()
```

AST · строки 32–35

```
34 Возвращает "ssl::stream<>::async_buffered_handshake"
```

<a id="sym-2079373"></a>

## asio::ssl::detail::buffered_handshake_op::buffered_handshake_op

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/buffered_handshake_op.hpp, строка 37 · function

```
asio::ssl::detail::buffered_handshake_op::buffered_handshake_op(stream_base::handshake_type type,const ConstBufferSequence & buffers)
```

AST · строки 37–43

```
39 Инициализирует — : type_(type), buffers_(buffers), total_buffer_size_(asio::buffer_size(buffers_))
42 Пустое тело функции.
```

<a id="sym-2079374"></a>

## asio::ssl::detail::buffered_handshake_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/buffered_handshake_op.hpp, строка 45 · function

```
engine::want asio::ssl::detail::buffered_handshake_op::operator ()(engine & eng,asio::error_code & ec,std::size_t & bytes_transferred) const
```

AST · строки 45–52

```
49 Возвращает this->process(eng, ec, bytes_transferred, asio::buffer_sequence_begin(buffers_), asio::buffer_sequence_end(buffers_))
```

<a id="sym-2079375"></a>

## asio::ssl::detail::buffered_handshake_op::call_handler

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/buffered_handshake_op.hpp, строка 55 · function

```
void asio::ssl::detail::buffered_handshake_op::call_handler(Handler & handler,const asio::error_code & ec,const std::size_t & bytes_transferred) const
```

AST · строки 55–60

```
59 Вызывает static_cast<Handler&&>(handler)(ec, bytes_transferred)
```

<a id="sym-2079376"></a>

## asio::ssl::detail::buffered_handshake_op::process

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/buffered_handshake_op.hpp, строка 64 · function

```
engine::want asio::ssl::detail::buffered_handshake_op::process(engine & eng,asio::error_code & ec,std::size_t & bytes_transferred,Iterator begin,Iterator end) const
```

AST · строки 64–106

```
69 Объявляет — Iterator iter = begin;
70 Объявляет — std::size_t accumulated_size = 0;
72 Цикл — for (;;)
74   Объявляет — engine::want want = eng.handshake(type_, ec);
75   Если (want != engine::want_input_and_retry || bytes_transferred == total_buffer_size_)
77     Возвращает want
80   Цикл с условием — while (iter != end)
82     Объявляет — const_buffer buffer(*iter);
85     Если (bytes_transferred >= accumulated_size + buffer.size())
87       Обновляет accumulated_size операцией += с buffer.size()
88       Операция — ++iter
89       Переходит к следующей итерации — continue;
95     Если (bytes_transferred > accumulated_size)
96       Записывает в buffer значение buffer + (bytes_transferred - accumulated_size)
100     Обновляет bytes_transferred операцией += с buffer.size()
101     Записывает в buffer значение eng.put_input(buffer)
102     Обновляет bytes_transferred операцией -= с buffer.size()
103     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2079377"></a>

## asio::ssl::detail::engine::engine

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 59 · prototype

```
ASIO_DECL asio::ssl::detail::engine::engine(SSL_CTX * context)
```

Комментарий исходника

```
Construct a new engine for the specified context.
```

<a id="sym-2079378"></a>

## asio::ssl::detail::engine::engine

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 62 · prototype

```
ASIO_DECL asio::ssl::detail::engine::engine(SSL * ssl_impl)
```

Комментарий исходника

```
Construct a new engine for an existing native SSL implementation.
```

<a id="sym-2079379"></a>

## asio::ssl::detail::engine::engine

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 65 · prototype

```
ASIO_DECL asio::ssl::detail::engine::engine(engine && other)
```

Комментарий исходника

```
Move construct from another engine.
```

<a id="sym-2079380"></a>

## asio::ssl::detail::engine::~engine

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 68 · prototype

```
ASIO_DECL asio::ssl::detail::engine::~engine()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2079381"></a>

## asio::ssl::detail::engine::operator =

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 71 · prototype

```
ASIO_DECL engine & asio::ssl::detail::engine::operator =(engine && other)
```

Комментарий исходника

```
Move assign from another engine.
```

<a id="sym-2079382"></a>

## asio::ssl::detail::engine::native_handle

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 74 · prototype

```
ASIO_DECL SSL * asio::ssl::detail::engine::native_handle()
```

Комментарий исходника

```
Get the underlying implementation in the native type.
```

<a id="sym-2079383"></a>

## asio::ssl::detail::engine::set_verify_mode

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 77 · prototype

```
ASIO_DECL asio::error_code asio::ssl::detail::engine::set_verify_mode(verify_mode v,asio::error_code & ec)
```

Комментарий исходника

```
Set the peer verification mode.
```

<a id="sym-2079384"></a>

## asio::ssl::detail::engine::set_verify_depth

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 81 · prototype

```
ASIO_DECL asio::error_code asio::ssl::detail::engine::set_verify_depth(int depth,asio::error_code & ec)
```

Комментарий исходника

```
Set the peer verification depth.
```

<a id="sym-2079385"></a>

## asio::ssl::detail::engine::set_verify_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 85 · prototype

```
ASIO_DECL asio::error_code asio::ssl::detail::engine::set_verify_callback(verify_callback_base * callback,asio::error_code & ec)
```

Комментарий исходника

```
Set a peer certificate verification callback.
```

<a id="sym-2079386"></a>

## asio::ssl::detail::engine::handshake

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 90 · prototype

```
ASIO_DECL want asio::ssl::detail::engine::handshake(stream_base::handshake_type type,asio::error_code & ec)
```

Комментарий исходника

```
Perform an SSL handshake using either SSL_connect (client-side) or
SSL_accept (server-side).
```

<a id="sym-2079387"></a>

## asio::ssl::detail::engine::shutdown

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 94 · prototype

```
ASIO_DECL want asio::ssl::detail::engine::shutdown(asio::error_code & ec)
```

Комментарий исходника

```
Perform a graceful shutdown of the SSL session.
```

<a id="sym-2079388"></a>

## asio::ssl::detail::engine::write

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 97 · prototype

```
ASIO_DECL want asio::ssl::detail::engine::write(const asio::const_buffer & data,asio::error_code & ec,std::size_t & bytes_transferred)
```

Комментарий исходника

```
Write bytes to the SSL session.
```

<a id="sym-2079389"></a>

## asio::ssl::detail::engine::read

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 101 · prototype

```
ASIO_DECL want asio::ssl::detail::engine::read(const asio::mutable_buffer & data,asio::error_code & ec,std::size_t & bytes_transferred)
```

Комментарий исходника

```
Read bytes from the SSL session.
```

<a id="sym-2079390"></a>

## asio::ssl::detail::engine::get_output

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 105 · prototype

```
ASIO_DECL asio::mutable_buffer asio::ssl::detail::engine::get_output(const asio::mutable_buffer & data)
```

Комментарий исходника

```
Get output data to be written to the transport.
```

<a id="sym-2079391"></a>

## asio::ssl::detail::engine::put_input

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 109 · prototype

```
ASIO_DECL asio::const_buffer asio::ssl::detail::engine::put_input(const asio::const_buffer & data)
```

Комментарий исходника

```
Put input data that was read from the transport.
```

<a id="sym-2079392"></a>

## asio::ssl::detail::engine::map_error_code

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 115 · prototype

```
ASIO_DECL const asio::error_code & asio::ssl::detail::engine::map_error_code(asio::error_code & ec) const
```

Комментарий исходника

```
Map an error::eof code returned by the underlying transport according to
the type and state of the SSL session. Returns a const reference to the
error code object, suitable for passing to a completion handler.
```

<a id="sym-2079393"></a>

## asio::ssl::detail::engine::engine

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 120 · prototype

```
asio::ssl::detail::engine::engine(const engine &)
```

Комментарий исходника

```
Disallow copying and assignment.
```

<a id="sym-2079394"></a>

## asio::ssl::detail::engine::operator =

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 121 · prototype

```
engine & asio::ssl::detail::engine::operator =(const engine &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079395"></a>

## asio::ssl::detail::engine::verify_callback_function

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 124 · prototype

```
ASIO_DECL int asio::ssl::detail::engine::verify_callback_function(int preverified,X509_STORE_CTX * ctx)
```

Комментарий исходника

```
Callback used when the SSL implementation wants to verify a certificate.
```

<a id="sym-2079396"></a>

## asio::ssl::detail::engine::accept_mutex

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 130 · prototype

```
ASIO_DECL asio::detail::static_mutex & asio::ssl::detail::engine::accept_mutex()
```

Комментарий исходника

```
The SSL_accept function may not be thread safe. This mutex is used to
protect all calls to the SSL_accept function.
```

<a id="sym-2079397"></a>

## asio::ssl::detail::engine::perform

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 136 · prototype

```
ASIO_DECL want asio::ssl::detail::engine::perform(int (engine::* op)(void *,std::size_t),void * data,std::size_t length,asio::error_code & ec,std::size_t * bytes_transferred)
```

Комментарий исходника

```
Perform one operation. Returns >= 0 on success or error, want_read if the
operation needs more input, or want_write if it needs to write some output
before the operation can complete.
```

<a id="sym-2079398"></a>

## asio::ssl::detail::engine::do_accept

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 141 · prototype

```
ASIO_DECL int asio::ssl::detail::engine::do_accept(void *,std::size_t)
```

Комментарий исходника

```
Adapt the SSL_accept function to the signature needed for perform().
```

<a id="sym-2079399"></a>

## asio::ssl::detail::engine::do_connect

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 144 · prototype

```
ASIO_DECL int asio::ssl::detail::engine::do_connect(void *,std::size_t)
```

Комментарий исходника

```
Adapt the SSL_connect function to the signature needed for perform().
```

<a id="sym-2079400"></a>

## asio::ssl::detail::engine::do_shutdown

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 147 · prototype

```
ASIO_DECL int asio::ssl::detail::engine::do_shutdown(void *,std::size_t)
```

Комментарий исходника

```
Adapt the SSL_shutdown function to the signature needed for perform().
```

<a id="sym-2079401"></a>

## asio::ssl::detail::engine::do_read

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 150 · prototype

```
ASIO_DECL int asio::ssl::detail::engine::do_read(void * data,std::size_t length)
```

Комментарий исходника

```
Adapt the SSL_read function to the signature needed for perform().
```

<a id="sym-2079402"></a>

## asio::ssl::detail::engine::do_write

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/engine.hpp, строка 153 · prototype

```
ASIO_DECL int asio::ssl::detail::engine::do_write(void * data,std::size_t length)
```

Комментарий исходника

```
Adapt the SSL_write function to the signature needed for perform().
```

<a id="sym-2079403"></a>

## asio::ssl::detail::handshake_op::tracking_name

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/handshake_op.hpp, строка 31 · function

```
const char * asio::ssl::detail::handshake_op::tracking_name()
```

AST · строки 31–34

```
33 Возвращает "ssl::stream<>::async_handshake"
```

<a id="sym-2079404"></a>

## asio::ssl::detail::handshake_op::handshake_op

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/handshake_op.hpp, строка 36 · function

```
asio::ssl::detail::handshake_op::handshake_op(stream_base::handshake_type type)
```

AST · строки 36–39

```
37 Инициализирует — : type_(type)
38 Пустое тело функции.
```

<a id="sym-2079405"></a>

## asio::ssl::detail::handshake_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/handshake_op.hpp, строка 41 · function

```
engine::want asio::ssl::detail::handshake_op::operator ()(engine & eng,asio::error_code & ec,std::size_t & bytes_transferred) const
```

AST · строки 41–47

```
45 Записывает в bytes_transferred значение 0
46 Возвращает eng.handshake(type_, ec)
```

<a id="sym-2079406"></a>

## asio::ssl::detail::handshake_op::call_handler

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/handshake_op.hpp, строка 50 · function

```
void asio::ssl::detail::handshake_op::call_handler(Handler & handler,const asio::error_code & ec,const std::size_t &) const
```

AST · строки 50–55

```
54 Вызывает static_cast<Handler&&>(handler)(ec)
```

<a id="sym-2079407"></a>

## asio::ssl::detail::engine::engine

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 32 · function

```
asio::ssl::detail::engine::engine(SSL_CTX * context)
```

AST · строки 32–56

```
33 Инициализирует — : ssl_(::SSL_new(context))
35 Если (!ssl_)
37   Объявляет — asio::error_code ec( static_cast<int>(::ERR_get_error()), asio::error::get_ssl_category());
40   Вызывает asio::detail::throw_error(ec, "engine")
43 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10000000L)
44   Вызывает accept_mutex().init()
47 Вызывает ::SSL_set_mode(ssl_, SSL_MODE_ENABLE_PARTIAL_WRITE)
48 Вызывает ::SSL_set_mode(ssl_, SSL_MODE_ACCEPT_MOVING_WRITE_BUFFER)
49 Ветка препроцессора — #if defined(SSL_MODE_RELEASE_BUFFERS)
50   Вызывает ::SSL_set_mode(ssl_, SSL_MODE_RELEASE_BUFFERS)
53 Объявляет — ::BIO* int_bio = 0;
54 Вызывает ::BIO_new_bio_pair(&int_bio, 0, &ext_bio_, 0)
55 Вызывает ::SSL_set_bio(ssl_, int_bio, int_bio)
```

<a id="sym-2079408"></a>

## asio::ssl::detail::engine::engine

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 58 · function

```
asio::ssl::detail::engine::engine(SSL * ssl_impl)
```

AST · строки 58–74

```
59 Инициализирует — : ssl_(ssl_impl)
61 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10000000L)
62   Вызывает accept_mutex().init()
65 Вызывает ::SSL_set_mode(ssl_, SSL_MODE_ENABLE_PARTIAL_WRITE)
66 Вызывает ::SSL_set_mode(ssl_, SSL_MODE_ACCEPT_MOVING_WRITE_BUFFER)
67 Ветка препроцессора — #if defined(SSL_MODE_RELEASE_BUFFERS)
68   Вызывает ::SSL_set_mode(ssl_, SSL_MODE_RELEASE_BUFFERS)
71 Объявляет — ::BIO* int_bio = 0;
72 Вызывает ::BIO_new_bio_pair(&int_bio, 0, &ext_bio_, 0)
73 Вызывает ::SSL_set_bio(ssl_, int_bio, int_bio)
```

<a id="sym-2079409"></a>

## asio::ssl::detail::engine::engine

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 76 · function

```
asio::ssl::detail::engine::engine(engine && other)
```

AST · строки 76–82

```
77 Инициализирует — : ssl_(other.ssl_), ext_bio_(other.ext_bio_)
80 Записывает в other.ssl_ значение 0
81 Записывает в other.ext_bio_ значение 0
```

<a id="sym-2079410"></a>

## asio::ssl::detail::engine::~engine

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 84 · function

```
asio::ssl::detail::engine::~engine()
```

AST · строки 84–97

```
86 Если (ssl_ && SSL_get_app_data(ssl_))
88   Операция — delete static_cast<verify_callback_base*>(SSL_get_app_data(ssl_))
89   Вызывает SSL_set_app_data(ssl_, 0)
92 Если (ext_bio_)
93   Вызывает ::BIO_free(ext_bio_)
95 Если (ssl_)
96   Вызывает ::SSL_free(ssl_)
```

<a id="sym-2079411"></a>

## asio::ssl::detail::engine::operator =

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 99 · function

```
engine & asio::ssl::detail::engine::operator =(engine && other)
```

Границы Ctags · строки 99–109

```
101 Если (this != &other)
103   Записывает в ssl_ значение other.ssl_
104   Записывает в ext_bio_ значение other.ext_bio_
105   Записывает в other.ssl_ значение 0
106   Записывает в other.ext_bio_ значение 0
108 Возвращает *this
```

<a id="sym-2079412"></a>

## asio::ssl::detail::engine::native_handle

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 111 · function

```
SSL * asio::ssl::detail::engine::native_handle()
```

AST · строки 111–114

```
113 Возвращает ssl_
```

<a id="sym-2079413"></a>

## asio::ssl::detail::engine::set_verify_mode

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 116 · function

```
asio::error_code asio::ssl::detail::engine::set_verify_mode(verify_mode v,asio::error_code & ec)
```

AST · строки 116–123

```
119 Вызывает ::SSL_set_verify(ssl_, v, ::SSL_get_verify_callback(ssl_))
121 Записывает в ec значение asio::error_code()
122 Возвращает ec
```

<a id="sym-2079414"></a>

## asio::ssl::detail::engine::set_verify_depth

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 125 · function

```
asio::error_code asio::ssl::detail::engine::set_verify_depth(int depth,asio::error_code & ec)
```

AST · строки 125–132

```
128 Вызывает ::SSL_set_verify_depth(ssl_, depth)
130 Записывает в ec значение asio::error_code()
131 Возвращает ec
```

<a id="sym-2079415"></a>

## asio::ssl::detail::engine::set_verify_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 134 · function

```
asio::error_code asio::ssl::detail::engine::set_verify_callback(verify_callback_base * callback,asio::error_code & ec)
```

AST · строки 134–147

```
137 Если (SSL_get_app_data(ssl_))
138   Операция — delete static_cast<verify_callback_base*>(SSL_get_app_data(ssl_))
140 Вызывает SSL_set_app_data(ssl_, callback)
142 Вызывает ::SSL_set_verify(ssl_, ::SSL_get_verify_mode(ssl_), &engine::verify_callback_function)
145 Записывает в ec значение asio::error_code()
146 Возвращает ec
```

<a id="sym-2079416"></a>

## asio::ssl::detail::engine::verify_callback_function

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 149 · function

```
int asio::ssl::detail::engine::verify_callback_function(int preverified,X509_STORE_CTX * ctx)
```

AST · строки 149–170

```
151 Если (ctx)
153   Если (SSL* ssl = static_cast<SSL*>( ::X509_STORE_CTX_get_ex_data( ctx, ::SSL_get_ex_data_X509_STORE_CTX_idx())))
157     Если (SSL_get_app_data(ssl))
159       Объявляет — verify_callback_base* callback = static_cast<verify_callback_base*>( SSL_get_app_data(ssl));
163       Объявляет — verify_context verify_ctx(ctx);
164       Возвращает callback->call(preverified != 0, verify_ctx) ? 1 : 0
169 Возвращает 0
```

<a id="sym-2079417"></a>

## asio::ssl::detail::engine::handshake

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 172 · function

```
engine::want asio::ssl::detail::engine::handshake(stream_base::handshake_type type,asio::error_code & ec)
```

AST · строки 172–177

```
175 Возвращает perform((type == asio::ssl::stream_base::client) ? &engine::do_connect : &engine::do_accept, 0, 0, ec, 0)
```

<a id="sym-2079418"></a>

## asio::ssl::detail::engine::shutdown

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 179 · function

```
engine::want asio::ssl::detail::engine::shutdown(asio::error_code & ec)
```

Возвращает результат perform с аргументами &engine::do_shutdown, 0, 0, ec, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает perform(&engine::do_shutdown, 0, 0, ec, 0)
```

<a id="sym-2079419"></a>

## asio::ssl::detail::engine::write

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 184 · function

```
engine::want asio::ssl::detail::engine::write(const asio::const_buffer & data,asio::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 184–196

```
187 Если (data.size() == 0)
189   Записывает в ec значение asio::error_code()
190   Возвращает engine::want_nothing
193 Возвращает perform(&engine::do_write, const_cast<void*>(data.data()), data.size(), ec, &bytes_transferred)
```

<a id="sym-2079420"></a>

## asio::ssl::detail::engine::read

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 198 · function

```
engine::want asio::ssl::detail::engine::read(const asio::mutable_buffer & data,asio::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 198–209

```
201 Если (data.size() == 0)
203   Записывает в ec значение asio::error_code()
204   Возвращает engine::want_nothing
207 Возвращает perform(&engine::do_read, data.data(), data.size(), ec, &bytes_transferred)
```

<a id="sym-2079421"></a>

## asio::ssl::detail::engine::get_output

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 211 · function

```
asio::mutable_buffer asio::ssl::detail::engine::get_output(const asio::mutable_buffer & data)
```

AST · строки 211–219

```
214 Объявляет — int length = ::BIO_read(ext_bio_, data.data(), static_cast<int>(data.size()));
217 Возвращает asio::buffer(data, length > 0 ? static_cast<std::size_t>(length) : 0)
```

<a id="sym-2079422"></a>

## asio::ssl::detail::engine::put_input

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 221 · function

```
asio::const_buffer asio::ssl::detail::engine::put_input(const asio::const_buffer & data)
```

AST · строки 221–229

```
224 Объявляет — int length = ::BIO_write(ext_bio_, data.data(), static_cast<int>(data.size()));
227 Возвращает asio::buffer(data + (length > 0 ? static_cast<std::size_t>(length) : 0))
```

<a id="sym-2079423"></a>

## asio::ssl::detail::engine::map_error_code

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 231 · function

```
const asio::error_code & asio::ssl::detail::engine::map_error_code(asio::error_code & ec) const
```

Границы Ctags · строки 231–259

```
235 Если (ec != asio::error::eof)
236   Возвращает ec
239 Если (BIO_wpending(ext_bio_))
241   Записывает в ec значение asio::ssl::error::stream_truncated
242   Возвращает ec
247 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10100000L)
248   Если (SSL_version(ssl_) == SSL2_VERSION)
249     Возвращает ec
253 Если ((::SSL_get_shutdown(ssl_) & SSL_RECEIVED_SHUTDOWN) == 0)
255   Записывает в ec значение asio::ssl::error::stream_truncated
258 Возвращает ec
```

<a id="sym-2079424"></a>

## asio::ssl::detail::engine::accept_mutex

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 262 · function

```
asio::detail::static_mutex & asio::ssl::detail::engine::accept_mutex()
```

Границы Ctags · строки 262–266

```
264 Объявляет — static asio::detail::static_mutex mutex = ASIO_STATIC_MUTEX_INIT;
265 Возвращает mutex
```

<a id="sym-2079425"></a>

## asio::ssl::detail::engine::perform

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 269 · function

```
engine::want asio::ssl::detail::engine::perform(int (engine::* op)(void *,std::size_t),void * data,std::size_t length,asio::error_code & ec,std::size_t * bytes_transferred)
```

AST с фрагментами · строки 269–336

```
273 Объявляет — std::size_t pending_output_before = ::BIO_ctrl_pending(ext_bio_);
274 Вызывает ::ERR_clear_error()
275 Объявляет — int result = (this->*op)(data, length);
276 Объявляет — int ssl_error = ::SSL_get_error(ssl_, result);
277 Объявляет — int sys_error = static_cast<int>(::ERR_get_error());
278 Объявляет — std::size_t pending_output_after = ::BIO_ctrl_pending(ext_bio_);
280 Если (ssl_error == SSL_ERROR_SSL)
282   Записывает в ec значение asio::error_code(sys_error, asio::error::get_ssl_category())
284   Возвращает pending_output_after > pending_output_before ? want_output : want_nothing
288 Если (ssl_error == SSL_ERROR_SYSCALL)
290   Если (sys_error == 0)
292     Записывает в ec значение asio::ssl::error::unspecified_system_error
294   Иначе
296     Записывает в ec значение asio::error_code(sys_error, asio::error::get_ssl_category())
299   Возвращает pending_output_after > pending_output_before ? want_output : want_nothing
303 Если (result > 0 && bytes_transferred)
304   Записывает в *bytes_transferred значение static_cast<std::size_t>(result)
306 Если (ssl_error == SSL_ERROR_WANT_WRITE)
308   Записывает в ec значение asio::error_code()
309   Возвращает want_output_and_retry
311 Иначе
311   Если (pending_output_after > pending_output_before)
313     Записывает в ec значение asio::error_code()
314     Возвращает result > 0 ? want_output : want_output_and_retry
316   Иначе
316     Если (ssl_error == SSL_ERROR_WANT_READ)
318       Записывает в ec значение asio::error_code()
319       Возвращает want_input_and_retry
321     Иначе
321       Если (ssl_error == SSL_ERROR_ZERO_RETURN)
323         Записывает в ec значение asio::error::eof
324         Возвращает want_nothing
326       Иначе
326         Если (ssl_error == SSL_ERROR_NONE)
328           Записывает в ec значение asio::error_code()
329           Возвращает want_nothing
331         Иначе
333           Записывает в ec значение asio::ssl::error::unexpected_result
334           Возвращает want_nothing
```

<a id="sym-2079426"></a>

## asio::ssl::detail::engine::do_accept

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 338 · function

```
int asio::ssl::detail::engine::do_accept(void *,std::size_t)
```

AST · строки 338–344

```
340 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10000000L)
341   Объявляет — asio::detail::static_mutex::scoped_lock lock(accept_mutex());
343 Возвращает ::SSL_accept(ssl_)
```

<a id="sym-2079427"></a>

## asio::ssl::detail::engine::do_connect

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 346 · function

```
int asio::ssl::detail::engine::do_connect(void *,std::size_t)
```

AST · строки 346–349

```
348 Возвращает ::SSL_connect(ssl_)
```

<a id="sym-2079428"></a>

## asio::ssl::detail::engine::do_shutdown

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 351 · function

```
int asio::ssl::detail::engine::do_shutdown(void *,std::size_t)
```

AST · строки 351–357

```
353 Объявляет — int result = ::SSL_shutdown(ssl_);
354 Если (result == 0)
355   Записывает в result значение ::SSL_shutdown(ssl_)
356 Возвращает result
```

<a id="sym-2079429"></a>

## asio::ssl::detail::engine::do_read

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 359 · function

```
int asio::ssl::detail::engine::do_read(void * data,std::size_t length)
```

AST · строки 359–363

```
361 Возвращает ::SSL_read(ssl_, data, length < INT_MAX ? static_cast<int>(length) : INT_MAX)
```

<a id="sym-2079430"></a>

## asio::ssl::detail::engine::do_write

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/engine.ipp, строка 365 · function

```
int asio::ssl::detail::engine::do_write(void * data,std::size_t length)
```

AST · строки 365–369

```
367 Возвращает ::SSL_write(ssl_, data, length < INT_MAX ? static_cast<int>(length) : INT_MAX)
```

<a id="sym-2079431"></a>

## asio::ssl::detail::openssl_init_base::do_init::do_init

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/openssl_init.ipp, строка 36 · function

```
asio::ssl::detail::openssl_init_base::do_init::do_init()
```

AST · строки 36–57

```
38 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10100000L)
39   Вызывает ::SSL_library_init()
40   Вызывает ::SSL_load_error_strings()
41   Вызывает ::OpenSSL_add_all_algorithms()
43   Вызывает mutexes_.resize(::CRYPTO_num_locks())
44   Цикл — for (size_t i = 0; i < mutexes_.size(); ++i)
45     Вызывает mutexes_[i].reset(new asio::detail::mutex)
46   Вызывает ::CRYPTO_set_locking_callback(&do_init::openssl_locking_func)
48 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10000000L)
49   Вызывает ::CRYPTO_set_id_callback(&do_init::openssl_id_func)
52 Ветка препроцессора — #if !defined(SSL_OP_NO_COMPRESSION) \
54   Записывает в null_compression_methods_ значение sk_SSL_COMP_new_null()
```

<a id="sym-2079432"></a>

## asio::ssl::detail::openssl_init_base::do_init::~do_init

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/openssl_init.ipp, строка 59 · function

```
asio::ssl::detail::openssl_init_base::do_init::~do_init()
```

AST · строки 59–100

```
61 Ветка препроцессора — #if !defined(SSL_OP_NO_COMPRESSION) \
63   Вызывает sk_SSL_COMP_free(null_compression_methods_)
67 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10000000L)
68   Вызывает ::CRYPTO_set_id_callback(0)
70 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10100000L)
71   Вызывает ::CRYPTO_set_locking_callback(0)
72   Вызывает ::ERR_free_strings()
73   Вызывает ::EVP_cleanup()
74   Вызывает ::CRYPTO_cleanup_all_ex_data()
76 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10000000L)
77   Вызывает ::ERR_remove_state(0)
78   Ветка препроцессора — #elif (OPENSSL_VERSION_NUMBER < 0x10100000L)
79     Вызывает ::ERR_remove_thread_state(NULL)
81 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10002000L) \
84   Вызывает ::SSL_COMP_free_compression_methods()
88 Ветка препроцессора — #if !defined(OPENSSL_IS_BORINGSSL) \
91   Вызывает ::CONF_modules_unload(1)
95 Ветка препроцессора — #if !defined(OPENSSL_NO_ENGINE) \
97   Вызывает ::ENGINE_cleanup()
```

<a id="sym-2079433"></a>

## asio::ssl::detail::openssl_init_base::do_init::STACK_OF

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/openssl_init.ipp, строка 104 · function

```
asio::ssl::detail::openssl_init_base::do_init::STACK_OF(SSL_COMP)
```

Границы Ctags · строки 104–107

```
106 Возвращает null_compression_methods_
```

<a id="sym-2079434"></a>

## asio::ssl::detail::openssl_init_base::do_init::openssl_id_func

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/openssl_init.ipp, строка 113 · function

```
unsigned long asio::ssl::detail::openssl_init_base::do_init::openssl_id_func()
```

AST · строки 113–122

```
115 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
116   Возвращает ::GetCurrentThreadId()
117   Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
118     Объявляет — void* id = &errno;
119     Вызывает ASIO_ASSERT(sizeof(unsigned long) >= sizeof(void*))
120     Возвращает reinterpret_cast<unsigned long>(id)
```

<a id="sym-2079435"></a>

## asio::ssl::detail::openssl_init_base::do_init::openssl_locking_func

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/openssl_init.ipp, строка 126 · function

```
void asio::ssl::detail::openssl_init_base::do_init::openssl_locking_func(int mode,int n,const char *,int)
```

AST · строки 126–133

```
129 Если (mode & CRYPTO_LOCK)
130   Вызывает instance()->mutexes_[n]->lock()
131 Иначе
132   Вызывает instance()->mutexes_[n]->unlock()
```

<a id="sym-2079436"></a>

## asio::ssl::detail::openssl_init_base::do_init::STACK_OF

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/openssl_init.ipp, строка 142 · prototype

```
asio::ssl::detail::openssl_init_base::do_init::STACK_OF(SSL_COMP)
```

[Разбор связанной реализации](symbols-2080.md#sym-2079433)

<a id="sym-2079437"></a>

## asio::ssl::detail::openssl_init_base::instance

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/openssl_init.ipp, строка 148 · function

```
asio::detail::shared_ptr<openssl_init_base::do_init> asio::ssl::detail::openssl_init_base::instance()
```

AST · строки 148–152

```
150 Объявляет — static asio::detail::shared_ptr<do_init> init(new do_init);
151 Возвращает init
```

<a id="sym-2079438"></a>

## asio::ssl::detail::STACK_OF

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/impl/openssl_init.ipp, строка 156 · function

```
asio::ssl::detail::STACK_OF(SSL_COMP)
```

Границы Ctags · строки 156–159

```
158 Возвращает instance()->get_null_compression_methods()
```

<a id="sym-2079439"></a>

## asio::ssl::detail::io

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/io.hpp, строка 33 · function

```
std::size_t asio::ssl::detail::io(Stream & next_layer,stream_core & core,const Operation & op,asio::error_code & ec)
```

AST · строки 33–94

```
36 Объявляет — asio::error_code io_ec;
37 Объявляет — std::size_t bytes_transferred = 0;
38 Тело цикла — do
38   Выбор ветви — switch (op(core.engine_, ec, bytes_transferred))
40     Ветка engine::want_input_and_retry
44       Если (core.input_.size() == 0)
46         Записывает в core.input_ значение asio::buffer(core.input_buffer_, next_layer.read_some(core.input_buffer_, io_ec))
48         Если (!ec)
49           Записывает в ec значение io_ec
53       Записывает в core.input_ значение core.engine_.put_input(core.input_)
56       Переходит к следующей итерации — continue;
58     Ветка engine::want_output_and_retry
62       Вызывает asio::write(next_layer, core.engine_.get_output(core.output_buffer_), io_ec)
64       Если (!ec)
65         Записывает в ec значение io_ec
68       Переходит к следующей итерации — continue;
70     Ветка engine::want_output
74       Вызывает asio::write(next_layer, core.engine_.get_output(core.output_buffer_), io_ec)
76       Если (!ec)
77         Записывает в ec значение io_ec
80       Вызывает core.engine_.map_error_code(ec)
81       Возвращает bytes_transferred
83     Ветка default
86       Вызывает core.engine_.map_error_code(ec)
87       Возвращает bytes_transferred
38 Условие продолжения — (!ec)
92 Вызывает core.engine_.map_error_code(ec)
93 Возвращает 0
```

<a id="sym-2079440"></a>

## asio::ssl::detail::io_op::io_op

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/io.hpp, строка 101 · function

```
asio::ssl::detail::io_op::io_op(Stream & next_layer,stream_core & core,const Operation & op,Handler & handler)
```

AST · строки 101–112

```
103 Инициализирует — : asio::detail::base_from_cancellation_state<Handler>(handler), next_layer_(next_layer), core_(core), op_(op), start_(0), want_(engine::want_nothing), bytes_transferred_(0), handler_(static_cast<Handler&&>(handler))
111 Пустое тело функции.
```

<a id="sym-2079441"></a>

## asio::ssl::detail::io_op::io_op

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/io.hpp, строка 114 · function

```
asio::ssl::detail::io_op::io_op(const io_op & other)
```

AST · строки 114–125

```
115 Инициализирует — : asio::detail::base_from_cancellation_state<Handler>(other), next_layer_(other.next_layer_), core_(other.core_), op_(other.op_), start_(other.start_), want_(other.want_), ec_(other.ec_), bytes_transferred_(other.bytes_transferred_), handler_(other.handler_)
124 Пустое тело функции.
```

<a id="sym-2079442"></a>

## asio::ssl::detail::io_op::io_op

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/io.hpp, строка 127 · function

```
asio::ssl::detail::io_op::io_op(io_op && other)
```

AST · строки 127–140

```
128 Инициализирует — : asio::detail::base_from_cancellation_state<Handler>( static_cast< asio::detail::base_from_cancellation_state<Handler>&&>(other)), next_layer_(other.next_layer_), core_(other.core_), op_(static_cast<Operation&&>(other.op_)), start_(other.start_), want_(other.want_), ec_(other.ec_), bytes_transferred_(other.bytes_transferred_), handler_(static_cast<Handler&&>(other.handler_))
139 Пустое тело функции.
```

<a id="sym-2079443"></a>

## asio::ssl::detail::io_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/io.hpp, строка 142 · function

```
void asio::ssl::detail::io_op::operator ()(asio::error_code ec,std::size_t bytes_transferred=~std::size_t (0),int start=0)
```

AST · строки 142–317

```
145 Выбор ветви — switch (start_ = start)
147   Ветка 1
148     Тело цикла — do
150       Выбор ветви — switch (want_ = op_(core_.engine_, ec_, bytes_transferred_))
152         Ветка engine::want_input_and_retry
156           Если (core_.input_.size() != 0)
158             Записывает в core_.input_ значение core_.engine_.put_input(core_.input_)
159             Переходит к следующей итерации — continue;
166           Если (core_.expiry(core_.pending_read_) == core_.neg_infin())
169             Вызывает core_.pending_read_.expires_at(core_.pos_infin())
171             Вызывает ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, Operation::tracking_name()))
175             Вызывает next_layer_.async_read_some( asio::buffer(core_.input_buffer_), static_cast<io_op&&>(*this))
179           Иначе
181             Вызывает ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, Operation::tracking_name()))
185             Вызывает core_.pending_read_.async_wait(static_cast<io_op&&>(*this))
190           Завершает вызов без значения
192         Ветка engine::want_output_and_retry
193         Ветка engine::want_output
199           Если (core_.expiry(core_.pending_write_) == core_.neg_infin())
202             Вызывает core_.pending_write_.expires_at(core_.pos_infin())
204             Вызывает ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, Operation::tracking_name()))
208             Вызывает asio::async_write(next_layer_, core_.engine_.get_output(core_.output_buffer_), static_cast<io_op&&>(*this))
212           Иначе
214             Вызывает ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, Operation::tracking_name()))
218             Вызывает core_.pending_write_.async_wait(static_cast<io_op&&>(*this))
223           Завершает вызов без значения
225         Ветка default
232           Если (start)
234             Вызывает ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, Operation::tracking_name()))
237             Вызывает next_layer_.async_read_some( asio::buffer(core_.input_buffer_, 0), static_cast<io_op&&>(*this))
243             Завершает вызов без значения
245           Иначе
248             Выходит из ближайшего цикла или switch — break;
252       Ветка default
253         Если (bytes_transferred == ~std::size_t(0))
254           Записывает в bytes_transferred значение 0
255         Иначе
255           Если (!ec_)
256             Записывает в ec_ значение ec
258         Выбор ветви — switch (want_)
260           Ветка engine::want_input_and_retry
263             Записывает в core_.input_ значение asio::buffer( core_.input_buffer_, bytes_transferred)
265             Записывает в core_.input_ значение core_.engine_.put_input(core_.input_)
268             Вызывает core_.pending_read_.expires_at(core_.neg_infin())
271             Если (this->cancelled() != cancellation_type::none)
273               Записывает в ec_ значение asio::error::operation_aborted
274               Выходит из ближайшего цикла или switch — break;
278             Переходит к следующей итерации — continue;
280           Ветка engine::want_output_and_retry
283             Вызывает core_.pending_write_.expires_at(core_.neg_infin())
286             Если (this->cancelled() != cancellation_type::none)
288               Записывает в ec_ значение asio::error::operation_aborted
289               Выходит из ближайшего цикла или switch — break;
293             Переходит к следующей итерации — continue;
295           Ветка engine::want_output
298             Вызывает core_.pending_write_.expires_at(core_.neg_infin())
302           Ветка default
305             Вызывает op_.call_handler(handler_, core_.engine_.map_error_code(ec_), ec_ ? 0 : bytes_transferred_)
310             Завершает вызов без значения
148     Условие продолжения — (!ec_)
315     Вызывает op_.call_handler(handler_, core_.engine_.map_error_code(ec_), 0)
```

<a id="sym-2079444"></a>

## asio::ssl::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/io.hpp, строка 331 · function

```
bool asio::ssl::detail::asio_handler_is_continuation(io_op<Stream,Operation,Handler> * this_handler)
```

AST · строки 331–336

```
334 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation(this_handler->handler_)
```

<a id="sym-2079445"></a>

## asio::ssl::detail::async_io

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/io.hpp, строка 339 · function

```
void asio::ssl::detail::async_io(Stream & next_layer,stream_core & core,const Operation & op,Handler & handler)
```

AST · строки 339–345

```
342 Вызывает io_op<Stream, Operation, Handler>( next_layer, core, op, handler)( asio::error_code(), 0, 1)
```

<a id="sym-2079446"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/io.hpp, строка 358 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const ssl::detail::io_op<Stream,Operation,Handler> & h)
```

AST · строки 358–362

```
361 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2079447"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/io.hpp, строка 364 · function

```
auto asio::associator::get(const ssl::detail::io_op<Stream,Operation,Handler> & h,const DefaultCandidate & c)
```

AST · строки 364–369

```
368 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2079448"></a>

## asio::ssl::detail::openssl_init_base::instance

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/openssl_init.hpp, строка 42 · prototype

```
ASIO_DECL asio::detail::shared_ptr<do_init> asio::ssl::detail::openssl_init_base::instance()
```

Комментарий исходника

```
Helper function to manage a do_init singleton. The static instance of the
openssl_init object ensures that this function is always called before
main, and therefore before any other threads can get started. The do_init
instance must be static in this function to ensure that it gets
initialised before any other global objects try to use it.
```

<a id="sym-2079449"></a>

## asio::ssl::detail::openssl_init_base::STACK_OF

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/openssl_init.hpp, строка 48 · prototype

```
ASIO_DECL asio::ssl::detail::openssl_init_base::STACK_OF(SSL_COMP)
```

[Одноимённые определения макроса](macros.md#macro-1830)

Комментарий исходника

```
Get an empty stack of compression methods, to be used when disabling
compression.
```

<a id="sym-2079450"></a>

## asio::ssl::detail::openssl_init::openssl_init

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/openssl_init.hpp, строка 58 · function

```
asio::ssl::detail::openssl_init::openssl_init()
```

AST · строки 58–66

```
59 Инициализирует — : ref_(instance())
61 Объявляет — using namespace std;
64 Объявляет — openssl_init* tmp = &instance_;
65 Вызывает memmove(&tmp, &tmp, sizeof(openssl_init*))
```

<a id="sym-2079451"></a>

## asio::ssl::detail::openssl_init::~openssl_init

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/openssl_init.hpp, строка 69 · function

```
asio::ssl::detail::openssl_init::~openssl_init()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-2079452"></a>

## asio::ssl::detail::password_callback_base::~password_callback_base

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/password_callback.hpp, строка 33 · function

```
asio::ssl::detail::password_callback_base::~password_callback_base()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-2079453"></a>

## asio::ssl::detail::password_callback_base::call

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/password_callback.hpp, строка 37 · prototype

```
std::string asio::ssl::detail::password_callback_base::call(std::size_t size,context_base::password_purpose purpose)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2079454"></a>

## asio::ssl::detail::password_callback::password_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/password_callback.hpp, строка 45 · function

```
asio::ssl::detail::password_callback::password_callback(PasswordCallback callback)
```

AST · строки 45–48

```
46 Инициализирует — : callback_(callback)
47 Пустое тело функции.
```

<a id="sym-2079455"></a>

## asio::ssl::detail::password_callback::call

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/password_callback.hpp, строка 50 · function

```
std::string asio::ssl::detail::password_callback::call(std::size_t size,context_base::password_purpose purpose)
```

Возвращает результат callback_ с аргументами size, purpose. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–54

```
53 Возвращает callback_(size, purpose)
```

<a id="sym-2079456"></a>

## asio::ssl::detail::read_op::tracking_name

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/read_op.hpp, строка 33 · function

```
const char * asio::ssl::detail::read_op::tracking_name()
```

AST · строки 33–36

```
35 Возвращает "ssl::stream<>::async_read_some"
```

<a id="sym-2079457"></a>

## asio::ssl::detail::read_op::read_op

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/read_op.hpp, строка 38 · function

```
asio::ssl::detail::read_op::read_op(const MutableBufferSequence & buffers)
```

AST · строки 38–41

```
39 Инициализирует — : buffers_(buffers)
40 Пустое тело функции.
```

<a id="sym-2079458"></a>

## asio::ssl::detail::read_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/read_op.hpp, строка 43 · function

```
engine::want asio::ssl::detail::read_op::operator ()(engine & eng,asio::error_code & ec,std::size_t & bytes_transferred) const
```

AST · строки 43–52

```
47 Объявляет — asio::mutable_buffer buffer = asio::detail::buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::first(buffers_);
51 Возвращает eng.read(buffer, ec, bytes_transferred)
```

<a id="sym-2079459"></a>

## asio::ssl::detail::read_op::call_handler

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/read_op.hpp, строка 55 · function

```
void asio::ssl::detail::read_op::call_handler(Handler & handler,const asio::error_code & ec,const std::size_t & bytes_transferred) const
```

AST · строки 55–60

```
59 Вызывает static_cast<Handler&&>(handler)(ec, bytes_transferred)
```

<a id="sym-2079460"></a>

## asio::ssl::detail::shutdown_op::tracking_name

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/shutdown_op.hpp, строка 31 · function

```
const char * asio::ssl::detail::shutdown_op::tracking_name()
```

AST · строки 31–34

```
33 Возвращает "ssl::stream<>::async_shutdown"
```

<a id="sym-2079461"></a>

## asio::ssl::detail::shutdown_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/shutdown_op.hpp, строка 36 · function

```
engine::want asio::ssl::detail::shutdown_op::operator ()(engine & eng,asio::error_code & ec,std::size_t & bytes_transferred) const
```

AST · строки 36–42

```
40 Записывает в bytes_transferred значение 0
41 Возвращает eng.shutdown(ec)
```

<a id="sym-2079462"></a>

## asio::ssl::detail::shutdown_op::call_handler

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/shutdown_op.hpp, строка 45 · function

```
void asio::ssl::detail::shutdown_op::call_handler(Handler & handler,const asio::error_code & ec,const std::size_t &) const
```

AST · строки 45–60

```
49 Если (ec == asio::error::eof)
54   Вызывает static_cast<Handler&&>(handler)(asio::error_code())
56 Иначе
58   Вызывает static_cast<Handler&&>(handler)(ec)
```

<a id="sym-2079463"></a>

## asio::ssl::detail::stream_core::stream_core

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/stream_core.hpp, строка 41 · function

```
asio::ssl::detail::stream_core::stream_core(SSL_CTX * context,const Executor & ex)
```

AST · строки 41–52

```
42 Инициализирует — : engine_(context), pending_read_(ex), pending_write_(ex), output_buffer_space_(max_tls_record_size), output_buffer_(asio::buffer(output_buffer_space_)), input_buffer_space_(max_tls_record_size), input_buffer_(asio::buffer(input_buffer_space_))
50 Вызывает pending_read_.expires_at(neg_infin())
51 Вызывает pending_write_.expires_at(neg_infin())
```

<a id="sym-2079464"></a>

## asio::ssl::detail::stream_core::stream_core

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/stream_core.hpp, строка 55 · function

```
asio::ssl::detail::stream_core::stream_core(SSL * ssl_impl,const Executor & ex)
```

AST · строки 55–66

```
56 Инициализирует — : engine_(ssl_impl), pending_read_(ex), pending_write_(ex), output_buffer_space_(max_tls_record_size), output_buffer_(asio::buffer(output_buffer_space_)), input_buffer_space_(max_tls_record_size), input_buffer_(asio::buffer(input_buffer_space_))
64 Вызывает pending_read_.expires_at(neg_infin())
65 Вызывает pending_write_.expires_at(neg_infin())
```

<a id="sym-2079465"></a>

## asio::ssl::detail::stream_core::stream_core

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/stream_core.hpp, строка 68 · function

```
asio::ssl::detail::stream_core::stream_core(stream_core && other)
```

Границы Ctags · строки 68–98

```
95 Записывает в other.output_buffer_ значение asio::mutable_buffer(0, 0)
96 Записывает в other.input_buffer_ значение asio::mutable_buffer(0, 0)
97 Записывает в other.input_ значение asio::const_buffer(0, 0)
```

<a id="sym-2079466"></a>

## asio::ssl::detail::stream_core::~stream_core

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/stream_core.hpp, строка 100 · function

```
asio::ssl::detail::stream_core::~stream_core()
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-2079467"></a>

## asio::ssl::detail::stream_core::operator =

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/stream_core.hpp, строка 104 · function

```
stream_core & asio::ssl::detail::stream_core::operator =(stream_core && other)
```

Границы Ctags · строки 104–138

```
106 Если (this != &other)
108   Записывает в engine_ значение static_cast<engine&&>(other.engine_)
109   Ветка препроцессора — #if defined(ASIO_HAS_BOOST_DATE_TIME)
110     Записывает в pending_read_ значение static_cast<asio::deadline_timer&&>( other.pending_read_)
113     Записывает в pending_write_ значение static_cast<asio::deadline_timer&&>( other.pending_write_)
116     Ветка препроцессора — #else // defined(ASIO_HAS_BOOST_DATE_TIME)
117       Записывает в pending_read_ значение static_cast<asio::steady_timer&&>( other.pending_read_)
120       Записывает в pending_write_ значение static_cast<asio::steady_timer&&>( other.pending_write_)
124   Записывает в output_buffer_space_ значение static_cast<std::vector<unsigned char>&&>( other.output_buffer_space_)
127   Записывает в output_buffer_ значение other.output_buffer_
128   Записывает в input_buffer_space_ значение static_cast<std::vector<unsigned char>&&>( other.input_buffer_space_)
131   Записывает в input_buffer_ значение other.input_buffer_
132   Записывает в input_ значение other.input_
133   Записывает в other.output_buffer_ значение asio::mutable_buffer(0, 0)
134   Записывает в other.input_buffer_ значение asio::mutable_buffer(0, 0)
135   Записывает в other.input_ значение asio::const_buffer(0, 0)
137 Возвращает *this
```

<a id="sym-2079468"></a>

## asio::ssl::detail::stream_core::neg_infin

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/stream_core.hpp, строка 151 · function

```
asio::deadline_timer::time_type asio::ssl::detail::stream_core::neg_infin()
```

AST · строки 151–154

```
153 Возвращает boost::posix_time::neg_infin
```

<a id="sym-2079469"></a>

## asio::ssl::detail::stream_core::pos_infin

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/stream_core.hpp, строка 157 · function

```
asio::deadline_timer::time_type asio::ssl::detail::stream_core::pos_infin()
```

AST · строки 157–160

```
159 Возвращает boost::posix_time::pos_infin
```

<a id="sym-2079470"></a>

## asio::ssl::detail::stream_core::expiry

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/stream_core.hpp, строка 163 · function

```
asio::deadline_timer::time_type asio::ssl::detail::stream_core::expiry(const asio::deadline_timer & timer)
```

Возвращает результат timer.expires_at без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–167

```
166 Возвращает timer.expires_at()
```

<a id="sym-2079471"></a>

## asio::ssl::detail::stream_core::neg_infin

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/stream_core.hpp, строка 176 · function

```
asio::steady_timer::time_point asio::ssl::detail::stream_core::neg_infin()
```

AST · строки 176–179

```
178 Возвращает (asio::steady_timer::time_point::min)()
```

<a id="sym-2079472"></a>

## asio::ssl::detail::stream_core::pos_infin

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/stream_core.hpp, строка 182 · function

```
asio::steady_timer::time_point asio::ssl::detail::stream_core::pos_infin()
```

AST · строки 182–185

```
184 Возвращает (asio::steady_timer::time_point::max)()
```

<a id="sym-2079473"></a>

## asio::ssl::detail::stream_core::expiry

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/stream_core.hpp, строка 188 · function

```
asio::steady_timer::time_point asio::ssl::detail::stream_core::expiry(const asio::steady_timer & timer)
```

Возвращает результат timer.expiry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–192

```
191 Возвращает timer.expiry()
```

<a id="sym-2079474"></a>

## asio::ssl::detail::verify_callback_base::~verify_callback_base

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/verify_callback.hpp, строка 31 · function

```
asio::ssl::detail::verify_callback_base::~verify_callback_base()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-2079475"></a>

## asio::ssl::detail::verify_callback_base::call

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/verify_callback.hpp, строка 35 · prototype

```
bool asio::ssl::detail::verify_callback_base::call(bool preverified,verify_context & ctx)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2079476"></a>

## asio::ssl::detail::verify_callback::verify_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/verify_callback.hpp, строка 42 · function

```
asio::ssl::detail::verify_callback::verify_callback(VerifyCallback callback)
```

AST · строки 42–45

```
43 Инициализирует — : callback_(callback)
44 Пустое тело функции.
```

<a id="sym-2079477"></a>

## asio::ssl::detail::verify_callback::call

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/verify_callback.hpp, строка 47 · function

```
bool asio::ssl::detail::verify_callback::call(bool preverified,verify_context & ctx)
```

Возвращает результат callback_ с аргументами preverified, ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает callback_(preverified, ctx)
```

<a id="sym-2079478"></a>

## asio::ssl::detail::write_op::tracking_name

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/write_op.hpp, строка 33 · function

```
const char * asio::ssl::detail::write_op::tracking_name()
```

AST · строки 33–36

```
35 Возвращает "ssl::stream<>::async_write_some"
```

<a id="sym-2079479"></a>

## asio::ssl::detail::write_op::write_op

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/write_op.hpp, строка 38 · function

```
asio::ssl::detail::write_op::write_op(const ConstBufferSequence & buffers)
```

AST · строки 38–41

```
39 Инициализирует — : buffers_(buffers)
40 Пустое тело функции.
```

<a id="sym-2079480"></a>

## asio::ssl::detail::write_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/write_op.hpp, строка 43 · function

```
engine::want asio::ssl::detail::write_op::operator ()(engine & eng,asio::error_code & ec,std::size_t & bytes_transferred) const
```

AST · строки 43–56

```
47 Объявляет — unsigned char storage[ asio::detail::buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::linearisation_storage_size];
51 Объявляет — asio::const_buffer buffer = asio::detail::buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::linearise(buffers_, asio::buffer(storage));
55 Возвращает eng.write(buffer, ec, bytes_transferred)
```

<a id="sym-2079481"></a>

## asio::ssl::detail::write_op::call_handler

Source/ThirdParty/asio/1.30.2/asio/ssl/detail/write_op.hpp, строка 59 · function

```
void asio::ssl::detail::write_op::call_handler(Handler & handler,const asio::error_code & ec,const std::size_t & bytes_transferred) const
```

AST · строки 59–64

```
63 Вызывает static_cast<Handler&&>(handler)(ec, bytes_transferred)
```

<a id="sym-2079482"></a>

## asio::error::get_ssl_category

Source/ThirdParty/asio/1.30.2/asio/ssl/error.hpp, строка 33 · prototype

```
ASIO_DECL const asio::error_category & asio::error::get_ssl_category()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 81](symbols-2080.md#sym-2079549)

<a id="sym-2079483"></a>

## asio::ssl::error::get_stream_category

Source/ThirdParty/asio/1.30.2/asio/ssl/error.hpp, строка 70 · prototype

```
ASIO_DECL const asio::error_category & asio::ssl::error::get_stream_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-2079484"></a>

## asio::error::make_error_code

Source/ThirdParty/asio/1.30.2/asio/ssl/error.hpp, строка 97 · function

```
asio::error_code asio::error::make_error_code(ssl_errors e)
```

AST · строки 97–101

```
99 Возвращает asio::error_code( static_cast<int>(e), get_ssl_category())
```

<a id="sym-2079485"></a>

## asio::ssl::error::make_error_code

Source/ThirdParty/asio/1.30.2/asio/ssl/error.hpp, строка 107 · function

```
asio::error_code asio::ssl::error::make_error_code(stream_errors e)
```

AST · строки 107–111

```
109 Возвращает asio::error_code( static_cast<int>(e), get_stream_category())
```

<a id="sym-2079486"></a>

## asio::ssl::host_name_verification::host_name_verification

Source/ThirdParty/asio/1.30.2/asio/ssl/host_name_verification.hpp, строка 67 · function

```
asio::ssl::host_name_verification::host_name_verification(const std::string & host)
```

AST · строки 67–70

```
68 Инициализирует — : host_(host)
69 Пустое тело функции.
```

<a id="sym-2079487"></a>

## asio::ssl::host_name_verification::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/host_name_verification.hpp, строка 73 · prototype

```
ASIO_DECL bool asio::ssl::host_name_verification::operator ()(bool preverified,verify_context & ctx) const
```

Комментарий исходника

```
Perform certificate verification.
```

<a id="sym-2079488"></a>

## asio::ssl::context::set_verify_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.hpp, строка 29 · function

```
void asio::ssl::context::set_verify_callback(VerifyCallback callback)
```

AST · строки 29–34

```
31 Объявляет — asio::error_code ec;
32 Вызывает this->set_verify_callback(callback, ec)
33 Вызывает asio::detail::throw_error(ec, "set_verify_callback")
```

<a id="sym-2079489"></a>

## asio::ssl::context::set_verify_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.hpp, строка 37 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::set_verify_callback(VerifyCallback callback,asio::error_code & ec)
```

AST · строки 37–43

```
40 Вызывает do_set_verify_callback( new detail::verify_callback<VerifyCallback>(callback), ec)
42 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079490"></a>

## asio::ssl::context::set_password_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.hpp, строка 46 · function

```
void asio::ssl::context::set_password_callback(PasswordCallback callback)
```

AST · строки 46–51

```
48 Объявляет — asio::error_code ec;
49 Вызывает this->set_password_callback(callback, ec)
50 Вызывает asio::detail::throw_error(ec, "set_password_callback")
```

<a id="sym-2079491"></a>

## asio::ssl::context::set_password_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.hpp, строка 54 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::set_password_callback(PasswordCallback callback,asio::error_code & ec)
```

AST · строки 54–60

```
57 Вызывает do_set_password_callback( new detail::password_callback<PasswordCallback>(callback), ec)
59 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079492"></a>

## asio::ssl::context::bio_cleanup::~bio_cleanup

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 35 · function

```
asio::ssl::context::bio_cleanup::~bio_cleanup()
```

AST · строки 35–35

```
35 Если (p)
35   Вызывает ::BIO_free(p)
```

<a id="sym-2079493"></a>

## asio::ssl::context::x509_cleanup::~x509_cleanup

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 41 · function

```
asio::ssl::context::x509_cleanup::~x509_cleanup()
```

AST · строки 41–41

```
41 Если (p)
41   Вызывает ::X509_free(p)
```

<a id="sym-2079494"></a>

## asio::ssl::context::evp_pkey_cleanup::~evp_pkey_cleanup

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 47 · function

```
asio::ssl::context::evp_pkey_cleanup::~evp_pkey_cleanup()
```

AST · строки 47–47

```
47 Если (p)
47   Вызывает ::EVP_PKEY_free(p)
```

<a id="sym-2079495"></a>

## asio::ssl::context::rsa_cleanup::~rsa_cleanup

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 54 · function

```
asio::ssl::context::rsa_cleanup::~rsa_cleanup()
```

AST · строки 54–54

```
54 Если (p)
54   Вызывает ::RSA_free(p)
```

<a id="sym-2079496"></a>

## asio::ssl::context::dh_cleanup::~dh_cleanup

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 60 · function

```
asio::ssl::context::dh_cleanup::~dh_cleanup()
```

AST · строки 60–60

```
60 Если (p)
60   Вызывает ::DH_free(p)
```

<a id="sym-2079497"></a>

## asio::ssl::context::context

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 64 · function

```
asio::ssl::context::context(context::method m)
```

AST · строки 64–367

```
65 Инициализирует — : handle_(0)
67 Вызывает ::ERR_clear_error()
69 Выбор ветви — switch (m)
72   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10100000L) || defined(OPENSSL_NO_SSL2)
73     Ветка context::sslv2
74     Ветка context::sslv2_client
75     Ветка context::sslv2_server
76       Вызывает asio::detail::throw_error( asio::error::invalid_argument, "context")
78       Выходит из ближайшего цикла или switch — break;
79     Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L) || defined(OPENSSL_NO_SSL2)
80       Ветка context::sslv2
81         Записывает в handle_ значение ::SSL_CTX_new(::SSLv2_method())
82         Выходит из ближайшего цикла или switch — break;
83       Ветка context::sslv2_client
84         Записывает в handle_ значение ::SSL_CTX_new(::SSLv2_client_method())
85         Выходит из ближайшего цикла или switch — break;
86       Ветка context::sslv2_server
87         Записывает в handle_ значение ::SSL_CTX_new(::SSLv2_server_method())
88         Выходит из ближайшего цикла или switch — break;
92   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10100000L) && !defined(LIBRESSL_VERSION_NUMBER)
93     Ветка context::sslv3
94       Записывает в handle_ значение ::SSL_CTX_new(::TLS_method())
95       Если (handle_)
97         Вызывает SSL_CTX_set_min_proto_version(handle_, SSL3_VERSION)
98         Вызывает SSL_CTX_set_max_proto_version(handle_, SSL3_VERSION)
100       Выходит из ближайшего цикла или switch — break;
101     Ветка context::sslv3_client
102       Записывает в handle_ значение ::SSL_CTX_new(::TLS_client_method())
103       Если (handle_)
105         Вызывает SSL_CTX_set_min_proto_version(handle_, SSL3_VERSION)
106         Вызывает SSL_CTX_set_max_proto_version(handle_, SSL3_VERSION)
108       Выходит из ближайшего цикла или switch — break;
109     Ветка context::sslv3_server
110       Записывает в handle_ значение ::SSL_CTX_new(::TLS_server_method())
111       Если (handle_)
113         Вызывает SSL_CTX_set_min_proto_version(handle_, SSL3_VERSION)
114         Вызывает SSL_CTX_set_max_proto_version(handle_, SSL3_VERSION)
116       Выходит из ближайшего цикла или switch — break;
117     Ветка препроцессора — #elif defined(OPENSSL_NO_SSL3)
118       Ветка context::sslv3
119       Ветка context::sslv3_client
120       Ветка context::sslv3_server
121         Вызывает asio::detail::throw_error( asio::error::invalid_argument, "context")
123         Выходит из ближайшего цикла или switch — break;
124       Ветка препроцессора — #else // defined(OPENSSL_NO_SSL3)
125         Ветка context::sslv3
126           Записывает в handle_ значение ::SSL_CTX_new(::SSLv3_method())
127           Выходит из ближайшего цикла или switch — break;
128         Ветка context::sslv3_client
129           Записывает в handle_ значение ::SSL_CTX_new(::SSLv3_client_method())
130           Выходит из ближайшего цикла или switch — break;
131         Ветка context::sslv3_server
132           Записывает в handle_ значение ::SSL_CTX_new(::SSLv3_server_method())
133           Выходит из ближайшего цикла или switch — break;
137   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10100000L) && !defined(LIBRESSL_VERSION_NUMBER)
138     Ветка context::tlsv1
139       Записывает в handle_ значение ::SSL_CTX_new(::TLS_method())
140       Если (handle_)
142         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_VERSION)
143         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_VERSION)
145       Выходит из ближайшего цикла или switch — break;
146     Ветка context::tlsv1_client
147       Записывает в handle_ значение ::SSL_CTX_new(::TLS_client_method())
148       Если (handle_)
150         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_VERSION)
151         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_VERSION)
153       Выходит из ближайшего цикла или switch — break;
154     Ветка context::tlsv1_server
155       Записывает в handle_ значение ::SSL_CTX_new(::TLS_server_method())
156       Если (handle_)
158         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_VERSION)
159         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_VERSION)
161       Выходит из ближайшего цикла или switch — break;
162     Ветка препроцессора — #elif defined(SSL_TXT_TLSV1)
163       Ветка context::tlsv1
164         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_method())
165         Выходит из ближайшего цикла или switch — break;
166       Ветка context::tlsv1_client
167         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_client_method())
168         Выходит из ближайшего цикла или switch — break;
169       Ветка context::tlsv1_server
170         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_server_method())
171         Выходит из ближайшего цикла или switch — break;
172       Ветка препроцессора — #else // defined(SSL_TXT_TLSV1)
173         Ветка context::tlsv1
174         Ветка context::tlsv1_client
175         Ветка context::tlsv1_server
176           Вызывает asio::detail::throw_error( asio::error::invalid_argument, "context")
178           Выходит из ближайшего цикла или switch — break;
182   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10100000L) && !defined(LIBRESSL_VERSION_NUMBER)
183     Ветка context::tlsv11
184       Записывает в handle_ значение ::SSL_CTX_new(::TLS_method())
185       Если (handle_)
187         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_1_VERSION)
188         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_1_VERSION)
190       Выходит из ближайшего цикла или switch — break;
191     Ветка context::tlsv11_client
192       Записывает в handle_ значение ::SSL_CTX_new(::TLS_client_method())
193       Если (handle_)
195         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_1_VERSION)
196         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_1_VERSION)
198       Выходит из ближайшего цикла или switch — break;
199     Ветка context::tlsv11_server
200       Записывает в handle_ значение ::SSL_CTX_new(::TLS_server_method())
201       Если (handle_)
203         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_1_VERSION)
204         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_1_VERSION)
206       Выходит из ближайшего цикла или switch — break;
207     Ветка препроцессора — #elif defined(SSL_TXT_TLSV1_1)
208       Ветка context::tlsv11
209         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_1_method())
210         Выходит из ближайшего цикла или switch — break;
211       Ветка context::tlsv11_client
212         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_1_client_method())
213         Выходит из ближайшего цикла или switch — break;
214       Ветка context::tlsv11_server
215         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_1_server_method())
216         Выходит из ближайшего цикла или switch — break;
217       Ветка препроцессора — #else // defined(SSL_TXT_TLSV1_1)
218         Ветка context::tlsv11
219         Ветка context::tlsv11_client
220         Ветка context::tlsv11_server
221           Вызывает asio::detail::throw_error( asio::error::invalid_argument, "context")
223           Выходит из ближайшего цикла или switch — break;
227   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10100000L) && !defined(LIBRESSL_VERSION_NUMBER)
228     Ветка context::tlsv12
229       Записывает в handle_ значение ::SSL_CTX_new(::TLS_method())
230       Если (handle_)
232         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_2_VERSION)
233         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_2_VERSION)
235       Выходит из ближайшего цикла или switch — break;
236     Ветка context::tlsv12_client
237       Записывает в handle_ значение ::SSL_CTX_new(::TLS_client_method())
238       Если (handle_)
240         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_2_VERSION)
241         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_2_VERSION)
243       Выходит из ближайшего цикла или switch — break;
244     Ветка context::tlsv12_server
245       Записывает в handle_ значение ::SSL_CTX_new(::TLS_server_method())
246       Если (handle_)
248         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_2_VERSION)
249         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_2_VERSION)
251       Выходит из ближайшего цикла или switch — break;
252     Ветка препроцессора — #elif defined(SSL_TXT_TLSV1_2)
253       Ветка context::tlsv12
254         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_2_method())
255         Выходит из ближайшего цикла или switch — break;
256       Ветка context::tlsv12_client
257         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_2_client_method())
258         Выходит из ближайшего цикла или switch — break;
259       Ветка context::tlsv12_server
260         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_2_server_method())
261         Выходит из ближайшего цикла или switch — break;
262       Ветка препроцессора — #else // defined(SSL_TXT_TLSV1_2)
263         Ветка context::tlsv12
264         Ветка context::tlsv12_client
265         Ветка context::tlsv12_server
266           Вызывает asio::detail::throw_error( asio::error::invalid_argument, "context")
268           Выходит из ближайшего цикла или switch — break;
272   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10101000L) \
274     Ветка context::tlsv13
275       Записывает в handle_ значение ::SSL_CTX_new(::TLS_method())
276       Если (handle_)
278         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_3_VERSION)
279         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_3_VERSION)
281       Выходит из ближайшего цикла или switch — break;
282     Ветка context::tlsv13_client
283       Записывает в handle_ значение ::SSL_CTX_new(::TLS_client_method())
284       Если (handle_)
286         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_3_VERSION)
287         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_3_VERSION)
289       Выходит из ближайшего цикла или switch — break;
290     Ветка context::tlsv13_server
291       Записывает в handle_ значение ::SSL_CTX_new(::TLS_server_method())
292       Если (handle_)
294         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_3_VERSION)
295         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_3_VERSION)
297       Выходит из ближайшего цикла или switch — break;
298     Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10101000L)
300       Ветка context::tlsv13
301       Ветка context::tlsv13_client
302       Ветка context::tlsv13_server
303         Вызывает asio::detail::throw_error( asio::error::invalid_argument, "context")
305         Выходит из ближайшего цикла или switch — break;
310   Ветка context::sslv23
311     Записывает в handle_ значение ::SSL_CTX_new(::SSLv23_method())
312     Выходит из ближайшего цикла или switch — break;
313   Ветка context::sslv23_client
314     Записывает в handle_ значение ::SSL_CTX_new(::SSLv23_client_method())
315     Выходит из ближайшего цикла или switch — break;
316   Ветка context::sslv23_server
317     Записывает в handle_ значение ::SSL_CTX_new(::SSLv23_server_method())
318     Выходит из ближайшего цикла или switch — break;
321   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10100000L) && !defined(LIBRESSL_VERSION_NUMBER)
322     Ветка context::tls
323       Записывает в handle_ значение ::SSL_CTX_new(::TLS_method())
324       Если (handle_)
325         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_VERSION)
326       Выходит из ближайшего цикла или switch — break;
327     Ветка context::tls_client
328       Записывает в handle_ значение ::SSL_CTX_new(::TLS_client_method())
329       Если (handle_)
330         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_VERSION)
331       Выходит из ближайшего цикла или switch — break;
332     Ветка context::tls_server
333       Записывает в handle_ значение ::SSL_CTX_new(::TLS_server_method())
334       Если (handle_)
335         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_VERSION)
336       Выходит из ближайшего цикла или switch — break;
337     Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
338       Ветка context::tls
339         Записывает в handle_ значение ::SSL_CTX_new(::SSLv23_method())
340         Если (handle_)
341           Вызывает SSL_CTX_set_options(handle_, SSL_OP_NO_SSLv2 | SSL_OP_NO_SSLv3)
342         Выходит из ближайшего цикла или switch — break;
343       Ветка context::tls_client
344         Записывает в handle_ значение ::SSL_CTX_new(::SSLv23_client_method())
345         Если (handle_)
346           Вызывает SSL_CTX_set_options(handle_, SSL_OP_NO_SSLv2 | SSL_OP_NO_SSLv3)
347         Выходит из ближайшего цикла или switch — break;
348       Ветка context::tls_server
349         Записывает в handle_ значение ::SSL_CTX_new(::SSLv23_server_method())
350         Если (handle_)
351           Вызывает SSL_CTX_set_options(handle_, SSL_OP_NO_SSLv2 | SSL_OP_NO_SSLv3)
352         Выходит из ближайшего цикла или switch — break;
355   Ветка default
356     Записывает в handle_ значение ::SSL_CTX_new(0)
357     Выходит из ближайшего цикла или switch — break;
360 Если (handle_ == 0)
362   Объявляет — asio::error_code ec = translate_error(::ERR_get_error());
363   Вызывает asio::detail::throw_error(ec, "context")
366 Вызывает set_options(no_compression)
```

<a id="sym-2079498"></a>

## asio::ssl::context::context

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 369 · function

```
asio::ssl::context::context(context::native_handle_type native_handle)
```

AST · строки 369–377

```
370 Инициализирует — : handle_(native_handle)
372 Если (!handle_)
374   Вызывает asio::detail::throw_error( asio::error::invalid_argument, "context")
```

<a id="sym-2079499"></a>

## asio::ssl::context::context

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 379 · function

```
asio::ssl::context::context(context && other)
```

AST · строки 379–383

```
381 Записывает в handle_ значение other.handle_
382 Записывает в other.handle_ значение 0
```

<a id="sym-2079500"></a>

## asio::ssl::context::operator =

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 385 · function

```
context & asio::ssl::context::operator =(context && other)
```

Границы Ctags · строки 385–391

```
387 Объявляет — context tmp(static_cast<context&&>(*this));
388 Записывает в handle_ значение other.handle_
389 Записывает в other.handle_ значение 0
390 Возвращает *this
```

<a id="sym-2079501"></a>

## asio::ssl::context::~context

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 393 · function

```
asio::ssl::context::~context()
```

AST · строки 393–432

```
395 Если (handle_)
397   Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10100000L) \
401     Объявляет — void* cb_userdata = ::SSL_CTX_get_default_passwd_cb_userdata(handle_);
402     Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
403       Объявляет — void* cb_userdata = handle_->default_passwd_callback_userdata;
405   Если (cb_userdata)
407     Объявляет — detail::password_callback_base* callback = static_cast<detail::password_callback_base*>( cb_userdata);
410     Операция — delete callback
411     Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10100000L) \
415       Вызывает ::SSL_CTX_set_default_passwd_cb_userdata(handle_, 0)
416       Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
417         Записывает в handle_->default_passwd_callback_userdata значение 0
421   Если (SSL_CTX_get_app_data(handle_))
423     Объявляет — detail::verify_callback_base* callback = static_cast<detail::verify_callback_base*>( SSL_CTX_get_app_data(handle_));
426     Операция — delete callback
427     Вызывает SSL_CTX_set_app_data(handle_, 0)
430   Вызывает ::SSL_CTX_free(handle_)
```

<a id="sym-2079502"></a>

## asio::ssl::context::native_handle

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 434 · function

```
context::native_handle_type asio::ssl::context::native_handle()
```

AST · строки 434–437

```
436 Возвращает handle_
```

<a id="sym-2079503"></a>

## asio::ssl::context::clear_options

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 439 · function

```
void asio::ssl::context::clear_options(context::options o)
```

AST · строки 439–444

```
441 Объявляет — asio::error_code ec;
442 Вызывает clear_options(o, ec)
443 Вызывает asio::detail::throw_error(ec, "clear_options")
```

<a id="sym-2079504"></a>

## asio::ssl::context::clear_options

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 446 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::clear_options(context::options o,asio::error_code & ec)
```

AST · строки 446–471

```
449 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x009080DFL) \
451   Ветка препроцессора — # if !defined(SSL_OP_NO_COMPRESSION)
452     Если ((o & context::no_compression) != 0)
454       Ветка препроцессора — # if (OPENSSL_VERSION_NUMBER >= 0x00908000L)
455         Записывает в handle_->comp_methods значение SSL_COMP_get_compression_methods()
457       Обновляет o операцией ^= с context::no_compression
461   Вызывает ::SSL_CTX_clear_options(handle_, o)
463   Записывает в ec значение asio::error_code()
464   Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x009080DFL)
466     Операция — (void)o
467     Записывает в ec значение asio::error::operation_not_supported
470 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079505"></a>

## asio::ssl::context::set_options

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 473 · function

```
void asio::ssl::context::set_options(context::options o)
```

AST · строки 473–478

```
475 Объявляет — asio::error_code ec;
476 Вызывает set_options(o, ec)
477 Вызывает asio::detail::throw_error(ec, "set_options")
```

<a id="sym-2079506"></a>

## asio::ssl::context::set_options

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 480 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::set_options(context::options o,asio::error_code & ec)
```

AST · строки 480–498

```
483 Ветка препроцессора — #if !defined(SSL_OP_NO_COMPRESSION)
484   Если ((o & context::no_compression) != 0)
486     Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x00908000L)
487       Записывает в handle_->comp_methods значение asio::ssl::detail::openssl_init<>::get_null_compression_methods()
490     Обновляет o операцией ^= с context::no_compression
494 Вызывает ::SSL_CTX_set_options(handle_, o)
496 Записывает в ec значение asio::error_code()
497 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079507"></a>

## asio::ssl::context::set_verify_mode

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 500 · function

```
void asio::ssl::context::set_verify_mode(verify_mode v)
```

AST · строки 500–505

```
502 Объявляет — asio::error_code ec;
503 Вызывает set_verify_mode(v, ec)
504 Вызывает asio::detail::throw_error(ec, "set_verify_mode")
```

<a id="sym-2079508"></a>

## asio::ssl::context::set_verify_mode

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 507 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::set_verify_mode(verify_mode v,asio::error_code & ec)
```

AST · строки 507–514

```
510 Вызывает ::SSL_CTX_set_verify(handle_, v, ::SSL_CTX_get_verify_callback(handle_))
512 Записывает в ec значение asio::error_code()
513 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079509"></a>

## asio::ssl::context::set_verify_depth

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 516 · function

```
void asio::ssl::context::set_verify_depth(int depth)
```

AST · строки 516–521

```
518 Объявляет — asio::error_code ec;
519 Вызывает set_verify_depth(depth, ec)
520 Вызывает asio::detail::throw_error(ec, "set_verify_depth")
```

<a id="sym-2079510"></a>

## asio::ssl::context::set_verify_depth

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 523 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::set_verify_depth(int depth,asio::error_code & ec)
```

AST · строки 523–530

```
526 Вызывает ::SSL_CTX_set_verify_depth(handle_, depth)
528 Записывает в ec значение asio::error_code()
529 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079511"></a>

## asio::ssl::context::load_verify_file

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 532 · function

```
void asio::ssl::context::load_verify_file(const std::string & filename)
```

AST · строки 532–537

```
534 Объявляет — asio::error_code ec;
535 Вызывает load_verify_file(filename, ec)
536 Вызывает asio::detail::throw_error(ec, "load_verify_file")
```

<a id="sym-2079512"></a>

## asio::ssl::context::load_verify_file

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 539 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::load_verify_file(const std::string & filename,asio::error_code & ec)
```

AST · строки 539–552

```
542 Вызывает ::ERR_clear_error()
544 Если (::SSL_CTX_load_verify_locations(handle_, filename.c_str(), 0) != 1)
546   Записывает в ec значение translate_error(::ERR_get_error())
547   Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
550 Записывает в ec значение asio::error_code()
551 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079513"></a>

## asio::ssl::context::add_certificate_authority

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 554 · function

```
void asio::ssl::context::add_certificate_authority(const const_buffer & ca)
```

AST · строки 554–559

```
556 Объявляет — asio::error_code ec;
557 Вызывает add_certificate_authority(ca, ec)
558 Вызывает asio::detail::throw_error(ec, "add_certificate_authority")
```

<a id="sym-2079514"></a>

## asio::ssl::context::add_certificate_authority

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 561 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::add_certificate_authority(const const_buffer & ca,asio::error_code & ec)
```

AST · строки 561–596

```
564 Вызывает ::ERR_clear_error()
566 Объявляет — bio_cleanup bio = { make_buffer_bio(ca) };
567 Если (bio.p)
569   Если (X509_STORE* store = ::SSL_CTX_get_cert_store(handle_))
571     Цикл — for (bool added = false;; added = true)
573       Объявляет — x509_cleanup cert = { ::PEM_read_bio_X509(bio.p, 0, 0, 0) };
574       Если (!cert.p)
576         Объявляет — unsigned long err = ::ERR_get_error();
577         Если (added && ERR_GET_LIB(err) == ERR_LIB_PEM && ERR_GET_REASON(err) == PEM_R_NO_START_LINE)
579           Выходит из ближайшего цикла или switch — break;
581         Записывает в ec значение translate_error(err)
582         Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
585       Если (::X509_STORE_add_cert(store, cert.p) != 1)
587         Записывает в ec значение translate_error(::ERR_get_error())
588         Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
594 Записывает в ec значение asio::error_code()
595 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079515"></a>

## asio::ssl::context::set_default_verify_paths

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 598 · function

```
void asio::ssl::context::set_default_verify_paths()
```

AST · строки 598–603

```
600 Объявляет — asio::error_code ec;
601 Вызывает set_default_verify_paths(ec)
602 Вызывает asio::detail::throw_error(ec, "set_default_verify_paths")
```

<a id="sym-2079516"></a>

## asio::ssl::context::set_default_verify_paths

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 605 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::set_default_verify_paths(asio::error_code & ec)
```

AST · строки 605–618

```
608 Вызывает ::ERR_clear_error()
610 Если (::SSL_CTX_set_default_verify_paths(handle_) != 1)
612   Записывает в ec значение translate_error(::ERR_get_error())
613   Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
616 Записывает в ec значение asio::error_code()
617 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079517"></a>

## asio::ssl::context::add_verify_path

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 620 · function

```
void asio::ssl::context::add_verify_path(const std::string & path)
```

AST · строки 620–625

```
622 Объявляет — asio::error_code ec;
623 Вызывает add_verify_path(path, ec)
624 Вызывает asio::detail::throw_error(ec, "add_verify_path")
```

<a id="sym-2079518"></a>

## asio::ssl::context::add_verify_path

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 627 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::add_verify_path(const std::string & path,asio::error_code & ec)
```

AST · строки 627–640

```
630 Вызывает ::ERR_clear_error()
632 Если (::SSL_CTX_load_verify_locations(handle_, 0, path.c_str()) != 1)
634   Записывает в ec значение translate_error(::ERR_get_error())
635   Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
638 Записывает в ec значение asio::error_code()
639 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079519"></a>

## asio::ssl::context::use_certificate

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 642 · function

```
void asio::ssl::context::use_certificate(const const_buffer & certificate,file_format format)
```

AST · строки 642–648

```
645 Объявляет — asio::error_code ec;
646 Вызывает use_certificate(certificate, format, ec)
647 Вызывает asio::detail::throw_error(ec, "use_certificate")
```

<a id="sym-2079520"></a>

## asio::ssl::context::use_certificate

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 650 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::use_certificate(const const_buffer & certificate,file_format format,asio::error_code & ec)
```

AST · строки 650–690

```
654 Вызывает ::ERR_clear_error()
656 Если (format == context_base::asn1)
658   Если (::SSL_CTX_use_certificate_ASN1(handle_, static_cast<int>(certificate.size()), static_cast<const unsigned char*>(certificate.data())) == 1)
662     Записывает в ec значение asio::error_code()
663     Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
666 Иначе
666   Если (format == context_base::pem)
668     Объявляет — bio_cleanup bio = { make_buffer_bio(certificate) };
669     Если (bio.p)
671       Объявляет — x509_cleanup cert = { ::PEM_read_bio_X509(bio.p, 0, 0, 0) };
672       Если (cert.p)
674         Если (::SSL_CTX_use_certificate(handle_, cert.p) == 1)
676           Записывает в ec значение asio::error_code()
677           Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
682   Иначе
684     Записывает в ec значение asio::error::invalid_argument
685     Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
688 Записывает в ec значение translate_error(::ERR_get_error())
689 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079521"></a>

## asio::ssl::context::use_certificate_file

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 692 · function

```
void asio::ssl::context::use_certificate_file(const std::string & filename,file_format format)
```

AST · строки 692–698

```
695 Объявляет — asio::error_code ec;
696 Вызывает use_certificate_file(filename, format, ec)
697 Вызывает asio::detail::throw_error(ec, "use_certificate_file")
```

<a id="sym-2079522"></a>

## asio::ssl::context::use_certificate_file

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 700 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::use_certificate_file(const std::string & filename,file_format format,asio::error_code & ec)
```

AST · строки 700–730

```
704 Объявляет — int file_type;
705 Выбор ветви — switch (format)
707   Ветка context_base::asn1
708     Записывает в file_type значение SSL_FILETYPE_ASN1
709     Выходит из ближайшего цикла или switch — break;
710   Ветка context_base::pem
711     Записывает в file_type значение SSL_FILETYPE_PEM
712     Выходит из ближайшего цикла или switch — break;
713   Ветка default
715     Записывает в ec значение asio::error::invalid_argument
716     Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
720 Вызывает ::ERR_clear_error()
722 Если (::SSL_CTX_use_certificate_file(handle_, filename.c_str(), file_type) != 1)
724   Записывает в ec значение translate_error(::ERR_get_error())
725   Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
728 Записывает в ec значение asio::error_code()
729 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079523"></a>

## asio::ssl::context::use_certificate_chain

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 732 · function

```
void asio::ssl::context::use_certificate_chain(const const_buffer & chain)
```

AST · строки 732–737

```
734 Объявляет — asio::error_code ec;
735 Вызывает use_certificate_chain(chain, ec)
736 Вызывает asio::detail::throw_error(ec, "use_certificate_chain")
```

<a id="sym-2079524"></a>

## asio::ssl::context::use_certificate_chain

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 739 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::use_certificate_chain(const const_buffer & chain,asio::error_code & ec)
```

AST · строки 739–810

```
742 Вызывает ::ERR_clear_error()
744 Объявляет — bio_cleanup bio = { make_buffer_bio(chain) };
745 Если (bio.p)
747   Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10100000L) \
751     Объявляет — pem_password_cb* callback = ::SSL_CTX_get_default_passwd_cb(handle_);
752     Объявляет — void* cb_userdata = ::SSL_CTX_get_default_passwd_cb_userdata(handle_);
753     Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
754       Объявляет — pem_password_cb* callback = handle_->default_passwd_callback;
755       Объявляет — void* cb_userdata = handle_->default_passwd_callback_userdata;
757   Объявляет — x509_cleanup cert = { ::PEM_read_bio_X509_AUX(bio.p, 0, callback, cb_userdata) };
761   Если (!cert.p)
763     Записывает в ec значение translate_error(ERR_R_PEM_LIB)
764     Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
767   Объявляет — int result = ::SSL_CTX_use_certificate(handle_, cert.p);
768   Если (result == 0 || ::ERR_peek_error() != 0)
770     Записывает в ec значение translate_error(::ERR_get_error())
771     Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
774   Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10002000L) \
778     Вызывает ::SSL_CTX_clear_chain_certs(handle_)
779     Ветка препроцессора — #else
780       Если (handle_->extra_certs)
782         Вызывает ::sk_X509_pop_free(handle_->extra_certs, X509_free)
783         Записывает в handle_->extra_certs значение 0
787   Цикл с условием — while (X509* cacert = ::PEM_read_bio_X509(bio.p, 0, callback, cb_userdata))
791     Если (!::SSL_CTX_add_extra_chain_cert(handle_, cacert))
793       Записывает в ec значение translate_error(::ERR_get_error())
794       Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
798   Записывает в result значение ::ERR_peek_last_error()
799   Если ((ERR_GET_LIB(result) == ERR_LIB_PEM) && (ERR_GET_REASON(result) == PEM_R_NO_START_LINE))
802     Вызывает ::ERR_clear_error()
803     Записывает в ec значение asio::error_code()
804     Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
808 Записывает в ec значение translate_error(::ERR_get_error())
809 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079525"></a>

## asio::ssl::context::use_certificate_chain_file

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 812 · function

```
void asio::ssl::context::use_certificate_chain_file(const std::string & filename)
```

AST · строки 812–817

```
814 Объявляет — asio::error_code ec;
815 Вызывает use_certificate_chain_file(filename, ec)
816 Вызывает asio::detail::throw_error(ec, "use_certificate_chain_file")
```

<a id="sym-2079526"></a>

## asio::ssl::context::use_certificate_chain_file

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 819 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::use_certificate_chain_file(const std::string & filename,asio::error_code & ec)
```

AST · строки 819–832

```
822 Вызывает ::ERR_clear_error()
824 Если (::SSL_CTX_use_certificate_chain_file(handle_, filename.c_str()) != 1)
826   Записывает в ec значение translate_error(::ERR_get_error())
827   Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
830 Записывает в ec значение asio::error_code()
831 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079527"></a>

## asio::ssl::context::use_private_key

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 834 · function

```
void asio::ssl::context::use_private_key(const const_buffer & private_key,context::file_format format)
```

AST · строки 834–840

```
837 Объявляет — asio::error_code ec;
838 Вызывает use_private_key(private_key, format, ec)
839 Вызывает asio::detail::throw_error(ec, "use_private_key")
```

<a id="sym-2079528"></a>

## asio::ssl::context::use_private_key

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 842 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::use_private_key(const const_buffer & private_key,context::file_format format,asio::error_code & ec)
```

AST · строки 842–892

```
846 Вызывает ::ERR_clear_error()
848 Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10100000L) \
852   Объявляет — pem_password_cb* callback = ::SSL_CTX_get_default_passwd_cb(handle_);
853   Объявляет — void* cb_userdata = ::SSL_CTX_get_default_passwd_cb_userdata(handle_);
854   Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
855     Объявляет — pem_password_cb* callback = handle_->default_passwd_callback;
856     Объявляет — void* cb_userdata = handle_->default_passwd_callback_userdata;
859 Объявляет — bio_cleanup bio = { make_buffer_bio(private_key) };
860 Если (bio.p)
862   Объявляет — evp_pkey_cleanup evp_private_key = { 0 };
863   Выбор ветви — switch (format)
865     Ветка context_base::asn1
866       Записывает в evp_private_key.p значение ::d2i_PrivateKey_bio(bio.p, 0)
867       Выходит из ближайшего цикла или switch — break;
868     Ветка context_base::pem
869       Записывает в evp_private_key.p значение ::PEM_read_bio_PrivateKey( bio.p, 0, callback, cb_userdata)
872       Выходит из ближайшего цикла или switch — break;
873     Ветка default
875       Записывает в ec значение asio::error::invalid_argument
876       Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
880   Если (evp_private_key.p)
882     Если (::SSL_CTX_use_PrivateKey(handle_, evp_private_key.p) == 1)
884       Записывает в ec значение asio::error_code()
885       Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
890 Записывает в ec значение translate_error(::ERR_get_error())
891 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079529"></a>

## asio::ssl::context::use_private_key_file

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 894 · function

```
void asio::ssl::context::use_private_key_file(const std::string & filename,context::file_format format)
```

AST · строки 894–900

```
897 Объявляет — asio::error_code ec;
898 Вызывает use_private_key_file(filename, format, ec)
899 Вызывает asio::detail::throw_error(ec, "use_private_key_file")
```

<a id="sym-2079530"></a>

## asio::ssl::context::use_rsa_private_key

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 902 · function

```
void asio::ssl::context::use_rsa_private_key(const const_buffer & private_key,context::file_format format)
```

AST · строки 902–908

```
905 Объявляет — asio::error_code ec;
906 Вызывает use_rsa_private_key(private_key, format, ec)
907 Вызывает asio::detail::throw_error(ec, "use_rsa_private_key")
```

<a id="sym-2079531"></a>

## asio::ssl::context::use_rsa_private_key

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 910 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::use_rsa_private_key(const const_buffer & private_key,context::file_format format,asio::error_code & ec)
```

AST · строки 910–996

```
914 Вызывает ::ERR_clear_error()
916 Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10100000L) \
920   Объявляет — pem_password_cb* callback = ::SSL_CTX_get_default_passwd_cb(handle_);
921   Объявляет — void* cb_userdata = ::SSL_CTX_get_default_passwd_cb_userdata(handle_);
922   Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
923     Объявляет — pem_password_cb* callback = handle_->default_passwd_callback;
924     Объявляет — void* cb_userdata = handle_->default_passwd_callback_userdata;
927 Объявляет — bio_cleanup bio = { make_buffer_bio(private_key) };
928 Если (bio.p)
930   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x30000000L)
931     Объявляет — evp_pkey_cleanup evp_private_key = { 0 };
932     Выбор ветви — switch (format)
934       Ветка context_base::asn1
935         Записывает в evp_private_key.p значение ::d2i_PrivateKey_bio(bio.p, 0)
936         Выходит из ближайшего цикла или switch — break;
937       Ветка context_base::pem
938         Записывает в evp_private_key.p значение ::PEM_read_bio_PrivateKey( bio.p, 0, callback, cb_userdata)
941         Выходит из ближайшего цикла или switch — break;
942       Ветка default
944         Записывает в ec значение asio::error::invalid_argument
945         Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
949     Если (evp_private_key.p)
951       Если (::EVP_PKEY_is_a(evp_private_key.p, "RSA") == 0)
953         Записывает в ec значение translate_error( ERR_PACK(ERR_LIB_EVP, 0, EVP_R_EXPECTING_AN_RSA_KEY))
955         Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
958       Если (::SSL_CTX_use_PrivateKey(handle_, evp_private_key.p) == 1)
960         Записывает в ec значение asio::error_code()
961         Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
964     Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x30000000L)
965       Объявляет — rsa_cleanup rsa_private_key = { 0 };
966       Выбор ветви — switch (format)
968         Ветка context_base::asn1
969           Записывает в rsa_private_key.p значение ::d2i_RSAPrivateKey_bio(bio.p, 0)
970           Выходит из ближайшего цикла или switch — break;
971         Ветка context_base::pem
972           Записывает в rsa_private_key.p значение ::PEM_read_bio_RSAPrivateKey( bio.p, 0, callback, cb_userdata)
975           Выходит из ближайшего цикла или switch — break;
976         Ветка default
978           Записывает в ec значение asio::error::invalid_argument
979           Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
983       Если (rsa_private_key.p)
985         Если (::SSL_CTX_use_RSAPrivateKey(handle_, rsa_private_key.p) == 1)
987           Записывает в ec значение asio::error_code()
988           Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
994 Записывает в ec значение translate_error(::ERR_get_error())
995 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079532"></a>

## asio::ssl::context::use_private_key_file

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 998 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::use_private_key_file(const std::string & filename,context::file_format format,asio::error_code & ec)
```

AST · строки 998–1028

```
1002 Объявляет — int file_type;
1003 Выбор ветви — switch (format)
1005   Ветка context_base::asn1
1006     Записывает в file_type значение SSL_FILETYPE_ASN1
1007     Выходит из ближайшего цикла или switch — break;
1008   Ветка context_base::pem
1009     Записывает в file_type значение SSL_FILETYPE_PEM
1010     Выходит из ближайшего цикла или switch — break;
1011   Ветка default
1013     Записывает в ec значение asio::error::invalid_argument
1014     Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
1018 Вызывает ::ERR_clear_error()
1020 Если (::SSL_CTX_use_PrivateKey_file(handle_, filename.c_str(), file_type) != 1)
1022   Записывает в ec значение translate_error(::ERR_get_error())
1023   Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
1026 Записывает в ec значение asio::error_code()
1027 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079533"></a>

## asio::ssl::context::use_rsa_private_key_file

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 1030 · function

```
void asio::ssl::context::use_rsa_private_key_file(const std::string & filename,context::file_format format)
```

AST · строки 1030–1036

```
1033 Объявляет — asio::error_code ec;
1034 Вызывает use_rsa_private_key_file(filename, format, ec)
1035 Вызывает asio::detail::throw_error(ec, "use_rsa_private_key_file")
```

<a id="sym-2079534"></a>

## asio::ssl::context::use_rsa_private_key_file

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 1038 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::use_rsa_private_key_file(const std::string & filename,context::file_format format,asio::error_code & ec)
```

AST · строки 1038–1117

```
1042 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x30000000L)
1043   Вызывает ::ERR_clear_error()
1045   Объявляет — pem_password_cb* callback = ::SSL_CTX_get_default_passwd_cb(handle_);
1046   Объявляет — void* cb_userdata = ::SSL_CTX_get_default_passwd_cb_userdata(handle_);
1048   Объявляет — bio_cleanup bio = { ::BIO_new_file(filename.c_str(), "r") };
1049   Если (bio.p)
1051     Объявляет — evp_pkey_cleanup evp_private_key = { 0 };
1052     Выбор ветви — switch (format)
1054       Ветка context_base::asn1
1055         Записывает в evp_private_key.p значение ::d2i_PrivateKey_bio(bio.p, 0)
1056         Выходит из ближайшего цикла или switch — break;
1057       Ветка context_base::pem
1058         Записывает в evp_private_key.p значение ::PEM_read_bio_PrivateKey( bio.p, 0, callback, cb_userdata)
1061         Выходит из ближайшего цикла или switch — break;
1062       Ветка default
1064         Записывает в ec значение asio::error::invalid_argument
1065         Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
1069     Если (evp_private_key.p)
1071       Если (::EVP_PKEY_is_a(evp_private_key.p, "RSA") == 0)
1073         Записывает в ec значение translate_error( ERR_PACK(ERR_LIB_EVP, 0, EVP_R_EXPECTING_AN_RSA_KEY))
1075         Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
1078       Если (::SSL_CTX_use_PrivateKey(handle_, evp_private_key.p) == 1)
1080         Записывает в ec значение asio::error_code()
1081         Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
1086   Записывает в ec значение translate_error(::ERR_get_error())
1087   Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
1088   Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x30000000L)
1089     Объявляет — int file_type;
1090     Выбор ветви — switch (format)
1092       Ветка context_base::asn1
1093         Записывает в file_type значение SSL_FILETYPE_ASN1
1094         Выходит из ближайшего цикла или switch — break;
1095       Ветка context_base::pem
1096         Записывает в file_type значение SSL_FILETYPE_PEM
1097         Выходит из ближайшего цикла или switch — break;
1098       Ветка default
1100         Записывает в ec значение asio::error::invalid_argument
1101         Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
1105     Вызывает ::ERR_clear_error()
1107     Если (::SSL_CTX_use_RSAPrivateKey_file( handle_, filename.c_str(), file_type) != 1)
1110       Записывает в ec значение translate_error(::ERR_get_error())
1111       Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
1114     Записывает в ec значение asio::error_code()
1115     Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079535"></a>

## asio::ssl::context::use_tmp_dh

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 1119 · function

```
void asio::ssl::context::use_tmp_dh(const const_buffer & dh)
```

AST · строки 1119–1124

```
1121 Объявляет — asio::error_code ec;
1122 Вызывает use_tmp_dh(dh, ec)
1123 Вызывает asio::detail::throw_error(ec, "use_tmp_dh")
```

<a id="sym-2079536"></a>

## asio::ssl::context::use_tmp_dh

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 1126 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::use_tmp_dh(const const_buffer & dh,asio::error_code & ec)
```

AST · строки 1126–1139

```
1129 Вызывает ::ERR_clear_error()
1131 Объявляет — bio_cleanup bio = { make_buffer_bio(dh) };
1132 Если (bio.p)
1134   Возвращает do_use_tmp_dh(bio.p, ec)
1137 Записывает в ec значение translate_error(::ERR_get_error())
1138 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079537"></a>

## asio::ssl::context::use_tmp_dh_file

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 1141 · function

```
void asio::ssl::context::use_tmp_dh_file(const std::string & filename)
```

AST · строки 1141–1146

```
1143 Объявляет — asio::error_code ec;
1144 Вызывает use_tmp_dh_file(filename, ec)
1145 Вызывает asio::detail::throw_error(ec, "use_tmp_dh_file")
```

<a id="sym-2079538"></a>

## asio::ssl::context::use_tmp_dh_file

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 1148 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::use_tmp_dh_file(const std::string & filename,asio::error_code & ec)
```

AST · строки 1148–1161

```
1151 Вызывает ::ERR_clear_error()
1153 Объявляет — bio_cleanup bio = { ::BIO_new_file(filename.c_str(), "r") };
1154 Если (bio.p)
1156   Возвращает do_use_tmp_dh(bio.p, ec)
1159 Записывает в ec значение translate_error(::ERR_get_error())
1160 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079539"></a>

## asio::ssl::context::do_use_tmp_dh

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 1163 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::do_use_tmp_dh(BIO * bio,asio::error_code & ec)
```

AST · строки 1163–1194

```
1166 Вызывает ::ERR_clear_error()
1168 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x30000000L)
1169   Объявляет — EVP_PKEY* p = ::PEM_read_bio_Parameters(bio, 0);
1170   Если (p)
1172     Если (::SSL_CTX_set0_tmp_dh_pkey(handle_, p) == 1)
1174       Записывает в ec значение asio::error_code()
1175       Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
1177     Иначе
1178       Вызывает ::EVP_PKEY_free(p)
1180   Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x30000000L)
1181     Объявляет — dh_cleanup dh = { ::PEM_read_bio_DHparams(bio, 0, 0, 0) };
1182     Если (dh.p)
1184       Если (::SSL_CTX_set_tmp_dh(handle_, dh.p) == 1)
1186         Записывает в ec значение asio::error_code()
1187         Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
1192 Записывает в ec значение translate_error(::ERR_get_error())
1193 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079540"></a>

## asio::ssl::context::do_set_verify_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 1196 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::do_set_verify_callback(detail::verify_callback_base * callback,asio::error_code & ec)
```

AST · строки 1196–1213

```
1199 Если (SSL_CTX_get_app_data(handle_))
1201   Операция — delete static_cast<detail::verify_callback_base*>( SSL_CTX_get_app_data(handle_))
1205 Вызывает SSL_CTX_set_app_data(handle_, callback)
1207 Вызывает ::SSL_CTX_set_verify(handle_, ::SSL_CTX_get_verify_mode(handle_), &context::verify_callback_function)
1211 Записывает в ec значение asio::error_code()
1212 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079541"></a>

## asio::ssl::context::verify_callback_function

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 1215 · function

```
int asio::ssl::context::verify_callback_function(int preverified,X509_STORE_CTX * ctx)
```

AST · строки 1215–1239

```
1217 Если (ctx)
1219   Если (SSL* ssl = static_cast<SSL*>( ::X509_STORE_CTX_get_ex_data( ctx, ::SSL_get_ex_data_X509_STORE_CTX_idx())))
1223     Если (SSL_CTX* handle = ::SSL_get_SSL_CTX(ssl))
1225       Если (SSL_CTX_get_app_data(handle))
1227         Объявляет — detail::verify_callback_base* callback = static_cast<detail::verify_callback_base*>( SSL_CTX_get_app_data(handle));
1231         Объявляет — verify_context verify_ctx(ctx);
1232         Возвращает callback->call(preverified != 0, verify_ctx) ? 1 : 0
1238 Возвращает 0
```

<a id="sym-2079542"></a>

## asio::ssl::context::do_set_password_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 1241 · function

```
ASIO_SYNC_OP_VOID asio::ssl::context::do_set_password_callback(detail::password_callback_base * callback,asio::error_code & ec)
```

AST · строки 1241–1263

```
1244 Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10100000L) \
1248   Объявляет — void* old_callback = ::SSL_CTX_get_default_passwd_cb_userdata(handle_);
1249   Вызывает ::SSL_CTX_set_default_passwd_cb_userdata(handle_, callback)
1250   Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
1251     Объявляет — void* old_callback = handle_->default_passwd_callback_userdata;
1252     Записывает в handle_->default_passwd_callback_userdata значение callback
1255 Если (old_callback)
1256   Операция — delete static_cast<detail::password_callback_base*>( old_callback)
1259 Вызывает SSL_CTX_set_default_passwd_cb(handle_, &context::password_callback_function)
1261 Записывает в ec значение asio::error_code()
1262 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079543"></a>

## asio::ssl::context::password_callback_function

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 1265 · function

```
int asio::ssl::context::password_callback_function(char * buf,int size,int purpose,void * data)
```

AST · строки 1265–1290

```
1268 Объявляет — using namespace std;
1270 Если (data)
1272   Объявляет — detail::password_callback_base* callback = static_cast<detail::password_callback_base*>(data);
1275   Объявляет — std::string passwd = callback->call(static_cast<std::size_t>(size), purpose ? context_base::for_writing : context_base::for_reading);
1278   Ветка препроцессора — #if defined(ASIO_HAS_SECURE_RTL)
1279     Вызывает strcpy_s(buf, size, passwd.c_str())
1280     Ветка препроцессора — #else // defined(ASIO_HAS_SECURE_RTL)
1281       Записывает в *buf значение '\0'
1282       Если (size > 0)
1283         Вызывает strncat(buf, passwd.c_str(), size - 1)
1286   Возвращает static_cast<int>(strlen(buf))
1289 Возвращает 0
```

<a id="sym-2079544"></a>

## asio::ssl::context::make_buffer_bio

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 1292 · function

```
BIO * asio::ssl::context::make_buffer_bio(const const_buffer & b)
```

AST · строки 1292–1297

```
1294 Возвращает ::BIO_new_mem_buf( const_cast<void*>(b.data()), static_cast<int>(b.size()))
```

<a id="sym-2079545"></a>

## asio::ssl::context::translate_error

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/context.ipp, строка 1299 · function

```
asio::error_code asio::ssl::context::translate_error(long error)
```

AST · строки 1299–1312

```
1301 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x30000000L)
1302   Если (ERR_SYSTEM_ERROR(error))
1304     Возвращает asio::error_code( static_cast<int>(ERR_GET_REASON(error)), asio::error::get_system_category())
1310 Возвращает asio::error_code(static_cast<int>(error), asio::error::get_ssl_category())
```

<a id="sym-2079546"></a>

## asio::error::detail::ssl_category::name

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/error.ipp, строка 31 · function

```
const char * asio::error::detail::ssl_category::name() const
```

AST · строки 31–34

```
33 Возвращает "asio.ssl"
```

<a id="sym-2079547"></a>

## asio::error::detail::ssl_category::message

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/error.ipp, строка 36 · function

```
std::string asio::error::detail::ssl_category::message(int value) const
```

AST · строки 36–62

```
38 Объявляет — const char* reason = ::ERR_reason_error_string(value);
39 Если (reason)
41   Объявляет — const char* lib = ::ERR_lib_error_string(value);
42   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x30000000L)
43     Объявляет — const char* func = ::ERR_func_error_string(value);
44     Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER < 0x30000000L)
45       Объявляет — const char* func = 0;
47   Объявляет — std::string result(reason);
48   Если (lib || func)
50     Обновляет result операцией += с " ("
51     Если (lib)
52       Обновляет result операцией += с lib
53     Если (lib && func)
54       Обновляет result операцией += с ", "
55     Если (func)
56       Обновляет result операцией += с func
57     Обновляет result операцией += с ")"
59   Возвращает result
61 Возвращает "asio.ssl error"
```

<a id="sym-2079548"></a>

## asio::error::get_ssl_category

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/error.ipp, строка 67 · function

```
const asio::error_category & asio::error::get_ssl_category()
```

Границы Ctags · строки 67–71

```
69 Объявляет — static detail::ssl_category instance;
70 Возвращает instance
```

<a id="sym-2079549"></a>

## asio::ssl::error::get_stream_category

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/error.ipp, строка 79 · function

```
const asio::error_category & asio::ssl::error::get_stream_category()
```

Возвращает результат asio::error::get_ssl_category без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79–82

```
81 Возвращает asio::error::get_ssl_category()
```

<a id="sym-2079550"></a>

## asio::ssl::host_name_verification::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/host_name_verification.ipp, строка 31 · function

```
bool asio::ssl::host_name_verification::operator ()(bool preverified,verify_context & ctx) const
```

AST · строки 31–66

```
34 Объявляет — using namespace std;
37 Если (!preverified)
38   Возвращает false
41 Объявляет — int depth = X509_STORE_CTX_get_error_depth(ctx.native_handle());
42 Если (depth > 0)
43   Возвращает true
47 Объявляет — asio::error_code ec;
48 Объявляет — ip::address address = ip::make_address(host_, ec);
49 Объявляет — const bool is_address = !ec;
50 Операция — (void)address
52 Объявляет — X509* cert = X509_STORE_CTX_get_current_cert(ctx.native_handle());
54 Если (is_address)
56   Возвращает X509_check_ip_asc(cert, host_.c_str(), 0) == 1
58 Иначе
60   Объявляет — char* peername = 0;
61   Объявляет — const int result = X509_check_host(cert, host_.c_str(), host_.size(), 0, &peername);
63   Вызывает OPENSSL_free(peername)
64   Возвращает result == 1
```

<a id="sym-2079551"></a>

## asio::ssl::rfc2818_verification::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/rfc2818_verification.ipp, строка 33 · function

```
bool asio::ssl::rfc2818_verification::operator ()(bool preverified,verify_context & ctx) const
```

AST · строки 33–123

```
36 Объявляет — using namespace std;
39 Если (!preverified)
40   Возвращает false
43 Объявляет — int depth = X509_STORE_CTX_get_error_depth(ctx.native_handle());
44 Если (depth > 0)
45   Возвращает true
49 Объявляет — asio::error_code ec;
50 Объявляет — ip::address address = ip::make_address(host_, ec);
51 Объявляет — bool is_address = !ec;
53 Объявляет — X509* cert = X509_STORE_CTX_get_current_cert(ctx.native_handle());
57 Объявляет — GENERAL_NAMES* gens = static_cast<GENERAL_NAMES*>( X509_get_ext_d2i(cert, NID_subject_alt_name, 0, 0));
59 Цикл — for (int i = 0; i < sk_GENERAL_NAME_num(gens); ++i)
61   Объявляет — GENERAL_NAME* gen = sk_GENERAL_NAME_value(gens, i);
62   Если (gen->type == GEN_DNS && !is_address)
64     Объявляет — ASN1_IA5STRING* domain = gen->d.dNSName;
65     Если (domain->type == V_ASN1_IA5STRING && domain->data && domain->length)
67       Объявляет — const char* pattern = reinterpret_cast<const char*>(domain->data);
68       Объявляет — std::size_t pattern_length = domain->length;
69       Если (match_pattern(pattern, pattern_length, host_.c_str()))
71         Вызывает GENERAL_NAMES_free(gens)
72         Возвращает true
76   Иначе
76     Если (gen->type == GEN_IPADD && is_address)
78       Объявляет — ASN1_OCTET_STRING* ip_address = gen->d.iPAddress;
79       Если (ip_address->type == V_ASN1_OCTET_STRING && ip_address->data)
81         Если (address.is_v4() && ip_address->length == 4)
83           Объявляет — ip::address_v4::bytes_type bytes = address.to_v4().to_bytes();
84           Если (memcmp(bytes.data(), ip_address->data, 4) == 0)
86             Вызывает GENERAL_NAMES_free(gens)
87             Возвращает true
90         Иначе
90           Если (address.is_v6() && ip_address->length == 16)
92             Объявляет — ip::address_v6::bytes_type bytes = address.to_v6().to_bytes();
93             Если (memcmp(bytes.data(), ip_address->data, 16) == 0)
95               Вызывает GENERAL_NAMES_free(gens)
96               Возвращает true
102 Вызывает GENERAL_NAMES_free(gens)
106 Объявляет — X509_NAME* name = X509_get_subject_name(cert);
107 Объявляет — int i = -1;
108 Объявляет — ASN1_STRING* common_name = 0;
109 Цикл с условием — while ((i = X509_NAME_get_index_by_NID(name, NID_commonName, i)) >= 0)
111   Объявляет — X509_NAME_ENTRY* name_entry = X509_NAME_get_entry(name, i);
112   Записывает в common_name значение X509_NAME_ENTRY_get_data(name_entry)
114 Если (common_name && common_name->data && common_name->length)
116   Объявляет — const char* pattern = reinterpret_cast<const char*>(common_name->data);
117   Объявляет — std::size_t pattern_length = common_name->length;
118   Если (match_pattern(pattern, pattern_length, host_.c_str()))
119     Возвращает true
122 Возвращает false
```

<a id="sym-2079552"></a>

## asio::ssl::rfc2818_verification::match_pattern

Source/ThirdParty/asio/1.30.2/asio/ssl/impl/rfc2818_verification.ipp, строка 125 · function

```
bool asio::ssl::rfc2818_verification::match_pattern(const char * pattern,std::size_t pattern_length,const char * host)
```

AST · строки 125–155

```
128 Объявляет — using namespace std;
130 Объявляет — const char* p = pattern;
131 Объявляет — const char* p_end = p + pattern_length;
132 Объявляет — const char* h = host;
134 Цикл с условием — while (p != p_end && *h)
136   Если (*p == '*')
138     Операция — ++p
139     Цикл с условием — while (*h && *h != '.')
140       Если (match_pattern(p, p_end - p, h++))
141         Возвращает true
143   Иначе
143     Если (tolower(*p) == tolower(*h))
145       Операция — ++p
146       Операция — ++h
148     Иначе
150       Возвращает false
154 Возвращает p == p_end && !*h
```

<a id="sym-2079553"></a>

## asio::ssl::rfc2818_verification::rfc2818_verification

Source/ThirdParty/asio/1.30.2/asio/ssl/rfc2818_verification.hpp, строка 69 · function

```
asio::ssl::rfc2818_verification::rfc2818_verification(const std::string & host)
```

AST · строки 69–72

```
70 Инициализирует — : host_(host)
71 Пустое тело функции.
```

<a id="sym-2079554"></a>

## asio::ssl::rfc2818_verification::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/rfc2818_verification.hpp, строка 75 · prototype

```
ASIO_DECL bool asio::ssl::rfc2818_verification::operator ()(bool preverified,verify_context & ctx) const
```

Комментарий исходника

```
Perform certificate verification.
```

<a id="sym-2079555"></a>

## asio::ssl::rfc2818_verification::match_pattern

Source/ThirdParty/asio/1.30.2/asio/ssl/rfc2818_verification.hpp, строка 79 · prototype

```
ASIO_DECL bool asio::ssl::rfc2818_verification::match_pattern(const char * pattern,std::size_t pattern_length,const char * host)
```

Комментарий исходника

```
Helper function to check a host name against a pattern.
```

<a id="sym-2079556"></a>

## asio::ssl::stream::stream

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 105 · function

```
asio::ssl::stream::stream(Arg && arg,context & ctx)
```

AST · строки 105–109

```
106 Инициализирует — : next_layer_(static_cast<Arg&&>(arg)), core_(ctx.native_handle(), next_layer_.lowest_layer().get_executor())
108 Пустое тело функции.
```

<a id="sym-2079557"></a>

## asio::ssl::stream::stream

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 122 · function

```
asio::ssl::stream::stream(Arg && arg,native_handle_type handle)
```

AST · строки 122–126

```
123 Инициализирует — : next_layer_(static_cast<Arg&&>(arg)), core_(handle, next_layer_.lowest_layer().get_executor())
125 Пустое тело функции.
```

<a id="sym-2079558"></a>

## asio::ssl::stream::stream

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 135 · function

```
asio::ssl::stream::stream(stream && other)
```

AST · строки 135–139

```
136 Инициализирует — : next_layer_(static_cast<Stream&&>(other.next_layer_)), core_(static_cast<detail::stream_core&&>(other.core_))
138 Пустое тело функции.
```

<a id="sym-2079559"></a>

## asio::ssl::stream::operator =

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 148 · function

```
stream & asio::ssl::stream::operator =(stream && other)
```

Границы Ctags · строки 148–156

```
150 Если (this != &other)
152   Записывает в next_layer_ значение static_cast<Stream&&>(other.next_layer_)
153   Записывает в core_ значение static_cast<detail::stream_core&&>(other.core_)
155 Возвращает *this
```

<a id="sym-2079560"></a>

## asio::ssl::stream::~stream

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 163 · function

```
asio::ssl::stream::~stream()
```

AST · строки 163–165

```
164 Пустое тело функции.
```

<a id="sym-2079561"></a>

## asio::ssl::stream::get_executor

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 174 · function

```
executor_type asio::ssl::stream::get_executor()
```

AST · строки 174–177

```
176 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-2079562"></a>

## asio::ssl::stream::native_handle

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 203 · function

```
native_handle_type asio::ssl::stream::native_handle()
```

Возвращает результат core_.engine_.native_handle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает core_.engine_.native_handle()
```

<a id="sym-2079563"></a>

## asio::ssl::stream::next_layer

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 216 · function

```
const next_layer_type & asio::ssl::stream::next_layer() const
```

Границы Ctags · строки 216–219

```
218 Возвращает next_layer_
```

<a id="sym-2079564"></a>

## asio::ssl::stream::next_layer

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 229 · function

```
next_layer_type & asio::ssl::stream::next_layer()
```

Границы Ctags · строки 229–232

```
231 Возвращает next_layer_
```

<a id="sym-2079565"></a>

## asio::ssl::stream::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 242 · function

```
lowest_layer_type & asio::ssl::stream::lowest_layer()
```

Возвращает результат next_layer_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 242–245

```
244 Возвращает next_layer_.lowest_layer()
```

<a id="sym-2079566"></a>

## asio::ssl::stream::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 255 · function

```
const lowest_layer_type & asio::ssl::stream::lowest_layer() const
```

Возвращает результат next_layer_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 255–258

```
257 Возвращает next_layer_.lowest_layer()
```

<a id="sym-2079567"></a>

## asio::ssl::stream::set_verify_mode

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 272 · function

```
void asio::ssl::stream::set_verify_mode(verify_mode v)
```

AST · строки 272–277

```
274 Объявляет — asio::error_code ec;
275 Вызывает set_verify_mode(v, ec)
276 Вызывает asio::detail::throw_error(ec, "set_verify_mode")
```

<a id="sym-2079568"></a>

## asio::ssl::stream::set_verify_mode

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 291 · function

```
ASIO_SYNC_OP_VOID asio::ssl::stream::set_verify_mode(verify_mode v,asio::error_code & ec)
```

AST · строки 291–296

```
294 Вызывает core_.engine_.set_verify_mode(v, ec)
295 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079569"></a>

## asio::ssl::stream::set_verify_depth

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 310 · function

```
void asio::ssl::stream::set_verify_depth(int depth)
```

AST · строки 310–315

```
312 Объявляет — asio::error_code ec;
313 Вызывает set_verify_depth(depth, ec)
314 Вызывает asio::detail::throw_error(ec, "set_verify_depth")
```

<a id="sym-2079570"></a>

## asio::ssl::stream::set_verify_depth

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 329 · function

```
ASIO_SYNC_OP_VOID asio::ssl::stream::set_verify_depth(int depth,asio::error_code & ec)
```

AST · строки 329–334

```
332 Вызывает core_.engine_.set_verify_depth(depth, ec)
333 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079571"></a>

## asio::ssl::stream::set_verify_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 355 · function

```
void asio::ssl::stream::set_verify_callback(VerifyCallback callback)
```

AST · строки 355–360

```
357 Объявляет — asio::error_code ec;
358 Вызывает this->set_verify_callback(callback, ec)
359 Вызывает asio::detail::throw_error(ec, "set_verify_callback")
```

<a id="sym-2079572"></a>

## asio::ssl::stream::set_verify_callback

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 381 · function

```
ASIO_SYNC_OP_VOID asio::ssl::stream::set_verify_callback(VerifyCallback callback,asio::error_code & ec)
```

AST · строки 381–387

```
384 Вызывает core_.engine_.set_verify_callback( new detail::verify_callback<VerifyCallback>(callback), ec)
386 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079573"></a>

## asio::ssl::stream::handshake

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 399 · function

```
void asio::ssl::stream::handshake(handshake_type type)
```

AST · строки 399–404

```
401 Объявляет — asio::error_code ec;
402 Вызывает handshake(type, ec)
403 Вызывает asio::detail::throw_error(ec, "handshake")
```

<a id="sym-2079574"></a>

## asio::ssl::stream::handshake

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 416 · function

```
ASIO_SYNC_OP_VOID asio::ssl::stream::handshake(handshake_type type,asio::error_code & ec)
```

AST · строки 416–421

```
419 Вызывает detail::io(next_layer_, core_, detail::handshake_op(type), ec)
420 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079575"></a>

## asio::ssl::stream::handshake

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 436 · function

```
void asio::ssl::stream::handshake(handshake_type type,const ConstBufferSequence & buffers)
```

AST · строки 436–441

```
438 Объявляет — asio::error_code ec;
439 Вызывает handshake(type, buffers, ec)
440 Вызывает asio::detail::throw_error(ec, "handshake")
```

<a id="sym-2079576"></a>

## asio::ssl::stream::handshake

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 456 · function

```
ASIO_SYNC_OP_VOID asio::ssl::stream::handshake(handshake_type type,const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 456–462

```
459 Вызывает detail::io(next_layer_, core_, detail::buffered_handshake_op<ConstBufferSequence>(type, buffers), ec)
461 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079577"></a>

## asio::ssl::stream::async_handshake

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 503 · function

```
decltype(async_initiate<HandshakeToken,void (asio::error_code)> (declval<initiate_async_handshake> (),token,type)) asio::ssl::stream::async_handshake(handshake_type type,HandshakeToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 503–513

```
510 Возвращает async_initiate<HandshakeToken, void (asio::error_code)>( initiate_async_handshake(this), token, type)
```

<a id="sym-2079578"></a>

## asio::ssl::stream::async_handshake

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 561 · function

```
decltype(async_initiate<BufferedHandshakeToken,void (asio::error_code,std::size_t)> (declval<initiate_async_buffered_handshake> (),token,type,buffers)) asio::ssl::stream::async_handshake(handshake_type type,const ConstBufferSequence & buffers,BufferedHandshakeToken && token=default_completion_token_t<executor_type> (),constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0)
```

AST · строки 561–575

```
572 Возвращает async_initiate<BufferedHandshakeToken, void (asio::error_code, std::size_t)>( initiate_async_buffered_handshake(this), token, type, buffers)
```

<a id="sym-2079579"></a>

## asio::ssl::stream::shutdown

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 584 · function

```
void asio::ssl::stream::shutdown()
```

AST · строки 584–589

```
586 Объявляет — asio::error_code ec;
587 Вызывает shutdown(ec)
588 Вызывает asio::detail::throw_error(ec, "shutdown")
```

<a id="sym-2079580"></a>

## asio::ssl::stream::shutdown

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 598 · function

```
ASIO_SYNC_OP_VOID asio::ssl::stream::shutdown(asio::error_code & ec)
```

AST · строки 598–602

```
600 Вызывает detail::io(next_layer_, core_, detail::shutdown_op(), ec)
601 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079581"></a>

## asio::ssl::stream::async_shutdown

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 641 · function

```
decltype(async_initiate<ShutdownToken,void (asio::error_code)> (declval<initiate_async_shutdown> (),token)) asio::ssl::stream::async_shutdown(ShutdownToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 641–651

```
648 Возвращает async_initiate<ShutdownToken, void (asio::error_code)>( initiate_async_shutdown(this), token)
```

<a id="sym-2079582"></a>

## asio::ssl::stream::write_some

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 670 · function

```
std::size_t asio::ssl::stream::write_some(const ConstBufferSequence & buffers)
```

AST · строки 670–676

```
672 Объявляет — asio::error_code ec;
673 Объявляет — std::size_t n = write_some(buffers, ec);
674 Вызывает asio::detail::throw_error(ec, "write_some")
675 Возвращает n
```

<a id="sym-2079583"></a>

## asio::ssl::stream::write_some

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 695 · function

```
std::size_t asio::ssl::stream::write_some(const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 695–700

```
698 Возвращает detail::io(next_layer_, core_, detail::write_op<ConstBufferSequence>(buffers), ec)
```

<a id="sym-2079584"></a>

## asio::ssl::stream::async_write_some

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 749 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_write_some> (),token,buffers)) asio::ssl::stream::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 749–759

```
756 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_write_some(this), token, buffers)
```

<a id="sym-2079585"></a>

## asio::ssl::stream::read_some

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 778 · function

```
std::size_t asio::ssl::stream::read_some(const MutableBufferSequence & buffers)
```

AST · строки 778–784

```
780 Объявляет — asio::error_code ec;
781 Объявляет — std::size_t n = read_some(buffers, ec);
782 Вызывает asio::detail::throw_error(ec, "read_some")
783 Возвращает n
```

<a id="sym-2079586"></a>

## asio::ssl::stream::read_some

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 803 · function

```
std::size_t asio::ssl::stream::read_some(const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 803–808

```
806 Возвращает detail::io(next_layer_, core_, detail::read_op<MutableBufferSequence>(buffers), ec)
```

<a id="sym-2079587"></a>

## asio::ssl::stream::async_read_some

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 857 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_read_some> (),token,buffers)) asio::ssl::stream::async_read_some(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 857–867

```
864 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_read_some(this), token, buffers)
```

<a id="sym-2079588"></a>

## asio::ssl::stream::initiate_async_handshake::initiate_async_handshake

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 875 · function

```
asio::ssl::stream::initiate_async_handshake::initiate_async_handshake(stream * self)
```

AST · строки 875–878

```
876 Инициализирует — : self_(self)
877 Пустое тело функции.
```

<a id="sym-2079589"></a>

## asio::ssl::stream::initiate_async_handshake::get_executor

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 880 · function

```
executor_type asio::ssl::stream::initiate_async_handshake::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–883

```
882 Возвращает self_->get_executor()
```

<a id="sym-2079590"></a>

## asio::ssl::stream::initiate_async_handshake::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 886 · function

```
void asio::ssl::stream::initiate_async_handshake::operator ()(HandshakeHandler && handler,handshake_type type) const
```

AST с фрагментами · строки 886–896

```
891 Вызывает ASIO_HANDSHAKE_HANDLER_CHECK(HandshakeHandler, handler)
891 Операция — type_check
893 Объявляет — asio::detail::non_const_lvalue<HandshakeHandler> handler2(handler);
894 Вызывает detail::async_io(self_->next_layer_, self_->core_, detail::handshake_op(type), handler2.value)
```

<a id="sym-2079591"></a>

## asio::ssl::stream::initiate_async_buffered_handshake::initiate_async_buffered_handshake

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 907 · function

```
asio::ssl::stream::initiate_async_buffered_handshake::initiate_async_buffered_handshake(stream * self)
```

AST · строки 907–910

```
908 Инициализирует — : self_(self)
909 Пустое тело функции.
```

<a id="sym-2079592"></a>

## asio::ssl::stream::initiate_async_buffered_handshake::get_executor

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 912 · function

```
executor_type asio::ssl::stream::initiate_async_buffered_handshake::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 912–915

```
914 Возвращает self_->get_executor()
```

<a id="sym-2079593"></a>

## asio::ssl::stream::initiate_async_buffered_handshake::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 918 · function

```
void asio::ssl::stream::initiate_async_buffered_handshake::operator ()(BufferedHandshakeHandler && handler,handshake_type type,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 918–932

```
924 Вызывает ASIO_BUFFERED_HANDSHAKE_HANDLER_CHECK( BufferedHandshakeHandler, handler)
925 Операция — type_check
927 Объявляет — asio::detail::non_const_lvalue< BufferedHandshakeHandler> handler2(handler);
929 Вызывает detail::async_io(self_->next_layer_, self_->core_, detail::buffered_handshake_op<ConstBufferSequence>(type, buffers), handler2.value)
```

<a id="sym-2079594"></a>

## asio::ssl::stream::initiate_async_shutdown::initiate_async_shutdown

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 943 · function

```
asio::ssl::stream::initiate_async_shutdown::initiate_async_shutdown(stream * self)
```

AST · строки 943–946

```
944 Инициализирует — : self_(self)
945 Пустое тело функции.
```

<a id="sym-2079595"></a>

## asio::ssl::stream::initiate_async_shutdown::get_executor

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 948 · function

```
executor_type asio::ssl::stream::initiate_async_shutdown::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 948–951

```
950 Возвращает self_->get_executor()
```

<a id="sym-2079596"></a>

## asio::ssl::stream::initiate_async_shutdown::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 954 · function

```
void asio::ssl::stream::initiate_async_shutdown::operator ()(ShutdownHandler && handler) const
```

AST с фрагментами · строки 954–963

```
958 Вызывает ASIO_HANDSHAKE_HANDLER_CHECK(ShutdownHandler, handler)
958 Операция — type_check
960 Объявляет — asio::detail::non_const_lvalue<ShutdownHandler> handler2(handler);
961 Вызывает detail::async_io(self_->next_layer_, self_->core_, detail::shutdown_op(), handler2.value)
```

<a id="sym-2079597"></a>

## asio::ssl::stream::initiate_async_write_some::initiate_async_write_some

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 974 · function

```
asio::ssl::stream::initiate_async_write_some::initiate_async_write_some(stream * self)
```

AST · строки 974–977

```
975 Инициализирует — : self_(self)
976 Пустое тело функции.
```

<a id="sym-2079598"></a>

## asio::ssl::stream::initiate_async_write_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 979 · function

```
executor_type asio::ssl::stream::initiate_async_write_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–982

```
981 Возвращает self_->get_executor()
```

<a id="sym-2079599"></a>

## asio::ssl::stream::initiate_async_write_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 985 · function

```
void asio::ssl::stream::initiate_async_write_some::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 985–995

```
990 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
990 Операция — type_check
992 Объявляет — asio::detail::non_const_lvalue<WriteHandler> handler2(handler);
993 Вызывает detail::async_io(self_->next_layer_, self_->core_, detail::write_op<ConstBufferSequence>(buffers), handler2.value)
```

<a id="sym-2079600"></a>

## asio::ssl::stream::initiate_async_read_some::initiate_async_read_some

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 1006 · function

```
asio::ssl::stream::initiate_async_read_some::initiate_async_read_some(stream * self)
```

AST · строки 1006–1009

```
1007 Инициализирует — : self_(self)
1008 Пустое тело функции.
```

<a id="sym-2079601"></a>

## asio::ssl::stream::initiate_async_read_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 1011 · function

```
executor_type asio::ssl::stream::initiate_async_read_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1011–1014

```
1013 Возвращает self_->get_executor()
```

<a id="sym-2079602"></a>

## asio::ssl::stream::initiate_async_read_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/ssl/stream.hpp, строка 1017 · function

```
void asio::ssl::stream::initiate_async_read_some::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 1017–1027

```
1022 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1022 Операция — type_check
1024 Объявляет — asio::detail::non_const_lvalue<ReadHandler> handler2(handler);
1025 Вызывает detail::async_io(self_->next_layer_, self_->core_, detail::read_op<MutableBufferSequence>(buffers), handler2.value)
```

<a id="sym-2079603"></a>

## asio::ssl::stream_base::~stream_base

Source/ThirdParty/asio/1.30.2/asio/ssl/stream_base.hpp, строка 42 · function

```
asio::ssl::stream_base::~stream_base()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-2079604"></a>

## asio::ssl::verify_context::verify_context

Source/ThirdParty/asio/1.30.2/asio/ssl/verify_context.hpp, строка 41 · function

```
asio::ssl::verify_context::verify_context(native_handle_type handle)
```

AST · строки 41–44

```
42 Инициализирует — : handle_(handle)
43 Пустое тело функции.
```

<a id="sym-2079605"></a>

## asio::ssl::verify_context::native_handle

Source/ThirdParty/asio/1.30.2/asio/ssl/verify_context.hpp, строка 52 · function

```
native_handle_type asio::ssl::verify_context::native_handle()
```

AST · строки 52–55

```
54 Возвращает handle_
```

<a id="sym-2079606"></a>

## asio::strand::strand

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 42 · function

```
asio::strand::strand()
```

AST · строки 42–46

```
43 Инициализирует — : executor_(), impl_(strand::create_implementation(executor_))
45 Пустое тело функции.
```

<a id="sym-2079607"></a>

## asio::strand::strand

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 50 · function

```
asio::strand::strand(const Executor1 & e,constraint_t<conditional_t<!is_same<Executor1,strand>::value,is_convertible<Executor1,Executor>,false_type>::value>=0)
```

AST · строки 50–61

```
58 Инициализирует — : executor_(e), impl_(strand::create_implementation(executor_))
60 Пустое тело функции.
```

<a id="sym-2079608"></a>

## asio::strand::strand

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 64 · function

```
asio::strand::strand(const strand & other)
```

AST · строки 64–68

```
65 Инициализирует — : executor_(other.executor_), impl_(other.impl_)
67 Пустое тело функции.
```

<a id="sym-2079609"></a>

## asio::strand::strand

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 76 · function

```
asio::strand::strand(const strand<OtherExecutor> & other)
```

AST · строки 76–81

```
78 Инициализирует — : executor_(other.executor_), impl_(other.impl_)
80 Пустое тело функции.
```

<a id="sym-2079610"></a>

## asio::strand::operator =

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 84 · function

```
strand & asio::strand::operator =(const strand & other)
```

Границы Ctags · строки 84–89

```
86 Записывает в executor_ значение other.executor_
87 Записывает в impl_ значение other.impl_
88 Возвращает *this
```

<a id="sym-2079611"></a>

## asio::strand::operator =

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 97 · function

```
strand & asio::strand::operator =(const strand<OtherExecutor> & other)
```

Границы Ctags · строки 97–103

```
100 Записывает в executor_ значение other.executor_
101 Записывает в impl_ значение other.impl_
102 Возвращает *this
```

<a id="sym-2079612"></a>

## asio::strand::strand

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 106 · function

```
asio::strand::strand(strand && other)
```

AST · строки 106–110

```
107 Инициализирует — : executor_(static_cast<Executor&&>(other.executor_)), impl_(static_cast<implementation_type&&>(other.impl_))
109 Пустое тело функции.
```

<a id="sym-2079613"></a>

## asio::strand::strand

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 118 · function

```
asio::strand::strand(strand<OtherExecutor> && other)
```

AST · строки 118–122

```
119 Инициализирует — : executor_(static_cast<OtherExecutor&&>(other.executor_)), impl_(static_cast<implementation_type&&>(other.impl_))
121 Пустое тело функции.
```

<a id="sym-2079614"></a>

## asio::strand::operator =

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 125 · function

```
strand & asio::strand::operator =(strand && other)
```

Границы Ctags · строки 125–130

```
127 Записывает в executor_ значение static_cast<Executor&&>(other.executor_)
128 Записывает в impl_ значение static_cast<implementation_type&&>(other.impl_)
129 Возвращает *this
```

<a id="sym-2079615"></a>

## asio::strand::operator =

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 138 · function

```
strand & asio::strand::operator =(strand<OtherExecutor> && other)
```

Границы Ctags · строки 138–143

```
140 Записывает в executor_ значение static_cast<OtherExecutor&&>(other.executor_)
141 Записывает в impl_ значение static_cast<implementation_type&&>(other.impl_)
142 Возвращает *this
```

<a id="sym-2079616"></a>

## asio::strand::~strand

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 146 · function

```
asio::strand::~strand()
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-2079617"></a>

## asio::strand::get_inner_executor

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 151 · function

```
inner_executor_type asio::strand::get_inner_executor() const
```

AST · строки 151–154

```
153 Возвращает executor_
```

<a id="sym-2079618"></a>

## asio::strand::query

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 175 · function

```
asio::strand::query(const Property & p) const
```

AST · строки 175–180

```
178 Возвращает this->query_helper( is_convertible<Property, execution::blocking_t>(), p)
```

<a id="sym-2079619"></a>

## asio::strand::require

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 197 · function

```
asio::strand::require(const Property & p) const
```

AST · строки 197–202

```
200 Возвращает strand<decay_t<require_result_t<const Executor&, Property>>>( asio::require(executor_, p), impl_)
```

<a id="sym-2079620"></a>

## asio::strand::prefer

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 219 · function

```
asio::strand::prefer(const Property & p) const
```

AST · строки 219–224

```
222 Возвращает strand<decay_t<prefer_result_t<const Executor&, Property>>>( asio::prefer(executor_, p), impl_)
```

<a id="sym-2079621"></a>

## asio::strand::context

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 228 · function

```
execution_context & asio::strand::context() const
```

Возвращает результат executor_.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 228–231

```
230 Возвращает executor_.context()
```

<a id="sym-2079622"></a>

## asio::strand::on_work_started

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 237 · function

```
void asio::strand::on_work_started() const
```

Передаёт управление executor_.on_work_started без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает executor_.on_work_started()
```

<a id="sym-2079623"></a>

## asio::strand::on_work_finished

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 246 · function

```
void asio::strand::on_work_finished() const
```

Передаёт управление executor_.on_work_finished без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает executor_.on_work_finished()
```

<a id="sym-2079624"></a>

## asio::strand::execute

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 266 · function

```
constraint_t<traits::execute_member<const Executor &,Function>::is_valid,void> asio::strand::execute(Function && f) const
```

AST · строки 266–270

```
268 Вызывает detail::strand_executor_service::execute(impl_, executor_, static_cast<Function&&>(f))
```

<a id="sym-2079625"></a>

## asio::strand::dispatch

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 289 · function

```
void asio::strand::dispatch(Function && f,const Allocator & a) const
```

AST · строки 289–293

```
291 Вызывает detail::strand_executor_service::dispatch(impl_, executor_, static_cast<Function&&>(f), a)
```

<a id="sym-2079626"></a>

## asio::strand::post

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 309 · function

```
void asio::strand::post(Function && f,const Allocator & a) const
```

AST · строки 309–313

```
311 Вызывает detail::strand_executor_service::post(impl_, executor_, static_cast<Function&&>(f), a)
```

<a id="sym-2079627"></a>

## asio::strand::defer

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 329 · function

```
void asio::strand::defer(Function && f,const Allocator & a) const
```

AST · строки 329–333

```
331 Вызывает detail::strand_executor_service::defer(impl_, executor_, static_cast<Function&&>(f), a)
```

<a id="sym-2079628"></a>

## asio::strand::running_in_this_thread

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 342 · function

```
bool asio::strand::running_in_this_thread() const
```

Возвращает результат detail::strand_executor_service::running_in_this_thread с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает detail::strand_executor_service::running_in_this_thread(impl_)
```

<a id="sym-2079629"></a>

## asio::operator ==

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 352 · function

```
bool asio::operator ==(const strand & a,const strand & b)
```

Результат определяет оператор == для левого операнда a.impl_ и правого операнда b.impl_.

AST · строки 352–355

```
354 Возвращает a.impl_ == b.impl_
```

<a id="sym-2079630"></a>

## asio::operator !=

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 362 · function

```
bool asio::operator !=(const strand & a,const strand & b)
```

Результат определяет оператор != для левого операнда a.impl_ и правого операнда b.impl_.

AST · строки 362–365

```
364 Возвращает a.impl_ != b.impl_
```

<a id="sym-2079631"></a>

## asio::strand::create_implementation

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 374 · function

```
implementation_type asio::strand::create_implementation(const InnerExecutor & ex,constraint_t<can_query<InnerExecutor,execution::context_t>::value>=0)
```

AST · строки 374–381

```
379 Возвращает use_service<detail::strand_executor_service>( asio::query(ex, execution::context)).create_implementation()
```

<a id="sym-2079632"></a>

## asio::strand::create_implementation

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 384 · function

```
implementation_type asio::strand::create_implementation(const InnerExecutor & ex,constraint_t<!can_query<InnerExecutor,execution::context_t>::value>=0)
```

AST · строки 384–391

```
389 Возвращает use_service<detail::strand_executor_service>( ex.context()).create_implementation()
```

<a id="sym-2079633"></a>

## asio::strand::strand

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 393 · function

```
asio::strand::strand(const Executor & ex,const implementation_type & impl)
```

AST · строки 393–397

```
394 Инициализирует — : executor_(ex), impl_(impl)
396 Пустое тело функции.
```

<a id="sym-2079634"></a>

## asio::strand::query_helper

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 400 · function

```
query_result_t<const Executor &,Property> asio::strand::query_helper(false_type,const Property & property) const
```

Возвращает результат asio::query с аргументами executor_, property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–404

```
403 Возвращает asio::query(executor_, property)
```

<a id="sym-2079635"></a>

## asio::strand::query_helper

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 407 · function

```
execution::blocking_t asio::strand::query_helper(true_type,const Property & property) const
```

AST · строки 407–412

```
409 Объявляет — execution::blocking_t result = asio::query(executor_, property);
410 Возвращает result == execution::blocking.always ? execution::blocking.possibly : result
```

<a id="sym-2079636"></a>

## asio::make_strand

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 432 · function

```
strand<Executor> asio::make_strand(const Executor & ex,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 432–438

```
437 Возвращает strand<Executor>(ex)
```

<a id="sym-2079637"></a>

## asio::make_strand

Source/ThirdParty/asio/1.30.2/asio/strand.hpp, строка 449 · function

```
strand<typename ExecutionContext::executor_type> asio::make_strand(ExecutionContext & ctx,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 449–455

```
454 Возвращает strand<typename ExecutionContext::executor_type>(ctx.get_executor())
```

<a id="sym-2079638"></a>

## asio::system_context::~system_context

Source/ThirdParty/asio/1.30.2/asio/system_context.hpp, строка 43 · prototype

```
ASIO_DECL asio::system_context::~system_context()
```

Комментарий исходника

```
Destructor shuts down all threads in the system thread pool.
```

<a id="sym-2079639"></a>

## asio::system_context::get_executor

Source/ThirdParty/asio/1.30.2/asio/system_context.hpp, строка 46 · prototype

```
executor_type asio::system_context::get_executor()
```

[Разбор связанной реализации](symbols-2079.md#sym-2078084)

Комментарий исходника

```
Obtain an executor for the context.
```

<a id="sym-2079640"></a>

## asio::system_context::stop

Source/ThirdParty/asio/1.30.2/asio/system_context.hpp, строка 49 · prototype

```
ASIO_DECL void asio::system_context::stop()
```

Комментарий исходника

```
Signal all threads in the system thread pool to stop.
```

<a id="sym-2079641"></a>

## asio::system_context::stopped

Source/ThirdParty/asio/1.30.2/asio/system_context.hpp, строка 52 · prototype

```
ASIO_DECL bool asio::system_context::stopped() const
```

Комментарий исходника

```
Determine whether the system thread pool has been stopped.
```

<a id="sym-2079642"></a>

## asio::system_context::join

Source/ThirdParty/asio/1.30.2/asio/system_context.hpp, строка 55 · prototype

```
ASIO_DECL void asio::system_context::join()
```

Комментарий исходника

```
Join all threads in the system thread pool.
```

<a id="sym-2079643"></a>

## asio::system_context::system_context

Source/ThirdParty/asio/1.30.2/asio/system_context.hpp, строка 61 · prototype

```
ASIO_DECL asio::system_context::system_context()
```

Комментарий исходника

```
Constructor creates all threads in the system thread pool.
```

<a id="sym-2079644"></a>

## asio::system_context::add_scheduler

Source/ThirdParty/asio/1.30.2/asio/system_context.hpp, строка 69 · prototype

```
ASIO_DECL detail::scheduler & asio::system_context::add_scheduler(detail::scheduler * s)
```

Комментарий исходника

```
Helper function to create the underlying scheduler.
```

<a id="sym-2079645"></a>

## asio::basic_system_executor::basic_system_executor

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 42 · function

```
asio::basic_system_executor::basic_system_executor()
```

AST · строки 42–45

```
43 Инициализирует — : allocator_(Allocator())
44 Пустое тело функции.
```

<a id="sym-2079646"></a>

## asio::basic_system_executor::require

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 65 · function

```
basic_system_executor<execution::blocking_t::possibly_t,Relationship,Allocator> asio::basic_system_executor::require(execution::blocking_t::possibly_t) const
```

AST · строки 65–69

```
67 Возвращает basic_system_executor<execution::blocking_t::possibly_t, Relationship, Allocator>(allocator_)
```

<a id="sym-2079647"></a>

## asio::basic_system_executor::require

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 83 · function

```
basic_system_executor<execution::blocking_t::always_t,Relationship,Allocator> asio::basic_system_executor::require(execution::blocking_t::always_t) const
```

AST · строки 83–87

```
85 Возвращает basic_system_executor<execution::blocking_t::always_t, Relationship, Allocator>(allocator_)
```

<a id="sym-2079648"></a>

## asio::basic_system_executor::require

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 101 · function

```
basic_system_executor<execution::blocking_t::never_t,Relationship,Allocator> asio::basic_system_executor::require(execution::blocking_t::never_t) const
```

AST · строки 101–105

```
103 Возвращает basic_system_executor<execution::blocking_t::never_t, Relationship, Allocator>(allocator_)
```

<a id="sym-2079649"></a>

## asio::basic_system_executor::require

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 119 · function

```
basic_system_executor<Blocking,execution::relationship_t::continuation_t,Allocator> asio::basic_system_executor::require(execution::relationship_t::continuation_t) const
```

AST · строки 119–123

```
121 Возвращает basic_system_executor<Blocking, execution::relationship_t::continuation_t, Allocator>(allocator_)
```

<a id="sym-2079650"></a>

## asio::basic_system_executor::require

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 137 · function

```
basic_system_executor<Blocking,execution::relationship_t::fork_t,Allocator> asio::basic_system_executor::require(execution::relationship_t::fork_t) const
```

AST · строки 137–141

```
139 Возвращает basic_system_executor<Blocking, execution::relationship_t::fork_t, Allocator>(allocator_)
```

<a id="sym-2079651"></a>

## asio::basic_system_executor::require

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 155 · function

```
basic_system_executor<Blocking,Relationship,OtherAllocator> asio::basic_system_executor::require(execution::allocator_t<OtherAllocator> a) const
```

AST · строки 155–159

```
157 Возвращает basic_system_executor<Blocking, Relationship, OtherAllocator>(a.value())
```

<a id="sym-2079652"></a>

## asio::basic_system_executor::require

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 172 · function

```
basic_system_executor<Blocking,Relationship,std::allocator<void>> asio::basic_system_executor::require(execution::allocator_t<void>) const
```

AST · строки 172–176

```
174 Возвращает basic_system_executor<Blocking, Relationship, std::allocator<void>>()
```

<a id="sym-2079653"></a>

## asio::basic_system_executor::query

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 198 · function

```
execution::mapping_t asio::basic_system_executor::query(execution::mapping_t)
```

AST · строки 198–202

```
201 Возвращает execution::mapping.thread
```

<a id="sym-2079654"></a>

## asio::basic_system_executor::query

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 214 · prototype

```
system_context & asio::basic_system_executor::query(execution::context_t)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078092)

Комментарий исходника

```
Do not call this function directly. It is intended for use with the
asio::query customisation point.

For example:
@code asio::system_executor ex;
asio::system_context& pool = asio::query(
    ex, asio::execution::context); @endcode
```

<a id="sym-2079655"></a>

## asio::basic_system_executor::query

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 227 · function

```
execution::blocking_t asio::basic_system_executor::query(execution::blocking_t)
```

Возвращает результат Blocking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–231

```
230 Возвращает Blocking()
```

<a id="sym-2079656"></a>

## asio::basic_system_executor::query

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 244 · function

```
execution::relationship_t asio::basic_system_executor::query(execution::relationship_t)
```

Возвращает результат Relationship без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–248

```
247 Возвращает Relationship()
```

<a id="sym-2079657"></a>

## asio::basic_system_executor::query

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 261 · function

```
Allocator asio::basic_system_executor::query(execution::allocator_t<OtherAllocator>) const
```

AST · строки 261–265

```
264 Возвращает allocator_
```

<a id="sym-2079658"></a>

## asio::basic_system_executor::query

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 277 · function

```
Allocator asio::basic_system_executor::query(execution::allocator_t<void>) const
```

AST · строки 277–281

```
280 Возвращает allocator_
```

<a id="sym-2079659"></a>

## asio::basic_system_executor::query

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 294 · prototype

```
std::size_t asio::basic_system_executor::query(execution::occupancy_t) const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078093)

Комментарий исходника

```
Do not call this function directly. It is intended for use with the
asio::query customisation point.

For example:
@code asio::system_executor ex;
std::size_t occupancy = asio::query(
    ex, asio::execution::occupancy); @endcode
```

<a id="sym-2079660"></a>

## asio::operator ==

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 301 · function

```
bool asio::operator ==(const basic_system_executor &,const basic_system_executor &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 301–305

```
304 Возвращает true
```

<a id="sym-2079661"></a>

## asio::operator !=

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 311 · function

```
bool asio::operator !=(const basic_system_executor &,const basic_system_executor &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 311–315

```
314 Возвращает false
```

<a id="sym-2079662"></a>

## asio::basic_system_executor::execute

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 319 · function

```
void asio::basic_system_executor::execute(Function && f) const
```

AST · строки 319–322

```
321 Вызывает this->do_execute(static_cast<Function&&>(f), Blocking())
```

<a id="sym-2079663"></a>

## asio::basic_system_executor::context

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 327 · prototype

```
system_context & asio::basic_system_executor::context() const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078097)

Комментарий исходника

```
Obtain the underlying execution context.
```

<a id="sym-2079664"></a>

## asio::basic_system_executor::on_work_started

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 333 · function

```
void asio::basic_system_executor::on_work_started() const
```

AST · строки 333–335

```
334 Пустое тело функции.
```

<a id="sym-2079665"></a>

## asio::basic_system_executor::on_work_finished

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 341 · function

```
void asio::basic_system_executor::on_work_finished() const
```

AST · строки 341–343

```
342 Пустое тело функции.
```

<a id="sym-2079666"></a>

## asio::basic_system_executor::dispatch

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 358 · prototype

```
void asio::basic_system_executor::dispatch(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078098)

Комментарий исходника

```
This function is used to ask the executor to execute the given function
object. The function object will always be executed inside this function.

@param f The function object to be called. The executor will make
a copy of the handler object as required. The function signature of the
function object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-2079667"></a>

## asio::basic_system_executor::post

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 374 · prototype

```
void asio::basic_system_executor::post(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078099)

Комментарий исходника

```
This function is used to ask the executor to execute the given function
object. The function object will never be executed inside this function.
Instead, it will be scheduled to run on an unspecified system thread pool.

@param f The function object to be called. The executor will make
a copy of the handler object as required. The function signature of the
function object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-2079668"></a>

## asio::basic_system_executor::defer

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 390 · prototype

```
void asio::basic_system_executor::defer(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078100)

Комментарий исходника

```
This function is used to ask the executor to execute the given function
object. The function object will never be executed inside this function.
Instead, it will be scheduled to run on an unspecified system thread pool.

@param f The function object to be called. The executor will make
a copy of the handler object as required. The function signature of the
function object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-2079669"></a>

## asio::basic_system_executor::basic_system_executor

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 397 · function

```
asio::basic_system_executor::basic_system_executor(const Allocator & a)
```

AST · строки 397–400

```
398 Инициализирует — : allocator_(a)
399 Пустое тело функции.
```

<a id="sym-2079670"></a>

## asio::basic_system_executor::do_execute

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 404 · prototype

```
void asio::basic_system_executor::do_execute(Function && f,execution::blocking_t::possibly_t) const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078094)

Комментарий исходника

```
Execution helper implementation for the possibly blocking property.
```

<a id="sym-2079671"></a>

## asio::basic_system_executor::do_execute

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 409 · prototype

```
void asio::basic_system_executor::do_execute(Function && f,execution::blocking_t::always_t) const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078095)

Комментарий исходника

```
Execution helper implementation for the always blocking property.
```

<a id="sym-2079672"></a>

## asio::basic_system_executor::do_execute

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 414 · prototype

```
void asio::basic_system_executor::do_execute(Function && f,execution::blocking_t::never_t) const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078096)

Комментарий исходника

```
Execution helper implementation for the never blocking property.
```

<a id="sym-2079673"></a>

## asio::traits::query_static_constexpr_member::value

Source/ThirdParty/asio/1.30.2/asio/system_executor.hpp, строка 580 · function

```
result_type asio::traits::query_static_constexpr_member::value()
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–583

```
582 Возвращает result_type()
```

<a id="sym-2079674"></a>

## asio::this_coro::executor_t::executor_t

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 29 · function

```
asio::this_coro::executor_t::executor_t()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-2079675"></a>

## asio::this_coro::cancellation_state_t::cancellation_state_t

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 40 · function

```
asio::this_coro::cancellation_state_t::cancellation_state_t()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-2079676"></a>

## asio::this_coro::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 84 · prototype

```
ASIO_NODISCARD unspecified asio::this_coro::reset_cancellation_state()
```

Реализация для этой записи пока не установлена.

<a id="sym-2079677"></a>

## asio::this_coro::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 109 · prototype

```
ASIO_NODISCARD unspecified asio::this_coro::reset_cancellation_state(Filter && filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079678"></a>

## asio::this_coro::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 136 · prototype

```
ASIO_NODISCARD unspecified asio::this_coro::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079679"></a>

## asio::this_coro::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 153 · prototype

```
ASIO_NODISCARD unspecified asio::this_coro::throw_if_cancelled()
```

Реализация для этой записи пока не установлена.

<a id="sym-2079680"></a>

## asio::this_coro::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 167 · prototype

```
ASIO_NODISCARD unspecified asio::this_coro::throw_if_cancelled(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079681"></a>

## asio::this_coro::reset_cancellation_state_0_t::reset_cancellation_state_0_t

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 173 · function

```
asio::this_coro::reset_cancellation_state_0_t::reset_cancellation_state_0_t()
```

AST · строки 173–175

```
174 Пустое тело функции.
```

<a id="sym-2079682"></a>

## asio::this_coro::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 179 · function

```
ASIO_NODISCARD reset_cancellation_state_0_t asio::this_coro::reset_cancellation_state()
```

Возвращает результат reset_cancellation_state_0_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает reset_cancellation_state_0_t()
```

<a id="sym-2079683"></a>

## asio::this_coro::reset_cancellation_state_1_t::reset_cancellation_state_1_t

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 188 · function

```
asio::this_coro::reset_cancellation_state_1_t::reset_cancellation_state_1_t(F && filt)
```

AST · строки 188–192

```
190 Инициализирует — : filter(static_cast<F&&>(filt))
191 Пустое тело функции.
```

<a id="sym-2079684"></a>

## asio::this_coro::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 200 · function

```
ASIO_NODISCARD reset_cancellation_state_1_t<decay_t<Filter>> asio::this_coro::reset_cancellation_state(Filter && filter)
```

AST · строки 200–204

```
202 Возвращает reset_cancellation_state_1_t<decay_t<Filter>>( static_cast<Filter&&>(filter))
```

<a id="sym-2079685"></a>

## asio::this_coro::reset_cancellation_state_2_t::reset_cancellation_state_2_t

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 210 · function

```
asio::this_coro::reset_cancellation_state_2_t::reset_cancellation_state_2_t(F1 && in_filt,F2 && out_filt)
```

AST · строки 210–215

```
212 Инициализирует — : in_filter(static_cast<F1&&>(in_filt)), out_filter(static_cast<F2&&>(out_filt))
214 Пустое тело функции.
```

<a id="sym-2079686"></a>

## asio::this_coro::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 224 · function

```
ASIO_NODISCARD reset_cancellation_state_2_t<decay_t<InFilter>,decay_t<OutFilter>> asio::this_coro::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 224–229

```
226 Возвращает reset_cancellation_state_2_t<decay_t<InFilter>, decay_t<OutFilter>>( static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
```

<a id="sym-2079687"></a>

## asio::this_coro::throw_if_cancelled_0_t::throw_if_cancelled_0_t

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 233 · function

```
asio::this_coro::throw_if_cancelled_0_t::throw_if_cancelled_0_t()
```

AST · строки 233–235

```
234 Пустое тело функции.
```

<a id="sym-2079688"></a>

## asio::this_coro::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 239 · function

```
ASIO_NODISCARD throw_if_cancelled_0_t asio::this_coro::throw_if_cancelled()
```

Возвращает результат throw_if_cancelled_0_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает throw_if_cancelled_0_t()
```

<a id="sym-2079689"></a>

## asio::this_coro::throw_if_cancelled_1_t::throw_if_cancelled_1_t

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 246 · function

```
asio::this_coro::throw_if_cancelled_1_t::throw_if_cancelled_1_t(bool val)
```

AST · строки 246–249

```
247 Инициализирует — : value(val)
248 Пустое тело функции.
```

<a id="sym-2079690"></a>

## asio::this_coro::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/this_coro.hpp, строка 255 · function

```
ASIO_NODISCARD throw_if_cancelled_1_t asio::this_coro::throw_if_cancelled(bool value)
```

Возвращает результат throw_if_cancelled_1_t с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает throw_if_cancelled_1_t(value)
```

<a id="sym-2079691"></a>

## asio::thread::thread

Source/ThirdParty/asio/1.30.2/asio/thread.hpp, строка 61 · function

```
asio::thread::thread(Function f)
```

AST · строки 61–64

```
62 Инициализирует — : impl_(f)
63 Пустое тело функции.
```

<a id="sym-2079692"></a>

## asio::thread::~thread

Source/ThirdParty/asio/1.30.2/asio/thread.hpp, строка 67 · function

```
asio::thread::~thread()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-2079693"></a>

## asio::thread::join

Source/ThirdParty/asio/1.30.2/asio/thread.hpp, строка 79 · function

```
void asio::thread::join()
```

Передаёт управление impl_.join без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает impl_.join()
```

<a id="sym-2079694"></a>

## asio::thread_pool::thread_pool

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 89 · prototype

```
ASIO_DECL asio::thread_pool::thread_pool()
```

Комментарий исходника

```
Constructs a pool with an automatically determined number of threads.
```

<a id="sym-2079695"></a>

## asio::thread_pool::thread_pool

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 93 · prototype

```
ASIO_DECL asio::thread_pool::thread_pool(std::size_t num_threads)
```

Комментарий исходника

```
Constructs a pool with a specified number of threads.
```

<a id="sym-2079696"></a>

## asio::thread_pool::~thread_pool

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 99 · prototype

```
ASIO_DECL asio::thread_pool::~thread_pool()
```

Комментарий исходника

```
Automatically stops and joins the pool, if not explicitly done beforehand.
```

<a id="sym-2079697"></a>

## asio::thread_pool::get_executor

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 102 · prototype

```
executor_type asio::thread_pool::get_executor()
```

[Разбор связанной реализации](symbols-2079.md#sym-2078101)

Комментарий исходника

```
Obtains the executor associated with the pool.
```

<a id="sym-2079698"></a>

## asio::thread_pool::executor

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 105 · prototype

```
executor_type asio::thread_pool::executor()
```

[Разбор связанной реализации](symbols-2079.md#sym-2078102)

Комментарий исходника

```
Obtains the executor associated with the pool.
```

<a id="sym-2079699"></a>

## asio::thread_pool::stop

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 112 · prototype

```
ASIO_DECL void asio::thread_pool::stop()
```

Комментарий исходника

```
This function stops the threads as soon as possible. As a result of calling
@c stop(), pending function objects may be never be invoked.
```

<a id="sym-2079700"></a>

## asio::thread_pool::attach

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 120 · prototype

```
ASIO_DECL void asio::thread_pool::attach()
```

Комментарий исходника

```
This function attaches the current thread to the pool so that it may be
used for executing submitted function objects. Blocks the calling thread
until the pool is stopped or joined and has no outstanding work.
```

<a id="sym-2079701"></a>

## asio::thread_pool::join

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 128 · prototype

```
ASIO_DECL void asio::thread_pool::join()
```

Комментарий исходника

```
This function blocks until the threads in the pool have completed. If @c
stop() is not called prior to @c join(), the @c join() call will wait
until the pool has no more outstanding work.
```

<a id="sym-2079702"></a>

## asio::thread_pool::wait

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 136 · prototype

```
ASIO_DECL void asio::thread_pool::wait()
```

Комментарий исходника

```
This function blocks until the threads in the pool have completed. If @c
stop() is not called prior to @c wait(), the @c wait() call will wait
until the pool has no more outstanding work.
```

<a id="sym-2079703"></a>

## asio::thread_pool::thread_pool

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 139 · prototype

```
asio::thread_pool::thread_pool(const thread_pool &)
```

Явное объявление · строки 139–139

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2079704"></a>

## asio::thread_pool::operator =

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 140 · prototype

```
thread_pool & asio::thread_pool::operator =(const thread_pool &)
```

Явное объявление · строки 140–140

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2079705"></a>

## asio::thread_pool::add_scheduler

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 145 · prototype

```
ASIO_DECL detail::scheduler & asio::thread_pool::add_scheduler(detail::scheduler * s)
```

Комментарий исходника

```
Helper function to create the underlying scheduler.
```

<a id="sym-2079706"></a>

## asio::thread_pool::basic_executor_type::basic_executor_type

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 163 · function

```
asio::thread_pool::basic_executor_type::basic_executor_type(const basic_executor_type & other)
```

AST · строки 163–171

```
164 Инициализирует — : pool_(other.pool_), allocator_(other.allocator_), bits_(other.bits_)
168 Если (Bits & outstanding_work_tracked)
169   Если (pool_)
170     Вызывает pool_->scheduler_.work_started()
```

<a id="sym-2079707"></a>

## asio::thread_pool::basic_executor_type::basic_executor_type

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 174 · function

```
asio::thread_pool::basic_executor_type::basic_executor_type(basic_executor_type && other)
```

AST · строки 174–181

```
175 Инициализирует — : pool_(other.pool_), allocator_(static_cast<Allocator&&>(other.allocator_)), bits_(other.bits_)
179 Если (Bits & outstanding_work_tracked)
180   Записывает в other.pool_ значение 0
```

<a id="sym-2079708"></a>

## asio::thread_pool::basic_executor_type::~basic_executor_type

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 184 · function

```
asio::thread_pool::basic_executor_type::~basic_executor_type()
```

AST · строки 184–189

```
186 Если (Bits & outstanding_work_tracked)
187   Если (pool_)
188     Вызывает pool_->scheduler_.work_finished()
```

<a id="sym-2079709"></a>

## asio::thread_pool::basic_executor_type::operator =

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 192 · prototype

```
basic_executor_type & asio::thread_pool::basic_executor_type::operator =(const basic_executor_type & other)
```

Комментарий исходника

```
Assignment operator.
```

<a id="sym-2079710"></a>

## asio::thread_pool::basic_executor_type::operator =

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 195 · prototype

```
basic_executor_type & asio::thread_pool::basic_executor_type::operator =(basic_executor_type && other)
```

Комментарий исходника

```
Move assignment operator.
```

<a id="sym-2079711"></a>

## asio::thread_pool::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 215 · function

```
basic_executor_type<Allocator,ASIO_UNSPECIFIED (Bits & ~blocking_mask)> asio::thread_pool::basic_executor_type::require(execution::blocking_t::possibly_t) const
```

AST · строки 215–219

```
217 Возвращает basic_executor_type<Allocator, Bits & ~blocking_mask>( pool_, allocator_, bits_ & ~blocking_mask)
```

<a id="sym-2079712"></a>

## asio::thread_pool::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 233 · function

```
basic_executor_type<Allocator,ASIO_UNSPECIFIED ((Bits & ~blocking_mask)|blocking_always)> asio::thread_pool::basic_executor_type::require(execution::blocking_t::always_t) const
```

AST · строки 233–238

```
235 Возвращает basic_executor_type<Allocator, ASIO_UNSPECIFIED((Bits & ~blocking_mask) | blocking_always)>( pool_, allocator_, bits_ & ~blocking_mask)
```

<a id="sym-2079713"></a>

## asio::thread_pool::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 252 · function

```
basic_executor_type<Allocator,ASIO_UNSPECIFIED (Bits & ~blocking_mask)> asio::thread_pool::basic_executor_type::require(execution::blocking_t::never_t) const
```

AST · строки 252–256

```
254 Возвращает basic_executor_type<Allocator, Bits & ~blocking_mask>( pool_, allocator_, (bits_ & ~blocking_mask) | blocking_never)
```

<a id="sym-2079714"></a>

## asio::thread_pool::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 268 · function

```
basic_executor_type asio::thread_pool::basic_executor_type::require(execution::relationship_t::fork_t) const
```

Возвращает результат basic_executor_type с аргументами pool_, allocator_, bits_ & ~relationship_continuation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–272

```
270 Возвращает basic_executor_type(pool_, allocator_, bits_ & ~relationship_continuation)
```

<a id="sym-2079715"></a>

## asio::thread_pool::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 284 · function

```
basic_executor_type asio::thread_pool::basic_executor_type::require(execution::relationship_t::continuation_t) const
```

Возвращает результат basic_executor_type с аргументами pool_, allocator_, bits_ | relationship_continuation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–289

```
287 Возвращает basic_executor_type(pool_, allocator_, bits_ | relationship_continuation)
```

<a id="sym-2079716"></a>

## asio::thread_pool::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 303 · function

```
basic_executor_type<Allocator,ASIO_UNSPECIFIED (Bits|outstanding_work_tracked)> asio::thread_pool::basic_executor_type::require(execution::outstanding_work_t::tracked_t) const
```

AST · строки 303–307

```
305 Возвращает basic_executor_type<Allocator, Bits | outstanding_work_tracked>( pool_, allocator_, bits_)
```

<a id="sym-2079717"></a>

## asio::thread_pool::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 321 · function

```
basic_executor_type<Allocator,ASIO_UNSPECIFIED (Bits & ~outstanding_work_tracked)> asio::thread_pool::basic_executor_type::require(execution::outstanding_work_t::untracked_t) const
```

AST · строки 321–325

```
323 Возвращает basic_executor_type<Allocator, Bits & ~outstanding_work_tracked>( pool_, allocator_, bits_)
```

<a id="sym-2079718"></a>

## asio::thread_pool::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 339 · function

```
basic_executor_type<OtherAllocator,Bits> asio::thread_pool::basic_executor_type::require(execution::allocator_t<OtherAllocator> a) const
```

AST · строки 339–343

```
341 Возвращает basic_executor_type<OtherAllocator, Bits>( pool_, a.value(), bits_)
```

<a id="sym-2079719"></a>

## asio::thread_pool::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 356 · function

```
basic_executor_type<std::allocator<void>,Bits> asio::thread_pool::basic_executor_type::require(execution::allocator_t<void>) const
```

AST · строки 356–360

```
358 Возвращает basic_executor_type<std::allocator<void>, Bits>( pool_, std::allocator<void>(), bits_)
```

<a id="sym-2079720"></a>

## asio::thread_pool::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 380 · function

```
execution::mapping_t asio::thread_pool::basic_executor_type::query(execution::mapping_t)
```

AST · строки 380–383

```
382 Возвращает execution::mapping.thread
```

<a id="sym-2079721"></a>

## asio::thread_pool::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 395 · function

```
thread_pool & asio::thread_pool::basic_executor_type::query(execution::context_t) const
```

Границы Ctags · строки 395–398

```
397 Возвращает *pool_
```

<a id="sym-2079722"></a>

## asio::thread_pool::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 411 · function

```
execution::blocking_t asio::thread_pool::basic_executor_type::query(execution::blocking_t) const
```

AST · строки 411–418

```
413 Возвращает (bits_ & blocking_never) ? execution::blocking_t(execution::blocking.never) : ((Bits & blocking_always) ? execution::blocking_t(execution::blocking.always) : execution::blocking_t(execution::blocking.possibly))
```

<a id="sym-2079723"></a>

## asio::thread_pool::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 431 · function

```
execution::relationship_t asio::thread_pool::basic_executor_type::query(execution::relationship_t) const
```

AST · строки 431–437

```
434 Возвращает (bits_ & relationship_continuation) ? execution::relationship_t(execution::relationship.continuation) : execution::relationship_t(execution::relationship.fork)
```

<a id="sym-2079724"></a>

## asio::thread_pool::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 450 · function

```
execution::outstanding_work_t asio::thread_pool::basic_executor_type::query(execution::outstanding_work_t)
```

AST · строки 450–456

```
453 Возвращает (Bits & outstanding_work_tracked) ? execution::outstanding_work_t(execution::outstanding_work.tracked) : execution::outstanding_work_t(execution::outstanding_work.untracked)
```

<a id="sym-2079725"></a>

## asio::thread_pool::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 469 · function

```
Allocator asio::thread_pool::basic_executor_type::query(execution::allocator_t<OtherAllocator>) const
```

AST · строки 469–473

```
472 Возвращает allocator_
```

<a id="sym-2079726"></a>

## asio::thread_pool::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 485 · function

```
Allocator asio::thread_pool::basic_executor_type::query(execution::allocator_t<void>) const
```

AST · строки 485–488

```
487 Возвращает allocator_
```

<a id="sym-2079727"></a>

## asio::thread_pool::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 500 · function

```
std::size_t asio::thread_pool::basic_executor_type::query(execution::occupancy_t) const
```

AST · строки 500–503

```
502 Возвращает static_cast<std::size_t>(pool_->num_threads_)
```

<a id="sym-2079728"></a>

## asio::thread_pool::basic_executor_type::running_in_this_thread

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 511 · prototype

```
bool asio::thread_pool::basic_executor_type::running_in_this_thread() const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078105)

Комментарий исходника

```
@return @c true if the current thread is running the thread pool. Otherwise
returns @c false.
```

<a id="sym-2079729"></a>

## asio::thread_pool::operator ==

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 517 · function

```
bool asio::thread_pool::operator ==(const basic_executor_type & a,const basic_executor_type & b)
```

AST · строки 517–523

```
520 Возвращает a.pool_ == b.pool_ && a.allocator_ == b.allocator_ && a.bits_ == b.bits_
```

<a id="sym-2079730"></a>

## asio::thread_pool::operator !=

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 529 · function

```
bool asio::thread_pool::operator !=(const basic_executor_type & a,const basic_executor_type & b)
```

AST · строки 529–535

```
532 Возвращает a.pool_ != b.pool_ || a.allocator_ != b.allocator_ || a.bits_ != b.bits_
```

<a id="sym-2079731"></a>

## asio::thread_pool::basic_executor_type::execute

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 539 · function

```
void asio::thread_pool::basic_executor_type::execute(Function && f) const
```

AST · строки 539–543

```
541 Вызывает this->do_execute(static_cast<Function&&>(f), integral_constant<bool, (Bits & blocking_always) != 0>())
```

<a id="sym-2079732"></a>

## asio::thread_pool::basic_executor_type::context

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 548 · prototype

```
thread_pool & asio::thread_pool::basic_executor_type::context() const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078108)

Комментарий исходника

```
Obtain the underlying execution context.
```

<a id="sym-2079733"></a>

## asio::thread_pool::basic_executor_type::on_work_started

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 556 · prototype

```
void asio::thread_pool::basic_executor_type::on_work_started() const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078109)

Комментарий исходника

```
This function is used to inform the thread pool that some work has begun.
This ensures that the thread pool's join() function will not return while
the work is underway.
```

<a id="sym-2079734"></a>

## asio::thread_pool::basic_executor_type::on_work_finished

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 564 · prototype

```
void asio::thread_pool::basic_executor_type::on_work_finished() const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078110)

Комментарий исходника

```
This function is used to inform the thread pool that some work has
finished. Once the count of unfinished work reaches zero, the thread
pool's join() function is permitted to exit.
```

<a id="sym-2079735"></a>

## asio::thread_pool::basic_executor_type::dispatch

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 581 · prototype

```
void asio::thread_pool::basic_executor_type::dispatch(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078111)

Комментарий исходника

```
This function is used to ask the thread pool to execute the given function
object. If the current thread belongs to the pool, @c dispatch() executes
the function before returning. Otherwise, the function will be scheduled
to run on the thread pool.

@param f The function object to be called. The executor will make
a copy of the handler object as required. The function signature of the
function object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-2079736"></a>

## asio::thread_pool::basic_executor_type::post

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 597 · prototype

```
void asio::thread_pool::basic_executor_type::post(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078112)

Комментарий исходника

```
This function is used to ask the thread pool to execute the given function
object. The function object will never be executed inside @c post().
Instead, it will be scheduled to run on the thread pool.

@param f The function object to be called. The executor will make
a copy of the handler object as required. The function signature of the
function object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-2079737"></a>

## asio::thread_pool::basic_executor_type::defer

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 617 · prototype

```
void asio::thread_pool::basic_executor_type::defer(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078113)

Комментарий исходника

```
This function is used to ask the thread pool to execute the given function
object. The function object will never be executed inside @c defer().
Instead, it will be scheduled to run on the thread pool.

If the current thread belongs to the thread pool, @c defer() will delay
scheduling the function object until the current thread returns control to
the pool.

@param f The function object to be called. The executor will make
a copy of the handler object as required. The function signature of the
function object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-2079738"></a>

## asio::thread_pool::basic_executor_type::basic_executor_type

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 625 · function

```
asio::thread_pool::basic_executor_type::basic_executor_type(thread_pool & p)
```

AST · строки 625–632

```
626 Инициализирует — : pool_(&p), allocator_(), bits_(0)
630 Если (Bits & outstanding_work_tracked)
631   Вызывает pool_->scheduler_.work_started()
```

<a id="sym-2079739"></a>

## asio::thread_pool::basic_executor_type::basic_executor_type

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 635 · function

```
asio::thread_pool::basic_executor_type::basic_executor_type(thread_pool * p,const Allocator & a,unsigned int bits)
```

AST · строки 635–644

```
637 Инициализирует — : pool_(p), allocator_(a), bits_(bits)
641 Если (Bits & outstanding_work_tracked)
642   Если (pool_)
643     Вызывает pool_->scheduler_.work_started()
```

<a id="sym-2079740"></a>

## asio::thread_pool::basic_executor_type::do_execute

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 648 · prototype

```
void asio::thread_pool::basic_executor_type::do_execute(Function && f,false_type) const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078106)

Комментарий исходника

```
Execution helper implementation for possibly and never blocking.
```

<a id="sym-2079741"></a>

## asio::thread_pool::basic_executor_type::do_execute

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 652 · prototype

```
void asio::thread_pool::basic_executor_type::do_execute(Function && f,true_type) const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078107)

Комментарий исходника

```
Execution helper implementation for always blocking.
```

<a id="sym-2079742"></a>

## asio::traits::query_static_constexpr_member::value

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 827 · function

```
result_type asio::traits::query_static_constexpr_member::value()
```

AST · строки 827–832

```
829 Возвращает (Bits & outstanding_work_tracked) ? execution::outstanding_work_t(execution::outstanding_work.tracked) : execution::outstanding_work_t(execution::outstanding_work.untracked)
```

<a id="sym-2079743"></a>

## asio::traits::query_static_constexpr_member::value

Source/ThirdParty/asio/1.30.2/asio/thread_pool.hpp, строка 851 · function

```
result_type asio::traits::query_static_constexpr_member::value()
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 851–854

```
853 Возвращает result_type()
```

<a id="sym-2079744"></a>

## asio::time_traits::now

Source/ThirdParty/asio/1.30.2/asio/time_traits.hpp, строка 44 · function

```
time_type asio::time_traits::now()
```

AST · строки 44–51

```
46 Ветка препроцессора — #if defined(BOOST_DATE_TIME_HAS_HIGH_PRECISION_CLOCK)
47   Возвращает boost::posix_time::microsec_clock::universal_time()
48   Ветка препроцессора — #else // defined(BOOST_DATE_TIME_HAS_HIGH_PRECISION_CLOCK)
49     Возвращает boost::posix_time::second_clock::universal_time()
```

<a id="sym-2079745"></a>

## asio::time_traits::add

Source/ThirdParty/asio/1.30.2/asio/time_traits.hpp, строка 54 · function

```
time_type asio::time_traits::add(const time_type & t,const duration_type & d)
```

AST · строки 54–57

```
56 Возвращает t + d
```

<a id="sym-2079746"></a>

## asio::time_traits::subtract

Source/ThirdParty/asio/1.30.2/asio/time_traits.hpp, строка 60 · function

```
duration_type asio::time_traits::subtract(const time_type & t1,const time_type & t2)
```

AST · строки 60–63

```
62 Возвращает t1 - t2
```

<a id="sym-2079747"></a>

## asio::time_traits::less_than

Source/ThirdParty/asio/1.30.2/asio/time_traits.hpp, строка 66 · function

```
bool asio::time_traits::less_than(const time_type & t1,const time_type & t2)
```

Результат определяет оператор < для левого операнда t1 и правого операнда t2.

AST · строки 66–69

```
68 Возвращает t1 < t2
```

<a id="sym-2079748"></a>

## asio::time_traits::to_posix_duration

Source/ThirdParty/asio/1.30.2/asio/time_traits.hpp, строка 72 · function

```
boost::posix_time::time_duration asio::time_traits::to_posix_duration(const duration_type & d)
```

AST · строки 72–76

```
75 Возвращает d
```

<a id="sym-2079749"></a>

## asio::detail::query_static_constexpr_member_trait::value

Source/ThirdParty/asio/1.30.2/asio/traits/query_static_constexpr_member.hpp, строка 73 · function

```
result_type asio::detail::query_static_constexpr_member_trait::value()
```

Возвращает результат T::query с аргументами Property{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает T::query(Property{})
```

<a id="sym-2079750"></a>

## asio::detail::static_query_trait::value

Source/ThirdParty/asio/1.30.2/asio/traits/static_query.hpp, строка 76 · function

```
result_type asio::detail::static_query_trait::value()
```

AST · строки 76–79

```
78 Возвращает decay_t<Property>::template static_query_v<T>
```

<a id="sym-2079751"></a>

## asio::detail::static_require_test

Source/ThirdParty/asio/1.30.2/asio/traits/static_require.hpp, строка 69 · prototype

```
false_type asio::detail::static_require_test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079752"></a>

## asio::detail::static_require_test

Source/ThirdParty/asio/1.30.2/asio/traits/static_require.hpp, строка 72 · prototype

```
true_type asio::detail::static_require_test(T *,Property *,enable_if_t<Property::value ()==traits::static_query<T,Property>::value ()> * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079753"></a>

## asio::detail::static_require_concept_test

Source/ThirdParty/asio/1.30.2/asio/traits/static_require_concept.hpp, строка 69 · prototype

```
false_type asio::detail::static_require_concept_test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079754"></a>

## asio::detail::static_require_concept_test

Source/ThirdParty/asio/1.30.2/asio/traits/static_require_concept.hpp, строка 72 · prototype

```
true_type asio::detail::static_require_concept_test(T *,Property *,enable_if_t<Property::value ()==traits::static_query<T,Property>::value ()> * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079755"></a>

## asio::use_awaitable_t::use_awaitable_t

Source/ThirdParty/asio/1.30.2/asio/use_awaitable.hpp, строка 56 · function

```
asio::use_awaitable_t::use_awaitable_t(detail::source_location location=detail::source_location::current ())
```

Границы Ctags · строки 56–75

```
74 Пустое тело функции.
```

<a id="sym-2079756"></a>

## asio::use_awaitable_t::use_awaitable_t

Source/ThirdParty/asio/1.30.2/asio/use_awaitable.hpp, строка 78 · function

```
asio::use_awaitable_t::use_awaitable_t(const char * file_name,int line,const char * function_name)
```

Границы Ctags · строки 78–91

```
86 Ветка препроцессора — #if !defined(ASIO_ENABLE_HANDLER_TRACKING)
87   Операция — (void)file_name
88   Операция — (void)line
89   Операция — (void)function_name
```

<a id="sym-2079757"></a>

## asio::use_awaitable_t::executor_with_default::executor_with_default

Source/ThirdParty/asio/1.30.2/asio/use_awaitable.hpp, строка 103 · function

```
asio::use_awaitable_t::executor_with_default::executor_with_default(const InnerExecutor1 & ex,constraint_t<conditional_t<!is_same<InnerExecutor1,executor_with_default>::value,is_convertible<InnerExecutor1,InnerExecutor>,false_type>::value>=0)
```

AST · строки 103–113

```
111 Инициализирует — : InnerExecutor(ex)
112 Пустое тело функции.
```

<a id="sym-2079758"></a>

## asio::use_awaitable_t::as_default_on

Source/ThirdParty/asio/1.30.2/asio/use_awaitable.hpp, строка 128 · function

```
decay_t<T>::rebind_executor::other asio::use_awaitable_t::as_default_on(T && object)
```

AST с фрагментами · строки 128–133

```
130 Возвращает typename decay_t<T>::template rebind_executor< executor_with_default<typename decay_t<T>::executor_type> >::other(static_cast<T&&>(object))
```

<a id="sym-2079759"></a>

## asio::use_future_t::use_future_t

Source/ThirdParty/asio/1.30.2/asio/use_future.hpp, строка 66 · function

```
asio::use_future_t::use_future_t()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-2079760"></a>

## asio::use_future_t::use_future_t

Source/ThirdParty/asio/1.30.2/asio/use_future.hpp, строка 71 · function

```
asio::use_future_t::use_future_t(const Allocator & allocator)
```

AST · строки 71–74

```
72 Инициализирует — : allocator_(allocator)
73 Пустое тело функции.
```

<a id="sym-2079761"></a>

## asio::use_future_t::operator []

Source/ThirdParty/asio/1.30.2/asio/use_future.hpp, строка 79 · function

```
use_future_t<OtherAllocator> asio::use_future_t::operator [](const OtherAllocator & allocator) const
```

AST · строки 79–82

```
81 Возвращает use_future_t<OtherAllocator>(allocator)
```

<a id="sym-2079762"></a>

## asio::use_future_t::rebind

Source/ThirdParty/asio/1.30.2/asio/use_future.hpp, строка 87 · function

```
use_future_t<OtherAllocator> asio::use_future_t::rebind(const OtherAllocator & allocator) const
```

AST · строки 87–90

```
89 Возвращает use_future_t<OtherAllocator>(allocator)
```

<a id="sym-2079763"></a>

## asio::use_future_t::get_allocator

Source/ThirdParty/asio/1.30.2/asio/use_future.hpp, строка 93 · function

```
allocator_type asio::use_future_t::get_allocator() const
```

AST · строки 93–96

```
95 Возвращает allocator_
```

<a id="sym-2079764"></a>

## asio::use_future_t::operator ()

Source/ThirdParty/asio/1.30.2/asio/use_future.hpp, строка 121 · prototype

```
unspecified asio::use_future_t::operator ()(Function && f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2079765"></a>

## asio::use_future_t::std_allocator_void::std_allocator_void

Source/ThirdParty/asio/1.30.2/asio/use_future.hpp, строка 128 · function

```
asio::use_future_t::std_allocator_void::std_allocator_void()
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-2079766"></a>

## asio::use_future_t::std_allocator_void::operator std::allocator<void>

Source/ThirdParty/asio/1.30.2/asio/use_future.hpp, строка 132 · function

```
asio::use_future_t::std_allocator_void::operator std::allocator<void>() const
```

Границы Ctags · строки 132–135

```
134 Возвращает std::allocator<void>()
```

<a id="sym-2079767"></a>

## asio::executor_arg_t::executor_arg_t

Source/ThirdParty/asio/1.30.2/asio/uses_executor.hpp, строка 37 · function

```
asio::executor_arg_t::executor_arg_t()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-2079768"></a>

## asio::wait_traits::to_wait_duration

Source/ThirdParty/asio/1.30.2/asio/wait_traits.hpp, строка 30 · function

```
Clock::duration asio::wait_traits::to_wait_duration(const typename Clock::duration & d)
```

AST · строки 30–34

```
33 Возвращает d
```

<a id="sym-2079769"></a>

## asio::wait_traits::to_wait_duration

Source/ThirdParty/asio/1.30.2/asio/wait_traits.hpp, строка 40 · function

```
Clock::duration asio::wait_traits::to_wait_duration(const typename Clock::time_point & t)
```

AST · строки 40–49

```
43 Объявляет — typename Clock::time_point now = Clock::now();
44 Если (now + (Clock::duration::max)() < t)
45   Возвращает (Clock::duration::max)()
46 Если (now + (Clock::duration::min)() > t)
47   Возвращает (Clock::duration::min)()
48 Возвращает t - now
```

<a id="sym-2079770"></a>

## asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 84 · function

```
asio::windows::basic_object_handle::basic_object_handle(const executor_type & ex)
```

AST · строки 84–87

```
85 Инициализирует — : impl_(0, ex)
86 Пустое тело функции.
```

<a id="sym-2079771"></a>

## asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 98 · function

```
asio::windows::basic_object_handle::basic_object_handle(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 98–105

```
103 Инициализирует — : impl_(0, 0, context)
104 Пустое тело функции.
```

<a id="sym-2079772"></a>

## asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 120 · function

```
asio::windows::basic_object_handle::basic_object_handle(const executor_type & ex,const native_handle_type & native_handle)
```

AST · строки 120–127

```
122 Инициализирует — : impl_(0, ex)
124 Объявляет — asio::error_code ec;
125 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_handle, ec)
126 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2079773"></a>

## asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 143 · function

```
asio::windows::basic_object_handle::basic_object_handle(ExecutionContext & context,const native_handle_type & native_handle,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 143–153

```
148 Инициализирует — : impl_(0, 0, context)
150 Объявляет — asio::error_code ec;
151 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_handle, ec)
152 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2079774"></a>

## asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 166 · function

```
asio::windows::basic_object_handle::basic_object_handle(basic_object_handle && other)
```

AST · строки 166–169

```
167 Инициализирует — : impl_(std::move(other.impl_))
168 Пустое тело функции.
```

<a id="sym-2079775"></a>

## asio::windows::basic_object_handle::operator =

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 182 · function

```
basic_object_handle & asio::windows::basic_object_handle::operator =(basic_object_handle && other)
```

Границы Ctags · строки 182–186

```
184 Записывает в impl_ значение std::move(other.impl_)
185 Возвращает *this
```

<a id="sym-2079776"></a>

## asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 204 · function

```
asio::windows::basic_object_handle::basic_object_handle(basic_object_handle<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 204–211

```
209 Инициализирует — : impl_(std::move(other.impl_))
210 Пустое тело функции.
```

<a id="sym-2079777"></a>

## asio::windows::basic_object_handle::operator =

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 228 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_object_handle &> asio::windows::basic_object_handle::operator =(basic_object_handle<Executor1> && other)
```

AST · строки 228–232

```
230 Записывает в impl_ значение std::move(other.impl_)
231 Возвращает *this
```

<a id="sym-2079778"></a>

## asio::windows::basic_object_handle::get_executor

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 235 · function

```
const executor_type & asio::windows::basic_object_handle::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 235–238

```
237 Возвращает impl_.get_executor()
```

<a id="sym-2079779"></a>

## asio::windows::basic_object_handle::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 249 · function

```
lowest_layer_type & asio::windows::basic_object_handle::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 249–252

```
251 Возвращает *this
```

<a id="sym-2079780"></a>

## asio::windows::basic_object_handle::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 263 · function

```
const lowest_layer_type & asio::windows::basic_object_handle::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 263–266

```
265 Возвращает *this
```

<a id="sym-2079781"></a>

## asio::windows::basic_object_handle::assign

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 276 · function

```
void asio::windows::basic_object_handle::assign(const native_handle_type & handle)
```

AST · строки 276–281

```
278 Объявляет — asio::error_code ec;
279 Вызывает impl_.get_service().assign(impl_.get_implementation(), handle, ec)
280 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2079782"></a>

## asio::windows::basic_object_handle::assign

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 291 · function

```
ASIO_SYNC_OP_VOID asio::windows::basic_object_handle::assign(const native_handle_type & handle,asio::error_code & ec)
```

AST · строки 291–296

```
294 Вызывает impl_.get_service().assign(impl_.get_implementation(), handle, ec)
295 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079783"></a>

## asio::windows::basic_object_handle::is_open

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 299 · function

```
bool asio::windows::basic_object_handle::is_open() const
```

AST · строки 299–302

```
301 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-2079784"></a>

## asio::windows::basic_object_handle::close

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 312 · function

```
void asio::windows::basic_object_handle::close()
```

AST · строки 312–317

```
314 Объявляет — asio::error_code ec;
315 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
316 Вызывает asio::detail::throw_error(ec, "close")
```

<a id="sym-2079785"></a>

## asio::windows::basic_object_handle::close

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 327 · function

```
ASIO_SYNC_OP_VOID asio::windows::basic_object_handle::close(asio::error_code & ec)
```

AST · строки 327–331

```
329 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
330 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079786"></a>

## asio::windows::basic_object_handle::native_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 339 · function

```
native_handle_type asio::windows::basic_object_handle::native_handle()
```

AST · строки 339–342

```
341 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-2079787"></a>

## asio::windows::basic_object_handle::cancel

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 352 · function

```
void asio::windows::basic_object_handle::cancel()
```

AST · строки 352–357

```
354 Объявляет — asio::error_code ec;
355 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
356 Вызывает asio::detail::throw_error(ec, "cancel")
```

<a id="sym-2079788"></a>

## asio::windows::basic_object_handle::cancel

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 367 · function

```
ASIO_SYNC_OP_VOID asio::windows::basic_object_handle::cancel(asio::error_code & ec)
```

AST · строки 367–371

```
369 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
370 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079789"></a>

## asio::windows::basic_object_handle::wait

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 381 · function

```
void asio::windows::basic_object_handle::wait()
```

AST · строки 381–386

```
383 Объявляет — asio::error_code ec;
384 Вызывает impl_.get_service().wait(impl_.get_implementation(), ec)
385 Вызывает asio::detail::throw_error(ec, "wait")
```

<a id="sym-2079790"></a>

## asio::windows::basic_object_handle::wait

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 396 · function

```
void asio::windows::basic_object_handle::wait(asio::error_code & ec)
```

AST · строки 396–399

```
398 Вызывает impl_.get_service().wait(impl_.get_implementation(), ec)
```

<a id="sym-2079791"></a>

## asio::windows::basic_object_handle::async_wait

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 426 · function

```
decltype(async_initiate<WaitToken,void (asio::error_code)> (declval<initiate_async_wait> (),token)) asio::windows::basic_object_handle::async_wait(WaitToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 426–434

```
432 Возвращает async_initiate<WaitToken, void (asio::error_code)>( initiate_async_wait(this), token)
```

<a id="sym-2079792"></a>

## asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 438 · prototype

```
asio::windows::basic_object_handle::basic_object_handle(const basic_object_handle &)
```

Явное объявление · строки 438–438

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2079793"></a>

## asio::windows::basic_object_handle::operator =

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 439 · prototype

```
basic_object_handle & asio::windows::basic_object_handle::operator =(const basic_object_handle &)
```

Явное объявление · строки 439–439

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2079794"></a>

## asio::windows::basic_object_handle::initiate_async_wait::initiate_async_wait

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 446 · function

```
asio::windows::basic_object_handle::initiate_async_wait::initiate_async_wait(basic_object_handle * self)
```

AST · строки 446–449

```
447 Инициализирует — : self_(self)
448 Пустое тело функции.
```

<a id="sym-2079795"></a>

## asio::windows::basic_object_handle::initiate_async_wait::get_executor

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 451 · function

```
const executor_type & asio::windows::basic_object_handle::initiate_async_wait::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 451–454

```
453 Возвращает self_->get_executor()
```

<a id="sym-2079796"></a>

## asio::windows::basic_object_handle::initiate_async_wait::operator ()

Source/ThirdParty/asio/1.30.2/asio/windows/basic_object_handle.hpp, строка 457 · function

```
void asio::windows::basic_object_handle::initiate_async_wait::operator ()(WaitHandler && handler) const
```

AST с фрагментами · строки 457–467

```
461 Вызывает ASIO_WAIT_HANDLER_CHECK(WaitHandler, handler)
461 Операция — type_check
463 Объявляет — detail::non_const_lvalue<WaitHandler> handler2(handler);
464 Вызывает self_->impl_.get_service().async_wait( self_->impl_.get_implementation(), handler2.value, self_->impl_.get_executor())
```

<a id="sym-2079797"></a>

## asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 84 · function

```
asio::windows::basic_overlapped_handle::basic_overlapped_handle(const executor_type & ex)
```

AST · строки 84–87

```
85 Инициализирует — : impl_(0, ex)
86 Пустое тело функции.
```

<a id="sym-2079798"></a>

## asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 98 · function

```
asio::windows::basic_overlapped_handle::basic_overlapped_handle(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 98–105

```
103 Инициализирует — : impl_(0, 0, context)
104 Пустое тело функции.
```

<a id="sym-2079799"></a>

## asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 120 · function

```
asio::windows::basic_overlapped_handle::basic_overlapped_handle(const executor_type & ex,const native_handle_type & native_handle)
```

AST · строки 120–127

```
122 Инициализирует — : impl_(0, ex)
124 Объявляет — asio::error_code ec;
125 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_handle, ec)
126 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2079800"></a>

## asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 143 · function

```
asio::windows::basic_overlapped_handle::basic_overlapped_handle(ExecutionContext & context,const native_handle_type & native_handle,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 143–153

```
148 Инициализирует — : impl_(0, 0, context)
150 Объявляет — asio::error_code ec;
151 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_handle, ec)
152 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2079801"></a>

## asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 166 · function

```
asio::windows::basic_overlapped_handle::basic_overlapped_handle(basic_overlapped_handle && other)
```

AST · строки 166–169

```
167 Инициализирует — : impl_(std::move(other.impl_))
168 Пустое тело функции.
```

<a id="sym-2079802"></a>

## asio::windows::basic_overlapped_handle::operator =

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 182 · function

```
basic_overlapped_handle & asio::windows::basic_overlapped_handle::operator =(basic_overlapped_handle && other)
```

Границы Ctags · строки 182–186

```
184 Записывает в impl_ значение std::move(other.impl_)
185 Возвращает *this
```

<a id="sym-2079803"></a>

## asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 205 · function

```
asio::windows::basic_overlapped_handle::basic_overlapped_handle(basic_overlapped_handle<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 205–212

```
210 Инициализирует — : impl_(std::move(other.impl_))
211 Пустое тело функции.
```

<a id="sym-2079804"></a>

## asio::windows::basic_overlapped_handle::operator =

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 229 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_overlapped_handle &> asio::windows::basic_overlapped_handle::operator =(basic_overlapped_handle<Executor1> && other)
```

AST · строки 229–233

```
231 Записывает в impl_ значение std::move(other.impl_)
232 Возвращает *this
```

<a id="sym-2079805"></a>

## asio::windows::basic_overlapped_handle::get_executor

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 236 · function

```
const executor_type & asio::windows::basic_overlapped_handle::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 236–239

```
238 Возвращает impl_.get_executor()
```

<a id="sym-2079806"></a>

## asio::windows::basic_overlapped_handle::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 250 · function

```
lowest_layer_type & asio::windows::basic_overlapped_handle::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 250–253

```
252 Возвращает *this
```

<a id="sym-2079807"></a>

## asio::windows::basic_overlapped_handle::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 264 · function

```
const lowest_layer_type & asio::windows::basic_overlapped_handle::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 264–267

```
266 Возвращает *this
```

<a id="sym-2079808"></a>

## asio::windows::basic_overlapped_handle::assign

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 277 · function

```
void asio::windows::basic_overlapped_handle::assign(const native_handle_type & handle)
```

AST · строки 277–282

```
279 Объявляет — asio::error_code ec;
280 Вызывает impl_.get_service().assign(impl_.get_implementation(), handle, ec)
281 Вызывает asio::detail::throw_error(ec, "assign")
```

<a id="sym-2079809"></a>

## asio::windows::basic_overlapped_handle::assign

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 292 · function

```
ASIO_SYNC_OP_VOID asio::windows::basic_overlapped_handle::assign(const native_handle_type & handle,asio::error_code & ec)
```

AST · строки 292–297

```
295 Вызывает impl_.get_service().assign(impl_.get_implementation(), handle, ec)
296 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079810"></a>

## asio::windows::basic_overlapped_handle::is_open

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 300 · function

```
bool asio::windows::basic_overlapped_handle::is_open() const
```

AST · строки 300–303

```
302 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-2079811"></a>

## asio::windows::basic_overlapped_handle::close

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 313 · function

```
void asio::windows::basic_overlapped_handle::close()
```

AST · строки 313–318

```
315 Объявляет — asio::error_code ec;
316 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
317 Вызывает asio::detail::throw_error(ec, "close")
```

<a id="sym-2079812"></a>

## asio::windows::basic_overlapped_handle::close

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 328 · function

```
ASIO_SYNC_OP_VOID asio::windows::basic_overlapped_handle::close(asio::error_code & ec)
```

AST · строки 328–332

```
330 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
331 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079813"></a>

## asio::windows::basic_overlapped_handle::release

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 353 · function

```
native_handle_type asio::windows::basic_overlapped_handle::release()
```

AST · строки 353–360

```
355 Объявляет — asio::error_code ec;
356 Объявляет — native_handle_type s = impl_.get_service().release( impl_.get_implementation(), ec);
358 Вызывает asio::detail::throw_error(ec, "release")
359 Возвращает s
```

<a id="sym-2079814"></a>

## asio::windows::basic_overlapped_handle::release

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 381 · function

```
native_handle_type asio::windows::basic_overlapped_handle::release(asio::error_code & ec)
```

AST · строки 381–384

```
383 Возвращает impl_.get_service().release(impl_.get_implementation(), ec)
```

<a id="sym-2079815"></a>

## asio::windows::basic_overlapped_handle::native_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 392 · function

```
native_handle_type asio::windows::basic_overlapped_handle::native_handle()
```

AST · строки 392–395

```
394 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-2079816"></a>

## asio::windows::basic_overlapped_handle::cancel

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 405 · function

```
void asio::windows::basic_overlapped_handle::cancel()
```

AST · строки 405–410

```
407 Объявляет — asio::error_code ec;
408 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
409 Вызывает asio::detail::throw_error(ec, "cancel")
```

<a id="sym-2079817"></a>

## asio::windows::basic_overlapped_handle::cancel

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 420 · function

```
ASIO_SYNC_OP_VOID asio::windows::basic_overlapped_handle::cancel(asio::error_code & ec)
```

AST · строки 420–424

```
422 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
423 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2079818"></a>

## asio::windows::basic_overlapped_handle::~basic_overlapped_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 432 · function

```
asio::windows::basic_overlapped_handle::~basic_overlapped_handle()
```

AST · строки 432–434

```
433 Пустое тело функции.
```

<a id="sym-2079819"></a>

## asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 441 · prototype

```
asio::windows::basic_overlapped_handle::basic_overlapped_handle(const basic_overlapped_handle &)
```

Явное объявление · строки 441–441

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2079820"></a>

## asio::windows::basic_overlapped_handle::operator =

Source/ThirdParty/asio/1.30.2/asio/windows/basic_overlapped_handle.hpp, строка 442 · prototype

```
basic_overlapped_handle & asio::windows::basic_overlapped_handle::operator =(const basic_overlapped_handle &)
```

Явное объявление · строки 442–442

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2079821"></a>

## asio::windows::basic_random_access_handle::basic_random_access_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 74 · function

```
asio::windows::basic_random_access_handle::basic_random_access_handle(const executor_type & ex)
```

AST · строки 74–77

```
75 Инициализирует — : basic_overlapped_handle<Executor>(ex)
76 Пустое тело функции.
```

<a id="sym-2079822"></a>

## asio::windows::basic_random_access_handle::basic_random_access_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 90 · function

```
asio::windows::basic_random_access_handle::basic_random_access_handle(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 90–97

```
95 Инициализирует — : basic_overlapped_handle<Executor>(context)
96 Пустое тело функции.
```

<a id="sym-2079823"></a>

## asio::windows::basic_random_access_handle::basic_random_access_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 112 · function

```
asio::windows::basic_random_access_handle::basic_random_access_handle(const executor_type & ex,const native_handle_type & handle)
```

AST · строки 112–116

```
114 Инициализирует — : basic_overlapped_handle<Executor>(ex, handle)
115 Пустое тело функции.
```

<a id="sym-2079824"></a>

## asio::windows::basic_random_access_handle::basic_random_access_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 132 · function

```
asio::windows::basic_random_access_handle::basic_random_access_handle(ExecutionContext & context,const native_handle_type & handle,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 132–139

```
137 Инициализирует — : basic_overlapped_handle<Executor>(context, handle)
138 Пустое тело функции.
```

<a id="sym-2079825"></a>

## asio::windows::basic_random_access_handle::basic_random_access_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 152 · function

```
asio::windows::basic_random_access_handle::basic_random_access_handle(basic_random_access_handle && other)
```

AST · строки 152–155

```
153 Инициализирует — : basic_overlapped_handle<Executor>(std::move(other))
154 Пустое тело функции.
```

<a id="sym-2079826"></a>

## asio::windows::basic_random_access_handle::operator =

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 169 · function

```
basic_random_access_handle & asio::windows::basic_random_access_handle::operator =(basic_random_access_handle && other)
```

Границы Ctags · строки 169–173

```
171 Вызывает basic_overlapped_handle<Executor>::operator=(std::move(other))
172 Возвращает *this
```

<a id="sym-2079827"></a>

## asio::windows::basic_random_access_handle::basic_random_access_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 188 · function

```
asio::windows::basic_random_access_handle::basic_random_access_handle(basic_random_access_handle<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 188–195

```
193 Инициализирует — : basic_overlapped_handle<Executor>(std::move(other))
194 Пустое тело функции.
```

<a id="sym-2079828"></a>

## asio::windows::basic_random_access_handle::operator =

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 214 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_random_access_handle &> asio::windows::basic_random_access_handle::operator =(basic_random_access_handle<Executor1> && other)
```

AST · строки 214–218

```
216 Вызывает basic_overlapped_handle<Executor>::operator=(std::move(other))
217 Возвращает *this
```

<a id="sym-2079829"></a>

## asio::windows::basic_random_access_handle::write_some_at

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 250 · function

```
std::size_t asio::windows::basic_random_access_handle::write_some_at(uint64_t offset,const ConstBufferSequence & buffers)
```

AST · строки 250–258

```
253 Объявляет — asio::error_code ec;
254 Объявляет — std::size_t s = this->impl_.get_service().write_some_at( this->impl_.get_implementation(), offset, buffers, ec);
256 Вызывает asio::detail::throw_error(ec, "write_some_at")
257 Возвращает s
```

<a id="sym-2079830"></a>

## asio::windows::basic_random_access_handle::write_some_at

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 279 · function

```
std::size_t asio::windows::basic_random_access_handle::write_some_at(uint64_t offset,const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 279–284

```
282 Возвращает this->impl_.get_service().write_some_at( this->impl_.get_implementation(), offset, buffers, ec)
```

<a id="sym-2079831"></a>

## asio::windows::basic_random_access_handle::async_write_some_at

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 342 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_write_some_at> (),token,offset,buffers)) asio::windows::basic_random_access_handle::async_write_some_at(uint64_t offset,const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 342–352

```
349 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_write_some_at(this), token, offset, buffers)
```

<a id="sym-2079832"></a>

## asio::windows::basic_random_access_handle::read_some_at

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 385 · function

```
std::size_t asio::windows::basic_random_access_handle::read_some_at(uint64_t offset,const MutableBufferSequence & buffers)
```

AST · строки 385–393

```
388 Объявляет — asio::error_code ec;
389 Объявляет — std::size_t s = this->impl_.get_service().read_some_at( this->impl_.get_implementation(), offset, buffers, ec);
391 Вызывает asio::detail::throw_error(ec, "read_some_at")
392 Возвращает s
```

<a id="sym-2079833"></a>

## asio::windows::basic_random_access_handle::read_some_at

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 415 · function

```
std::size_t asio::windows::basic_random_access_handle::read_some_at(uint64_t offset,const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 415–420

```
418 Возвращает this->impl_.get_service().read_some_at( this->impl_.get_implementation(), offset, buffers, ec)
```

<a id="sym-2079834"></a>

## asio::windows::basic_random_access_handle::async_read_some_at

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 479 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_read_some_at> (),token,offset,buffers)) asio::windows::basic_random_access_handle::async_read_some_at(uint64_t offset,const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 479–489

```
486 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_read_some_at(this), token, offset, buffers)
```

<a id="sym-2079835"></a>

## asio::windows::basic_random_access_handle::initiate_async_write_some_at::initiate_async_write_some_at

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 497 · function

```
asio::windows::basic_random_access_handle::initiate_async_write_some_at::initiate_async_write_some_at(basic_random_access_handle * self)
```

AST · строки 497–500

```
498 Инициализирует — : self_(self)
499 Пустое тело функции.
```

<a id="sym-2079836"></a>

## asio::windows::basic_random_access_handle::initiate_async_write_some_at::get_executor

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 502 · function

```
const executor_type & asio::windows::basic_random_access_handle::initiate_async_write_some_at::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 502–505

```
504 Возвращает self_->get_executor()
```

<a id="sym-2079837"></a>

## asio::windows::basic_random_access_handle::initiate_async_write_some_at::operator ()

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 508 · function

```
void asio::windows::basic_random_access_handle::initiate_async_write_some_at::operator ()(WriteHandler && handler,uint64_t offset,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 508–519

```
513 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
513 Операция — type_check
515 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
516 Вызывает self_->impl_.get_service().async_write_some_at( self_->impl_.get_implementation(), offset, buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2079838"></a>

## asio::windows::basic_random_access_handle::initiate_async_read_some_at::initiate_async_read_some_at

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 530 · function

```
asio::windows::basic_random_access_handle::initiate_async_read_some_at::initiate_async_read_some_at(basic_random_access_handle * self)
```

AST · строки 530–533

```
531 Инициализирует — : self_(self)
532 Пустое тело функции.
```

<a id="sym-2079839"></a>

## asio::windows::basic_random_access_handle::initiate_async_read_some_at::get_executor

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 535 · function

```
const executor_type & asio::windows::basic_random_access_handle::initiate_async_read_some_at::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 535–538

```
537 Возвращает self_->get_executor()
```

<a id="sym-2079840"></a>

## asio::windows::basic_random_access_handle::initiate_async_read_some_at::operator ()

Source/ThirdParty/asio/1.30.2/asio/windows/basic_random_access_handle.hpp, строка 541 · function

```
void asio::windows::basic_random_access_handle::initiate_async_read_some_at::operator ()(ReadHandler && handler,uint64_t offset,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 541–552

```
546 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
546 Операция — type_check
548 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
549 Вызывает self_->impl_.get_service().async_read_some_at( self_->impl_.get_implementation(), offset, buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2079841"></a>

## asio::windows::basic_stream_handle::basic_stream_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 77 · function

```
asio::windows::basic_stream_handle::basic_stream_handle(const executor_type & ex)
```

AST · строки 77–80

```
78 Инициализирует — : basic_overlapped_handle<Executor>(ex)
79 Пустое тело функции.
```

<a id="sym-2079842"></a>

## asio::windows::basic_stream_handle::basic_stream_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 93 · function

```
asio::windows::basic_stream_handle::basic_stream_handle(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 93–100

```
98 Инициализирует — : basic_overlapped_handle<Executor>(context)
99 Пустое тело функции.
```

<a id="sym-2079843"></a>

## asio::windows::basic_stream_handle::basic_stream_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 115 · function

```
asio::windows::basic_stream_handle::basic_stream_handle(const executor_type & ex,const native_handle_type & handle)
```

AST · строки 115–118

```
116 Инициализирует — : basic_overlapped_handle<Executor>(ex, handle)
117 Пустое тело функции.
```

<a id="sym-2079844"></a>

## asio::windows::basic_stream_handle::basic_stream_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 134 · function

```
asio::windows::basic_stream_handle::basic_stream_handle(ExecutionContext & context,const native_handle_type & handle,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 134–141

```
139 Инициализирует — : basic_overlapped_handle<Executor>(context, handle)
140 Пустое тело функции.
```

<a id="sym-2079845"></a>

## asio::windows::basic_stream_handle::basic_stream_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 154 · function

```
asio::windows::basic_stream_handle::basic_stream_handle(basic_stream_handle && other)
```

AST · строки 154–157

```
155 Инициализирует — : basic_overlapped_handle<Executor>(std::move(other))
156 Пустое тело функции.
```

<a id="sym-2079846"></a>

## asio::windows::basic_stream_handle::operator =

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 170 · function

```
basic_stream_handle & asio::windows::basic_stream_handle::operator =(basic_stream_handle && other)
```

Границы Ctags · строки 170–174

```
172 Вызывает basic_overlapped_handle<Executor>::operator=(std::move(other))
173 Возвращает *this
```

<a id="sym-2079847"></a>

## asio::windows::basic_stream_handle::basic_stream_handle

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 188 · function

```
asio::windows::basic_stream_handle::basic_stream_handle(basic_stream_handle<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 188–195

```
193 Инициализирует — : basic_overlapped_handle<Executor>(std::move(other))
194 Пустое тело функции.
```

<a id="sym-2079848"></a>

## asio::windows::basic_stream_handle::operator =

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 212 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_stream_handle &> asio::windows::basic_stream_handle::operator =(basic_stream_handle<Executor1> && other)
```

AST · строки 212–216

```
214 Вызывает basic_overlapped_handle<Executor>::operator=(std::move(other))
215 Возвращает *this
```

<a id="sym-2079849"></a>

## asio::windows::basic_stream_handle::write_some

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 246 · function

```
std::size_t asio::windows::basic_stream_handle::write_some(const ConstBufferSequence & buffers)
```

AST · строки 246–253

```
248 Объявляет — asio::error_code ec;
249 Объявляет — std::size_t s = this->impl_.get_service().write_some( this->impl_.get_implementation(), buffers, ec);
251 Вызывает asio::detail::throw_error(ec, "write_some")
252 Возвращает s
```

<a id="sym-2079850"></a>

## asio::windows::basic_stream_handle::write_some

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 272 · function

```
std::size_t asio::windows::basic_stream_handle::write_some(const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 272–277

```
275 Возвращает this->impl_.get_service().write_some( this->impl_.get_implementation(), buffers, ec)
```

<a id="sym-2079851"></a>

## asio::windows::basic_stream_handle::async_write_some

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 333 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<initiate_async_write_some> (),token,buffers)) asio::windows::basic_stream_handle::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 333–343

```
340 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( initiate_async_write_some(this), token, buffers)
```

<a id="sym-2079852"></a>

## asio::windows::basic_stream_handle::read_some

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 374 · function

```
std::size_t asio::windows::basic_stream_handle::read_some(const MutableBufferSequence & buffers)
```

AST · строки 374–381

```
376 Объявляет — asio::error_code ec;
377 Объявляет — std::size_t s = this->impl_.get_service().read_some( this->impl_.get_implementation(), buffers, ec);
379 Вызывает asio::detail::throw_error(ec, "read_some")
380 Возвращает s
```

<a id="sym-2079853"></a>

## asio::windows::basic_stream_handle::read_some

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 401 · function

```
std::size_t asio::windows::basic_stream_handle::read_some(const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 401–406

```
404 Возвращает this->impl_.get_service().read_some( this->impl_.get_implementation(), buffers, ec)
```

<a id="sym-2079854"></a>

## asio::windows::basic_stream_handle::async_read_some

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 463 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<initiate_async_read_some> (),token,buffers)) asio::windows::basic_stream_handle::async_read_some(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 463–473

```
470 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( initiate_async_read_some(this), token, buffers)
```

<a id="sym-2079855"></a>

## asio::windows::basic_stream_handle::initiate_async_write_some::initiate_async_write_some

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 481 · function

```
asio::windows::basic_stream_handle::initiate_async_write_some::initiate_async_write_some(basic_stream_handle * self)
```

AST · строки 481–484

```
482 Инициализирует — : self_(self)
483 Пустое тело функции.
```

<a id="sym-2079856"></a>

## asio::windows::basic_stream_handle::initiate_async_write_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 486 · function

```
const executor_type & asio::windows::basic_stream_handle::initiate_async_write_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 486–489

```
488 Возвращает self_->get_executor()
```

<a id="sym-2079857"></a>

## asio::windows::basic_stream_handle::initiate_async_write_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 492 · function

```
void asio::windows::basic_stream_handle::initiate_async_write_some::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 492–503

```
497 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
497 Операция — type_check
499 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
500 Вызывает self_->impl_.get_service().async_write_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2079858"></a>

## asio::windows::basic_stream_handle::initiate_async_read_some::initiate_async_read_some

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 514 · function

```
asio::windows::basic_stream_handle::initiate_async_read_some::initiate_async_read_some(basic_stream_handle * self)
```

AST · строки 514–517

```
515 Инициализирует — : self_(self)
516 Пустое тело функции.
```

<a id="sym-2079859"></a>

## asio::windows::basic_stream_handle::initiate_async_read_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 519 · function

```
const executor_type & asio::windows::basic_stream_handle::initiate_async_read_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 519–522

```
521 Возвращает self_->get_executor()
```

<a id="sym-2079860"></a>

## asio::windows::basic_stream_handle::initiate_async_read_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/windows/basic_stream_handle.hpp, строка 525 · function

```
void asio::windows::basic_stream_handle::initiate_async_read_some::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 525–536

```
530 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
530 Операция — type_check
532 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
533 Вызывает self_->impl_.get_service().async_read_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2079861"></a>

## asio::windows::overlapped_ptr::overlapped_ptr

Source/ThirdParty/asio/1.30.2/asio/windows/overlapped_ptr.hpp, строка 46 · function

```
asio::windows::overlapped_ptr::overlapped_ptr()
```

AST · строки 46–49

```
47 Инициализирует — : impl_()
48 Пустое тело функции.
```

<a id="sym-2079862"></a>

## asio::windows::overlapped_ptr::overlapped_ptr

Source/ThirdParty/asio/1.30.2/asio/windows/overlapped_ptr.hpp, строка 53 · function

```
asio::windows::overlapped_ptr::overlapped_ptr(ExecutionContext & context,Handler && handler,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 53–60

```
58 Инициализирует — : impl_(context.get_executor(), static_cast<Handler&&>(handler))
59 Пустое тело функции.
```

<a id="sym-2079863"></a>

## asio::windows::overlapped_ptr::overlapped_ptr

Source/ThirdParty/asio/1.30.2/asio/windows/overlapped_ptr.hpp, строка 64 · function

```
asio::windows::overlapped_ptr::overlapped_ptr(const Executor & ex,Handler && handler,constraint_t<execution::is_executor<Executor>::value||is_executor<Executor>::value>=0)
```

AST · строки 64–72

```
70 Инициализирует — : impl_(ex, static_cast<Handler&&>(handler))
71 Пустое тело функции.
```

<a id="sym-2079864"></a>

## asio::windows::overlapped_ptr::~overlapped_ptr

Source/ThirdParty/asio/1.30.2/asio/windows/overlapped_ptr.hpp, строка 75 · function

```
asio::windows::overlapped_ptr::~overlapped_ptr()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-2079865"></a>

## asio::windows::overlapped_ptr::reset

Source/ThirdParty/asio/1.30.2/asio/windows/overlapped_ptr.hpp, строка 80 · function

```
void asio::windows::overlapped_ptr::reset()
```

Передаёт управление impl_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает impl_.reset()
```

<a id="sym-2079866"></a>

## asio::windows::overlapped_ptr::reset

Source/ThirdParty/asio/1.30.2/asio/windows/overlapped_ptr.hpp, строка 88 · function

```
void asio::windows::overlapped_ptr::reset(ExecutionContext & context,Handler && handler,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 88–94

```
93 Вызывает impl_.reset(context.get_executor(), static_cast<Handler&&>(handler))
```

<a id="sym-2079867"></a>

## asio::windows::overlapped_ptr::reset

Source/ThirdParty/asio/1.30.2/asio/windows/overlapped_ptr.hpp, строка 99 · function

```
void asio::windows::overlapped_ptr::reset(const Executor & ex,Handler && handler,constraint_t<execution::is_executor<Executor>::value||is_executor<Executor>::value>=0)
```

AST · строки 99–106

```
105 Вызывает impl_.reset(ex, static_cast<Handler&&>(handler))
```

<a id="sym-2079868"></a>

## asio::windows::overlapped_ptr::get

Source/ThirdParty/asio/1.30.2/asio/windows/overlapped_ptr.hpp, строка 109 · function

```
OVERLAPPED * asio::windows::overlapped_ptr::get()
```

Возвращает результат impl_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает impl_.get()
```

<a id="sym-2079869"></a>

## asio::windows::overlapped_ptr::get

Source/ThirdParty/asio/1.30.2/asio/windows/overlapped_ptr.hpp, строка 115 · function

```
const OVERLAPPED * asio::windows::overlapped_ptr::get() const
```

Возвращает результат impl_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает impl_.get()
```

<a id="sym-2079870"></a>

## asio::windows::overlapped_ptr::release

Source/ThirdParty/asio/1.30.2/asio/windows/overlapped_ptr.hpp, строка 121 · function

```
OVERLAPPED * asio::windows::overlapped_ptr::release()
```

Возвращает результат impl_.release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает impl_.release()
```

<a id="sym-2079871"></a>

## asio::windows::overlapped_ptr::complete

Source/ThirdParty/asio/1.30.2/asio/windows/overlapped_ptr.hpp, строка 127 · function

```
void asio::windows::overlapped_ptr::complete(const asio::error_code & ec,std::size_t bytes_transferred)
```

Передаёт управление impl_.complete с аргументами ec, bytes_transferred. Сам вызов записан как отдельная инструкция.

AST · строки 127–131

```
130 Вызывает impl_.complete(ec, bytes_transferred)
```

<a id="sym-2079872"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 87 · prototype

```
std::size_t asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078191)

Комментарий исходника

```
This function is used to write a certain number of bytes of data to a stream.
The call will block until one of the following conditions is true:

@li All of the data in the supplied buffers has been written. That is, the
bytes transferred is equal to the sum of the buffer sizes.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
write_some function.

@param s The stream to which the data is to be written. The type must support
the SyncWriteStream concept.

@param buffers One or more buffers containing the data to be written. The sum
of the buffer sizes indicates the maximum number of bytes to write to the
stream.

@returns The number of bytes transferred.

@throws asio::system_error Thrown on failure.

@par Example
To write a single data buffer use the @ref buffer function as follows:
@code asio::write(s, asio::buffer(data, size)); @endcode
See the @ref buffer documentation for information on writing multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code asio::write(
    s, buffers,
    asio::transfer_all()); @endcode
```

<a id="sym-2079873"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 129 · prototype

```
std::size_t asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,asio::error_code & ec,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078192)

Комментарий исходника

```
This function is used to write a certain number of bytes of data to a stream.
The call will block until one of the following conditions is true:

@li All of the data in the supplied buffers has been written. That is, the
bytes transferred is equal to the sum of the buffer sizes.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
write_some function.

@param s The stream to which the data is to be written. The type must support
the SyncWriteStream concept.

@param buffers One or more buffers containing the data to be written. The sum
of the buffer sizes indicates the maximum number of bytes to write to the
stream.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes transferred.

@par Example
To write a single data buffer use the @ref buffer function as follows:
@code asio::write(s, asio::buffer(data, size), ec); @endcode
See the @ref buffer documentation for information on writing multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code asio::write(
    s, buffers,
    asio::transfer_all(), ec); @endcode
```

<a id="sym-2079874"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 183 · prototype

```
std::size_t asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,CompletionCondition completion_condition,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078193)

<a id="sym-2079875"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 230 · prototype

```
std::size_t asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,CompletionCondition completion_condition,asio::error_code & ec,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078190)

<a id="sym-2079876"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 266 · prototype

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078195)

Комментарий исходника

```
This function is used to write a certain number of bytes of data to a stream.
The call will block until one of the following conditions is true:

@li All of the data in the supplied dynamic buffer sequence has been written.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
write_some function.

@param s The stream to which the data is to be written. The type must support
the SyncWriteStream concept.

@param buffers The dynamic buffer sequence from which data will be written.
Successfully written data is automatically consumed from the buffers.

@returns The number of bytes transferred.

@throws asio::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code asio::write(
    s, buffers,
    asio::transfer_all()); @endcode
```

<a id="sym-2079877"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 303 · prototype

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078196)

Комментарий исходника

```
This function is used to write a certain number of bytes of data to a stream.
The call will block until one of the following conditions is true:

@li All of the data in the supplied dynamic buffer sequence has been written.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
write_some function.

@param s The stream to which the data is to be written. The type must support
the SyncWriteStream concept.

@param buffers The dynamic buffer sequence from which data will be written.
Successfully written data is automatically consumed from the buffers.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes transferred.

@note This overload is equivalent to calling:
@code asio::write(
    s, buffers,
    asio::transfer_all(), ec); @endcode
```

<a id="sym-2079878"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 351 · prototype

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078197)

<a id="sym-2079879"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 400 · prototype

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078194)

<a id="sym-2079880"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 440 · prototype

```
std::size_t asio::write(SyncWriteStream & s,basic_streambuf<Allocator> & b)
```

Употребления имени в той же области · [строка 62](symbols-2080.md#sym-2079439)

Комментарий исходника

```
This function is used to write a certain number of bytes of data to a stream.
The call will block until one of the following conditions is true:

@li All of the data in the supplied basic_streambuf has been written.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
write_some function.

@param s The stream to which the data is to be written. The type must support
the SyncWriteStream concept.

@param b The basic_streambuf object from which data will be written.

@returns The number of bytes transferred.

@throws asio::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code asio::write(
    s, b,
    asio::transfer_all()); @endcode
```

<a id="sym-2079881"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 469 · prototype

```
std::size_t asio::write(SyncWriteStream & s,basic_streambuf<Allocator> & b,asio::error_code & ec)
```

Употребления имени в той же области · [строка 62](symbols-2080.md#sym-2079439)

Комментарий исходника

```
This function is used to write a certain number of bytes of data to a stream.
The call will block until one of the following conditions is true:

@li All of the data in the supplied basic_streambuf has been written.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
write_some function.

@param s The stream to which the data is to be written. The type must support
the SyncWriteStream concept.

@param b The basic_streambuf object from which data will be written.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes transferred.

@note This overload is equivalent to calling:
@code asio::write(
    s, b,
    asio::transfer_all(), ec); @endcode
```

<a id="sym-2079882"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 509 · prototype

```
std::size_t asio::write(SyncWriteStream & s,basic_streambuf<Allocator> & b,CompletionCondition completion_condition)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 62](symbols-2080.md#sym-2079439)

<a id="sym-2079883"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 550 · prototype

```
std::size_t asio::write(SyncWriteStream & s,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 62](symbols-2080.md#sym-2079439)

<a id="sym-2079884"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 585 · prototype

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078203)

Комментарий исходника

```
This function is used to write a certain number of bytes of data to a stream.
The call will block until one of the following conditions is true:

@li All of the data in the supplied dynamic buffer sequence has been written.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
write_some function.

@param s The stream to which the data is to be written. The type must support
the SyncWriteStream concept.

@param buffers The dynamic buffer sequence from which data will be written.
Successfully written data is automatically consumed from the buffers.

@returns The number of bytes transferred.

@throws asio::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code asio::write(
    s, buffers,
    asio::transfer_all()); @endcode
```

<a id="sym-2079885"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 618 · prototype

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078204)

Комментарий исходника

```
This function is used to write a certain number of bytes of data to a stream.
The call will block until one of the following conditions is true:

@li All of the data in the supplied dynamic buffer sequence has been written.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the stream's
write_some function.

@param s The stream to which the data is to be written. The type must support
the SyncWriteStream concept.

@param buffers The dynamic buffer sequence from which data will be written.
Successfully written data is automatically consumed from the buffers.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes transferred.

@note This overload is equivalent to calling:
@code asio::write(
    s, buffers,
    asio::transfer_all(), ec); @endcode
```

<a id="sym-2079886"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 662 · prototype

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078205)

<a id="sym-2079887"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 707 · prototype

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078202)

<a id="sym-2079888"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 794 · prototype

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write<AsyncWriteStream>> (),token,buffers,transfer_all ())) asio::async_write(AsyncWriteStream & s,const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<typename AsyncWriteStream::executor_type> (),constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078218)

<a id="sym-2079889"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 893 · prototype

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write<AsyncWriteStream>> (),token,buffers,static_cast<CompletionCondition &&> (completion_condition))) asio::async_write(AsyncWriteStream & s,const ConstBufferSequence & buffers,CompletionCondition completion_condition,WriteToken && token,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078217)

<a id="sym-2079890"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 971 · prototype

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),transfer_all ())) asio::async_write(AsyncWriteStream & s,DynamicBuffer_v1 && buffers,WriteToken && token=default_completion_token_t<typename AsyncWriteStream::executor_type> (),constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078229)

<a id="sym-2079891"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 1064 · prototype

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),static_cast<CompletionCondition &&> (completion_condition))) asio::async_write(AsyncWriteStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,WriteToken && token,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078230)

<a id="sym-2079892"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 1143 · prototype

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>> (),token,basic_streambuf_ref<Allocator> (b),transfer_all ())) asio::async_write(AsyncWriteStream & s,basic_streambuf<Allocator> & b,WriteToken && token=default_completion_token_t<typename AsyncWriteStream::executor_type> ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 208](symbols-2080.md#sym-2079443)

<a id="sym-2079893"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 1227 · prototype

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>> (),token,basic_streambuf_ref<Allocator> (b),static_cast<CompletionCondition &&> (completion_condition))) asio::async_write(AsyncWriteStream & s,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,WriteToken && token)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 208](symbols-2080.md#sym-2079443)

<a id="sym-2079894"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 1303 · prototype

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v2<AsyncWriteStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),transfer_all ())) asio::async_write(AsyncWriteStream & s,DynamicBuffer_v2 buffers,WriteToken && token=default_completion_token_t<typename AsyncWriteStream::executor_type> (),constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078243)

<a id="sym-2079895"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/write.hpp, строка 1393 · prototype

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v2<AsyncWriteStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),static_cast<CompletionCondition &&> (completion_condition))) asio::async_write(AsyncWriteStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,WriteToken && token,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078244)

<a id="sym-2079896"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/write_at.hpp, строка 89 · prototype

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078247)

Комментарий исходника

```
This function is used to write a certain number of bytes of data to a random
access device at a specified offset. The call will block until one of the
following conditions is true:

@li All of the data in the supplied buffers has been written. That is, the
bytes transferred is equal to the sum of the buffer sizes.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the device's
write_some_at function.

@param d The device to which the data is to be written. The type must support
the SyncRandomAccessWriteDevice concept.

@param offset The offset at which the data will be written.

@param buffers One or more buffers containing the data to be written. The sum
of the buffer sizes indicates the maximum number of bytes to write to the
device.

@returns The number of bytes transferred.

@throws asio::system_error Thrown on failure.

@par Example
To write a single data buffer use the @ref buffer function as follows:
@code asio::write_at(d, 42, asio::buffer(data, size)); @endcode
See the @ref buffer documentation for information on writing multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code asio::write_at(
    d, offset, buffers,
    asio::transfer_all()); @endcode
```

<a id="sym-2079897"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/write_at.hpp, строка 133 · prototype

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078248)

Комментарий исходника

```
This function is used to write a certain number of bytes of data to a random
access device at a specified offset. The call will block until one of the
following conditions is true:

@li All of the data in the supplied buffers has been written. That is, the
bytes transferred is equal to the sum of the buffer sizes.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the device's
write_some_at function.

@param d The device to which the data is to be written. The type must support
the SyncRandomAccessWriteDevice concept.

@param offset The offset at which the data will be written.

@param buffers One or more buffers containing the data to be written. The sum
of the buffer sizes indicates the maximum number of bytes to write to the
device.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes transferred.

@par Example
To write a single data buffer use the @ref buffer function as follows:
@code asio::write_at(d, 42,
    asio::buffer(data, size), ec); @endcode
See the @ref buffer documentation for information on writing multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code asio::write_at(
    d, offset, buffers,
    asio::transfer_all(), ec); @endcode
```

<a id="sym-2079898"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/write_at.hpp, строка 188 · prototype

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition completion_condition)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078249)

<a id="sym-2079899"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/write_at.hpp, строка 236 · prototype

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition completion_condition,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078246)

<a id="sym-2079900"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/write_at.hpp, строка 273 · prototype

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,basic_streambuf<Allocator> & b)
```

Комментарий исходника

```
This function is used to write a certain number of bytes of data to a random
access device at a specified offset. The call will block until one of the
following conditions is true:

@li All of the data in the supplied basic_streambuf has been written.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the device's
write_some_at function.

@param d The device to which the data is to be written. The type must support
the SyncRandomAccessWriteDevice concept.

@param offset The offset at which the data will be written.

@param b The basic_streambuf object from which data will be written.

@returns The number of bytes transferred.

@throws asio::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code asio::write_at(
    d, 42, b,
    asio::transfer_all()); @endcode
```

<a id="sym-2079901"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/write_at.hpp, строка 306 · prototype

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,asio::error_code & ec)
```

Комментарий исходника

```
This function is used to write a certain number of bytes of data to a random
access device at a specified offset. The call will block until one of the
following conditions is true:

@li All of the data in the supplied basic_streambuf has been written.

@li An error occurred.

This operation is implemented in terms of zero or more calls to the device's
write_some_at function.

@param d The device to which the data is to be written. The type must support
the SyncRandomAccessWriteDevice concept.

@param offset The offset at which the data will be written.

@param b The basic_streambuf object from which data will be written.

@param ec Set to indicate what error occurred, if any.

@returns The number of bytes transferred.

@note This overload is equivalent to calling:
@code asio::write_at(
    d, 42, b,
    asio::transfer_all(), ec); @endcode
```

<a id="sym-2079902"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/write_at.hpp, строка 350 · prototype

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,CompletionCondition completion_condition)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079903"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/write_at.hpp, строка 394 · prototype

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2079904"></a>

## asio::async_write_at

Source/ThirdParty/asio/1.30.2/asio/write_at.hpp, строка 488 · prototype

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_at<AsyncRandomAccessWriteDevice>> (),token,offset,buffers,transfer_all ())) asio::async_write_at(AsyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<typename AsyncRandomAccessWriteDevice::executor_type> ())
```

[Разбор связанной реализации](symbols-2079.md#sym-2078266)

<a id="sym-2079905"></a>

## asio::async_write_at

Source/ThirdParty/asio/1.30.2/asio/write_at.hpp, строка 592 · prototype

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_at<AsyncRandomAccessWriteDevice>> (),token,offset,buffers,static_cast<CompletionCondition &&> (completion_condition))) asio::async_write_at(AsyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition completion_condition,WriteToken && token=default_completion_token_t<typename AsyncRandomAccessWriteDevice::executor_type> ())
```

[Разбор связанной реализации](symbols-2079.md#sym-2078265)

<a id="sym-2079906"></a>

## asio::async_write_at

Source/ThirdParty/asio/1.30.2/asio/write_at.hpp, строка 674 · prototype

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_at_streambuf<AsyncRandomAccessWriteDevice>> (),token,offset,& b,transfer_all ())) asio::async_write_at(AsyncRandomAccessWriteDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,WriteToken && token=default_completion_token_t<typename AsyncRandomAccessWriteDevice::executor_type> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2079907"></a>

## asio::async_write_at

Source/ThirdParty/asio/1.30.2/asio/write_at.hpp, строка 766 · prototype

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_at_streambuf<AsyncRandomAccessWriteDevice>> (),token,offset,& b,static_cast<CompletionCondition &&> (completion_condition))) asio::async_write_at(AsyncRandomAccessWriteDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,WriteToken && token=default_completion_token_t<typename AsyncRandomAccessWriteDevice::executor_type> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2079908"></a>

## asio::detail::throw_exception

Source/ThirdParty/asio/Public/Asio.h, строка 22 · function

```
void asio::detail::throw_exception(const ExceptionType & Exception)
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-2079909"></a>

## astcenc_config_init

Source/ThirdParty/astcenc/4.2.0/Source/astcenc.h, строка 687 · prototype

```
ASTCENC_PUBLIC astcenc_error astcenc_config_init(astcenc_profile profile,unsigned int block_x,unsigned int block_y,unsigned int block_z,float quality,unsigned int flags,astcenc_config * config)
```

Комментарий исходника

```
Populate a codec config based on default settings.

Power users can edit the returned config struct to fine tune before allocating the context.

@param      profile   Color profile.
@param      block_x   ASTC block size X dimension.
@param      block_y   ASTC block size Y dimension.
@param      block_z   ASTC block size Z dimension.
@param      quality   Search quality preset / effort level. Either an
                      @c ASTCENC_PRE_* value, or a effort level between 0
                      and 100. Performance is not linear between 0 and 100.

@param      flags     A valid set of @c ASTCENC_FLG_* flag bits.
@param[out] config    Output config struct to populate.

@return @c ASTCENC_SUCCESS on success, or an error if the inputs are invalid
either individually, or in combination.
```

<a id="sym-2079910"></a>

## astcenc_context_alloc

Source/ThirdParty/astcenc/4.2.0/Source/astcenc.h, строка 714 · prototype

```
ASTCENC_PUBLIC astcenc_error astcenc_context_alloc(const astcenc_config * config,unsigned int thread_count,astcenc_context ** context)
```

Комментарий исходника

```
@brief Allocate a new codec context based on a config.

This function allocates all of the memory resources and threads needed by the codec. This can be
slow, so it is recommended that contexts are reused to serially compress or decompress multiple
images to amortize setup cost.

Contexts can be allocated to support only decompression using the @c ASTCENC_FLG_DECOMPRESS_ONLY
flag when creating the configuration. The compression functions will fail if invoked. For a
decompress-only library build the @c ASTCENC_FLG_DECOMPRESS_ONLY flag must be set when creating
any context.

@param[in]  config         Codec config.
@param      thread_count   Thread count to configure for.
@param[out] context        Location to store an opaque context pointer.

@return @c ASTCENC_SUCCESS on success, or an error if context creation failed.
```

<a id="sym-2079911"></a>

## astcenc_compress_image

Source/ThirdParty/astcenc/4.2.0/Source/astcenc.h, строка 737 · prototype

```
ASTCENC_PUBLIC astcenc_error astcenc_compress_image(astcenc_context * context,astcenc_image * image,const astcenc_swizzle * swizzle,uint8_t * data_out,size_t data_len,unsigned int thread_index)
```

Комментарий исходника

```
@brief Compress an image.

A single context can only compress or decompress a single image at a time.

For a context configured for multi-threading, any set of the N threads can call this function.
Work will be dynamically scheduled across the threads available. Each thread must have a unique
@c thread_index.

@param         context        Codec context.
@param[in,out] image          An input image, in 2D slices.
@param         swizzle        Compression data swizzle, applied before compression.
@param[out]    data_out       Pointer to output data array.
@param         data_len       Length of the output data array.
@param         thread_index   Thread index [0..N-1] of calling thread.

@return @c ASTCENC_SUCCESS on success, or an error if compression failed.
```

<a id="sym-2079912"></a>

## astcenc_compress_reset

Source/ThirdParty/astcenc/4.2.0/Source/astcenc.h, строка 758 · prototype

```
ASTCENC_PUBLIC astcenc_error astcenc_compress_reset(astcenc_context * context)
```

Комментарий исходника

```
@brief Reset the codec state for a new compression.

The caller is responsible for synchronizing threads in the worker thread pool. This function must
only be called when all threads have exited the @c astcenc_compress_image() function for image N,
but before any thread enters it for image N + 1.

Calling this is not required (but won't hurt), if the context is created for single threaded use.

@param context   Codec context.

@return @c ASTCENC_SUCCESS on success, or an error if reset failed.
```

<a id="sym-2079913"></a>

## astcenc_decompress_image

Source/ThirdParty/astcenc/4.2.0/Source/astcenc.h, строка 773 · prototype

```
ASTCENC_PUBLIC astcenc_error astcenc_decompress_image(astcenc_context * context,const uint8_t * data,size_t data_len,astcenc_image * image_out,const astcenc_swizzle * swizzle,unsigned int thread_index)
```

Комментарий исходника

```
@brief Decompress an image.

@param         context        Codec context.
@param[in]     data           Pointer to compressed data.
@param         data_len       Length of the compressed data, in bytes.
@param[in,out] image_out      Output image.
@param         swizzle        Decompression data swizzle, applied after decompression.
@param         thread_index   Thread index [0..N-1] of calling thread.

@return @c ASTCENC_SUCCESS on success, or an error if decompression failed.
```

<a id="sym-2079914"></a>

## astcenc_decompress_reset

Source/ThirdParty/astcenc/4.2.0/Source/astcenc.h, строка 794 · prototype

```
ASTCENC_PUBLIC astcenc_error astcenc_decompress_reset(astcenc_context * context)
```

Комментарий исходника

```
@brief Reset the codec state for a new decompression.

The caller is responsible for synchronizing threads in the worker thread pool. This function must
only be called when all threads have exited the @c astcenc_decompress_image() function for image
N, but before any thread enters it for image N + 1.

Calling this is not required (but won't hurt), if the context is created for single threaded use.

@param context   Codec context.

@return @c ASTCENC_SUCCESS on success, or an error if reset failed.
```

<a id="sym-2079915"></a>

## astcenc_context_free

Source/ThirdParty/astcenc/4.2.0/Source/astcenc.h, строка 802 · prototype

```
ASTCENC_PUBLIC void astcenc_context_free(astcenc_context * context)
```

Комментарий исходника

```
Free the compressor context.

@param context   The codec context.
```

<a id="sym-2079916"></a>

## astcenc_get_block_info

Source/ThirdParty/astcenc/4.2.0/Source/astcenc.h, строка 819 · prototype

```
ASTCENC_PUBLIC astcenc_error astcenc_get_block_info(astcenc_context * context,const uint8_t data[16],astcenc_block_info * info)
```

Комментарий исходника

```
@brief Provide a high level summary of a block's encoding.

This feature is primarily useful for codec developers but may be useful for developers building
advanced content packaging pipelines.

@param context   Codec context.
@param data      One block of compressed ASTC data.
@param info      The output info structure to populate.

@return @c ASTCENC_SUCCESS if the block was decoded, or an error otherwise. Note that this
        function will return success even if the block itself was an error block encoding, as the
        decode was correctly handled.
```

<a id="sym-2079917"></a>

## astcenc_get_error_string

Source/ThirdParty/astcenc/4.2.0/Source/astcenc.h, строка 831 · prototype

```
ASTCENC_PUBLIC const char * astcenc_get_error_string(astcenc_error status)
```

Комментарий исходника

```
@brief Get a printable string for specific status code.

@param status   The status value.

@return A human readable nul-terminated string.
```

<a id="sym-2079918"></a>

## TraceNode::TraceNode

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_diagnostic_trace.h, строка 88 · prototype

```
TraceNode::TraceNode(const char * format,...)
```

Комментарий исходника

```
@brief Construct a new node.

Constructing a node will push to the the top of the stack, automatically making it a child of
the current node, and then setting it to become the current node.

@param format   The format template for the node name.
@param ...      The format parameters.
```

<a id="sym-2079919"></a>

## TraceNode::add_attrib

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_diagnostic_trace.h, строка 100 · prototype

```
void TraceNode::add_attrib(std::string type,std::string key,std::string value)
```

Комментарий исходника

```
@brief Add an attribute to this node.

Note that no quoting is applied to the @c value, so if quoting is needed it must be done by
the caller.

@param type    The type of the attribute.
@param key     The key of the attribute.
@param value   The value of the attribute.
```

<a id="sym-2079920"></a>

## TraceNode::~TraceNode

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_diagnostic_trace.h, строка 109 · prototype

```
TraceNode::~TraceNode()
```

Комментарий исходника

```
@brief Destroy this node.

Destroying a node will pop it from the top of the stack, making its parent the current node.
It is invalid behavior to destroy a node that is not the current node; usage must conform to
stack push-pop semantics.
```

<a id="sym-2079921"></a>

## TraceLog::TraceLog

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_diagnostic_trace.h, строка 130 · prototype

```
TraceLog::TraceLog(const char * file_name)
```

Комментарий исходника

```
@brief Create a new trace log.

The trace log is global; there can be only one at a time.

@param file_name   The name of the file to write.
```

<a id="sym-2079922"></a>

## TraceLog::~TraceLog

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_diagnostic_trace.h, строка 137 · prototype

```
TraceLog::~TraceLog()
```

Комментарий исходника

```
@brief Detroy the trace log.

Trace logs MUST be cleanly destroyed to ensure the file gets written.
```

<a id="sym-2079923"></a>

## TraceLog::get_current_leaf

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_diagnostic_trace.h, строка 144 · prototype

```
TraceNode * TraceLog::get_current_leaf()
```

Комментарий исходника

```
@brief Get the current child node.

@return The current leaf node.
```

<a id="sym-2079924"></a>

## TraceLog::get_depth

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_diagnostic_trace.h, строка 151 · prototype

```
size_t TraceLog::get_depth()
```

Комментарий исходника

```
@brief Get the stack depth of the current child node.

@return The current leaf node stack depth.
```

<a id="sym-2079925"></a>

## trace_add_data

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_diagnostic_trace.h, строка 185 · prototype

```
void trace_add_data(const char * key,const char * format,...)
```

[Одноимённые определения макроса](macros.md#macro-2380)

Комментарий исходника

```
@brief Add a string annotation to the current node.

@param key      The name of the attribute.
@param format   The format template for the attribute value.
@param ...      The format parameters.
```

<a id="sym-2079926"></a>

## trace_add_data

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_diagnostic_trace.h, строка 193 · prototype

```
void trace_add_data(const char * key,float value)
```

[Одноимённые определения макроса](macros.md#macro-2380)

Комментарий исходника

```
@brief Add a float annotation to the current node.

@param key     The name of the attribute.
@param value   The value of the attribute.
```

<a id="sym-2079927"></a>

## trace_add_data

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_diagnostic_trace.h, строка 201 · prototype

```
void trace_add_data(const char * key,int value)
```

[Одноимённые определения макроса](macros.md#macro-2380)

Комментарий исходника

```
@brief Add an integer annotation to the current node.

@param key     The name of the attribute.
@param value   The value of the attribute.
```

<a id="sym-2079928"></a>

## trace_add_data

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_diagnostic_trace.h, строка 209 · prototype

```
void trace_add_data(const char * key,unsigned int value)
```

[Одноимённые определения макроса](macros.md#macro-2380)

Комментарий исходника

```
@brief Add an unsigned integer annotation to the current node.

@param key     The name of the attribute.
@param value   The value of the attribute.
```

<a id="sym-2079929"></a>

## get_quant_level

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 234 · function

```
unsigned int get_quant_level(quant_method method)
```

AST · строки 234–263

```
236 Выбор ветви — switch (method)
238   Ветка QUANT_2
238     Возвращает 2
239   Ветка QUANT_3
239     Возвращает 3
240   Ветка QUANT_4
240     Возвращает 4
241   Ветка QUANT_5
241     Возвращает 5
242   Ветка QUANT_6
242     Возвращает 6
243   Ветка QUANT_8
243     Возвращает 8
244   Ветка QUANT_10
244     Возвращает 10
245   Ветка QUANT_12
245     Возвращает 12
246   Ветка QUANT_16
246     Возвращает 16
247   Ветка QUANT_20
247     Возвращает 20
248   Ветка QUANT_24
248     Возвращает 24
249   Ветка QUANT_32
249     Возвращает 32
250   Ветка QUANT_40
250     Возвращает 40
251   Ветка QUANT_48
251     Возвращает 48
252   Ветка QUANT_64
252     Возвращает 64
253   Ветка QUANT_80
253     Возвращает 80
254   Ветка QUANT_96
254     Возвращает 96
255   Ветка QUANT_128
255     Возвращает 128
256   Ветка QUANT_160
256     Возвращает 160
257   Ветка QUANT_192
257     Возвращает 192
258   Ветка QUANT_256
258     Возвращает 256
262 Возвращает 0
```

<a id="sym-2079930"></a>

## block_mode::get_weight_quant_mode

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 422 · function

```
quant_method block_mode::get_weight_quant_mode() const
```

AST · строки 422–425

```
424 Возвращает static_cast<quant_method>(this->quant_mode)
```

<a id="sym-2079931"></a>

## decimation_mode::set_ref_1_plane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 458 · function

```
void decimation_mode::set_ref_1_plane(quant_method weight_quant)
```

AST · строки 458–461

```
460 Обновляет refprec_1_plane операцией |= с (1 << weight_quant)
```

<a id="sym-2079932"></a>

## decimation_mode::is_ref_1_plane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 468 · function

```
bool decimation_mode::is_ref_1_plane(quant_method max_weight_quant) const
```

AST · строки 468–472

```
470 Объявляет — uint16_t mask = static_cast<uint16_t>((1 << (max_weight_quant + 1)) - 1);
471 Возвращает (refprec_1_plane & mask) != 0
```

<a id="sym-2079933"></a>

## decimation_mode::set_ref_2_plane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 479 · function

```
void decimation_mode::set_ref_2_plane(quant_method weight_quant)
```

AST · строки 479–482

```
481 Обновляет refprec_2_planes операцией |= с static_cast<uint16_t>(1 << weight_quant)
```

<a id="sym-2079934"></a>

## decimation_mode::is_ref_2_plane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 489 · function

```
bool decimation_mode::is_ref_2_plane(quant_method max_weight_quant) const
```

AST · строки 489–493

```
491 Объявляет — uint16_t mask = static_cast<uint16_t>((1 << (max_weight_quant + 1)) - 1);
492 Возвращает (refprec_2_planes & mask) != 0
```

<a id="sym-2079935"></a>

## block_size_descriptor::get_block_mode

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 621 · function

```
const block_mode & block_size_descriptor::get_block_mode(unsigned int block_mode) const
```

Границы Ctags · строки 621–626

```
623 Объявляет — unsigned int packed_index = this->block_mode_packed_index[block_mode];
624 Вызывает assert(packed_index != BLOCK_BAD_BLOCK_MODE && packed_index < this->block_mode_count_all)
625 Возвращает this->block_modes[packed_index]
```

<a id="sym-2079936"></a>

## block_size_descriptor::get_decimation_mode

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 639 · function

```
const decimation_mode & block_size_descriptor::get_decimation_mode(unsigned int decimation_mode) const
```

Возвращает результат индексирования this->decimation_modes значением decimation_mode. Проверка допустимости индекса внутри оператора [] зависит от типа this->decimation_modes.

Границы Ctags · строки 639–642

```
641 Возвращает this->decimation_modes[decimation_mode]
```

<a id="sym-2079937"></a>

## block_size_descriptor::get_decimation_info

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 655 · function

```
const decimation_info & block_size_descriptor::get_decimation_info(unsigned int decimation_mode) const
```

Возвращает результат индексирования this->decimation_tables значением decimation_mode. Проверка допустимости индекса внутри оператора [] зависит от типа this->decimation_tables.

Границы Ctags · строки 655–658

```
657 Возвращает this->decimation_tables[decimation_mode]
```

<a id="sym-2079938"></a>

## block_size_descriptor::get_partition_table

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 667 · function

```
const partition_info * block_size_descriptor::get_partition_table(unsigned int partition_count) const
```

AST · строки 667–675

```
669 Если (partition_count == 1)
671   Записывает в partition_count значение 5
673 Объявляет — unsigned int index = (partition_count - 2) * BLOCK_MAX_PARTITIONINGS;
674 Возвращает this->partitionings + index
```

<a id="sym-2079939"></a>

## block_size_descriptor::get_partition_info

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 685 · function

```
const partition_info & block_size_descriptor::get_partition_info(unsigned int partition_count,unsigned int index) const
```

Границы Ctags · строки 685–697

```
687 Объявляет — unsigned int packed_index = 0;
688 Если (partition_count >= 2)
690   Записывает в packed_index значение this->partitioning_packed_index[partition_count - 2][index]
693 Вызывает assert(packed_index != BLOCK_BAD_PARTITIONING && packed_index < this->partitioning_count_all[partition_count - 1])
694 Объявляет — auto& result = get_partition_table(partition_count)[packed_index];
695 Вызывает assert(index == result.partition_index)
696 Возвращает result
```

<a id="sym-2079940"></a>

## block_size_descriptor::get_raw_partition_info

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 707 · function

```
const partition_info & block_size_descriptor::get_raw_partition_info(unsigned int partition_count,unsigned int packed_index) const
```

Границы Ctags · строки 707–712

```
709 Вызывает assert(packed_index != BLOCK_BAD_PARTITIONING && packed_index < this->partitioning_count_all[partition_count - 1])
710 Объявляет — auto& result = get_partition_table(partition_count)[packed_index];
711 Возвращает result
```

<a id="sym-2079941"></a>

## image_block::texel

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 782 · function

```
vfloat4 image_block::texel(unsigned int index) const
```

Возвращает результат vfloat4 с аргументами data_r[index], data_g[index], data_b[index], data_a[index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–788

```
784 Возвращает vfloat4(data_r[index], data_g[index], data_b[index], data_a[index])
```

<a id="sym-2079942"></a>

## image_block::texel3

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 797 · function

```
vfloat4 image_block::texel3(unsigned int index) const
```

Возвращает результат vfloat3 с аргументами data_r[index], data_g[index], data_b[index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 797–802

```
799 Возвращает vfloat3(data_r[index], data_g[index], data_b[index])
```

<a id="sym-2079943"></a>

## image_block::get_default_alpha

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 811 · function

```
float image_block::get_default_alpha() const
```

AST · строки 811–814

```
813 Возвращает this->alpha_lns[0] ? static_cast<float>(0x7800) : static_cast<float>(0xFFFF)
```

<a id="sym-2079944"></a>

## image_block::is_constant_channel

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 825 · function

```
bool image_block::is_constant_channel(int channel) const
```

AST · строки 825–830

```
827 Объявляет — vmask4 lane_mask = vint4::lane_id() == vint4(channel);
828 Объявляет — vmask4 color_mask = this->data_min == this->data_max;
829 Возвращает any(lane_mask & color_mask)
```

<a id="sym-2079945"></a>

## image_block::is_luminance

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 837 · function

```
bool image_block::is_luminance() const
```

AST · строки 837–843

```
839 Объявляет — float default_alpha = this->get_default_alpha();
840 Объявляет — bool alpha1 = (this->data_min.lane<3>() == default_alpha) && (this->data_max.lane<3>() == default_alpha);
842 Возвращает this->grayscale && alpha1
```

<a id="sym-2079946"></a>

## image_block::is_luminancealpha

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 850 · function

```
bool image_block::is_luminancealpha() const
```

AST · строки 850–856

```
852 Объявляет — float default_alpha = this->get_default_alpha();
853 Объявляет — bool alpha1 = (this->data_min.lane<3>() == default_alpha) && (this->data_max.lane<3>() == default_alpha);
855 Возвращает this->grayscale && !alpha1
```

<a id="sym-2079947"></a>

## symbolic_compressed_block::get_color_quant_mode

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1106 · function

```
quant_method symbolic_compressed_block::get_color_quant_mode() const
```

AST · строки 1106–1109

```
1108 Возвращает this->quant_mode
```

<a id="sym-2079948"></a>

## init_block_size_descriptor

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1258 · prototype

```
void init_block_size_descriptor(unsigned int x_texels,unsigned int y_texels,unsigned int z_texels,bool can_omit_modes,unsigned int partition_count_cutoff,float mode_cutoff,block_size_descriptor & bsd)
```

Комментарий исходника

```
@brief Populate the block size descriptor for the target block size.

This will also initialize the partition table metadata, which is stored as part of the BSD
structure.

@param      x_texels                 The number of texels in the block X dimension.
@param      y_texels                 The number of texels in the block Y dimension.
@param      z_texels                 The number of texels in the block Z dimension.
@param      can_omit_modes           Can we discard modes and partitionings that astcenc won't use?
@param      partition_count_cutoff   The partition count cutoff to use, if we can omit partitionings.
@param      mode_cutoff              The block mode percentile cutoff [0-1].
@param[out] bsd                      The descriptor to initialize.
```

<a id="sym-2079949"></a>

## init_partition_tables

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1277 · prototype

```
void init_partition_tables(block_size_descriptor & bsd,bool can_omit_partitionings,unsigned int partition_count_cutoff)
```

Комментарий исходника

```
@brief Populate the partition tables for the target block size.

Note the @c bsd descriptor must be initialized by calling @c init_block_size_descriptor() before
calling this function.

@param[out] bsd                      The block size information structure to populate.
@param      can_omit_partitionings   True if we can we drop partitionings that astcenc won't use.
@param      partition_count_cutoff   The partition count cutoff to use, if we can omit partitionings.
```

<a id="sym-2079950"></a>

## get_2d_percentile_table

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1295 · prototype

```
const float * get_2d_percentile_table(unsigned int xdim,unsigned int ydim)
```

Комментарий исходника

```
@brief Get the percentile table for 2D block modes.

This is an empirically determined prioritization of which block modes to use in the search in
terms of their centile (lower centiles = more useful).

Returns a dynamically allocated array; caller must free with delete[].

@param xdim The block x size.
@param ydim The block y size.

@return The unpacked table.
```

<a id="sym-2079951"></a>

## is_legal_2d_block_size

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1304 · prototype

```
bool is_legal_2d_block_size(unsigned int xdim,unsigned int ydim)
```

Комментарий исходника

```
@brief Query if a 2D block size is legal.

@return True if legal, false otherwise.
```

<a id="sym-2079952"></a>

## is_legal_3d_block_size

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1313 · prototype

```
bool is_legal_3d_block_size(unsigned int xdim,unsigned int ydim,unsigned int zdim)
```

Комментарий исходника

```
@brief Query if a 3D block size is legal.

@return True if legal, false otherwise.
```

<a id="sym-2079953"></a>

## encode_ise

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1361 · prototype

```
void encode_ise(quant_method quant_level,unsigned int character_count,const uint8_t * input_data,uint8_t * output_data,unsigned int bit_offset)
```

Комментарий исходника

```
@brief Encode a packed string using BISE.

Note that BISE can return strings that are not a whole number of bytes in length, and ASTC can
start storing strings in a block at arbitrary bit offsets in the encoded data.

@param         quant_level       The BISE alphabet size.
@param         character_count   The number of characters in the string.
@param         input_data        The unpacked string, one byte per character.
@param[in,out] output_data       The output packed string.
@param         bit_offset        The starting offset in the output storage.
```

<a id="sym-2079954"></a>

## decode_ise

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1380 · prototype

```
void decode_ise(quant_method quant_level,unsigned int character_count,const uint8_t * input_data,uint8_t * output_data,unsigned int bit_offset)
```

Комментарий исходника

```
@brief Decode a packed string using BISE.

Note that BISE input strings are not a whole number of bytes in length, and ASTC can start
strings at arbitrary bit offsets in the encoded data.

@param         quant_level       The BISE alphabet size.
@param         character_count   The number of characters in the string.
@param         input_data        The packed string.
@param[in,out] output_data       The output storage, one byte per character.
@param         bit_offset        The starting offset in the output storage.
```

<a id="sym-2079955"></a>

## get_ise_sequence_bitcount

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1398 · prototype

```
unsigned int get_ise_sequence_bitcount(unsigned int character_count,quant_method quant_level)
```

Комментарий исходника

```
@brief Return the number of bits needed to encode an ISE sequence.

This implementation assumes that the @c quant level is untrusted, given it may come from random
data being decompressed, so we return an arbitrary unencodable size if that is the case.

@param character_count   The number of items in the sequence.
@param quant_level       The desired quantization level.

@return The number of bits needed to encode the BISE string.
```

<a id="sym-2079956"></a>

## compute_avgs_and_dirs_2_comp

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1417 · prototype

```
void compute_avgs_and_dirs_2_comp(const partition_info & pi,const image_block & blk,unsigned int component1,unsigned int component2,partition_metrics pm[BLOCK_MAX_PARTITIONS])
```

Комментарий исходника

```
@brief Compute averages and dominant directions for each partition in a 2 component texture.

@param      pi           The partition info for the current trial.
@param      blk          The image block color data to be compressed.
@param      component1   The first component included in the analysis.
@param      component2   The second component included in the analysis.
@param[out] pm           The output partition metrics.
                         - Only pi.partition_count array entries actually get initialized.
                         - Direction vectors @c pm.dir are not normalized.
```

<a id="sym-2079957"></a>

## compute_avgs_and_dirs_3_comp

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1434 · prototype

```
void compute_avgs_and_dirs_3_comp(const partition_info & pi,const image_block & blk,unsigned int omitted_component,partition_metrics pm[BLOCK_MAX_PARTITIONS])
```

Комментарий исходника

```
@brief Compute averages and dominant directions for each partition in a 3 component texture.

@param      pi                  The partition info for the current trial.
@param      blk                 The image block color data to be compressed.
@param      omitted_component   The component excluded from the analysis.
@param[out] pm                  The output partition metrics.
                                - Only pi.partition_count array entries actually get initialized.
                                - Direction vectors @c pm.dir are not normalized.
```

<a id="sym-2079958"></a>

## compute_avgs_and_dirs_3_comp_rgb

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1452 · prototype

```
void compute_avgs_and_dirs_3_comp_rgb(const partition_info & pi,const image_block & blk,partition_metrics pm[BLOCK_MAX_PARTITIONS])
```

Комментарий исходника

```
@brief Compute averages and dominant directions for each partition in a 3 component texture.

This is a specialization of @c compute_avgs_and_dirs_3_comp where the omitted component is
always alpha, a common case during partition search.

@param      pi    The partition info for the current trial.
@param      blk   The image block color data to be compressed.
@param[out] pm    The output partition metrics.
                  - Only pi.partition_count array entries actually get initialized.
                  - Direction vectors @c pm.dir are not normalized.
```

<a id="sym-2079959"></a>

## compute_avgs_and_dirs_4_comp

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1466 · prototype

```
void compute_avgs_and_dirs_4_comp(const partition_info & pi,const image_block & blk,partition_metrics pm[BLOCK_MAX_PARTITIONS])
```

Комментарий исходника

```
@brief Compute averages and dominant directions for each partition in a 4 component texture.

@param      pi    The partition info for the current trial.
@param      blk   The image block color data to be compressed.
@param[out] pm    The output partition metrics.
                  - Only pi.partition_count array entries actually get initialized.
                  - Direction vectors @c pm.dir are not normalized.
```

<a id="sym-2079960"></a>

## compute_error_squared_rgb

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1487 · prototype

```
void compute_error_squared_rgb(const partition_info & pi,const image_block & blk,partition_lines3 plines[BLOCK_MAX_PARTITIONS],float & uncor_error,float & samec_error)
```

Комментарий исходника

```
@brief Compute the RGB error for uncorrelated and same chroma projections.

The output of compute averages and dirs is post processed to define two lines, both of which go
through the mean-color-value.  One line has a direction defined by the dominant direction; this
is used to assess the error from using an uncorrelated color representation. The other line goes
through (0,0,0) and is used to assess the error from using an RGBS color representation.

This function computes the squared error when using these two representations.

@param         pi            The partition info for the current trial.
@param         blk           The image block color data to be compressed.
@param[in,out] plines        Processed line inputs, and line length outputs.
@param[out]    uncor_error   The cumulative error for using the uncorrelated line.
@param[out]    samec_error   The cumulative error for using the same chroma line.
```

<a id="sym-2079961"></a>

## compute_error_squared_rgba

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1513 · prototype

```
void compute_error_squared_rgba(const partition_info & pi,const image_block & blk,const processed_line4 uncor_plines[BLOCK_MAX_PARTITIONS],const processed_line4 samec_plines[BLOCK_MAX_PARTITIONS],float uncor_lengths[BLOCK_MAX_PARTITIONS],float samec_lengths[BLOCK_MAX_PARTITIONS],float & uncor_error,float & samec_error)
```

Комментарий исходника

```
@brief Compute the RGBA error for uncorrelated and same chroma projections.

The output of compute averages and dirs is post processed to define two lines, both of which go
through the mean-color-value.  One line has a direction defined by the dominant direction; this
is used to assess the error from using an uncorrelated color representation. The other line goes
through (0,0,0,1) and is used to assess the error from using an RGBS color representation.

This function computes the squared error when using these two representations.

@param      pi              The partition info for the current trial.
@param      blk             The image block color data to be compressed.
@param      uncor_plines    Processed uncorrelated partition lines for each partition.
@param      samec_plines    Processed same chroma partition lines for each partition.
@param[out] uncor_lengths   The length of each components deviation from the line.
@param[out] samec_lengths   The length of each components deviation from the line.
@param[out] uncor_error     The cumulative error for using the uncorrelated line.
@param[out] samec_error     The cumulative error for using the same chroma line.
```

<a id="sym-2079962"></a>

## find_best_partition_candidates

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1540 · prototype

```
unsigned int find_best_partition_candidates(const block_size_descriptor & bsd,const image_block & blk,unsigned int partition_count,unsigned int partition_search_limit,unsigned int best_partitions[TUNE_MAX_PARTITIIONING_CANDIDATES],unsigned int requested_candidates)
```

Комментарий исходника

```
@brief Find the best set of partitions to trial for a given block.

On return the @c best_partitions list will contain the two best partition
candidates; one assuming data has uncorrelated chroma and one assuming the
data has correlated chroma. The best candidate is returned first in the list.

@param      bsd                      The block size information.
@param      blk                      The image block color data to compress.
@param      partition_count          The number of partitions in the block.
@param      partition_search_limit   The number of candidate partition encodings to trial.
@param[out] best_partitions          The best partition candidates.
@param      requested_candidates     The number of requsted partitionings. May return fewer if
                                     candidates are not avaiable.

@return The actual number of candidates returned.
```

<a id="sym-2079963"></a>

## init_compute_averages

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1567 · prototype

```
unsigned int init_compute_averages(const astcenc_image & img,unsigned int alpha_kernel_radius,const astcenc_swizzle & swz,avg_args & ag)
```

Комментарий исходника

```
@brief Setup computation of regional averages in an image.

This must be done by only a single thread per image, before any thread calls
@c compute_averages().

Results are written back into @c img->input_alpha_averages.

@param      img                   The input image data, also holds output data.
@param      alpha_kernel_radius   The kernel radius (in pixels) for alpha mods.
@param      swz                   Input data component swizzle.
@param[out] ag                    The average variance arguments to init.

@return The number of tasks in the processing stage.
```

<a id="sym-2079964"></a>

## compute_pixel_region_variance

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1582 · prototype

```
void compute_pixel_region_variance(astcenc_contexti & ctx,const pixel_region_args & arg)
```

Комментарий исходника

```
@brief Compute averages for a pixel region.

The routine computes both in a single pass, using a summed-area table to decouple the running
time from the averaging/variance kernel size.

@param[out] ctx   The compressor context storing the output data.
@param      arg   The input parameter structure.
```

<a id="sym-2079965"></a>

## load_image_block

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1597 · prototype

```
void load_image_block(astcenc_profile decode_mode,const astcenc_image & img,image_block & blk,const block_size_descriptor & bsd,unsigned int xpos,unsigned int ypos,unsigned int zpos,const astcenc_swizzle & swz)
```

Комментарий исходника

```
@brief Load a single image block from the input image.

@param      decode_mode   The compression color profile.
@param      img           The input image data.
@param[out] blk           The image block to populate.
@param      bsd           The block size information.
@param      xpos          The block X coordinate in the input image.
@param      ypos          The block Y coordinate in the input image.
@param      zpos          The block Z coordinate in the input image.
@param      swz           The swizzle to apply on load.
```

<a id="sym-2079966"></a>

## load_image_block_fast_ldr

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1622 · prototype

```
void load_image_block_fast_ldr(astcenc_profile decode_mode,const astcenc_image & img,image_block & blk,const block_size_descriptor & bsd,unsigned int xpos,unsigned int ypos,unsigned int zpos,const astcenc_swizzle & swz)
```

Комментарий исходника

```
@brief Load a single image block from the input image.

This specialized variant can be used only if the block is 2D LDR U8 data,
with no swizzle.

@param      decode_mode   The compression color profile.
@param      img           The input image data.
@param[out] blk           The image block to populate.
@param      bsd           The block size information.
@param      xpos          The block X coordinate in the input image.
@param      ypos          The block Y coordinate in the input image.
@param      zpos          The block Z coordinate in the input image.
@param      swz           The swizzle to apply on load.
```

<a id="sym-2079967"></a>

## store_image_block

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1643 · prototype

```
void store_image_block(astcenc_image & img,const image_block & blk,const block_size_descriptor & bsd,unsigned int xpos,unsigned int ypos,unsigned int zpos,const astcenc_swizzle & swz)
```

Комментарий исходника

```
@brief Store a single image block to the output image.

@param[out] img    The output image data.
@param      blk    The image block to export.
@param      bsd    The block size information.
@param      xpos   The block X coordinate in the input image.
@param      ypos   The block Y coordinate in the input image.
@param      zpos   The block Z coordinate in the input image.
@param      swz    The swizzle to apply on store.
```

<a id="sym-2079968"></a>

## compute_ideal_colors_and_weights_1plane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1667 · prototype

```
void compute_ideal_colors_and_weights_1plane(const image_block & blk,const partition_info & pi,endpoints_and_weights & ei)
```

Комментарий исходника

```
@brief Compute ideal endpoint colors and weights for 1 plane of weights.

The ideal endpoints define a color line for the partition. For each texel the ideal weight
defines an exact position on the partition color line. We can then use these to assess the error
introduced by removing and quantizing the weight grid.

@param      blk   The image block color data to compress.
@param      pi    The partition info for the current trial.
@param[out] ei    The endpoint and weight values.
```

<a id="sym-2079969"></a>

## compute_ideal_colors_and_weights_2planes

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1685 · prototype

```
void compute_ideal_colors_and_weights_2planes(const block_size_descriptor & bsd,const image_block & blk,unsigned int plane2_component,endpoints_and_weights & ei1,endpoints_and_weights & ei2)
```

Комментарий исходника

```
@brief Compute ideal endpoint colors and weights for 2 planes of weights.

The ideal endpoints define a color line for the partition. For each texel the ideal weight
defines an exact position on the partition color line. We can then use these to assess the error
introduced by removing and quantizing the weight grid.

@param      bsd                The block size information.
@param      blk                The image block color data to compress.
@param      plane2_component   The component assigned to plane 2.
@param[out] ei1                The endpoint and weight values for plane 1.
@param[out] ei2                The endpoint and weight values for plane 2.
```

<a id="sym-2079970"></a>

## compute_ideal_weights_for_decimation

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1707 · prototype

```
void compute_ideal_weights_for_decimation(const endpoints_and_weights & ei,const decimation_info & di,float * dec_weight_ideal_value)
```

Комментарий исходника

```
@brief Compute the optimal unquantized weights for a decimation table.

After computing ideal weights for the case for a complete weight grid, we we want to compute the
ideal weights for the case where weights exist only for some texels. We do this with a
steepest-descent grid solver which works as follows:

First, for each actual weight, perform a weighted averaging of the texels affected by the weight.
Then, set step size to <some initial value> and attempt one step towards the original ideal
weight if it helps to reduce error.

@param      ei                       The non-decimated endpoints and weights.
@param      di                       The selected weight decimation.
@param[out] dec_weight_ideal_value   The ideal values for the decimated weight set.
```

<a id="sym-2079971"></a>

## compute_quantized_weights_for_decimation

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1726 · prototype

```
void compute_quantized_weights_for_decimation(const decimation_info & di,float low_bound,float high_bound,const float * dec_weight_ideal_value,float * dec_weight_quant_uvalue,uint8_t * dec_weight_uquant,quant_method quant_level)
```

Комментарий исходника

```
@brief Compute the optimal quantized weights for a decimation table.

We test the two closest weight indices in the allowed quantization range and keep the weight that
is the closest match.

@param      di                        The selected weight decimation.
@param      low_bound                 The lowest weight allowed.
@param      high_bound                The highest weight allowed.
@param      dec_weight_ideal_value    The ideal weight set.
@param[out] dec_weight_quant_uvalue   The output quantized weight as a float.
@param[out] dec_weight_uquant         The output quantized weight as encoded int.
@param      quant_level               The desired weight quant level.
```

<a id="sym-2079972"></a>

## compute_error_of_weight_set_1plane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1748 · prototype

```
float compute_error_of_weight_set_1plane(const endpoints_and_weights & eai,const decimation_info & di,const float * dec_weight_quant_uvalue)
```

Комментарий исходника

```
@brief Compute the error of a decimated weight set for 1 plane.

After computing ideal weights for the case with one weight per texel, we want to compute the
error for decimated weight grids where weights are stored at a lower resolution. This function
computes the error of the reduced grid, compared to the full grid.

@param eai                       The ideal weights for the full grid.
@param di                        The selected weight decimation.
@param dec_weight_quant_uvalue   The quantized weights for the decimated grid.

@return The accumulated error.
```

<a id="sym-2079973"></a>

## compute_error_of_weight_set_2planes

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1768 · prototype

```
float compute_error_of_weight_set_2planes(const endpoints_and_weights & eai1,const endpoints_and_weights & eai2,const decimation_info & di,const float * dec_weight_quant_uvalue_plane1,const float * dec_weight_quant_uvalue_plane2)
```

Комментарий исходника

```
@brief Compute the error of a decimated weight set for 2 planes.

After computing ideal weights for the case with one weight per texel, we want to compute the
error for decimated weight grids where weights are stored at a lower resolution. This function
computes the error of the reduced grid, compared to the full grid.

@param eai1                             The ideal weights for the full grid and plane 1.
@param eai2                             The ideal weights for the full grid and plane 2.
@param di                               The selected weight decimation.
@param dec_weight_quant_uvalue_plane1   The quantized weights for the decimated grid plane 1.
@param dec_weight_quant_uvalue_plane2   The quantized weights for the decimated grid plane 2.

@return The accumulated error.
```

<a id="sym-2079974"></a>

## pack_color_endpoints

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1791 · prototype

```
uint8_t pack_color_endpoints(vfloat4 color0,vfloat4 color1,vfloat4 rgbs_color,vfloat4 rgbo_color,int format,uint8_t * output,quant_method quant_level)
```

Комментарий исходника

```
@brief Pack a single pair of color endpoints as effectively as possible.

The user requests a base color endpoint mode in @c format, but the quantizer may choose a
delta-based representation. It will report back the format variant it actually used.

@param      color0        The input unquantized color0 endpoint for absolute endpoint pairs.
@param      color1        The input unquantized color1 endpoint for absolute endpoint pairs.
@param      rgbs_color    The input unquantized RGBS variant endpoint for same chroma endpoints.
@param      rgbo_color    The input unquantized RGBS variant endpoint for HDR endpoints.
@param      format        The desired base format.
@param[out] output        The output storage for the quantized colors/
@param      quant_level   The quantization level requested.

@return The actual endpoint mode used.
```

<a id="sym-2079975"></a>

## unpack_color_endpoints

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1813 · prototype

```
void unpack_color_endpoints(astcenc_profile decode_mode,int format,quant_method quant_level,const uint8_t * input,bool & rgb_hdr,bool & alpha_hdr,vint4 & output0,vint4 & output1)
```

Комментарий исходника

```
@brief Unpack a single pair of encoded and quantized color endpoints.

@param      decode_mode   The decode mode (LDR, HDR).
@param      format        The color endpoint mode used.
@param      quant_level   The quantization level used.
@param      input         The raw array of encoded input integers. The length of this array
                          depends on @c format; it can be safely assumed to be large enough.
@param[out] rgb_hdr       Is the endpoint using HDR for the RGB channels?
@param[out] alpha_hdr     Is the endpoint using HDR for the A channel?
@param[out] output0       The output color for endpoint 0.
@param[out] output1       The output color for endpoint 1.
```

<a id="sym-2079976"></a>

## unpack_weights

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1836 · prototype

```
void unpack_weights(const block_size_descriptor & bsd,const symbolic_compressed_block & scb,const decimation_info & di,bool is_dual_plane,int weights_plane1[BLOCK_MAX_TEXELS],int weights_plane2[BLOCK_MAX_TEXELS])
```

Комментарий исходника

```
@brief Unpack a set of quantized and decimated weights.

TODO: Can we skip this for non-decimated weights now that the @c scb is
already storing unquantized weights?

@param      bsd              The block size information.
@param      scb              The symbolic compressed encoding.
@param      di               The weight grid decimation table.
@param      is_dual_plane    @c true if this is a dual plane block, @c false otherwise.
@param[out] weights_plane1   The output array for storing the plane 1 weights.
@param[out] weights_plane2   The output array for storing the plane 2 weights.
```

<a id="sym-2079977"></a>

## compute_ideal_endpoint_formats

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1867 · prototype

```
unsigned int compute_ideal_endpoint_formats(const partition_info & pi,const image_block & blk,const endpoints & ep,const int8_t * qwt_bitcounts,const float * qwt_errors,unsigned int tune_candidate_limit,unsigned int start_block_mode,unsigned int end_block_mode,uint8_t partition_format_specifiers[TUNE_MAX_TRIAL_CANDIDATES][BLOCK_MAX_PARTITIONS],int block_mode[TUNE_MAX_TRIAL_CANDIDATES],quant_method quant_level[TUNE_MAX_TRIAL_CANDIDATES],quant_method quant_level_mod[TUNE_MAX_TRIAL_CANDIDATES],compression_working_buffers & tmpbuf)
```

Комментарий исходника

```
@brief Identify, for each mode, which set of color endpoint produces the best result.

Returns the best @c tune_candidate_limit best looking modes, along with the ideal color encoding
combination for each. The modified quantization level can be used when all formats are the same,
as this frees up two additional bits of storage.

@param      pi                            The partition info for the current trial.
@param      blk                           The image block color data to compress.
@param      ep                            The ideal endpoints.
@param      qwt_bitcounts                 Bit counts for different quantization methods.
@param      qwt_errors                    Errors for different quantization methods.
@param      tune_candidate_limit          The max number of candidates to return, may be less.
@param      start_block_mode              The first block mode to inspect.
@param      end_block_mode                The last block mode to inspect.
@param[out] partition_format_specifiers   The best formats per partition.
@param[out] block_mode                    The best packed block mode indexes.
@param[out] quant_level                   The best color quant level.
@param[out] quant_level_mod               The best color quant level if endpoints are the same.
@param[out] tmpbuf                        Preallocated scratch buffers for the compressor.

@return The actual number of candidate matches returned.
```

<a id="sym-2079978"></a>

## recompute_ideal_colors_1plane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1896 · prototype

```
void recompute_ideal_colors_1plane(const image_block & blk,const partition_info & pi,const decimation_info & di,const uint8_t * dec_weights_uquant,endpoints & ep,vfloat4 rgbs_vectors[BLOCK_MAX_PARTITIONS],vfloat4 rgbo_vectors[BLOCK_MAX_PARTITIONS])
```

Комментарий исходника

```
@brief For a given 1 plane weight set recompute the endpoint colors.

As we quantize and decimate weights the optimal endpoint colors may change slightly, so we must
recompute the ideal colors for a specific weight set.

@param         blk                  The image block color data to compress.
@param         pi                   The partition info for the current trial.
@param         di                   The weight grid decimation table.
@param         dec_weights_uquant   The quantized weight set.
@param[in,out] ep                   The color endpoints (modifed in place).
@param[out]    rgbs_vectors         The RGB+scale vectors for LDR blocks.
@param[out]    rgbo_vectors         The RGB+offset vectors for HDR blocks.
```

<a id="sym-2079979"></a>

## recompute_ideal_colors_2planes

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1921 · prototype

```
void recompute_ideal_colors_2planes(const image_block & blk,const block_size_descriptor & bsd,const decimation_info & di,const uint8_t * dec_weights_uquant_plane1,const uint8_t * dec_weights_uquant_plane2,endpoints & ep,vfloat4 & rgbs_vector,vfloat4 & rgbo_vector,int plane2_component)
```

Комментарий исходника

```
@brief For a given 2 plane weight set recompute the endpoint colors.

As we quantize and decimate weights the optimal endpoint colors may change slightly, so we must
recompute the ideal colors for a specific weight set.

@param         blk                         The image block color data to compress.
@param         bsd                         The block_size descriptor.
@param         di                          The weight grid decimation table.
@param         dec_weights_uquant_plane1   The quantized weight set for plane 1.
@param         dec_weights_uquant_plane2   The quantized weight set for plane 2.
@param[in,out] ep                          The color endpoints (modifed in place).
@param[out]    rgbs_vector                 The RGB+scale color for LDR blocks.
@param[out]    rgbo_vector                 The RGB+offset color for HDR blocks.
@param         plane2_component            The component assigned to plane 2.
```

<a id="sym-2079980"></a>

## prepare_angular_tables

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1935 · prototype

```
void prepare_angular_tables()
```

Комментарий исходника

```
@brief Expand the angular tables needed for the alternative to PCA that we use.
```

<a id="sym-2079981"></a>

## compute_angular_endpoints_1plane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1946 · prototype

```
void compute_angular_endpoints_1plane(bool only_always,const block_size_descriptor & bsd,const float * dec_weight_ideal_value,unsigned int max_weight_quant,compression_working_buffers & tmpbuf)
```

Комментарий исходника

```
@brief Compute the angular endpoints for one plane for each block mode.

@param      only_always              Only consider block modes that are always enabled.
@param      bsd                      The block size descriptor for the current trial.
@param      dec_weight_ideal_value   The ideal decimated unquantized weight values.
@param      max_weight_quant         The maximum block mode weight quantization allowed.
@param[out] tmpbuf                   Preallocated scratch buffers for the compressor.
```

<a id="sym-2079982"></a>

## compute_angular_endpoints_2planes

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1961 · prototype

```
void compute_angular_endpoints_2planes(const block_size_descriptor & bsd,const float * dec_weight_ideal_value,unsigned int max_weight_quant,compression_working_buffers & tmpbuf)
```

Комментарий исходника

```
@brief Compute the angular endpoints for two planes for each block mode.

@param      bsd                      The block size descriptor for the current trial.
@param      dec_weight_ideal_value   The ideal decimated unquantized weight values.
@param      max_weight_quant         The maximum block mode weight quantization allowed.
@param[out] tmpbuf                   Preallocated scratch buffers for the compressor.
```

<a id="sym-2079983"></a>

## compress_block

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1979 · prototype

```
void compress_block(const astcenc_contexti & ctx,const image_block & blk,physical_compressed_block & pcb,compression_working_buffers & tmpbuf)
```

Комментарий исходника

```
@brief Compress an image block into a physical block.

@param      ctx      The compressor context and configuration.
@param      blk      The image block color data to compress.
@param[out] pcb      The physical compressed block output.
@param[out] tmpbuf   Preallocated scratch buffers for the compressor.
```

<a id="sym-2079984"></a>

## decompress_symbolic_block

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 1995 · prototype

```
void decompress_symbolic_block(astcenc_profile decode_mode,const block_size_descriptor & bsd,int xpos,int ypos,int zpos,const symbolic_compressed_block & scb,image_block & blk)
```

Комментарий исходника

```
@brief Decompress a symbolic block in to an image block.

@param      decode_mode   The decode mode (LDR, HDR, etc).
@param      bsd           The block size information.
@param      xpos          The X coordinate of the block in the overall image.
@param      ypos          The Y coordinate of the block in the overall image.
@param      zpos          The Z coordinate of the block in the overall image.
@param[out] blk           The decompressed image block color data.
```

<a id="sym-2079985"></a>

## compute_symbolic_block_difference_2plane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 2019 · prototype

```
float compute_symbolic_block_difference_2plane(const astcenc_config & config,const block_size_descriptor & bsd,const symbolic_compressed_block & scb,const image_block & blk)
```

Комментарий исходника

```
@brief Compute the error between a symbolic block and the original input data.

This function is specialized for 2 plane and 1 partition search.

In RGBM mode this will reject blocks that attempt to encode a zero M value.

@param config   The compressor config.
@param bsd      The block size information.
@param scb      The symbolic compressed encoding.
@param blk      The original image block color data.

@return Returns the computed error, or a negative value if the encoding
        should be rejected for any reason.
```

<a id="sym-2079986"></a>

## compute_symbolic_block_difference_1plane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 2040 · prototype

```
float compute_symbolic_block_difference_1plane(const astcenc_config & config,const block_size_descriptor & bsd,const symbolic_compressed_block & scb,const image_block & blk)
```

Комментарий исходника

```
@brief Compute the error between a symbolic block and the original input data.

This function is specialized for 1 plane and N partition search.

In RGBM mode this will reject blocks that attempt to encode a zero M value.

@param config   The compressor config.
@param bsd      The block size information.
@param scb      The symbolic compressed encoding.
@param blk      The original image block color data.

@return Returns the computed error, or a negative value if the encoding
        should be rejected for any reason.
```

<a id="sym-2079987"></a>

## compute_symbolic_block_difference_1plane_1partition

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 2061 · prototype

```
float compute_symbolic_block_difference_1plane_1partition(const astcenc_config & config,const block_size_descriptor & bsd,const symbolic_compressed_block & scb,const image_block & blk)
```

Комментарий исходника

```
@brief Compute the error between a symbolic block and the original input data.

This function is specialized for 1 plane and 1 partition search.

In RGBM mode this will reject blocks that attempt to encode a zero M value.

@param config   The compressor config.
@param bsd      The block size information.
@param scb      The symbolic compressed encoding.
@param blk      The original image block color data.

@return Returns the computed error, or a negative value if the encoding
        should be rejected for any reason.
```

<a id="sym-2079988"></a>

## symbolic_to_physical

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 2077 · prototype

```
void symbolic_to_physical(const block_size_descriptor & bsd,const symbolic_compressed_block & scb,physical_compressed_block & pcb)
```

Комментарий исходника

```
@brief Convert a symbolic representation into a binary physical encoding.

It is assumed that the symbolic encoding is valid and encodable, or
previously flagged as an error block if an error color it to be encoded.

@param      bsd   The block size information.
@param      scb   The symbolic representation.
@param[out] pcb   The binary encoded data.
```

<a id="sym-2079989"></a>

## physical_to_symbolic

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 2092 · prototype

```
void physical_to_symbolic(const block_size_descriptor & bsd,const physical_compressed_block & pcb,symbolic_compressed_block & scb)
```

Комментарий исходника

```
@brief Convert a binary physical encoding into a symbolic representation.

This function can cope with arbitrary input data; output blocks will be
flagged as an error block if the encoding is invalid.

@param      bsd   The block size information.
@param      pcb   The binary encoded data.
@param[out] scb   The output symbolic representation.
```

<a id="sym-2079990"></a>

## cpu_supports_popcnt

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 2105 · prototype

```
bool cpu_supports_popcnt()
```

Комментарий исходника

```
@brief Run-time detection if the host CPU supports the POPCNT extension.

@return @c true if supported, @c false if not.
```

<a id="sym-2079991"></a>

## cpu_supports_f16c

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 2112 · prototype

```
bool cpu_supports_f16c()
```

Комментарий исходника

```
@brief Run-time detection if the host CPU supports F16C extension.

@return @c true if supported, @c false if not.
```

<a id="sym-2079992"></a>

## cpu_supports_sse41

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 2119 · prototype

```
bool cpu_supports_sse41()
```

Комментарий исходника

```
@brief Run-time detection if the host CPU supports SSE 4.1 extension.

@return @c true if supported, @c false if not.
```

<a id="sym-2079993"></a>

## cpu_supports_avx2

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 2126 · prototype

```
bool cpu_supports_avx2()
```

Комментарий исходника

```
@brief Run-time detection if the host CPU supports AVX 2 extension.

@return @c true if supported, @c false if not.
```

<a id="sym-2079994"></a>

## aligned_malloc

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 2139 · function

```
T * aligned_malloc(size_t size,size_t align)
```

AST · строки 2139–2156

```
2141 Объявляет — void* ptr;
2142 Объявляет — int error = 0;
2144 Ветка препроцессора — #if defined(_WIN32)
2145   Записывает в ptr значение _aligned_malloc(size, align)
2146   Ветка препроцессора — #else
2147     Записывает в error значение posix_memalign(&ptr, align, size)
2150 Если (error || (!ptr))
2152   Возвращает nullptr
2155 Возвращает static_cast<T*>(ptr)
```

<a id="sym-2079995"></a>

## aligned_free

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal.h, строка 2164 · function

```
void aligned_free(T * ptr)
```

AST · строки 2164–2171

```
2166 Ветка препроцессора — #if defined(_WIN32)
2167   Вызывает _aligned_free(reinterpret_cast<void*>(ptr))
2168   Ветка препроцессора — #else
2169     Вызывает free(reinterpret_cast<void*>(ptr))
```

<a id="sym-2079996"></a>

## ParallelManager::ParallelManager

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal_entry.h, строка 123 · function

```
ParallelManager::ParallelManager()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает reset()
```

<a id="sym-2079997"></a>

## ParallelManager::reset

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal_entry.h, строка 134 · function

```
void ParallelManager::reset()
```

AST · строки 134–141

```
136 Записывает в m_init_done значение false
137 Записывает в m_term_done значение false
138 Записывает в m_start_count значение 0
139 Записывает в m_done_count значение 0
140 Записывает в m_task_count значение 0
```

<a id="sym-2079998"></a>

## ParallelManager::init

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal_entry.h, строка 152 · function

```
void ParallelManager::init(std::function<unsigned int (void)> init_func)
```

AST · строки 152–160

```
154 Объявляет — std::lock_guard<std::mutex> lck(m_lock);
155 Если (!m_init_done)
157   Записывает в m_task_count значение init_func()
158   Записывает в m_init_done значение true
```

<a id="sym-2079999"></a>

## ParallelManager::init

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal_entry.h, строка 170 · function

```
void ParallelManager::init(unsigned int task_count)
```

AST · строки 170–178

```
172 Объявляет — std::lock_guard<std::mutex> lck(m_lock);
173 Если (!m_init_done)
175   Записывает в m_task_count значение task_count
176   Записывает в m_init_done значение true
```

<a id="sym-2080000"></a>

## ParallelManager::get_task_assignment

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal_entry.h, строка 190 · function

```
unsigned int ParallelManager::get_task_assignment(unsigned int granule,unsigned int & count)
```

AST · строки 190–201

```
192 Объявляет — unsigned int base = m_start_count.fetch_add(granule, std::memory_order_relaxed);
193 Если (base >= m_task_count)
195   Записывает в count значение 0
196   Возвращает 0
199 Записывает в count значение astc::min(m_task_count - base, granule)
200 Возвращает base
```

