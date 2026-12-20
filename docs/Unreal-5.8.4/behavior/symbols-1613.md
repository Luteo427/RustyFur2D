# Записи 1612001–1613000

[По модулям](README.md) · [Предыдущий том](symbols-1612.md) · [Следующий том](symbols-1614.md)

<a id="sym-1612001"></a>

## boost::asio::basic_seq_packet_socket::initiate_async_receive_with_flags::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_seq_packet_socket.hpp, строка 794 · function

```
const executor_type & boost::asio::basic_seq_packet_socket::initiate_async_receive_with_flags::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 794–797

```
796 Возвращает self_->get_executor()
```

<a id="sym-1612002"></a>

## boost::asio::basic_seq_packet_socket::initiate_async_receive_with_flags::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_seq_packet_socket.hpp, строка 800 · function

```
void boost::asio::basic_seq_packet_socket::initiate_async_receive_with_flags::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags * out_flags) const
```

AST с фрагментами · строки 800–813

```
807 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
807 Операция — type_check
809 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
810 Вызывает self_->impl_.get_service().async_receive_with_flags( self_->impl_.get_implementation(), buffers, in_flags, *out_flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612003"></a>

## boost::asio::basic_serial_port::basic_serial_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 98 · function

```
boost::asio::basic_serial_port::basic_serial_port(const executor_type & ex)
```

AST · строки 98–101

```
99 Инициализирует — : impl_(0, ex)
100 Пустое тело функции.
```

<a id="sym-1612004"></a>

## boost::asio::basic_serial_port::basic_serial_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 112 · function

```
boost::asio::basic_serial_port::basic_serial_port(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 112–119

```
117 Инициализирует — : impl_(0, 0, context)
118 Пустое тело функции.
```

<a id="sym-1612005"></a>

## boost::asio::basic_serial_port::basic_serial_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 133 · function

```
boost::asio::basic_serial_port::basic_serial_port(const executor_type & ex,const char * device)
```

AST · строки 133–139

```
134 Инициализирует — : impl_(0, ex)
136 Объявляет — boost::system::error_code ec;
137 Вызывает impl_.get_service().open(impl_.get_implementation(), device, ec)
138 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612006"></a>

## boost::asio::basic_serial_port::basic_serial_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 154 · function

```
boost::asio::basic_serial_port::basic_serial_port(ExecutionContext & context,const char * device,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 154–163

```
158 Инициализирует — : impl_(0, 0, context)
160 Объявляет — boost::system::error_code ec;
161 Вызывает impl_.get_service().open(impl_.get_implementation(), device, ec)
162 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612007"></a>

## boost::asio::basic_serial_port::basic_serial_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 177 · function

```
boost::asio::basic_serial_port::basic_serial_port(const executor_type & ex,const std::string & device)
```

AST · строки 177–183

```
178 Инициализирует — : impl_(0, ex)
180 Объявляет — boost::system::error_code ec;
181 Вызывает impl_.get_service().open(impl_.get_implementation(), device, ec)
182 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612008"></a>

## boost::asio::basic_serial_port::basic_serial_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 198 · function

```
boost::asio::basic_serial_port::basic_serial_port(ExecutionContext & context,const std::string & device,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 198–207

```
202 Инициализирует — : impl_(0, 0, context)
204 Объявляет — boost::system::error_code ec;
205 Вызывает impl_.get_service().open(impl_.get_implementation(), device, ec)
206 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612009"></a>

## boost::asio::basic_serial_port::basic_serial_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 222 · function

```
boost::asio::basic_serial_port::basic_serial_port(const executor_type & ex,const native_handle_type & native_serial_port)
```

AST · строки 222–230

```
224 Инициализирует — : impl_(0, ex)
226 Объявляет — boost::system::error_code ec;
227 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_serial_port, ec)
229 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1612010"></a>

## boost::asio::basic_serial_port::basic_serial_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 246 · function

```
boost::asio::basic_serial_port::basic_serial_port(ExecutionContext & context,const native_handle_type & native_serial_port,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 246–257

```
251 Инициализирует — : impl_(0, 0, context)
253 Объявляет — boost::system::error_code ec;
254 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_serial_port, ec)
256 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1612011"></a>

## boost::asio::basic_serial_port::basic_serial_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 270 · function

```
boost::asio::basic_serial_port::basic_serial_port(basic_serial_port && other)
```

AST · строки 270–273

```
271 Инициализирует — : impl_(std::move(other.impl_))
272 Пустое тело функции.
```

<a id="sym-1612012"></a>

## boost::asio::basic_serial_port::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 286 · function

```
basic_serial_port & boost::asio::basic_serial_port::operator =(basic_serial_port && other)
```

Границы Ctags · строки 286–290

```
288 Записывает в impl_ значение std::move(other.impl_)
289 Возвращает *this
```

<a id="sym-1612013"></a>

## boost::asio::basic_serial_port::basic_serial_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 309 · function

```
boost::asio::basic_serial_port::basic_serial_port(basic_serial_port<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 309–316

```
314 Инициализирует — : impl_(std::move(other.impl_))
315 Пустое тело функции.
```

<a id="sym-1612014"></a>

## boost::asio::basic_serial_port::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 334 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_serial_port &> boost::asio::basic_serial_port::operator =(basic_serial_port<Executor1> && other)
```

AST · строки 334–339

```
336 Объявляет — basic_serial_port tmp(std::move(other));
337 Записывает в impl_ значение std::move(tmp.impl_)
338 Возвращает *this
```

<a id="sym-1612015"></a>

## boost::asio::basic_serial_port::~basic_serial_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 347 · function

```
boost::asio::basic_serial_port::~basic_serial_port()
```

AST · строки 347–349

```
348 Пустое тело функции.
```

<a id="sym-1612016"></a>

## boost::asio::basic_serial_port::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 352 · function

```
const executor_type & boost::asio::basic_serial_port::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 352–355

```
354 Возвращает impl_.get_executor()
```

<a id="sym-1612017"></a>

## boost::asio::basic_serial_port::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 366 · function

```
lowest_layer_type & boost::asio::basic_serial_port::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 366–369

```
368 Возвращает *this
```

<a id="sym-1612018"></a>

## boost::asio::basic_serial_port::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 380 · function

```
const lowest_layer_type & boost::asio::basic_serial_port::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 380–383

```
382 Возвращает *this
```

<a id="sym-1612019"></a>

## boost::asio::basic_serial_port::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 393 · function

```
void boost::asio::basic_serial_port::open(const std::string & device)
```

AST · строки 393–398

```
395 Объявляет — boost::system::error_code ec;
396 Вызывает impl_.get_service().open(impl_.get_implementation(), device, ec)
397 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612020"></a>

## boost::asio::basic_serial_port::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 409 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_serial_port::open(const std::string & device,boost::system::error_code & ec)
```

AST · строки 409–414

```
412 Вызывает impl_.get_service().open(impl_.get_implementation(), device, ec)
413 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612021"></a>

## boost::asio::basic_serial_port::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 424 · function

```
void boost::asio::basic_serial_port::assign(const native_handle_type & native_serial_port)
```

AST · строки 424–430

```
426 Объявляет — boost::system::error_code ec;
427 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_serial_port, ec)
429 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1612022"></a>

## boost::asio::basic_serial_port::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 440 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_serial_port::assign(const native_handle_type & native_serial_port,boost::system::error_code & ec)
```

AST · строки 440–446

```
443 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_serial_port, ec)
445 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612023"></a>

## boost::asio::basic_serial_port::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 449 · function

```
bool boost::asio::basic_serial_port::is_open() const
```

AST · строки 449–452

```
451 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-1612024"></a>

## boost::asio::basic_serial_port::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 462 · function

```
void boost::asio::basic_serial_port::close()
```

AST · строки 462–467

```
464 Объявляет — boost::system::error_code ec;
465 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
466 Вызывает boost::asio::detail::throw_error(ec, "close")
```

<a id="sym-1612025"></a>

## boost::asio::basic_serial_port::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 477 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_serial_port::close(boost::system::error_code & ec)
```

AST · строки 477–481

```
479 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
480 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612026"></a>

## boost::asio::basic_serial_port::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 489 · function

```
native_handle_type boost::asio::basic_serial_port::native_handle()
```

AST · строки 489–492

```
491 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-1612027"></a>

## boost::asio::basic_serial_port::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 502 · function

```
void boost::asio::basic_serial_port::cancel()
```

AST · строки 502–507

```
504 Объявляет — boost::system::error_code ec;
505 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
506 Вызывает boost::asio::detail::throw_error(ec, "cancel")
```

<a id="sym-1612028"></a>

## boost::asio::basic_serial_port::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 517 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_serial_port::cancel(boost::system::error_code & ec)
```

AST · строки 517–521

```
519 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
520 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612029"></a>

## boost::asio::basic_serial_port::send_break

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 530 · function

```
void boost::asio::basic_serial_port::send_break()
```

AST · строки 530–535

```
532 Объявляет — boost::system::error_code ec;
533 Вызывает impl_.get_service().send_break(impl_.get_implementation(), ec)
534 Вызывает boost::asio::detail::throw_error(ec, "send_break")
```

<a id="sym-1612030"></a>

## boost::asio::basic_serial_port::send_break

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 544 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_serial_port::send_break(boost::system::error_code & ec)
```

AST · строки 544–548

```
546 Вызывает impl_.get_service().send_break(impl_.get_implementation(), ec)
547 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612031"></a>

## boost::asio::basic_serial_port::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 566 · function

```
void boost::asio::basic_serial_port::set_option(const SettableSerialPortOption & option)
```

AST · строки 566–571

```
568 Объявляет — boost::system::error_code ec;
569 Вызывает impl_.get_service().set_option(impl_.get_implementation(), option, ec)
570 Вызывает boost::asio::detail::throw_error(ec, "set_option")
```

<a id="sym-1612032"></a>

## boost::asio::basic_serial_port::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 589 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_serial_port::set_option(const SettableSerialPortOption & option,boost::system::error_code & ec)
```

AST · строки 589–594

```
592 Вызывает impl_.get_service().set_option(impl_.get_implementation(), option, ec)
593 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612033"></a>

## boost::asio::basic_serial_port::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 613 · function

```
void boost::asio::basic_serial_port::get_option(GettableSerialPortOption & option) const
```

AST · строки 613–618

```
615 Объявляет — boost::system::error_code ec;
616 Вызывает impl_.get_service().get_option(impl_.get_implementation(), option, ec)
617 Вызывает boost::asio::detail::throw_error(ec, "get_option")
```

<a id="sym-1612034"></a>

## boost::asio::basic_serial_port::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 637 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_serial_port::get_option(GettableSerialPortOption & option,boost::system::error_code & ec) const
```

AST · строки 637–642

```
640 Вызывает impl_.get_service().get_option(impl_.get_implementation(), option, ec)
641 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612035"></a>

## boost::asio::basic_serial_port::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 672 · function

```
std::size_t boost::asio::basic_serial_port::write_some(const ConstBufferSequence & buffers)
```

AST · строки 672–679

```
674 Объявляет — boost::system::error_code ec;
675 Объявляет — std::size_t s = impl_.get_service().write_some( impl_.get_implementation(), buffers, ec);
677 Вызывает boost::asio::detail::throw_error(ec, "write_some")
678 Возвращает s
```

<a id="sym-1612036"></a>

## boost::asio::basic_serial_port::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 698 · function

```
std::size_t boost::asio::basic_serial_port::write_some(const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 698–703

```
701 Возвращает impl_.get_service().write_some( impl_.get_implementation(), buffers, ec)
```

<a id="sym-1612037"></a>

## boost::asio::basic_serial_port::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 760 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_write_some> (),token,buffers)) boost::asio::basic_serial_port::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 760–770

```
767 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( initiate_async_write_some(this), token, buffers)
```

<a id="sym-1612038"></a>

## boost::asio::basic_serial_port::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 801 · function

```
std::size_t boost::asio::basic_serial_port::read_some(const MutableBufferSequence & buffers)
```

AST · строки 801–808

```
803 Объявляет — boost::system::error_code ec;
804 Объявляет — std::size_t s = impl_.get_service().read_some( impl_.get_implementation(), buffers, ec);
806 Вызывает boost::asio::detail::throw_error(ec, "read_some")
807 Возвращает s
```

<a id="sym-1612039"></a>

## boost::asio::basic_serial_port::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 828 · function

```
std::size_t boost::asio::basic_serial_port::read_some(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 828–833

```
831 Возвращает impl_.get_service().read_some( impl_.get_implementation(), buffers, ec)
```

<a id="sym-1612040"></a>

## boost::asio::basic_serial_port::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 891 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_read_some> (),token,buffers)) boost::asio::basic_serial_port::async_read_some(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 891–901

```
898 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( initiate_async_read_some(this), token, buffers)
```

<a id="sym-1612041"></a>

## boost::asio::basic_serial_port::basic_serial_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 905 · prototype

```
boost::asio::basic_serial_port::basic_serial_port(const basic_serial_port &)
```

Явное объявление · строки 905–905

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612042"></a>

## boost::asio::basic_serial_port::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 906 · prototype

```
basic_serial_port & boost::asio::basic_serial_port::operator =(const basic_serial_port &)
```

Явное объявление · строки 906–906

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612043"></a>

## boost::asio::basic_serial_port::initiate_async_write_some::initiate_async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 913 · function

```
boost::asio::basic_serial_port::initiate_async_write_some::initiate_async_write_some(basic_serial_port * self)
```

AST · строки 913–916

```
914 Инициализирует — : self_(self)
915 Пустое тело функции.
```

<a id="sym-1612044"></a>

## boost::asio::basic_serial_port::initiate_async_write_some::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 918 · function

```
const executor_type & boost::asio::basic_serial_port::initiate_async_write_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 918–921

```
920 Возвращает self_->get_executor()
```

<a id="sym-1612045"></a>

## boost::asio::basic_serial_port::initiate_async_write_some::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 924 · function

```
void boost::asio::basic_serial_port::initiate_async_write_some::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 924–935

```
929 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
929 Операция — type_check
931 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
932 Вызывает self_->impl_.get_service().async_write_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612046"></a>

## boost::asio::basic_serial_port::initiate_async_read_some::initiate_async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 946 · function

```
boost::asio::basic_serial_port::initiate_async_read_some::initiate_async_read_some(basic_serial_port * self)
```

AST · строки 946–949

```
947 Инициализирует — : self_(self)
948 Пустое тело функции.
```

<a id="sym-1612047"></a>

## boost::asio::basic_serial_port::initiate_async_read_some::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 951 · function

```
const executor_type & boost::asio::basic_serial_port::initiate_async_read_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 951–954

```
953 Возвращает self_->get_executor()
```

<a id="sym-1612048"></a>

## boost::asio::basic_serial_port::initiate_async_read_some::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_serial_port.hpp, строка 957 · function

```
void boost::asio::basic_serial_port::initiate_async_read_some::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 957–968

```
962 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
962 Операция — type_check
964 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
965 Вызывает self_->impl_.get_service().async_read_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612049"></a>

## boost::asio::basic_signal_set::basic_signal_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 123 · function

```
boost::asio::basic_signal_set::basic_signal_set(const executor_type & ex)
```

AST · строки 123–126

```
124 Инициализирует — : impl_(0, ex)
125 Пустое тело функции.
```

<a id="sym-1612050"></a>

## boost::asio::basic_signal_set::basic_signal_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 137 · function

```
boost::asio::basic_signal_set::basic_signal_set(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 137–144

```
142 Инициализирует — : impl_(0, 0, context)
143 Пустое тело функции.
```

<a id="sym-1612051"></a>

## boost::asio::basic_signal_set::basic_signal_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 160 · function

```
boost::asio::basic_signal_set::basic_signal_set(const executor_type & ex,int signal_number_1)
```

AST · строки 160–166

```
161 Инициализирует — : impl_(0, ex)
163 Объявляет — boost::system::error_code ec;
164 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_1, ec)
165 Вызывает boost::asio::detail::throw_error(ec, "add")
```

<a id="sym-1612052"></a>

## boost::asio::basic_signal_set::basic_signal_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 183 · function

```
boost::asio::basic_signal_set::basic_signal_set(ExecutionContext & context,int signal_number_1,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 183–193

```
188 Инициализирует — : impl_(0, 0, context)
190 Объявляет — boost::system::error_code ec;
191 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_1, ec)
192 Вызывает boost::asio::detail::throw_error(ec, "add")
```

<a id="sym-1612053"></a>

## boost::asio::basic_signal_set::basic_signal_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 212 · function

```
boost::asio::basic_signal_set::basic_signal_set(const executor_type & ex,int signal_number_1,int signal_number_2)
```

AST · строки 212–221

```
214 Инициализирует — : impl_(0, ex)
216 Объявляет — boost::system::error_code ec;
217 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_1, ec)
218 Вызывает boost::asio::detail::throw_error(ec, "add")
219 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_2, ec)
220 Вызывает boost::asio::detail::throw_error(ec, "add")
```

<a id="sym-1612054"></a>

## boost::asio::basic_signal_set::basic_signal_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 241 · function

```
boost::asio::basic_signal_set::basic_signal_set(ExecutionContext & context,int signal_number_1,int signal_number_2,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 241–254

```
247 Инициализирует — : impl_(0, 0, context)
249 Объявляет — boost::system::error_code ec;
250 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_1, ec)
251 Вызывает boost::asio::detail::throw_error(ec, "add")
252 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_2, ec)
253 Вызывает boost::asio::detail::throw_error(ec, "add")
```

<a id="sym-1612055"></a>

## boost::asio::basic_signal_set::basic_signal_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 276 · function

```
boost::asio::basic_signal_set::basic_signal_set(const executor_type & ex,int signal_number_1,int signal_number_2,int signal_number_3)
```

AST · строки 276–287

```
278 Инициализирует — : impl_(0, ex)
280 Объявляет — boost::system::error_code ec;
281 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_1, ec)
282 Вызывает boost::asio::detail::throw_error(ec, "add")
283 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_2, ec)
284 Вызывает boost::asio::detail::throw_error(ec, "add")
285 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_3, ec)
286 Вызывает boost::asio::detail::throw_error(ec, "add")
```

<a id="sym-1612056"></a>

## boost::asio::basic_signal_set::basic_signal_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 310 · function

```
boost::asio::basic_signal_set::basic_signal_set(ExecutionContext & context,int signal_number_1,int signal_number_2,int signal_number_3,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 310–325

```
316 Инициализирует — : impl_(0, 0, context)
318 Объявляет — boost::system::error_code ec;
319 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_1, ec)
320 Вызывает boost::asio::detail::throw_error(ec, "add")
321 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_2, ec)
322 Вызывает boost::asio::detail::throw_error(ec, "add")
323 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number_3, ec)
324 Вызывает boost::asio::detail::throw_error(ec, "add")
```

<a id="sym-1612057"></a>

## boost::asio::basic_signal_set::~basic_signal_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 333 · function

```
boost::asio::basic_signal_set::~basic_signal_set()
```

AST · строки 333–335

```
334 Пустое тело функции.
```

<a id="sym-1612058"></a>

## boost::asio::basic_signal_set::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 338 · function

```
const executor_type & boost::asio::basic_signal_set::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 338–341

```
340 Возвращает impl_.get_executor()
```

<a id="sym-1612059"></a>

## boost::asio::basic_signal_set::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 352 · function

```
void boost::asio::basic_signal_set::add(int signal_number)
```

AST · строки 352–357

```
354 Объявляет — boost::system::error_code ec;
355 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number, ec)
356 Вызывает boost::asio::detail::throw_error(ec, "add")
```

<a id="sym-1612060"></a>

## boost::asio::basic_signal_set::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 368 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_signal_set::add(int signal_number,boost::system::error_code & ec)
```

AST · строки 368–373

```
371 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number, ec)
372 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612061"></a>

## boost::asio::basic_signal_set::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 394 · function

```
void boost::asio::basic_signal_set::add(int signal_number,flags_t f)
```

AST · строки 394–399

```
396 Объявляет — boost::system::error_code ec;
397 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number, f, ec)
398 Вызывает boost::asio::detail::throw_error(ec, "add")
```

<a id="sym-1612062"></a>

## boost::asio::basic_signal_set::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 420 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_signal_set::add(int signal_number,flags_t f,boost::system::error_code & ec)
```

AST · строки 420–425

```
423 Вызывает impl_.get_service().add(impl_.get_implementation(), signal_number, f, ec)
424 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612063"></a>

## boost::asio::basic_signal_set::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 439 · function

```
void boost::asio::basic_signal_set::remove(int signal_number)
```

AST · строки 439–444

```
441 Объявляет — boost::system::error_code ec;
442 Вызывает impl_.get_service().remove(impl_.get_implementation(), signal_number, ec)
443 Вызывает boost::asio::detail::throw_error(ec, "remove")
```

<a id="sym-1612064"></a>

## boost::asio::basic_signal_set::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 458 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_signal_set::remove(int signal_number,boost::system::error_code & ec)
```

AST · строки 458–463

```
461 Вызывает impl_.get_service().remove(impl_.get_implementation(), signal_number, ec)
462 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612065"></a>

## boost::asio::basic_signal_set::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 474 · function

```
void boost::asio::basic_signal_set::clear()
```

AST · строки 474–479

```
476 Объявляет — boost::system::error_code ec;
477 Вызывает impl_.get_service().clear(impl_.get_implementation(), ec)
478 Вызывает boost::asio::detail::throw_error(ec, "clear")
```

<a id="sym-1612066"></a>

## boost::asio::basic_signal_set::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 490 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_signal_set::clear(boost::system::error_code & ec)
```

AST · строки 490–494

```
492 Вызывает impl_.get_service().clear(impl_.get_implementation(), ec)
493 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612067"></a>

## boost::asio::basic_signal_set::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 517 · function

```
void boost::asio::basic_signal_set::cancel()
```

AST · строки 517–522

```
519 Объявляет — boost::system::error_code ec;
520 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
521 Вызывает boost::asio::detail::throw_error(ec, "cancel")
```

<a id="sym-1612068"></a>

## boost::asio::basic_signal_set::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 545 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_signal_set::cancel(boost::system::error_code & ec)
```

AST · строки 545–549

```
547 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
548 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612069"></a>

## boost::asio::basic_signal_set::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 595 · function

```
decltype(async_initiate<SignalToken,void (boost::system::error_code,int)> (declval<initiate_async_wait> (),token)) boost::asio::basic_signal_set::async_wait(SignalToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 595–603

```
601 Возвращает async_initiate<SignalToken, void (boost::system::error_code, int)>( initiate_async_wait(this), token)
```

<a id="sym-1612070"></a>

## boost::asio::basic_signal_set::basic_signal_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 607 · prototype

```
boost::asio::basic_signal_set::basic_signal_set(const basic_signal_set &)
```

Явное объявление · строки 607–607

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612071"></a>

## boost::asio::basic_signal_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 608 · prototype

```
basic_signal_set & boost::asio::basic_signal_set::operator =(const basic_signal_set &)
```

Явное объявление · строки 608–608

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612072"></a>

## boost::asio::basic_signal_set::initiate_async_wait::initiate_async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 615 · function

```
boost::asio::basic_signal_set::initiate_async_wait::initiate_async_wait(basic_signal_set * self)
```

AST · строки 615–618

```
616 Инициализирует — : self_(self)
617 Пустое тело функции.
```

<a id="sym-1612073"></a>

## boost::asio::basic_signal_set::initiate_async_wait::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 620 · function

```
const executor_type & boost::asio::basic_signal_set::initiate_async_wait::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 620–623

```
622 Возвращает self_->get_executor()
```

<a id="sym-1612074"></a>

## boost::asio::basic_signal_set::initiate_async_wait::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_signal_set.hpp, строка 626 · function

```
void boost::asio::basic_signal_set::initiate_async_wait::operator ()(SignalHandler && handler) const
```

AST с фрагментами · строки 626–636

```
630 Вызывает BOOST_ASIO_SIGNAL_HANDLER_CHECK(SignalHandler, handler)
630 Операция — type_check
632 Объявляет — detail::non_const_lvalue<SignalHandler> handler2(handler);
633 Вызывает self_->impl_.get_service().async_wait( self_->impl_.get_implementation(), handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612075"></a>

## boost::asio::basic_socket::basic_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 120 · function

```
boost::asio::basic_socket::basic_socket(const executor_type & ex)
```

AST · строки 120–123

```
121 Инициализирует — : impl_(0, ex)
122 Пустое тело функции.
```

<a id="sym-1612076"></a>

## boost::asio::basic_socket::basic_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 134 · function

```
boost::asio::basic_socket::basic_socket(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 134–140

```
138 Инициализирует — : impl_(0, 0, context)
139 Пустое тело функции.
```

<a id="sym-1612077"></a>

## boost::asio::basic_socket::basic_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 153 · function

```
boost::asio::basic_socket::basic_socket(const executor_type & ex,const protocol_type & protocol)
```

AST · строки 153–159

```
154 Инициализирует — : impl_(0, ex)
156 Объявляет — boost::system::error_code ec;
157 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
158 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612078"></a>

## boost::asio::basic_socket::basic_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 174 · function

```
boost::asio::basic_socket::basic_socket(ExecutionContext & context,const protocol_type & protocol,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 174–184

```
179 Инициализирует — : impl_(0, 0, context)
181 Объявляет — boost::system::error_code ec;
182 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
183 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612079"></a>

## boost::asio::basic_socket::basic_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 201 · function

```
boost::asio::basic_socket::basic_socket(const executor_type & ex,const endpoint_type & endpoint)
```

AST · строки 201–210

```
202 Инициализирует — : impl_(0, ex)
204 Объявляет — boost::system::error_code ec;
205 Объявляет — const protocol_type protocol = endpoint.protocol();
206 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
207 Вызывает boost::asio::detail::throw_error(ec, "open")
208 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
209 Вызывает boost::asio::detail::throw_error(ec, "bind")
```

<a id="sym-1612080"></a>

## boost::asio::basic_socket::basic_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 229 · function

```
boost::asio::basic_socket::basic_socket(ExecutionContext & context,const endpoint_type & endpoint,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 229–241

```
233 Инициализирует — : impl_(0, 0, context)
235 Объявляет — boost::system::error_code ec;
236 Объявляет — const protocol_type protocol = endpoint.protocol();
237 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
238 Вызывает boost::asio::detail::throw_error(ec, "open")
239 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
240 Вызывает boost::asio::detail::throw_error(ec, "bind")
```

<a id="sym-1612081"></a>

## boost::asio::basic_socket::basic_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 256 · function

```
boost::asio::basic_socket::basic_socket(const executor_type & ex,const protocol_type & protocol,const native_handle_type & native_socket)
```

AST · строки 256–264

```
258 Инициализирует — : impl_(0, ex)
260 Объявляет — boost::system::error_code ec;
261 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_socket, ec)
263 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1612082"></a>

## boost::asio::basic_socket::basic_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 281 · function

```
boost::asio::basic_socket::basic_socket(ExecutionContext & context,const protocol_type & protocol,const native_handle_type & native_socket,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 281–292

```
286 Инициализирует — : impl_(0, 0, context)
288 Объявляет — boost::system::error_code ec;
289 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_socket, ec)
291 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1612083"></a>

## boost::asio::basic_socket::basic_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 304 · function

```
boost::asio::basic_socket::basic_socket(basic_socket && other)
```

AST · строки 304–307

```
305 Инициализирует — : impl_(std::move(other.impl_))
306 Пустое тело функции.
```

<a id="sym-1612084"></a>

## boost::asio::basic_socket::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 319 · function

```
basic_socket & boost::asio::basic_socket::operator =(basic_socket && other)
```

Границы Ctags · строки 319–323

```
321 Записывает в impl_ значение std::move(other.impl_)
322 Возвращает *this
```

<a id="sym-1612085"></a>

## boost::asio::basic_socket::basic_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 340 · function

```
boost::asio::basic_socket::basic_socket(basic_socket<Protocol1,Executor1> && other,constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 340–347

```
345 Инициализирует — : impl_(std::move(other.impl_))
346 Пустое тело функции.
```

<a id="sym-1612086"></a>

## boost::asio::basic_socket::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 364 · function

```
constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value,basic_socket &> boost::asio::basic_socket::operator =(basic_socket<Protocol1,Executor1> && other)
```

AST · строки 364–369

```
366 Объявляет — basic_socket tmp(std::move(other));
367 Записывает в impl_ значение std::move(tmp.impl_)
368 Возвращает *this
```

<a id="sym-1612087"></a>

## boost::asio::basic_socket::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 372 · function

```
const executor_type & boost::asio::basic_socket::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 372–375

```
374 Возвращает impl_.get_executor()
```

<a id="sym-1612088"></a>

## boost::asio::basic_socket::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 387 · function

```
lowest_layer_type & boost::asio::basic_socket::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 387–390

```
389 Возвращает *this
```

<a id="sym-1612089"></a>

## boost::asio::basic_socket::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 401 · function

```
const lowest_layer_type & boost::asio::basic_socket::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 401–404

```
403 Возвращает *this
```

<a id="sym-1612090"></a>

## boost::asio::basic_socket::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 421 · function

```
void boost::asio::basic_socket::open(const protocol_type & protocol=protocol_type ())
```

AST · строки 421–426

```
423 Объявляет — boost::system::error_code ec;
424 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
425 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612091"></a>

## boost::asio::basic_socket::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 447 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket::open(const protocol_type & protocol,boost::system::error_code & ec)
```

AST · строки 447–452

```
450 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
451 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612092"></a>

## boost::asio::basic_socket::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 464 · function

```
void boost::asio::basic_socket::assign(const protocol_type & protocol,const native_handle_type & native_socket)
```

AST · строки 464–471

```
467 Объявляет — boost::system::error_code ec;
468 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_socket, ec)
470 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1612093"></a>

## boost::asio::basic_socket::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 483 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket::assign(const protocol_type & protocol,const native_handle_type & native_socket,boost::system::error_code & ec)
```

AST · строки 483–489

```
486 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_socket, ec)
488 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612094"></a>

## boost::asio::basic_socket::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 492 · function

```
bool boost::asio::basic_socket::is_open() const
```

AST · строки 492–495

```
494 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-1612095"></a>

## boost::asio::basic_socket::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 509 · function

```
void boost::asio::basic_socket::close()
```

AST · строки 509–514

```
511 Объявляет — boost::system::error_code ec;
512 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
513 Вызывает boost::asio::detail::throw_error(ec, "close")
```

<a id="sym-1612096"></a>

## boost::asio::basic_socket::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 540 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket::close(boost::system::error_code & ec)
```

AST · строки 540–544

```
542 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
543 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612097"></a>

## boost::asio::basic_socket::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 565 · function

```
native_handle_type boost::asio::basic_socket::release()
```

AST · строки 565–572

```
567 Объявляет — boost::system::error_code ec;
568 Объявляет — native_handle_type s = impl_.get_service().release( impl_.get_implementation(), ec);
570 Вызывает boost::asio::detail::throw_error(ec, "release")
571 Возвращает s
```

<a id="sym-1612098"></a>

## boost::asio::basic_socket::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 593 · function

```
native_handle_type boost::asio::basic_socket::release(boost::system::error_code & ec)
```

AST · строки 593–596

```
595 Возвращает impl_.get_service().release(impl_.get_implementation(), ec)
```

<a id="sym-1612099"></a>

## boost::asio::basic_socket::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 604 · function

```
native_handle_type boost::asio::basic_socket::native_handle()
```

AST · строки 604–607

```
606 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-1612100"></a>

## boost::asio::basic_socket::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 650 · function

```
void boost::asio::basic_socket::cancel()
```

AST · строки 650–655

```
652 Объявляет — boost::system::error_code ec;
653 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
654 Вызывает boost::asio::detail::throw_error(ec, "cancel")
```

<a id="sym-1612101"></a>

## boost::asio::basic_socket::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 698 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket::cancel(boost::system::error_code & ec)
```

AST · строки 698–702

```
700 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
701 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612102"></a>

## boost::asio::basic_socket::at_mark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 714 · function

```
bool boost::asio::basic_socket::at_mark() const
```

AST · строки 714–720

```
716 Объявляет — boost::system::error_code ec;
717 Объявляет — bool b = impl_.get_service().at_mark(impl_.get_implementation(), ec);
718 Вызывает boost::asio::detail::throw_error(ec, "at_mark")
719 Возвращает b
```

<a id="sym-1612103"></a>

## boost::asio::basic_socket::at_mark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 732 · function

```
bool boost::asio::basic_socket::at_mark(boost::system::error_code & ec) const
```

AST · строки 732–735

```
734 Возвращает impl_.get_service().at_mark(impl_.get_implementation(), ec)
```

<a id="sym-1612104"></a>

## boost::asio::basic_socket::available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 747 · function

```
std::size_t boost::asio::basic_socket::available() const
```

AST · строки 747–754

```
749 Объявляет — boost::system::error_code ec;
750 Объявляет — std::size_t s = impl_.get_service().available( impl_.get_implementation(), ec);
752 Вызывает boost::asio::detail::throw_error(ec, "available")
753 Возвращает s
```

<a id="sym-1612105"></a>

## boost::asio::basic_socket::available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 766 · function

```
std::size_t boost::asio::basic_socket::available(boost::system::error_code & ec) const
```

AST · строки 766–769

```
768 Возвращает impl_.get_service().available(impl_.get_implementation(), ec)
```

<a id="sym-1612106"></a>

## boost::asio::basic_socket::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 789 · function

```
void boost::asio::basic_socket::bind(const endpoint_type & endpoint)
```

AST · строки 789–794

```
791 Объявляет — boost::system::error_code ec;
792 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
793 Вызывает boost::asio::detail::throw_error(ec, "bind")
```

<a id="sym-1612107"></a>

## boost::asio::basic_socket::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 819 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket::bind(const endpoint_type & endpoint,boost::system::error_code & ec)
```

AST · строки 819–824

```
822 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
823 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612108"></a>

## boost::asio::basic_socket::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 849 · function

```
void boost::asio::basic_socket::connect(const endpoint_type & peer_endpoint)
```

AST · строки 849–860

```
851 Объявляет — boost::system::error_code ec;
852 Если (!is_open())
854   Вызывает impl_.get_service().open(impl_.get_implementation(), peer_endpoint.protocol(), ec)
856   Вызывает boost::asio::detail::throw_error(ec, "connect")
858 Вызывает impl_.get_service().connect(impl_.get_implementation(), peer_endpoint, ec)
859 Вызывает boost::asio::detail::throw_error(ec, "connect")
```

<a id="sym-1612109"></a>

## boost::asio::basic_socket::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 890 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket::connect(const endpoint_type & peer_endpoint,boost::system::error_code & ec)
```

AST · строки 890–905

```
893 Если (!is_open())
895   Вызывает impl_.get_service().open(impl_.get_implementation(), peer_endpoint.protocol(), ec)
897   Если (ec)
899     Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
903 Вызывает impl_.get_service().connect(impl_.get_implementation(), peer_endpoint, ec)
904 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612110"></a>

## boost::asio::basic_socket::async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 967 · function

```
decltype(async_initiate<ConnectToken,void (boost::system::error_code)> (declval<initiate_async_connect> (),token,peer_endpoint,declval<boost::system::error_code &> ())) boost::asio::basic_socket::async_connect(const endpoint_type & peer_endpoint,ConnectToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 967–983

```
974 Объявляет — boost::system::error_code open_ec;
975 Если (!is_open())
977   Объявляет — const protocol_type protocol = peer_endpoint.protocol();
978   Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, open_ec)
981 Возвращает async_initiate<ConnectToken, void (boost::system::error_code)>( initiate_async_connect(this), token, peer_endpoint, open_ec)
```

<a id="sym-1612111"></a>

## boost::asio::basic_socket::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1020 · function

```
void boost::asio::basic_socket::set_option(const SettableSocketOption & option)
```

AST · строки 1020–1025

```
1022 Объявляет — boost::system::error_code ec;
1023 Вызывает impl_.get_service().set_option(impl_.get_implementation(), option, ec)
1024 Вызывает boost::asio::detail::throw_error(ec, "set_option")
```

<a id="sym-1612112"></a>

## boost::asio::basic_socket::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1067 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket::set_option(const SettableSocketOption & option,boost::system::error_code & ec)
```

AST · строки 1067–1072

```
1070 Вызывает impl_.get_service().set_option(impl_.get_implementation(), option, ec)
1071 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612113"></a>

## boost::asio::basic_socket::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1110 · function

```
void boost::asio::basic_socket::get_option(GettableSocketOption & option) const
```

AST · строки 1110–1115

```
1112 Объявляет — boost::system::error_code ec;
1113 Вызывает impl_.get_service().get_option(impl_.get_implementation(), option, ec)
1114 Вызывает boost::asio::detail::throw_error(ec, "get_option")
```

<a id="sym-1612114"></a>

## boost::asio::basic_socket::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1158 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket::get_option(GettableSocketOption & option,boost::system::error_code & ec) const
```

AST · строки 1158–1163

```
1161 Вызывает impl_.get_service().get_option(impl_.get_implementation(), option, ec)
1162 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612115"></a>

## boost::asio::basic_socket::io_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1188 · function

```
void boost::asio::basic_socket::io_control(IoControlCommand & command)
```

AST · строки 1188–1193

```
1190 Объявляет — boost::system::error_code ec;
1191 Вызывает impl_.get_service().io_control(impl_.get_implementation(), command, ec)
1192 Вызывает boost::asio::detail::throw_error(ec, "io_control")
```

<a id="sym-1612116"></a>

## boost::asio::basic_socket::io_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1223 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket::io_control(IoControlCommand & command,boost::system::error_code & ec)
```

AST · строки 1223–1228

```
1226 Вызывает impl_.get_service().io_control(impl_.get_implementation(), command, ec)
1227 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612117"></a>

## boost::asio::basic_socket::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1241 · function

```
bool boost::asio::basic_socket::non_blocking() const
```

AST · строки 1241–1244

```
1243 Возвращает impl_.get_service().non_blocking(impl_.get_implementation())
```

<a id="sym-1612118"></a>

## boost::asio::basic_socket::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1259 · function

```
void boost::asio::basic_socket::non_blocking(bool mode)
```

AST · строки 1259–1264

```
1261 Объявляет — boost::system::error_code ec;
1262 Вызывает impl_.get_service().non_blocking(impl_.get_implementation(), mode, ec)
1263 Вызывает boost::asio::detail::throw_error(ec, "non_blocking")
```

<a id="sym-1612119"></a>

## boost::asio::basic_socket::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1279 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket::non_blocking(bool mode,boost::system::error_code & ec)
```

AST · строки 1279–1284

```
1282 Вызывает impl_.get_service().non_blocking(impl_.get_implementation(), mode, ec)
1283 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612120"></a>

## boost::asio::basic_socket::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1370 · function

```
bool boost::asio::basic_socket::native_non_blocking() const
```

AST · строки 1370–1373

```
1372 Возвращает impl_.get_service().native_non_blocking(impl_.get_implementation())
```

<a id="sym-1612121"></a>

## boost::asio::basic_socket::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1460 · function

```
void boost::asio::basic_socket::native_non_blocking(bool mode)
```

AST · строки 1460–1466

```
1462 Объявляет — boost::system::error_code ec;
1463 Вызывает impl_.get_service().native_non_blocking( impl_.get_implementation(), mode, ec)
1465 Вызывает boost::asio::detail::throw_error(ec, "native_non_blocking")
```

<a id="sym-1612122"></a>

## boost::asio::basic_socket::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1553 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket::native_non_blocking(bool mode,boost::system::error_code & ec)
```

AST · строки 1553–1559

```
1556 Вызывает impl_.get_service().native_non_blocking( impl_.get_implementation(), mode, ec)
1558 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612123"></a>

## boost::asio::basic_socket::local_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1576 · function

```
endpoint_type boost::asio::basic_socket::local_endpoint() const
```

AST · строки 1576–1583

```
1578 Объявляет — boost::system::error_code ec;
1579 Объявляет — endpoint_type ep = impl_.get_service().local_endpoint( impl_.get_implementation(), ec);
1581 Вызывает boost::asio::detail::throw_error(ec, "local_endpoint")
1582 Возвращает ep
```

<a id="sym-1612124"></a>

## boost::asio::basic_socket::local_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1606 · function

```
endpoint_type boost::asio::basic_socket::local_endpoint(boost::system::error_code & ec) const
```

AST · строки 1606–1609

```
1608 Возвращает impl_.get_service().local_endpoint(impl_.get_implementation(), ec)
```

<a id="sym-1612125"></a>

## boost::asio::basic_socket::remote_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1626 · function

```
endpoint_type boost::asio::basic_socket::remote_endpoint() const
```

AST · строки 1626–1633

```
1628 Объявляет — boost::system::error_code ec;
1629 Объявляет — endpoint_type ep = impl_.get_service().remote_endpoint( impl_.get_implementation(), ec);
1631 Вызывает boost::asio::detail::throw_error(ec, "remote_endpoint")
1632 Возвращает ep
```

<a id="sym-1612126"></a>

## boost::asio::basic_socket::remote_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1656 · function

```
endpoint_type boost::asio::basic_socket::remote_endpoint(boost::system::error_code & ec) const
```

AST · строки 1656–1659

```
1658 Возвращает impl_.get_service().remote_endpoint(impl_.get_implementation(), ec)
```

<a id="sym-1612127"></a>

## boost::asio::basic_socket::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1678 · function

```
void boost::asio::basic_socket::shutdown(shutdown_type what)
```

AST · строки 1678–1683

```
1680 Объявляет — boost::system::error_code ec;
1681 Вызывает impl_.get_service().shutdown(impl_.get_implementation(), what, ec)
1682 Вызывает boost::asio::detail::throw_error(ec, "shutdown")
```

<a id="sym-1612128"></a>

## boost::asio::basic_socket::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1707 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket::shutdown(shutdown_type what,boost::system::error_code & ec)
```

AST · строки 1707–1712

```
1710 Вызывает impl_.get_service().shutdown(impl_.get_implementation(), what, ec)
1711 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612129"></a>

## boost::asio::basic_socket::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1730 · function

```
void boost::asio::basic_socket::wait(wait_type w)
```

AST · строки 1730–1735

```
1732 Объявляет — boost::system::error_code ec;
1733 Вызывает impl_.get_service().wait(impl_.get_implementation(), w, ec)
1734 Вызывает boost::asio::detail::throw_error(ec, "wait")
```

<a id="sym-1612130"></a>

## boost::asio::basic_socket::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1756 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket::wait(wait_type w,boost::system::error_code & ec)
```

AST · строки 1756–1760

```
1758 Вызывает impl_.get_service().wait(impl_.get_implementation(), w, ec)
1759 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612131"></a>

## boost::asio::basic_socket::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1818 · function

```
decltype(async_initiate<WaitToken,void (boost::system::error_code)> (declval<initiate_async_wait> (),token,w)) boost::asio::basic_socket::async_wait(wait_type w,WaitToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1818–1826

```
1824 Возвращает async_initiate<WaitToken, void (boost::system::error_code)>( initiate_async_wait(this), token, w)
```

<a id="sym-1612132"></a>

## boost::asio::basic_socket::~basic_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1834 · function

```
boost::asio::basic_socket::~basic_socket()
```

AST · строки 1834–1836

```
1835 Пустое тело функции.
```

<a id="sym-1612133"></a>

## boost::asio::basic_socket::basic_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1854 · prototype

```
boost::asio::basic_socket::basic_socket(const basic_socket &)
```

Явное объявление · строки 1854–1854

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612134"></a>

## boost::asio::basic_socket::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1855 · prototype

```
basic_socket & boost::asio::basic_socket::operator =(const basic_socket &)
```

Явное объявление · строки 1855–1855

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612135"></a>

## boost::asio::basic_socket::initiate_async_connect::initiate_async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1862 · function

```
boost::asio::basic_socket::initiate_async_connect::initiate_async_connect(basic_socket * self)
```

AST · строки 1862–1865

```
1863 Инициализирует — : self_(self)
1864 Пустое тело функции.
```

<a id="sym-1612136"></a>

## boost::asio::basic_socket::initiate_async_connect::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1867 · function

```
const executor_type & boost::asio::basic_socket::initiate_async_connect::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1867–1870

```
1869 Возвращает self_->get_executor()
```

<a id="sym-1612137"></a>

## boost::asio::basic_socket::initiate_async_connect::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1873 · function

```
void boost::asio::basic_socket::initiate_async_connect::operator ()(ConnectHandler && handler,const endpoint_type & peer_endpoint,const boost::system::error_code & open_ec) const
```

AST с фрагментами · строки 1873–1894

```
1879 Вызывает BOOST_ASIO_CONNECT_HANDLER_CHECK(ConnectHandler, handler)
1879 Операция — type_check
1881 Если (open_ec)
1883   Вызывает boost::asio::post(self_->impl_.get_executor(), boost::asio::detail::bind_handler( static_cast<ConnectHandler&&>(handler), open_ec))
1887 Иначе
1889   Объявляет — detail::non_const_lvalue<ConnectHandler> handler2(handler);
1890   Вызывает self_->impl_.get_service().async_connect( self_->impl_.get_implementation(), peer_endpoint, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612138"></a>

## boost::asio::basic_socket::initiate_async_wait::initiate_async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1905 · function

```
boost::asio::basic_socket::initiate_async_wait::initiate_async_wait(basic_socket * self)
```

AST · строки 1905–1908

```
1906 Инициализирует — : self_(self)
1907 Пустое тело функции.
```

<a id="sym-1612139"></a>

## boost::asio::basic_socket::initiate_async_wait::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1910 · function

```
const executor_type & boost::asio::basic_socket::initiate_async_wait::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1910–1913

```
1912 Возвращает self_->get_executor()
```

<a id="sym-1612140"></a>

## boost::asio::basic_socket::initiate_async_wait::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket.hpp, строка 1916 · function

```
void boost::asio::basic_socket::initiate_async_wait::operator ()(WaitHandler && handler,wait_type w) const
```

AST с фрагментами · строки 1916–1926

```
1920 Вызывает BOOST_ASIO_WAIT_HANDLER_CHECK(WaitHandler, handler)
1920 Операция — type_check
1922 Объявляет — detail::non_const_lvalue<WaitHandler> handler2(handler);
1923 Вызывает self_->impl_.get_service().async_wait( self_->impl_.get_implementation(), w, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612141"></a>

## boost::asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 135 · function

```
boost::asio::basic_socket_acceptor::basic_socket_acceptor(const executor_type & ex)
```

AST · строки 135–138

```
136 Инициализирует — : impl_(0, ex)
137 Пустое тело функции.
```

<a id="sym-1612142"></a>

## boost::asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 151 · function

```
boost::asio::basic_socket_acceptor::basic_socket_acceptor(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 151–157

```
155 Инициализирует — : impl_(0, 0, context)
156 Пустое тело функции.
```

<a id="sym-1612143"></a>

## boost::asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 171 · function

```
boost::asio::basic_socket_acceptor::basic_socket_acceptor(const executor_type & ex,const protocol_type & protocol)
```

AST · строки 171–177

```
172 Инициализирует — : impl_(0, ex)
174 Объявляет — boost::system::error_code ec;
175 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
176 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612144"></a>

## boost::asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 192 · function

```
boost::asio::basic_socket_acceptor::basic_socket_acceptor(ExecutionContext & context,const protocol_type & protocol,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 192–203

```
198 Инициализирует — : impl_(0, 0, context)
200 Объявляет — boost::system::error_code ec;
201 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
202 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612145"></a>

## boost::asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 232 · function

```
boost::asio::basic_socket_acceptor::basic_socket_acceptor(const executor_type & ex,const endpoint_type & endpoint,bool reuse_addr=true)
```

AST · строки 232–251

```
234 Инициализирует — : impl_(0, ex)
236 Объявляет — boost::system::error_code ec;
237 Объявляет — const protocol_type protocol = endpoint.protocol();
238 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
239 Вызывает boost::asio::detail::throw_error(ec, "open")
240 Если (reuse_addr)
242   Вызывает impl_.get_service().set_option(impl_.get_implementation(), socket_base::reuse_address(true), ec)
244   Вызывает boost::asio::detail::throw_error(ec, "set_option")
246 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
247 Вызывает boost::asio::detail::throw_error(ec, "bind")
248 Вызывает impl_.get_service().listen(impl_.get_implementation(), socket_base::max_listen_connections, ec)
250 Вызывает boost::asio::detail::throw_error(ec, "listen")
```

<a id="sym-1612146"></a>

## boost::asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 281 · function

```
boost::asio::basic_socket_acceptor::basic_socket_acceptor(ExecutionContext & context,const endpoint_type & endpoint,bool reuse_addr=true,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 281–303

```
286 Инициализирует — : impl_(0, 0, context)
288 Объявляет — boost::system::error_code ec;
289 Объявляет — const protocol_type protocol = endpoint.protocol();
290 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
291 Вызывает boost::asio::detail::throw_error(ec, "open")
292 Если (reuse_addr)
294   Вызывает impl_.get_service().set_option(impl_.get_implementation(), socket_base::reuse_address(true), ec)
296   Вызывает boost::asio::detail::throw_error(ec, "set_option")
298 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
299 Вызывает boost::asio::detail::throw_error(ec, "bind")
300 Вызывает impl_.get_service().listen(impl_.get_implementation(), socket_base::max_listen_connections, ec)
302 Вызывает boost::asio::detail::throw_error(ec, "listen")
```

<a id="sym-1612147"></a>

## boost::asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 320 · function

```
boost::asio::basic_socket_acceptor::basic_socket_acceptor(const executor_type & ex,const protocol_type & protocol,const native_handle_type & native_acceptor)
```

AST · строки 320–328

```
322 Инициализирует — : impl_(0, ex)
324 Объявляет — boost::system::error_code ec;
325 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_acceptor, ec)
327 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1612148"></a>

## boost::asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 346 · function

```
boost::asio::basic_socket_acceptor::basic_socket_acceptor(ExecutionContext & context,const protocol_type & protocol,const native_handle_type & native_acceptor,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 346–357

```
351 Инициализирует — : impl_(0, 0, context)
353 Объявляет — boost::system::error_code ec;
354 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_acceptor, ec)
356 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1612149"></a>

## boost::asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 370 · function

```
boost::asio::basic_socket_acceptor::basic_socket_acceptor(basic_socket_acceptor && other)
```

AST · строки 370–373

```
371 Инициализирует — : impl_(std::move(other.impl_))
372 Пустое тело функции.
```

<a id="sym-1612150"></a>

## boost::asio::basic_socket_acceptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 386 · function

```
basic_socket_acceptor & boost::asio::basic_socket_acceptor::operator =(basic_socket_acceptor && other)
```

Границы Ctags · строки 386–390

```
388 Записывает в impl_ значение std::move(other.impl_)
389 Возвращает *this
```

<a id="sym-1612151"></a>

## boost::asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 409 · function

```
boost::asio::basic_socket_acceptor::basic_socket_acceptor(basic_socket_acceptor<Protocol1,Executor1> && other,constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 409–416

```
414 Инициализирует — : impl_(std::move(other.impl_))
415 Пустое тело функции.
```

<a id="sym-1612152"></a>

## boost::asio::basic_socket_acceptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 435 · function

```
constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value,basic_socket_acceptor &> boost::asio::basic_socket_acceptor::operator =(basic_socket_acceptor<Protocol1,Executor1> && other)
```

AST · строки 435–440

```
437 Объявляет — basic_socket_acceptor tmp(std::move(other));
438 Записывает в impl_ значение std::move(tmp.impl_)
439 Возвращает *this
```

<a id="sym-1612153"></a>

## boost::asio::basic_socket_acceptor::~basic_socket_acceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 448 · function

```
boost::asio::basic_socket_acceptor::~basic_socket_acceptor()
```

AST · строки 448–450

```
449 Пустое тело функции.
```

<a id="sym-1612154"></a>

## boost::asio::basic_socket_acceptor::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 453 · function

```
const executor_type & boost::asio::basic_socket_acceptor::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 453–456

```
455 Возвращает impl_.get_executor()
```

<a id="sym-1612155"></a>

## boost::asio::basic_socket_acceptor::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 473 · function

```
void boost::asio::basic_socket_acceptor::open(const protocol_type & protocol=protocol_type ())
```

AST · строки 473–478

```
475 Объявляет — boost::system::error_code ec;
476 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
477 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612156"></a>

## boost::asio::basic_socket_acceptor::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 500 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::open(const protocol_type & protocol,boost::system::error_code & ec)
```

AST · строки 500–505

```
503 Вызывает impl_.get_service().open(impl_.get_implementation(), protocol, ec)
504 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612157"></a>

## boost::asio::basic_socket_acceptor::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 517 · function

```
void boost::asio::basic_socket_acceptor::assign(const protocol_type & protocol,const native_handle_type & native_acceptor)
```

AST · строки 517–524

```
520 Объявляет — boost::system::error_code ec;
521 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_acceptor, ec)
523 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1612158"></a>

## boost::asio::basic_socket_acceptor::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 536 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::assign(const protocol_type & protocol,const native_handle_type & native_acceptor,boost::system::error_code & ec)
```

AST · строки 536–542

```
539 Вызывает impl_.get_service().assign(impl_.get_implementation(), protocol, native_acceptor, ec)
541 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612159"></a>

## boost::asio::basic_socket_acceptor::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 545 · function

```
bool boost::asio::basic_socket_acceptor::is_open() const
```

AST · строки 545–548

```
547 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-1612160"></a>

## boost::asio::basic_socket_acceptor::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 568 · function

```
void boost::asio::basic_socket_acceptor::bind(const endpoint_type & endpoint)
```

AST · строки 568–573

```
570 Объявляет — boost::system::error_code ec;
571 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
572 Вызывает boost::asio::detail::throw_error(ec, "bind")
```

<a id="sym-1612161"></a>

## boost::asio::basic_socket_acceptor::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 598 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::bind(const endpoint_type & endpoint,boost::system::error_code & ec)
```

AST · строки 598–603

```
601 Вызывает impl_.get_service().bind(impl_.get_implementation(), endpoint, ec)
602 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612162"></a>

## boost::asio::basic_socket_acceptor::listen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 615 · function

```
void boost::asio::basic_socket_acceptor::listen(int backlog=socket_base::max_listen_connections)
```

AST · строки 615–620

```
617 Объявляет — boost::system::error_code ec;
618 Вызывает impl_.get_service().listen(impl_.get_implementation(), backlog, ec)
619 Вызывает boost::asio::detail::throw_error(ec, "listen")
```

<a id="sym-1612163"></a>

## boost::asio::basic_socket_acceptor::listen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 644 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::listen(int backlog,boost::system::error_code & ec)
```

AST · строки 644–648

```
646 Вызывает impl_.get_service().listen(impl_.get_implementation(), backlog, ec)
647 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612164"></a>

## boost::asio::basic_socket_acceptor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 660 · function

```
void boost::asio::basic_socket_acceptor::close()
```

AST · строки 660–665

```
662 Объявляет — boost::system::error_code ec;
663 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
664 Вызывает boost::asio::detail::throw_error(ec, "close")
```

<a id="sym-1612165"></a>

## boost::asio::basic_socket_acceptor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 689 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::close(boost::system::error_code & ec)
```

AST · строки 689–693

```
691 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
692 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612166"></a>

## boost::asio::basic_socket_acceptor::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 714 · function

```
native_handle_type boost::asio::basic_socket_acceptor::release()
```

AST · строки 714–721

```
716 Объявляет — boost::system::error_code ec;
717 Объявляет — native_handle_type s = impl_.get_service().release( impl_.get_implementation(), ec);
719 Вызывает boost::asio::detail::throw_error(ec, "release")
720 Возвращает s
```

<a id="sym-1612167"></a>

## boost::asio::basic_socket_acceptor::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 742 · function

```
native_handle_type boost::asio::basic_socket_acceptor::release(boost::system::error_code & ec)
```

AST · строки 742–745

```
744 Возвращает impl_.get_service().release(impl_.get_implementation(), ec)
```

<a id="sym-1612168"></a>

## boost::asio::basic_socket_acceptor::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 753 · function

```
native_handle_type boost::asio::basic_socket_acceptor::native_handle()
```

AST · строки 753–756

```
755 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-1612169"></a>

## boost::asio::basic_socket_acceptor::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 766 · function

```
void boost::asio::basic_socket_acceptor::cancel()
```

AST · строки 766–771

```
768 Объявляет — boost::system::error_code ec;
769 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
770 Вызывает boost::asio::detail::throw_error(ec, "cancel")
```

<a id="sym-1612170"></a>

## boost::asio::basic_socket_acceptor::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 781 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::cancel(boost::system::error_code & ec)
```

AST · строки 781–785

```
783 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
784 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612171"></a>

## boost::asio::basic_socket_acceptor::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 809 · function

```
void boost::asio::basic_socket_acceptor::set_option(const SettableSocketOption & option)
```

AST · строки 809–814

```
811 Объявляет — boost::system::error_code ec;
812 Вызывает impl_.get_service().set_option(impl_.get_implementation(), option, ec)
813 Вызывает boost::asio::detail::throw_error(ec, "set_option")
```

<a id="sym-1612172"></a>

## boost::asio::basic_socket_acceptor::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 843 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::set_option(const SettableSocketOption & option,boost::system::error_code & ec)
```

AST · строки 843–848

```
846 Вызывает impl_.get_service().set_option(impl_.get_implementation(), option, ec)
847 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612173"></a>

## boost::asio::basic_socket_acceptor::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 873 · function

```
void boost::asio::basic_socket_acceptor::get_option(GettableSocketOption & option) const
```

AST · строки 873–878

```
875 Объявляет — boost::system::error_code ec;
876 Вызывает impl_.get_service().get_option(impl_.get_implementation(), option, ec)
877 Вызывает boost::asio::detail::throw_error(ec, "get_option")
```

<a id="sym-1612174"></a>

## boost::asio::basic_socket_acceptor::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 908 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::get_option(GettableSocketOption & option,boost::system::error_code & ec) const
```

AST · строки 908–913

```
911 Вызывает impl_.get_service().get_option(impl_.get_implementation(), option, ec)
912 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612175"></a>

## boost::asio::basic_socket_acceptor::io_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 936 · function

```
void boost::asio::basic_socket_acceptor::io_control(IoControlCommand & command)
```

AST · строки 936–941

```
938 Объявляет — boost::system::error_code ec;
939 Вызывает impl_.get_service().io_control(impl_.get_implementation(), command, ec)
940 Вызывает boost::asio::detail::throw_error(ec, "io_control")
```

<a id="sym-1612176"></a>

## boost::asio::basic_socket_acceptor::io_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 969 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::io_control(IoControlCommand & command,boost::system::error_code & ec)
```

AST · строки 969–974

```
972 Вызывает impl_.get_service().io_control(impl_.get_implementation(), command, ec)
973 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612177"></a>

## boost::asio::basic_socket_acceptor::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 987 · function

```
bool boost::asio::basic_socket_acceptor::non_blocking() const
```

AST · строки 987–990

```
989 Возвращает impl_.get_service().non_blocking(impl_.get_implementation())
```

<a id="sym-1612178"></a>

## boost::asio::basic_socket_acceptor::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1005 · function

```
void boost::asio::basic_socket_acceptor::non_blocking(bool mode)
```

AST · строки 1005–1010

```
1007 Объявляет — boost::system::error_code ec;
1008 Вызывает impl_.get_service().non_blocking(impl_.get_implementation(), mode, ec)
1009 Вызывает boost::asio::detail::throw_error(ec, "non_blocking")
```

<a id="sym-1612179"></a>

## boost::asio::basic_socket_acceptor::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1025 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::non_blocking(bool mode,boost::system::error_code & ec)
```

AST · строки 1025–1030

```
1028 Вызывает impl_.get_service().non_blocking(impl_.get_implementation(), mode, ec)
1029 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612180"></a>

## boost::asio::basic_socket_acceptor::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1046 · function

```
bool boost::asio::basic_socket_acceptor::native_non_blocking() const
```

AST · строки 1046–1049

```
1048 Возвращает impl_.get_service().native_non_blocking(impl_.get_implementation())
```

<a id="sym-1612181"></a>

## boost::asio::basic_socket_acceptor::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1066 · function

```
void boost::asio::basic_socket_acceptor::native_non_blocking(bool mode)
```

AST · строки 1066–1072

```
1068 Объявляет — boost::system::error_code ec;
1069 Вызывает impl_.get_service().native_non_blocking( impl_.get_implementation(), mode, ec)
1071 Вызывает boost::asio::detail::throw_error(ec, "native_non_blocking")
```

<a id="sym-1612182"></a>

## boost::asio::basic_socket_acceptor::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1089 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::native_non_blocking(bool mode,boost::system::error_code & ec)
```

AST · строки 1089–1095

```
1092 Вызывает impl_.get_service().native_non_blocking( impl_.get_implementation(), mode, ec)
1094 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612183"></a>

## boost::asio::basic_socket_acceptor::local_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1112 · function

```
endpoint_type boost::asio::basic_socket_acceptor::local_endpoint() const
```

AST · строки 1112–1119

```
1114 Объявляет — boost::system::error_code ec;
1115 Объявляет — endpoint_type ep = impl_.get_service().local_endpoint( impl_.get_implementation(), ec);
1117 Вызывает boost::asio::detail::throw_error(ec, "local_endpoint")
1118 Возвращает ep
```

<a id="sym-1612184"></a>

## boost::asio::basic_socket_acceptor::local_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1143 · function

```
endpoint_type boost::asio::basic_socket_acceptor::local_endpoint(boost::system::error_code & ec) const
```

AST · строки 1143–1146

```
1145 Возвращает impl_.get_service().local_endpoint(impl_.get_implementation(), ec)
```

<a id="sym-1612185"></a>

## boost::asio::basic_socket_acceptor::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1164 · function

```
void boost::asio::basic_socket_acceptor::wait(wait_type w)
```

AST · строки 1164–1169

```
1166 Объявляет — boost::system::error_code ec;
1167 Вызывает impl_.get_service().wait(impl_.get_implementation(), w, ec)
1168 Вызывает boost::asio::detail::throw_error(ec, "wait")
```

<a id="sym-1612186"></a>

## boost::asio::basic_socket_acceptor::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1190 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::wait(wait_type w,boost::system::error_code & ec)
```

AST · строки 1190–1194

```
1192 Вызывает impl_.get_service().wait(impl_.get_implementation(), w, ec)
1193 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612187"></a>

## boost::asio::basic_socket_acceptor::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1254 · function

```
decltype(async_initiate<WaitToken,void (boost::system::error_code)> (declval<initiate_async_wait> (),token,w)) boost::asio::basic_socket_acceptor::async_wait(wait_type w,WaitToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1254–1262

```
1260 Возвращает async_initiate<WaitToken, void (boost::system::error_code)>( initiate_async_wait(this), token, w)
```

<a id="sym-1612188"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1284 · function

```
void boost::asio::basic_socket_acceptor::accept(basic_socket<Protocol1,Executor1> & peer,constraint_t<is_convertible<Protocol,Protocol1>::value>=0)
```

AST · строки 1284–1293

```
1289 Объявляет — boost::system::error_code ec;
1290 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, static_cast<endpoint_type*>(0), ec)
1292 Вызывает boost::asio::detail::throw_error(ec, "accept")
```

<a id="sym-1612189"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1319 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::accept(basic_socket<Protocol1,Executor1> & peer,boost::system::error_code & ec,constraint_t<is_convertible<Protocol,Protocol1>::value>=0)
```

AST · строки 1319–1328

```
1325 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, static_cast<endpoint_type*>(0), ec)
1327 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612190"></a>

## boost::asio::basic_socket_acceptor::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1388 · function

```
decltype(async_initiate<AcceptToken,void (boost::system::error_code)> (declval<initiate_async_accept> (),token,& peer,static_cast<endpoint_type * > (0))) boost::asio::basic_socket_acceptor::async_accept(basic_socket<Protocol1,Executor1> & peer,AcceptToken && token=default_completion_token_t<executor_type> (),constraint_t<is_convertible<Protocol,Protocol1>::value>=0)
```

AST · строки 1388–1401

```
1398 Возвращает async_initiate<AcceptToken, void (boost::system::error_code)>( initiate_async_accept(this), token, &peer, static_cast<endpoint_type*>(0))
```

<a id="sym-1612191"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1427 · function

```
void boost::asio::basic_socket_acceptor::accept(basic_socket<protocol_type,Executor1> & peer,endpoint_type & peer_endpoint)
```

AST · строки 1427–1434

```
1430 Объявляет — boost::system::error_code ec;
1431 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
1433 Вызывает boost::asio::detail::throw_error(ec, "accept")
```

<a id="sym-1612192"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1465 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_socket_acceptor::accept(basic_socket<protocol_type,Executor1> & peer,endpoint_type & peer_endpoint,boost::system::error_code & ec)
```

AST · строки 1465–1471

```
1468 Вызывает impl_.get_service().accept( impl_.get_implementation(), peer, &peer_endpoint, ec)
1470 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612193"></a>

## boost::asio::basic_socket_acceptor::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1518 · function

```
decltype(async_initiate<AcceptToken,void (boost::system::error_code)> (declval<initiate_async_accept> (),token,& peer,& peer_endpoint)) boost::asio::basic_socket_acceptor::async_accept(basic_socket<protocol_type,Executor1> & peer,endpoint_type & peer_endpoint,AcceptToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1518–1527

```
1525 Возвращает async_initiate<AcceptToken, void (boost::system::error_code)>( initiate_async_accept(this), token, &peer, &peer_endpoint)
```

<a id="sym-1612194"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1551 · function

```
Protocol::socket::rebind_executor::other boost::asio::basic_socket_acceptor::accept()
```

AST · строки 1551–1559

```
1553 Объявляет — boost::system::error_code ec;
1554 Объявляет — typename Protocol::socket::template rebind_executor< executor_type>::other peer(impl_.get_executor());
1556 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, 0, ec)
1557 Вызывает boost::asio::detail::throw_error(ec, "accept")
1558 Возвращает peer
```

<a id="sym-1612195"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1587 · function

```
Protocol::socket::rebind_executor::other boost::asio::basic_socket_acceptor::accept(boost::system::error_code & ec)
```

AST · строки 1587–1593

```
1589 Объявляет — typename Protocol::socket::template rebind_executor< executor_type>::other peer(impl_.get_executor());
1591 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, 0, ec)
1592 Возвращает peer
```

<a id="sym-1612196"></a>

## boost::asio::basic_socket_acceptor::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1660 · function

```
decltype(async_initiate<MoveAcceptToken,void (boost::system::error_code,typename Protocol::socket::template rebind_executor<executor_type>::other)> (declval<initiate_async_move_accept> (),token,declval<const executor_type &> (),static_cast<endpoint_type * > (0),static_cast<typename Protocol::socket::template rebind_executor<executor_type>::other * > (0))) boost::asio::basic_socket_acceptor::async_accept(MoveAcceptToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1660–1678

```
1671 Возвращает async_initiate<MoveAcceptToken, void (boost::system::error_code, typename Protocol::socket::template rebind_executor<executor_type>::other)>( initiate_async_move_accept(this), token, impl_.get_executor(), static_cast<endpoint_type*>(0), static_cast<typename Protocol::socket::template rebind_executor<executor_type>::other*>(0))
```

<a id="sym-1612197"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1705 · function

```
Protocol::socket::rebind_executor::other boost::asio::basic_socket_acceptor::accept(const Executor1 & ex,constraint_t<is_executor<Executor1>::value||execution::is_executor<Executor1>::value>=0)
```

AST · строки 1705–1717

```
1711 Объявляет — boost::system::error_code ec;
1712 Объявляет — typename Protocol::socket::template rebind_executor<Executor1>::other peer(ex);
1714 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, 0, ec)
1715 Вызывает boost::asio::detail::throw_error(ec, "accept")
1716 Возвращает peer
```

<a id="sym-1612198"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1745 · function

```
Protocol::socket::rebind_executor::other boost::asio::basic_socket_acceptor::accept(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 1745–1756

```
1750 Объявляет — boost::system::error_code ec;
1751 Объявляет — typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other peer(context);
1753 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, 0, ec)
1754 Вызывает boost::asio::detail::throw_error(ec, "accept")
1755 Возвращает peer
```

<a id="sym-1612199"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1788 · function

```
Protocol::socket::rebind_executor::other boost::asio::basic_socket_acceptor::accept(const Executor1 & ex,boost::system::error_code & ec,constraint_t<is_executor<Executor1>::value||execution::is_executor<Executor1>::value>=0)
```

AST · строки 1788–1798

```
1794 Объявляет — typename Protocol::socket::template rebind_executor<Executor1>::other peer(ex);
1796 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, 0, ec)
1797 Возвращает peer
```

<a id="sym-1612200"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1831 · function

```
Protocol::socket::rebind_executor::other boost::asio::basic_socket_acceptor::accept(ExecutionContext & context,boost::system::error_code & ec,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 1831–1840

```
1836 Объявляет — typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other peer(context);
1838 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, 0, ec)
1839 Возвращает peer
```

<a id="sym-1612201"></a>

## boost::asio::basic_socket_acceptor::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 1912 · function

```
decltype(async_initiate<MoveAcceptToken,void (boost::system::error_code,typename Protocol::socket::template rebind_executor<Executor1>::other)> (declval<initiate_async_move_accept> (),token,ex,static_cast<endpoint_type * > (0),static_cast<typename Protocol::socket::template rebind_executor<Executor1>::other * > (0))) boost::asio::basic_socket_acceptor::async_accept(const Executor1 & ex,MoveAcceptToken && token=default_completion_token_t<executor_type> (),constraint_t<is_executor<Executor1>::value||execution::is_executor<Executor1>::value>=0)
```

AST · строки 1912–1936

```
1928 Возвращает async_initiate<MoveAcceptToken, void (boost::system::error_code, typename Protocol::socket::template rebind_executor< Executor1>::other)>( initiate_async_move_accept(this), token, ex, static_cast<endpoint_type*>(0), static_cast<typename Protocol::socket::template rebind_executor<Executor1>::other*>(0))
```

<a id="sym-1612202"></a>

## boost::asio::basic_socket_acceptor::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2006 · function

```
decltype(async_initiate<MoveAcceptToken,void (boost::system::error_code,typename Protocol::socket::template rebind_executor<typename ExecutionContext::executor_type>::other)> (declval<initiate_async_move_accept> (),token,context.get_executor (),static_cast<endpoint_type * > (0),static_cast<typename Protocol::socket::template rebind_executor<typename ExecutionContext::executor_type>::other * > (0))) boost::asio::basic_socket_acceptor::async_accept(ExecutionContext & context,MoveAcceptToken && token=default_completion_token_t<executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 2006–2029

```
2021 Возвращает async_initiate<MoveAcceptToken, void (boost::system::error_code, typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other)>( initiate_async_move_accept(this), token, context.get_executor(), static_cast<endpoint_type*>(0), static_cast<typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other*>(0))
```

<a id="sym-1612203"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2056 · function

```
Protocol::socket::rebind_executor::other boost::asio::basic_socket_acceptor::accept(endpoint_type & peer_endpoint)
```

AST · строки 2056–2065

```
2058 Объявляет — boost::system::error_code ec;
2059 Объявляет — typename Protocol::socket::template rebind_executor< executor_type>::other peer(impl_.get_executor());
2061 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
2063 Вызывает boost::asio::detail::throw_error(ec, "accept")
2064 Возвращает peer
```

<a id="sym-1612204"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2097 · function

```
Protocol::socket::rebind_executor::other boost::asio::basic_socket_acceptor::accept(endpoint_type & peer_endpoint,boost::system::error_code & ec)
```

AST · строки 2097–2104

```
2099 Объявляет — typename Protocol::socket::template rebind_executor< executor_type>::other peer(impl_.get_executor());
2101 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
2103 Возвращает peer
```

<a id="sym-1612205"></a>

## boost::asio::basic_socket_acceptor::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2177 · function

```
decltype(async_initiate<MoveAcceptToken,void (boost::system::error_code,typename Protocol::socket::template rebind_executor<executor_type>::other)> (declval<initiate_async_move_accept> (),token,declval<const executor_type &> (),& peer_endpoint,static_cast<typename Protocol::socket::template rebind_executor<executor_type>::other * > (0))) boost::asio::basic_socket_acceptor::async_accept(endpoint_type & peer_endpoint,MoveAcceptToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 2177–2195

```
2188 Возвращает async_initiate<MoveAcceptToken, void (boost::system::error_code, typename Protocol::socket::template rebind_executor<executor_type>::other)>( initiate_async_move_accept(this), token, impl_.get_executor(), &peer_endpoint, static_cast<typename Protocol::socket::template rebind_executor<executor_type>::other*>(0))
```

<a id="sym-1612206"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2227 · function

```
Protocol::socket::rebind_executor::other boost::asio::basic_socket_acceptor::accept(const Executor1 & ex,endpoint_type & peer_endpoint,constraint_t<is_executor<Executor1>::value||execution::is_executor<Executor1>::value>=0)
```

AST · строки 2227–2240

```
2233 Объявляет — boost::system::error_code ec;
2234 Объявляет — typename Protocol::socket::template rebind_executor<Executor1>::other peer(ex);
2236 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
2238 Вызывает boost::asio::detail::throw_error(ec, "accept")
2239 Возвращает peer
```

<a id="sym-1612207"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2273 · function

```
Protocol::socket::rebind_executor::other boost::asio::basic_socket_acceptor::accept(ExecutionContext & context,endpoint_type & peer_endpoint,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 2273–2285

```
2278 Объявляет — boost::system::error_code ec;
2279 Объявляет — typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other peer(context);
2281 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
2283 Вызывает boost::asio::detail::throw_error(ec, "accept")
2284 Возвращает peer
```

<a id="sym-1612208"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2322 · function

```
Protocol::socket::rebind_executor::other boost::asio::basic_socket_acceptor::accept(const executor_type & ex,endpoint_type & peer_endpoint,boost::system::error_code & ec,constraint_t<is_executor<Executor1>::value||execution::is_executor<Executor1>::value>=0)
```

AST · строки 2322–2334

```
2329 Объявляет — typename Protocol::socket::template rebind_executor<Executor1>::other peer(ex);
2331 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
2333 Возвращает peer
```

<a id="sym-1612209"></a>

## boost::asio::basic_socket_acceptor::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2372 · function

```
Protocol::socket::rebind_executor::other boost::asio::basic_socket_acceptor::accept(ExecutionContext & context,endpoint_type & peer_endpoint,boost::system::error_code & ec,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 2372–2383

```
2378 Объявляет — typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other peer(context);
2380 Вызывает impl_.get_service().accept(impl_.get_implementation(), peer, &peer_endpoint, ec)
2382 Возвращает peer
```

<a id="sym-1612210"></a>

## boost::asio::basic_socket_acceptor::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2461 · function

```
decltype(async_initiate<MoveAcceptToken,void (boost::system::error_code,typename Protocol::socket::template rebind_executor<Executor1>::other)> (declval<initiate_async_move_accept> (),token,ex,& peer_endpoint,static_cast<typename Protocol::socket::template rebind_executor<Executor1>::other * > (0))) boost::asio::basic_socket_acceptor::async_accept(const Executor1 & ex,endpoint_type & peer_endpoint,MoveAcceptToken && token=default_completion_token_t<executor_type> (),constraint_t<is_executor<Executor1>::value||execution::is_executor<Executor1>::value>=0)
```

AST · строки 2461–2483

```
2476 Возвращает async_initiate<MoveAcceptToken, void (boost::system::error_code, typename Protocol::socket::template rebind_executor< Executor1>::other)>( initiate_async_move_accept(this), token, ex, &peer_endpoint, static_cast<typename Protocol::socket::template rebind_executor<Executor1>::other*>(0))
```

<a id="sym-1612211"></a>

## boost::asio::basic_socket_acceptor::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2559 · function

```
decltype(async_initiate<MoveAcceptToken,void (boost::system::error_code,typename Protocol::socket::template rebind_executor<typename ExecutionContext::executor_type>::other)> (declval<initiate_async_move_accept> (),token,context.get_executor (),& peer_endpoint,static_cast<typename Protocol::socket::template rebind_executor<typename ExecutionContext::executor_type>::other * > (0))) boost::asio::basic_socket_acceptor::async_accept(ExecutionContext & context,endpoint_type & peer_endpoint,MoveAcceptToken && token=default_completion_token_t<executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 2559–2582

```
2574 Возвращает async_initiate<MoveAcceptToken, void (boost::system::error_code, typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other)>( initiate_async_move_accept(this), token, context.get_executor(), &peer_endpoint, static_cast<typename Protocol::socket::template rebind_executor< typename ExecutionContext::executor_type>::other*>(0))
```

<a id="sym-1612212"></a>

## boost::asio::basic_socket_acceptor::basic_socket_acceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2586 · prototype

```
boost::asio::basic_socket_acceptor::basic_socket_acceptor(const basic_socket_acceptor &)
```

Явное объявление · строки 2586–2586

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612213"></a>

## boost::asio::basic_socket_acceptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2587 · prototype

```
basic_socket_acceptor & boost::asio::basic_socket_acceptor::operator =(const basic_socket_acceptor &)
```

Явное объявление · строки 2587–2587

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612214"></a>

## boost::asio::basic_socket_acceptor::initiate_async_wait::initiate_async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2595 · function

```
boost::asio::basic_socket_acceptor::initiate_async_wait::initiate_async_wait(basic_socket_acceptor * self)
```

AST · строки 2595–2598

```
2596 Инициализирует — : self_(self)
2597 Пустое тело функции.
```

<a id="sym-1612215"></a>

## boost::asio::basic_socket_acceptor::initiate_async_wait::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2600 · function

```
const executor_type & boost::asio::basic_socket_acceptor::initiate_async_wait::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2600–2603

```
2602 Возвращает self_->get_executor()
```

<a id="sym-1612216"></a>

## boost::asio::basic_socket_acceptor::initiate_async_wait::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2606 · function

```
void boost::asio::basic_socket_acceptor::initiate_async_wait::operator ()(WaitHandler && handler,wait_type w) const
```

AST с фрагментами · строки 2606–2616

```
2610 Вызывает BOOST_ASIO_WAIT_HANDLER_CHECK(WaitHandler, handler)
2610 Операция — type_check
2612 Объявляет — detail::non_const_lvalue<WaitHandler> handler2(handler);
2613 Вызывает self_->impl_.get_service().async_wait( self_->impl_.get_implementation(), w, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612217"></a>

## boost::asio::basic_socket_acceptor::initiate_async_accept::initiate_async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2627 · function

```
boost::asio::basic_socket_acceptor::initiate_async_accept::initiate_async_accept(basic_socket_acceptor * self)
```

AST · строки 2627–2630

```
2628 Инициализирует — : self_(self)
2629 Пустое тело функции.
```

<a id="sym-1612218"></a>

## boost::asio::basic_socket_acceptor::initiate_async_accept::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2632 · function

```
const executor_type & boost::asio::basic_socket_acceptor::initiate_async_accept::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2632–2635

```
2634 Возвращает self_->get_executor()
```

<a id="sym-1612219"></a>

## boost::asio::basic_socket_acceptor::initiate_async_accept::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2638 · function

```
void boost::asio::basic_socket_acceptor::initiate_async_accept::operator ()(AcceptHandler && handler,basic_socket<Protocol1,Executor1> * peer,endpoint_type * peer_endpoint) const
```

AST с фрагментами · строки 2638–2650

```
2644 Вызывает BOOST_ASIO_ACCEPT_HANDLER_CHECK(AcceptHandler, handler)
2644 Операция — type_check
2646 Объявляет — detail::non_const_lvalue<AcceptHandler> handler2(handler);
2647 Вызывает self_->impl_.get_service().async_accept( self_->impl_.get_implementation(), *peer, peer_endpoint, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612220"></a>

## boost::asio::basic_socket_acceptor::initiate_async_move_accept::initiate_async_move_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2661 · function

```
boost::asio::basic_socket_acceptor::initiate_async_move_accept::initiate_async_move_accept(basic_socket_acceptor * self)
```

AST · строки 2661–2664

```
2662 Инициализирует — : self_(self)
2663 Пустое тело функции.
```

<a id="sym-1612221"></a>

## boost::asio::basic_socket_acceptor::initiate_async_move_accept::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2666 · function

```
const executor_type & boost::asio::basic_socket_acceptor::initiate_async_move_accept::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2666–2669

```
2668 Возвращает self_->get_executor()
```

<a id="sym-1612222"></a>

## boost::asio::basic_socket_acceptor::initiate_async_move_accept::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_acceptor.hpp, строка 2672 · function

```
void boost::asio::basic_socket_acceptor::initiate_async_move_accept::operator ()(MoveAcceptHandler && handler,const Executor1 & peer_ex,endpoint_type * peer_endpoint,Socket *) const
```

AST с фрагментами · строки 2672–2684

```
2677 Вызывает BOOST_ASIO_MOVE_ACCEPT_HANDLER_CHECK( MoveAcceptHandler, handler, Socket)
2678 Операция — type_check
2680 Объявляет — detail::non_const_lvalue<MoveAcceptHandler> handler2(handler);
2681 Вызывает self_->impl_.get_service().async_move_accept( self_->impl_.get_implementation(), peer_ex, peer_endpoint, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612223"></a>

## boost::asio::detail::socket_iostream_base::socket_iostream_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 38 · function

```
boost::asio::detail::socket_iostream_base::socket_iostream_base()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1612224"></a>

## boost::asio::detail::socket_iostream_base::socket_iostream_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 42 · function

```
boost::asio::detail::socket_iostream_base::socket_iostream_base(socket_iostream_base && other)
```

AST · строки 42–45

```
43 Инициализирует — : streambuf_(std::move(other.streambuf_))
44 Пустое тело функции.
```

<a id="sym-1612225"></a>

## boost::asio::detail::socket_iostream_base::socket_iostream_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 47 · function

```
boost::asio::detail::socket_iostream_base::socket_iostream_base(basic_stream_socket<Protocol> s)
```

AST · строки 47–50

```
48 Инициализирует — : streambuf_(std::move(s))
49 Пустое тело функции.
```

<a id="sym-1612226"></a>

## boost::asio::detail::socket_iostream_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 52 · function

```
socket_iostream_base & boost::asio::detail::socket_iostream_base::operator =(socket_iostream_base && other)
```

Границы Ctags · строки 52–56

```
54 Записывает в streambuf_ значение std::move(other.streambuf_)
55 Возвращает *this
```

<a id="sym-1612227"></a>

## boost::asio::basic_socket_iostream::basic_socket_iostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 111 · function

```
boost::asio::basic_socket_iostream::basic_socket_iostream()
```

AST · строки 111–117

```
112 Инициализирует — : std::basic_iostream<char>( &this->detail::socket_iostream_base< Protocol, Clock, WaitTraits>::streambuf_)
116 Вызывает this->setf(std::ios_base::unitbuf)
```

<a id="sym-1612228"></a>

## boost::asio::basic_socket_iostream::basic_socket_iostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 120 · function

```
boost::asio::basic_socket_iostream::basic_socket_iostream(basic_stream_socket<protocol_type> s)
```

AST · строки 120–128

```
121 Инициализирует — : detail::socket_iostream_base< Protocol, Clock, WaitTraits>(std::move(s)), std::basic_iostream<char>( &this->detail::socket_iostream_base< Protocol, Clock, WaitTraits>::streambuf_)
127 Вызывает this->setf(std::ios_base::unitbuf)
```

<a id="sym-1612229"></a>

## boost::asio::basic_socket_iostream::basic_socket_iostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 131 · function

```
boost::asio::basic_socket_iostream::basic_socket_iostream(basic_socket_iostream && other)
```

AST · строки 131–138

```
132 Инициализирует — : detail::socket_iostream_base< Protocol, Clock, WaitTraits>(std::move(other)), std::basic_iostream<char>(std::move(other))
136 Вызывает this->set_rdbuf(&this->detail::socket_iostream_base< Protocol, Clock, WaitTraits>::streambuf_)
```

<a id="sym-1612230"></a>

## boost::asio::basic_socket_iostream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 141 · function

```
basic_socket_iostream & boost::asio::basic_socket_iostream::operator =(basic_socket_iostream && other)
```

Границы Ctags · строки 141–147

```
143 Вызывает std::basic_iostream<char>::operator=(std::move(other))
144 Вызывает detail::socket_iostream_base< Protocol, Clock, WaitTraits>::operator=(std::move(other))
146 Возвращает *this
```

<a id="sym-1612231"></a>

## boost::asio::basic_socket_iostream::basic_socket_iostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 156 · function

```
boost::asio::basic_socket_iostream::basic_socket_iostream(T...x)
```

AST · строки 156–164

```
157 Инициализирует — : std::basic_iostream<char>( &this->detail::socket_iostream_base< Protocol, Clock, WaitTraits>::streambuf_)
161 Вызывает this->setf(std::ios_base::unitbuf)
162 Если (rdbuf()->connect(x...) == 0)
163   Вызывает this->setstate(std::ios_base::failbit)
```

<a id="sym-1612232"></a>

## boost::asio::basic_socket_iostream::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 173 · function

```
void boost::asio::basic_socket_iostream::connect(T...x)
```

AST · строки 173–177

```
175 Если (rdbuf()->connect(x...) == 0)
176   Вызывает this->setstate(std::ios_base::failbit)
```

<a id="sym-1612233"></a>

## boost::asio::basic_socket_iostream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 180 · function

```
void boost::asio::basic_socket_iostream::close()
```

AST · строки 180–184

```
182 Если (rdbuf()->close() == 0)
183   Вызывает this->setstate(std::ios_base::failbit)
```

<a id="sym-1612234"></a>

## boost::asio::basic_socket_iostream::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 187 · function

```
basic_socket_streambuf<Protocol,Clock,WaitTraits> * boost::asio::basic_socket_iostream::rdbuf() const
```

AST · строки 187–192

```
189 Возвращает const_cast<basic_socket_streambuf<Protocol, Clock, WaitTraits>*>( &this->detail::socket_iostream_base< Protocol, Clock, WaitTraits>::streambuf_)
```

<a id="sym-1612235"></a>

## boost::asio::basic_socket_iostream::socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 195 · function

```
basic_socket<Protocol> & boost::asio::basic_socket_iostream::socket()
```

Границы Ctags · строки 195–198

```
197 Возвращает rdbuf()->socket()
```

<a id="sym-1612236"></a>

## boost::asio::basic_socket_iostream::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 212 · function

```
const boost::system::error_code & boost::asio::basic_socket_iostream::error() const
```

Границы Ctags · строки 212–215

```
214 Возвращает rdbuf()->error()
```

<a id="sym-1612237"></a>

## boost::asio::basic_socket_iostream::expiry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 221 · function

```
time_point boost::asio::basic_socket_iostream::expiry() const
```

AST · строки 221–224

```
223 Возвращает rdbuf()->expiry()
```

<a id="sym-1612238"></a>

## boost::asio::basic_socket_iostream::expires_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 235 · function

```
void boost::asio::basic_socket_iostream::expires_at(const time_point & expiry_time)
```

AST · строки 235–238

```
237 Вызывает rdbuf()->expires_at(expiry_time)
```

<a id="sym-1612239"></a>

## boost::asio::basic_socket_iostream::expires_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 249 · function

```
void boost::asio::basic_socket_iostream::expires_after(const duration & expiry_time)
```

AST · строки 249–252

```
251 Вызывает rdbuf()->expires_after(expiry_time)
```

<a id="sym-1612240"></a>

## boost::asio::basic_socket_iostream::basic_socket_iostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 256 · prototype

```
boost::asio::basic_socket_iostream::basic_socket_iostream(const basic_socket_iostream &)
```

Явное объявление · строки 256–256

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612241"></a>

## boost::asio::basic_socket_iostream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_iostream.hpp, строка 257 · prototype

```
basic_socket_iostream & boost::asio::basic_socket_iostream::operator =(const basic_socket_iostream &)
```

Явное объявление · строки 257–257

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612242"></a>

## boost::asio::detail::socket_streambuf_io_context::socket_streambuf_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 43 · function

```
boost::asio::detail::socket_streambuf_io_context::socket_streambuf_io_context(io_context * ctx)
```

AST · строки 43–46

```
44 Инициализирует — : default_io_context_(ctx)
45 Пустое тело функции.
```

<a id="sym-1612243"></a>

## boost::asio::detail::socket_streambuf_buffers::socket_streambuf_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 59 · function

```
boost::asio::detail::socket_streambuf_buffers::socket_streambuf_buffers()
```

AST · строки 59–63

```
60 Инициализирует — : get_buffer_(buffer_size), put_buffer_(buffer_size)
62 Пустое тело функции.
```

<a id="sym-1612244"></a>

## boost::asio::basic_socket_streambuf::basic_socket_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 122 · function

```
boost::asio::basic_socket_streambuf::basic_socket_streambuf()
```

AST · строки 122–128

```
123 Инициализирует — : detail::socket_streambuf_io_context(new io_context), basic_socket<Protocol>(*default_io_context_), expiry_time_(max_expiry_time())
127 Вызывает init_buffers()
```

<a id="sym-1612245"></a>

## boost::asio::basic_socket_streambuf::basic_socket_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 131 · function

```
boost::asio::basic_socket_streambuf::basic_socket_streambuf(basic_stream_socket<protocol_type> s)
```

AST · строки 131–137

```
132 Инициализирует — : detail::socket_streambuf_io_context(0), basic_socket<Protocol>(std::move(s)), expiry_time_(max_expiry_time())
136 Вызывает init_buffers()
```

<a id="sym-1612246"></a>

## boost::asio::basic_socket_streambuf::basic_socket_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 140 · function

```
boost::asio::basic_socket_streambuf::basic_socket_streambuf(basic_socket_streambuf && other)
```

AST · строки 140–153

```
141 Инициализирует — : detail::socket_streambuf_io_context(other), basic_socket<Protocol>(std::move(other.socket())), ec_(other.ec_), expiry_time_(other.expiry_time_)
146 Вызывает get_buffer_.swap(other.get_buffer_)
147 Вызывает put_buffer_.swap(other.put_buffer_)
148 Вызывает setg(other.eback(), other.gptr(), other.egptr())
149 Вызывает setp(other.pptr(), other.epptr())
150 Записывает в other.ec_ значение boost::system::error_code()
151 Записывает в other.expiry_time_ значение max_expiry_time()
152 Вызывает other.init_buffers()
```

<a id="sym-1612247"></a>

## boost::asio::basic_socket_streambuf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 156 · function

```
basic_socket_streambuf & boost::asio::basic_socket_streambuf::operator =(basic_socket_streambuf && other)
```

Границы Ctags · строки 156–172

```
158 Вызывает this->close()
159 Записывает в socket() значение std::move(other.socket())
160 Вызывает detail::socket_streambuf_io_context::operator=(other)
161 Записывает в ec_ значение other.ec_
162 Записывает в expiry_time_ значение other.expiry_time_
163 Вызывает get_buffer_.swap(other.get_buffer_)
164 Вызывает put_buffer_.swap(other.put_buffer_)
165 Вызывает setg(other.eback(), other.gptr(), other.egptr())
166 Вызывает setp(other.pptr(), other.epptr())
167 Записывает в other.ec_ значение boost::system::error_code()
168 Записывает в other.expiry_time_ значение max_expiry_time()
169 Вызывает other.put_buffer_.resize(buffer_size)
170 Вызывает other.init_buffers()
171 Возвращает *this
```

<a id="sym-1612248"></a>

## boost::asio::basic_socket_streambuf::~basic_socket_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 175 · function

```
boost::asio::basic_socket_streambuf::~basic_socket_streambuf()
```

AST · строки 175–179

```
177 Если (pptr() != pbase())
178   Вызывает overflow(traits_type::eof())
```

<a id="sym-1612249"></a>

## boost::asio::basic_socket_streambuf::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 188 · function

```
basic_socket_streambuf * boost::asio::basic_socket_streambuf::connect(const endpoint_type & endpoint)
```

AST · строки 188–194

```
190 Вызывает init_buffers()
191 Записывает в ec_ значение boost::system::error_code()
192 Вызывает this->connect_to_endpoints(&endpoint, &endpoint + 1)
193 Возвращает !ec_ ? this : 0
```

<a id="sym-1612250"></a>

## boost::asio::basic_socket_streambuf::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 206 · function

```
basic_socket_streambuf * boost::asio::basic_socket_streambuf::connect(T...x)
```

AST · строки 206–213

```
208 Вызывает init_buffers()
209 Операция — typedef typename Protocol::resolver resolver_type;
210 Объявляет — resolver_type resolver(socket().get_executor());
211 Вызывает connect_to_endpoints(resolver.resolve(x..., ec_))
212 Возвращает !ec_ ? this : 0
```

<a id="sym-1612251"></a>

## boost::asio::basic_socket_streambuf::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 220 · function

```
basic_socket_streambuf * boost::asio::basic_socket_streambuf::close()
```

AST · строки 220–227

```
222 Вызывает sync()
223 Вызывает socket().close(ec_)
224 Если (!ec_)
225   Вызывает init_buffers()
226 Возвращает !ec_ ? this : 0
```

<a id="sym-1612252"></a>

## boost::asio::basic_socket_streambuf::socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 230 · function

```
basic_socket<Protocol> & boost::asio::basic_socket_streambuf::socket()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 230–233

```
232 Возвращает *this
```

<a id="sym-1612253"></a>

## boost::asio::basic_socket_streambuf::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 240 · function

```
const boost::system::error_code & boost::asio::basic_socket_streambuf::error() const
```

Границы Ctags · строки 240–243

```
242 Возвращает ec_
```

<a id="sym-1612254"></a>

## boost::asio::basic_socket_streambuf::expiry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 250 · function

```
time_point boost::asio::basic_socket_streambuf::expiry() const
```

AST · строки 250–253

```
252 Возвращает expiry_time_
```

<a id="sym-1612255"></a>

## boost::asio::basic_socket_streambuf::expires_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 264 · function

```
void boost::asio::basic_socket_streambuf::expires_at(const time_point & expiry_time)
```

Выполняет присваивание expiry_time_ из expiry_time. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 264–267

```
266 Записывает в expiry_time_ значение expiry_time
```

<a id="sym-1612256"></a>

## boost::asio::basic_socket_streambuf::expires_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 278 · function

```
void boost::asio::basic_socket_streambuf::expires_after(const duration & expiry_time)
```

AST · строки 278–281

```
280 Записывает в expiry_time_ значение traits_helper::add(traits_helper::now(), expiry_time)
```

<a id="sym-1612257"></a>

## boost::asio::basic_socket_streambuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 284 · function

```
int_type boost::asio::basic_socket_streambuf::underflow()
```

AST · строки 284–336

```
286 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
287   Записывает в ec_ значение boost::asio::error::operation_not_supported
288   Возвращает traits_type::eof()
289   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_RUNTIME)
290     Если (gptr() != egptr())
291       Возвращает traits_type::eof()
293     Цикл — for (;;)
296       Если (traits_helper::less_than(expiry_time_, traits_helper::now()))
298         Записывает в ec_ значение boost::asio::error::timed_out
299         Возвращает traits_type::eof()
303       Если (!socket().native_non_blocking())
304         Вызывает socket().native_non_blocking(true, ec_)
305       Объявляет — detail::buffer_sequence_adapter<mutable_buffer, mutable_buffer> bufs(boost::asio::buffer(get_buffer_) + putback_max);
307       Объявляет — detail::signed_size_type bytes = detail::socket_ops::recv( socket().native_handle(), bufs.buffers(), bufs.count(), 0, ec_);
311       Если (bytes > 0)
313         Вызывает setg(&get_buffer_[0], &get_buffer_[0] + putback_max, &get_buffer_[0] + putback_max + bytes)
315         Возвращает traits_type::to_int_type(*gptr())
319       Если (bytes == 0)
321         Записывает в ec_ значение boost::asio::error::eof
322         Возвращает traits_type::eof()
326       Если (ec_ != boost::asio::error::would_block && ec_ != boost::asio::error::try_again)
328         Возвращает traits_type::eof()
331       Если (detail::socket_ops::poll_read( socket().native_handle(), 0, timeout(), ec_) < 0)
333         Возвращает traits_type::eof()
```

<a id="sym-1612258"></a>

## boost::asio::basic_socket_streambuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 338 · function

```
int_type boost::asio::basic_socket_streambuf::overflow(int_type c)
```

AST · строки 338–410

```
340 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
341   Записывает в ec_ значение boost::asio::error::operation_not_supported
342   Возвращает traits_type::eof()
343   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_RUNTIME)
344     Объявляет — char_type ch = traits_type::to_char_type(c);
347     Объявляет — const_buffer output_buffer;
348     Если (put_buffer_.empty())
350       Если (traits_type::eq_int_type(c, traits_type::eof()))
351         Возвращает traits_type::not_eof(c)
352       Записывает в output_buffer значение boost::asio::buffer(&ch, sizeof(char_type))
354     Иначе
356       Записывает в output_buffer значение boost::asio::buffer(pbase(), (pptr() - pbase()) * sizeof(char_type))
360     Цикл с условием — while (output_buffer.size() > 0)
363       Если (traits_helper::less_than(expiry_time_, traits_helper::now()))
365         Записывает в ec_ значение boost::asio::error::timed_out
366         Возвращает traits_type::eof()
370       Если (!socket().native_non_blocking())
371         Вызывает socket().native_non_blocking(true, ec_)
372       Объявляет — detail::buffer_sequence_adapter< const_buffer, const_buffer> bufs(output_buffer);
374       Объявляет — detail::signed_size_type bytes = detail::socket_ops::send( socket().native_handle(), bufs.buffers(), bufs.count(), 0, ec_);
378       Если (bytes > 0)
380         Обновляет output_buffer операцией += с static_cast<std::size_t>(bytes)
381         Переходит к следующей итерации — continue;
385       Если (ec_ != boost::asio::error::would_block && ec_ != boost::asio::error::try_again)
387         Возвращает traits_type::eof()
390       Если (detail::socket_ops::poll_write( socket().native_handle(), 0, timeout(), ec_) < 0)
392         Возвращает traits_type::eof()
395     Если (!put_buffer_.empty())
397       Вызывает setp(&put_buffer_[0], &put_buffer_[0] + put_buffer_.size())
400       Если (traits_type::eq_int_type(c, traits_type::eof()))
401         Возвращает traits_type::not_eof(c)
404       Записывает в *pptr() значение ch
405       Вызывает pbump(1)
408     Возвращает c
```

<a id="sym-1612259"></a>

## boost::asio::basic_socket_streambuf::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 412 · function

```
int boost::asio::basic_socket_streambuf::sync()
```

AST · строки 412–415

```
414 Возвращает overflow(traits_type::eof())
```

<a id="sym-1612260"></a>

## boost::asio::basic_socket_streambuf::setbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 417 · function

```
std::streambuf * boost::asio::basic_socket_streambuf::setbuf(char_type * s,std::streamsize n)
```

AST · строки 417–428

```
419 Если (pptr() == pbase() && s == 0 && n == 0)
421   Вызывает put_buffer_.clear()
422   Вызывает setp(0, 0)
423   Вызывает sync()
424   Возвращает this
427 Возвращает 0
```

<a id="sym-1612261"></a>

## boost::asio::basic_socket_streambuf::basic_socket_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 432 · prototype

```
boost::asio::basic_socket_streambuf::basic_socket_streambuf(const basic_socket_streambuf &)
```

Явное объявление · строки 432–432

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612262"></a>

## boost::asio::basic_socket_streambuf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 433 · prototype

```
basic_socket_streambuf & boost::asio::basic_socket_streambuf::operator =(const basic_socket_streambuf &)
```

Явное объявление · строки 433–433

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612263"></a>

## boost::asio::basic_socket_streambuf::init_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 436 · function

```
void boost::asio::basic_socket_streambuf::init_buffers()
```

AST · строки 436–446

```
438 Вызывает setg(&get_buffer_[0], &get_buffer_[0] + putback_max, &get_buffer_[0] + putback_max)
442 Если (put_buffer_.empty())
443   Вызывает setp(0, 0)
444 Иначе
445   Вызывает setp(&put_buffer_[0], &put_buffer_[0] + put_buffer_.size())
```

<a id="sym-1612264"></a>

## boost::asio::basic_socket_streambuf::timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 448 · function

```
int boost::asio::basic_socket_streambuf::timeout() const
```

AST · строки 448–458

```
450 Объявляет — int64_t msec = traits_helper::to_posix_duration( traits_helper::subtract(expiry_time_, traits_helper::now())).total_milliseconds();
453 Если (msec > (std::numeric_limits<int>::max)())
454   Записывает в msec значение (std::numeric_limits<int>::max)()
455 Иначе
455   Если (msec < 0)
456     Записывает в msec значение 0
457 Возвращает static_cast<int>(msec)
```

<a id="sym-1612265"></a>

## boost::asio::basic_socket_streambuf::connect_to_endpoints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 461 · function

```
void boost::asio::basic_socket_streambuf::connect_to_endpoints(const EndpointSequence & endpoints)
```

AST · строки 461–464

```
463 Вызывает this->connect_to_endpoints(endpoints.begin(), endpoints.end())
```

<a id="sym-1612266"></a>

## boost::asio::basic_socket_streambuf::connect_to_endpoints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 467 · function

```
void boost::asio::basic_socket_streambuf::connect_to_endpoints(EndpointIterator begin,EndpointIterator end)
```

AST · строки 467–527

```
469 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
470   Записывает в ec_ значение boost::asio::error::operation_not_supported
471   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_RUNTIME)
472     Если (ec_)
473       Завершает вызов без значения
475     Записывает в ec_ значение boost::asio::error::not_found
476     Цикл — for (EndpointIterator i = begin; i != end; ++i)
479       Если (traits_helper::less_than(expiry_time_, traits_helper::now()))
481         Записывает в ec_ значение boost::asio::error::timed_out
482         Завершает вызов без значения
486       Объявляет — typename Protocol::endpoint ep(*i);
487       Вызывает socket().close(ec_)
488       Вызывает socket().open(ep.protocol(), ec_)
489       Если (ec_)
490         Переходит к следующей итерации — continue;
493       Если (!socket().native_non_blocking())
494         Вызывает socket().native_non_blocking(true, ec_)
495       Вызывает detail::socket_ops::connect(socket().native_handle(), ep.data(), ep.size(), ec_)
499       Если (!ec_)
500         Завершает вызов без значения
503       Если (ec_ != boost::asio::error::in_progress && ec_ != boost::asio::error::would_block)
505         Переходит к следующей итерации — continue;
508       Если (detail::socket_ops::poll_connect( socket().native_handle(), timeout(), ec_) < 0)
510         Переходит к следующей итерации — continue;
513       Объявляет — int connect_error = 0;
514       Объявляет — size_t connect_error_len = sizeof(connect_error);
515       Если (detail::socket_ops::getsockopt(socket().native_handle(), 0, SOL_SOCKET, SO_ERROR, &connect_error, &connect_error_len, ec_) == detail::socket_error_retval)
518         Завершает вызов без значения
521       Записывает в ec_ значение boost::system::error_code(connect_error, boost::asio::error::get_system_category())
523       Если (!ec_)
524         Завершает вызов без значения
```

<a id="sym-1612267"></a>

## boost::asio::basic_socket_streambuf::max_expiry_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_socket_streambuf.hpp, строка 530 · function

```
time_point boost::asio::basic_socket_streambuf::max_expiry_time()
```

AST · строки 530–533

```
532 Возвращает (time_point::max)()
```

<a id="sym-1612268"></a>

## boost::asio::basic_stream_file::basic_stream_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 92 · function

```
boost::asio::basic_stream_file::basic_stream_file(const executor_type & ex)
```

AST · строки 92–97

```
93 Инициализирует — : basic_file<Executor>(ex)
95 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
```

<a id="sym-1612269"></a>

## boost::asio::basic_stream_file::basic_stream_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 109 · function

```
boost::asio::basic_stream_file::basic_stream_file(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 109–118

```
114 Инициализирует — : basic_file<Executor>(context)
116 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
```

<a id="sym-1612270"></a>

## boost::asio::basic_stream_file::basic_stream_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 134 · function

```
boost::asio::basic_stream_file::basic_stream_file(const executor_type & ex,const char * path,file_base::flags open_flags)
```

AST · строки 134–145

```
136 Инициализирует — : basic_file<Executor>(ex)
138 Объявляет — boost::system::error_code ec;
139 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
141 Вызывает this->impl_.get_service().open( this->impl_.get_implementation(), path, open_flags, ec)
144 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612271"></a>

## boost::asio::basic_stream_file::basic_stream_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 163 · function

```
boost::asio::basic_stream_file::basic_stream_file(ExecutionContext & context,const char * path,file_base::flags open_flags,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 163–178

```
169 Инициализирует — : basic_file<Executor>(context)
171 Объявляет — boost::system::error_code ec;
172 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
174 Вызывает this->impl_.get_service().open( this->impl_.get_implementation(), path, open_flags, ec)
177 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612272"></a>

## boost::asio::basic_stream_file::basic_stream_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 194 · function

```
boost::asio::basic_stream_file::basic_stream_file(const executor_type & ex,const std::string & path,file_base::flags open_flags)
```

AST · строки 194–205

```
196 Инициализирует — : basic_file<Executor>(ex)
198 Объявляет — boost::system::error_code ec;
199 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
201 Вызывает this->impl_.get_service().open( this->impl_.get_implementation(), path.c_str(), open_flags, ec)
204 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612273"></a>

## boost::asio::basic_stream_file::basic_stream_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 223 · function

```
boost::asio::basic_stream_file::basic_stream_file(ExecutionContext & context,const std::string & path,file_base::flags open_flags,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 223–238

```
229 Инициализирует — : basic_file<Executor>(context)
231 Объявляет — boost::system::error_code ec;
232 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
234 Вызывает this->impl_.get_service().open( this->impl_.get_implementation(), path.c_str(), open_flags, ec)
237 Вызывает boost::asio::detail::throw_error(ec, "open")
```

<a id="sym-1612274"></a>

## boost::asio::basic_stream_file::basic_stream_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 252 · function

```
boost::asio::basic_stream_file::basic_stream_file(const executor_type & ex,const native_handle_type & native_file)
```

AST · строки 252–258

```
254 Инициализирует — : basic_file<Executor>(ex, native_file)
256 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
```

<a id="sym-1612275"></a>

## boost::asio::basic_stream_file::basic_stream_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 274 · function

```
boost::asio::basic_stream_file::basic_stream_file(ExecutionContext & context,const native_handle_type & native_file,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 274–284

```
280 Инициализирует — : basic_file<Executor>(context, native_file)
282 Вызывает this->impl_.get_service().set_is_stream( this->impl_.get_implementation(), true)
```

<a id="sym-1612276"></a>

## boost::asio::basic_stream_file::basic_stream_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 297 · function

```
boost::asio::basic_stream_file::basic_stream_file(basic_stream_file && other)
```

AST · строки 297–300

```
298 Инициализирует — : basic_file<Executor>(std::move(other))
299 Пустое тело функции.
```

<a id="sym-1612277"></a>

## boost::asio::basic_stream_file::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 313 · function

```
basic_stream_file & boost::asio::basic_stream_file::operator =(basic_stream_file && other)
```

Границы Ctags · строки 313–317

```
315 Вызывает basic_file<Executor>::operator=(std::move(other))
316 Возвращает *this
```

<a id="sym-1612278"></a>

## boost::asio::basic_stream_file::basic_stream_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 332 · function

```
boost::asio::basic_stream_file::basic_stream_file(basic_stream_file<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 332–339

```
337 Инициализирует — : basic_file<Executor>(std::move(other))
338 Пустое тело функции.
```

<a id="sym-1612279"></a>

## boost::asio::basic_stream_file::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 356 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_stream_file &> boost::asio::basic_stream_file::operator =(basic_stream_file<Executor1> && other)
```

AST · строки 356–360

```
358 Вызывает basic_file<Executor>::operator=(std::move(other))
359 Возвращает *this
```

<a id="sym-1612280"></a>

## boost::asio::basic_stream_file::~basic_stream_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 367 · function

```
boost::asio::basic_stream_file::~basic_stream_file()
```

AST · строки 367–369

```
368 Пустое тело функции.
```

<a id="sym-1612281"></a>

## boost::asio::basic_stream_file::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 383 · function

```
uint64_t boost::asio::basic_stream_file::seek(int64_t offset,file_base::seek_basis whence)
```

AST · строки 383–390

```
385 Объявляет — boost::system::error_code ec;
386 Объявляет — uint64_t n = this->impl_.get_service().seek( this->impl_.get_implementation(), offset, whence, ec);
388 Вызывает boost::asio::detail::throw_error(ec, "seek")
389 Возвращает n
```

<a id="sym-1612282"></a>

## boost::asio::basic_stream_file::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 404 · function

```
uint64_t boost::asio::basic_stream_file::seek(int64_t offset,file_base::seek_basis whence,boost::system::error_code & ec)
```

AST · строки 404–409

```
407 Возвращает this->impl_.get_service().seek( this->impl_.get_implementation(), offset, whence, ec)
```

<a id="sym-1612283"></a>

## boost::asio::basic_stream_file::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 438 · function

```
std::size_t boost::asio::basic_stream_file::write_some(const ConstBufferSequence & buffers)
```

AST · строки 438–445

```
440 Объявляет — boost::system::error_code ec;
441 Объявляет — std::size_t s = this->impl_.get_service().write_some( this->impl_.get_implementation(), buffers, ec);
443 Вызывает boost::asio::detail::throw_error(ec, "write_some")
444 Возвращает s
```

<a id="sym-1612284"></a>

## boost::asio::basic_stream_file::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 464 · function

```
std::size_t boost::asio::basic_stream_file::write_some(const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 464–469

```
467 Возвращает this->impl_.get_service().write_some( this->impl_.get_implementation(), buffers, ec)
```

<a id="sym-1612285"></a>

## boost::asio::basic_stream_file::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 525 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_write_some> (),token,buffers)) boost::asio::basic_stream_file::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 525–535

```
532 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( initiate_async_write_some(this), token, buffers)
```

<a id="sym-1612286"></a>

## boost::asio::basic_stream_file::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 565 · function

```
std::size_t boost::asio::basic_stream_file::read_some(const MutableBufferSequence & buffers)
```

AST · строки 565–572

```
567 Объявляет — boost::system::error_code ec;
568 Объявляет — std::size_t s = this->impl_.get_service().read_some( this->impl_.get_implementation(), buffers, ec);
570 Вызывает boost::asio::detail::throw_error(ec, "read_some")
571 Возвращает s
```

<a id="sym-1612287"></a>

## boost::asio::basic_stream_file::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 592 · function

```
std::size_t boost::asio::basic_stream_file::read_some(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 592–597

```
595 Возвращает this->impl_.get_service().read_some( this->impl_.get_implementation(), buffers, ec)
```

<a id="sym-1612288"></a>

## boost::asio::basic_stream_file::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 654 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_read_some> (),token,buffers)) boost::asio::basic_stream_file::async_read_some(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 654–664

```
661 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( initiate_async_read_some(this), token, buffers)
```

<a id="sym-1612289"></a>

## boost::asio::basic_stream_file::basic_stream_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 668 · prototype

```
boost::asio::basic_stream_file::basic_stream_file(const basic_stream_file &)
```

Явное объявление · строки 668–668

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612290"></a>

## boost::asio::basic_stream_file::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 669 · prototype

```
basic_stream_file & boost::asio::basic_stream_file::operator =(const basic_stream_file &)
```

Явное объявление · строки 669–669

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612291"></a>

## boost::asio::basic_stream_file::initiate_async_write_some::initiate_async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 676 · function

```
boost::asio::basic_stream_file::initiate_async_write_some::initiate_async_write_some(basic_stream_file * self)
```

AST · строки 676–679

```
677 Инициализирует — : self_(self)
678 Пустое тело функции.
```

<a id="sym-1612292"></a>

## boost::asio::basic_stream_file::initiate_async_write_some::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 681 · function

```
const executor_type & boost::asio::basic_stream_file::initiate_async_write_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 681–684

```
683 Возвращает self_->get_executor()
```

<a id="sym-1612293"></a>

## boost::asio::basic_stream_file::initiate_async_write_some::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 687 · function

```
void boost::asio::basic_stream_file::initiate_async_write_some::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 687–698

```
692 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
692 Операция — type_check
694 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
695 Вызывает self_->impl_.get_service().async_write_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612294"></a>

## boost::asio::basic_stream_file::initiate_async_read_some::initiate_async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 709 · function

```
boost::asio::basic_stream_file::initiate_async_read_some::initiate_async_read_some(basic_stream_file * self)
```

AST · строки 709–712

```
710 Инициализирует — : self_(self)
711 Пустое тело функции.
```

<a id="sym-1612295"></a>

## boost::asio::basic_stream_file::initiate_async_read_some::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 714 · function

```
const executor_type & boost::asio::basic_stream_file::initiate_async_read_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 714–717

```
716 Возвращает self_->get_executor()
```

<a id="sym-1612296"></a>

## boost::asio::basic_stream_file::initiate_async_read_some::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_file.hpp, строка 720 · function

```
void boost::asio::basic_stream_file::initiate_async_read_some::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 720–731

```
725 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
725 Операция — type_check
727 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
728 Вызывает self_->impl_.get_service().async_read_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612297"></a>

## boost::asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 103 · function

```
boost::asio::basic_stream_socket::basic_stream_socket(const executor_type & ex)
```

AST · строки 103–106

```
104 Инициализирует — : basic_socket<Protocol, Executor>(ex)
105 Пустое тело функции.
```

<a id="sym-1612298"></a>

## boost::asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 119 · function

```
boost::asio::basic_stream_socket::basic_stream_socket(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 119–125

```
123 Инициализирует — : basic_socket<Protocol, Executor>(context)
124 Пустое тело функции.
```

<a id="sym-1612299"></a>

## boost::asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 139 · function

```
boost::asio::basic_stream_socket::basic_stream_socket(const executor_type & ex,const protocol_type & protocol)
```

AST · строки 139–142

```
140 Инициализирует — : basic_socket<Protocol, Executor>(ex, protocol)
141 Пустое тело функции.
```

<a id="sym-1612300"></a>

## boost::asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 158 · function

```
boost::asio::basic_stream_socket::basic_stream_socket(ExecutionContext & context,const protocol_type & protocol,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 158–165

```
163 Инициализирует — : basic_socket<Protocol, Executor>(context, protocol)
164 Пустое тело функции.
```

<a id="sym-1612301"></a>

## boost::asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 182 · function

```
boost::asio::basic_stream_socket::basic_stream_socket(const executor_type & ex,const endpoint_type & endpoint)
```

AST · строки 182–185

```
183 Инициализирует — : basic_socket<Protocol, Executor>(ex, endpoint)
184 Пустое тело функции.
```

<a id="sym-1612302"></a>

## boost::asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 204 · function

```
boost::asio::basic_stream_socket::basic_stream_socket(ExecutionContext & context,const endpoint_type & endpoint,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 204–210

```
208 Инициализирует — : basic_socket<Protocol, Executor>(context, endpoint)
209 Пустое тело функции.
```

<a id="sym-1612303"></a>

## boost::asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 226 · function

```
boost::asio::basic_stream_socket::basic_stream_socket(const executor_type & ex,const protocol_type & protocol,const native_handle_type & native_socket)
```

AST · строки 226–230

```
228 Инициализирует — : basic_socket<Protocol, Executor>(ex, protocol, native_socket)
229 Пустое тело функции.
```

<a id="sym-1612304"></a>

## boost::asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 248 · function

```
boost::asio::basic_stream_socket::basic_stream_socket(ExecutionContext & context,const protocol_type & protocol,const native_handle_type & native_socket,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 248–255

```
253 Инициализирует — : basic_socket<Protocol, Executor>(context, protocol, native_socket)
254 Пустое тело функции.
```

<a id="sym-1612305"></a>

## boost::asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 268 · function

```
boost::asio::basic_stream_socket::basic_stream_socket(basic_stream_socket && other)
```

AST · строки 268–271

```
269 Инициализирует — : basic_socket<Protocol, Executor>(std::move(other))
270 Пустое тело функции.
```

<a id="sym-1612306"></a>

## boost::asio::basic_stream_socket::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 284 · function

```
basic_stream_socket & boost::asio::basic_stream_socket::operator =(basic_stream_socket && other)
```

Границы Ctags · строки 284–288

```
286 Вызывает basic_socket<Protocol, Executor>::operator=(std::move(other))
287 Возвращает *this
```

<a id="sym-1612307"></a>

## boost::asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 303 · function

```
boost::asio::basic_stream_socket::basic_stream_socket(basic_stream_socket<Protocol1,Executor1> && other,constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 303–310

```
308 Инициализирует — : basic_socket<Protocol, Executor>(std::move(other))
309 Пустое тело функции.
```

<a id="sym-1612308"></a>

## boost::asio::basic_stream_socket::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 328 · function

```
constraint_t<is_convertible<Protocol1,Protocol>::value && is_convertible<Executor1,Executor>::value,basic_stream_socket &> boost::asio::basic_stream_socket::operator =(basic_stream_socket<Protocol1,Executor1> && other)
```

AST · строки 328–332

```
330 Вызывает basic_socket<Protocol, Executor>::operator=(std::move(other))
331 Возвращает *this
```

<a id="sym-1612309"></a>

## boost::asio::basic_stream_socket::~basic_stream_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 339 · function

```
boost::asio::basic_stream_socket::~basic_stream_socket()
```

AST · строки 339–341

```
340 Пустое тело функции.
```

<a id="sym-1612310"></a>

## boost::asio::basic_stream_socket::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 369 · function

```
std::size_t boost::asio::basic_stream_socket::send(const ConstBufferSequence & buffers)
```

AST · строки 369–376

```
371 Объявляет — boost::system::error_code ec;
372 Объявляет — std::size_t s = this->impl_.get_service().send( this->impl_.get_implementation(), buffers, 0, ec);
374 Вызывает boost::asio::detail::throw_error(ec, "send")
375 Возвращает s
```

<a id="sym-1612311"></a>

## boost::asio::basic_stream_socket::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 406 · function

```
std::size_t boost::asio::basic_stream_socket::send(const ConstBufferSequence & buffers,socket_base::message_flags flags)
```

AST · строки 406–414

```
409 Объявляет — boost::system::error_code ec;
410 Объявляет — std::size_t s = this->impl_.get_service().send( this->impl_.get_implementation(), buffers, flags, ec);
412 Вызывает boost::asio::detail::throw_error(ec, "send")
413 Возвращает s
```

<a id="sym-1612312"></a>

## boost::asio::basic_stream_socket::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 435 · function

```
std::size_t boost::asio::basic_stream_socket::send(const ConstBufferSequence & buffers,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 435–440

```
438 Возвращает this->impl_.get_service().send( this->impl_.get_implementation(), buffers, flags, ec)
```

<a id="sym-1612313"></a>

## boost::asio::basic_stream_socket::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 496 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_send> (),token,buffers,socket_base::message_flags (0))) boost::asio::basic_stream_socket::async_send(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 496–508

```
504 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( initiate_async_send(this), token, buffers, socket_base::message_flags(0))
```

<a id="sym-1612314"></a>

## boost::asio::basic_stream_socket::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 566 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_send> (),token,buffers,flags)) boost::asio::basic_stream_socket::async_send(const ConstBufferSequence & buffers,socket_base::message_flags flags,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 566–577

```
574 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( initiate_async_send(this), token, buffers, flags)
```

<a id="sym-1612315"></a>

## boost::asio::basic_stream_socket::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 608 · function

```
std::size_t boost::asio::basic_stream_socket::receive(const MutableBufferSequence & buffers)
```

AST · строки 608–615

```
610 Объявляет — boost::system::error_code ec;
611 Объявляет — std::size_t s = this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, 0, ec);
613 Вызывает boost::asio::detail::throw_error(ec, "receive")
614 Возвращает s
```

<a id="sym-1612316"></a>

## boost::asio::basic_stream_socket::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 648 · function

```
std::size_t boost::asio::basic_stream_socket::receive(const MutableBufferSequence & buffers,socket_base::message_flags flags)
```

AST · строки 648–656

```
651 Объявляет — boost::system::error_code ec;
652 Объявляет — std::size_t s = this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, flags, ec);
654 Вызывает boost::asio::detail::throw_error(ec, "receive")
655 Возвращает s
```

<a id="sym-1612317"></a>

## boost::asio::basic_stream_socket::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 677 · function

```
std::size_t boost::asio::basic_stream_socket::receive(const MutableBufferSequence & buffers,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 677–682

```
680 Возвращает this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, flags, ec)
```

<a id="sym-1612318"></a>

## boost::asio::basic_stream_socket::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 740 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_receive> (),token,buffers,socket_base::message_flags (0))) boost::asio::basic_stream_socket::async_receive(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 740–752

```
748 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( initiate_async_receive(this), token, buffers, socket_base::message_flags(0))
```

<a id="sym-1612319"></a>

## boost::asio::basic_stream_socket::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 812 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_receive> (),token,buffers,flags)) boost::asio::basic_stream_socket::async_receive(const MutableBufferSequence & buffers,socket_base::message_flags flags,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 812–823

```
820 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( initiate_async_receive(this), token, buffers, flags)
```

<a id="sym-1612320"></a>

## boost::asio::basic_stream_socket::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 853 · function

```
std::size_t boost::asio::basic_stream_socket::write_some(const ConstBufferSequence & buffers)
```

AST · строки 853–860

```
855 Объявляет — boost::system::error_code ec;
856 Объявляет — std::size_t s = this->impl_.get_service().send( this->impl_.get_implementation(), buffers, 0, ec);
858 Вызывает boost::asio::detail::throw_error(ec, "write_some")
859 Возвращает s
```

<a id="sym-1612321"></a>

## boost::asio::basic_stream_socket::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 879 · function

```
std::size_t boost::asio::basic_stream_socket::write_some(const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 879–884

```
882 Возвращает this->impl_.get_service().send( this->impl_.get_implementation(), buffers, 0, ec)
```

<a id="sym-1612322"></a>

## boost::asio::basic_stream_socket::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 940 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_send> (),token,buffers,socket_base::message_flags (0))) boost::asio::basic_stream_socket::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 940–952

```
948 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( initiate_async_send(this), token, buffers, socket_base::message_flags(0))
```

<a id="sym-1612323"></a>

## boost::asio::basic_stream_socket::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 983 · function

```
std::size_t boost::asio::basic_stream_socket::read_some(const MutableBufferSequence & buffers)
```

AST · строки 983–990

```
985 Объявляет — boost::system::error_code ec;
986 Объявляет — std::size_t s = this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, 0, ec);
988 Вызывает boost::asio::detail::throw_error(ec, "read_some")
989 Возвращает s
```

<a id="sym-1612324"></a>

## boost::asio::basic_stream_socket::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 1010 · function

```
std::size_t boost::asio::basic_stream_socket::read_some(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 1010–1015

```
1013 Возвращает this->impl_.get_service().receive( this->impl_.get_implementation(), buffers, 0, ec)
```

<a id="sym-1612325"></a>

## boost::asio::basic_stream_socket::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 1072 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_receive> (),token,buffers,socket_base::message_flags (0))) boost::asio::basic_stream_socket::async_read_some(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1072–1084

```
1080 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( initiate_async_receive(this), token, buffers, socket_base::message_flags(0))
```

<a id="sym-1612326"></a>

## boost::asio::basic_stream_socket::basic_stream_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 1088 · prototype

```
boost::asio::basic_stream_socket::basic_stream_socket(const basic_stream_socket &)
```

Явное объявление · строки 1088–1088

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612327"></a>

## boost::asio::basic_stream_socket::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 1089 · prototype

```
basic_stream_socket & boost::asio::basic_stream_socket::operator =(const basic_stream_socket &)
```

Явное объявление · строки 1089–1089

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612328"></a>

## boost::asio::basic_stream_socket::initiate_async_send::initiate_async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 1096 · function

```
boost::asio::basic_stream_socket::initiate_async_send::initiate_async_send(basic_stream_socket * self)
```

AST · строки 1096–1099

```
1097 Инициализирует — : self_(self)
1098 Пустое тело функции.
```

<a id="sym-1612329"></a>

## boost::asio::basic_stream_socket::initiate_async_send::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 1101 · function

```
const executor_type & boost::asio::basic_stream_socket::initiate_async_send::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1101–1104

```
1103 Возвращает self_->get_executor()
```

<a id="sym-1612330"></a>

## boost::asio::basic_stream_socket::initiate_async_send::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 1107 · function

```
void boost::asio::basic_stream_socket::initiate_async_send::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers,socket_base::message_flags flags) const
```

AST с фрагментами · строки 1107–1119

```
1113 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
1113 Операция — type_check
1115 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
1116 Вызывает self_->impl_.get_service().async_send( self_->impl_.get_implementation(), buffers, flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612331"></a>

## boost::asio::basic_stream_socket::initiate_async_receive::initiate_async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 1130 · function

```
boost::asio::basic_stream_socket::initiate_async_receive::initiate_async_receive(basic_stream_socket * self)
```

AST · строки 1130–1133

```
1131 Инициализирует — : self_(self)
1132 Пустое тело функции.
```

<a id="sym-1612332"></a>

## boost::asio::basic_stream_socket::initiate_async_receive::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 1135 · function

```
const executor_type & boost::asio::basic_stream_socket::initiate_async_receive::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1135–1138

```
1137 Возвращает self_->get_executor()
```

<a id="sym-1612333"></a>

## boost::asio::basic_stream_socket::initiate_async_receive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_stream_socket.hpp, строка 1141 · function

```
void boost::asio::basic_stream_socket::initiate_async_receive::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers,socket_base::message_flags flags) const
```

AST с фрагментами · строки 1141–1153

```
1147 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1147 Операция — type_check
1149 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
1150 Вызывает self_->impl_.get_service().async_receive( self_->impl_.get_implementation(), buffers, flags, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612334"></a>

## boost::asio::basic_streambuf::basic_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 132 · function

```
boost::asio::basic_streambuf::basic_streambuf(std::size_t maximum_size=(std::numeric_limits<std::size_t>::max)(),const Allocator & allocator=Allocator ())
```

AST · строки 132–142

```
135 Инициализирует — : max_size_(maximum_size), buffer_(allocator)
138 Объявляет — std::size_t pend = (std::min<std::size_t>)(max_size_, buffer_delta);
139 Вызывает buffer_.resize((std::max<std::size_t>)(pend, 1))
140 Вызывает setg(&buffer_[0], &buffer_[0], &buffer_[0])
141 Вызывает setp(&buffer_[0], &buffer_[0] + pend)
```

<a id="sym-1612335"></a>

## boost::asio::basic_streambuf::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 159 · function

```
std::size_t boost::asio::basic_streambuf::size() const
```

AST · строки 159–162

```
161 Возвращает pptr() - gptr()
```

<a id="sym-1612336"></a>

## boost::asio::basic_streambuf::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 169 · function

```
std::size_t boost::asio::basic_streambuf::max_size() const
```

AST · строки 169–172

```
171 Возвращает max_size_
```

<a id="sym-1612337"></a>

## boost::asio::basic_streambuf::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 179 · function

```
std::size_t boost::asio::basic_streambuf::capacity() const
```

Возвращает результат buffer_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает buffer_.capacity()
```

<a id="sym-1612338"></a>

## boost::asio::basic_streambuf::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 193 · function

```
const_buffers_type boost::asio::basic_streambuf::data() const
```

AST · строки 193–197

```
195 Возвращает boost::asio::buffer(boost::asio::const_buffer(gptr(), (pptr() - gptr()) * sizeof(char_type)))
```

<a id="sym-1612339"></a>

## boost::asio::basic_streambuf::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 215 · function

```
mutable_buffers_type boost::asio::basic_streambuf::prepare(std::size_t n)
```

AST · строки 215–220

```
217 Вызывает reserve(n)
218 Возвращает boost::asio::buffer(boost::asio::mutable_buffer( pptr(), n * sizeof(char_type)))
```

<a id="sym-1612340"></a>

## boost::asio::basic_streambuf::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 234 · function

```
void boost::asio::basic_streambuf::commit(std::size_t n)
```

AST · строки 234–239

```
236 Записывает в n значение std::min<std::size_t>(n, epptr() - pptr())
237 Вызывает pbump(static_cast<int>(n))
238 Вызывает setg(eback(), gptr(), pptr())
```

<a id="sym-1612341"></a>

## boost::asio::basic_streambuf::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 248 · function

```
void boost::asio::basic_streambuf::consume(std::size_t n)
```

AST · строки 248–255

```
250 Если (egptr() < pptr())
251   Вызывает setg(&buffer_[0], gptr(), pptr())
252 Если (gptr() + n > pptr())
253   Записывает в n значение pptr() - gptr()
254 Вызывает gbump(static_cast<int>(n))
```

<a id="sym-1612342"></a>

## boost::asio::basic_streambuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 264 · function

```
int_type boost::asio::basic_streambuf::underflow()
```

AST · строки 264–275

```
266 Если (gptr() < pptr())
268   Вызывает setg(&buffer_[0], gptr(), pptr())
269   Возвращает traits_type::to_int_type(*gptr())
271 Иначе
273   Возвращает traits_type::eof()
```

<a id="sym-1612343"></a>

## boost::asio::basic_streambuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 284 · function

```
int_type boost::asio::basic_streambuf::overflow(int_type c)
```

AST · строки 284–307

```
286 Если (!traits_type::eq_int_type(c, traits_type::eof()))
288   Если (pptr() == epptr())
290     Объявляет — std::size_t buffer_size = pptr() - gptr();
291     Если (buffer_size < max_size_ && max_size_ - buffer_size < buffer_delta)
293       Вызывает reserve(max_size_ - buffer_size)
295     Иначе
297       Вызывает reserve(buffer_delta)
301   Записывает в *pptr() значение traits_type::to_char_type(c)
302   Вызывает pbump(1)
303   Возвращает c
306 Возвращает traits_type::not_eof(c)
```

<a id="sym-1612344"></a>

## boost::asio::basic_streambuf::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 309 · function

```
void boost::asio::basic_streambuf::reserve(std::size_t n)
```

AST · строки 309–347

```
312 Объявляет — std::size_t gnext = gptr() - &buffer_[0];
313 Объявляет — std::size_t pnext = pptr() - &buffer_[0];
314 Объявляет — std::size_t pend = epptr() - &buffer_[0];
317 Если (n <= pend - pnext)
319   Завершает вызов без значения
323 Если (gnext > 0)
325   Обновляет pnext операцией -= с gnext
326   Вызывает std::memmove(&buffer_[0], &buffer_[0] + gnext, pnext)
330 Если (n > pend - pnext)
332   Если (n <= max_size_ && pnext <= max_size_ - n)
334     Записывает в pend значение pnext + n
335     Вызывает buffer_.resize((std::max<std::size_t>)(pend, 1))
337   Иначе
339     Объявляет — std::length_error ex("boost::asio::streambuf too long");
340     Вызывает boost::asio::detail::throw_exception(ex)
345 Вызывает setg(&buffer_[0], &buffer_[0], &buffer_[0] + pnext)
346 Вызывает setp(&buffer_[0] + pnext, &buffer_[0] + pend)
```

<a id="sym-1612345"></a>

## boost::asio::read_size_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 354 · function

```
std::size_t boost::asio::read_size_helper(basic_streambuf & sb,std::size_t max_size)
```

Границы Ctags · строки 354–360

```
357 Возвращает std::min<std::size_t>( std::max<std::size_t>(512, sb.buffer_.capacity() - sb.size()), std::min<std::size_t>(max_size, sb.max_size() - sb.size()))
```

<a id="sym-1612346"></a>

## boost::asio::basic_streambuf_ref::basic_streambuf_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 381 · function

```
boost::asio::basic_streambuf_ref::basic_streambuf_ref(basic_streambuf<Allocator> & sb)
```

AST · строки 381–384

```
382 Инициализирует — : sb_(sb)
383 Пустое тело функции.
```

<a id="sym-1612347"></a>

## boost::asio::basic_streambuf_ref::basic_streambuf_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 387 · function

```
boost::asio::basic_streambuf_ref::basic_streambuf_ref(const basic_streambuf_ref & other)
```

AST · строки 387–390

```
388 Инициализирует — : sb_(other.sb_)
389 Пустое тело функции.
```

<a id="sym-1612348"></a>

## boost::asio::basic_streambuf_ref::basic_streambuf_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 393 · function

```
boost::asio::basic_streambuf_ref::basic_streambuf_ref(basic_streambuf_ref && other)
```

AST · строки 393–396

```
394 Инициализирует — : sb_(other.sb_)
395 Пустое тело функции.
```

<a id="sym-1612349"></a>

## boost::asio::basic_streambuf_ref::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 399 · function

```
std::size_t boost::asio::basic_streambuf_ref::size() const
```

Возвращает результат sb_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает sb_.size()
```

<a id="sym-1612350"></a>

## boost::asio::basic_streambuf_ref::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 405 · function

```
std::size_t boost::asio::basic_streambuf_ref::max_size() const
```

Возвращает результат sb_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает sb_.max_size()
```

<a id="sym-1612351"></a>

## boost::asio::basic_streambuf_ref::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 411 · function

```
std::size_t boost::asio::basic_streambuf_ref::capacity() const
```

Возвращает результат sb_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает sb_.capacity()
```

<a id="sym-1612352"></a>

## boost::asio::basic_streambuf_ref::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 417 · function

```
const_buffers_type boost::asio::basic_streambuf_ref::data() const
```

Возвращает результат sb_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает sb_.data()
```

<a id="sym-1612353"></a>

## boost::asio::basic_streambuf_ref::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 424 · function

```
mutable_buffers_type boost::asio::basic_streambuf_ref::prepare(std::size_t n)
```

Возвращает результат sb_.prepare с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает sb_.prepare(n)
```

<a id="sym-1612354"></a>

## boost::asio::basic_streambuf_ref::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 430 · function

```
void boost::asio::basic_streambuf_ref::commit(std::size_t n)
```

Возвращает результат sb_.commit с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает sb_.commit(n)
```

<a id="sym-1612355"></a>

## boost::asio::basic_streambuf_ref::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_streambuf.hpp, строка 436 · function

```
void boost::asio::basic_streambuf_ref::consume(std::size_t n)
```

Возвращает результат sb_.consume с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает sb_.consume(n)
```

<a id="sym-1612356"></a>

## boost::asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 178 · function

```
boost::asio::basic_waitable_timer::basic_waitable_timer(const executor_type & ex)
```

AST · строки 178–181

```
179 Инициализирует — : impl_(0, ex)
180 Пустое тело функции.
```

<a id="sym-1612357"></a>

## boost::asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 194 · function

```
boost::asio::basic_waitable_timer::basic_waitable_timer(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 194–200

```
198 Инициализирует — : impl_(0, 0, context)
199 Пустое тело функции.
```

<a id="sym-1612358"></a>

## boost::asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 212 · function

```
boost::asio::basic_waitable_timer::basic_waitable_timer(const executor_type & ex,const time_point & expiry_time)
```

AST · строки 212–218

```
213 Инициализирует — : impl_(0, ex)
215 Объявляет — boost::system::error_code ec;
216 Вызывает impl_.get_service().expires_at(impl_.get_implementation(), expiry_time, ec)
217 Вызывает boost::asio::detail::throw_error(ec, "expires_at")
```

<a id="sym-1612359"></a>

## boost::asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 232 · function

```
boost::asio::basic_waitable_timer::basic_waitable_timer(ExecutionContext & context,const time_point & expiry_time,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 232–242

```
237 Инициализирует — : impl_(0, 0, context)
239 Объявляет — boost::system::error_code ec;
240 Вызывает impl_.get_service().expires_at(impl_.get_implementation(), expiry_time, ec)
241 Вызывает boost::asio::detail::throw_error(ec, "expires_at")
```

<a id="sym-1612360"></a>

## boost::asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 254 · function

```
boost::asio::basic_waitable_timer::basic_waitable_timer(const executor_type & ex,const duration & expiry_time)
```

AST · строки 254–261

```
255 Инициализирует — : impl_(0, ex)
257 Объявляет — boost::system::error_code ec;
258 Вызывает impl_.get_service().expires_after( impl_.get_implementation(), expiry_time, ec)
260 Вызывает boost::asio::detail::throw_error(ec, "expires_after")
```

<a id="sym-1612361"></a>

## boost::asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 275 · function

```
boost::asio::basic_waitable_timer::basic_waitable_timer(ExecutionContext & context,const duration & expiry_time,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 275–286

```
280 Инициализирует — : impl_(0, 0, context)
282 Объявляет — boost::system::error_code ec;
283 Вызывает impl_.get_service().expires_after( impl_.get_implementation(), expiry_time, ec)
285 Вызывает boost::asio::detail::throw_error(ec, "expires_after")
```

<a id="sym-1612362"></a>

## boost::asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 299 · function

```
boost::asio::basic_waitable_timer::basic_waitable_timer(basic_waitable_timer && other)
```

AST · строки 299–302

```
300 Инициализирует — : impl_(std::move(other.impl_))
301 Пустое тело функции.
```

<a id="sym-1612363"></a>

## boost::asio::basic_waitable_timer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 316 · function

```
basic_waitable_timer & boost::asio::basic_waitable_timer::operator =(basic_waitable_timer && other)
```

Границы Ctags · строки 316–320

```
318 Записывает в impl_ значение std::move(other.impl_)
319 Возвращает *this
```

<a id="sym-1612364"></a>

## boost::asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 338 · function

```
boost::asio::basic_waitable_timer::basic_waitable_timer(basic_waitable_timer<Clock,WaitTraits,Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 338–345

```
343 Инициализирует — : impl_(std::move(other.impl_))
344 Пустое тело функции.
```

<a id="sym-1612365"></a>

## boost::asio::basic_waitable_timer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 363 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_waitable_timer &> boost::asio::basic_waitable_timer::operator =(basic_waitable_timer<Clock,WaitTraits,Executor1> && other)
```

AST · строки 363–368

```
365 Объявляет — basic_waitable_timer tmp(std::move(other));
366 Записывает в impl_ значение std::move(tmp.impl_)
367 Возвращает *this
```

<a id="sym-1612366"></a>

## boost::asio::basic_waitable_timer::~basic_waitable_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 375 · function

```
boost::asio::basic_waitable_timer::~basic_waitable_timer()
```

AST · строки 375–377

```
376 Пустое тело функции.
```

<a id="sym-1612367"></a>

## boost::asio::basic_waitable_timer::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 380 · function

```
const executor_type & boost::asio::basic_waitable_timer::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 380–383

```
382 Возвращает impl_.get_executor()
```

<a id="sym-1612368"></a>

## boost::asio::basic_waitable_timer::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 407 · function

```
std::size_t boost::asio::basic_waitable_timer::cancel()
```

AST · строки 407–413

```
409 Объявляет — boost::system::error_code ec;
410 Объявляет — std::size_t s = impl_.get_service().cancel(impl_.get_implementation(), ec);
411 Вызывает boost::asio::detail::throw_error(ec, "cancel")
412 Возвращает s
```

<a id="sym-1612369"></a>

## boost::asio::basic_waitable_timer::cancel_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 439 · function

```
std::size_t boost::asio::basic_waitable_timer::cancel_one()
```

AST · строки 439–446

```
441 Объявляет — boost::system::error_code ec;
442 Объявляет — std::size_t s = impl_.get_service().cancel_one( impl_.get_implementation(), ec);
444 Вызывает boost::asio::detail::throw_error(ec, "cancel_one")
445 Возвращает s
```

<a id="sym-1612370"></a>

## boost::asio::basic_waitable_timer::expiry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 453 · function

```
time_point boost::asio::basic_waitable_timer::expiry() const
```

AST · строки 453–456

```
455 Возвращает impl_.get_service().expiry(impl_.get_implementation())
```

<a id="sym-1612371"></a>

## boost::asio::basic_waitable_timer::expires_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 480 · function

```
std::size_t boost::asio::basic_waitable_timer::expires_at(const time_point & expiry_time)
```

AST · строки 480–487

```
482 Объявляет — boost::system::error_code ec;
483 Объявляет — std::size_t s = impl_.get_service().expires_at( impl_.get_implementation(), expiry_time, ec);
485 Вызывает boost::asio::detail::throw_error(ec, "expires_at")
486 Возвращает s
```

<a id="sym-1612372"></a>

## boost::asio::basic_waitable_timer::expires_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 511 · function

```
std::size_t boost::asio::basic_waitable_timer::expires_after(const duration & expiry_time)
```

AST · строки 511–518

```
513 Объявляет — boost::system::error_code ec;
514 Объявляет — std::size_t s = impl_.get_service().expires_after( impl_.get_implementation(), expiry_time, ec);
516 Вызывает boost::asio::detail::throw_error(ec, "expires_after")
517 Возвращает s
```

<a id="sym-1612373"></a>

## boost::asio::basic_waitable_timer::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 527 · function

```
void boost::asio::basic_waitable_timer::wait()
```

AST · строки 527–532

```
529 Объявляет — boost::system::error_code ec;
530 Вызывает impl_.get_service().wait(impl_.get_implementation(), ec)
531 Вызывает boost::asio::detail::throw_error(ec, "wait")
```

<a id="sym-1612374"></a>

## boost::asio::basic_waitable_timer::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 541 · function

```
void boost::asio::basic_waitable_timer::wait(boost::system::error_code & ec)
```

AST · строки 541–544

```
543 Вызывает impl_.get_service().wait(impl_.get_implementation(), ec)
```

<a id="sym-1612375"></a>

## boost::asio::basic_waitable_timer::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 589 · function

```
decltype(async_initiate<WaitToken,void (boost::system::error_code)> (declval<initiate_async_wait> (),token)) boost::asio::basic_waitable_timer::async_wait(WaitToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 589–597

```
595 Возвращает async_initiate<WaitToken, void (boost::system::error_code)>( initiate_async_wait(this), token)
```

<a id="sym-1612376"></a>

## boost::asio::basic_waitable_timer::basic_waitable_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 601 · prototype

```
boost::asio::basic_waitable_timer::basic_waitable_timer(const basic_waitable_timer &)
```

Явное объявление · строки 601–601

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612377"></a>

## boost::asio::basic_waitable_timer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 602 · prototype

```
basic_waitable_timer & boost::asio::basic_waitable_timer::operator =(const basic_waitable_timer &)
```

Явное объявление · строки 602–602

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612378"></a>

## boost::asio::basic_waitable_timer::initiate_async_wait::initiate_async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 609 · function

```
boost::asio::basic_waitable_timer::initiate_async_wait::initiate_async_wait(basic_waitable_timer * self)
```

AST · строки 609–612

```
610 Инициализирует — : self_(self)
611 Пустое тело функции.
```

<a id="sym-1612379"></a>

## boost::asio::basic_waitable_timer::initiate_async_wait::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 614 · function

```
const executor_type & boost::asio::basic_waitable_timer::initiate_async_wait::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 614–617

```
616 Возвращает self_->get_executor()
```

<a id="sym-1612380"></a>

## boost::asio::basic_waitable_timer::initiate_async_wait::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_waitable_timer.hpp, строка 620 · function

```
void boost::asio::basic_waitable_timer::initiate_async_wait::operator ()(WaitHandler && handler) const
```

AST с фрагментами · строки 620–630

```
624 Вызывает BOOST_ASIO_WAIT_HANDLER_CHECK(WaitHandler, handler)
624 Операция — type_check
626 Объявляет — detail::non_const_lvalue<WaitHandler> handler2(handler);
627 Вызывает self_->impl_.get_service().async_wait( self_->impl_.get_implementation(), handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612381"></a>

## boost::asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 98 · function

```
boost::asio::basic_writable_pipe::basic_writable_pipe(const executor_type & ex)
```

AST · строки 98–101

```
99 Инициализирует — : impl_(0, ex)
100 Пустое тело функции.
```

<a id="sym-1612382"></a>

## boost::asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 112 · function

```
boost::asio::basic_writable_pipe::basic_writable_pipe(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 112–119

```
117 Инициализирует — : impl_(0, 0, context)
118 Пустое тело функции.
```

<a id="sym-1612383"></a>

## boost::asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 134 · function

```
boost::asio::basic_writable_pipe::basic_writable_pipe(const executor_type & ex,const native_handle_type & native_pipe)
```

AST · строки 134–142

```
136 Инициализирует — : impl_(0, ex)
138 Объявляет — boost::system::error_code ec;
139 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_pipe, ec)
141 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1612384"></a>

## boost::asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 158 · function

```
boost::asio::basic_writable_pipe::basic_writable_pipe(ExecutionContext & context,const native_handle_type & native_pipe,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 158–169

```
163 Инициализирует — : impl_(0, 0, context)
165 Объявляет — boost::system::error_code ec;
166 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_pipe, ec)
168 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1612385"></a>

## boost::asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 182 · function

```
boost::asio::basic_writable_pipe::basic_writable_pipe(basic_writable_pipe && other)
```

AST · строки 182–185

```
183 Инициализирует — : impl_(std::move(other.impl_))
184 Пустое тело функции.
```

<a id="sym-1612386"></a>

## boost::asio::basic_writable_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 198 · function

```
basic_writable_pipe & boost::asio::basic_writable_pipe::operator =(basic_writable_pipe && other)
```

Границы Ctags · строки 198–202

```
200 Записывает в impl_ значение std::move(other.impl_)
201 Возвращает *this
```

<a id="sym-1612387"></a>

## boost::asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 220 · function

```
boost::asio::basic_writable_pipe::basic_writable_pipe(basic_writable_pipe<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 220–227

```
225 Инициализирует — : impl_(std::move(other.impl_))
226 Пустое тело функции.
```

<a id="sym-1612388"></a>

## boost::asio::basic_writable_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 244 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_writable_pipe &> boost::asio::basic_writable_pipe::operator =(basic_writable_pipe<Executor1> && other)
```

AST · строки 244–249

```
246 Объявляет — basic_writable_pipe tmp(std::move(other));
247 Записывает в impl_ значение std::move(tmp.impl_)
248 Возвращает *this
```

<a id="sym-1612389"></a>

## boost::asio::basic_writable_pipe::~basic_writable_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 257 · function

```
boost::asio::basic_writable_pipe::~basic_writable_pipe()
```

AST · строки 257–259

```
258 Пустое тело функции.
```

<a id="sym-1612390"></a>

## boost::asio::basic_writable_pipe::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 262 · function

```
const executor_type & boost::asio::basic_writable_pipe::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 262–265

```
264 Возвращает impl_.get_executor()
```

<a id="sym-1612391"></a>

## boost::asio::basic_writable_pipe::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 276 · function

```
lowest_layer_type & boost::asio::basic_writable_pipe::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 276–279

```
278 Возвращает *this
```

<a id="sym-1612392"></a>

## boost::asio::basic_writable_pipe::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 290 · function

```
const lowest_layer_type & boost::asio::basic_writable_pipe::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 290–293

```
292 Возвращает *this
```

<a id="sym-1612393"></a>

## boost::asio::basic_writable_pipe::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 303 · function

```
void boost::asio::basic_writable_pipe::assign(const native_handle_type & native_pipe)
```

AST · строки 303–308

```
305 Объявляет — boost::system::error_code ec;
306 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_pipe, ec)
307 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1612394"></a>

## boost::asio::basic_writable_pipe::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 318 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_writable_pipe::assign(const native_handle_type & native_pipe,boost::system::error_code & ec)
```

AST · строки 318–323

```
321 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_pipe, ec)
322 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612395"></a>

## boost::asio::basic_writable_pipe::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 326 · function

```
bool boost::asio::basic_writable_pipe::is_open() const
```

AST · строки 326–329

```
328 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-1612396"></a>

## boost::asio::basic_writable_pipe::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 339 · function

```
void boost::asio::basic_writable_pipe::close()
```

AST · строки 339–344

```
341 Объявляет — boost::system::error_code ec;
342 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
343 Вызывает boost::asio::detail::throw_error(ec, "close")
```

<a id="sym-1612397"></a>

## boost::asio::basic_writable_pipe::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 354 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_writable_pipe::close(boost::system::error_code & ec)
```

AST · строки 354–358

```
356 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
357 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612398"></a>

## boost::asio::basic_writable_pipe::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 379 · function

```
native_handle_type boost::asio::basic_writable_pipe::release()
```

AST · строки 379–386

```
381 Объявляет — boost::system::error_code ec;
382 Объявляет — native_handle_type s = impl_.get_service().release( impl_.get_implementation(), ec);
384 Вызывает boost::asio::detail::throw_error(ec, "release")
385 Возвращает s
```

<a id="sym-1612399"></a>

## boost::asio::basic_writable_pipe::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 407 · function

```
native_handle_type boost::asio::basic_writable_pipe::release(boost::system::error_code & ec)
```

AST · строки 407–410

```
409 Возвращает impl_.get_service().release(impl_.get_implementation(), ec)
```

<a id="sym-1612400"></a>

## boost::asio::basic_writable_pipe::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 418 · function

```
native_handle_type boost::asio::basic_writable_pipe::native_handle()
```

AST · строки 418–421

```
420 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-1612401"></a>

## boost::asio::basic_writable_pipe::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 431 · function

```
void boost::asio::basic_writable_pipe::cancel()
```

AST · строки 431–436

```
433 Объявляет — boost::system::error_code ec;
434 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
435 Вызывает boost::asio::detail::throw_error(ec, "cancel")
```

<a id="sym-1612402"></a>

## boost::asio::basic_writable_pipe::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 446 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::basic_writable_pipe::cancel(boost::system::error_code & ec)
```

AST · строки 446–450

```
448 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
449 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612403"></a>

## boost::asio::basic_writable_pipe::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 480 · function

```
std::size_t boost::asio::basic_writable_pipe::write_some(const ConstBufferSequence & buffers)
```

AST · строки 480–487

```
482 Объявляет — boost::system::error_code ec;
483 Объявляет — std::size_t s = impl_.get_service().write_some( impl_.get_implementation(), buffers, ec);
485 Вызывает boost::asio::detail::throw_error(ec, "write_some")
486 Возвращает s
```

<a id="sym-1612404"></a>

## boost::asio::basic_writable_pipe::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 506 · function

```
std::size_t boost::asio::basic_writable_pipe::write_some(const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 506–511

```
509 Возвращает impl_.get_service().write_some( impl_.get_implementation(), buffers, ec)
```

<a id="sym-1612405"></a>

## boost::asio::basic_writable_pipe::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 557 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_write_some> (),token,buffers)) boost::asio::basic_writable_pipe::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 557–567

```
564 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( initiate_async_write_some(this), token, buffers)
```

<a id="sym-1612406"></a>

## boost::asio::basic_writable_pipe::basic_writable_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 571 · prototype

```
boost::asio::basic_writable_pipe::basic_writable_pipe(const basic_writable_pipe &)
```

Явное объявление · строки 571–571

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612407"></a>

## boost::asio::basic_writable_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 572 · prototype

```
basic_writable_pipe & boost::asio::basic_writable_pipe::operator =(const basic_writable_pipe &)
```

Явное объявление · строки 572–572

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612408"></a>

## boost::asio::basic_writable_pipe::initiate_async_write_some::initiate_async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 579 · function

```
boost::asio::basic_writable_pipe::initiate_async_write_some::initiate_async_write_some(basic_writable_pipe * self)
```

AST · строки 579–582

```
580 Инициализирует — : self_(self)
581 Пустое тело функции.
```

<a id="sym-1612409"></a>

## boost::asio::basic_writable_pipe::initiate_async_write_some::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 584 · function

```
const executor_type & boost::asio::basic_writable_pipe::initiate_async_write_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 584–587

```
586 Возвращает self_->get_executor()
```

<a id="sym-1612410"></a>

## boost::asio::basic_writable_pipe::initiate_async_write_some::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/basic_writable_pipe.hpp, строка 590 · function

```
void boost::asio::basic_writable_pipe::initiate_async_write_some::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 590–601

```
595 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
595 Операция — type_check
597 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
598 Вызывает self_->impl_.get_service().async_write_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1612411"></a>

## boost::asio::allocator_binder::allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 235 · function

```
boost::asio::allocator_binder::allocator_binder(const allocator_type & s,U && u)
```

AST · строки 235–239

```
236 Инициализирует — : allocator_(s), target_(static_cast<U&&>(u))
238 Пустое тело функции.
```

<a id="sym-1612412"></a>

## boost::asio::allocator_binder::allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 242 · function

```
boost::asio::allocator_binder::allocator_binder(const allocator_binder & other)
```

AST · строки 242–246

```
243 Инициализирует — : allocator_(other.get_allocator()), target_(other.get())
245 Пустое тело функции.
```

<a id="sym-1612413"></a>

## boost::asio::allocator_binder::allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 249 · function

```
boost::asio::allocator_binder::allocator_binder(const allocator_type & s,const allocator_binder & other)
```

AST · строки 249–253

```
250 Инициализирует — : allocator_(s), target_(other.get())
252 Пустое тело функции.
```

<a id="sym-1612414"></a>

## boost::asio::allocator_binder::allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 262 · function

```
boost::asio::allocator_binder::allocator_binder(const allocator_binder<U,OtherAllocator> & other,constraint_t<is_constructible<Allocator,OtherAllocator>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 262–268

```
265 Инициализирует — : allocator_(other.get_allocator()), target_(other.get())
267 Пустое тело функции.
```

<a id="sym-1612415"></a>

## boost::asio::allocator_binder::allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 277 · function

```
boost::asio::allocator_binder::allocator_binder(const allocator_type & s,const allocator_binder<U,OtherAllocator> & other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 277–283

```
280 Инициализирует — : allocator_(s), target_(other.get())
282 Пустое тело функции.
```

<a id="sym-1612416"></a>

## boost::asio::allocator_binder::allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 286 · function

```
boost::asio::allocator_binder::allocator_binder(allocator_binder && other)
```

AST · строки 286–291

```
287 Инициализирует — : allocator_(static_cast<allocator_type&&>( other.get_allocator())), target_(static_cast<T&&>(other.get()))
290 Пустое тело функции.
```

<a id="sym-1612417"></a>

## boost::asio::allocator_binder::allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 294 · function

```
boost::asio::allocator_binder::allocator_binder(const allocator_type & s,allocator_binder && other)
```

AST · строки 294–299

```
296 Инициализирует — : allocator_(s), target_(static_cast<T&&>(other.get()))
298 Пустое тело функции.
```

<a id="sym-1612418"></a>

## boost::asio::allocator_binder::allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 303 · function

```
boost::asio::allocator_binder::allocator_binder(allocator_binder<U,OtherAllocator> && other,constraint_t<is_constructible<Allocator,OtherAllocator>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 303–311

```
307 Инициализирует — : allocator_(static_cast<OtherAllocator&&>( other.get_allocator())), target_(static_cast<U&&>(other.get()))
310 Пустое тело функции.
```

<a id="sym-1612419"></a>

## boost::asio::allocator_binder::allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 316 · function

```
boost::asio::allocator_binder::allocator_binder(const allocator_type & s,allocator_binder<U,OtherAllocator> && other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 316–322

```
319 Инициализирует — : allocator_(s), target_(static_cast<U&&>(other.get()))
321 Пустое тело функции.
```

<a id="sym-1612420"></a>

## boost::asio::allocator_binder::~allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 325 · function

```
boost::asio::allocator_binder::~allocator_binder()
```

AST · строки 325–327

```
326 Пустое тело функции.
```

<a id="sym-1612421"></a>

## boost::asio::allocator_binder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 330 · function

```
target_type & boost::asio::allocator_binder::get()
```

Границы Ctags · строки 330–333

```
332 Возвращает target_
```

<a id="sym-1612422"></a>

## boost::asio::allocator_binder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 336 · function

```
const target_type & boost::asio::allocator_binder::get() const
```

Границы Ctags · строки 336–339

```
338 Возвращает target_
```

<a id="sym-1612423"></a>

## boost::asio::allocator_binder::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 342 · function

```
allocator_type boost::asio::allocator_binder::get_allocator() const
```

AST · строки 342–345

```
344 Возвращает allocator_
```

<a id="sym-1612424"></a>

## boost::asio::allocator_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 349 · function

```
result_of_t<T (Args...)> boost::asio::allocator_binder::operator ()(Args &&...args)
```

AST · строки 349–352

```
351 Возвращает target_(static_cast<Args&&>(args)...)
```

<a id="sym-1612425"></a>

## boost::asio::allocator_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 356 · function

```
result_of_t<T (Args...)> boost::asio::allocator_binder::operator ()(Args &&...args)
```

AST · строки 356–359

```
358 Возвращает static_cast<T&&>(target_)(static_cast<Args&&>(args)...)
```

<a id="sym-1612426"></a>

## boost::asio::allocator_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 363 · function

```
result_of_t<T (Args...)> boost::asio::allocator_binder::operator ()(Args &&...args) const
```

AST · строки 363–366

```
365 Возвращает target_(static_cast<Args&&>(args)...)
```

<a id="sym-1612427"></a>

## boost::asio::partial_allocator_binder::partial_allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 385 · function

```
boost::asio::partial_allocator_binder::partial_allocator_binder(const Allocator & ex)
```

AST · строки 385–388

```
386 Инициализирует — : allocator_(ex)
387 Пустое тело функции.
```

<a id="sym-1612428"></a>

## boost::asio::partial_allocator_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 395 · function

```
BOOST_ASIO_NODISCARD allocator_binder<decay_t<CompletionToken>,Allocator> boost::asio::partial_allocator_binder::operator ()(CompletionToken && completion_token) const
```

AST · строки 395–399

```
397 Возвращает allocator_binder<decay_t<CompletionToken>, Allocator>( allocator_, static_cast<CompletionToken&&>(completion_token))
```

<a id="sym-1612429"></a>

## boost::asio::bind_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 408 · function

```
BOOST_ASIO_NODISCARD partial_allocator_binder<Allocator> boost::asio::bind_allocator(const Allocator & ex)
```

AST · строки 408–411

```
410 Возвращает partial_allocator_binder<Allocator>(ex)
```

<a id="sym-1612430"></a>

## boost::asio::bind_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 417 · function

```
BOOST_ASIO_NODISCARD allocator_binder<decay_t<T>,Allocator> boost::asio::bind_allocator(const Allocator & s,T && t)
```

AST · строки 417–420

```
419 Возвращает allocator_binder<decay_t<T>, Allocator>(s, static_cast<T&&>(t))
```

<a id="sym-1612431"></a>

## boost::asio::detail::allocator_binder_completion_handler_async_result::allocator_binder_completion_handler_async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 431 · function

```
boost::asio::detail::allocator_binder_completion_handler_async_result::allocator_binder_completion_handler_async_result(T &)
```

AST · строки 431–433

```
432 Пустое тело функции.
```

<a id="sym-1612432"></a>

## boost::asio::detail::allocator_binder_completion_handler_async_result::allocator_binder_completion_handler_async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 449 · function

```
boost::asio::detail::allocator_binder_completion_handler_async_result::allocator_binder_completion_handler_async_result(typename TargetAsyncResult::completion_handler_type & handler)
```

AST · строки 449–453

```
451 Инициализирует — : target_(handler)
452 Пустое тело функции.
```

<a id="sym-1612433"></a>

## boost::asio::detail::allocator_binder_completion_handler_async_result::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 455 · function

```
decltype(target_.get ()) boost::asio::detail::allocator_binder_completion_handler_async_result::get()
```

Возвращает результат target_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает target_.get()
```

<a id="sym-1612434"></a>

## boost::asio::async_result::async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 483 · function

```
boost::asio::async_result::async_result(allocator_binder<T,Allocator> & b)
```

AST · строки 483–487

```
484 Инициализирует — : detail::allocator_binder_completion_handler_async_result< async_result<T, Signature>, Allocator>(b.get())
486 Пустое тело функции.
```

<a id="sym-1612435"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 495 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,const Allocator & a,Args &&...args)
```

AST · строки 495–501

```
497 Вызывает static_cast<Initiation&&>(*this)( allocator_binder<decay_t<Handler>, Allocator>( a, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1612436"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 504 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,const Allocator & a,Args &&...args) const
```

AST · строки 504–511

```
507 Вызывает static_cast<const Initiation&>(*this)( allocator_binder<decay_t<Handler>, Allocator>( a, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1612437"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 515 · function

```
decltype(async_initiate<conditional_t<is_const<remove_reference_t<RawCompletionToken>>::value,const T,T>,Signature> (declval<init_wrapper<decay_t<Initiation>>> (),token.get (),token.get_allocator (),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 515–532

```
525 Возвращает async_initiate< conditional_t< is_const<remove_reference_t<RawCompletionToken>>::value, const T, T>, Signature>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.get(), token.get_allocator(), static_cast<Args&&>(args)...)
```

<a id="sym-1612438"></a>

## boost::asio::async_result::async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 535 · prototype

```
boost::asio::async_result::async_result(const async_result &)
```

Явное объявление · строки 535–535

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612439"></a>

## boost::asio::async_result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 536 · prototype

```
async_result & boost::asio::async_result::operator =(const async_result &)
```

Явное объявление · строки 536–536

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612440"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 545 · function

```
decltype(async_initiate<Signatures...> (static_cast<Initiation &&> (initiation),allocator_binder<default_completion_token_t<associated_executor_t<Initiation>>,Allocator> (token.allocator_,default_completion_token_t<associated_executor_t<Initiation>>{}),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 545–563

```
556 Возвращает async_initiate<Signatures...>( static_cast<Initiation&&>(initiation), allocator_binder< default_completion_token_t<associated_executor_t<Initiation>>, Allocator>(token.allocator_, default_completion_token_t<associated_executor_t<Initiation>>{}), static_cast<Args&&>(args)...)
```

<a id="sym-1612441"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 571 · function

```
Associator<T,DefaultCandidate>::type boost::asio::associator::get(const allocator_binder<T,Allocator> & b)
```

AST · строки 571–575

```
574 Возвращает Associator<T, DefaultCandidate>::get(b.get())
```

<a id="sym-1612442"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 577 · function

```
auto boost::asio::associator::get(const allocator_binder<T,Allocator> & b,const DefaultCandidate & c)
```

AST · строки 577–582

```
581 Возвращает Associator<T, DefaultCandidate>::get(b.get(), c)
```

<a id="sym-1612443"></a>

## boost::asio::associated_allocator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_allocator.hpp, строка 590 · function

```
auto boost::asio::associated_allocator::get(const allocator_binder<T,Allocator> & b,const Allocator1 &=Allocator1 ())
```

Возвращает результат b.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–595

```
594 Возвращает b.get_allocator()
```

<a id="sym-1612444"></a>

## boost::asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 236 · function

```
boost::asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_type & s,U && u)
```

AST · строки 236–240

```
237 Инициализирует — : slot_(s), target_(static_cast<U&&>(u))
239 Пустое тело функции.
```

<a id="sym-1612445"></a>

## boost::asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 243 · function

```
boost::asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_binder & other)
```

AST · строки 243–247

```
244 Инициализирует — : slot_(other.get_cancellation_slot()), target_(other.get())
246 Пустое тело функции.
```

<a id="sym-1612446"></a>

## boost::asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 250 · function

```
boost::asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_type & s,const cancellation_slot_binder & other)
```

AST · строки 250–255

```
252 Инициализирует — : slot_(s), target_(other.get())
254 Пустое тело функции.
```

<a id="sym-1612447"></a>

## boost::asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 264 · function

```
boost::asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_binder<U,OtherCancellationSlot> & other,constraint_t<is_constructible<CancellationSlot,OtherCancellationSlot>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 264–272

```
269 Инициализирует — : slot_(other.get_cancellation_slot()), target_(other.get())
271 Пустое тело функции.
```

<a id="sym-1612448"></a>

## boost::asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 281 · function

```
boost::asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_type & s,const cancellation_slot_binder<U,OtherCancellationSlot> & other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 281–287

```
284 Инициализирует — : slot_(s), target_(other.get())
286 Пустое тело функции.
```

<a id="sym-1612449"></a>

## boost::asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 290 · function

```
boost::asio::cancellation_slot_binder::cancellation_slot_binder(cancellation_slot_binder && other)
```

AST · строки 290–295

```
291 Инициализирует — : slot_(static_cast<cancellation_slot_type&&>( other.get_cancellation_slot())), target_(static_cast<T&&>(other.get()))
294 Пустое тело функции.
```

<a id="sym-1612450"></a>

## boost::asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 299 · function

```
boost::asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_type & s,cancellation_slot_binder && other)
```

AST · строки 299–304

```
301 Инициализирует — : slot_(s), target_(static_cast<T&&>(other.get()))
303 Пустое тело функции.
```

<a id="sym-1612451"></a>

## boost::asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 308 · function

```
boost::asio::cancellation_slot_binder::cancellation_slot_binder(cancellation_slot_binder<U,OtherCancellationSlot> && other,constraint_t<is_constructible<CancellationSlot,OtherCancellationSlot>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 308–317

```
313 Инициализирует — : slot_(static_cast<OtherCancellationSlot&&>( other.get_cancellation_slot())), target_(static_cast<U&&>(other.get()))
316 Пустое тело функции.
```

<a id="sym-1612452"></a>

## boost::asio::cancellation_slot_binder::cancellation_slot_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 322 · function

```
boost::asio::cancellation_slot_binder::cancellation_slot_binder(const cancellation_slot_type & s,cancellation_slot_binder<U,OtherCancellationSlot> && other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 322–328

```
325 Инициализирует — : slot_(s), target_(static_cast<U&&>(other.get()))
327 Пустое тело функции.
```

<a id="sym-1612453"></a>

## boost::asio::cancellation_slot_binder::~cancellation_slot_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 331 · function

```
boost::asio::cancellation_slot_binder::~cancellation_slot_binder()
```

AST · строки 331–333

```
332 Пустое тело функции.
```

<a id="sym-1612454"></a>

## boost::asio::cancellation_slot_binder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 336 · function

```
target_type & boost::asio::cancellation_slot_binder::get()
```

Границы Ctags · строки 336–339

```
338 Возвращает target_
```

<a id="sym-1612455"></a>

## boost::asio::cancellation_slot_binder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 342 · function

```
const target_type & boost::asio::cancellation_slot_binder::get() const
```

Границы Ctags · строки 342–345

```
344 Возвращает target_
```

<a id="sym-1612456"></a>

## boost::asio::cancellation_slot_binder::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 348 · function

```
cancellation_slot_type boost::asio::cancellation_slot_binder::get_cancellation_slot() const
```

AST · строки 348–351

```
350 Возвращает slot_
```

<a id="sym-1612457"></a>

## boost::asio::cancellation_slot_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 355 · function

```
result_of_t<T (Args...)> boost::asio::cancellation_slot_binder::operator ()(Args &&...args)
```

AST · строки 355–358

```
357 Возвращает target_(static_cast<Args&&>(args)...)
```

<a id="sym-1612458"></a>

## boost::asio::cancellation_slot_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 362 · function

```
result_of_t<T (Args...)> boost::asio::cancellation_slot_binder::operator ()(Args &&...args)
```

AST · строки 362–365

```
364 Возвращает static_cast<T&&>(target_)(static_cast<Args&&>(args)...)
```

<a id="sym-1612459"></a>

## boost::asio::cancellation_slot_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 369 · function

```
result_of_t<T (Args...)> boost::asio::cancellation_slot_binder::operator ()(Args &&...args) const
```

AST · строки 369–372

```
371 Возвращает target_(static_cast<Args&&>(args)...)
```

<a id="sym-1612460"></a>

## boost::asio::partial_cancellation_slot_binder::partial_cancellation_slot_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 391 · function

```
boost::asio::partial_cancellation_slot_binder::partial_cancellation_slot_binder(const CancellationSlot & ex)
```

AST · строки 391–394

```
392 Инициализирует — : cancellation_slot_(ex)
393 Пустое тело функции.
```

<a id="sym-1612461"></a>

## boost::asio::partial_cancellation_slot_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 401 · function

```
BOOST_ASIO_NODISCARD cancellation_slot_binder<decay_t<CompletionToken>,CancellationSlot> boost::asio::partial_cancellation_slot_binder::operator ()(CompletionToken && completion_token) const
```

AST · строки 401–405

```
403 Возвращает cancellation_slot_binder<decay_t<CompletionToken>, CancellationSlot>( static_cast<CompletionToken&&>(completion_token), cancellation_slot_)
```

<a id="sym-1612462"></a>

## boost::asio::bind_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 414 · function

```
BOOST_ASIO_NODISCARD partial_cancellation_slot_binder<CancellationSlot> boost::asio::bind_cancellation_slot(const CancellationSlot & ex)
```

AST · строки 414–417

```
416 Возвращает partial_cancellation_slot_binder<CancellationSlot>(ex)
```

<a id="sym-1612463"></a>

## boost::asio::bind_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 424 · function

```
BOOST_ASIO_NODISCARD cancellation_slot_binder<decay_t<T>,CancellationSlot> boost::asio::bind_cancellation_slot(const CancellationSlot & s,T && t)
```

AST · строки 424–428

```
426 Возвращает cancellation_slot_binder<decay_t<T>, CancellationSlot>( s, static_cast<T&&>(t))
```

<a id="sym-1612464"></a>

## boost::asio::detail::cancellation_slot_binder_completion_handler_async_result::cancellation_slot_binder_completion_handler_async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 440 · function

```
boost::asio::detail::cancellation_slot_binder_completion_handler_async_result::cancellation_slot_binder_completion_handler_async_result(T &)
```

AST · строки 440–442

```
441 Пустое тело функции.
```

<a id="sym-1612465"></a>

## boost::asio::detail::cancellation_slot_binder_completion_handler_async_result::cancellation_slot_binder_completion_handler_async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 458 · function

```
boost::asio::detail::cancellation_slot_binder_completion_handler_async_result::cancellation_slot_binder_completion_handler_async_result(typename TargetAsyncResult::completion_handler_type & handler)
```

AST · строки 458–462

```
460 Инициализирует — : target_(handler)
461 Пустое тело функции.
```

<a id="sym-1612466"></a>

## boost::asio::detail::cancellation_slot_binder_completion_handler_async_result::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 464 · function

```
decltype(target_.get ()) boost::asio::detail::cancellation_slot_binder_completion_handler_async_result::get()
```

Возвращает результат target_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает target_.get()
```

<a id="sym-1612467"></a>

## boost::asio::async_result::async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 492 · function

```
boost::asio::async_result::async_result(cancellation_slot_binder<T,CancellationSlot> & b)
```

AST · строки 492–496

```
493 Инициализирует — : detail::cancellation_slot_binder_completion_handler_async_result< async_result<T, Signature>, CancellationSlot>(b.get())
495 Пустое тело функции.
```

<a id="sym-1612468"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 504 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,const CancellationSlot & slot,Args &&...args)
```

AST · строки 504–511

```
507 Вызывает static_cast<Initiation&&>(*this)( cancellation_slot_binder<decay_t<Handler>, CancellationSlot>( slot, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1612469"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 514 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,const CancellationSlot & slot,Args &&...args) const
```

AST · строки 514–521

```
517 Вызывает static_cast<const Initiation&>(*this)( cancellation_slot_binder<decay_t<Handler>, CancellationSlot>( slot, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1612470"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 525 · function

```
decltype(async_initiate<conditional_t<is_const<remove_reference_t<RawCompletionToken>>::value,const T,T>,Signature> (declval<init_wrapper<decay_t<Initiation>>> (),token.get (),token.get_cancellation_slot (),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 525–544

```
536 Возвращает async_initiate< conditional_t< is_const<remove_reference_t<RawCompletionToken>>::value, const T, T>, Signature>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.get(), token.get_cancellation_slot(), static_cast<Args&&>(args)...)
```

<a id="sym-1612471"></a>

## boost::asio::async_result::async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 547 · prototype

```
boost::asio::async_result::async_result(const async_result &)
```

Явное объявление · строки 547–547

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612472"></a>

## boost::asio::async_result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 548 · prototype

```
async_result & boost::asio::async_result::operator =(const async_result &)
```

Явное объявление · строки 548–548

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612473"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 558 · function

```
decltype(async_initiate<Signatures...> (static_cast<Initiation &&> (initiation),cancellation_slot_binder<default_completion_token_t<associated_executor_t<Initiation>>,CancellationSlot> (token.cancellation_slot_,default_completion_token_t<associated_executor_t<Initiation>>{}),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 558–576

```
569 Возвращает async_initiate<Signatures...>( static_cast<Initiation&&>(initiation), cancellation_slot_binder< default_completion_token_t<associated_executor_t<Initiation>>, CancellationSlot>(token.cancellation_slot_, default_completion_token_t<associated_executor_t<Initiation>>{}), static_cast<Args&&>(args)...)
```

<a id="sym-1612474"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 586 · function

```
Associator<T,DefaultCandidate>::type boost::asio::associator::get(const cancellation_slot_binder<T,CancellationSlot> & b)
```

AST · строки 586–590

```
589 Возвращает Associator<T, DefaultCandidate>::get(b.get())
```

<a id="sym-1612475"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 592 · function

```
auto boost::asio::associator::get(const cancellation_slot_binder<T,CancellationSlot> & b,const DefaultCandidate & c)
```

AST · строки 592–597

```
596 Возвращает Associator<T, DefaultCandidate>::get(b.get(), c)
```

<a id="sym-1612476"></a>

## boost::asio::associated_cancellation_slot::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_cancellation_slot.hpp, строка 607 · function

```
auto boost::asio::associated_cancellation_slot::get(const cancellation_slot_binder<T,CancellationSlot> & b,const CancellationSlot1 &=CancellationSlot1 ())
```

Возвращает результат b.get_cancellation_slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–612

```
611 Возвращает b.get_cancellation_slot()
```

<a id="sym-1612477"></a>

## boost::asio::detail::executor_binder_base::executor_binder_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 162 · function

```
boost::asio::detail::executor_binder_base::executor_binder_base(E && e,U && u)
```

AST · строки 162–166

```
163 Инициализирует — : executor_(static_cast<E&&>(e)), target_(executor_arg_t(), executor_, static_cast<U&&>(u))
165 Пустое тело функции.
```

<a id="sym-1612478"></a>

## boost::asio::detail::executor_binder_base::executor_binder_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 177 · function

```
boost::asio::detail::executor_binder_base::executor_binder_base(E && e,U && u)
```

AST · строки 177–181

```
178 Инициализирует — : executor_(static_cast<E&&>(e)), target_(static_cast<U&&>(u))
180 Пустое тело функции.
```

<a id="sym-1612479"></a>

## boost::asio::executor_binder::executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 276 · function

```
boost::asio::executor_binder::executor_binder(executor_arg_t,const executor_type & e,U && u)
```

AST · строки 276–280

```
278 Инициализирует — : base_type(e, static_cast<U&&>(u))
279 Пустое тело функции.
```

<a id="sym-1612480"></a>

## boost::asio::executor_binder::executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 283 · function

```
boost::asio::executor_binder::executor_binder(const executor_binder & other)
```

AST · строки 283–286

```
284 Инициализирует — : base_type(other.get_executor(), other.get())
285 Пустое тело функции.
```

<a id="sym-1612481"></a>

## boost::asio::executor_binder::executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 289 · function

```
boost::asio::executor_binder::executor_binder(executor_arg_t,const executor_type & e,const executor_binder & other)
```

AST · строки 289–293

```
291 Инициализирует — : base_type(e, other.get())
292 Пустое тело функции.
```

<a id="sym-1612482"></a>

## boost::asio::executor_binder::executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 302 · function

```
boost::asio::executor_binder::executor_binder(const executor_binder<U,OtherExecutor> & other,constraint_t<is_constructible<Executor,OtherExecutor>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 302–307

```
305 Инициализирует — : base_type(other.get_executor(), other.get())
306 Пустое тело функции.
```

<a id="sym-1612483"></a>

## boost::asio::executor_binder::executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 316 · function

```
boost::asio::executor_binder::executor_binder(executor_arg_t,const executor_type & e,const executor_binder<U,OtherExecutor> & other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 316–321

```
319 Инициализирует — : base_type(e, other.get())
320 Пустое тело функции.
```

<a id="sym-1612484"></a>

## boost::asio::executor_binder::executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 324 · function

```
boost::asio::executor_binder::executor_binder(executor_binder && other)
```

AST · строки 324–328

```
325 Инициализирует — : base_type(static_cast<executor_type&&>(other.get_executor()), static_cast<T&&>(other.get()))
327 Пустое тело функции.
```

<a id="sym-1612485"></a>

## boost::asio::executor_binder::executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 331 · function

```
boost::asio::executor_binder::executor_binder(executor_arg_t,const executor_type & e,executor_binder && other)
```

AST · строки 331–335

```
333 Инициализирует — : base_type(e, static_cast<T&&>(other.get()))
334 Пустое тело функции.
```

<a id="sym-1612486"></a>

## boost::asio::executor_binder::executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 339 · function

```
boost::asio::executor_binder::executor_binder(executor_binder<U,OtherExecutor> && other,constraint_t<is_constructible<Executor,OtherExecutor>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 339–345

```
342 Инициализирует — : base_type(static_cast<OtherExecutor&&>(other.get_executor()), static_cast<U&&>(other.get()))
344 Пустое тело функции.
```

<a id="sym-1612487"></a>

## boost::asio::executor_binder::executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 350 · function

```
boost::asio::executor_binder::executor_binder(executor_arg_t,const executor_type & e,executor_binder<U,OtherExecutor> && other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 350–355

```
353 Инициализирует — : base_type(e, static_cast<U&&>(other.get()))
354 Пустое тело функции.
```

<a id="sym-1612488"></a>

## boost::asio::executor_binder::~executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 358 · function

```
boost::asio::executor_binder::~executor_binder()
```

AST · строки 358–360

```
359 Пустое тело функции.
```

<a id="sym-1612489"></a>

## boost::asio::executor_binder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 363 · function

```
target_type & boost::asio::executor_binder::get()
```

Границы Ctags · строки 363–366

```
365 Возвращает this->target_
```

<a id="sym-1612490"></a>

## boost::asio::executor_binder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 369 · function

```
const target_type & boost::asio::executor_binder::get() const
```

Границы Ctags · строки 369–372

```
371 Возвращает this->target_
```

<a id="sym-1612491"></a>

## boost::asio::executor_binder::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 375 · function

```
executor_type boost::asio::executor_binder::get_executor() const
```

AST · строки 375–378

```
377 Возвращает this->executor_
```

<a id="sym-1612492"></a>

## boost::asio::executor_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 382 · function

```
result_of_t<T (Args...)> boost::asio::executor_binder::operator ()(Args &&...args)
```

AST · строки 382–385

```
384 Возвращает this->target_(static_cast<Args&&>(args)...)
```

<a id="sym-1612493"></a>

## boost::asio::executor_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 389 · function

```
result_of_t<T (Args...)> boost::asio::executor_binder::operator ()(Args &&...args)
```

AST · строки 389–392

```
391 Возвращает static_cast<T&&>(this->target_)(static_cast<Args&&>(args)...)
```

<a id="sym-1612494"></a>

## boost::asio::executor_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 396 · function

```
result_of_t<T (Args...)> boost::asio::executor_binder::operator ()(Args &&...args) const
```

AST · строки 396–399

```
398 Возвращает this->target_(static_cast<Args&&>(args)...)
```

<a id="sym-1612495"></a>

## boost::asio::partial_executor_binder::partial_executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 418 · function

```
boost::asio::partial_executor_binder::partial_executor_binder(const Executor & ex)
```

AST · строки 418–421

```
419 Инициализирует — : executor_(ex)
420 Пустое тело функции.
```

<a id="sym-1612496"></a>

## boost::asio::partial_executor_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 428 · function

```
BOOST_ASIO_NODISCARD executor_binder<decay_t<CompletionToken>,Executor> boost::asio::partial_executor_binder::operator ()(CompletionToken && completion_token) const
```

AST · строки 428–432

```
430 Возвращает executor_binder<decay_t<CompletionToken>, Executor>(executor_arg_t(), static_cast<CompletionToken&&>(completion_token), executor_)
```

<a id="sym-1612497"></a>

## boost::asio::bind_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 441 · function

```
BOOST_ASIO_NODISCARD partial_executor_binder<Executor> boost::asio::bind_executor(const Executor & ex,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 441–447

```
446 Возвращает partial_executor_binder<Executor>(ex)
```

<a id="sym-1612498"></a>

## boost::asio::bind_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 452 · function

```
BOOST_ASIO_NODISCARD executor_binder<decay_t<T>,Executor> boost::asio::bind_executor(const Executor & ex,T && t,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 452–459

```
457 Возвращает executor_binder<decay_t<T>, Executor>( executor_arg_t(), ex, static_cast<T&&>(t))
```

<a id="sym-1612499"></a>

## boost::asio::bind_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 466 · function

```
BOOST_ASIO_NODISCARD partial_executor_binder<typename ExecutionContext::executor_type> boost::asio::bind_executor(ExecutionContext & ctx,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 466–473

```
471 Возвращает partial_executor_binder<typename ExecutionContext::executor_type>( ctx.get_executor())
```

<a id="sym-1612500"></a>

## boost::asio::bind_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 479 · function

```
BOOST_ASIO_NODISCARD executor_binder<decay_t<T>,typename ExecutionContext::executor_type> boost::asio::bind_executor(ExecutionContext & ctx,T && t,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 479–486

```
484 Возвращает executor_binder<decay_t<T>, typename ExecutionContext::executor_type>( executor_arg_t(), ctx.get_executor(), static_cast<T&&>(t))
```

<a id="sym-1612501"></a>

## boost::asio::detail::executor_binder_completion_handler_async_result::executor_binder_completion_handler_async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 501 · function

```
boost::asio::detail::executor_binder_completion_handler_async_result::executor_binder_completion_handler_async_result(T &)
```

AST · строки 501–503

```
502 Пустое тело функции.
```

<a id="sym-1612502"></a>

## boost::asio::detail::executor_binder_completion_handler_async_result::executor_binder_completion_handler_async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 519 · function

```
boost::asio::detail::executor_binder_completion_handler_async_result::executor_binder_completion_handler_async_result(typename TargetAsyncResult::completion_handler_type & handler)
```

AST · строки 519–523

```
521 Инициализирует — : target_(handler)
522 Пустое тело функции.
```

<a id="sym-1612503"></a>

## boost::asio::detail::executor_binder_completion_handler_async_result::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 525 · function

```
decltype(target_.get ()) boost::asio::detail::executor_binder_completion_handler_async_result::get()
```

Возвращает результат target_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–528

```
527 Возвращает target_.get()
```

<a id="sym-1612504"></a>

## boost::asio::async_result::async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 553 · function

```
boost::asio::async_result::async_result(executor_binder<T,Executor> & b)
```

AST · строки 553–557

```
554 Инициализирует — : detail::executor_binder_completion_handler_async_result< async_result<T, Signature>, Executor>(b.get())
556 Пустое тело функции.
```

<a id="sym-1612505"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 565 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,const Executor & e,Args &&...args)
```

AST · строки 565–571

```
567 Вызывает static_cast<Initiation&&>(*this)( executor_binder<decay_t<Handler>, Executor>( executor_arg_t(), e, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1612506"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 574 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,const Executor & e,Args &&...args) const
```

AST · строки 574–581

```
577 Вызывает static_cast<const Initiation&>(*this)( executor_binder<decay_t<Handler>, Executor>( executor_arg_t(), e, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1612507"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 585 · function

```
decltype(async_initiate<conditional_t<is_const<remove_reference_t<RawCompletionToken>>::value,const T,T>,Signature> (declval<init_wrapper<decay_t<Initiation>>> (),token.get (),token.get_executor (),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 585–602

```
595 Возвращает async_initiate< conditional_t< is_const<remove_reference_t<RawCompletionToken>>::value, const T, T>, Signature>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.get(), token.get_executor(), static_cast<Args&&>(args)...)
```

<a id="sym-1612508"></a>

## boost::asio::async_result::async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 605 · prototype

```
boost::asio::async_result::async_result(const async_result &)
```

Явное объявление · строки 605–605

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612509"></a>

## boost::asio::async_result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 606 · prototype

```
async_result & boost::asio::async_result::operator =(const async_result &)
```

Явное объявление · строки 606–606

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612510"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 613 · function

```
decltype(async_initiate<Signatures...> (static_cast<Initiation &&> (initiation),executor_binder<default_completion_token_t<associated_executor_t<Initiation>>,Executor> (executor_arg_t (),token.executor_,default_completion_token_t<associated_executor_t<Initiation>>{}),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 613–631

```
624 Возвращает async_initiate<Signatures...>( static_cast<Initiation&&>(initiation), executor_binder< default_completion_token_t<associated_executor_t<Initiation>>, Executor>(executor_arg_t(), token.executor_, default_completion_token_t<associated_executor_t<Initiation>>{}), static_cast<Args&&>(args)...)
```

<a id="sym-1612511"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 639 · function

```
Associator<T,DefaultCandidate>::type boost::asio::associator::get(const executor_binder<T,Executor> & b)
```

AST · строки 639–643

```
642 Возвращает Associator<T, DefaultCandidate>::get(b.get())
```

<a id="sym-1612512"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 645 · function

```
auto boost::asio::associator::get(const executor_binder<T,Executor> & b,const DefaultCandidate & c)
```

AST · строки 645–650

```
649 Возвращает Associator<T, DefaultCandidate>::get(b.get(), c)
```

<a id="sym-1612513"></a>

## boost::asio::associated_executor::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_executor.hpp, строка 658 · function

```
auto boost::asio::associated_executor::get(const executor_binder<T,Executor> & b,const Executor1 &=Executor1 ())
```

Возвращает результат b.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–663

```
662 Возвращает b.get_executor()
```

<a id="sym-1612514"></a>

## boost::asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 236 · function

```
boost::asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_type & e,U && u)
```

AST · строки 236–241

```
238 Инициализирует — : executor_(e), target_(static_cast<U&&>(u))
240 Пустое тело функции.
```

<a id="sym-1612515"></a>

## boost::asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 244 · function

```
boost::asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_binder & other)
```

AST · строки 244–248

```
245 Инициализирует — : executor_(other.get_immediate_executor()), target_(other.get())
247 Пустое тело функции.
```

<a id="sym-1612516"></a>

## boost::asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 251 · function

```
boost::asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_type & e,const immediate_executor_binder & other)
```

AST · строки 251–256

```
253 Инициализирует — : executor_(e), target_(other.get())
255 Пустое тело функции.
```

<a id="sym-1612517"></a>

## boost::asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 265 · function

```
boost::asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_binder<U,OtherExecutor> & other,constraint_t<is_constructible<Executor,OtherExecutor>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 265–272

```
269 Инициализирует — : executor_(other.get_immediate_executor()), target_(other.get())
271 Пустое тело функции.
```

<a id="sym-1612518"></a>

## boost::asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 281 · function

```
boost::asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_type & e,const immediate_executor_binder<U,OtherExecutor> & other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 281–287

```
284 Инициализирует — : executor_(e), target_(other.get())
286 Пустое тело функции.
```

<a id="sym-1612519"></a>

## boost::asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 290 · function

```
boost::asio::immediate_executor_binder::immediate_executor_binder(immediate_executor_binder && other)
```

AST · строки 290–295

```
291 Инициализирует — : executor_(static_cast<immediate_executor_type&&>( other.get_immediate_executor())), target_(static_cast<T&&>(other.get()))
294 Пустое тело функции.
```

<a id="sym-1612520"></a>

## boost::asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 299 · function

```
boost::asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_type & e,immediate_executor_binder && other)
```

AST · строки 299–304

```
301 Инициализирует — : executor_(e), target_(static_cast<T&&>(other.get()))
303 Пустое тело функции.
```

<a id="sym-1612521"></a>

## boost::asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 308 · function

```
boost::asio::immediate_executor_binder::immediate_executor_binder(immediate_executor_binder<U,OtherExecutor> && other,constraint_t<is_constructible<Executor,OtherExecutor>::value>=0,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 308–316

```
312 Инициализирует — : executor_(static_cast<OtherExecutor&&>( other.get_immediate_executor())), target_(static_cast<U&&>(other.get()))
315 Пустое тело функции.
```

<a id="sym-1612522"></a>

## boost::asio::immediate_executor_binder::immediate_executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 321 · function

```
boost::asio::immediate_executor_binder::immediate_executor_binder(const immediate_executor_type & e,immediate_executor_binder<U,OtherExecutor> && other,constraint_t<is_constructible<T,U>::value>=0)
```

AST · строки 321–327

```
324 Инициализирует — : executor_(e), target_(static_cast<U&&>(other.get()))
326 Пустое тело функции.
```

<a id="sym-1612523"></a>

## boost::asio::immediate_executor_binder::~immediate_executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 330 · function

```
boost::asio::immediate_executor_binder::~immediate_executor_binder()
```

AST · строки 330–332

```
331 Пустое тело функции.
```

<a id="sym-1612524"></a>

## boost::asio::immediate_executor_binder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 335 · function

```
target_type & boost::asio::immediate_executor_binder::get()
```

Границы Ctags · строки 335–338

```
337 Возвращает target_
```

<a id="sym-1612525"></a>

## boost::asio::immediate_executor_binder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 341 · function

```
const target_type & boost::asio::immediate_executor_binder::get() const
```

Границы Ctags · строки 341–344

```
343 Возвращает target_
```

<a id="sym-1612526"></a>

## boost::asio::immediate_executor_binder::get_immediate_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 347 · function

```
immediate_executor_type boost::asio::immediate_executor_binder::get_immediate_executor() const
```

AST · строки 347–350

```
349 Возвращает executor_
```

<a id="sym-1612527"></a>

## boost::asio::immediate_executor_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 354 · function

```
result_of_t<T (Args...)> boost::asio::immediate_executor_binder::operator ()(Args &&...args)
```

AST · строки 354–357

```
356 Возвращает target_(static_cast<Args&&>(args)...)
```

<a id="sym-1612528"></a>

## boost::asio::immediate_executor_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 361 · function

```
result_of_t<T (Args...)> boost::asio::immediate_executor_binder::operator ()(Args &&...args)
```

AST · строки 361–364

```
363 Возвращает static_cast<T&&>(target_)(static_cast<Args&&>(args)...)
```

<a id="sym-1612529"></a>

## boost::asio::immediate_executor_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 368 · function

```
result_of_t<T (Args...)> boost::asio::immediate_executor_binder::operator ()(Args &&...args) const
```

AST · строки 368–371

```
370 Возвращает target_(static_cast<Args&&>(args)...)
```

<a id="sym-1612530"></a>

## boost::asio::partial_immediate_executor_binder::partial_immediate_executor_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 390 · function

```
boost::asio::partial_immediate_executor_binder::partial_immediate_executor_binder(const Executor & ex)
```

AST · строки 390–393

```
391 Инициализирует — : executor_(ex)
392 Пустое тело функции.
```

<a id="sym-1612531"></a>

## boost::asio::partial_immediate_executor_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 400 · function

```
BOOST_ASIO_NODISCARD immediate_executor_binder<decay_t<CompletionToken>,Executor> boost::asio::partial_immediate_executor_binder::operator ()(CompletionToken && completion_token) const
```

AST · строки 400–404

```
402 Возвращает immediate_executor_binder<decay_t<CompletionToken>, Executor>( static_cast<CompletionToken&&>(completion_token), executor_)
```

<a id="sym-1612532"></a>

## boost::asio::bind_immediate_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 413 · function

```
BOOST_ASIO_NODISCARD partial_immediate_executor_binder<Executor> boost::asio::bind_immediate_executor(const Executor & ex)
```

AST · строки 413–416

```
415 Возвращает partial_immediate_executor_binder<Executor>(ex)
```

<a id="sym-1612533"></a>

## boost::asio::bind_immediate_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 422 · function

```
BOOST_ASIO_NODISCARD immediate_executor_binder<decay_t<T>,Executor> boost::asio::bind_immediate_executor(const Executor & e,T && t)
```

AST · строки 422–427

```
424 Возвращает immediate_executor_binder< decay_t<T>, Executor>( e, static_cast<T&&>(t))
```

<a id="sym-1612534"></a>

## boost::asio::detail::immediate_executor_binder_completion_handler_async_result::immediate_executor_binder_completion_handler_async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 438 · function

```
boost::asio::detail::immediate_executor_binder_completion_handler_async_result::immediate_executor_binder_completion_handler_async_result(T &)
```

AST · строки 438–440

```
439 Пустое тело функции.
```

<a id="sym-1612535"></a>

## boost::asio::detail::immediate_executor_binder_completion_handler_async_result::immediate_executor_binder_completion_handler_async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 458 · function

```
boost::asio::detail::immediate_executor_binder_completion_handler_async_result::immediate_executor_binder_completion_handler_async_result(typename TargetAsyncResult::completion_handler_type & handler)
```

AST · строки 458–462

```
460 Инициализирует — : target_(handler)
461 Пустое тело функции.
```

<a id="sym-1612536"></a>

## boost::asio::detail::immediate_executor_binder_completion_handler_async_result::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 464 · function

```
decltype(target_.get ()) boost::asio::detail::immediate_executor_binder_completion_handler_async_result::get()
```

Возвращает результат target_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает target_.get()
```

<a id="sym-1612537"></a>

## boost::asio::async_result::async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 495 · function

```
boost::asio::async_result::async_result(immediate_executor_binder<T,Executor> & b)
```

AST · строки 495–499

```
496 Инициализирует — : detail::immediate_executor_binder_completion_handler_async_result< async_result<T, Signature>, Executor>(b.get())
498 Пустое тело функции.
```

<a id="sym-1612538"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 507 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,const Executor & e,Args &&...args)
```

AST · строки 507–514

```
509 Вызывает static_cast<Initiation&&>(*this)( immediate_executor_binder< decay_t<Handler>, Executor>( e, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1612539"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 517 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,const Executor & e,Args &&...args) const
```

AST · строки 517–525

```
520 Вызывает static_cast<const Initiation&>(*this)( immediate_executor_binder< decay_t<Handler>, Executor>( e, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1612540"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 529 · function

```
decltype(async_initiate<conditional_t<is_const<remove_reference_t<RawCompletionToken>>::value,const T,T>,Signature> (declval<init_wrapper<decay_t<Initiation>>> (),token.get (),token.get_immediate_executor (),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 529–548

```
540 Возвращает async_initiate< conditional_t< is_const<remove_reference_t<RawCompletionToken>>::value, const T, T>, Signature>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.get(), token.get_immediate_executor(), static_cast<Args&&>(args)...)
```

<a id="sym-1612541"></a>

## boost::asio::async_result::async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 551 · prototype

```
boost::asio::async_result::async_result(const async_result &)
```

Явное объявление · строки 551–551

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612542"></a>

## boost::asio::async_result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 552 · prototype

```
async_result & boost::asio::async_result::operator =(const async_result &)
```

Явное объявление · строки 552–552

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612543"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 561 · function

```
decltype(async_initiate<Signatures...> (static_cast<Initiation &&> (initiation),immediate_executor_binder<default_completion_token_t<associated_executor_t<Initiation>>,Executor> (token.executor_,default_completion_token_t<associated_executor_t<Initiation>>{}),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 561–579

```
572 Возвращает async_initiate<Signatures...>( static_cast<Initiation&&>(initiation), immediate_executor_binder< default_completion_token_t<associated_executor_t<Initiation>>, Executor>(token.executor_, default_completion_token_t<associated_executor_t<Initiation>>{}), static_cast<Args&&>(args)...)
```

<a id="sym-1612544"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 589 · function

```
Associator<T,DefaultCandidate>::type boost::asio::associator::get(const immediate_executor_binder<T,Executor> & b)
```

AST · строки 589–593

```
592 Возвращает Associator<T, DefaultCandidate>::get(b.get())
```

<a id="sym-1612545"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 595 · function

```
auto boost::asio::associator::get(const immediate_executor_binder<T,Executor> & b,const DefaultCandidate & c)
```

AST · строки 595–600

```
599 Возвращает Associator<T, DefaultCandidate>::get(b.get(), c)
```

<a id="sym-1612546"></a>

## boost::asio::associated_immediate_executor::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/bind_immediate_executor.hpp, строка 610 · function

```
auto boost::asio::associated_immediate_executor::get(const immediate_executor_binder<T,Executor> & b,const Executor1 &=Executor1 ())
```

Возвращает результат b.get_immediate_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–615

```
614 Возвращает b.get_immediate_executor()
```

<a id="sym-1612547"></a>

## boost::asio::detail::span_memfns_base::subspan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 62 · prototype

```
void boost::asio::detail::span_memfns_base::subspan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1612548"></a>

## boost::asio::detail::subspan_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 76 · prototype

```
char (&)[2] boost::asio::detail::subspan_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1612549"></a>

## boost::asio::detail::subspan_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 79 · prototype

```
char boost::asio::detail::subspan_memfn_helper(span_memfns_check<void (span_memfns_base::*)(),& span_memfns_derived<T>::subspan> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1612550"></a>

## boost::asio::mutable_buffer::mutable_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 120 · function

```
boost::asio::mutable_buffer::mutable_buffer()
```

AST · строки 120–124

```
121 Инициализирует — : data_(0), size_(0)
123 Пустое тело функции.
```

<a id="sym-1612551"></a>

## boost::asio::mutable_buffer::mutable_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 127 · function

```
boost::asio::mutable_buffer::mutable_buffer(void * data,std::size_t size)
```

AST · строки 127–131

```
128 Инициализирует — : data_(data), size_(size)
130 Пустое тело функции.
```

<a id="sym-1612552"></a>

## boost::asio::mutable_buffer::mutable_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 136 · function

```
boost::asio::mutable_buffer::mutable_buffer(const Span<T,Extent> & span,constraint_t<!is_const<T>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<sizeof (T)==1,defaulted_constraint>=defaulted_constraint (),constraint_t<detail::has_subspan_memfn<Span<T,Extent>>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 136–159

```
156 Инициализирует — : data_(span.data()), size_(span.size())
158 Пустое тело функции.
```

<a id="sym-1612553"></a>

## boost::asio::mutable_buffer::mutable_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 162 · function

```
boost::asio::mutable_buffer::mutable_buffer(void * data,std::size_t size,boost::asio::detail::function<void ()> debug_check)
```

AST · строки 162–168

```
164 Инициализирует — : data_(data), size_(size), debug_check_(debug_check)
167 Пустое тело функции.
```

<a id="sym-1612554"></a>

## boost::asio::mutable_buffer::get_debug_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 170 · function

```
const boost::asio::detail::function<void ()> & boost::asio::mutable_buffer::get_debug_check() const
```

Границы Ctags · строки 170–173

```
172 Возвращает debug_check_
```

<a id="sym-1612555"></a>

## boost::asio::mutable_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 177 · function

```
void * boost::asio::mutable_buffer::data() const
```

AST · строки 177–184

```
179 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING)
180   Если (size_ && debug_check_)
181     Вызывает debug_check_()
183 Возвращает data_
```

<a id="sym-1612556"></a>

## boost::asio::mutable_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 187 · function

```
std::size_t boost::asio::mutable_buffer::size() const
```

AST · строки 187–190

```
189 Возвращает size_
```

<a id="sym-1612557"></a>

## boost::asio::mutable_buffer::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 193 · function

```
mutable_buffer & boost::asio::mutable_buffer::operator +=(std::size_t n)
```

Границы Ctags · строки 193–199

```
195 Объявляет — std::size_t offset = n < size_ ? n : size_;
196 Записывает в data_ значение static_cast<char*>(data_) + offset
197 Обновляет size_ операцией -= с offset
198 Возвращает *this
```

<a id="sym-1612558"></a>

## boost::asio::const_buffer::const_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 233 · function

```
boost::asio::const_buffer::const_buffer()
```

AST · строки 233–237

```
234 Инициализирует — : data_(0), size_(0)
236 Пустое тело функции.
```

<a id="sym-1612559"></a>

## boost::asio::const_buffer::const_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 240 · function

```
boost::asio::const_buffer::const_buffer(const void * data,std::size_t size)
```

AST · строки 240–244

```
241 Инициализирует — : data_(data), size_(size)
243 Пустое тело функции.
```

<a id="sym-1612560"></a>

## boost::asio::const_buffer::const_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 247 · function

```
boost::asio::const_buffer::const_buffer(const mutable_buffer & b)
```

Границы Ctags · строки 247–254

```
253 Пустое тело функции.
```

<a id="sym-1612561"></a>

## boost::asio::const_buffer::const_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 259 · function

```
boost::asio::const_buffer::const_buffer(const Span<T,Extent> & span,constraint_t<sizeof (T)==1,defaulted_constraint>=defaulted_constraint (),constraint_t<detail::has_subspan_memfn<Span<T,Extent>>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 259–278

```
275 Инициализирует — : data_(span.data()), size_(span.size())
277 Пустое тело функции.
```

<a id="sym-1612562"></a>

## boost::asio::const_buffer::const_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 281 · function

```
boost::asio::const_buffer::const_buffer(const void * data,std::size_t size,boost::asio::detail::function<void ()> debug_check)
```

AST · строки 281–287

```
283 Инициализирует — : data_(data), size_(size), debug_check_(debug_check)
286 Пустое тело функции.
```

<a id="sym-1612563"></a>

## boost::asio::const_buffer::get_debug_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 289 · function

```
const boost::asio::detail::function<void ()> & boost::asio::const_buffer::get_debug_check() const
```

Границы Ctags · строки 289–292

```
291 Возвращает debug_check_
```

<a id="sym-1612564"></a>

## boost::asio::const_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 296 · function

```
const void * boost::asio::const_buffer::data() const
```

AST · строки 296–303

```
298 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING)
299   Если (size_ && debug_check_)
300     Вызывает debug_check_()
302 Возвращает data_
```

<a id="sym-1612565"></a>

## boost::asio::const_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 306 · function

```
std::size_t boost::asio::const_buffer::size() const
```

AST · строки 306–309

```
308 Возвращает size_
```

<a id="sym-1612566"></a>

## boost::asio::const_buffer::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 312 · function

```
const_buffer & boost::asio::const_buffer::operator +=(std::size_t n)
```

Границы Ctags · строки 312–318

```
314 Объявляет — std::size_t offset = n < size_ ? n : size_;
315 Записывает в data_ значение static_cast<const char*>(data_) + offset
316 Обновляет size_ операцией -= с offset
317 Возвращает *this
```

<a id="sym-1612567"></a>

## boost::asio::null_buffers::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 342 · function

```
const_iterator boost::asio::null_buffers::begin() const
```

Применяет унарный оператор & к buf_ и возвращает результат.

AST · строки 342–345

```
344 Возвращает &buf_
```

<a id="sym-1612568"></a>

## boost::asio::null_buffers::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 348 · function

```
const_iterator boost::asio::null_buffers::end() const
```

Применяет унарный оператор & к buf_ и возвращает результат.

AST · строки 348–351

```
350 Возвращает &buf_
```

<a id="sym-1612569"></a>

## boost::asio::buffer_sequence_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 366 · function

```
const mutable_buffer * boost::asio::buffer_sequence_begin(const MutableBuffer & b,constraint_t<is_convertible<const MutableBuffer *,const mutable_buffer * >::value>=0)
```

AST · строки 366–372

```
371 Возвращает static_cast<const mutable_buffer*>(detail::addressof(b))
```

<a id="sym-1612570"></a>

## boost::asio::buffer_sequence_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 376 · function

```
const const_buffer * boost::asio::buffer_sequence_begin(const ConstBuffer & b,constraint_t<is_convertible<const ConstBuffer *,const const_buffer * >::value>=0)
```

AST · строки 376–382

```
381 Возвращает static_cast<const const_buffer*>(detail::addressof(b))
```

<a id="sym-1612571"></a>

## boost::asio::buffer_sequence_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 386 · function

```
const ConvertibleToBuffer * boost::asio::buffer_sequence_begin(const ConvertibleToBuffer & b,constraint_t<!is_convertible<const ConvertibleToBuffer *,const mutable_buffer * >::value>=0,constraint_t<!is_convertible<const ConvertibleToBuffer *,const const_buffer * >::value>=0,constraint_t<is_convertible<ConvertibleToBuffer,mutable_buffer>::value||is_convertible<ConvertibleToBuffer,const_buffer>::value>=0)
```

Возвращает результат detail::addressof с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–400

```
399 Возвращает detail::addressof(b)
```

<a id="sym-1612572"></a>

## boost::asio::buffer_sequence_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 404 · function

```
auto boost::asio::buffer_sequence_begin(C & c,constraint_t<!is_convertible<const C *,const mutable_buffer * >::value>=0,constraint_t<!is_convertible<const C *,const const_buffer * >::value>=0,constraint_t<!is_convertible<C,mutable_buffer>::value>=0,constraint_t<!is_convertible<C,const_buffer>::value>=0)
```

Возвращает результат c.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–419

```
418 Возвращает c.begin()
```

<a id="sym-1612573"></a>

## boost::asio::buffer_sequence_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 423 · function

```
auto boost::asio::buffer_sequence_begin(const C & c,constraint_t<!is_convertible<const C *,const mutable_buffer * >::value>=0,constraint_t<!is_convertible<const C *,const const_buffer * >::value>=0,constraint_t<!is_convertible<C,mutable_buffer>::value>=0,constraint_t<!is_convertible<C,const_buffer>::value>=0)
```

Возвращает результат c.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–438

```
437 Возвращает c.begin()
```

<a id="sym-1612574"></a>

## boost::asio::buffer_sequence_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 451 · function

```
const mutable_buffer * boost::asio::buffer_sequence_end(const MutableBuffer & b,constraint_t<is_convertible<const MutableBuffer *,const mutable_buffer * >::value>=0)
```

AST · строки 451–457

```
456 Возвращает static_cast<const mutable_buffer*>(detail::addressof(b)) + 1
```

<a id="sym-1612575"></a>

## boost::asio::buffer_sequence_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 461 · function

```
const const_buffer * boost::asio::buffer_sequence_end(const ConstBuffer & b,constraint_t<is_convertible<const ConstBuffer *,const const_buffer * >::value>=0)
```

AST · строки 461–467

```
466 Возвращает static_cast<const const_buffer*>(detail::addressof(b)) + 1
```

<a id="sym-1612576"></a>

## boost::asio::buffer_sequence_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 471 · function

```
const ConvertibleToBuffer * boost::asio::buffer_sequence_end(const ConvertibleToBuffer & b,constraint_t<!is_convertible<const ConvertibleToBuffer *,const mutable_buffer * >::value>=0,constraint_t<!is_convertible<const ConvertibleToBuffer *,const const_buffer * >::value>=0,constraint_t<is_convertible<ConvertibleToBuffer,mutable_buffer>::value||is_convertible<ConvertibleToBuffer,const_buffer>::value>=0)
```

AST · строки 471–485

```
484 Возвращает detail::addressof(b) + 1
```

<a id="sym-1612577"></a>

## boost::asio::buffer_sequence_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 489 · function

```
auto boost::asio::buffer_sequence_end(C & c,constraint_t<!is_convertible<const C *,const mutable_buffer * >::value>=0,constraint_t<!is_convertible<const C *,const const_buffer * >::value>=0,constraint_t<!is_convertible<C,mutable_buffer>::value>=0,constraint_t<!is_convertible<C,const_buffer>::value>=0)
```

Возвращает результат c.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–504

```
503 Возвращает c.end()
```

<a id="sym-1612578"></a>

## boost::asio::buffer_sequence_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 508 · function

```
auto boost::asio::buffer_sequence_end(const C & c,constraint_t<!is_convertible<const C *,const mutable_buffer * >::value>=0,constraint_t<!is_convertible<const C *,const const_buffer * >::value>=0,constraint_t<!is_convertible<C,mutable_buffer>::value>=0,constraint_t<!is_convertible<C,const_buffer>::value>=0)
```

Возвращает результат c.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–523

```
522 Возвращает c.end()
```

<a id="sym-1612579"></a>

## boost::asio::detail::buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 542 · function

```
std::size_t boost::asio::detail::buffer_size(one_buffer,Iterator begin,Iterator)
```

AST · строки 542–546

```
545 Возвращает const_buffer(*begin).size()
```

<a id="sym-1612580"></a>

## boost::asio::detail::buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 549 · function

```
std::size_t boost::asio::detail::buffer_size(multiple_buffers,Iterator begin,Iterator end)
```

AST · строки 549–562

```
552 Объявляет — std::size_t total_buffer_size = 0;
554 Объявляет — Iterator iter = begin;
555 Цикл — for (; iter != end; ++iter)
557   Объявляет — const_buffer b(*iter);
558   Обновляет total_buffer_size операцией += с b.size()
561 Возвращает total_buffer_size
```

<a id="sym-1612581"></a>

## boost::asio::buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 585 · function

```
std::size_t boost::asio::buffer_size(const BufferSequence & b)
```

AST · строки 585–591

```
587 Возвращает detail::buffer_size( detail::buffer_sequence_cardinality<BufferSequence>(), boost::asio::buffer_sequence_begin(b), boost::asio::buffer_sequence_end(b))
```

<a id="sym-1612582"></a>

## boost::asio::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 597 · function

```
mutable_buffer boost::asio::operator +(const mutable_buffer & b,std::size_t n)
```

AST с фрагментами · строки 597–608

```
600 Объявляет — std::size_t offset = n < b.size() ? n : b.size();
601 Объявляет — char* new_data = static_cast<char*>(b.data()) + offset;
602 Объявляет — std::size_t new_size = b.size() - offset;
603 Возвращает mutable_buffer(new_data, new_size #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , b.get_debug_check() #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-1612583"></a>

## boost::asio::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 614 · function

```
mutable_buffer boost::asio::operator +(std::size_t n,const mutable_buffer & b)
```

AST · строки 614–618

```
617 Возвращает b + n
```

<a id="sym-1612584"></a>

## boost::asio::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 624 · function

```
const_buffer boost::asio::operator +(const const_buffer & b,std::size_t n)
```

AST с фрагментами · строки 624–635

```
627 Объявляет — std::size_t offset = n < b.size() ? n : b.size();
628 Объявляет — const char* new_data = static_cast<const char*>(b.data()) + offset;
629 Объявляет — std::size_t new_size = b.size() - offset;
630 Возвращает const_buffer(new_data, new_size #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , b.get_debug_check() #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-1612585"></a>

## boost::asio::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 641 · function

```
const_buffer boost::asio::operator +(std::size_t n,const const_buffer & b)
```

AST · строки 641–645

```
644 Возвращает b + n
```

<a id="sym-1612586"></a>

## boost::asio::detail::buffer_debug_check::buffer_debug_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 654 · function

```
boost::asio::detail::buffer_debug_check::buffer_debug_check(Iterator iter)
```

AST · строки 654–657

```
655 Инициализирует — : iter_(iter)
656 Пустое тело функции.
```

<a id="sym-1612587"></a>

## boost::asio::detail::buffer_debug_check::~buffer_debug_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 659 · function

```
boost::asio::detail::buffer_debug_check::~buffer_debug_check()
```

AST · строки 659–667

```
661 Ветка препроцессора — #if defined(BOOST_ASIO_MSVC) && (BOOST_ASIO_MSVC == 1400)
665   Записывает в iter_ значение Iterator()
```

<a id="sym-1612588"></a>

## boost::asio::detail::buffer_debug_check::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 669 · function

```
void boost::asio::detail::buffer_debug_check::operator ()()
```

AST · строки 669–672

```
671 Операция — (void)*iter_
```

<a id="sym-1612589"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 867 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(const mutable_buffer & b)
```

Возвращает результат mutable_buffer с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 867–871

```
870 Возвращает mutable_buffer(b)
```

<a id="sym-1612590"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 880 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(const mutable_buffer & b,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 880–892

```
884 Возвращает mutable_buffer( mutable_buffer(b.data(), b.size() < max_size_in_bytes ? b.size() : max_size_in_bytes #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , b.get_debug_check() #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING ))
```

<a id="sym-1612591"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 898 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const const_buffer & b)
```

Возвращает результат const_buffer с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–902

```
901 Возвращает const_buffer(b)
```

<a id="sym-1612592"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 911 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const const_buffer & b,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 911–922

```
915 Возвращает const_buffer(b.data(), b.size() < max_size_in_bytes ? b.size() : max_size_in_bytes #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , b.get_debug_check() #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-1612593"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 928 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(void * data,std::size_t size_in_bytes)
```

Возвращает результат mutable_buffer с аргументами data, size_in_bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–932

```
931 Возвращает mutable_buffer(data, size_in_bytes)
```

<a id="sym-1612594"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 938 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const void * data,std::size_t size_in_bytes)
```

Возвращает результат const_buffer с аргументами data, size_in_bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–942

```
941 Возвращает const_buffer(data, size_in_bytes)
```

<a id="sym-1612595"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 952 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(PodType (& data)[N])
```

AST · строки 952–956

```
955 Возвращает mutable_buffer(data, N * sizeof(PodType))
```

<a id="sym-1612596"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 966 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(PodType (& data)[N],std::size_t max_size_in_bytes)
```

AST · строки 966–973

```
970 Возвращает mutable_buffer(data, N * sizeof(PodType) < max_size_in_bytes ? N * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-1612597"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 983 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const PodType (& data)[N])
```

AST · строки 983–987

```
986 Возвращает const_buffer(data, N * sizeof(PodType))
```

<a id="sym-1612598"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 997 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const PodType (& data)[N],std::size_t max_size_in_bytes)
```

AST · строки 997–1004

```
1001 Возвращает const_buffer(data, N * sizeof(PodType) < max_size_in_bytes ? N * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-1612599"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1014 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(boost::array<PodType,N> & data)
```

AST · строки 1014–1019

```
1017 Возвращает mutable_buffer( data.c_array(), data.size() * sizeof(PodType))
```

<a id="sym-1612600"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1029 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(boost::array<PodType,N> & data,std::size_t max_size_in_bytes)
```

AST · строки 1029–1036

```
1033 Возвращает mutable_buffer(data.c_array(), data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-1612601"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1046 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(boost::array<const PodType,N> & data)
```

AST · строки 1046–1050

```
1049 Возвращает const_buffer(data.data(), data.size() * sizeof(PodType))
```

<a id="sym-1612602"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1060 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(boost::array<const PodType,N> & data,std::size_t max_size_in_bytes)
```

AST · строки 1060–1067

```
1064 Возвращает const_buffer(data.data(), data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-1612603"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1077 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const boost::array<PodType,N> & data)
```

AST · строки 1077–1081

```
1080 Возвращает const_buffer(data.data(), data.size() * sizeof(PodType))
```

<a id="sym-1612604"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1091 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const boost::array<PodType,N> & data,std::size_t max_size_in_bytes)
```

AST · строки 1091–1098

```
1095 Возвращает const_buffer(data.data(), data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-1612605"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1108 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(std::array<PodType,N> & data)
```

AST · строки 1108–1112

```
1111 Возвращает mutable_buffer(data.data(), data.size() * sizeof(PodType))
```

<a id="sym-1612606"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1122 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(std::array<PodType,N> & data,std::size_t max_size_in_bytes)
```

AST · строки 1122–1129

```
1126 Возвращает mutable_buffer(data.data(), data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-1612607"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1139 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(std::array<const PodType,N> & data)
```

AST · строки 1139–1143

```
1142 Возвращает const_buffer(data.data(), data.size() * sizeof(PodType))
```

<a id="sym-1612608"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1153 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(std::array<const PodType,N> & data,std::size_t max_size_in_bytes)
```

AST · строки 1153–1160

```
1157 Возвращает const_buffer(data.data(), data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-1612609"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1170 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const std::array<PodType,N> & data)
```

AST · строки 1170–1174

```
1173 Возвращает const_buffer(data.data(), data.size() * sizeof(PodType))
```

<a id="sym-1612610"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1184 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const std::array<PodType,N> & data,std::size_t max_size_in_bytes)
```

AST · строки 1184–1191

```
1188 Возвращает const_buffer(data.data(), data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes)
```

<a id="sym-1612611"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1204 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(std::vector<PodType,Allocator> & data)
```

AST с фрагментами · строки 1204–1215

```
1207 Возвращает mutable_buffer( data.size() ? &data[0] : 0, data.size() * sizeof(PodType) #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::vector<PodType, Allocator>::iterator >(data.begin()) #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-1612612"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1228 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(std::vector<PodType,Allocator> & data,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 1228–1241

```
1232 Возвращает mutable_buffer(data.size() ? &data[0] : 0, data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::vector<PodType, Allocator>::iterator >(data.begin()) #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-1612613"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1254 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const std::vector<PodType,Allocator> & data)
```

AST с фрагментами · строки 1254–1265

```
1257 Возвращает const_buffer( data.size() ? &data[0] : 0, data.size() * sizeof(PodType) #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::vector<PodType, Allocator>::const_iterator >(data.begin()) #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-1612614"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1278 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const std::vector<PodType,Allocator> & data,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 1278–1291

```
1282 Возвращает const_buffer(data.size() ? &data[0] : 0, data.size() * sizeof(PodType) < max_size_in_bytes ? data.size() * sizeof(PodType) : max_size_in_bytes #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::vector<PodType, Allocator>::const_iterator >(data.begin()) #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-1612615"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1302 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(std::basic_string<Elem,Traits,Allocator> & data)
```

AST с фрагментами · строки 1302–1313

```
1305 Возвращает mutable_buffer(data.size() ? &data[0] : 0, data.size() * sizeof(Elem) #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::basic_string<Elem, Traits, Allocator>::iterator >(data.begin()) #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-1612616"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1326 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(std::basic_string<Elem,Traits,Allocator> & data,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 1326–1339

```
1330 Возвращает mutable_buffer(data.size() ? &data[0] : 0, data.size() * sizeof(Elem) < max_size_in_bytes ? data.size() * sizeof(Elem) : max_size_in_bytes #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::basic_string<Elem, Traits, Allocator>::iterator >(data.begin()) #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-1612617"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1349 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const std::basic_string<Elem,Traits,Allocator> & data)
```

AST с фрагментами · строки 1349–1359

```
1352 Возвращает const_buffer(data.data(), data.size() * sizeof(Elem) #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::basic_string<Elem, Traits, Allocator>::const_iterator >(data.begin()) #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-1612618"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1372 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const std::basic_string<Elem,Traits,Allocator> & data,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 1372–1385

```
1376 Возвращает const_buffer(data.data(), data.size() * sizeof(Elem) < max_size_in_bytes ? data.size() * sizeof(Elem) : max_size_in_bytes #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename std::basic_string<Elem, Traits, Allocator>::const_iterator >(data.begin()) #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-1612619"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1396 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(basic_string_view<Elem,Traits> data)
```

AST с фрагментами · строки 1396–1407

```
1399 Возвращает const_buffer(data.size() ? &data[0] : 0, data.size() * sizeof(Elem) #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename basic_string_view<Elem, Traits>::iterator >(data.begin()) #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-1612620"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1417 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(basic_string_view<Elem,Traits> data,std::size_t max_size_in_bytes)
```

AST с фрагментами · строки 1417–1430

```
1421 Возвращает const_buffer(data.size() ? &data[0] : 0, data.size() * sizeof(Elem) < max_size_in_bytes ? data.size() * sizeof(Elem) : max_size_in_bytes #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , detail::buffer_debug_check< typename basic_string_view<Elem, Traits>::iterator >(data.begin()) #endif // BOOST_ASIO_ENABLE_BUFFER_DEBUGGING )
```

<a id="sym-1612621"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1443 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(T & data,constraint_t<is_contiguous_iterator<typename T::iterator>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,const_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,mutable_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_const<remove_reference_t<typename std::iterator_traits<typename T::iterator>::reference>>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1443–1469

```
1466 Возвращает mutable_buffer( data.size() ? detail::to_address(data.begin()) : 0, data.size() * sizeof(typename T::value_type))
```

<a id="sym-1612622"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1481 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(T & data,std::size_t max_size_in_bytes,constraint_t<is_contiguous_iterator<typename T::iterator>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,const_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,mutable_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_const<remove_reference_t<typename std::iterator_traits<typename T::iterator>::reference>>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1481–1508

```
1504 Возвращает mutable_buffer( data.size() ? detail::to_address(data.begin()) : 0, data.size() * sizeof(typename T::value_type) < max_size_in_bytes ? data.size() * sizeof(typename T::value_type) : max_size_in_bytes)
```

<a id="sym-1612623"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1518 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(T & data,constraint_t<is_contiguous_iterator<typename T::iterator>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,const_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,mutable_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<is_const<remove_reference_t<typename std::iterator_traits<typename T::iterator>::reference>>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1518–1544

```
1541 Возвращает const_buffer( data.size() ? detail::to_address(data.begin()) : 0, data.size() * sizeof(typename T::value_type))
```

<a id="sym-1612624"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1556 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(T & data,std::size_t max_size_in_bytes,constraint_t<is_contiguous_iterator<typename T::iterator>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,const_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,mutable_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<is_const<remove_reference_t<typename std::iterator_traits<typename T::iterator>::reference>>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1556–1583

```
1579 Возвращает const_buffer( data.size() ? detail::to_address(data.begin()) : 0, data.size() * sizeof(typename T::value_type) < max_size_in_bytes ? data.size() * sizeof(typename T::value_type) : max_size_in_bytes)
```

<a id="sym-1612625"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1593 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const T & data,constraint_t<is_contiguous_iterator<typename T::const_iterator>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,const_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,mutable_buffer>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1593–1611

```
1608 Возвращает const_buffer( data.size() ? detail::to_address(data.begin()) : 0, data.size() * sizeof(typename T::value_type))
```

<a id="sym-1612626"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1623 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const T & data,std::size_t max_size_in_bytes,constraint_t<is_contiguous_iterator<typename T::const_iterator>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,const_buffer>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<!is_convertible<T,mutable_buffer>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1623–1642

```
1638 Возвращает const_buffer( data.size() ? detail::to_address(data.begin()) : 0, data.size() * sizeof(typename T::value_type) < max_size_in_bytes ? data.size() * sizeof(typename T::value_type) : max_size_in_bytes)
```

<a id="sym-1612627"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1650 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(const Span<T,Extent> & span,constraint_t<!is_const<T>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<sizeof (T)==1,defaulted_constraint>=defaulted_constraint (),constraint_t<detail::has_subspan_memfn<Span<T,Extent>>::value,defaulted_constraint>=defaulted_constraint ())
```

Возвращает результат mutable_buffer с аргументами span. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1650–1673

```
1672 Возвращает mutable_buffer(span)
```

<a id="sym-1612628"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1685 · function

```
BOOST_ASIO_NODISCARD mutable_buffer boost::asio::buffer(const Span<T,Extent> & span,std::size_t max_size_in_bytes,constraint_t<!is_const<T>::value,defaulted_constraint>=defaulted_constraint (),constraint_t<sizeof (T)==1,defaulted_constraint>=defaulted_constraint (),constraint_t<detail::has_subspan_memfn<Span<T,Extent>>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1685–1709

```
1708 Возвращает buffer(mutable_buffer(span), max_size_in_bytes)
```

<a id="sym-1612629"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1717 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const Span<const T,Extent> & span,constraint_t<sizeof (T)==1,defaulted_constraint>=defaulted_constraint (),constraint_t<detail::has_subspan_memfn<Span<const T,Extent>>::value,defaulted_constraint>=defaulted_constraint ())
```

Возвращает результат const_buffer с аргументами span. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1717–1736

```
1735 Возвращает const_buffer(span)
```

<a id="sym-1612630"></a>

## boost::asio::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1748 · function

```
BOOST_ASIO_NODISCARD const_buffer boost::asio::buffer(const Span<const T,Extent> & span,std::size_t max_size_in_bytes,constraint_t<sizeof (T)==1,defaulted_constraint>=defaulted_constraint (),constraint_t<detail::has_subspan_memfn<Span<const T,Extent>>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 1748–1768

```
1767 Возвращает buffer(const_buffer(span), max_size_in_bytes)
```

<a id="sym-1612631"></a>

## boost::asio::dynamic_string_buffer::dynamic_string_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1800 · function

```
boost::asio::dynamic_string_buffer::dynamic_string_buffer(std::basic_string<Elem,Traits,Allocator> & s,std::size_t maximum_size=(std::numeric_limits<std::size_t>::max)())
```

AST · строки 1800–1809

```
1803 Инициализирует — : string_(s), #if !defined(BOOST_ASIO_NO_DYNAMIC_BUFFER_V1) size_((std::numeric_limits<std::size_t>::max)()), #endif // !defined(BOOST_ASIO_NO_DYNAMIC_BUFFER_V1) max_size_(maximum_size)
1808 Пустое тело функции.
```

<a id="sym-1612632"></a>

## boost::asio::dynamic_string_buffer::dynamic_string_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1812 · function

```
boost::asio::dynamic_string_buffer::dynamic_string_buffer(const dynamic_string_buffer & other)
```

Границы Ctags · строки 1812–1819

```
1818 Пустое тело функции.
```

<a id="sym-1612633"></a>

## boost::asio::dynamic_string_buffer::dynamic_string_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1822 · function

```
boost::asio::dynamic_string_buffer::dynamic_string_buffer(dynamic_string_buffer && other)
```

Границы Ctags · строки 1822–1829

```
1828 Пустое тело функции.
```

<a id="sym-1612634"></a>

## boost::asio::dynamic_string_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1838 · function

```
std::size_t boost::asio::dynamic_string_buffer::size() const
```

AST · строки 1838–1845

```
1840 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_DYNAMIC_BUFFER_V1)
1841   Если (size_ != (std::numeric_limits<std::size_t>::max)())
1842     Возвращает size_
1844 Возвращает (std::min)(string_.size(), max_size())
```

<a id="sym-1612635"></a>

## boost::asio::dynamic_string_buffer::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1851 · function

```
std::size_t boost::asio::dynamic_string_buffer::max_size() const
```

AST · строки 1851–1854

```
1853 Возвращает max_size_
```

<a id="sym-1612636"></a>

## boost::asio::dynamic_string_buffer::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1862 · function

```
std::size_t boost::asio::dynamic_string_buffer::capacity() const
```

AST · строки 1862–1865

```
1864 Возвращает (std::min)(string_.capacity(), max_size())
```

<a id="sym-1612637"></a>

## boost::asio::dynamic_string_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1878 · function

```
const_buffers_type boost::asio::dynamic_string_buffer::data() const
```

AST · строки 1878–1881

```
1880 Возвращает const_buffers_type(boost::asio::buffer(string_, size_))
```

<a id="sym-1612638"></a>

## boost::asio::dynamic_string_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1899 · function

```
mutable_buffers_type boost::asio::dynamic_string_buffer::data(std::size_t pos,std::size_t n)
```

AST · строки 1899–1903

```
1901 Возвращает mutable_buffers_type(boost::asio::buffer( boost::asio::buffer(string_, max_size_) + pos, n))
```

<a id="sym-1612639"></a>

## boost::asio::dynamic_string_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1917 · function

```
const_buffers_type boost::asio::dynamic_string_buffer::data(std::size_t pos,std::size_t n) const
```

AST · строки 1917–1922

```
1920 Возвращает const_buffers_type(boost::asio::buffer( boost::asio::buffer(string_, max_size_) + pos, n))
```

<a id="sym-1612640"></a>

## boost::asio::dynamic_string_buffer::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1941 · function

```
mutable_buffers_type boost::asio::dynamic_string_buffer::prepare(std::size_t n)
```

AST · строки 1941–1955

```
1943 Если (size() > max_size() || max_size() - size() < n)
1945   Объявляет — std::length_error ex("dynamic_string_buffer too long");
1946   Вызывает boost::asio::detail::throw_exception(ex)
1949 Если (size_ == (std::numeric_limits<std::size_t>::max)())
1950   Записывает в size_ значение string_.size()
1952 Вызывает string_.resize(size_ + n)
1954 Возвращает boost::asio::buffer(boost::asio::buffer(string_) + size_, n)
```

<a id="sym-1612641"></a>

## boost::asio::dynamic_string_buffer::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1970 · function

```
void boost::asio::dynamic_string_buffer::commit(std::size_t n)
```

AST · строки 1970–1974

```
1972 Обновляет size_ операцией += с (std::min)(n, string_.size() - size_)
1973 Вызывает string_.resize(size_)
```

<a id="sym-1612642"></a>

## boost::asio::dynamic_string_buffer::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 1984 · function

```
void boost::asio::dynamic_string_buffer::grow(std::size_t n)
```

AST · строки 1984–1993

```
1986 Если (size() > max_size() || max_size() - size() < n)
1988   Объявляет — std::length_error ex("dynamic_string_buffer too long");
1989   Вызывает boost::asio::detail::throw_exception(ex)
1992 Вызывает string_.resize(size() + n)
```

<a id="sym-1612643"></a>

## boost::asio::dynamic_string_buffer::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2002 · function

```
void boost::asio::dynamic_string_buffer::shrink(std::size_t n)
```

AST · строки 2002–2005

```
2004 Вызывает string_.resize(n > size() ? 0 : size() - n)
```

<a id="sym-1612644"></a>

## boost::asio::dynamic_string_buffer::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2019 · function

```
void boost::asio::dynamic_string_buffer::consume(std::size_t n)
```

AST · строки 2019–2031

```
2021 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_DYNAMIC_BUFFER_V1)
2022   Если (size_ != (std::numeric_limits<std::size_t>::max)())
2024     Объявляет — std::size_t consume_length = (std::min)(n, size_);
2025     Вызывает string_.erase(0, consume_length)
2026     Обновляет size_ операцией -= с consume_length
2027     Завершает вызов без значения
2030 Вызывает string_.erase(0, n)
```

<a id="sym-1612645"></a>

## boost::asio::dynamic_vector_buffer::dynamic_vector_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2066 · function

```
boost::asio::dynamic_vector_buffer::dynamic_vector_buffer(std::vector<Elem,Allocator> & v,std::size_t maximum_size=(std::numeric_limits<std::size_t>::max)())
```

AST · строки 2066–2075

```
2069 Инициализирует — : vector_(v), #if !defined(BOOST_ASIO_NO_DYNAMIC_BUFFER_V1) size_((std::numeric_limits<std::size_t>::max)()), #endif // !defined(BOOST_ASIO_NO_DYNAMIC_BUFFER_V1) max_size_(maximum_size)
2074 Пустое тело функции.
```

<a id="sym-1612646"></a>

## boost::asio::dynamic_vector_buffer::dynamic_vector_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2078 · function

```
boost::asio::dynamic_vector_buffer::dynamic_vector_buffer(const dynamic_vector_buffer & other)
```

Границы Ctags · строки 2078–2085

```
2084 Пустое тело функции.
```

<a id="sym-1612647"></a>

## boost::asio::dynamic_vector_buffer::dynamic_vector_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2088 · function

```
boost::asio::dynamic_vector_buffer::dynamic_vector_buffer(dynamic_vector_buffer && other)
```

Границы Ctags · строки 2088–2095

```
2094 Пустое тело функции.
```

<a id="sym-1612648"></a>

## boost::asio::dynamic_vector_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2104 · function

```
std::size_t boost::asio::dynamic_vector_buffer::size() const
```

AST · строки 2104–2111

```
2106 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_DYNAMIC_BUFFER_V1)
2107   Если (size_ != (std::numeric_limits<std::size_t>::max)())
2108     Возвращает size_
2110 Возвращает (std::min)(vector_.size(), max_size())
```

<a id="sym-1612649"></a>

## boost::asio::dynamic_vector_buffer::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2119 · function

```
std::size_t boost::asio::dynamic_vector_buffer::max_size() const
```

AST · строки 2119–2122

```
2121 Возвращает max_size_
```

<a id="sym-1612650"></a>

## boost::asio::dynamic_vector_buffer::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2132 · function

```
std::size_t boost::asio::dynamic_vector_buffer::capacity() const
```

AST · строки 2132–2135

```
2134 Возвращает (std::min)(vector_.capacity(), max_size())
```

<a id="sym-1612651"></a>

## boost::asio::dynamic_vector_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2149 · function

```
const_buffers_type boost::asio::dynamic_vector_buffer::data() const
```

AST · строки 2149–2152

```
2151 Возвращает const_buffers_type(boost::asio::buffer(vector_, size_))
```

<a id="sym-1612652"></a>

## boost::asio::dynamic_vector_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2170 · function

```
mutable_buffers_type boost::asio::dynamic_vector_buffer::data(std::size_t pos,std::size_t n)
```

AST · строки 2170–2174

```
2172 Возвращает mutable_buffers_type(boost::asio::buffer( boost::asio::buffer(vector_, max_size_) + pos, n))
```

<a id="sym-1612653"></a>

## boost::asio::dynamic_vector_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2188 · function

```
const_buffers_type boost::asio::dynamic_vector_buffer::data(std::size_t pos,std::size_t n) const
```

AST · строки 2188–2193

```
2191 Возвращает const_buffers_type(boost::asio::buffer( boost::asio::buffer(vector_, max_size_) + pos, n))
```

<a id="sym-1612654"></a>

## boost::asio::dynamic_vector_buffer::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2212 · function

```
mutable_buffers_type boost::asio::dynamic_vector_buffer::prepare(std::size_t n)
```

AST · строки 2212–2226

```
2214 Если (size () > max_size() || max_size() - size() < n)
2216   Объявляет — std::length_error ex("dynamic_vector_buffer too long");
2217   Вызывает boost::asio::detail::throw_exception(ex)
2220 Если (size_ == (std::numeric_limits<std::size_t>::max)())
2221   Записывает в size_ значение vector_.size()
2223 Вызывает vector_.resize(size_ + n)
2225 Возвращает boost::asio::buffer(boost::asio::buffer(vector_) + size_, n)
```

<a id="sym-1612655"></a>

## boost::asio::dynamic_vector_buffer::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2241 · function

```
void boost::asio::dynamic_vector_buffer::commit(std::size_t n)
```

AST · строки 2241–2245

```
2243 Обновляет size_ операцией += с (std::min)(n, vector_.size() - size_)
2244 Вызывает vector_.resize(size_)
```

<a id="sym-1612656"></a>

## boost::asio::dynamic_vector_buffer::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2255 · function

```
void boost::asio::dynamic_vector_buffer::grow(std::size_t n)
```

AST · строки 2255–2264

```
2257 Если (size() > max_size() || max_size() - size() < n)
2259   Объявляет — std::length_error ex("dynamic_vector_buffer too long");
2260   Вызывает boost::asio::detail::throw_exception(ex)
2263 Вызывает vector_.resize(size() + n)
```

<a id="sym-1612657"></a>

## boost::asio::dynamic_vector_buffer::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2273 · function

```
void boost::asio::dynamic_vector_buffer::shrink(std::size_t n)
```

AST · строки 2273–2276

```
2275 Вызывает vector_.resize(n > size() ? 0 : size() - n)
```

<a id="sym-1612658"></a>

## boost::asio::dynamic_vector_buffer::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2290 · function

```
void boost::asio::dynamic_vector_buffer::consume(std::size_t n)
```

AST · строки 2290–2302

```
2292 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_DYNAMIC_BUFFER_V1)
2293   Если (size_ != (std::numeric_limits<std::size_t>::max)())
2295     Объявляет — std::size_t consume_length = (std::min)(n, size_);
2296     Вызывает vector_.erase(vector_.begin(), vector_.begin() + consume_length)
2297     Обновляет size_ операцией -= с consume_length
2298     Завершает вызов без значения
2301 Вызывает vector_.erase(vector_.begin(), vector_.begin() + (std::min)(size(), n))
```

<a id="sym-1612659"></a>

## boost::asio::dynamic_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2325 · function

```
BOOST_ASIO_NODISCARD dynamic_string_buffer<Elem,Traits,Allocator> boost::asio::dynamic_buffer(std::basic_string<Elem,Traits,Allocator> & data)
```

AST · строки 2325–2329

```
2328 Возвращает dynamic_string_buffer<Elem, Traits, Allocator>(data)
```

<a id="sym-1612660"></a>

## boost::asio::dynamic_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2338 · function

```
BOOST_ASIO_NODISCARD dynamic_string_buffer<Elem,Traits,Allocator> boost::asio::dynamic_buffer(std::basic_string<Elem,Traits,Allocator> & data,std::size_t max_size)
```

AST · строки 2338–2343

```
2342 Возвращает dynamic_string_buffer<Elem, Traits, Allocator>(data, max_size)
```

<a id="sym-1612661"></a>

## boost::asio::dynamic_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2351 · function

```
BOOST_ASIO_NODISCARD dynamic_vector_buffer<Elem,Allocator> boost::asio::dynamic_buffer(std::vector<Elem,Allocator> & data)
```

AST · строки 2351–2355

```
2354 Возвращает dynamic_vector_buffer<Elem, Allocator>(data)
```

<a id="sym-1612662"></a>

## boost::asio::dynamic_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2363 · function

```
BOOST_ASIO_NODISCARD dynamic_vector_buffer<Elem,Allocator> boost::asio::dynamic_buffer(std::vector<Elem,Allocator> & data,std::size_t max_size)
```

AST · строки 2363–2368

```
2367 Возвращает dynamic_vector_buffer<Elem, Allocator>(data, max_size)
```

<a id="sym-1612663"></a>

## boost::asio::detail::buffer_copy_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2402 · function

```
std::size_t boost::asio::detail::buffer_copy_1(const mutable_buffer & target,const const_buffer & source)
```

AST · строки 2402–2412

```
2405 Объявляет — using namespace std;
2406 Объявляет — std::size_t target_size = target.size();
2407 Объявляет — std::size_t source_size = source.size();
2408 Объявляет — std::size_t n = target_size < source_size ? target_size : source_size;
2409 Если (n > 0)
2410   Вызывает memcpy(target.data(), source.data(), n)
2411 Возвращает n
```

<a id="sym-1612664"></a>

## boost::asio::detail::buffer_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2415 · function

```
std::size_t boost::asio::detail::buffer_copy(one_buffer,one_buffer,TargetIterator target_begin,TargetIterator,SourceIterator source_begin,SourceIterator)
```

AST · строки 2415–2420

```
2419 Возвращает (buffer_copy_1)(*target_begin, *source_begin)
```

<a id="sym-1612665"></a>

## boost::asio::detail::buffer_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2423 · function

```
std::size_t boost::asio::detail::buffer_copy(one_buffer,one_buffer,TargetIterator target_begin,TargetIterator,SourceIterator source_begin,SourceIterator,std::size_t max_bytes_to_copy)
```

AST · строки 2423–2430

```
2428 Возвращает (buffer_copy_1)(*target_begin, boost::asio::buffer(*source_begin, max_bytes_to_copy))
```

<a id="sym-1612666"></a>

## boost::asio::detail::buffer_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2433 · function

```
std::size_t boost::asio::detail::buffer_copy(one_buffer,multiple_buffers,TargetIterator target_begin,TargetIterator,SourceIterator source_begin,SourceIterator source_end,std::size_t max_bytes_to_copy=(std::numeric_limits<std::size_t>::max)())
```

AST · строки 2433–2453

```
2439 Объявляет — std::size_t total_bytes_copied = 0;
2440 Объявляет — SourceIterator source_iter = source_begin;
2442 Цикл — for (mutable_buffer target_buffer( boost::asio::buffer(*target_begin, max_bytes_to_copy)); target_buffer.size() && source_iter != source_end; ++source_iter)
2446   Объявляет — const_buffer source_buffer(*source_iter);
2447   Объявляет — std::size_t bytes_copied = (buffer_copy_1)(target_buffer, source_buffer);
2448   Обновляет total_bytes_copied операцией += с bytes_copied
2449   Обновляет target_buffer операцией += с bytes_copied
2452 Возвращает total_bytes_copied
```

<a id="sym-1612667"></a>

## boost::asio::detail::buffer_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2456 · function

```
std::size_t boost::asio::detail::buffer_copy(multiple_buffers,one_buffer,TargetIterator target_begin,TargetIterator target_end,SourceIterator source_begin,SourceIterator,std::size_t max_bytes_to_copy=(std::numeric_limits<std::size_t>::max)())
```

AST · строки 2456–2476

```
2462 Объявляет — std::size_t total_bytes_copied = 0;
2463 Объявляет — TargetIterator target_iter = target_begin;
2465 Цикл — for (const_buffer source_buffer( boost::asio::buffer(*source_begin, max_bytes_to_copy)); source_buffer.size() && target_iter != target_end; ++target_iter)
2469   Объявляет — mutable_buffer target_buffer(*target_iter);
2470   Объявляет — std::size_t bytes_copied = (buffer_copy_1)(target_buffer, source_buffer);
2471   Обновляет total_bytes_copied операцией += с bytes_copied
2472   Обновляет source_buffer операцией += с bytes_copied
2475 Возвращает total_bytes_copied
```

<a id="sym-1612668"></a>

## boost::asio::detail::buffer_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2479 · function

```
std::size_t boost::asio::detail::buffer_copy(multiple_buffers,multiple_buffers,TargetIterator target_begin,TargetIterator target_end,SourceIterator source_begin,SourceIterator source_end)
```

AST · строки 2479–2520

```
2483 Объявляет — std::size_t total_bytes_copied = 0;
2485 Объявляет — TargetIterator target_iter = target_begin;
2486 Объявляет — std::size_t target_buffer_offset = 0;
2488 Объявляет — SourceIterator source_iter = source_begin;
2489 Объявляет — std::size_t source_buffer_offset = 0;
2491 Цикл с условием — while (target_iter != target_end && source_iter != source_end)
2493   Объявляет — mutable_buffer target_buffer = mutable_buffer(*target_iter) + target_buffer_offset;
2496   Объявляет — const_buffer source_buffer = const_buffer(*source_iter) + source_buffer_offset;
2499   Объявляет — std::size_t bytes_copied = (buffer_copy_1)(target_buffer, source_buffer);
2500   Обновляет total_bytes_copied операцией += с bytes_copied
2502   Если (bytes_copied == target_buffer.size())
2504     Операция — ++target_iter
2505     Записывает в target_buffer_offset значение 0
2507   Иначе
2508     Обновляет target_buffer_offset операцией += с bytes_copied
2510   Если (bytes_copied == source_buffer.size())
2512     Операция — ++source_iter
2513     Записывает в source_buffer_offset значение 0
2515   Иначе
2516     Обновляет source_buffer_offset операцией += с bytes_copied
2519 Возвращает total_bytes_copied
```

<a id="sym-1612669"></a>

## boost::asio::detail::buffer_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2523 · function

```
std::size_t boost::asio::detail::buffer_copy(multiple_buffers,multiple_buffers,TargetIterator target_begin,TargetIterator target_end,SourceIterator source_begin,SourceIterator source_end,std::size_t max_bytes_to_copy)
```

AST · строки 2523–2568

```
2528 Объявляет — std::size_t total_bytes_copied = 0;
2530 Объявляет — TargetIterator target_iter = target_begin;
2531 Объявляет — std::size_t target_buffer_offset = 0;
2533 Объявляет — SourceIterator source_iter = source_begin;
2534 Объявляет — std::size_t source_buffer_offset = 0;
2536 Цикл с условием — while (total_bytes_copied != max_bytes_to_copy && target_iter != target_end && source_iter != source_end)
2539   Объявляет — mutable_buffer target_buffer = mutable_buffer(*target_iter) + target_buffer_offset;
2542   Объявляет — const_buffer source_buffer = const_buffer(*source_iter) + source_buffer_offset;
2545   Объявляет — std::size_t bytes_copied = (buffer_copy_1)( target_buffer, boost::asio::buffer(source_buffer, max_bytes_to_copy - total_bytes_copied));
2548   Обновляет total_bytes_copied операцией += с bytes_copied
2550   Если (bytes_copied == target_buffer.size())
2552     Операция — ++target_iter
2553     Записывает в target_buffer_offset значение 0
2555   Иначе
2556     Обновляет target_buffer_offset операцией += с bytes_copied
2558   Если (bytes_copied == source_buffer.size())
2560     Операция — ++source_iter
2561     Записывает в source_buffer_offset значение 0
2563   Иначе
2564     Обновляет source_buffer_offset операцией += с bytes_copied
2567 Возвращает total_bytes_copied
```

<a id="sym-1612670"></a>

## boost::asio::buffer_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2592 · function

```
std::size_t boost::asio::buffer_copy(const MutableBufferSequence & target,const ConstBufferSequence & source)
```

AST · строки 2592–2602

```
2595 Возвращает detail::buffer_copy( detail::buffer_sequence_cardinality<MutableBufferSequence>(), detail::buffer_sequence_cardinality<ConstBufferSequence>(), boost::asio::buffer_sequence_begin(target), boost::asio::buffer_sequence_end(target), boost::asio::buffer_sequence_begin(source), boost::asio::buffer_sequence_end(source))
```

<a id="sym-1612671"></a>

## boost::asio::buffer_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2629 · function

```
std::size_t boost::asio::buffer_copy(const MutableBufferSequence & target,const ConstBufferSequence & source,std::size_t max_bytes_to_copy)
```

AST · строки 2629–2640

```
2633 Возвращает detail::buffer_copy( detail::buffer_sequence_cardinality<MutableBufferSequence>(), detail::buffer_sequence_cardinality<ConstBufferSequence>(), boost::asio::buffer_sequence_begin(target), boost::asio::buffer_sequence_end(target), boost::asio::buffer_sequence_begin(source), boost::asio::buffer_sequence_end(source), max_bytes_to_copy)
```

<a id="sym-1612672"></a>

## boost::asio::buffer_literals::operator ""_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2864 · function

```
const_buffer boost::asio::buffer_literals::operator ""_buf(const char * data,std::size_t n)
```

Возвращает результат const_buffer с аргументами data, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2864–2867

```
2866 Возвращает const_buffer(data, n)
```

<a id="sym-1612673"></a>

## boost::asio::buffer_literals::operator ""_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer.hpp, строка 2872 · function

```
const_buffer boost::asio::buffer_literals::operator ""_buf()
```

Возвращает результат const_buffer с аргументами  +detail::literal<Chars...>::data, detail::literal<Chars...>::size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2872–2877

```
2874 Возвращает const_buffer( +detail::literal<Chars...>::data, detail::literal<Chars...>::size)
```

<a id="sym-1612674"></a>

## boost::asio::detail::buffer_registration_base::make_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 44 · function

```
mutable_registered_buffer boost::asio::detail::buffer_registration_base::make_buffer(const mutable_buffer & b,const void * scope,int index)
```

AST · строки 44–48

```
47 Возвращает mutable_registered_buffer(b, registered_buffer_id(scope, index))
```

<a id="sym-1612675"></a>

## boost::asio::buffer_registration::buffer_registration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 80 · function

```
boost::asio::buffer_registration::buffer_registration(const Executor & ex,const MutableBufferSequence & buffer_sequence,const allocator_type & alloc=allocator_type (),constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 80–94

```
86 Инициализирует — : buffer_sequence_(buffer_sequence), buffers_( BOOST_ASIO_REBIND_ALLOC(allocator_type, mutable_registered_buffer)(alloc))
91 Вызывает init_buffers(buffer_registration::get_context(ex), boost::asio::buffer_sequence_begin(buffer_sequence_), boost::asio::buffer_sequence_end(buffer_sequence_))
```

<a id="sym-1612676"></a>

## boost::asio::buffer_registration::buffer_registration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 98 · function

```
boost::asio::buffer_registration::buffer_registration(ExecutionContext & ctx,const MutableBufferSequence & buffer_sequence,const allocator_type & alloc=allocator_type (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 98–112

```
104 Инициализирует — : buffer_sequence_(buffer_sequence), buffers_( BOOST_ASIO_REBIND_ALLOC(allocator_type, mutable_registered_buffer)(alloc))
109 Вызывает init_buffers(ctx, boost::asio::buffer_sequence_begin(buffer_sequence_), boost::asio::buffer_sequence_end(buffer_sequence_))
```

<a id="sym-1612677"></a>

## boost::asio::buffer_registration::buffer_registration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 115 · function

```
boost::asio::buffer_registration::buffer_registration(buffer_registration && other)
```

AST · строки 115–123

```
116 Инициализирует — : buffer_sequence_(std::move(other.buffer_sequence_)), buffers_(std::move(other.buffers_))
119 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IO_URING)
120   Записывает в service_ значение other.service_
121   Записывает в other.service_ значение 0
```

<a id="sym-1612678"></a>

## boost::asio::buffer_registration::~buffer_registration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 126 · function

```
boost::asio::buffer_registration::~buffer_registration()
```

AST · строки 126–132

```
128 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IO_URING)
129   Если (service_)
130     Вызывает service_->unregister_buffers()
```

<a id="sym-1612679"></a>

## boost::asio::buffer_registration::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 135 · function

```
buffer_registration & boost::asio::buffer_registration::operator =(buffer_registration && other)
```

Границы Ctags · строки 135–149

```
137 Если (this != &other)
139   Записывает в buffer_sequence_ значение std::move(other.buffer_sequence_)
140   Записывает в buffers_ значение std::move(other.buffers_)
141   Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IO_URING)
142     Если (service_)
143       Вызывает service_->unregister_buffers()
144     Записывает в service_ значение other.service_
145     Записывает в other.service_ значение 0
148 Возвращает *this
```

<a id="sym-1612680"></a>

## boost::asio::buffer_registration::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 152 · function

```
std::size_t boost::asio::buffer_registration::size() const
```

Возвращает результат buffers_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает buffers_.size()
```

<a id="sym-1612681"></a>

## boost::asio::buffer_registration::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 158 · function

```
const_iterator boost::asio::buffer_registration::begin() const
```

Возвращает результат buffers_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает buffers_.begin()
```

<a id="sym-1612682"></a>

## boost::asio::buffer_registration::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 164 · function

```
const_iterator boost::asio::buffer_registration::cbegin() const
```

Возвращает результат buffers_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает buffers_.cbegin()
```

<a id="sym-1612683"></a>

## boost::asio::buffer_registration::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 170 · function

```
const_iterator boost::asio::buffer_registration::end() const
```

Возвращает результат buffers_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает buffers_.end()
```

<a id="sym-1612684"></a>

## boost::asio::buffer_registration::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 176 · function

```
const_iterator boost::asio::buffer_registration::cend() const
```

Возвращает результат buffers_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает buffers_.cend()
```

<a id="sym-1612685"></a>

## boost::asio::buffer_registration::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 182 · function

```
const mutable_registered_buffer & boost::asio::buffer_registration::operator [](std::size_t i)
```

Возвращает результат индексирования buffers_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа buffers_.

Границы Ctags · строки 182–185

```
184 Возвращает buffers_[i]
```

<a id="sym-1612686"></a>

## boost::asio::buffer_registration::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 188 · function

```
const mutable_registered_buffer & boost::asio::buffer_registration::at(std::size_t i)
```

Возвращает результат buffers_.at с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188–191

```
190 Возвращает buffers_.at(i)
```

<a id="sym-1612687"></a>

## boost::asio::buffer_registration::buffer_registration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 195 · prototype

```
boost::asio::buffer_registration::buffer_registration(const buffer_registration &)
```

Явное объявление · строки 195–195

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612688"></a>

## boost::asio::buffer_registration::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 196 · prototype

```
buffer_registration & boost::asio::buffer_registration::operator =(const buffer_registration &)
```

Явное объявление · строки 196–196

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612689"></a>

## boost::asio::buffer_registration::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 200 · function

```
execution_context & boost::asio::buffer_registration::get_context(const T & t,enable_if_t<execution::is_executor<T>::value> * =0)
```

Возвращает результат boost::asio::query с аргументами t, execution::context. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 200–204

```
203 Возвращает boost::asio::query(t, execution::context)
```

<a id="sym-1612690"></a>

## boost::asio::buffer_registration::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 208 · function

```
execution_context & boost::asio::buffer_registration::get_context(const T & t,enable_if_t<!execution::is_executor<T>::value> * =0)
```

Возвращает результат t.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 208–212

```
211 Возвращает t.context()
```

<a id="sym-1612691"></a>

## boost::asio::buffer_registration::init_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 216 · function

```
void boost::asio::buffer_registration::init_buffers(execution_context & ctx,Iterator begin,Iterator end)
```

AST · строки 216–249

```
218 Объявляет — std::size_t n = std::distance(begin, end);
219 Вызывает buffers_.resize(n)
221 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IO_URING)
222   Записывает в service_ значение &use_service<detail::io_uring_service>(ctx)
223   Объявляет — std::vector<iovec, BOOST_ASIO_REBIND_ALLOC(allocator_type, iovec)> iovecs(n, BOOST_ASIO_REBIND_ALLOC(allocator_type, iovec)( buffers_.get_allocator()));
229 Объявляет — Iterator iter = begin;
230 Цикл — for (int index = 0; iter != end; ++index, ++iter)
232   Объявляет — mutable_buffer b(*iter);
233   Объявляет — std::size_t i = static_cast<std::size_t>(index);
234   Записывает в buffers_[i] значение this->make_buffer(b, &ctx, index)
236   Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IO_URING)
237     Записывает в iovecs[i].iov_base значение buffers_[i].data()
238     Записывает в iovecs[i].iov_len значение buffers_[i].size()
242 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IO_URING)
243   Если (n > 0)
245     Вызывает service_->register_buffers(&iovecs[0], static_cast<unsigned>(iovecs.size()))
```

<a id="sym-1612692"></a>

## boost::asio::register_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 264 · function

```
BOOST_ASIO_NODISCARD buffer_registration<MutableBufferSequence> boost::asio::register_buffers(const Executor & ex,const MutableBufferSequence & buffer_sequence,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 264–271

```
270 Возвращает buffer_registration<MutableBufferSequence>(ex, buffer_sequence)
```

<a id="sym-1612693"></a>

## boost::asio::register_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 277 · function

```
BOOST_ASIO_NODISCARD buffer_registration<MutableBufferSequence,Allocator> boost::asio::register_buffers(const Executor & ex,const MutableBufferSequence & buffer_sequence,const Allocator & alloc,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 277–285

```
283 Возвращает buffer_registration<MutableBufferSequence, Allocator>( ex, buffer_sequence, alloc)
```

<a id="sym-1612694"></a>

## boost::asio::register_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 291 · function

```
BOOST_ASIO_NODISCARD buffer_registration<MutableBufferSequence> boost::asio::register_buffers(ExecutionContext & ctx,const MutableBufferSequence & buffer_sequence,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 291–298

```
297 Возвращает buffer_registration<MutableBufferSequence>(ctx, buffer_sequence)
```

<a id="sym-1612695"></a>

## boost::asio::register_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffer_registration.hpp, строка 305 · function

```
BOOST_ASIO_NODISCARD buffer_registration<MutableBufferSequence,Allocator> boost::asio::register_buffers(ExecutionContext & ctx,const MutableBufferSequence & buffer_sequence,const Allocator & alloc,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 305–313

```
311 Возвращает buffer_registration<MutableBufferSequence, Allocator>( ctx, buffer_sequence, alloc)
```

<a id="sym-1612696"></a>

## boost::asio::buffered_read_stream::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 71 · prototype

```
boost::asio::buffered_read_stream::BOOST_ASIO_STATIC_CONSTANT(std::size_t,default_buffer_size=1024)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1612697"></a>

## boost::asio::buffered_read_stream::buffered_read_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 76 · function

```
boost::asio::buffered_read_stream::buffered_read_stream(Arg && a)
```

AST · строки 76–80

```
77 Инициализирует — : next_layer_(static_cast<Arg&&>(a)), storage_(default_buffer_size)
79 Пустое тело функции.
```

<a id="sym-1612698"></a>

## boost::asio::buffered_read_stream::buffered_read_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 84 · function

```
boost::asio::buffered_read_stream::buffered_read_stream(Arg && a,std::size_t buffer_size)
```

AST · строки 84–89

```
86 Инициализирует — : next_layer_(static_cast<Arg&&>(a)), storage_(buffer_size)
88 Пустое тело функции.
```

<a id="sym-1612699"></a>

## boost::asio::buffered_read_stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 92 · function

```
next_layer_type & boost::asio::buffered_read_stream::next_layer()
```

Границы Ctags · строки 92–95

```
94 Возвращает next_layer_
```

<a id="sym-1612700"></a>

## boost::asio::buffered_read_stream::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 98 · function

```
lowest_layer_type & boost::asio::buffered_read_stream::lowest_layer()
```

Возвращает результат next_layer_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98–101

```
100 Возвращает next_layer_.lowest_layer()
```

<a id="sym-1612701"></a>

## boost::asio::buffered_read_stream::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 104 · function

```
const lowest_layer_type & boost::asio::buffered_read_stream::lowest_layer() const
```

Возвращает результат next_layer_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 104–107

```
106 Возвращает next_layer_.lowest_layer()
```

<a id="sym-1612702"></a>

## boost::asio::buffered_read_stream::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 110 · function

```
executor_type boost::asio::buffered_read_stream::get_executor()
```

AST · строки 110–113

```
112 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-1612703"></a>

## boost::asio::buffered_read_stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 116 · function

```
void boost::asio::buffered_read_stream::close()
```

Передаёт управление next_layer_.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает next_layer_.close()
```

<a id="sym-1612704"></a>

## boost::asio::buffered_read_stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 122 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::buffered_read_stream::close(boost::system::error_code & ec)
```

AST · строки 122–126

```
124 Вызывает next_layer_.close(ec)
125 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612705"></a>

## boost::asio::buffered_read_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 131 · function

```
std::size_t boost::asio::buffered_read_stream::write_some(const ConstBufferSequence & buffers)
```

Возвращает результат next_layer_.write_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает next_layer_.write_some(buffers)
```

<a id="sym-1612706"></a>

## boost::asio::buffered_read_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 139 · function

```
std::size_t boost::asio::buffered_read_stream::write_some(const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат next_layer_.write_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–143

```
142 Возвращает next_layer_.write_some(buffers, ec)
```

<a id="sym-1612707"></a>

## boost::asio::buffered_read_stream::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 154 · function

```
decltype(declval<conditional_t<true,Stream &,WriteHandler>> ().async_write_some (buffers,static_cast<WriteHandler &&> (handler))) boost::asio::buffered_read_stream::async_write_some(const ConstBufferSequence & buffers,WriteHandler && handler=default_completion_token_t<executor_type> ())
```

AST · строки 154–162

```
160 Возвращает next_layer_.async_write_some(buffers, static_cast<WriteHandler&&>(handler))
```

<a id="sym-1612708"></a>

## boost::asio::buffered_read_stream::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 166 · prototype

```
std::size_t boost::asio::buffered_read_stream::fill()
```

[Разбор связанной реализации](symbols-1618.md#sym-1617201)

Комментарий исходника

```
Fill the buffer with some data. Returns the number of bytes placed in the
buffer as a result of the operation. Throws an exception on failure.
```

<a id="sym-1612709"></a>

## boost::asio::buffered_read_stream::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 170 · prototype

```
std::size_t boost::asio::buffered_read_stream::fill(boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617202)

Комментарий исходника

```
Fill the buffer with some data. Returns the number of bytes placed in the
buffer as a result of the operation, or 0 if an error occurred.
```

<a id="sym-1612710"></a>

## boost::asio::buffered_read_stream::async_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 180 · prototype

```
decltype(async_initiate<ReadHandler,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_buffered_fill<Stream>> (),handler,declval<detail::buffered_stream_storage * > ())) boost::asio::buffered_read_stream::async_fill(ReadHandler && handler=default_completion_token_t<executor_type> ())
```

[Разбор связанной реализации](symbols-1618.md#sym-1617213)

<a id="sym-1612711"></a>

## boost::asio::buffered_read_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 191 · prototype

```
std::size_t boost::asio::buffered_read_stream::read_some(const MutableBufferSequence & buffers)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617214)

Комментарий исходника

```
Read some data from the stream. Returns the number of bytes read. Throws
an exception on failure.
```

<a id="sym-1612712"></a>

## boost::asio::buffered_read_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 196 · prototype

```
std::size_t boost::asio::buffered_read_stream::read_some(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617215)

Комментарий исходника

```
Read some data from the stream. Returns the number of bytes read or 0 if
an error occurred.
```

<a id="sym-1612713"></a>

## boost::asio::buffered_read_stream::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 208 · prototype

```
decltype(async_initiate<ReadHandler,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_buffered_read_some<Stream>> (),handler,declval<detail::buffered_stream_storage * > (),buffers)) boost::asio::buffered_read_stream::async_read_some(const MutableBufferSequence & buffers,ReadHandler && handler=default_completion_token_t<executor_type> ())
```

[Разбор связанной реализации](symbols-1618.md#sym-1617226)

<a id="sym-1612714"></a>

## boost::asio::buffered_read_stream::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 219 · prototype

```
std::size_t boost::asio::buffered_read_stream::peek(const MutableBufferSequence & buffers)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617227)

Комментарий исходника

```
Peek at the incoming data on the stream. Returns the number of bytes read.
Throws an exception on failure.
```

<a id="sym-1612715"></a>

## boost::asio::buffered_read_stream::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 224 · prototype

```
std::size_t boost::asio::buffered_read_stream::peek(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617228)

Комментарий исходника

```
Peek at the incoming data on the stream. Returns the number of bytes read,
or 0 if an error occurred.
```

<a id="sym-1612716"></a>

## boost::asio::buffered_read_stream::in_avail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 228 · function

```
std::size_t boost::asio::buffered_read_stream::in_avail()
```

Возвращает результат storage_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает storage_.size()
```

<a id="sym-1612717"></a>

## boost::asio::buffered_read_stream::in_avail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 234 · function

```
std::size_t boost::asio::buffered_read_stream::in_avail(boost::system::error_code & ec)
```

AST · строки 234–238

```
236 Записывает в ec значение boost::system::error_code()
237 Возвращает storage_.size()
```

<a id="sym-1612718"></a>

## boost::asio::buffered_read_stream::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 244 · function

```
std::size_t boost::asio::buffered_read_stream::copy(const MutableBufferSequence & buffers)
```

AST · строки 244–250

```
246 Объявляет — std::size_t bytes_copied = boost::asio::buffer_copy( buffers, storage_.data(), storage_.size());
248 Вызывает storage_.consume(bytes_copied)
249 Возвращает bytes_copied
```

<a id="sym-1612719"></a>

## boost::asio::buffered_read_stream::peek_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_read_stream.hpp, строка 256 · function

```
std::size_t boost::asio::buffered_read_stream::peek_copy(const MutableBufferSequence & buffers)
```

AST · строки 256–259

```
258 Возвращает boost::asio::buffer_copy(buffers, storage_.data(), storage_.size())
```

<a id="sym-1612720"></a>

## boost::asio::buffered_stream::buffered_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 60 · function

```
boost::asio::buffered_stream::buffered_stream(Arg && a)
```

AST · строки 60–64

```
61 Инициализирует — : inner_stream_impl_(static_cast<Arg&&>(a)), stream_impl_(inner_stream_impl_)
63 Пустое тело функции.
```

<a id="sym-1612721"></a>

## boost::asio::buffered_stream::buffered_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 68 · function

```
boost::asio::buffered_stream::buffered_stream(Arg && a,std::size_t read_buffer_size,std::size_t write_buffer_size)
```

AST · строки 68–73

```
70 Инициализирует — : inner_stream_impl_(static_cast<Arg&&>(a), write_buffer_size), stream_impl_(inner_stream_impl_, read_buffer_size)
72 Пустое тело функции.
```

<a id="sym-1612722"></a>

## boost::asio::buffered_stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 76 · function

```
next_layer_type & boost::asio::buffered_stream::next_layer()
```

Границы Ctags · строки 76–79

```
78 Возвращает stream_impl_.next_layer().next_layer()
```

<a id="sym-1612723"></a>

## boost::asio::buffered_stream::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 82 · function

```
lowest_layer_type & boost::asio::buffered_stream::lowest_layer()
```

Возвращает результат stream_impl_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–85

```
84 Возвращает stream_impl_.lowest_layer()
```

<a id="sym-1612724"></a>

## boost::asio::buffered_stream::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 88 · function

```
const lowest_layer_type & boost::asio::buffered_stream::lowest_layer() const
```

Возвращает результат stream_impl_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88–91

```
90 Возвращает stream_impl_.lowest_layer()
```

<a id="sym-1612725"></a>

## boost::asio::buffered_stream::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 94 · function

```
executor_type boost::asio::buffered_stream::get_executor()
```

AST · строки 94–97

```
96 Возвращает stream_impl_.lowest_layer().get_executor()
```

<a id="sym-1612726"></a>

## boost::asio::buffered_stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 100 · function

```
void boost::asio::buffered_stream::close()
```

Передаёт управление stream_impl_.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает stream_impl_.close()
```

<a id="sym-1612727"></a>

## boost::asio::buffered_stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 106 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::buffered_stream::close(boost::system::error_code & ec)
```

AST · строки 106–110

```
108 Вызывает stream_impl_.close(ec)
109 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612728"></a>

## boost::asio::buffered_stream::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 115 · function

```
std::size_t boost::asio::buffered_stream::flush()
```

AST · строки 115–118

```
117 Возвращает stream_impl_.next_layer().flush()
```

<a id="sym-1612729"></a>

## boost::asio::buffered_stream::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 123 · function

```
std::size_t boost::asio::buffered_stream::flush(boost::system::error_code & ec)
```

AST · строки 123–126

```
125 Возвращает stream_impl_.next_layer().flush(ec)
```

<a id="sym-1612730"></a>

## boost::asio::buffered_stream::async_flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 136 · function

```
decltype(declval<buffered_write_stream<Stream> &> ().async_flush (static_cast<WriteHandler &&> (handler))) boost::asio::buffered_stream::async_flush(WriteHandler && handler=default_completion_token_t<executor_type> ())
```

AST · строки 136–144

```
142 Возвращает stream_impl_.next_layer().async_flush( static_cast<WriteHandler&&>(handler))
```

<a id="sym-1612731"></a>

## boost::asio::buffered_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 149 · function

```
std::size_t boost::asio::buffered_stream::write_some(const ConstBufferSequence & buffers)
```

Возвращает результат stream_impl_.write_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает stream_impl_.write_some(buffers)
```

<a id="sym-1612732"></a>

## boost::asio::buffered_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 157 · function

```
std::size_t boost::asio::buffered_stream::write_some(const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат stream_impl_.write_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–161

```
160 Возвращает stream_impl_.write_some(buffers, ec)
```

<a id="sym-1612733"></a>

## boost::asio::buffered_stream::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 172 · function

```
decltype(declval<Stream &> ().async_write_some (buffers,static_cast<WriteHandler &&> (handler))) boost::asio::buffered_stream::async_write_some(const ConstBufferSequence & buffers,WriteHandler && handler=default_completion_token_t<executor_type> ())
```

AST · строки 172–180

```
178 Возвращает stream_impl_.async_write_some(buffers, static_cast<WriteHandler&&>(handler))
```

<a id="sym-1612734"></a>

## boost::asio::buffered_stream::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 184 · function

```
std::size_t boost::asio::buffered_stream::fill()
```

Возвращает результат stream_impl_.fill без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает stream_impl_.fill()
```

<a id="sym-1612735"></a>

## boost::asio::buffered_stream::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 191 · function

```
std::size_t boost::asio::buffered_stream::fill(boost::system::error_code & ec)
```

Возвращает результат stream_impl_.fill с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает stream_impl_.fill(ec)
```

<a id="sym-1612736"></a>

## boost::asio::buffered_stream::async_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 204 · function

```
decltype(declval<buffered_read_stream<buffered_write_stream<Stream>> &> ().async_fill (static_cast<ReadHandler &&> (handler))) boost::asio::buffered_stream::async_fill(ReadHandler && handler=default_completion_token_t<executor_type> ())
```

AST · строки 204–212

```
211 Возвращает stream_impl_.async_fill(static_cast<ReadHandler&&>(handler))
```

<a id="sym-1612737"></a>

## boost::asio::buffered_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 217 · function

```
std::size_t boost::asio::buffered_stream::read_some(const MutableBufferSequence & buffers)
```

Возвращает результат stream_impl_.read_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает stream_impl_.read_some(buffers)
```

<a id="sym-1612738"></a>

## boost::asio::buffered_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 225 · function

```
std::size_t boost::asio::buffered_stream::read_some(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат stream_impl_.read_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–229

```
228 Возвращает stream_impl_.read_some(buffers, ec)
```

<a id="sym-1612739"></a>

## boost::asio::buffered_stream::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 240 · function

```
decltype(declval<Stream &> ().async_read_some (buffers,static_cast<ReadHandler &&> (handler))) boost::asio::buffered_stream::async_read_some(const MutableBufferSequence & buffers,ReadHandler && handler=default_completion_token_t<executor_type> ())
```

AST · строки 240–248

```
246 Возвращает stream_impl_.async_read_some(buffers, static_cast<ReadHandler&&>(handler))
```

<a id="sym-1612740"></a>

## boost::asio::buffered_stream::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 253 · function

```
std::size_t boost::asio::buffered_stream::peek(const MutableBufferSequence & buffers)
```

Возвращает результат stream_impl_.peek с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает stream_impl_.peek(buffers)
```

<a id="sym-1612741"></a>

## boost::asio::buffered_stream::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 261 · function

```
std::size_t boost::asio::buffered_stream::peek(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат stream_impl_.peek с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–265

```
264 Возвращает stream_impl_.peek(buffers, ec)
```

<a id="sym-1612742"></a>

## boost::asio::buffered_stream::in_avail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 268 · function

```
std::size_t boost::asio::buffered_stream::in_avail()
```

Возвращает результат stream_impl_.in_avail без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает stream_impl_.in_avail()
```

<a id="sym-1612743"></a>

## boost::asio::buffered_stream::in_avail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_stream.hpp, строка 274 · function

```
std::size_t boost::asio::buffered_stream::in_avail(boost::system::error_code & ec)
```

Возвращает результат stream_impl_.in_avail с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает stream_impl_.in_avail(ec)
```

<a id="sym-1612744"></a>

## boost::asio::buffered_write_stream::BOOST_ASIO_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 71 · prototype

```
boost::asio::buffered_write_stream::BOOST_ASIO_STATIC_CONSTANT(std::size_t,default_buffer_size=1024)
```

[Одноимённые определения макроса](macros.md#macro-51)

<a id="sym-1612745"></a>

## boost::asio::buffered_write_stream::buffered_write_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 76 · function

```
boost::asio::buffered_write_stream::buffered_write_stream(Arg && a)
```

AST · строки 76–80

```
77 Инициализирует — : next_layer_(static_cast<Arg&&>(a)), storage_(default_buffer_size)
79 Пустое тело функции.
```

<a id="sym-1612746"></a>

## boost::asio::buffered_write_stream::buffered_write_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 84 · function

```
boost::asio::buffered_write_stream::buffered_write_stream(Arg && a,std::size_t buffer_size)
```

AST · строки 84–89

```
86 Инициализирует — : next_layer_(static_cast<Arg&&>(a)), storage_(buffer_size)
88 Пустое тело функции.
```

<a id="sym-1612747"></a>

## boost::asio::buffered_write_stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 92 · function

```
next_layer_type & boost::asio::buffered_write_stream::next_layer()
```

Границы Ctags · строки 92–95

```
94 Возвращает next_layer_
```

<a id="sym-1612748"></a>

## boost::asio::buffered_write_stream::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 98 · function

```
lowest_layer_type & boost::asio::buffered_write_stream::lowest_layer()
```

Возвращает результат next_layer_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98–101

```
100 Возвращает next_layer_.lowest_layer()
```

<a id="sym-1612749"></a>

## boost::asio::buffered_write_stream::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 104 · function

```
const lowest_layer_type & boost::asio::buffered_write_stream::lowest_layer() const
```

Возвращает результат next_layer_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 104–107

```
106 Возвращает next_layer_.lowest_layer()
```

<a id="sym-1612750"></a>

## boost::asio::buffered_write_stream::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 110 · function

```
executor_type boost::asio::buffered_write_stream::get_executor()
```

AST · строки 110–113

```
112 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-1612751"></a>

## boost::asio::buffered_write_stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 116 · function

```
void boost::asio::buffered_write_stream::close()
```

Передаёт управление next_layer_.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает next_layer_.close()
```

<a id="sym-1612752"></a>

## boost::asio::buffered_write_stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 122 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::buffered_write_stream::close(boost::system::error_code & ec)
```

AST · строки 122–126

```
124 Вызывает next_layer_.close(ec)
125 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1612753"></a>

## boost::asio::buffered_write_stream::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 131 · prototype

```
std::size_t boost::asio::buffered_write_stream::flush()
```

[Разбор связанной реализации](symbols-1618.md#sym-1617229)

Комментарий исходника

```
Flush all data from the buffer to the next layer. Returns the number of
bytes written to the next layer on the last write operation. Throws an
exception on failure.
```

<a id="sym-1612754"></a>

## boost::asio::buffered_write_stream::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 136 · prototype

```
std::size_t boost::asio::buffered_write_stream::flush(boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617230)

Комментарий исходника

```
Flush all data from the buffer to the next layer. Returns the number of
bytes written to the next layer on the last write operation, or 0 if an
error occurred.
```

<a id="sym-1612755"></a>

## boost::asio::buffered_write_stream::async_flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 146 · prototype

```
decltype(async_initiate<WriteHandler,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_buffered_flush<Stream>> (),handler,declval<detail::buffered_stream_storage * > ())) boost::asio::buffered_write_stream::async_flush(WriteHandler && handler=default_completion_token_t<executor_type> ())
```

[Разбор связанной реализации](symbols-1618.md#sym-1617241)

<a id="sym-1612756"></a>

## boost::asio::buffered_write_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 157 · prototype

```
std::size_t boost::asio::buffered_write_stream::write_some(const ConstBufferSequence & buffers)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617242)

Комментарий исходника

```
Write the given data to the stream. Returns the number of bytes written.
Throws an exception on failure.
```

<a id="sym-1612757"></a>

## boost::asio::buffered_write_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 162 · prototype

```
std::size_t boost::asio::buffered_write_stream::write_some(const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617243)

Комментарий исходника

```
Write the given data to the stream. Returns the number of bytes written,
or 0 if an error occurred and the error handler did not throw.
```

<a id="sym-1612758"></a>

## boost::asio::buffered_write_stream::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 174 · prototype

```
decltype(async_initiate<WriteHandler,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_buffered_write_some<Stream>> (),handler,declval<detail::buffered_stream_storage * > (),buffers)) boost::asio::buffered_write_stream::async_write_some(const ConstBufferSequence & buffers,WriteHandler && handler=default_completion_token_t<executor_type> ())
```

[Разбор связанной реализации](symbols-1618.md#sym-1617254)

<a id="sym-1612759"></a>

## boost::asio::buffered_write_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 185 · function

```
std::size_t boost::asio::buffered_write_stream::read_some(const MutableBufferSequence & buffers)
```

Возвращает результат next_layer_.read_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает next_layer_.read_some(buffers)
```

<a id="sym-1612760"></a>

## boost::asio::buffered_write_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 193 · function

```
std::size_t boost::asio::buffered_write_stream::read_some(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат next_layer_.read_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–197

```
196 Возвращает next_layer_.read_some(buffers, ec)
```

<a id="sym-1612761"></a>

## boost::asio::buffered_write_stream::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 208 · function

```
decltype(declval<conditional_t<true,Stream &,ReadHandler>> ().async_read_some (buffers,static_cast<ReadHandler &&> (handler))) boost::asio::buffered_write_stream::async_read_some(const MutableBufferSequence & buffers,ReadHandler && handler=default_completion_token_t<executor_type> ())
```

AST · строки 208–216

```
214 Возвращает next_layer_.async_read_some(buffers, static_cast<ReadHandler&&>(handler))
```

<a id="sym-1612762"></a>

## boost::asio::buffered_write_stream::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 221 · function

```
std::size_t boost::asio::buffered_write_stream::peek(const MutableBufferSequence & buffers)
```

Возвращает результат next_layer_.peek с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает next_layer_.peek(buffers)
```

<a id="sym-1612763"></a>

## boost::asio::buffered_write_stream::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 229 · function

```
std::size_t boost::asio::buffered_write_stream::peek(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат next_layer_.peek с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–233

```
232 Возвращает next_layer_.peek(buffers, ec)
```

<a id="sym-1612764"></a>

## boost::asio::buffered_write_stream::in_avail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 236 · function

```
std::size_t boost::asio::buffered_write_stream::in_avail()
```

Возвращает результат next_layer_.in_avail без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает next_layer_.in_avail()
```

<a id="sym-1612765"></a>

## boost::asio::buffered_write_stream::in_avail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 242 · function

```
std::size_t boost::asio::buffered_write_stream::in_avail(boost::system::error_code & ec)
```

Возвращает результат next_layer_.in_avail с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает next_layer_.in_avail(ec)
```

<a id="sym-1612766"></a>

## boost::asio::buffered_write_stream::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffered_write_stream.hpp, строка 251 · prototype

```
std::size_t boost::asio::buffered_write_stream::copy(const ConstBufferSequence & buffers)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617255)

Комментарий исходника

```
Copy data into the internal buffer from the specified source buffer.
Returns the number of bytes copied.
```

<a id="sym-1612767"></a>

## boost::asio::buffers_iterator::buffers_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 137 · function

```
boost::asio::buffers_iterator::buffers_iterator()
```

AST · строки 137–145

```
138 Инициализирует — : current_buffer_(), current_buffer_position_(0), begin_(), current_(), end_(), position_(0)
144 Пустое тело функции.
```

<a id="sym-1612768"></a>

## boost::asio::buffers_iterator::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 148 · function

```
buffers_iterator boost::asio::buffers_iterator::begin(const BufferSequence & buffers)
```

Границы Ctags · строки 148–165

```
153 Объявляет — buffers_iterator new_iter;
154 Записывает в new_iter.begin_ значение boost::asio::buffer_sequence_begin(buffers)
155 Записывает в new_iter.current_ значение boost::asio::buffer_sequence_begin(buffers)
156 Записывает в new_iter.end_ значение boost::asio::buffer_sequence_end(buffers)
157 Цикл с условием — while (new_iter.current_ != new_iter.end_)
159   Записывает в new_iter.current_buffer_ значение *new_iter.current_
160   Если (new_iter.current_buffer_.size() > 0)
161     Выходит из ближайшего цикла или switch — break;
162   Операция — ++new_iter.current_
164 Возвращает new_iter
```

<a id="sym-1612769"></a>

## boost::asio::buffers_iterator::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 168 · function

```
buffers_iterator boost::asio::buffers_iterator::end(const BufferSequence & buffers)
```

Границы Ctags · строки 168–184

```
173 Объявляет — buffers_iterator new_iter;
174 Записывает в new_iter.begin_ значение boost::asio::buffer_sequence_begin(buffers)
175 Записывает в new_iter.current_ значение boost::asio::buffer_sequence_begin(buffers)
176 Записывает в new_iter.end_ значение boost::asio::buffer_sequence_end(buffers)
177 Цикл с условием — while (new_iter.current_ != new_iter.end_)
179   Объявляет — buffer_type buffer = *new_iter.current_;
180   Обновляет new_iter.position_ операцией += с buffer.size()
181   Операция — ++new_iter.current_
183 Возвращает new_iter
```

<a id="sym-1612770"></a>

## boost::asio::buffers_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 187 · function

```
reference boost::asio::buffers_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает dereference()
```

<a id="sym-1612771"></a>

## boost::asio::buffers_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 193 · function

```
pointer boost::asio::buffers_iterator::operator ->() const
```

AST · строки 193–196

```
195 Возвращает &dereference()
```

<a id="sym-1612772"></a>

## boost::asio::buffers_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 199 · function

```
reference boost::asio::buffers_iterator::operator [](std::ptrdiff_t difference) const
```

AST · строки 199–204

```
201 Объявляет — buffers_iterator tmp(*this);
202 Вызывает tmp.advance(difference)
203 Возвращает *tmp
```

<a id="sym-1612773"></a>

## boost::asio::buffers_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 207 · function

```
buffers_iterator & boost::asio::buffers_iterator::operator ++()
```

Границы Ctags · строки 207–211

```
209 Вызывает increment()
210 Возвращает *this
```

<a id="sym-1612774"></a>

## boost::asio::buffers_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 214 · function

```
buffers_iterator boost::asio::buffers_iterator::operator ++(int)
```

AST · строки 214–219

```
216 Объявляет — buffers_iterator tmp(*this);
217 Операция — ++*this
218 Возвращает tmp
```

<a id="sym-1612775"></a>

## boost::asio::buffers_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 222 · function

```
buffers_iterator & boost::asio::buffers_iterator::operator --()
```

Границы Ctags · строки 222–226

```
224 Вызывает decrement()
225 Возвращает *this
```

<a id="sym-1612776"></a>

## boost::asio::buffers_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 229 · function

```
buffers_iterator boost::asio::buffers_iterator::operator --(int)
```

AST · строки 229–234

```
231 Объявляет — buffers_iterator tmp(*this);
232 Операция — --*this
233 Возвращает tmp
```

<a id="sym-1612777"></a>

## boost::asio::buffers_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 237 · function

```
buffers_iterator & boost::asio::buffers_iterator::operator +=(std::ptrdiff_t difference)
```

Границы Ctags · строки 237–241

```
239 Вызывает advance(difference)
240 Возвращает *this
```

<a id="sym-1612778"></a>

## boost::asio::buffers_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 244 · function

```
buffers_iterator & boost::asio::buffers_iterator::operator -=(std::ptrdiff_t difference)
```

Границы Ctags · строки 244–248

```
246 Вызывает advance(-difference)
247 Возвращает *this
```

<a id="sym-1612779"></a>

## boost::asio::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 251 · function

```
buffers_iterator boost::asio::operator +(const buffers_iterator & iter,std::ptrdiff_t difference)
```

AST · строки 251–257

```
254 Объявляет — buffers_iterator tmp(iter);
255 Вызывает tmp.advance(difference)
256 Возвращает tmp
```

<a id="sym-1612780"></a>

## boost::asio::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 260 · function

```
buffers_iterator boost::asio::operator +(std::ptrdiff_t difference,const buffers_iterator & iter)
```

AST · строки 260–266

```
263 Объявляет — buffers_iterator tmp(iter);
264 Вызывает tmp.advance(difference)
265 Возвращает tmp
```

<a id="sym-1612781"></a>

## boost::asio::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 269 · function

```
buffers_iterator boost::asio::operator -(const buffers_iterator & iter,std::ptrdiff_t difference)
```

AST · строки 269–275

```
272 Объявляет — buffers_iterator tmp(iter);
273 Вызывает tmp.advance(-difference)
274 Возвращает tmp
```

<a id="sym-1612782"></a>

## boost::asio::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 278 · function

```
std::ptrdiff_t boost::asio::operator -(const buffers_iterator & a,const buffers_iterator & b)
```

Возвращает результат b.distance_to с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 278–282

```
281 Возвращает b.distance_to(a)
```

<a id="sym-1612783"></a>

## boost::asio::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 285 · function

```
bool boost::asio::operator ==(const buffers_iterator & a,const buffers_iterator & b)
```

Возвращает результат a.equal с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает a.equal(b)
```

<a id="sym-1612784"></a>

## boost::asio::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 291 · function

```
bool boost::asio::operator !=(const buffers_iterator & a,const buffers_iterator & b)
```

AST · строки 291–294

```
293 Возвращает !a.equal(b)
```

<a id="sym-1612785"></a>

## boost::asio::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 297 · function

```
bool boost::asio::operator <(const buffers_iterator & a,const buffers_iterator & b)
```

AST · строки 297–300

```
299 Возвращает a.distance_to(b) > 0
```

<a id="sym-1612786"></a>

## boost::asio::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 303 · function

```
bool boost::asio::operator <=(const buffers_iterator & a,const buffers_iterator & b)
```

AST · строки 303–306

```
305 Возвращает !(b < a)
```

<a id="sym-1612787"></a>

## boost::asio::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 309 · function

```
bool boost::asio::operator >(const buffers_iterator & a,const buffers_iterator & b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 309–312

```
311 Возвращает b < a
```

<a id="sym-1612788"></a>

## boost::asio::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 315 · function

```
bool boost::asio::operator >=(const buffers_iterator & a,const buffers_iterator & b)
```

AST · строки 315–318

```
317 Возвращает !(a < b)
```

<a id="sym-1612789"></a>

## boost::asio::buffers_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 322 · function

```
reference boost::asio::buffers_iterator::dereference() const
```

AST · строки 322–326

```
324 Возвращает static_cast<pointer>( current_buffer_.data())[current_buffer_position_]
```

<a id="sym-1612790"></a>

## boost::asio::buffers_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 329 · function

```
bool boost::asio::buffers_iterator::equal(const buffers_iterator & other) const
```

Результат определяет оператор == для левого операнда position_ и правого операнда other.position_.

AST · строки 329–332

```
331 Возвращает position_ == other.position_
```

<a id="sym-1612791"></a>

## boost::asio::buffers_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 335 · function

```
void boost::asio::buffers_iterator::increment()
```

AST · строки 335–355

```
337 Вызывает BOOST_ASIO_ASSERT(current_ != end_ && "iterator out of bounds")
338 Операция — ++position_
341 Операция — ++current_buffer_position_
342 Если (current_buffer_position_ != current_buffer_.size())
343   Завершает вызов без значения
346 Операция — ++current_
347 Записывает в current_buffer_position_ значение 0
348 Цикл с условием — while (current_ != end_)
350   Записывает в current_buffer_ значение *current_
351   Если (current_buffer_.size() > 0)
352     Завершает вызов без значения
353   Операция — ++current_
```

<a id="sym-1612792"></a>

## boost::asio::buffers_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 358 · function

```
void boost::asio::buffers_iterator::decrement()
```

AST · строки 358–385

```
360 Вызывает BOOST_ASIO_ASSERT(position_ > 0 && "iterator out of bounds")
361 Операция — --position_
364 Если (current_buffer_position_ != 0)
366   Операция — --current_buffer_position_
367   Завершает вызов без значения
371 Объявляет — buffer_sequence_iterator_type iter = current_;
372 Цикл с условием — while (iter != begin_)
374   Операция — --iter
375   Объявляет — buffer_type buffer = *iter;
376   Объявляет — std::size_t buffer_size = buffer.size();
377   Если (buffer_size > 0)
379     Записывает в current_ значение iter
380     Записывает в current_buffer_ значение buffer
381     Записывает в current_buffer_position_ значение buffer_size - 1
382     Завершает вызов без значения
```

<a id="sym-1612793"></a>

## boost::asio::buffers_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 388 · function

```
void boost::asio::buffers_iterator::advance(std::ptrdiff_t n)
```

AST · строки 388–466

```
390 Если (n > 0)
392   Вызывает BOOST_ASIO_ASSERT(current_ != end_ && "iterator out of bounds")
393   Цикл — for (;;)
395     Объявляет — std::ptrdiff_t current_buffer_balance = current_buffer_.size() - current_buffer_position_;
399     Если (current_buffer_balance > n)
401       Обновляет position_ операцией += с n
402       Обновляет current_buffer_position_ операцией += с n
403       Завершает вызов без значения
407     Обновляет n операцией -= с current_buffer_balance
408     Обновляет position_ операцией += с current_buffer_balance
412     Если (++current_ == end_)
414       Вызывает BOOST_ASIO_ASSERT(n == 0 && "iterator out of bounds")
415       Записывает в current_buffer_ значение buffer_type()
416       Записывает в current_buffer_position_ значение 0
417       Завершает вызов без значения
419     Записывает в current_buffer_ значение *current_
420     Записывает в current_buffer_position_ значение 0
423 Иначе
423   Если (n < 0)
425     Объявляет — std::size_t abs_n = -n;
426     Вызывает BOOST_ASIO_ASSERT(position_ >= abs_n && "iterator out of bounds")
427     Цикл — for (;;)
430       Если (current_buffer_position_ >= abs_n)
432         Обновляет position_ операцией -= с abs_n
433         Обновляет current_buffer_position_ операцией -= с abs_n
434         Завершает вызов без значения
438       Обновляет abs_n операцией -= с current_buffer_position_
439       Обновляет position_ операцией -= с current_buffer_position_
442       Если (current_ == begin_)
444         Вызывает BOOST_ASIO_ASSERT(abs_n == 0 && "iterator out of bounds")
445         Записывает в current_buffer_position_ значение 0
446         Завершает вызов без значения
450       Объявляет — buffer_sequence_iterator_type iter = current_;
451       Цикл с условием — while (iter != begin_)
453         Операция — --iter
454         Объявляет — buffer_type buffer = *iter;
455         Объявляет — std::size_t buffer_size = buffer.size();
456         Если (buffer_size > 0)
458           Записывает в current_ значение iter
459           Записывает в current_buffer_ значение buffer
460           Записывает в current_buffer_position_ значение buffer_size
461           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1612794"></a>

## boost::asio::buffers_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 469 · function

```
std::ptrdiff_t boost::asio::buffers_iterator::distance_to(const buffers_iterator & other) const
```

AST · строки 469–472

```
471 Возвращает other.position_ - position_
```

<a id="sym-1612795"></a>

## boost::asio::buffers_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 484 · function

```
buffers_iterator<BufferSequence> boost::asio::buffers_begin(const BufferSequence & buffers)
```

AST · строки 484–488

```
487 Возвращает buffers_iterator<BufferSequence>::begin(buffers)
```

<a id="sym-1612796"></a>

## boost::asio::buffers_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/buffers_iterator.hpp, строка 492 · function

```
buffers_iterator<BufferSequence> boost::asio::buffers_end(const BufferSequence & buffers)
```

AST · строки 492–496

```
495 Возвращает buffers_iterator<BufferSequence>::end(buffers)
```

<a id="sym-1612797"></a>

## boost::asio::cancel_after_t::cancel_after_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_after.hpp, строка 43 · function

```
boost::asio::cancel_after_t::cancel_after_t(T && completion_token,const typename Clock::duration & timeout,cancellation_type_t cancel_type=cancellation_type::terminal)
```

AST · строки 43–49

```
45 Инициализирует — : token_(static_cast<T&&>(completion_token)), timeout_(timeout), cancel_type_(cancel_type)
48 Пустое тело функции.
```

<a id="sym-1612798"></a>

## boost::asio::cancel_after_timer::cancel_after_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_after.hpp, строка 71 · function

```
boost::asio::cancel_after_timer::cancel_after_timer(T && completion_token,basic_waitable_timer<Clock,WaitTraits,Executor> & timer,const typename Clock::duration & timeout,cancellation_type_t cancel_type=cancellation_type::terminal)
```

AST · строки 71–80

```
75 Инициализирует — : token_(static_cast<T&&>(completion_token)), timer_(timer), timeout_(timeout), cancel_type_(cancel_type)
79 Пустое тело функции.
```

<a id="sym-1612799"></a>

## boost::asio::partial_cancel_after::partial_cancel_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_after.hpp, строка 101 · function

```
boost::asio::partial_cancel_after::partial_cancel_after(const typename Clock::duration & timeout,cancellation_type_t cancel_type=cancellation_type::terminal)
```

AST · строки 101–106

```
103 Инициализирует — : timeout_(timeout), cancel_type_(cancel_type)
105 Пустое тело функции.
```

<a id="sym-1612800"></a>

## boost::asio::partial_cancel_after::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_after.hpp, строка 113 · function

```
BOOST_ASIO_NODISCARD cancel_after_t<decay_t<CompletionToken>,Clock,WaitTraits> boost::asio::partial_cancel_after::operator ()(CompletionToken && completion_token) const
```

AST · строки 113–118

```
115 Возвращает cancel_after_t<decay_t<CompletionToken>, Clock, WaitTraits>( static_cast<CompletionToken&&>(completion_token), timeout_, cancel_type_)
```

<a id="sym-1612801"></a>

## boost::asio::partial_cancel_after_timer::partial_cancel_after_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_after.hpp, строка 138 · function

```
boost::asio::partial_cancel_after_timer::partial_cancel_after_timer(basic_waitable_timer<Clock,WaitTraits,Executor> & timer,const typename Clock::duration & timeout,cancellation_type_t cancel_type=cancellation_type::terminal)
```

AST · строки 138–146

```
142 Инициализирует — : timer_(timer), timeout_(timeout), cancel_type_(cancel_type)
145 Пустое тело функции.
```

<a id="sym-1612802"></a>

## boost::asio::partial_cancel_after_timer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_after.hpp, строка 153 · function

```
BOOST_ASIO_NODISCARD cancel_after_timer<decay_t<CompletionToken>,Clock,WaitTraits,Executor> boost::asio::partial_cancel_after_timer::operator ()(CompletionToken && completion_token) const
```

AST · строки 153–159

```
155 Возвращает cancel_after_timer<decay_t<CompletionToken>, Clock, WaitTraits, Executor>( static_cast<CompletionToken&&>(completion_token), timeout_, cancel_type_)
```

<a id="sym-1612803"></a>

## boost::asio::cancel_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_after.hpp, строка 179 · function

```
BOOST_ASIO_NODISCARD partial_cancel_after<chrono::steady_clock> boost::asio::cancel_after(const chrono::duration<Rep,Period> & timeout,cancellation_type_t cancel_type=cancellation_type::terminal)
```

AST · строки 179–183

```
182 Возвращает partial_cancel_after<chrono::steady_clock>(timeout, cancel_type)
```

<a id="sym-1612804"></a>

## boost::asio::cancel_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_after.hpp, строка 199 · function

```
BOOST_ASIO_NODISCARD partial_cancel_after_timer<Clock,WaitTraits,Executor> boost::asio::cancel_after(basic_waitable_timer<Clock,WaitTraits,Executor> & timer,const chrono::duration<Rep,Period> & timeout,cancellation_type_t cancel_type=cancellation_type::terminal)
```

AST · строки 199–205

```
203 Возвращает partial_cancel_after_timer<Clock, WaitTraits, Executor>( timer, timeout, cancel_type)
```

<a id="sym-1612805"></a>

## boost::asio::cancel_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_after.hpp, строка 220 · function

```
BOOST_ASIO_NODISCARD cancel_after_t<decay_t<CompletionToken>,chrono::steady_clock> boost::asio::cancel_after(const chrono::duration<Rep,Period> & timeout,CompletionToken && completion_token)
```

AST · строки 220–226

```
223 Возвращает cancel_after_t<decay_t<CompletionToken>, chrono::steady_clock>( static_cast<CompletionToken&&>(completion_token), timeout, cancellation_type::terminal)
```

<a id="sym-1612806"></a>

## boost::asio::cancel_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_after.hpp, строка 241 · function

```
BOOST_ASIO_NODISCARD cancel_after_t<decay_t<CompletionToken>,chrono::steady_clock> boost::asio::cancel_after(const chrono::duration<Rep,Period> & timeout,cancellation_type_t cancel_type,CompletionToken && completion_token)
```

AST · строки 241–246

```
244 Возвращает cancel_after_t<decay_t<CompletionToken>, chrono::steady_clock>( static_cast<CompletionToken&&>(completion_token), timeout, cancel_type)
```

<a id="sym-1612807"></a>

## boost::asio::cancel_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_after.hpp, строка 262 · function

```
BOOST_ASIO_NODISCARD cancel_after_timer<decay_t<CompletionToken>,Clock,WaitTraits,Executor> boost::asio::cancel_after(basic_waitable_timer<Clock,WaitTraits,Executor> & timer,const chrono::duration<Rep,Period> & timeout,CompletionToken && completion_token)
```

AST · строки 262–270

```
266 Возвращает cancel_after_timer<decay_t<CompletionToken>, Clock, WaitTraits, Executor>( static_cast<CompletionToken&&>(completion_token), timer, timeout, cancellation_type::terminal)
```

<a id="sym-1612808"></a>

## boost::asio::cancel_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_after.hpp, строка 286 · function

```
BOOST_ASIO_NODISCARD cancel_after_timer<decay_t<CompletionToken>,chrono::steady_clock> boost::asio::cancel_after(basic_waitable_timer<Clock,WaitTraits,Executor> & timer,const chrono::duration<Rep,Period> & timeout,cancellation_type_t cancel_type,CompletionToken && completion_token)
```

AST · строки 286–294

```
290 Возвращает cancel_after_timer<decay_t<CompletionToken>, Clock, WaitTraits, Executor>( static_cast<CompletionToken&&>(completion_token), timer, timeout, cancel_type)
```

<a id="sym-1612809"></a>

## boost::asio::cancel_at_t::cancel_at_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_at.hpp, строка 42 · function

```
boost::asio::cancel_at_t::cancel_at_t(T && completion_token,const typename Clock::time_point & expiry,cancellation_type_t cancel_type=cancellation_type::terminal)
```

AST · строки 42–48

```
44 Инициализирует — : token_(static_cast<T&&>(completion_token)), expiry_(expiry), cancel_type_(cancel_type)
47 Пустое тело функции.
```

<a id="sym-1612810"></a>

## boost::asio::cancel_at_timer::cancel_at_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_at.hpp, строка 69 · function

```
boost::asio::cancel_at_timer::cancel_at_timer(T && completion_token,basic_waitable_timer<Clock,WaitTraits,Executor> & timer,const typename Clock::time_point & expiry,cancellation_type_t cancel_type=cancellation_type::terminal)
```

AST · строки 69–78

```
73 Инициализирует — : token_(static_cast<T&&>(completion_token)), timer_(timer), expiry_(expiry), cancel_type_(cancel_type)
77 Пустое тело функции.
```

<a id="sym-1612811"></a>

## boost::asio::partial_cancel_at::partial_cancel_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_at.hpp, строка 99 · function

```
boost::asio::partial_cancel_at::partial_cancel_at(const typename Clock::time_point & expiry,cancellation_type_t cancel_type=cancellation_type::terminal)
```

AST · строки 99–104

```
101 Инициализирует — : expiry_(expiry), cancel_type_(cancel_type)
103 Пустое тело функции.
```

<a id="sym-1612812"></a>

## boost::asio::partial_cancel_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_at.hpp, строка 111 · function

```
BOOST_ASIO_NODISCARD cancel_at_t<decay_t<CompletionToken>,Clock,WaitTraits> boost::asio::partial_cancel_at::operator ()(CompletionToken && completion_token) const
```

AST · строки 111–116

```
113 Возвращает cancel_at_t<decay_t<CompletionToken>, Clock, WaitTraits>( static_cast<CompletionToken&&>(completion_token), expiry_, cancel_type_)
```

<a id="sym-1612813"></a>

## boost::asio::partial_cancel_at_timer::partial_cancel_at_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_at.hpp, строка 136 · function

```
boost::asio::partial_cancel_at_timer::partial_cancel_at_timer(basic_waitable_timer<Clock,WaitTraits,Executor> & timer,const typename Clock::time_point & expiry,cancellation_type_t cancel_type=cancellation_type::terminal)
```

AST · строки 136–144

```
140 Инициализирует — : timer_(timer), expiry_(expiry), cancel_type_(cancel_type)
143 Пустое тело функции.
```

<a id="sym-1612814"></a>

## boost::asio::partial_cancel_at_timer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_at.hpp, строка 151 · function

```
BOOST_ASIO_NODISCARD cancel_at_timer<decay_t<CompletionToken>,Clock,WaitTraits,Executor> boost::asio::partial_cancel_at_timer::operator ()(CompletionToken && completion_token) const
```

AST · строки 151–157

```
153 Возвращает cancel_at_timer<decay_t<CompletionToken>, Clock, WaitTraits, Executor>( static_cast<CompletionToken&&>(completion_token), timer_, expiry_, cancel_type_)
```

<a id="sym-1612815"></a>

## boost::asio::cancel_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_at.hpp, строка 177 · function

```
BOOST_ASIO_NODISCARD partial_cancel_at<Clock> boost::asio::cancel_at(const chrono::time_point<Clock,Duration> & expiry,cancellation_type_t cancel_type=cancellation_type::terminal)
```

AST · строки 177–181

```
180 Возвращает partial_cancel_at<Clock>(expiry, cancel_type)
```

<a id="sym-1612816"></a>

## boost::asio::cancel_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_at.hpp, строка 196 · function

```
BOOST_ASIO_NODISCARD partial_cancel_at_timer<Clock,WaitTraits,Executor> boost::asio::cancel_at(basic_waitable_timer<Clock,WaitTraits,Executor> & timer,const chrono::time_point<Clock,Duration> & expiry,cancellation_type_t cancel_type=cancellation_type::terminal)
```

AST · строки 196–202

```
200 Возвращает partial_cancel_at_timer<Clock, WaitTraits, Executor>( timer, expiry, cancel_type)
```

<a id="sym-1612817"></a>

## boost::asio::cancel_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_at.hpp, строка 216 · function

```
BOOST_ASIO_NODISCARD cancel_at_t<decay_t<CompletionToken>,Clock> boost::asio::cancel_at(const chrono::time_point<Clock,Duration> & expiry,CompletionToken && completion_token)
```

AST · строки 216–222

```
219 Возвращает cancel_at_t<decay_t<CompletionToken>, Clock>( static_cast<CompletionToken&&>(completion_token), expiry, cancellation_type::terminal)
```

<a id="sym-1612818"></a>

## boost::asio::cancel_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_at.hpp, строка 236 · function

```
BOOST_ASIO_NODISCARD cancel_at_t<decay_t<CompletionToken>,Clock> boost::asio::cancel_at(const chrono::time_point<Clock,Duration> & expiry,cancellation_type_t cancel_type,CompletionToken && completion_token)
```

AST · строки 236–241

```
239 Возвращает cancel_at_t<decay_t<CompletionToken>, Clock>( static_cast<CompletionToken&&>(completion_token), expiry, cancel_type)
```

<a id="sym-1612819"></a>

## boost::asio::cancel_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_at.hpp, строка 257 · function

```
BOOST_ASIO_NODISCARD cancel_at_timer<decay_t<CompletionToken>,Clock,WaitTraits,Executor> boost::asio::cancel_at(basic_waitable_timer<Clock,WaitTraits,Executor> & timer,const chrono::time_point<Clock,Duration> & expiry,CompletionToken && completion_token)
```

AST · строки 257–264

```
261 Возвращает cancel_at_timer<decay_t<CompletionToken>, Clock, WaitTraits, Executor>( static_cast<CompletionToken&&>(completion_token), timer, expiry, cancellation_type::terminal)
```

<a id="sym-1612820"></a>

## boost::asio::cancel_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancel_at.hpp, строка 280 · function

```
BOOST_ASIO_NODISCARD cancel_at_timer<decay_t<CompletionToken>,Clock,WaitTraits,Executor> boost::asio::cancel_at(basic_waitable_timer<Clock,WaitTraits,Executor> & timer,const chrono::time_point<Clock,Duration> & expiry,cancellation_type_t cancel_type,CompletionToken && completion_token)
```

AST · строки 280–287

```
284 Возвращает cancel_at_timer<decay_t<CompletionToken>, Clock, WaitTraits, Executor>( static_cast<CompletionToken&&>(completion_token), timer, expiry, cancel_type)
```

<a id="sym-1612821"></a>

## boost::asio::detail::cancellation_handler_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 35 · prototype

```
void boost::asio::detail::cancellation_handler_base::call(cancellation_type_t)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1612822"></a>

## boost::asio::detail::cancellation_handler_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 36 · prototype

```
std::pair<void *,std::size_t> boost::asio::detail::cancellation_handler_base::destroy()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1612823"></a>

## boost::asio::detail::cancellation_handler_base::~cancellation_handler_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 39 · function

```
boost::asio::detail::cancellation_handler_base::~cancellation_handler_base()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1612824"></a>

## boost::asio::detail::cancellation_handler::cancellation_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 48 · function

```
boost::asio::detail::cancellation_handler::cancellation_handler(std::size_t size,Args &&...args)
```

AST · строки 48–52

```
49 Инициализирует — : handler_(static_cast<Args&&>(args)...), size_(size)
51 Пустое тело функции.
```

<a id="sym-1612825"></a>

## boost::asio::detail::cancellation_handler::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 54 · function

```
void boost::asio::detail::cancellation_handler::call(cancellation_type_t type)
```

Передаёт управление handler_ с аргументами type. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает handler_(type)
```

<a id="sym-1612826"></a>

## boost::asio::detail::cancellation_handler::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 59 · function

```
std::pair<void *,std::size_t> boost::asio::detail::cancellation_handler::destroy()
```

AST с фрагментами · строки 59–64

```
61 Объявляет — std::pair<void*, std::size_t> mem(this, size_);
62 Вызывает this->cancellation_handler::~cancellation_handler()
63 Возвращает mem
```

<a id="sym-1612827"></a>

## boost::asio::detail::cancellation_handler::handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 66 · function

```
Handler & boost::asio::detail::cancellation_handler::handler()
```

Границы Ctags · строки 66–69

```
68 Возвращает handler_
```

<a id="sym-1612828"></a>

## boost::asio::detail::cancellation_handler::~cancellation_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 72 · function

```
boost::asio::detail::cancellation_handler::~cancellation_handler()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-1612829"></a>

## boost::asio::cancellation_signal::cancellation_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 88 · function

```
boost::asio::cancellation_signal::cancellation_signal()
```

AST · строки 88–91

```
89 Инициализирует — : handler_(0)
90 Пустое тело функции.
```

<a id="sym-1612830"></a>

## boost::asio::cancellation_signal::~cancellation_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 93 · prototype

```
BOOST_ASIO_DECL boost::asio::cancellation_signal::~cancellation_signal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1612831"></a>

## boost::asio::cancellation_signal::emit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 96 · function

```
void boost::asio::cancellation_signal::emit(cancellation_type_t type)
```

AST · строки 96–100

```
98 Если (handler_)
99   Вызывает handler_->call(type)
```

<a id="sym-1612832"></a>

## boost::asio::cancellation_signal::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 107 · prototype

```
cancellation_slot boost::asio::cancellation_signal::slot()
```

[Разбор связанной реализации](symbols-1613.md#sym-1612846)

Комментарий исходника

```
The signal object must remain valid for as long the slot may be used.
Destruction of the signal invalidates the slot.
```

<a id="sym-1612833"></a>

## boost::asio::cancellation_signal::cancellation_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 110 · prototype

```
boost::asio::cancellation_signal::cancellation_signal(const cancellation_signal &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1612834"></a>

## boost::asio::cancellation_signal::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 111 · prototype

```
cancellation_signal & boost::asio::cancellation_signal::operator =(const cancellation_signal &)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1612835"></a>

## boost::asio::cancellation_slot::cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 121 · function

```
boost::asio::cancellation_slot::cancellation_slot()
```

AST · строки 121–124

```
122 Инициализирует — : handler_(0)
123 Пустое тело функции.
```

<a id="sym-1612836"></a>

## boost::asio::cancellation_slot::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 144 · function

```
CancellationHandler & boost::asio::cancellation_slot::emplace(Args &&...args)
```

Границы Ctags · строки 144–157

```
146 Операция — typedef detail::cancellation_handler<CancellationHandler> cancellation_handler_type;
148 Объявляет — auto_delete_helper del = { prepare_memory( sizeof(cancellation_handler_type), alignof(CancellationHandler)) };
151 Объявляет — cancellation_handler_type* handler_obj = new (del.mem.first) cancellation_handler_type( del.mem.second, static_cast<Args&&>(args)...);
154 Записывает в del.mem.first значение 0
155 Записывает в *handler_ значение handler_obj
156 Возвращает handler_obj->handler()
```

<a id="sym-1612837"></a>

## boost::asio::cancellation_slot::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 173 · function

```
decay_t<CancellationHandler> & boost::asio::cancellation_slot::assign(CancellationHandler && handler)
```

Границы Ctags · строки 173–177

```
175 Возвращает this->emplace<decay_t<CancellationHandler>>( static_cast<CancellationHandler&&>(handler))
```

<a id="sym-1612838"></a>

## boost::asio::cancellation_slot::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 183 · prototype

```
BOOST_ASIO_DECL void boost::asio::cancellation_slot::clear()
```

Комментарий исходника

```
Destroys any existing handler in the slot.
```

<a id="sym-1612839"></a>

## boost::asio::cancellation_slot::is_connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 186 · function

```
bool boost::asio::cancellation_slot::is_connected() const
```

Результат определяет оператор != для левого операнда handler_ и правого операнда 0.

AST · строки 186–189

```
188 Возвращает handler_ != 0
```

<a id="sym-1612840"></a>

## boost::asio::cancellation_slot::has_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 192 · function

```
bool boost::asio::cancellation_slot::has_handler() const
```

AST · строки 192–195

```
194 Возвращает handler_ != 0 && *handler_ != 0
```

<a id="sym-1612841"></a>

## boost::asio::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 198 · function

```
bool boost::asio::operator ==(const cancellation_slot & lhs,const cancellation_slot & rhs)
```

Результат определяет оператор == для левого операнда lhs.handler_ и правого операнда rhs.handler_.

AST · строки 198–202

```
201 Возвращает lhs.handler_ == rhs.handler_
```

<a id="sym-1612842"></a>

## boost::asio::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 205 · function

```
bool boost::asio::operator !=(const cancellation_slot & lhs,const cancellation_slot & rhs)
```

Результат определяет оператор != для левого операнда lhs.handler_ и правого операнда rhs.handler_.

AST · строки 205–209

```
208 Возвращает lhs.handler_ != rhs.handler_
```

<a id="sym-1612843"></a>

## boost::asio::cancellation_slot::cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 214 · function

```
boost::asio::cancellation_slot::cancellation_slot(int,detail::cancellation_handler_base ** handler)
```

AST · строки 214–218

```
216 Инициализирует — : handler_(handler)
217 Пустое тело функции.
```

<a id="sym-1612844"></a>

## boost::asio::cancellation_slot::prepare_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 220 · prototype

```
BOOST_ASIO_DECL std::pair<void *,std::size_t> boost::asio::cancellation_slot::prepare_memory(std::size_t size,std::size_t align)
```

Реализация для этой записи пока не установлена.

<a id="sym-1612845"></a>

## boost::asio::cancellation_slot::auto_delete_helper::~auto_delete_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 227 · prototype

```
BOOST_ASIO_DECL boost::asio::cancellation_slot::auto_delete_helper::~auto_delete_helper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1612846"></a>

## boost::asio::cancellation_signal::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_signal.hpp, строка 233 · function

```
cancellation_slot boost::asio::cancellation_signal::slot()
```

Возвращает результат cancellation_slot с аргументами 0, &handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает cancellation_slot(0, &handler_)
```

<a id="sym-1612847"></a>

## boost::asio::cancellation_filter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_state.hpp, строка 35 · function

```
cancellation_type_t boost::asio::cancellation_filter::operator ()(cancellation_type_t type) const
```

AST · строки 35–39

```
38 Возвращает type & Mask
```

<a id="sym-1612848"></a>

## boost::asio::cancellation_state::cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_state.hpp, строка 84 · function

```
boost::asio::cancellation_state::cancellation_state()
```

AST · строки 84–87

```
85 Инициализирует — : impl_(0)
86 Пустое тело функции.
```

<a id="sym-1612849"></a>

## boost::asio::cancellation_state::cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_state.hpp, строка 99 · function

```
boost::asio::cancellation_state::cancellation_state(CancellationSlot slot)
```

AST · строки 99–102

```
100 Инициализирует — : impl_(slot.is_connected() ? &slot.template emplace<impl<>>() : 0)
101 Пустое тело функции.
```

<a id="sym-1612850"></a>

## boost::asio::cancellation_state::cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_state.hpp, строка 123 · function

```
boost::asio::cancellation_state::cancellation_state(CancellationSlot slot,Filter filter)
```

AST · строки 123–128

```
124 Инициализирует — : impl_(slot.is_connected() ? &slot.template emplace<impl<Filter, Filter>>(filter, filter) : 0)
127 Пустое тело функции.
```

<a id="sym-1612851"></a>

## boost::asio::cancellation_state::cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_state.hpp, строка 155 · function

```
boost::asio::cancellation_state::cancellation_state(CancellationSlot slot,InFilter in_filter,OutFilter out_filter)
```

AST · строки 155–163

```
157 Инициализирует — : impl_(slot.is_connected() ? &slot.template emplace<impl<InFilter, OutFilter>>( static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter)) : 0)
162 Пустое тело функции.
```

<a id="sym-1612852"></a>

## boost::asio::cancellation_state::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_state.hpp, строка 169 · function

```
cancellation_slot boost::asio::cancellation_state::slot() const
```

AST · строки 169–172

```
171 Возвращает impl_ ? impl_->signal_.slot() : cancellation_slot()
```

<a id="sym-1612853"></a>

## boost::asio::cancellation_state::cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_state.hpp, строка 175 · function

```
cancellation_type_t boost::asio::cancellation_state::cancelled() const
```

AST · строки 175–178

```
177 Возвращает impl_ ? impl_->cancelled_ : cancellation_type_t()
```

<a id="sym-1612854"></a>

## boost::asio::cancellation_state::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_state.hpp, строка 181 · function

```
void boost::asio::cancellation_state::clear(cancellation_type_t mask=cancellation_type::all)
```

AST · строки 181–186

```
184 Если (impl_)
185   Обновляет impl_->cancelled_ операцией &= с ~mask
```

<a id="sym-1612855"></a>

## boost::asio::cancellation_state::impl_base::impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_state.hpp, строка 191 · function

```
boost::asio::cancellation_state::impl_base::impl_base()
```

AST · строки 191–194

```
192 Инициализирует — : cancelled_()
193 Пустое тело функции.
```

<a id="sym-1612856"></a>

## boost::asio::cancellation_state::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_state.hpp, строка 205 · function

```
boost::asio::cancellation_state::impl::impl()
```

AST · строки 205–209

```
206 Инициализирует — : in_filter_(), out_filter_()
208 Пустое тело функции.
```

<a id="sym-1612857"></a>

## boost::asio::cancellation_state::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_state.hpp, строка 211 · function

```
boost::asio::cancellation_state::impl::impl(InFilter in_filter,OutFilter out_filter)
```

AST · строки 211–215

```
212 Инициализирует — : in_filter_(static_cast<InFilter&&>(in_filter)), out_filter_(static_cast<OutFilter&&>(out_filter))
214 Пустое тело функции.
```

<a id="sym-1612858"></a>

## boost::asio::cancellation_state::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_state.hpp, строка 217 · function

```
void boost::asio::cancellation_state::impl::operator ()(cancellation_type_t in)
```

AST · строки 217–223

```
219 Записывает в this->cancelled_ значение in_filter_(in)
220 Объявляет — cancellation_type_t out = out_filter_(this->cancelled_);
221 Если (out != cancellation_type::none)
222   Вызывает this->signal_.emit(out)
```

<a id="sym-1612859"></a>

## boost::asio::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_type.hpp, строка 74 · function

```
bool boost::asio::operator !(cancellation_type_t x)
```

AST · строки 74–77

```
76 Возвращает static_cast<unsigned int>(x) == 0
```

<a id="sym-1612860"></a>

## boost::asio::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_type.hpp, строка 83 · function

```
cancellation_type_t boost::asio::operator &(cancellation_type_t x,cancellation_type_t y)
```

AST · строки 83–88

```
86 Возвращает static_cast<cancellation_type_t>( static_cast<unsigned int>(x) & static_cast<unsigned int>(y))
```

<a id="sym-1612861"></a>

## boost::asio::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_type.hpp, строка 94 · function

```
cancellation_type_t boost::asio::operator |(cancellation_type_t x,cancellation_type_t y)
```

AST · строки 94–99

```
97 Возвращает static_cast<cancellation_type_t>( static_cast<unsigned int>(x) | static_cast<unsigned int>(y))
```

<a id="sym-1612862"></a>

## boost::asio::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_type.hpp, строка 105 · function

```
cancellation_type_t boost::asio::operator ^(cancellation_type_t x,cancellation_type_t y)
```

AST · строки 105–110

```
108 Возвращает static_cast<cancellation_type_t>( static_cast<unsigned int>(x) ^ static_cast<unsigned int>(y))
```

<a id="sym-1612863"></a>

## boost::asio::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_type.hpp, строка 116 · function

```
cancellation_type_t boost::asio::operator ~(cancellation_type_t x)
```

AST · строки 116–119

```
118 Возвращает static_cast<cancellation_type_t>(~static_cast<unsigned int>(x))
```

<a id="sym-1612864"></a>

## boost::asio::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_type.hpp, строка 125 · function

```
cancellation_type_t & boost::asio::operator &=(cancellation_type_t & x,cancellation_type_t y)
```

Границы Ctags · строки 125–130

```
128 Записывает в x значение x & y
129 Возвращает x
```

<a id="sym-1612865"></a>

## boost::asio::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_type.hpp, строка 136 · function

```
cancellation_type_t & boost::asio::operator |=(cancellation_type_t & x,cancellation_type_t y)
```

Границы Ctags · строки 136–141

```
139 Записывает в x значение x | y
140 Возвращает x
```

<a id="sym-1612866"></a>

## boost::asio::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/cancellation_type.hpp, строка 147 · function

```
cancellation_type_t & boost::asio::operator ^=(cancellation_type_t & x,cancellation_type_t y)
```

Границы Ctags · строки 147–152

```
150 Записывает в x значение x ^ y
151 Возвращает x
```

<a id="sym-1612867"></a>

## boost::asio::detail::co_composed_completion::co_composed_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 95 · function

```
boost::asio::detail::co_composed_completion::co_composed_completion(U &&...u)
```

AST · строки 95–98

```
96 Инициализирует — : std::tuple<T&&...>(static_cast<U&&>(u)...)
97 Пустое тело функции.
```

<a id="sym-1612868"></a>

## boost::asio::detail::co_composed_state_return_overload::on_cancellation_complete_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 115 · function

```
void boost::asio::detail::co_composed_state_return_overload::on_cancellation_complete_with(Args...args)
```

AST · строки 115–136

```
117 Объявляет — derived_type& state = *static_cast<derived_type*>(this);
118 Записывает в state.return_value_ значение std::make_tuple(std::move(args)...)
119 Вызывает state.cancellation_on_suspend_fn( [](void* p) { auto& promise = *static_cast<promise_type*>(p); co_composed_handler_base<Executors, Handler, Return> composed_handler(promise); Handler handler(std::move(promise.state().handler_)); return_type result( std::move(std::get<return_type>(promise.state().return_value_))); co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler)); std::apply(std::move(handler), std::move(result)); })
```

<a id="sym-1612869"></a>

## boost::asio::detail::co_composed_state_return_overload::on_cancellation_complete_with::__anon7d88c1e60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 121 · function

```
boost::asio::detail::co_composed_state_return_overload::on_cancellation_complete_with::__anon7d88c1e60102(void* p)
```

Лямбда AST · строки 121–135

```
120 Захват лямбды — []
122 Объявляет — auto& promise = *static_cast<promise_type*>(p);
124 Объявляет — co_composed_handler_base<Executors, Handler, Return> composed_handler(promise);
127 Объявляет — Handler handler(std::move(promise.state().handler_));
128 Объявляет — return_type result( std::move(std::get<return_type>(promise.state().return_value_)));
131 Вызывает co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler))
134 Вызывает std::apply(std::move(handler), std::move(result))
```

<a id="sym-1612870"></a>

## boost::asio::detail::co_composed_state_default_cancellation_on_suspend_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 173 · function

```
void (*)(void *) boost::asio::detail::co_composed_state_default_cancellation_on_suspend_impl::fn()
```

Возвращает пустой указатель при каждом вызове этой реализации.

Границы Ctags · строки 173–176

```
175 Возвращает nullptr
```

<a id="sym-1612871"></a>

## boost::asio::detail::co_composed_state_default_cancellation_on_suspend_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 184 · function

```
void (*)(void *) boost::asio::detail::co_composed_state_default_cancellation_on_suspend_impl::fn()
```

Границы Ctags · строки 184–188

```
186 Возвращает co_composed_state_default_cancellation_on_suspend_impl< Executors, Handler, Return, Signatures...>::fn()
```

<a id="sym-1612872"></a>

## boost::asio::detail::co_composed_state_default_cancellation_on_suspend_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 199 · function

```
void (*)(void *) boost::asio::detail::co_composed_state_default_cancellation_on_suspend_impl::fn()
```

Границы Ctags · строки 199–225

```
201 Если ((is_constructible<Args>::value && ...))
203   Возвращает [](void* p) { auto& promise = *static_cast<promise_type*>(p); co_composed_handler_base<Executors, Handler, Return> composed_handler(promise); Handler handler(std::move(promise.state().handler_)); co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler)); std::move(handler)( boost::system::error_code(boost::asio::error::operation_aborted), Args{}...); }
220 Иначе
222   Возвращает co_composed_state_default_cancellation_on_suspend_impl< Executors, Handler, Return, Signatures...>::fn()
```

<a id="sym-1612873"></a>

## boost::asio::detail::co_composed_state_default_cancellation_on_suspend_impl::fn::__anon7d88c1e60202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 204 · function

```
boost::asio::detail::co_composed_state_default_cancellation_on_suspend_impl::fn::__anon7d88c1e60202(void* p)
```

Лямбда AST · строки 204–218

```
203 Захват лямбды — []
205 Объявляет — auto& promise = *static_cast<promise_type*>(p);
207 Объявляет — co_composed_handler_base<Executors, Handler, Return> composed_handler(promise);
210 Объявляет — Handler handler(std::move(promise.state().handler_));
212 Вызывает co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler))
215 Вызывает std::move(handler)( boost::system::error_code(boost::asio::error::operation_aborted), Args{}...)
```

<a id="sym-1612874"></a>

## boost::asio::detail::co_composed_state_default_cancellation_on_suspend_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 236 · function

```
void (*)(void *) boost::asio::detail::co_composed_state_default_cancellation_on_suspend_impl::fn()
```

Границы Ctags · строки 236–264

```
238 Если ((is_constructible<Args>::value && ...))
240   Возвращает [](void* p) { auto& promise = *static_cast<promise_type*>(p); co_composed_handler_base<Executors, Handler, Return> composed_handler(promise); Handler handler(std::move(promise.state().handler_)); co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler)); std::move(handler)( std::make_exception_ptr( boost::system::system_error( boost::asio::error::operation_aborted, "co_await")), Args{}...); }
259 Иначе
261   Возвращает co_composed_state_default_cancellation_on_suspend_impl< Executors, Handler, Return, Signatures...>::fn()
```

<a id="sym-1612875"></a>

## boost::asio::detail::co_composed_state_default_cancellation_on_suspend_impl::fn::__anon7d88c1e60302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 241 · function

```
boost::asio::detail::co_composed_state_default_cancellation_on_suspend_impl::fn::__anon7d88c1e60302(void* p)
```

Лямбда AST · строки 241–257

```
240 Захват лямбды — []
242 Объявляет — auto& promise = *static_cast<promise_type*>(p);
244 Объявляет — co_composed_handler_base<Executors, Handler, Return> composed_handler(promise);
247 Объявляет — Handler handler(std::move(promise.state().handler_));
249 Вызывает co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler))
252 Вызывает std::move(handler)( std::make_exception_ptr( boost::system::system_error( boost::asio::error::operation_aborted, "co_await")), Args{}...)
```

<a id="sym-1612876"></a>

## boost::asio::detail::co_composed_state_cancellation::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 284 · function

```
cancellation_slot_type boost::asio::detail::co_composed_state_cancellation::get_cancellation_slot() const
```

Возвращает результат cancellation_state_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает cancellation_state_.slot()
```

<a id="sym-1612877"></a>

## boost::asio::detail::co_composed_state_cancellation::get_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 289 · function

```
cancellation_state boost::asio::detail::co_composed_state_cancellation::get_cancellation_state() const
```

AST · строки 289–292

```
291 Возвращает cancellation_state_
```

<a id="sym-1612878"></a>

## boost::asio::detail::co_composed_state_cancellation::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 294 · function

```
void boost::asio::detail::co_composed_state_cancellation::reset_cancellation_state()
```

AST · строки 294–300

```
296 Записывает в cancellation_state_ значение cancellation_state( (get_associated_cancellation_slot)( static_cast<co_composed_state<Executors, Handler, Return>*>( this)->handler()))
```

<a id="sym-1612879"></a>

## boost::asio::detail::co_composed_state_cancellation::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 303 · function

```
void boost::asio::detail::co_composed_state_cancellation::reset_cancellation_state(Filter filter)
```

AST · строки 303–309

```
305 Записывает в cancellation_state_ значение cancellation_state( (get_associated_cancellation_slot)( static_cast<co_composed_state<Executors, Handler, Return>*>( this)->handler()), filter, filter)
```

<a id="sym-1612880"></a>

## boost::asio::detail::co_composed_state_cancellation::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 312 · function

```
void boost::asio::detail::co_composed_state_cancellation::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 312–320

```
314 Записывает в cancellation_state_ значение cancellation_state( (get_associated_cancellation_slot)( static_cast<co_composed_state<Executors, Handler, Return>*>( this)->handler()), static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
```

<a id="sym-1612881"></a>

## boost::asio::detail::co_composed_state_cancellation::cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 322 · function

```
cancellation_type_t boost::asio::detail::co_composed_state_cancellation::cancelled() const
```

Возвращает результат cancellation_state_.cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает cancellation_state_.cancelled()
```

<a id="sym-1612882"></a>

## boost::asio::detail::co_composed_state_cancellation::clear_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 327 · function

```
void boost::asio::detail::co_composed_state_cancellation::clear_cancellation_slot()
```

AST · строки 327–330

```
329 Вызывает cancellation_state_.slot().clear()
```

<a id="sym-1612883"></a>

## boost::asio::detail::co_composed_state_cancellation::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 332 · function

```
bool boost::asio::detail::co_composed_state_cancellation::throw_if_cancelled() const
```

AST · строки 332–335

```
334 Возвращает throw_if_cancelled_
```

<a id="sym-1612884"></a>

## boost::asio::detail::co_composed_state_cancellation::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 337 · function

```
void boost::asio::detail::co_composed_state_cancellation::throw_if_cancelled(bool b)
```

Выполняет присваивание throw_if_cancelled_ из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 337–340

```
339 Записывает в throw_if_cancelled_ значение b
```

<a id="sym-1612885"></a>

## boost::asio::detail::co_composed_state_cancellation::complete_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 342 · function

```
bool boost::asio::detail::co_composed_state_cancellation::complete_if_cancelled() const
```

AST · строки 342–345

```
344 Возвращает complete_if_cancelled_
```

<a id="sym-1612886"></a>

## boost::asio::detail::co_composed_state_cancellation::complete_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 347 · function

```
void boost::asio::detail::co_composed_state_cancellation::complete_if_cancelled(bool b)
```

Выполняет присваивание complete_if_cancelled_ из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–350

```
349 Записывает в complete_if_cancelled_ значение b
```

<a id="sym-1612887"></a>

## boost::asio::detail::co_composed_state_cancellation::cancellation_on_suspend_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 358 · function

```
void boost::asio::detail::co_composed_state_cancellation::cancellation_on_suspend_fn(void (* fn)(void *))
```

Выполняет присваивание cancellation_on_suspend_fn_ из fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–361

```
360 Записывает в cancellation_on_suspend_fn_ значение fn
```

<a id="sym-1612888"></a>

## boost::asio::detail::co_composed_state_cancellation::check_for_cancellation_on_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 363 · function

```
void boost::asio::detail::co_composed_state_cancellation::check_for_cancellation_on_transform()
```

AST · строки 363–367

```
365 Если (throw_if_cancelled_ && !!cancelled())
366   Вызывает throw_error(boost::asio::error::operation_aborted, "co_await")
```

<a id="sym-1612889"></a>

## boost::asio::detail::co_composed_state_cancellation::check_for_cancellation_on_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 369 · function

```
bool boost::asio::detail::co_composed_state_cancellation::check_for_cancellation_on_suspend(co_composed_promise<Executors,Handler,Return> & promise)
```

AST · строки 369–380

```
372 Если (complete_if_cancelled_ && !!cancelled() && cancellation_on_suspend_fn_)
374   Вызывает promise.state().work_.reset()
375   Записывает в promise.state().on_suspend_->fn_ значение cancellation_on_suspend_fn_
376   Записывает в promise.state().on_suspend_->arg_ значение &promise
377   Возвращает false
379 Возвращает true
```

<a id="sym-1612890"></a>

## boost::asio::detail::co_composed_state_cancellation::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 399 · function

```
void boost::asio::detail::co_composed_state_cancellation::reset_cancellation_state()
```

AST · строки 399–401

```
400 Пустое тело функции.
```

<a id="sym-1612891"></a>

## boost::asio::detail::co_composed_state_cancellation::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 404 · function

```
void boost::asio::detail::co_composed_state_cancellation::reset_cancellation_state(Filter)
```

AST · строки 404–406

```
405 Пустое тело функции.
```

<a id="sym-1612892"></a>

## boost::asio::detail::co_composed_state_cancellation::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 409 · function

```
void boost::asio::detail::co_composed_state_cancellation::reset_cancellation_state(InFilter &&,OutFilter &&)
```

AST · строки 409–411

```
410 Пустое тело функции.
```

<a id="sym-1612893"></a>

## boost::asio::detail::co_composed_state_cancellation::cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 413 · function

```
cancellation_type_t boost::asio::detail::co_composed_state_cancellation::cancelled() const
```

AST · строки 413–416

```
415 Возвращает cancellation_type::none
```

<a id="sym-1612894"></a>

## boost::asio::detail::co_composed_state_cancellation::clear_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 418 · function

```
void boost::asio::detail::co_composed_state_cancellation::clear_cancellation_slot()
```

AST · строки 418–420

```
419 Пустое тело функции.
```

<a id="sym-1612895"></a>

## boost::asio::detail::co_composed_state_cancellation::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 422 · function

```
bool boost::asio::detail::co_composed_state_cancellation::throw_if_cancelled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 422–425

```
424 Возвращает false
```

<a id="sym-1612896"></a>

## boost::asio::detail::co_composed_state_cancellation::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 427 · function

```
void boost::asio::detail::co_composed_state_cancellation::throw_if_cancelled(bool)
```

AST · строки 427–429

```
428 Пустое тело функции.
```

<a id="sym-1612897"></a>

## boost::asio::detail::co_composed_state_cancellation::complete_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 431 · function

```
bool boost::asio::detail::co_composed_state_cancellation::complete_if_cancelled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 431–434

```
433 Возвращает false
```

<a id="sym-1612898"></a>

## boost::asio::detail::co_composed_state_cancellation::complete_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 436 · function

```
void boost::asio::detail::co_composed_state_cancellation::complete_if_cancelled(bool)
```

AST · строки 436–438

```
437 Пустое тело функции.
```

<a id="sym-1612899"></a>

## boost::asio::detail::co_composed_state_cancellation::cancellation_on_suspend_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 446 · function

```
void boost::asio::detail::co_composed_state_cancellation::cancellation_on_suspend_fn(void (*)(void *))
```

AST · строки 446–448

```
447 Пустое тело функции.
```

<a id="sym-1612900"></a>

## boost::asio::detail::co_composed_state_cancellation::check_for_cancellation_on_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 450 · function

```
void boost::asio::detail::co_composed_state_cancellation::check_for_cancellation_on_transform()
```

AST · строки 450–452

```
451 Пустое тело функции.
```

<a id="sym-1612901"></a>

## boost::asio::detail::co_composed_state_cancellation::check_for_cancellation_on_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 454 · function

```
bool boost::asio::detail::co_composed_state_cancellation::check_for_cancellation_on_suspend(co_composed_promise<Executors,Handler,Return> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 454–458

```
457 Возвращает true
```

<a id="sym-1612902"></a>

## boost::asio::detail::co_composed_state::co_composed_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 471 · function

```
boost::asio::detail::co_composed_state::co_composed_state(composed_io_executors<Executors> && executors,H && h,co_composed_on_suspend & on_suspend)
```

AST · строки 471–478

```
473 Инициализирует — : work_(std::move(executors)), handler_(static_cast<H&&>(h)), on_suspend_(&on_suspend)
477 Вызывает this->reset_cancellation_state(enable_terminal_cancellation())
```

<a id="sym-1612903"></a>

## boost::asio::detail::co_composed_state::get_io_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 480 · function

```
io_executor_type boost::asio::detail::co_composed_state::get_io_executor() const
```

Возвращает результат work_.head_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает work_.head_.get_executor()
```

<a id="sym-1612904"></a>

## boost::asio::detail::co_composed_state::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 486 · function

```
co_composed_completion<Args...> boost::asio::detail::co_composed_state::complete(Args &&...args)
```

Границы Ctags · строки 486–487

```
487 Вызывает declval<Handler>()(static_cast<Args&&>(args)...)
```

<a id="sym-1612905"></a>

## boost::asio::detail::co_composed_state::handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 492 · function

```
const Handler & boost::asio::detail::co_composed_state::handler() const
```

Границы Ctags · строки 492–495

```
494 Возвращает handler_
```

<a id="sym-1612906"></a>

## boost::asio::detail::co_composed_handler_cancellation::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 522 · function

```
cancellation_slot_type boost::asio::detail::co_composed_handler_cancellation::get_cancellation_slot() const
```

AST · строки 522–527

```
524 Возвращает static_cast< const co_composed_handler_base<Executors, Handler, Return>*>( this)->promise().state().get_cancellation_slot()
```

<a id="sym-1612907"></a>

## boost::asio::detail::co_composed_handler_base::co_composed_handler_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 545 · function

```
boost::asio::detail::co_composed_handler_base::co_composed_handler_base(co_composed_promise<Executors,Handler,Return> & p)
```

AST · строки 545–549

```
547 Инициализирует — : p_(&p)
548 Пустое тело функции.
```

<a id="sym-1612908"></a>

## boost::asio::detail::co_composed_handler_base::co_composed_handler_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 551 · function

```
boost::asio::detail::co_composed_handler_base::co_composed_handler_base(co_composed_handler_base && other)
```

AST · строки 551–554

```
552 Инициализирует — : p_(std::exchange(other.p_, nullptr))
553 Пустое тело функции.
```

<a id="sym-1612909"></a>

## boost::asio::detail::co_composed_handler_base::~co_composed_handler_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 556 · function

```
boost::asio::detail::co_composed_handler_base::~co_composed_handler_base()
```

AST · строки 556–560

```
558 Если (p_)
558   Операция — [[unlikely]] p_->destroy();
```

<a id="sym-1612910"></a>

## boost::asio::detail::co_composed_handler_base::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 562 · function

```
co_composed_promise<Executors,Handler,Return> & boost::asio::detail::co_composed_handler_base::promise() const
```

Границы Ctags · строки 562–565

```
564 Возвращает *p_
```

<a id="sym-1612911"></a>

## boost::asio::detail::co_composed_handler_base::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 568 · function

```
void boost::asio::detail::co_composed_handler_base::resume(void * result)
```

AST · строки 568–574

```
570 Объявляет — co_composed_on_suspend on_suspend{};
571 Вызывает std::exchange(p_, nullptr)->resume(p_, result, on_suspend)
572 Если (on_suspend.fn_)
573   Вызывает on_suspend.fn_(on_suspend.arg_)
```

<a id="sym-1612912"></a>

## boost::asio::detail::co_composed_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 596 · function

```
void boost::asio::detail::co_composed_handler::operator ()(T &&...args)
```

AST · строки 596–600

```
598 Объявляет — result_type result(static_cast<T&&>(args)...);
599 Вызывает this->resume(&result)
```

<a id="sym-1612913"></a>

## boost::asio::detail::co_composed_handler::on_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 602 · function

```
auto boost::asio::detail::co_composed_handler::on_resume(void * result)
```

AST · строки 602–611

```
604 Объявляет — auto& args = *static_cast<result_type*>(result);
605 Если (sizeof...(Args) == 0)
606   Завершает вызов без значения
607 Иначе
607   Если (sizeof...(Args) == 1)
608     Возвращает std::move(std::get<0>(args))
609   Иначе
610     Возвращает std::move(args)
```

<a id="sym-1612914"></a>

## boost::asio::detail::co_composed_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 628 · function

```
void boost::asio::detail::co_composed_handler::operator ()(const boost::system::error_code & ec,T &&...args)
```

AST · строки 628–632

```
630 Объявляет — result_type result(ec, args_type(static_cast<T&&>(args)...));
631 Вызывает this->resume(&result)
```

<a id="sym-1612915"></a>

## boost::asio::detail::co_composed_handler::on_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 634 · function

```
auto boost::asio::detail::co_composed_handler::on_resume(void * result)
```

AST · строки 634–644

```
636 Объявляет — auto& [ec, args] = *static_cast<result_type*>(result);
637 Вызывает throw_error(ec)
638 Если (sizeof...(Args) == 0)
639   Завершает вызов без значения
640 Иначе
640   Если (sizeof...(Args) == 1)
641     Возвращает std::move(std::get<0>(args))
642   Иначе
643     Возвращает std::move(args)
```

<a id="sym-1612916"></a>

## boost::asio::detail::co_composed_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 661 · function

```
void boost::asio::detail::co_composed_handler::operator ()(std::exception_ptr ex,T &&...args)
```

AST · строки 661–665

```
663 Объявляет — result_type result(std::move(ex), args_type(static_cast<T&&>(args)...));
664 Вызывает this->resume(&result)
```

<a id="sym-1612917"></a>

## boost::asio::detail::co_composed_handler::on_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 667 · function

```
auto boost::asio::detail::co_composed_handler::on_resume(void * result)
```

AST · строки 667–678

```
669 Объявляет — auto& [ex, args] = *static_cast<result_type*>(result);
670 Если (ex)
671   Вызывает std::rethrow_exception(ex)
672 Если (sizeof...(Args) == 0)
673   Завершает вызов без значения
674 Иначе
674   Если (sizeof...(Args) == 1)
675     Возвращает std::move(std::get<0>(args))
676   Иначе
677     Возвращает std::move(args)
```

<a id="sym-1612918"></a>

## boost::asio::detail::co_composed_promise_return_overload::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 711 · function

```
void boost::asio::detail::co_composed_promise_return_overload::return_value(std::tuple<Args...> && value)
```

AST · строки 711–734

```
713 Объявляет — derived_type& promise = *static_cast<derived_type*>(this);
714 Записывает в promise.state().return_value_ значение std::move(value)
715 Вызывает promise.state().work_.reset()
716 Записывает в promise.state().on_suspend_->arg_ значение this
717 Записывает в promise.state().on_suspend_->fn_ значение [](void* p) { auto& promise = *static_cast<derived_type*>(p); co_composed_handler_base<Executors, Handler, Return> composed_handler(promise); Handler handler(std::move(promise.state().handler_)); return_type result( std::move(std::get<return_type>(promise.state().return_value_))); co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler)); std::apply(std::move(handler), std::move(result)); }
```

<a id="sym-1612919"></a>

## boost::asio::detail::co_composed_promise_return_overload::return_value::__anon7d88c1e60402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 719 · function

```
boost::asio::detail::co_composed_promise_return_overload::return_value::__anon7d88c1e60402(void* p)
```

Лямбда AST · строки 719–733

```
718 Захват лямбды — []
720 Объявляет — auto& promise = *static_cast<derived_type*>(p);
722 Объявляет — co_composed_handler_base<Executors, Handler, Return> composed_handler(promise);
725 Объявляет — Handler handler(std::move(promise.state().handler_));
726 Объявляет — return_type result( std::move(std::get<return_type>(promise.state().return_value_)));
729 Вызывает co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler))
732 Вызывает std::apply(std::move(handler), std::move(result))
```

<a id="sym-1612920"></a>

## boost::asio::detail::co_composed_promise_return::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 744 · function

```
auto boost::asio::detail::co_composed_promise_return::final_suspend()
```

Возвращает результат suspend_always без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–747

```
746 Возвращает suspend_always()
```

<a id="sym-1612921"></a>

## boost::asio::detail::co_composed_promise::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 763 · function

```
void * boost::asio::detail::co_composed_promise::operator new(std::size_t size,co_composed_state<Executors,Handler,Return> & state,Args &&...)
```

AST · строки 763–776

```
766 Объявляет — block_allocator_type allocator( (get_associated_allocator)(state.handler_, recycling_allocator<void>()));
770 Объявляет — block* base_ptr = std::allocator_traits<block_allocator_type>::allocate( allocator, blocks(sizeof(allocator_type)) + blocks(size));
773 Операция — new (static_cast<void*>(base_ptr)) allocator_type(std::move(allocator))
775 Возвращает base_ptr + blocks(sizeof(allocator_type))
```

<a id="sym-1612922"></a>

## boost::asio::detail::co_composed_promise::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 779 · function

```
void * boost::asio::detail::co_composed_promise::operator new(std::size_t size,C &&,co_composed_state<Executors,Handler,Return> & state,Args &&...)
```

AST · строки 779–783

```
782 Возвращает co_composed_promise::operator new(size, state)
```

<a id="sym-1612923"></a>

## boost::asio::detail::co_composed_promise::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 785 · function

```
void boost::asio::detail::co_composed_promise::operator delete(void * ptr,std::size_t size)
```

AST · строки 785–797

```
787 Объявляет — block* base_ptr = static_cast<block*>(ptr) - blocks(sizeof(allocator_type));
789 Объявляет — allocator_type* allocator_ptr = std::launder( static_cast<allocator_type*>(static_cast<void*>(base_ptr)));
792 Объявляет — block_allocator_type block_allocator(std::move(*allocator_ptr));
793 Вызывает allocator_ptr->~allocator_type()
795 Вызывает std::allocator_traits<block_allocator_type>::deallocate(block_allocator, base_ptr, blocks(sizeof(allocator_type)) + blocks(size))
```

<a id="sym-1612924"></a>

## boost::asio::detail::co_composed_promise::co_composed_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 800 · function

```
boost::asio::detail::co_composed_promise::co_composed_promise(co_composed_state<Executors,Handler,Return> & state,Args &&...)
```

AST · строки 800–804

```
802 Инициализирует — : state_(state)
803 Пустое тело функции.
```

<a id="sym-1612925"></a>

## boost::asio::detail::co_composed_promise::co_composed_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 807 · function

```
boost::asio::detail::co_composed_promise::co_composed_promise(C &&,co_composed_state<Executors,Handler,Return> & state,Args &&...)
```

AST · строки 807–811

```
809 Инициализирует — : state_(state)
810 Пустое тело функции.
```

<a id="sym-1612926"></a>

## boost::asio::detail::co_composed_promise::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 813 · function

```
void boost::asio::detail::co_composed_promise::destroy()
```

AST · строки 813–816

```
815 Вызывает coroutine_handle<co_composed_promise>::from_promise(*this).destroy()
```

<a id="sym-1612927"></a>

## boost::asio::detail::co_composed_promise::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 818 · function

```
void boost::asio::detail::co_composed_promise::resume(co_composed_promise * & owner,void * result,co_composed_on_suspend & on_suspend)
```

AST · строки 818–826

```
821 Записывает в state_.on_suspend_ значение &on_suspend
822 Вызывает state_.clear_cancellation_slot()
823 Записывает в owner_ значение &owner
824 Записывает в result_ значение result
825 Вызывает coroutine_handle<co_composed_promise>::from_promise(*this).resume()
```

<a id="sym-1612928"></a>

## boost::asio::detail::co_composed_promise::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 828 · function

```
co_composed_state<Executors,Handler,Return> & boost::asio::detail::co_composed_promise::state()
```

Границы Ctags · строки 828–831

```
830 Возвращает state_
```

<a id="sym-1612929"></a>

## boost::asio::detail::co_composed_promise::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 833 · function

```
void boost::asio::detail::co_composed_promise::get_return_object()
```

AST · строки 833–835

```
834 Пустое тело функции.
```

<a id="sym-1612930"></a>

## boost::asio::detail::co_composed_promise::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 837 · function

```
auto boost::asio::detail::co_composed_promise::initial_suspend()
```

Возвращает результат suspend_never без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–840

```
839 Возвращает suspend_never()
```

<a id="sym-1612931"></a>

## boost::asio::detail::co_composed_promise::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 842 · function

```
void boost::asio::detail::co_composed_promise::unhandled_exception()
```

AST · строки 842–847

```
844 Если (owner_)
845   Записывает в *owner_ значение this
846 Выбрасывает исключение — throw;
```

<a id="sym-1612932"></a>

## boost::asio::detail::co_composed_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 850 · function

```
auto boost::asio::detail::co_composed_promise::await_transform(Op && op,boost::asio::detail::source_location location=boost::asio::detail::source_location::current (),constraint_t<is_async_operation<Op>::value>=0)
```

Границы Ctags с фрагментами · строки 850–932

```
859 Вложенное определение — class [[nodiscard]] awaitable
884 Вложенное определение — void await_suspend(coroutine_handle<co_composed_promise>)
908 Вложенное определение — auto await_resume()
914 Операция — private: Op&& op_;
916 Объявляет — co_composed_promise& promise_;
917 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
918   Ветка препроцессора — # if defined(BOOST_ASIO_HAS_SOURCE_LOCATION)
919     Объявляет — boost::asio::detail::source_location location_;
```

<a id="sym-1612933"></a>

## boost::asio::detail::co_composed_promise::await_transform::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 862 · function

```
boost::asio::detail::co_composed_promise::await_transform::awaitable::awaitable(Op && op,co_composed_promise & promise,const boost::asio::detail::source_location & location)
```

Границы Ctags · строки 862–877

```
876 Пустое тело функции.
```

<a id="sym-1612934"></a>

## boost::asio::detail::co_composed_promise::await_transform::awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 879 · function

```
bool boost::asio::detail::co_composed_promise::await_transform::awaitable::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 879–882

```
881 Возвращает false
```

<a id="sym-1612935"></a>

## boost::asio::detail::co_composed_promise::await_transform::awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 884 · function

```
void boost::asio::detail::co_composed_promise::await_transform::awaitable::await_suspend(coroutine_handle<co_composed_promise>)
```

AST · строки 884–906

```
886 Если (promise_.state_.check_for_cancellation_on_suspend(promise_))
888   Записывает в promise_.state_.on_suspend_->arg_ значение this
889   Записывает в promise_.state_.on_suspend_->fn_ значение [](void* p) { #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING) # if defined(BOOST_ASIO_HAS_SOURCE_LOCATION) BOOST_ASIO_HANDLER_LOCATION(( static_cast<awaitable*>(p)->location_.file_name(), static_cast<awaitable*>(p)->location_.line(), static_cast<awaitable*>(p)->location_.function_name())); # endif // defined(BOOST_ASIO_HAS_SOURCE_LOCATION) #endif // defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING) static_cast<Op&&>(static_cast<awaitable*>(p)->op_)( co_composed_handler<Executors, Handler, Return, completion_signature_of_t<Op>>( static_cast<awaitable*>(p)->promise_)); }
```

<a id="sym-1612936"></a>

## boost::asio::detail::co_composed_promise::await_transform::awaitable::await_suspend::__anon7d88c1e60502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 891 · function

```
boost::asio::detail::co_composed_promise::await_transform::awaitable::await_suspend::__anon7d88c1e60502(void* p)
```

Лямбда AST · строки 891–904

```
890 Захват лямбды — []
892 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
893   Ветка препроцессора — # if defined(BOOST_ASIO_HAS_SOURCE_LOCATION)
894     Вызывает BOOST_ASIO_HANDLER_LOCATION(( static_cast<awaitable*>(p)->location_.file_name(), static_cast<awaitable*>(p)->location_.line(), static_cast<awaitable*>(p)->location_.function_name()))
900 Вызывает static_cast<Op&&>(static_cast<awaitable*>(p)->op_)( co_composed_handler<Executors, Handler, Return, completion_signature_of_t<Op>>( static_cast<awaitable*>(p)->promise_))
```

<a id="sym-1612937"></a>

## boost::asio::detail::co_composed_promise::await_transform::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 908 · function

```
auto boost::asio::detail::co_composed_promise::await_transform::awaitable::await_resume()
```

AST · строки 908–912

```
910 Возвращает co_composed_handler<Executors, Handler, Return, completion_signature_of_t<Op>>::on_resume(promise_.result_)
```

<a id="sym-1612938"></a>

## boost::asio::detail::co_composed_promise::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 935 · function

```
auto boost::asio::detail::co_composed_promise::yield_value(co_composed_completion<Args...> && result)
```

AST · строки 935–985

```
937 Операция — class [[nodiscard]] awaitable { public: awaitable(co_composed_completion<Args...>&& result, co_composed_promise& promise) : result_(std::move(result)), promise_(promise) { } constexpr bool await_ready() const noexcept { return false; } void await_suspend(coroutine_handle<co_composed_promise>) { promise_.state_.work_.reset(); promise_.state_.on_suspend_->arg_ = this; promise_.state_.on_suspend_->fn_ = [](void* p) { awaitable& a = *static_cast<awaitable*>(p); co_composed_handler_base<Executors, Handler, Return> composed_handler(a.promise_); Handler handler(std::move(a.promise_.state_.handler_)); std::tuple<decay_t<Args>...> result( std::move(static_cast<std::tuple<Args&&...>&>(a.result_))); co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler)); std::apply(std::move(handler), std::move(result)); }; } void await_resume() noexcept { } private: co_composed_completion<Args...> result_; co_composed_promise& promise_; }
984 Возвращает awaitable{std::move(result), *this}
```

<a id="sym-1612939"></a>

## boost::asio::detail::co_composed_promise::yield_value::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 940 · function

```
boost::asio::detail::co_composed_promise::yield_value::awaitable::awaitable(co_composed_completion<Args...> && result,co_composed_promise & promise)
```

AST · строки 940–945

```
942 Инициализирует — : result_(std::move(result)), promise_(promise)
944 Пустое тело функции.
```

<a id="sym-1612940"></a>

## boost::asio::detail::co_composed_promise::yield_value::awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 947 · function

```
bool boost::asio::detail::co_composed_promise::yield_value::awaitable::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 947–950

```
949 Возвращает false
```

<a id="sym-1612941"></a>

## boost::asio::detail::co_composed_promise::yield_value::awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 952 · function

```
void boost::asio::detail::co_composed_promise::yield_value::awaitable::await_suspend(coroutine_handle<co_composed_promise>)
```

AST · строки 952–973

```
954 Вызывает promise_.state_.work_.reset()
955 Записывает в promise_.state_.on_suspend_->arg_ значение this
956 Записывает в promise_.state_.on_suspend_->fn_ значение [](void* p) { awaitable& a = *static_cast<awaitable*>(p); co_composed_handler_base<Executors, Handler, Return> composed_handler(a.promise_); Handler handler(std::move(a.promise_.state_.handler_)); std::tuple<decay_t<Args>...> result( std::move(static_cast<std::tuple<Args&&...>&>(a.result_))); co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler)); std::apply(std::move(handler), std::move(result)); }
```

<a id="sym-1612942"></a>

## boost::asio::detail::co_composed_promise::yield_value::awaitable::await_suspend::__anon7d88c1e60602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 958 · function

```
boost::asio::detail::co_composed_promise::yield_value::awaitable::await_suspend::__anon7d88c1e60602(void* p)
```

Лямбда AST · строки 958–972

```
957 Захват лямбды — []
959 Объявляет — awaitable& a = *static_cast<awaitable*>(p);
961 Объявляет — co_composed_handler_base<Executors, Handler, Return> composed_handler(a.promise_);
964 Объявляет — Handler handler(std::move(a.promise_.state_.handler_));
965 Объявляет — std::tuple<decay_t<Args>...> result( std::move(static_cast<std::tuple<Args&&...>&>(a.result_)));
968 Вызывает co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler))
971 Вызывает std::apply(std::move(handler), std::move(result))
```

<a id="sym-1612943"></a>

## boost::asio::detail::co_composed_promise::yield_value::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 975 · function

```
void boost::asio::detail::co_composed_promise::yield_value::awaitable::await_resume()
```

AST · строки 975–977

```
976 Пустое тело функции.
```

<a id="sym-1612944"></a>

## boost::asio::detail::co_composed_promise::blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 1001 · function

```
std::size_t boost::asio::detail::co_composed_promise::blocks(std::size_t size)
```

AST · строки 1001–1004

```
1003 Возвращает (size + sizeof(block) - 1) / sizeof(block)
```

<a id="sym-1612945"></a>

## boost::asio::detail::initiate_co_composed::initiate_co_composed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 1018 · function

```
boost::asio::detail::initiate_co_composed::initiate_co_composed(I && impl,composed_io_executors<Executors> && executors)
```

AST · строки 1018–1022

```
1019 Инициализирует — : implementation_(static_cast<I&&>(impl)), executors_(std::move(executors))
1021 Пустое тело функции.
```

<a id="sym-1612946"></a>

## boost::asio::detail::initiate_co_composed::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 1024 · function

```
executor_type boost::asio::detail::initiate_co_composed::get_executor() const
```

AST · строки 1024–1027

```
1026 Возвращает executors_.head_
```

<a id="sym-1612947"></a>

## boost::asio::detail::initiate_co_composed::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 1030 · function

```
void boost::asio::detail::initiate_co_composed::operator ()(Handler && handler,InitArgs &&...init_args) const
```

AST · строки 1030–1041

```
1032 Операция — using handler_type = decay_t<Handler>;
1033 Операция — using returns_type = co_composed_returns<Signatures...>;
1034 Объявляет — co_composed_on_suspend on_suspend{};
1035 Вызывает implementation_( co_composed_state<Executors, handler_type, returns_type>( executors_, static_cast<Handler&&>(handler), on_suspend), static_cast<InitArgs&&>(init_args)...)
1039 Если (on_suspend.fn_)
1040   Вызывает on_suspend.fn_(on_suspend.arg_)
```

<a id="sym-1612948"></a>

## boost::asio::detail::initiate_co_composed::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 1044 · function

```
void boost::asio::detail::initiate_co_composed::operator ()(Handler && handler,InitArgs &&...init_args)
```

AST · строки 1044–1055

```
1046 Операция — using handler_type = decay_t<Handler>;
1047 Операция — using returns_type = co_composed_returns<Signatures...>;
1048 Объявляет — co_composed_on_suspend on_suspend{};
1049 Вызывает std::move(implementation_)( co_composed_state<Executors, handler_type, returns_type>( std::move(executors_), static_cast<Handler&&>(handler), on_suspend), static_cast<InitArgs&&>(init_args)...)
1053 Если (on_suspend.fn_)
1054   Вызывает on_suspend.fn_(on_suspend.arg_)
```

<a id="sym-1612949"></a>

## boost::asio::detail::initiate_co_composed::initiate_co_composed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 1067 · function

```
boost::asio::detail::initiate_co_composed::initiate_co_composed(I && impl,composed_io_executors<void ()> &&)
```

AST · строки 1067–1070

```
1068 Инициализирует — : implementation_(static_cast<I&&>(impl))
1069 Пустое тело функции.
```

<a id="sym-1612950"></a>

## boost::asio::detail::initiate_co_composed::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 1073 · function

```
void boost::asio::detail::initiate_co_composed::operator ()(Handler && handler,InitArgs &&...init_args) const
```

AST · строки 1073–1085

```
1075 Операция — using handler_type = decay_t<Handler>;
1076 Операция — using returns_type = co_composed_returns<Signatures...>;
1077 Объявляет — co_composed_on_suspend on_suspend{};
1078 Вызывает implementation_( co_composed_state<void(), handler_type, returns_type>( composed_io_executors<void()>(), static_cast<Handler&&>(handler), on_suspend), static_cast<InitArgs&&>(init_args)...)
1083 Если (on_suspend.fn_)
1084   Вызывает on_suspend.fn_(on_suspend.arg_)
```

<a id="sym-1612951"></a>

## boost::asio::detail::initiate_co_composed::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 1088 · function

```
void boost::asio::detail::initiate_co_composed::operator ()(Handler && handler,InitArgs &&...init_args)
```

AST · строки 1088–1100

```
1090 Операция — using handler_type = decay_t<Handler>;
1091 Операция — using returns_type = co_composed_returns<Signatures...>;
1092 Объявляет — co_composed_on_suspend on_suspend{};
1093 Вызывает std::move(implementation_)( co_composed_state<void(), handler_type, returns_type>( composed_io_executors<void()>(), static_cast<Handler&&>(handler), on_suspend), static_cast<InitArgs&&>(init_args)...)
1098 Если (on_suspend.fn_)
1099   Вызывает on_suspend.fn_(on_suspend.arg_)
```

<a id="sym-1612952"></a>

## boost::asio::detail::make_initiate_co_composed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 1108 · function

```
initiate_co_composed<decay_t<Implementation>,Executors,Signatures...> boost::asio::detail::make_initiate_co_composed(Implementation && implementation,composed_io_executors<Executors> && executors)
```

AST · строки 1108–1114

```
1111 Возвращает initiate_co_composed< decay_t<Implementation>, Executors, Signatures...>( static_cast<Implementation&&>(implementation), std::move(executors))
```

<a id="sym-1612953"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 1128 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::co_composed_handler<Executors,Handler,Return,Signature> & h)
```

AST · строки 1128–1134

```
1132 Возвращает Associator<Handler, DefaultCandidate>::get( h.promise().state().handler())
```

<a id="sym-1612954"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 1136 · function

```
auto boost::asio::associator::get(const detail::co_composed_handler<Executors,Handler,Return,Signature> & h,const DefaultCandidate & c)
```

AST · строки 1136–1146

```
1144 Возвращает Associator<Handler, DefaultCandidate>::get( h.promise().state().handler(), c)
```

<a id="sym-1612955"></a>

## boost::asio::co_composed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_composed.hpp, строка 1305 · function

```
auto boost::asio::co_composed(Implementation && implementation,IoObjectsOrExecutors &&...io_objects_or_executors)
```

AST · строки 1305–1314

```
1308 Возвращает detail::make_initiate_co_composed<Signatures...>( static_cast<Implementation&&>(implementation), detail::make_composed_io_executors( detail::get_composed_io_executor( static_cast<IoObjectsOrExecutors&&>( io_objects_or_executors))...))
```

<a id="sym-1612956"></a>

## boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_spawn.hpp, строка 112 · prototype

```
boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr,T))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1618.md#sym-1617300) · [вариант 2](symbols-1618.md#sym-1617302)

<a id="sym-1612957"></a>

## boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_spawn.hpp, строка 176 · prototype

```
boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1618.md#sym-1617301) · [вариант 2](symbols-1618.md#sym-1617303)

<a id="sym-1612958"></a>

## boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_spawn.hpp, строка 249 · prototype

```
boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr,T))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1618.md#sym-1617300) · [вариант 2](symbols-1618.md#sym-1617302)

<a id="sym-1612959"></a>

## boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_spawn.hpp, строка 316 · prototype

```
boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1618.md#sym-1617301) · [вариант 2](symbols-1618.md#sym-1617303)

<a id="sym-1612960"></a>

## boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_spawn.hpp, строка 412 · prototype

```
boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,typename detail::awaitable_signature<result_of_t<F ()>>::type)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1618.md#sym-1617304) · [вариант 2](symbols-1618.md#sym-1617305)

<a id="sym-1612961"></a>

## boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/co_spawn.hpp, строка 506 · prototype

```
boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,typename detail::awaitable_signature<result_of_t<F ()>>::type)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1618.md#sym-1617304) · [вариант 2](symbols-1618.md#sym-1617305)

<a id="sym-1612962"></a>

## boost::asio::detail::adapt_completion_condition_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/completion_condition.hpp, строка 35 · function

```
std::size_t boost::asio::detail::adapt_completion_condition_result(bool result)
```

Выбирает возвращаемое выражение по условию result. При истинном условии вычисляется 0, при ложном — default_max_transfer_size.

AST · строки 35–38

```
37 Возвращает result ? 0 : default_max_transfer_size
```

<a id="sym-1612963"></a>

## boost::asio::detail::adapt_completion_condition_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/completion_condition.hpp, строка 43 · function

```
std::size_t boost::asio::detail::adapt_completion_condition_result(std::size_t result)
```

AST · строки 43–46

```
45 Возвращает result
```

<a id="sym-1612964"></a>

## boost::asio::detail::transfer_all_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/completion_condition.hpp, строка 54 · function

```
std::size_t boost::asio::detail::transfer_all_t::operator ()(const Error & err,std::size_t)
```

AST · строки 54–57

```
56 Возвращает !!err ? 0 : default_max_transfer_size
```

<a id="sym-1612965"></a>

## boost::asio::detail::transfer_at_least_t::transfer_at_least_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/completion_condition.hpp, строка 65 · function

```
boost::asio::detail::transfer_at_least_t::transfer_at_least_t(std::size_t minimum)
```

AST · строки 65–68

```
66 Инициализирует — : minimum_(minimum)
67 Пустое тело функции.
```

<a id="sym-1612966"></a>

## boost::asio::detail::transfer_at_least_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/completion_condition.hpp, строка 71 · function

```
std::size_t boost::asio::detail::transfer_at_least_t::operator ()(const Error & err,std::size_t bytes_transferred)
```

AST · строки 71–75

```
73 Возвращает (!!err || bytes_transferred >= minimum_) ? 0 : default_max_transfer_size
```

<a id="sym-1612967"></a>

## boost::asio::detail::transfer_exactly_t::transfer_exactly_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/completion_condition.hpp, строка 86 · function

```
boost::asio::detail::transfer_exactly_t::transfer_exactly_t(std::size_t size)
```

AST · строки 86–89

```
87 Инициализирует — : size_(size)
88 Пустое тело функции.
```

<a id="sym-1612968"></a>

## boost::asio::detail::transfer_exactly_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/completion_condition.hpp, строка 92 · function

```
std::size_t boost::asio::detail::transfer_exactly_t::operator ()(const Error & err,std::size_t bytes_transferred)
```

AST · строки 92–97

```
94 Возвращает (!!err || bytes_transferred >= size_) ? 0 : (size_ - bytes_transferred < default_max_transfer_size ? size_ - bytes_transferred : std::size_t(default_max_transfer_size))
```

<a id="sym-1612969"></a>

## boost::asio::transfer_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/completion_condition.hpp, строка 186 · prototype

```
unspecified boost::asio::transfer_all()
```

Реализация для этой записи пока не установлена.

<a id="sym-1612970"></a>

## boost::asio::transfer_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/completion_condition.hpp, строка 188 · function

```
detail::transfer_all_t boost::asio::transfer_all()
```

Возвращает результат detail::transfer_all_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает detail::transfer_all_t()
```

<a id="sym-1612971"></a>

## boost::asio::transfer_at_least

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/completion_condition.hpp, строка 220 · prototype

```
unspecified boost::asio::transfer_at_least(std::size_t minimum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1612972"></a>

## boost::asio::transfer_at_least

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/completion_condition.hpp, строка 222 · function

```
detail::transfer_at_least_t boost::asio::transfer_at_least(std::size_t minimum)
```

Возвращает результат detail::transfer_at_least_t с аргументами minimum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает detail::transfer_at_least_t(minimum)
```

<a id="sym-1612973"></a>

## boost::asio::transfer_exactly

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/completion_condition.hpp, строка 254 · prototype

```
unspecified boost::asio::transfer_exactly(std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1612974"></a>

## boost::asio::transfer_exactly

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/completion_condition.hpp, строка 256 · function

```
detail::transfer_exactly_t boost::asio::transfer_exactly(std::size_t size)
```

Возвращает результат detail::transfer_exactly_t с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает detail::transfer_exactly_t(size)
```

<a id="sym-1612975"></a>

## boost::asio::async_compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/compose.hpp, строка 110 · function

```
decltype(async_initiate<CompletionToken,Signature> (composed<Signature> (static_cast<Implementation &&> (implementation),static_cast<IoObjectsOrExecutors &&> (io_objects_or_executors)...),token)) boost::asio::async_compose(Implementation && implementation,type_identity_t<CompletionToken> & token,IoObjectsOrExecutors &&...io_objects_or_executors)
```

AST · строки 110–123

```
119 Возвращает async_initiate<CompletionToken, Signature>( composed<Signature>(static_cast<Implementation&&>(implementation), static_cast<IoObjectsOrExecutors&&>(io_objects_or_executors)...), token)
```

<a id="sym-1612976"></a>

## boost::asio::detail::composed_op::composed_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 42 · function

```
boost::asio::detail::composed_op::composed_op(I && impl,W && work,H && handler)
```

AST · строки 42–52

```
45 Инициализирует — : base_from_cancellation_state<Handler>( handler, enable_terminal_cancellation()), impl_(static_cast<I&&>(impl)), work_(static_cast<W&&>(work)), handler_(static_cast<H&&>(handler)), invocations_(0)
51 Пустое тело функции.
```

<a id="sym-1612977"></a>

## boost::asio::detail::composed_op::composed_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 54 · function

```
boost::asio::detail::composed_op::composed_op(composed_op && other)
```

AST · строки 54–62

```
55 Инициализирует — : base_from_cancellation_state<Handler>( static_cast<base_from_cancellation_state<Handler>&&>(other)), impl_(static_cast<Impl&&>(other.impl_)), work_(static_cast<Work&&>(other.work_)), handler_(static_cast<Handler&&>(other.handler_)), invocations_(other.invocations_)
61 Пустое тело функции.
```

<a id="sym-1612978"></a>

## boost::asio::detail::composed_op::get_io_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 67 · function

```
io_executor_type boost::asio::detail::composed_op::get_io_executor() const
```

Возвращает результат work_.head_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает work_.head_.get_executor()
```

<a id="sym-1612979"></a>

## boost::asio::detail::composed_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 74 · function

```
executor_type boost::asio::detail::composed_op::get_executor() const
```

AST · строки 74–77

```
76 Возвращает (get_associated_executor)(handler_, work_.head_.get_executor())
```

<a id="sym-1612980"></a>

## boost::asio::detail::composed_op::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 81 · function

```
allocator_type boost::asio::detail::composed_op::get_allocator() const
```

AST · строки 81–84

```
83 Возвращает (get_associated_allocator)(handler_, std::allocator<void>())
```

<a id="sym-1612981"></a>

## boost::asio::detail::composed_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 87 · function

```
void boost::asio::detail::composed_op::operator ()(T &&...t)
```

AST · строки 87–93

```
89 Если (invocations_ < ~0u)
90   Операция — ++invocations_
91 Вызывает this->get_cancellation_state().slot().clear()
92 Вызывает impl_(*this, static_cast<T&&>(t)...)
```

<a id="sym-1612982"></a>

## boost::asio::detail::composed_op::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 96 · function

```
decltype(declval<Handler> ()(static_cast<Args &&> (args)...)) boost::asio::detail::composed_op::complete(Args &&...args)
```

AST · строки 96–100

```
99 Возвращает static_cast<Handler&&>(this->handler_)(static_cast<Args&&>(args)...)
```

<a id="sym-1612983"></a>

## boost::asio::detail::composed_op::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 102 · function

```
void boost::asio::detail::composed_op::reset_cancellation_state()
```

AST · строки 102–105

```
104 Вызывает base_from_cancellation_state<Handler>::reset_cancellation_state(handler_)
```

<a id="sym-1612984"></a>

## boost::asio::detail::composed_op::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 108 · function

```
void boost::asio::detail::composed_op::reset_cancellation_state(Filter && filter)
```

AST · строки 108–112

```
110 Вызывает base_from_cancellation_state<Handler>::reset_cancellation_state(handler_, static_cast<Filter&&>(filter))
```

<a id="sym-1612985"></a>

## boost::asio::detail::composed_op::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 115 · function

```
void boost::asio::detail::composed_op::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 115–121

```
118 Вызывает base_from_cancellation_state<Handler>::reset_cancellation_state(handler_, static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
```

<a id="sym-1612986"></a>

## boost::asio::detail::composed_op::cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 123 · function

```
cancellation_type_t boost::asio::detail::composed_op::cancelled() const
```

AST · строки 123–126

```
125 Возвращает base_from_cancellation_state<Handler>::cancelled()
```

<a id="sym-1612987"></a>

## boost::asio::detail::composed_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 144 · function

```
void boost::asio::detail::composed_op::operator ()(T &&...t)
```

AST · строки 144–150

```
146 Если (this->invocations_ < ~0u)
147   Операция — ++this->invocations_
148 Вызывает this->get_cancellation_state().slot().clear()
149 Вызывает this->impl_(*this, static_cast<T&&>(t)...)
```

<a id="sym-1612988"></a>

## boost::asio::detail::composed_op::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 152 · function

```
void boost::asio::detail::composed_op::complete(Args...args)
```

AST · строки 152–156

```
154 Вызывает this->work_.reset()
155 Вызывает static_cast<Handler&&>(this->handler_)(static_cast<Args&&>(args)...)
```

<a id="sym-1612989"></a>

## boost::asio::detail::composed_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 168 · function

```
void boost::asio::detail::composed_op::operator ()(T &&...t)
```

AST · строки 168–174

```
170 Если (this->invocations_ < ~0u)
171   Операция — ++this->invocations_
172 Вызывает this->get_cancellation_state().slot().clear()
173 Вызывает this->impl_(*this, static_cast<T&&>(t)...)
```

<a id="sym-1612990"></a>

## boost::asio::detail::composed_op::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 178 · function

```
void boost::asio::detail::composed_op::complete(Args...args)
```

AST · строки 178–182

```
180 Вызывает this->work_.reset()
181 Вызывает static_cast<Handler&&>(this->handler_)(static_cast<Args&&>(args)...)
```

<a id="sym-1612991"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 186 · function

```
bool boost::asio::detail::asio_handler_is_continuation(composed_op<Impl,Work,Handler,Signature> * this_handler)
```

AST · строки 186–192

```
189 Возвращает this_handler->invocations_ > 1 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1612992"></a>

## boost::asio::detail::initiate_composed::initiate_composed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 201 · function

```
boost::asio::detail::initiate_composed::initiate_composed(I && impl,composed_io_executors<Executors> && executors)
```

AST · строки 201–205

```
202 Инициализирует — : implementation_(std::forward<I>(impl)), executors_(std::move(executors))
204 Пустое тело функции.
```

<a id="sym-1612993"></a>

## boost::asio::detail::initiate_composed::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 207 · function

```
executor_type boost::asio::detail::initiate_composed::get_executor() const
```

AST · строки 207–210

```
209 Возвращает executors_.head_
```

<a id="sym-1612994"></a>

## boost::asio::detail::initiate_composed::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 213 · function

```
void boost::asio::detail::initiate_composed::operator ()(Handler && handler,Args &&...args) const
```

AST · строки 213–219

```
215 Вызывает composed_op<decay_t<Implementation>, composed_work<Executors>, decay_t<Handler>, Signatures...>(implementation_, composed_work<Executors>(executors_), static_cast<Handler&&>(handler))(static_cast<Args&&>(args)...)
```

<a id="sym-1612995"></a>

## boost::asio::detail::initiate_composed::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 222 · function

```
void boost::asio::detail::initiate_composed::operator ()(Handler && handler,Args &&...args)
```

AST · строки 222–229

```
224 Вызывает composed_op<decay_t<Implementation>, composed_work<Executors>, decay_t<Handler>, Signatures...>( static_cast<Implementation&&>(implementation_), composed_work<Executors>(executors_), static_cast<Handler&&>(handler))(static_cast<Args&&>(args)...)
```

<a id="sym-1612996"></a>

## boost::asio::detail::initiate_composed::initiate_composed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 241 · function

```
boost::asio::detail::initiate_composed::initiate_composed(I && impl,composed_io_executors<void ()> &&)
```

AST · строки 241–244

```
242 Инициализирует — : implementation_(std::forward<I>(impl))
243 Пустое тело функции.
```

<a id="sym-1612997"></a>

## boost::asio::detail::initiate_composed::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 247 · function

```
void boost::asio::detail::initiate_composed::operator ()(Handler && handler,Args &&...args) const
```

AST · строки 247–253

```
249 Вызывает composed_op<decay_t<Implementation>, composed_work<void()>, decay_t<Handler>, Signatures...>(implementation_, composed_work<void()>(composed_io_executors<void()>()), static_cast<Handler&&>(handler))(static_cast<Args&&>(args)...)
```

<a id="sym-1612998"></a>

## boost::asio::detail::initiate_composed::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 256 · function

```
void boost::asio::detail::initiate_composed::operator ()(Handler && handler,Args &&...args)
```

AST · строки 256–263

```
258 Вызывает composed_op<decay_t<Implementation>, composed_work<void()>, decay_t<Handler>, Signatures...>( static_cast<Implementation&&>(implementation_), composed_work<void()>(composed_io_executors<void()>()), static_cast<Handler&&>(handler))(static_cast<Args&&>(args)...)
```

<a id="sym-1612999"></a>

## boost::asio::detail::make_initiate_composed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 271 · function

```
initiate_composed<Implementation,Executors,Signatures...> boost::asio::detail::make_initiate_composed(Implementation && implementation,composed_io_executors<Executors> && executors)
```

AST · строки 271–277

```
274 Возвращает initiate_composed<decay_t<Implementation>, Executors, Signatures...>( static_cast<Implementation&&>(implementation), static_cast<composed_io_executors<Executors>&&>(executors))
```

<a id="sym-1613000"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 291 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::composed_op<Impl,Work,Handler,Signature> & h)
```

AST · строки 291–295

```
294 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

