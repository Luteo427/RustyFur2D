# Записи 2076001–2077000

[По модулям](README.md) · [Предыдущий том](symbols-2076.md) · [Следующий том](symbols-2078.md)

<a id="sym-2076001"></a>

## asio::detail::win_iocp_socket_connect_op_base::win_iocp_socket_connect_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_connect_op.hpp, строка 39 · function

```
asio::detail::win_iocp_socket_connect_op_base::win_iocp_socket_connect_op_base(socket_type socket,func_type complete_func)
```

AST · строки 39–45

```
40 Инициализирует — : reactor_op(asio::error_code(), &win_iocp_socket_connect_op_base::do_perform, complete_func), socket_(socket), connect_ex_(false)
44 Пустое тело функции.
```

<a id="sym-2076002"></a>

## asio::detail::win_iocp_socket_connect_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_connect_op.hpp, строка 47 · function

```
status asio::detail::win_iocp_socket_connect_op_base::do_perform(reactor_op * base)
```

AST · строки 47–55

```
49 Вызывает ASIO_ASSUME(base != 0)
50 Объявляет — win_iocp_socket_connect_op_base* o( static_cast<win_iocp_socket_connect_op_base*>(base));
53 Возвращает socket_ops::non_blocking_connect( o->socket_, o->ec_) ? done : not_done
```

<a id="sym-2076003"></a>

## asio::detail::win_iocp_socket_connect_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_connect_op.hpp, строка 65 · prototype

```
asio::detail::win_iocp_socket_connect_op::ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_connect_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2076004"></a>

## asio::detail::win_iocp_socket_connect_op::win_iocp_socket_connect_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_connect_op.hpp, строка 67 · function

```
asio::detail::win_iocp_socket_connect_op::win_iocp_socket_connect_op(socket_type socket,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 67–74

```
69 Инициализирует — : win_iocp_socket_connect_op_base(socket, &win_iocp_socket_connect_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
73 Пустое тело функции.
```

<a id="sym-2076005"></a>

## asio::detail::win_iocp_socket_connect_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_connect_op.hpp, строка 76 · function

```
void asio::detail::win_iocp_socket_connect_op::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t)
```

AST · строки 76–124

```
80 Объявляет — asio::error_code ec(result_ec);
83 Вызывает ASIO_ASSUME(base != 0)
84 Объявляет — win_iocp_socket_connect_op* o( static_cast<win_iocp_socket_connect_op*>(base));
86 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
88 Если (owner)
90   Если (o->connect_ex_)
91     Вызывает socket_ops::complete_iocp_connect(o->socket_, ec)
92   Иначе
93     Записывает в ec значение o->ec_
96 Вызывает ASIO_HANDLER_COMPLETION((*o))
99 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
103 Вызывает ASIO_ERROR_LOCATION(ec)
111 Объявляет — detail::binder1<Handler, asio::error_code> handler(o->handler_, ec);
113 Записывает в p.h значение asio::detail::addressof(handler.handler_)
114 Вызывает p.reset()
117 Если (owner)
119   Объявляет — fenced_block b(fenced_block::half);
120   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
121   Вызывает w.complete(handler, handler.handler_)
122   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2076006"></a>

## asio::detail::win_iocp_socket_recv_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_recv_op.hpp, строка 41 · prototype

```
asio::detail::win_iocp_socket_recv_op::ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_recv_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2076007"></a>

## asio::detail::win_iocp_socket_recv_op::win_iocp_socket_recv_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_recv_op.hpp, строка 43 · function

```
asio::detail::win_iocp_socket_recv_op::win_iocp_socket_recv_op(socket_ops::state_type state,socket_ops::weak_cancel_token_type cancel_token,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 43–54

```
47 Инициализирует — : operation(&win_iocp_socket_recv_op::do_complete), state_(state), cancel_token_(cancel_token), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
53 Пустое тело функции.
```

<a id="sym-2076008"></a>

## asio::detail::win_iocp_socket_recv_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_recv_op.hpp, строка 56 · function

```
void asio::detail::win_iocp_socket_recv_op::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 56–109

```
60 Объявляет — asio::error_code ec(result_ec);
63 Вызывает ASIO_ASSUME(base != 0)
64 Объявляет — win_iocp_socket_recv_op* o(static_cast<win_iocp_socket_recv_op*>(base));
65 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
67 Вызывает ASIO_HANDLER_COMPLETION((*o))
70 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
74 Ветка препроцессора — #if defined(ASIO_ENABLE_BUFFER_DEBUGGING)
76   Если (owner)
78     Вызывает buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::validate(o->buffers_)
83 Вызывает socket_ops::complete_iocp_recv(o->state_, o->cancel_token_, buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::all_empty(o->buffers_), ec, bytes_transferred)
88 Вызывает ASIO_ERROR_LOCATION(ec)
96 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
98 Записывает в p.h значение asio::detail::addressof(handler.handler_)
99 Вызывает p.reset()
102 Если (owner)
104   Объявляет — fenced_block b(fenced_block::half);
105   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
106   Вызывает w.complete(handler, handler.handler_)
107   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2076009"></a>

## asio::detail::win_iocp_socket_recvfrom_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_recvfrom_op.hpp, строка 42 · prototype

```
asio::detail::win_iocp_socket_recvfrom_op::ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_recvfrom_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2076010"></a>

## asio::detail::win_iocp_socket_recvfrom_op::win_iocp_socket_recvfrom_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_recvfrom_op.hpp, строка 44 · function

```
asio::detail::win_iocp_socket_recvfrom_op::win_iocp_socket_recvfrom_op(Endpoint & endpoint,socket_ops::weak_cancel_token_type cancel_token,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 44–56

```
48 Инициализирует — : operation(&win_iocp_socket_recvfrom_op::do_complete), endpoint_(endpoint), endpoint_size_(static_cast<int>(endpoint.capacity())), cancel_token_(cancel_token), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
55 Пустое тело функции.
```

<a id="sym-2076011"></a>

## asio::detail::win_iocp_socket_recvfrom_op::endpoint_size

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_recvfrom_op.hpp, строка 58 · function

```
int & asio::detail::win_iocp_socket_recvfrom_op::endpoint_size()
```

Границы Ctags · строки 58–61

```
60 Возвращает endpoint_size_
```

<a id="sym-2076012"></a>

## asio::detail::win_iocp_socket_recvfrom_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_recvfrom_op.hpp, строка 63 · function

```
void asio::detail::win_iocp_socket_recvfrom_op::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 63–117

```
67 Объявляет — asio::error_code ec(result_ec);
70 Вызывает ASIO_ASSUME(base != 0)
71 Объявляет — win_iocp_socket_recvfrom_op* o( static_cast<win_iocp_socket_recvfrom_op*>(base));
73 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
75 Вызывает ASIO_HANDLER_COMPLETION((*o))
78 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
82 Ветка препроцессора — #if defined(ASIO_ENABLE_BUFFER_DEBUGGING)
84   Если (owner)
86     Вызывает buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::validate(o->buffers_)
91 Вызывает socket_ops::complete_iocp_recvfrom(o->cancel_token_, ec)
94 Вызывает o->endpoint_.resize(o->endpoint_size_)
96 Вызывает ASIO_ERROR_LOCATION(ec)
104 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
106 Записывает в p.h значение asio::detail::addressof(handler.handler_)
107 Вызывает p.reset()
110 Если (owner)
112   Объявляет — fenced_block b(fenced_block::half);
113   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
114   Вызывает w.complete(handler, handler.handler_)
115   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2076013"></a>

## asio::detail::win_iocp_socket_recvmsg_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_recvmsg_op.hpp, строка 42 · prototype

```
asio::detail::win_iocp_socket_recvmsg_op::ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_recvmsg_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2076014"></a>

## asio::detail::win_iocp_socket_recvmsg_op::win_iocp_socket_recvmsg_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_recvmsg_op.hpp, строка 44 · function

```
asio::detail::win_iocp_socket_recvmsg_op::win_iocp_socket_recvmsg_op(socket_ops::weak_cancel_token_type cancel_token,const MutableBufferSequence & buffers,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 44–56

```
49 Инициализирует — : operation(&win_iocp_socket_recvmsg_op::do_complete), cancel_token_(cancel_token), buffers_(buffers), out_flags_(out_flags), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
55 Пустое тело функции.
```

<a id="sym-2076015"></a>

## asio::detail::win_iocp_socket_recvmsg_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_recvmsg_op.hpp, строка 58 · function

```
void asio::detail::win_iocp_socket_recvmsg_op::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 58–110

```
62 Объявляет — asio::error_code ec(result_ec);
65 Вызывает ASIO_ASSUME(base != 0)
66 Объявляет — win_iocp_socket_recvmsg_op* o( static_cast<win_iocp_socket_recvmsg_op*>(base));
68 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
70 Вызывает ASIO_HANDLER_COMPLETION((*o))
73 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
77 Ветка препроцессора — #if defined(ASIO_ENABLE_BUFFER_DEBUGGING)
79   Если (owner)
81     Вызывает buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::validate(o->buffers_)
86 Вызывает socket_ops::complete_iocp_recvmsg(o->cancel_token_, ec)
87 Записывает в o->out_flags_ значение 0
89 Вызывает ASIO_ERROR_LOCATION(ec)
97 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
99 Записывает в p.h значение asio::detail::addressof(handler.handler_)
100 Вызывает p.reset()
103 Если (owner)
105   Объявляет — fenced_block b(fenced_block::half);
106   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
107   Вызывает w.complete(handler, handler.handler_)
108   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2076016"></a>

## asio::detail::win_iocp_socket_send_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_send_op.hpp, строка 41 · prototype

```
asio::detail::win_iocp_socket_send_op::ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_send_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2076017"></a>

## asio::detail::win_iocp_socket_send_op::win_iocp_socket_send_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_send_op.hpp, строка 43 · function

```
asio::detail::win_iocp_socket_send_op::win_iocp_socket_send_op(socket_ops::weak_cancel_token_type cancel_token,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 43–52

```
46 Инициализирует — : operation(&win_iocp_socket_send_op::do_complete), cancel_token_(cancel_token), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
51 Пустое тело функции.
```

<a id="sym-2076018"></a>

## asio::detail::win_iocp_socket_send_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_send_op.hpp, строка 54 · function

```
void asio::detail::win_iocp_socket_send_op::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 54–104

```
58 Объявляет — asio::error_code ec(result_ec);
61 Вызывает ASIO_ASSUME(base != 0)
62 Объявляет — win_iocp_socket_send_op* o(static_cast<win_iocp_socket_send_op*>(base));
63 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
65 Вызывает ASIO_HANDLER_COMPLETION((*o))
68 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
72 Ветка препроцессора — #if defined(ASIO_ENABLE_BUFFER_DEBUGGING)
74   Если (owner)
76     Вызывает buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::validate(o->buffers_)
81 Вызывает socket_ops::complete_iocp_send(o->cancel_token_, ec)
83 Вызывает ASIO_ERROR_LOCATION(ec)
91 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
93 Записывает в p.h значение asio::detail::addressof(handler.handler_)
94 Вызывает p.reset()
97 Если (owner)
99   Объявляет — fenced_block b(fenced_block::half);
100   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
101   Вызывает w.complete(handler, handler.handler_)
102   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2076019"></a>

## asio::detail::win_iocp_socket_service::native_handle_type::native_handle_type

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 67 · function

```
asio::detail::win_iocp_socket_service::native_handle_type::native_handle_type(socket_type s)
```

AST · строки 67–71

```
68 Инициализирует — : socket_(s), have_remote_endpoint_(false)
70 Пустое тело функции.
```

<a id="sym-2076020"></a>

## asio::detail::win_iocp_socket_service::native_handle_type::native_handle_type

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 73 · function

```
asio::detail::win_iocp_socket_service::native_handle_type::native_handle_type(socket_type s,const endpoint_type & ep)
```

AST · строки 73–78

```
74 Инициализирует — : socket_(s), have_remote_endpoint_(true), remote_endpoint_(ep)
77 Пустое тело функции.
```

<a id="sym-2076021"></a>

## asio::detail::win_iocp_socket_service::native_handle_type::operator =

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 80 · function

```
void asio::detail::win_iocp_socket_service::native_handle_type::operator =(socket_type s)
```

AST · строки 80–85

```
82 Записывает в socket_ значение s
83 Записывает в have_remote_endpoint_ значение false
84 Записывает в remote_endpoint_ значение endpoint_type()
```

<a id="sym-2076022"></a>

## asio::detail::win_iocp_socket_service::native_handle_type::operator socket_type

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 87 · function

```
asio::detail::win_iocp_socket_service::native_handle_type::operator socket_type() const
```

Границы Ctags · строки 87–90

```
89 Возвращает socket_
```

<a id="sym-2076023"></a>

## asio::detail::win_iocp_socket_service::native_handle_type::have_remote_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 92 · function

```
bool asio::detail::win_iocp_socket_service::native_handle_type::have_remote_endpoint() const
```

AST · строки 92–95

```
94 Возвращает have_remote_endpoint_
```

<a id="sym-2076024"></a>

## asio::detail::win_iocp_socket_service::native_handle_type::remote_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 97 · function

```
endpoint_type asio::detail::win_iocp_socket_service::native_handle_type::remote_endpoint() const
```

AST · строки 97–100

```
99 Возвращает remote_endpoint_
```

<a id="sym-2076025"></a>

## asio::detail::win_iocp_socket_service::implementation_type::implementation_type

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 113 · function

```
asio::detail::win_iocp_socket_service::implementation_type::implementation_type()
```

AST · строки 113–118

```
114 Инициализирует — : protocol_(endpoint_type().protocol()), have_remote_endpoint_(false), remote_endpoint_()
117 Пустое тело функции.
```

<a id="sym-2076026"></a>

## asio::detail::win_iocp_socket_service::win_iocp_socket_service

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 131 · function

```
asio::detail::win_iocp_socket_service::win_iocp_socket_service(execution_context & context)
```

AST · строки 131–136

```
132 Инициализирует — : execution_context_service_base< win_iocp_socket_service<Protocol>>(context), win_iocp_socket_service_base(context)
135 Пустое тело функции.
```

<a id="sym-2076027"></a>

## asio::detail::win_iocp_socket_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 139 · function

```
void asio::detail::win_iocp_socket_service::shutdown()
```

Передаёт управление this->base_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает this->base_shutdown()
```

<a id="sym-2076028"></a>

## asio::detail::win_iocp_socket_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 145 · function

```
void asio::detail::win_iocp_socket_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 145–158

```
148 Вызывает this->base_move_construct(impl, other_impl)
150 Записывает в impl.protocol_ значение other_impl.protocol_
151 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
153 Записывает в impl.have_remote_endpoint_ значение other_impl.have_remote_endpoint_
154 Записывает в other_impl.have_remote_endpoint_ значение false
156 Записывает в impl.remote_endpoint_ значение other_impl.remote_endpoint_
157 Записывает в other_impl.remote_endpoint_ значение endpoint_type()
```

<a id="sym-2076029"></a>

## asio::detail::win_iocp_socket_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 161 · function

```
void asio::detail::win_iocp_socket_service::move_assign(implementation_type & impl,win_iocp_socket_service_base & other_service,implementation_type & other_impl)
```

AST · строки 161–175

```
165 Вызывает this->base_move_assign(impl, other_service, other_impl)
167 Записывает в impl.protocol_ значение other_impl.protocol_
168 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
170 Записывает в impl.have_remote_endpoint_ значение other_impl.have_remote_endpoint_
171 Записывает в other_impl.have_remote_endpoint_ значение false
173 Записывает в impl.remote_endpoint_ значение other_impl.remote_endpoint_
174 Записывает в other_impl.remote_endpoint_ значение endpoint_type()
```

<a id="sym-2076030"></a>

## asio::detail::win_iocp_socket_service::converting_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 179 · function

```
void asio::detail::win_iocp_socket_service::converting_move_construct(implementation_type & impl,win_iocp_socket_service<Protocol1> &,typename win_iocp_socket_service<Protocol1>::implementation_type & other_impl)
```

AST с фрагментами · строки 179–194

```
184 Вызывает this->base_move_construct(impl, other_impl)
186 Записывает в impl.protocol_ значение protocol_type(other_impl.protocol_)
187 Обновляет other_impl.protocol_ операцией = typename с Protocol1::endpoint().protocol()
189 Записывает в impl.have_remote_endpoint_ значение other_impl.have_remote_endpoint_
190 Записывает в other_impl.have_remote_endpoint_ значение false
192 Записывает в impl.remote_endpoint_ значение other_impl.remote_endpoint_
193 Обновляет other_impl.remote_endpoint_ операцией = typename с Protocol1::endpoint()
```

<a id="sym-2076031"></a>

## asio::detail::win_iocp_socket_service::open

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 197 · function

```
asio::error_code asio::detail::win_iocp_socket_service::open(implementation_type & impl,const protocol_type & protocol,asio::error_code & ec)
```

AST · строки 197–210

```
200 Если (!do_open(impl, protocol.family(), protocol.type(), protocol.protocol(), ec))
203   Записывает в impl.protocol_ значение protocol
204   Записывает в impl.have_remote_endpoint_ значение false
205   Записывает в impl.remote_endpoint_ значение endpoint_type()
208 Вызывает ASIO_ERROR_LOCATION(ec)
209 Возвращает ec
```

<a id="sym-2076032"></a>

## asio::detail::win_iocp_socket_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 213 · function

```
asio::error_code asio::detail::win_iocp_socket_service::assign(implementation_type & impl,const protocol_type & protocol,const native_handle_type & native_socket,asio::error_code & ec)
```

AST · строки 213–226

```
217 Если (!do_assign(impl, protocol.type(), native_socket, ec))
219   Записывает в impl.protocol_ значение protocol
220   Записывает в impl.have_remote_endpoint_ значение native_socket.have_remote_endpoint()
221   Записывает в impl.remote_endpoint_ значение native_socket.remote_endpoint()
224 Вызывает ASIO_ERROR_LOCATION(ec)
225 Возвращает ec
```

<a id="sym-2076033"></a>

## asio::detail::win_iocp_socket_service::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 229 · function

```
native_handle_type asio::detail::win_iocp_socket_service::native_handle(implementation_type & impl)
```

AST · строки 229–234

```
231 Если (impl.have_remote_endpoint_)
232   Возвращает native_handle_type(impl.socket_, impl.remote_endpoint_)
233 Возвращает native_handle_type(impl.socket_)
```

<a id="sym-2076034"></a>

## asio::detail::win_iocp_socket_service::bind

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 237 · function

```
asio::error_code asio::detail::win_iocp_socket_service::bind(implementation_type & impl,const endpoint_type & endpoint,asio::error_code & ec)
```

AST · строки 237–244

```
240 Вызывает socket_ops::bind(impl.socket_, endpoint.data(), endpoint.size(), ec)
242 Вызывает ASIO_ERROR_LOCATION(ec)
243 Возвращает ec
```

<a id="sym-2076035"></a>

## asio::detail::win_iocp_socket_service::set_option

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 248 · function

```
asio::error_code asio::detail::win_iocp_socket_service::set_option(implementation_type & impl,const Option & option,asio::error_code & ec)
```

AST · строки 248–257

```
251 Вызывает socket_ops::setsockopt(impl.socket_, impl.state_, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), option.size(impl.protocol_), ec)
255 Вызывает ASIO_ERROR_LOCATION(ec)
256 Возвращает ec
```

<a id="sym-2076036"></a>

## asio::detail::win_iocp_socket_service::get_option

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 261 · function

```
asio::error_code asio::detail::win_iocp_socket_service::get_option(const implementation_type & impl,Option & option,asio::error_code & ec) const
```

AST · строки 261–273

```
264 Объявляет — std::size_t size = option.size(impl.protocol_);
265 Вызывает socket_ops::getsockopt(impl.socket_, impl.state_, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), &size, ec)
268 Если (!ec)
269   Вызывает option.resize(impl.protocol_, size)
271 Вызывает ASIO_ERROR_LOCATION(ec)
272 Возвращает ec
```

<a id="sym-2076037"></a>

## asio::detail::win_iocp_socket_service::local_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 276 · function

```
endpoint_type asio::detail::win_iocp_socket_service::local_endpoint(const implementation_type & impl,asio::error_code & ec) const
```

AST · строки 276–288

```
279 Объявляет — endpoint_type endpoint;
280 Объявляет — std::size_t addr_len = endpoint.capacity();
281 Если (socket_ops::getsockname(impl.socket_, endpoint.data(), &addr_len, ec))
283   Вызывает ASIO_ERROR_LOCATION(ec)
284   Возвращает endpoint_type()
286 Вызывает endpoint.resize(addr_len)
287 Возвращает endpoint
```

<a id="sym-2076038"></a>

## asio::detail::win_iocp_socket_service::remote_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 291 · function

```
endpoint_type asio::detail::win_iocp_socket_service::remote_endpoint(const implementation_type & impl,asio::error_code & ec) const
```

AST · строки 291–304

```
294 Объявляет — endpoint_type endpoint = impl.remote_endpoint_;
295 Объявляет — std::size_t addr_len = endpoint.capacity();
296 Если (socket_ops::getpeername(impl.socket_, endpoint.data(), &addr_len, impl.have_remote_endpoint_, ec))
299   Вызывает ASIO_ERROR_LOCATION(ec)
300   Возвращает endpoint_type()
302 Вызывает endpoint.resize(addr_len)
303 Возвращает endpoint
```

<a id="sym-2076039"></a>

## asio::detail::win_iocp_socket_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 307 · function

```
asio::error_code asio::detail::win_iocp_socket_service::shutdown(base_implementation_type & impl,socket_base::shutdown_type what,asio::error_code & ec)
```

AST · строки 307–312

```
310 Вызывает socket_ops::shutdown(impl.socket_, what, ec)
311 Возвращает ec
```

<a id="sym-2076040"></a>

## asio::detail::win_iocp_socket_service::send_to

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 317 · function

```
size_t asio::detail::win_iocp_socket_service::send_to(implementation_type & impl,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 317–330

```
321 Объявляет — buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs(buffers);
324 Объявляет — size_t n = socket_ops::sync_sendto(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, destination.data(), destination.size(), ec);
328 Вызывает ASIO_ERROR_LOCATION(ec)
329 Возвращает n
```

<a id="sym-2076041"></a>

## asio::detail::win_iocp_socket_service::send_to

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 333 · function

```
size_t asio::detail::win_iocp_socket_service::send_to(implementation_type & impl,const null_buffers &,const endpoint_type &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 333–341

```
338 Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
339 Вызывает ASIO_ERROR_LOCATION(ec)
340 Возвращает 0
```

<a id="sym-2076042"></a>

## asio::detail::win_iocp_socket_service::async_send_to

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 346 · function

```
void asio::detail::win_iocp_socket_service::async_send_to(implementation_type & impl,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 346–376

```
351 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
355 Операция — typedef win_iocp_socket_send_op< ConstBufferSequence, Handler, IoExecutor> op;
357 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
359 Объявляет — operation* o = p.p = new (p.v) op( impl.cancel_token_, buffers, handler, io_ex);
362 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_send_to"))
365 Объявляет — buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs(buffers);
369 Если (slot.is_connected())
370   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.socket_, o)
372 Вызывает start_send_to_op(impl, bufs.buffers(), bufs.count(), destination.data(), static_cast<int>(destination.size()), flags, o)
375 Записывает в p.v значение p.p = 0
```

<a id="sym-2076043"></a>

## asio::detail::win_iocp_socket_service::async_send_to

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 380 · function

```
void asio::detail::win_iocp_socket_service::async_send_to(implementation_type & impl,const null_buffers &,const endpoint_type &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 380–395

```
385 Операция — typedef win_iocp_null_buffers_op<Handler, IoExecutor> op;
386 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
388 Объявляет — reactor_op* o = p.p = new (p.v) op(impl.cancel_token_, handler, io_ex);
390 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_send_to(null_buffers)"))
393 Вызывает start_reactor_op(impl, select_reactor::write_op, o)
394 Записывает в p.v значение p.p = 0
```

<a id="sym-2076044"></a>

## asio::detail::win_iocp_socket_service::receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 400 · function

```
size_t asio::detail::win_iocp_socket_service::receive_from(implementation_type & impl,const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 400–418

```
405 Объявляет — buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
408 Объявляет — std::size_t addr_len = sender_endpoint.capacity();
409 Объявляет — std::size_t n = socket_ops::sync_recvfrom(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, sender_endpoint.data(), &addr_len, ec);
413 Если (!ec)
414   Вызывает sender_endpoint.resize(addr_len)
416 Вызывает ASIO_ERROR_LOCATION(ec)
417 Возвращает n
```

<a id="sym-2076045"></a>

## asio::detail::win_iocp_socket_service::receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 421 · function

```
size_t asio::detail::win_iocp_socket_service::receive_from(implementation_type & impl,const null_buffers &,endpoint_type & sender_endpoint,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 421–433

```
426 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
429 Записывает в sender_endpoint значение endpoint_type()
431 Вызывает ASIO_ERROR_LOCATION(ec)
432 Возвращает 0
```

<a id="sym-2076046"></a>

## asio::detail::win_iocp_socket_service::async_receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 440 · function

```
void asio::detail::win_iocp_socket_service::async_receive_from(implementation_type & impl,const MutableBufferSequence & buffers,endpoint_type & sender_endp,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 440–469

```
445 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
449 Операция — typedef win_iocp_socket_recvfrom_op<MutableBufferSequence, endpoint_type, Handler, IoExecutor> op;
451 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
453 Объявляет — operation* o = p.p = new (p.v) op(sender_endp, impl.cancel_token_, buffers, handler, io_ex);
456 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_receive_from"))
459 Объявляет — buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
463 Если (slot.is_connected())
464   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.socket_, o)
466 Вызывает start_receive_from_op(impl, bufs.buffers(), bufs.count(), sender_endp.data(), flags, &p.p->endpoint_size(), o)
468 Записывает в p.v значение p.p = 0
```

<a id="sym-2076047"></a>

## asio::detail::win_iocp_socket_service::async_receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 473 · function

```
void asio::detail::win_iocp_socket_service::async_receive_from(implementation_type & impl,const null_buffers &,endpoint_type & sender_endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 473–510

```
477 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
481 Операция — typedef win_iocp_null_buffers_op<Handler, IoExecutor> op;
482 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
484 Записывает в p.p значение new (p.v) op(impl.cancel_token_, handler, io_ex)
486 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_receive_from(null_buffers)"))
490 Записывает в sender_endpoint значение endpoint_type()
493 Объявляет — operation* iocp_op = p.p;
494 Если (slot.is_connected())
496   Записывает в p.p->cancellation_key_ значение iocp_op = &slot.template emplace<reactor_op_cancellation>( impl.socket_, iocp_op)
501 Объявляет — int op_type = start_null_buffers_receive_op(impl, flags, p.p, iocp_op);
502 Записывает в p.v значение p.p = 0
505 Если (slot.is_connected() && op_type != -1)
507   Вызывает static_cast<reactor_op_cancellation*>(iocp_op)->use_reactor( &get_reactor(), &impl.reactor_data_, op_type)
```

<a id="sym-2076048"></a>

## asio::detail::win_iocp_socket_service::accept

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 514 · function

```
asio::error_code asio::detail::win_iocp_socket_service::accept(implementation_type & impl,Socket & peer,endpoint_type * peer_endpoint,asio::error_code & ec)
```

AST · строки 514–542

```
518 Если (peer.is_open())
520   Записывает в ec значение asio::error::already_open
521   Вызывает ASIO_ERROR_LOCATION(ec)
522   Возвращает ec
525 Объявляет — std::size_t addr_len = peer_endpoint ? peer_endpoint->capacity() : 0;
526 Объявляет — socket_holder new_socket(socket_ops::sync_accept(impl.socket_, impl.state_, peer_endpoint ? peer_endpoint->data() : 0, peer_endpoint ? &addr_len : 0, ec));
531 Если (new_socket.get() != invalid_socket)
533   Если (peer_endpoint)
534     Вызывает peer_endpoint->resize(addr_len)
535   Вызывает peer.assign(impl.protocol_, new_socket.get(), ec)
536   Если (!ec)
537     Вызывает new_socket.release()
540 Вызывает ASIO_ERROR_LOCATION(ec)
541 Возвращает ec
```

<a id="sym-2076049"></a>

## asio::detail::win_iocp_socket_service::async_accept

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 547 · function

```
void asio::detail::win_iocp_socket_service::async_accept(implementation_type & impl,Socket & peer,endpoint_type * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 547–580

```
550 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
554 Операция — typedef win_iocp_socket_accept_op<Socket, protocol_type, Handler, IoExecutor> op;
556 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
558 Объявляет — bool enable_connection_aborted = (impl.state_ & socket_ops::enable_connection_aborted) != 0;
560 Объявляет — operation* o = p.p = new (p.v) op(*this, impl.socket_, peer, impl.protocol_, peer_endpoint, enable_connection_aborted, handler, io_ex);
563 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_accept"))
567 Если (slot.is_connected())
569   Объявляет — accept_op_cancellation* c = &slot.template emplace<accept_op_cancellation>(impl.socket_, o);
571   Вызывает p.p->enable_cancellation(c->get_cancel_requested(), c)
572   Записывает в o значение c
575 Вызывает start_accept_op(impl, peer.is_open(), p.p->new_socket(), impl.protocol_.family(), impl.protocol_.type(), impl.protocol_.protocol(), p.p->output_buffer(), p.p->address_length(), o)
579 Записывает в p.v значение p.p = 0
```

<a id="sym-2076050"></a>

## asio::detail::win_iocp_socket_service::async_move_accept

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 585 · function

```
void asio::detail::win_iocp_socket_service::async_move_accept(implementation_type & impl,const PeerIoExecutor & peer_io_ex,endpoint_type * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 585–620

```
589 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
593 Операция — typedef win_iocp_socket_move_accept_op< protocol_type, PeerIoExecutor, Handler, IoExecutor> op;
595 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
597 Объявляет — bool enable_connection_aborted = (impl.state_ & socket_ops::enable_connection_aborted) != 0;
599 Объявляет — operation* o = p.p = new (p.v) op(*this, impl.socket_, impl.protocol_, peer_io_ex, peer_endpoint, enable_connection_aborted, handler, io_ex);
603 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_accept"))
607 Если (slot.is_connected())
609   Объявляет — accept_op_cancellation* c = &slot.template emplace<accept_op_cancellation>(impl.socket_, o);
611   Вызывает p.p->enable_cancellation(c->get_cancel_requested(), c)
612   Записывает в o значение c
615 Вызывает start_accept_op(impl, false, p.p->new_socket(), impl.protocol_.family(), impl.protocol_.type(), impl.protocol_.protocol(), p.p->output_buffer(), p.p->address_length(), o)
619 Записывает в p.v значение p.p = 0
```

<a id="sym-2076051"></a>

## asio::detail::win_iocp_socket_service::connect

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 623 · function

```
asio::error_code asio::detail::win_iocp_socket_service::connect(implementation_type & impl,const endpoint_type & peer_endpoint,asio::error_code & ec)
```

AST · строки 623–630

```
626 Вызывает socket_ops::sync_connect(impl.socket_, peer_endpoint.data(), peer_endpoint.size(), ec)
628 Вызывает ASIO_ERROR_LOCATION(ec)
629 Возвращает ec
```

<a id="sym-2076052"></a>

## asio::detail::win_iocp_socket_service::async_connect

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service.hpp, строка 634 · function

```
void asio::detail::win_iocp_socket_service::async_connect(implementation_type & impl,const endpoint_type & peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 634–670

```
638 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
642 Операция — typedef win_iocp_socket_connect_op<Handler, IoExecutor> op;
643 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
645 Записывает в p.p значение new (p.v) op(impl.socket_, handler, io_ex)
647 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_connect"))
651 Объявляет — operation* iocp_op = p.p;
652 Если (slot.is_connected())
654   Записывает в p.p->cancellation_key_ значение iocp_op = &slot.template emplace<reactor_op_cancellation>( impl.socket_, iocp_op)
659 Объявляет — int op_type = start_connect_op(impl, impl.protocol_.family(), impl.protocol_.type(), peer_endpoint.data(), static_cast<int>(peer_endpoint.size()), p.p, iocp_op);
662 Записывает в p.v значение p.p = 0
665 Если (slot.is_connected() && op_type != -1)
667   Вызывает static_cast<reactor_op_cancellation*>(iocp_op)->use_reactor( &get_reactor(), &impl.reactor_data_, op_type)
```

<a id="sym-2076053"></a>

## asio::detail::win_iocp_socket_service_base::win_iocp_socket_service_base

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 88 · prototype

```
ASIO_DECL asio::detail::win_iocp_socket_service_base::win_iocp_socket_service_base(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2076054"></a>

## asio::detail::win_iocp_socket_service_base::base_shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 91 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::base_shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2076055"></a>

## asio::detail::win_iocp_socket_service_base::construct

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 94 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::construct(base_implementation_type & impl)
```

Комментарий исходника

```
Construct a new socket implementation.
```

<a id="sym-2076056"></a>

## asio::detail::win_iocp_socket_service_base::base_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 97 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::base_move_construct(base_implementation_type & impl,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new socket implementation.
```

<a id="sym-2076057"></a>

## asio::detail::win_iocp_socket_service_base::base_move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 101 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::base_move_assign(base_implementation_type & impl,win_iocp_socket_service_base & other_service,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another socket implementation.
```

<a id="sym-2076058"></a>

## asio::detail::win_iocp_socket_service_base::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 106 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::destroy(base_implementation_type & impl)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-2076059"></a>

## asio::detail::win_iocp_socket_service_base::is_open

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 109 · function

```
bool asio::detail::win_iocp_socket_service_base::is_open(const base_implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.socket_ и правого операнда invalid_socket.

AST · строки 109–112

```
111 Возвращает impl.socket_ != invalid_socket
```

<a id="sym-2076060"></a>

## asio::detail::win_iocp_socket_service_base::close

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 115 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_socket_service_base::close(base_implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-2076061"></a>

## asio::detail::win_iocp_socket_service_base::release

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 119 · prototype

```
ASIO_DECL socket_type asio::detail::win_iocp_socket_service_base::release(base_implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Release ownership of the socket.
```

<a id="sym-2076062"></a>

## asio::detail::win_iocp_socket_service_base::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 123 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_socket_service_base::cancel(base_implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the socket.
```

<a id="sym-2076063"></a>

## asio::detail::win_iocp_socket_service_base::at_mark

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 127 · function

```
bool asio::detail::win_iocp_socket_service_base::at_mark(const base_implementation_type & impl,asio::error_code & ec) const
```

Возвращает результат socket_ops::sockatmark с аргументами impl.socket_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–131

```
130 Возвращает socket_ops::sockatmark(impl.socket_, ec)
```

<a id="sym-2076064"></a>

## asio::detail::win_iocp_socket_service_base::available

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 134 · function

```
std::size_t asio::detail::win_iocp_socket_service_base::available(const base_implementation_type & impl,asio::error_code & ec) const
```

Возвращает результат socket_ops::available с аргументами impl.socket_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–138

```
137 Возвращает socket_ops::available(impl.socket_, ec)
```

<a id="sym-2076065"></a>

## asio::detail::win_iocp_socket_service_base::listen

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 141 · function

```
asio::error_code asio::detail::win_iocp_socket_service_base::listen(base_implementation_type & impl,int backlog,asio::error_code & ec)
```

AST · строки 141–146

```
144 Вызывает socket_ops::listen(impl.socket_, backlog, ec)
145 Возвращает ec
```

<a id="sym-2076066"></a>

## asio::detail::win_iocp_socket_service_base::io_control

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 150 · function

```
asio::error_code asio::detail::win_iocp_socket_service_base::io_control(base_implementation_type & impl,IO_Control_Command & command,asio::error_code & ec)
```

AST · строки 150–156

```
153 Вызывает socket_ops::ioctl(impl.socket_, impl.state_, command.name(), static_cast<ioctl_arg_type*>(command.data()), ec)
155 Возвращает ec
```

<a id="sym-2076067"></a>

## asio::detail::win_iocp_socket_service_base::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 159 · function

```
bool asio::detail::win_iocp_socket_service_base::non_blocking(const base_implementation_type & impl) const
```

AST · строки 159–162

```
161 Возвращает (impl.state_ & socket_ops::user_set_non_blocking) != 0
```

<a id="sym-2076068"></a>

## asio::detail::win_iocp_socket_service_base::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 165 · function

```
asio::error_code asio::detail::win_iocp_socket_service_base::non_blocking(base_implementation_type & impl,bool mode,asio::error_code & ec)
```

AST · строки 165–170

```
168 Вызывает socket_ops::set_user_non_blocking(impl.socket_, impl.state_, mode, ec)
169 Возвращает ec
```

<a id="sym-2076069"></a>

## asio::detail::win_iocp_socket_service_base::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 173 · function

```
bool asio::detail::win_iocp_socket_service_base::native_non_blocking(const base_implementation_type & impl) const
```

AST · строки 173–176

```
175 Возвращает (impl.state_ & socket_ops::internal_non_blocking) != 0
```

<a id="sym-2076070"></a>

## asio::detail::win_iocp_socket_service_base::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 179 · function

```
asio::error_code asio::detail::win_iocp_socket_service_base::native_non_blocking(base_implementation_type & impl,bool mode,asio::error_code & ec)
```

AST · строки 179–184

```
182 Вызывает socket_ops::set_internal_non_blocking(impl.socket_, impl.state_, mode, ec)
183 Возвращает ec
```

<a id="sym-2076071"></a>

## asio::detail::win_iocp_socket_service_base::wait

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 188 · function

```
asio::error_code asio::detail::win_iocp_socket_service_base::wait(base_implementation_type & impl,socket_base::wait_type w,asio::error_code & ec)
```

AST · строки 188–208

```
191 Выбор ветви — switch (w)
193   Ветка socket_base::wait_read
194     Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
195     Выходит из ближайшего цикла или switch — break;
196   Ветка socket_base::wait_write
197     Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
198     Выходит из ближайшего цикла или switch — break;
199   Ветка socket_base::wait_error
200     Вызывает socket_ops::poll_error(impl.socket_, impl.state_, -1, ec)
201     Выходит из ближайшего цикла или switch — break;
202   Ветка default
203     Записывает в ec значение asio::error::invalid_argument
204     Выходит из ближайшего цикла или switch — break;
207 Возвращает ec
```

<a id="sym-2076072"></a>

## asio::detail::win_iocp_socket_service_base::async_wait

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 213 · function

```
void asio::detail::win_iocp_socket_service_base::async_wait(base_implementation_type & impl,socket_base::wait_type w,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 213–268

```
216 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
219 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
223 Операция — typedef win_iocp_wait_op<Handler, IoExecutor> op;
224 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
226 Записывает в p.p значение new (p.v) op(impl.cancel_token_, handler, io_ex)
228 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_wait"))
232 Объявляет — operation* iocp_op = p.p;
233 Если (slot.is_connected())
235   Записывает в p.p->cancellation_key_ значение iocp_op = &slot.template emplace<reactor_op_cancellation>( impl.socket_, iocp_op)
240 Объявляет — int op_type = -1;
241 Выбор ветви — switch (w)
243   Ветка socket_base::wait_read
244     Записывает в op_type значение start_null_buffers_receive_op(impl, 0, p.p, iocp_op)
245     Выходит из ближайшего цикла или switch — break;
246   Ветка socket_base::wait_write
247     Записывает в op_type значение select_reactor::write_op
248     Вызывает start_reactor_op(impl, select_reactor::write_op, p.p)
249     Выходит из ближайшего цикла или switch — break;
250   Ветка socket_base::wait_error
251     Записывает в op_type значение select_reactor::read_op
252     Вызывает start_reactor_op(impl, select_reactor::except_op, p.p)
253     Выходит из ближайшего цикла или switch — break;
254   Ветка default
255     Записывает в p.p->ec_ значение asio::error::invalid_argument
256     Вызывает iocp_service_.post_immediate_completion(p.p, is_continuation)
257     Выходит из ближайшего цикла или switch — break;
260 Записывает в p.v значение p.p = 0
263 Если (slot.is_connected() && op_type != -1)
265   Вызывает static_cast<reactor_op_cancellation*>(iocp_op)->use_reactor( &get_reactor(), &impl.reactor_data_, op_type)
```

<a id="sym-2076073"></a>

## asio::detail::win_iocp_socket_service_base::send

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 272 · function

```
size_t asio::detail::win_iocp_socket_service_base::send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 272–281

```
276 Объявляет — buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs(buffers);
279 Возвращает socket_ops::sync_send(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, bufs.all_empty(), ec)
```

<a id="sym-2076074"></a>

## asio::detail::win_iocp_socket_service_base::send

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 284 · function

```
size_t asio::detail::win_iocp_socket_service_base::send(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 284–291

```
288 Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
290 Возвращает 0
```

<a id="sym-2076075"></a>

## asio::detail::win_iocp_socket_service_base::async_send

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 296 · function

```
void asio::detail::win_iocp_socket_service_base::async_send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 296–325

```
300 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
304 Операция — typedef win_iocp_socket_send_op< ConstBufferSequence, Handler, IoExecutor> op;
306 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
308 Объявляет — operation* o = p.p = new (p.v) op( impl.cancel_token_, buffers, handler, io_ex);
311 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_send"))
314 Объявляет — buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs(buffers);
318 Если (slot.is_connected())
319   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.socket_, o)
321 Вызывает start_send_op(impl, bufs.buffers(), bufs.count(), flags, (impl.state_ & socket_ops::stream_oriented) != 0 && bufs.all_empty(), o)
324 Записывает в p.v значение p.p = 0
```

<a id="sym-2076076"></a>

## asio::detail::win_iocp_socket_service_base::async_send

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 329 · function

```
void asio::detail::win_iocp_socket_service_base::async_send(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 329–343

```
333 Операция — typedef win_iocp_null_buffers_op<Handler, IoExecutor> op;
334 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
336 Записывает в p.p значение new (p.v) op(impl.cancel_token_, handler, io_ex)
338 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_send(null_buffers)"))
341 Вызывает start_reactor_op(impl, select_reactor::write_op, p.p)
342 Записывает в p.v значение p.p = 0
```

<a id="sym-2076077"></a>

## asio::detail::win_iocp_socket_service_base::receive

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 347 · function

```
size_t asio::detail::win_iocp_socket_service_base::receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 347–356

```
351 Объявляет — buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
354 Возвращает socket_ops::sync_recv(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, bufs.all_empty(), ec)
```

<a id="sym-2076078"></a>

## asio::detail::win_iocp_socket_service_base::receive

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 359 · function

```
size_t asio::detail::win_iocp_socket_service_base::receive(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 359–366

```
363 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
365 Возвращает 0
```

<a id="sym-2076079"></a>

## asio::detail::win_iocp_socket_service_base::async_receive

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 372 · function

```
void asio::detail::win_iocp_socket_service_base::async_receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 372–401

```
376 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
380 Операция — typedef win_iocp_socket_recv_op< MutableBufferSequence, Handler, IoExecutor> op;
382 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
384 Объявляет — operation* o = p.p = new (p.v) op(impl.state_, impl.cancel_token_, buffers, handler, io_ex);
387 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_receive"))
390 Объявляет — buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
394 Если (slot.is_connected())
395   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.socket_, o)
397 Вызывает start_receive_op(impl, bufs.buffers(), bufs.count(), flags, (impl.state_ & socket_ops::stream_oriented) != 0 && bufs.all_empty(), o)
400 Записывает в p.v значение p.p = 0
```

<a id="sym-2076080"></a>

## asio::detail::win_iocp_socket_service_base::async_receive

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 405 · function

```
void asio::detail::win_iocp_socket_service_base::async_receive(base_implementation_type & impl,const null_buffers &,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 405–439

```
409 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
413 Операция — typedef win_iocp_null_buffers_op<Handler, IoExecutor> op;
414 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
416 Записывает в p.p значение new (p.v) op(impl.cancel_token_, handler, io_ex)
418 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_receive(null_buffers)"))
422 Объявляет — operation* iocp_op = p.p;
423 Если (slot.is_connected())
425   Записывает в p.p->cancellation_key_ значение iocp_op = &slot.template emplace<reactor_op_cancellation>( impl.socket_, iocp_op)
430 Объявляет — int op_type = start_null_buffers_receive_op(impl, flags, p.p, iocp_op);
431 Записывает в p.v значение p.p = 0
434 Если (slot.is_connected() && op_type != -1)
436   Вызывает static_cast<reactor_op_cancellation*>(iocp_op)->use_reactor( &get_reactor(), &impl.reactor_data_, op_type)
```

<a id="sym-2076081"></a>

## asio::detail::win_iocp_socket_service_base::receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 444 · function

```
size_t asio::detail::win_iocp_socket_service_base::receive_with_flags(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,asio::error_code & ec)
```

AST · строки 444–454

```
449 Объявляет — buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
452 Возвращает socket_ops::sync_recvmsg(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), in_flags, out_flags, ec)
```

<a id="sym-2076082"></a>

## asio::detail::win_iocp_socket_service_base::receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 457 · function

```
size_t asio::detail::win_iocp_socket_service_base::receive_with_flags(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,socket_base::message_flags & out_flags,asio::error_code & ec)
```

AST · строки 457–469

```
462 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
466 Записывает в out_flags значение 0
468 Возвращает 0
```

<a id="sym-2076083"></a>

## asio::detail::win_iocp_socket_service_base::async_receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 475 · function

```
void asio::detail::win_iocp_socket_service_base::async_receive_with_flags(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 475–503

```
480 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
484 Операция — typedef win_iocp_socket_recvmsg_op< MutableBufferSequence, Handler, IoExecutor> op;
486 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
488 Объявляет — operation* o = p.p = new (p.v) op(impl.cancel_token_, buffers, out_flags, handler, io_ex);
491 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_receive_with_flags"))
494 Объявляет — buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
498 Если (slot.is_connected())
499   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.socket_, o)
501 Вызывает start_receive_op(impl, bufs.buffers(), bufs.count(), in_flags, false, o)
502 Записывает в p.v значение p.p = 0
```

<a id="sym-2076084"></a>

## asio::detail::win_iocp_socket_service_base::async_receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 507 · function

```
void asio::detail::win_iocp_socket_service_base::async_receive_with_flags(base_implementation_type & impl,const null_buffers &,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 507–545

```
512 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
516 Операция — typedef win_iocp_null_buffers_op<Handler, IoExecutor> op;
517 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
519 Записывает в p.p значение new (p.v) op(impl.cancel_token_, handler, io_ex)
521 Вызывает ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_receive_with_flags(null_buffers)"))
525 Записывает в out_flags значение 0
528 Объявляет — operation* iocp_op = p.p;
529 Если (slot.is_connected())
531   Записывает в p.p->cancellation_key_ значение iocp_op = &slot.template emplace<reactor_op_cancellation>( impl.socket_, iocp_op)
536 Объявляет — int op_type = start_null_buffers_receive_op(impl, in_flags, p.p, iocp_op);
537 Записывает в p.v значение p.p = 0
540 Если (slot.is_connected() && op_type != -1)
542   Вызывает static_cast<reactor_op_cancellation*>(iocp_op)->use_reactor( &get_reactor(), &impl.reactor_data_, op_type)
```

<a id="sym-2076085"></a>

## asio::detail::win_iocp_socket_service_base::restart_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 548 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::restart_accept_op(socket_type s,socket_holder & new_socket,int family,int type,int protocol,void * output_buffer,DWORD address_length,long * cancel_requested,operation * op)
```

Комментарий исходника

```
Helper function to restart an asynchronous accept operation.
```

<a id="sym-2076086"></a>

## asio::detail::win_iocp_socket_service_base::do_open

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 555 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_socket_service_base::do_open(base_implementation_type & impl,int family,int type,int protocol,asio::error_code & ec)
```

Комментарий исходника

```
Open a new socket implementation.
```

<a id="sym-2076087"></a>

## asio::detail::win_iocp_socket_service_base::do_assign

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 560 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_socket_service_base::do_assign(base_implementation_type & impl,int type,socket_type native_socket,asio::error_code & ec)
```

Комментарий исходника

```
Assign a native socket to a socket implementation.
```

<a id="sym-2076088"></a>

## asio::detail::win_iocp_socket_service_base::start_send_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 565 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::start_send_op(base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,socket_base::message_flags flags,bool noop,operation * op)
```

Комментарий исходника

```
Helper function to start an asynchronous send operation.
```

<a id="sym-2076089"></a>

## asio::detail::win_iocp_socket_service_base::start_send_to_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 570 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::start_send_to_op(base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,const void * addr,int addrlen,socket_base::message_flags flags,operation * op)
```

Комментарий исходника

```
Helper function to start an asynchronous send_to operation.
```

<a id="sym-2076090"></a>

## asio::detail::win_iocp_socket_service_base::start_receive_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 575 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::start_receive_op(base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,socket_base::message_flags flags,bool noop,operation * op)
```

Комментарий исходника

```
Helper function to start an asynchronous receive operation.
```

<a id="sym-2076091"></a>

## asio::detail::win_iocp_socket_service_base::start_null_buffers_receive_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 580 · prototype

```
ASIO_DECL int asio::detail::win_iocp_socket_service_base::start_null_buffers_receive_op(base_implementation_type & impl,socket_base::message_flags flags,reactor_op * op,operation * iocp_op)
```

Комментарий исходника

```
Helper function to start an asynchronous null_buffers receive operation.
```

<a id="sym-2076092"></a>

## asio::detail::win_iocp_socket_service_base::start_receive_from_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 585 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::start_receive_from_op(base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,void * addr,socket_base::message_flags flags,int * addrlen,operation * op)
```

Комментарий исходника

```
Helper function to start an asynchronous receive_from operation.
```

<a id="sym-2076093"></a>

## asio::detail::win_iocp_socket_service_base::start_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 590 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::start_accept_op(base_implementation_type & impl,bool peer_is_open,socket_holder & new_socket,int family,int type,int protocol,void * output_buffer,DWORD address_length,operation * op)
```

Комментарий исходника

```
Helper function to start an asynchronous accept operation.
```

<a id="sym-2076094"></a>

## asio::detail::win_iocp_socket_service_base::start_reactor_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 595 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::start_reactor_op(base_implementation_type & impl,int op_type,reactor_op * op)
```

Комментарий исходника

```
Start an asynchronous read or write operation using the reactor.
```

<a id="sym-2076095"></a>

## asio::detail::win_iocp_socket_service_base::start_connect_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 599 · prototype

```
ASIO_DECL int asio::detail::win_iocp_socket_service_base::start_connect_op(base_implementation_type & impl,int family,int type,const void * remote_addr,std::size_t remote_addrlen,win_iocp_socket_connect_op_base * op,operation * iocp_op)
```

Комментарий исходника

```
Start the asynchronous connect operation using the reactor.
```

<a id="sym-2076096"></a>

## asio::detail::win_iocp_socket_service_base::close_for_destruction

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 605 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::close_for_destruction(base_implementation_type & impl)
```

Комментарий исходника

```
Helper function to close a socket when the associated object is being
destroyed.
```

<a id="sym-2076097"></a>

## asio::detail::win_iocp_socket_service_base::update_cancellation_thread_id

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 608 · prototype

```
ASIO_DECL void asio::detail::win_iocp_socket_service_base::update_cancellation_thread_id(base_implementation_type & impl)
```

Комментарий исходника

```
Update the ID of the thread from which cancellation is safe.
```

<a id="sym-2076098"></a>

## asio::detail::win_iocp_socket_service_base::get_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 614 · prototype

```
ASIO_DECL select_reactor & asio::detail::win_iocp_socket_service_base::get_reactor()
```

Комментарий исходника

```
Helper function to get the reactor. If no reactor has been created yet, a
new one is obtained from the execution context and a pointer to it is
cached in this service.
```

<a id="sym-2076099"></a>

## asio::detail::win_iocp_socket_service_base::get_connect_ex

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 623 · prototype

```
ASIO_DECL connect_ex_fn asio::detail::win_iocp_socket_service_base::get_connect_ex(base_implementation_type & impl,int type)
```

Комментарий исходника

```
Helper function to get the ConnectEx pointer. If no ConnectEx pointer has
been obtained yet, one is obtained using WSAIoctl and the pointer is
cached. Returns a null pointer if ConnectEx is not available.
```

<a id="sym-2076100"></a>

## asio::detail::win_iocp_socket_service_base::get_nt_set_info

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 633 · prototype

```
ASIO_DECL nt_set_info_fn asio::detail::win_iocp_socket_service_base::get_nt_set_info()
```

Комментарий исходника

```
Helper function to get the NtSetInformationFile function pointer. If no
NtSetInformationFile pointer has been obtained yet, one is obtained using
GetProcAddress and the pointer is cached. Returns a null pointer if
NtSetInformationFile is not available.
```

<a id="sym-2076101"></a>

## asio::detail::win_iocp_socket_service_base::interlocked_compare_exchange_pointer

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 639 · prototype

```
ASIO_DECL void * asio::detail::win_iocp_socket_service_base::interlocked_compare_exchange_pointer(void ** dest,void * exch,void * cmp)
```

Комментарий исходника

```
Helper function to emulate InterlockedCompareExchangePointer functionality
for:
- very old Platform SDKs; and
- platform SDKs where MSVC's /Wp64 option causes spurious warnings.
```

<a id="sym-2076102"></a>

## asio::detail::win_iocp_socket_service_base::interlocked_exchange_pointer

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 645 · prototype

```
ASIO_DECL void * asio::detail::win_iocp_socket_service_base::interlocked_exchange_pointer(void ** dest,void * val)
```

Комментарий исходника

```
Helper function to emulate InterlockedExchangePointer functionality for:
- very old Platform SDKs; and
- platform SDKs where MSVC's /Wp64 option causes spurious warnings.
```

<a id="sym-2076103"></a>

## asio::detail::win_iocp_socket_service_base::iocp_op_cancellation::iocp_op_cancellation

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 651 · function

```
asio::detail::win_iocp_socket_service_base::iocp_op_cancellation::iocp_op_cancellation(SOCKET s,operation * target)
```

AST · строки 651–656

```
652 Инициализирует — : operation(&iocp_op_cancellation::do_complete), socket_(s), target_(target)
655 Пустое тело функции.
```

<a id="sym-2076104"></a>

## asio::detail::win_iocp_socket_service_base::iocp_op_cancellation::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 658 · function

```
void asio::detail::win_iocp_socket_service_base::iocp_op_cancellation::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 658–664

```
662 Объявляет — iocp_op_cancellation* o = static_cast<iocp_op_cancellation*>(base);
663 Вызывает o->target_->complete(owner, result_ec, bytes_transferred)
```

<a id="sym-2076105"></a>

## asio::detail::win_iocp_socket_service_base::iocp_op_cancellation::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 666 · function

```
void asio::detail::win_iocp_socket_service_base::iocp_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 666–680

```
668 Ветка препроцессора — #if defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
669   Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
674     Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(socket_);
675     Вызывает ::CancelIoEx(sock_as_handle, this)
677   Ветка препроцессора — #else // defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
678     Операция — (void)type
```

<a id="sym-2076106"></a>

## asio::detail::win_iocp_socket_service_base::accept_op_cancellation::accept_op_cancellation

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 691 · function

```
asio::detail::win_iocp_socket_service_base::accept_op_cancellation::accept_op_cancellation(SOCKET s,operation * target)
```

AST · строки 691–697

```
692 Инициализирует — : operation(&iocp_op_cancellation::do_complete), socket_(s), target_(target), cancel_requested_(0)
696 Пустое тело функции.
```

<a id="sym-2076107"></a>

## asio::detail::win_iocp_socket_service_base::accept_op_cancellation::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 699 · function

```
void asio::detail::win_iocp_socket_service_base::accept_op_cancellation::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 699–705

```
703 Объявляет — accept_op_cancellation* o = static_cast<accept_op_cancellation*>(base);
704 Вызывает o->target_->complete(owner, result_ec, bytes_transferred)
```

<a id="sym-2076108"></a>

## asio::detail::win_iocp_socket_service_base::accept_op_cancellation::get_cancel_requested

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 707 · function

```
long * asio::detail::win_iocp_socket_service_base::accept_op_cancellation::get_cancel_requested()
```

Применяет унарный оператор & к cancel_requested_ и возвращает результат.

AST · строки 707–710

```
709 Возвращает &cancel_requested_
```

<a id="sym-2076109"></a>

## asio::detail::win_iocp_socket_service_base::accept_op_cancellation::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 712 · function

```
void asio::detail::win_iocp_socket_service_base::accept_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 712–726

```
714 Ветка препроцессора — #if defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
715   Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
720     Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(socket_);
721     Вызывает ::CancelIoEx(sock_as_handle, this)
723   Ветка препроцессора — #else // defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
724     Операция — (void)type
```

<a id="sym-2076110"></a>

## asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::reactor_op_cancellation

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 738 · function

```
asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::reactor_op_cancellation(SOCKET s,operation * base)
```

AST · строки 738–746

```
739 Инициализирует — : operation(&reactor_op_cancellation::do_complete), socket_(s), target_(base), reactor_(0), reactor_data_(0), op_type_(-1)
745 Пустое тело функции.
```

<a id="sym-2076111"></a>

## asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::use_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 748 · function

```
void asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::use_reactor(select_reactor * r,select_reactor::per_descriptor_data * p,int o)
```

AST · строки 748–754

```
751 Записывает в reactor_ значение r
752 Записывает в reactor_data_ значение p
753 Записывает в op_type_ значение o
```

<a id="sym-2076112"></a>

## asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 756 · function

```
void asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 756–762

```
760 Объявляет — reactor_op_cancellation* o = static_cast<reactor_op_cancellation*>(base);
761 Вызывает o->target_->complete(owner, result_ec, bytes_transferred)
```

<a id="sym-2076113"></a>

## asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_service_base.hpp, строка 764 · function

```
void asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 764–784

```
766 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
771   Если (reactor_)
773     Вызывает reactor_->cancel_ops_by_key(socket_, *reactor_data_, op_type_, this)
776   Иначе
778     Ветка препроцессора — #if defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
779       Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(socket_);
780       Вызывает ::CancelIoEx(sock_as_handle, this)
```

<a id="sym-2076114"></a>

## asio::detail::win_iocp_wait_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_wait_op.hpp, строка 41 · prototype

```
asio::detail::win_iocp_wait_op::ASIO_DEFINE_HANDLER_PTR(win_iocp_wait_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2076115"></a>

## asio::detail::win_iocp_wait_op::win_iocp_wait_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_wait_op.hpp, строка 43 · function

```
asio::detail::win_iocp_wait_op::win_iocp_wait_op(socket_ops::weak_cancel_token_type cancel_token,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 43–52

```
45 Инициализирует — : reactor_op(asio::error_code(), &win_iocp_wait_op::do_perform, &win_iocp_wait_op::do_complete), cancel_token_(cancel_token), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
51 Пустое тело функции.
```

<a id="sym-2076116"></a>

## asio::detail::win_iocp_wait_op::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_wait_op.hpp, строка 54 · function

```
status asio::detail::win_iocp_wait_op::do_perform(reactor_op *)
```

AST · строки 54–57

```
56 Возвращает done
```

<a id="sym-2076117"></a>

## asio::detail::win_iocp_wait_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_wait_op.hpp, строка 59 · function

```
void asio::detail::win_iocp_wait_op::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t)
```

AST · строки 59–115

```
63 Объявляет — asio::error_code ec(result_ec);
66 Вызывает ASIO_ASSUME(base != 0)
67 Объявляет — win_iocp_wait_op* o(static_cast<win_iocp_wait_op*>(base));
68 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
70 Вызывает ASIO_HANDLER_COMPLETION((*o))
73 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
78 Если (o->ec_)
79   Записывает в ec значение o->ec_
82 Если (ec.value() == ERROR_NETNAME_DELETED)
84   Если (o->cancel_token_.expired())
85     Записывает в ec значение asio::error::operation_aborted
86   Иначе
87     Записывает в ec значение asio::error::connection_reset
89 Иначе
89   Если (ec.value() == ERROR_PORT_UNREACHABLE)
91     Записывает в ec значение asio::error::connection_refused
94 Вызывает ASIO_ERROR_LOCATION(ec)
102 Объявляет — detail::binder1<Handler, asio::error_code> handler(o->handler_, ec);
104 Записывает в p.h значение asio::detail::addressof(handler.handler_)
105 Вызывает p.reset()
108 Если (owner)
110   Объявляет — fenced_block b(fenced_block::half);
111   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
112   Вызывает w.complete(handler, handler.handler_)
113   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2076118"></a>

## asio::detail::win_mutex::win_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/win_mutex.hpp, строка 38 · prototype

```
ASIO_DECL asio::detail::win_mutex::win_mutex()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2076119"></a>

## asio::detail::win_mutex::~win_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/win_mutex.hpp, строка 41 · function

```
asio::detail::win_mutex::~win_mutex()
```

AST · строки 41–44

```
43 Вызывает ::DeleteCriticalSection(&crit_section_)
```

<a id="sym-2076120"></a>

## asio::detail::win_mutex::lock

Source/ThirdParty/asio/1.30.2/asio/detail/win_mutex.hpp, строка 47 · function

```
void asio::detail::win_mutex::lock()
```

AST · строки 47–50

```
49 Вызывает ::EnterCriticalSection(&crit_section_)
```

<a id="sym-2076121"></a>

## asio::detail::win_mutex::unlock

Source/ThirdParty/asio/1.30.2/asio/detail/win_mutex.hpp, строка 53 · function

```
void asio::detail::win_mutex::unlock()
```

AST · строки 53–56

```
55 Вызывает ::LeaveCriticalSection(&crit_section_)
```

<a id="sym-2076122"></a>

## asio::detail::win_mutex::do_init

Source/ThirdParty/asio/1.30.2/asio/detail/win_mutex.hpp, строка 62 · prototype

```
ASIO_DECL int asio::detail::win_mutex::do_init()
```

Комментарий исходника

```
Initialisation must be performed in a separate function to the constructor
since the compiler does not support the use of structured exceptions and
C++ exceptions in the same function.
```

<a id="sym-2076123"></a>

## asio::detail::win_object_handle_service::implementation_type::implementation_type

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 51 · function

```
asio::detail::win_object_handle_service::implementation_type::implementation_type()
```

AST · строки 51–58

```
52 Инициализирует — : handle_(INVALID_HANDLE_VALUE), wait_handle_(INVALID_HANDLE_VALUE), owner_(0), next_(0), prev_(0)
57 Пустое тело функции.
```

<a id="sym-2076124"></a>

## asio::detail::win_object_handle_service::win_object_handle_service

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 87 · prototype

```
ASIO_DECL asio::detail::win_object_handle_service::win_object_handle_service(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2076125"></a>

## asio::detail::win_object_handle_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 90 · prototype

```
ASIO_DECL void asio::detail::win_object_handle_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2076126"></a>

## asio::detail::win_object_handle_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 93 · prototype

```
ASIO_DECL void asio::detail::win_object_handle_service::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new handle implementation.
```

<a id="sym-2076127"></a>

## asio::detail::win_object_handle_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 96 · prototype

```
ASIO_DECL void asio::detail::win_object_handle_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new handle implementation.
```

<a id="sym-2076128"></a>

## asio::detail::win_object_handle_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 100 · prototype

```
ASIO_DECL void asio::detail::win_object_handle_service::move_assign(implementation_type & impl,win_object_handle_service & other_service,implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another handle implementation.
```

<a id="sym-2076129"></a>

## asio::detail::win_object_handle_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 105 · prototype

```
ASIO_DECL void asio::detail::win_object_handle_service::destroy(implementation_type & impl)
```

Комментарий исходника

```
Destroy a handle implementation.
```

<a id="sym-2076130"></a>

## asio::detail::win_object_handle_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 108 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_object_handle_service::assign(implementation_type & impl,const native_handle_type & handle,asio::error_code & ec)
```

Комментарий исходника

```
Assign a native handle to a handle implementation.
```

<a id="sym-2076131"></a>

## asio::detail::win_object_handle_service::is_open

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 112 · function

```
bool asio::detail::win_object_handle_service::is_open(const implementation_type & impl) const
```

AST · строки 112–115

```
114 Возвращает impl.handle_ != INVALID_HANDLE_VALUE && impl.handle_ != 0
```

<a id="sym-2076132"></a>

## asio::detail::win_object_handle_service::close

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 118 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_object_handle_service::close(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Destroy a handle implementation.
```

<a id="sym-2076133"></a>

## asio::detail::win_object_handle_service::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 122 · function

```
native_handle_type asio::detail::win_object_handle_service::native_handle(const implementation_type & impl) const
```

AST · строки 122–125

```
124 Возвращает impl.handle_
```

<a id="sym-2076134"></a>

## asio::detail::win_object_handle_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 128 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_object_handle_service::cancel(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the handle.
```

<a id="sym-2076135"></a>

## asio::detail::win_object_handle_service::wait

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 132 · prototype

```
ASIO_DECL void asio::detail::win_object_handle_service::wait(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Perform a synchronous wait for the object to enter a signalled state.
```

<a id="sym-2076136"></a>

## asio::detail::win_object_handle_service::async_wait

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 137 · function

```
void asio::detail::win_object_handle_service::async_wait(implementation_type & impl,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 137–151

```
141 Операция — typedef wait_handler<Handler, IoExecutor> op;
142 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
144 Записывает в p.p значение new (p.v) op(handler, io_ex)
146 Вызывает ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "object_handle", &impl, reinterpret_cast<uintmax_t>(impl.wait_handle_), "async_wait"))
149 Вызывает start_wait_op(impl, p.p)
150 Записывает в p.v значение p.p = 0
```

<a id="sym-2076137"></a>

## asio::detail::win_object_handle_service::start_wait_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 155 · prototype

```
ASIO_DECL void asio::detail::win_object_handle_service::start_wait_op(implementation_type & impl,wait_op * op)
```

Комментарий исходника

```
Helper function to start an asynchronous wait operation.
```

<a id="sym-2076138"></a>

## asio::detail::win_object_handle_service::register_wait_callback

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 158 · prototype

```
ASIO_DECL void asio::detail::win_object_handle_service::register_wait_callback(implementation_type & impl,mutex::scoped_lock & lock)
```

Комментарий исходника

```
Helper function to register a wait operation.
```

<a id="sym-2076139"></a>

## asio::detail::win_object_handle_service::wait_callback

Source/ThirdParty/asio/1.30.2/asio/detail/win_object_handle_service.hpp, строка 162 · prototype

```
ASIO_DECL VOID CALLBACK asio::detail::win_object_handle_service::wait_callback(PVOID param,BOOLEAN timeout)
```

Комментарий исходника

```
Callback function invoked when the registered wait completes.
```

<a id="sym-2076140"></a>

## asio::detail::win_static_mutex::init

Source/ThirdParty/asio/1.30.2/asio/detail/win_static_mutex.hpp, строка 34 · prototype

```
ASIO_DECL void asio::detail::win_static_mutex::init()
```

Комментарий исходника

```
Initialise the mutex.
```

<a id="sym-2076141"></a>

## asio::detail::win_static_mutex::do_init

Source/ThirdParty/asio/1.30.2/asio/detail/win_static_mutex.hpp, строка 39 · prototype

```
ASIO_DECL int asio::detail::win_static_mutex::do_init()
```

Комментарий исходника

```
Initialisation must be performed in a separate function to the "public"
init() function since the compiler does not support the use of structured
exceptions and C++ exceptions in the same function.
```

<a id="sym-2076142"></a>

## asio::detail::win_static_mutex::lock

Source/ThirdParty/asio/1.30.2/asio/detail/win_static_mutex.hpp, строка 42 · function

```
void asio::detail::win_static_mutex::lock()
```

AST · строки 42–45

```
44 Вызывает ::EnterCriticalSection(&crit_section_)
```

<a id="sym-2076143"></a>

## asio::detail::win_static_mutex::unlock

Source/ThirdParty/asio/1.30.2/asio/detail/win_static_mutex.hpp, строка 48 · function

```
void asio::detail::win_static_mutex::unlock()
```

AST · строки 48–51

```
50 Вызывает ::LeaveCriticalSection(&crit_section_)
```

<a id="sym-2076144"></a>

## asio::detail::win_thread_function

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 33 · prototype

```
ASIO_DECL unsigned int __stdcall asio::detail::win_thread_function(void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2076145"></a>

## asio::detail::apc_function

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 36 · prototype

```
ASIO_DECL void __stdcall asio::detail::apc_function(ULONG data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2076146"></a>

## asio::detail::apc_function

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 38 · prototype

```
ASIO_DECL void __stdcall asio::detail::apc_function(ULONG_PTR data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2076147"></a>

## asio::detail::win_thread_base::terminate_threads

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 45 · function

```
bool asio::detail::win_thread_base::terminate_threads()
```

AST · строки 45–48

```
47 Возвращает ::InterlockedExchangeAdd(&terminate_threads_, 0) != 0
```

<a id="sym-2076148"></a>

## asio::detail::win_thread_base::set_terminate_threads

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 50 · function

```
void asio::detail::win_thread_base::set_terminate_threads(bool b)
```

AST · строки 50–53

```
52 Вызывает ::InterlockedExchange(&terminate_threads_, b ? 1 : 0)
```

<a id="sym-2076149"></a>

## asio::detail::win_thread::win_thread

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 69 · function

```
asio::detail::win_thread::win_thread(Function f,unsigned int stack_size=0)
```

AST · строки 69–74

```
70 Инициализирует — : thread_(0), exit_event_(0)
73 Вызывает start_thread(new func<Function>(f), stack_size)
```

<a id="sym-2076150"></a>

## asio::detail::win_thread::~win_thread

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 77 · prototype

```
ASIO_DECL asio::detail::win_thread::~win_thread()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2076151"></a>

## asio::detail::win_thread::join

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 80 · prototype

```
ASIO_DECL void asio::detail::win_thread::join()
```

Комментарий исходника

```
Wait for the thread to exit.
```

<a id="sym-2076152"></a>

## asio::detail::win_thread::hardware_concurrency

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 83 · prototype

```
ASIO_DECL std::size_t asio::detail::win_thread::hardware_concurrency()
```

Комментарий исходника

```
Get number of CPUs.
```

<a id="sym-2076153"></a>

## asio::detail::win_thread::func_base::~func_base

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 97 · function

```
asio::detail::win_thread::func_base::~func_base()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-2076154"></a>

## asio::detail::win_thread::func_base::run

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 98 · prototype

```
void asio::detail::win_thread::func_base::run()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076155"></a>

## asio::detail::win_thread::auto_func_base_ptr::~auto_func_base_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 106 · function

```
asio::detail::win_thread::auto_func_base_ptr::~auto_func_base_ptr()
```

AST · строки 106–106

```
106 Операция — delete ptr
```

<a id="sym-2076156"></a>

## asio::detail::win_thread::func::func

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 114 · function

```
asio::detail::win_thread::func::func(Function f)
```

AST · строки 114–117

```
115 Инициализирует — : f_(f)
116 Пустое тело функции.
```

<a id="sym-2076157"></a>

## asio::detail::win_thread::func::run

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 119 · function

```
void asio::detail::win_thread::func::run()
```

Передаёт управление f_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает f_()
```

<a id="sym-2076158"></a>

## asio::detail::win_thread::start_thread

Source/ThirdParty/asio/1.30.2/asio/detail/win_thread.hpp, строка 128 · prototype

```
ASIO_DECL void asio::detail::win_thread::start_thread(func_base * arg,unsigned int stack_size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 73](symbols-2077.md#sym-2076149)

<a id="sym-2076159"></a>

## asio::detail::win_tss_ptr_create

Source/ThirdParty/asio/1.30.2/asio/detail/win_tss_ptr.hpp, строка 31 · prototype

```
ASIO_DECL DWORD asio::detail::win_tss_ptr_create()
```

Комментарий исходника

```
Helper function to create thread-specific storage.
```

<a id="sym-2076160"></a>

## asio::detail::win_tss_ptr::win_tss_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/win_tss_ptr.hpp, строка 39 · function

```
asio::detail::win_tss_ptr::win_tss_ptr()
```

AST · строки 39–42

```
40 Инициализирует — : tss_key_(win_tss_ptr_create())
41 Пустое тело функции.
```

<a id="sym-2076161"></a>

## asio::detail::win_tss_ptr::~win_tss_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/win_tss_ptr.hpp, строка 45 · function

```
asio::detail::win_tss_ptr::~win_tss_ptr()
```

AST · строки 45–48

```
47 Вызывает ::TlsFree(tss_key_)
```

<a id="sym-2076162"></a>

## asio::detail::win_tss_ptr::operator T*

Source/ThirdParty/asio/1.30.2/asio/detail/win_tss_ptr.hpp, строка 51 · function

```
asio::detail::win_tss_ptr::operator T*() const
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<T*>(::TlsGetValue(tss_key_))
```

<a id="sym-2076163"></a>

## asio::detail::win_tss_ptr::operator =

Source/ThirdParty/asio/1.30.2/asio/detail/win_tss_ptr.hpp, строка 57 · function

```
void asio::detail::win_tss_ptr::operator =(T * value)
```

AST · строки 57–60

```
59 Вызывает ::TlsSetValue(tss_key_, value)
```

<a id="sym-2076164"></a>

## asio::detail::winapp_thread_function

Source/ThirdParty/asio/1.30.2/asio/detail/winapp_thread.hpp, строка 33 · prototype

```
DWORD WINAPI asio::detail::winapp_thread_function(LPVOID arg)
```

[Разбор связанной реализации](symbols-2077.md#sym-2076173)

<a id="sym-2076165"></a>

## asio::detail::winapp_thread::winapp_thread

Source/ThirdParty/asio/1.30.2/asio/detail/winapp_thread.hpp, строка 41 · function

```
asio::detail::winapp_thread::winapp_thread(Function f,unsigned int=0)
```

AST · строки 41–55

```
43 Объявляет — scoped_ptr<func_base> arg(new func<Function>(f));
44 Объявляет — DWORD thread_id = 0;
45 Записывает в thread_ значение ::CreateThread(0, 0, winapp_thread_function, arg.get(), 0, &thread_id)
47 Если (!thread_)
49   Объявляет — DWORD last_error = ::GetLastError();
50   Объявляет — asio::error_code ec(last_error, asio::error::get_system_category());
52   Вызывает asio::detail::throw_error(ec, "thread")
54 Вызывает arg.release()
```

<a id="sym-2076166"></a>

## asio::detail::winapp_thread::~winapp_thread

Source/ThirdParty/asio/1.30.2/asio/detail/winapp_thread.hpp, строка 58 · function

```
asio::detail::winapp_thread::~winapp_thread()
```

AST · строки 58–61

```
60 Вызывает ::CloseHandle(thread_)
```

<a id="sym-2076167"></a>

## asio::detail::winapp_thread::join

Source/ThirdParty/asio/1.30.2/asio/detail/winapp_thread.hpp, строка 64 · function

```
void asio::detail::winapp_thread::join()
```

AST · строки 64–67

```
66 Вызывает ::WaitForSingleObjectEx(thread_, INFINITE, false)
```

<a id="sym-2076168"></a>

## asio::detail::winapp_thread::hardware_concurrency

Source/ThirdParty/asio/1.30.2/asio/detail/winapp_thread.hpp, строка 70 · function

```
std::size_t asio::detail::winapp_thread::hardware_concurrency()
```

AST · строки 70–75

```
72 Объявляет — SYSTEM_INFO system_info;
73 Вызывает ::GetNativeSystemInfo(&system_info)
74 Возвращает system_info.dwNumberOfProcessors
```

<a id="sym-2076169"></a>

## asio::detail::winapp_thread::func_base::~func_base

Source/ThirdParty/asio/1.30.2/asio/detail/winapp_thread.hpp, строка 83 · function

```
asio::detail::winapp_thread::func_base::~func_base()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-2076170"></a>

## asio::detail::winapp_thread::func_base::run

Source/ThirdParty/asio/1.30.2/asio/detail/winapp_thread.hpp, строка 84 · prototype

```
void asio::detail::winapp_thread::func_base::run()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076171"></a>

## asio::detail::winapp_thread::func::func

Source/ThirdParty/asio/1.30.2/asio/detail/winapp_thread.hpp, строка 92 · function

```
asio::detail::winapp_thread::func::func(Function f)
```

AST · строки 92–95

```
93 Инициализирует — : f_(f)
94 Пустое тело функции.
```

<a id="sym-2076172"></a>

## asio::detail::winapp_thread::func::run

Source/ThirdParty/asio/1.30.2/asio/detail/winapp_thread.hpp, строка 97 · function

```
void asio::detail::winapp_thread::func::run()
```

Передаёт управление f_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает f_()
```

<a id="sym-2076173"></a>

## asio::detail::winapp_thread_function

Source/ThirdParty/asio/1.30.2/asio/detail/winapp_thread.hpp, строка 109 · function

```
DWORD WINAPI asio::detail::winapp_thread_function(LPVOID arg)
```

AST · строки 109–115

```
111 Объявляет — scoped_ptr<winapp_thread::func_base> func( static_cast<winapp_thread::func_base*>(arg));
113 Вызывает func->run()
114 Возвращает 0
```

<a id="sym-2076174"></a>

## asio::detail::wince_thread_function

Source/ThirdParty/asio/1.30.2/asio/detail/wince_thread.hpp, строка 33 · prototype

```
DWORD WINAPI asio::detail::wince_thread_function(LPVOID arg)
```

[Разбор связанной реализации](symbols-2077.md#sym-2076183)

<a id="sym-2076175"></a>

## asio::detail::wince_thread::wince_thread

Source/ThirdParty/asio/1.30.2/asio/detail/wince_thread.hpp, строка 41 · function

```
asio::detail::wince_thread::wince_thread(Function f,unsigned int=0)
```

AST · строки 41–55

```
43 Объявляет — scoped_ptr<func_base> arg(new func<Function>(f));
44 Объявляет — DWORD thread_id = 0;
45 Записывает в thread_ значение ::CreateThread(0, 0, wince_thread_function, arg.get(), 0, &thread_id)
47 Если (!thread_)
49   Объявляет — DWORD last_error = ::GetLastError();
50   Объявляет — asio::error_code ec(last_error, asio::error::get_system_category());
52   Вызывает asio::detail::throw_error(ec, "thread")
54 Вызывает arg.release()
```

<a id="sym-2076176"></a>

## asio::detail::wince_thread::~wince_thread

Source/ThirdParty/asio/1.30.2/asio/detail/wince_thread.hpp, строка 58 · function

```
asio::detail::wince_thread::~wince_thread()
```

AST · строки 58–61

```
60 Вызывает ::CloseHandle(thread_)
```

<a id="sym-2076177"></a>

## asio::detail::wince_thread::join

Source/ThirdParty/asio/1.30.2/asio/detail/wince_thread.hpp, строка 64 · function

```
void asio::detail::wince_thread::join()
```

AST · строки 64–67

```
66 Вызывает ::WaitForSingleObject(thread_, INFINITE)
```

<a id="sym-2076178"></a>

## asio::detail::wince_thread::hardware_concurrency

Source/ThirdParty/asio/1.30.2/asio/detail/wince_thread.hpp, строка 70 · function

```
std::size_t asio::detail::wince_thread::hardware_concurrency()
```

AST · строки 70–75

```
72 Объявляет — SYSTEM_INFO system_info;
73 Вызывает ::GetSystemInfo(&system_info)
74 Возвращает system_info.dwNumberOfProcessors
```

<a id="sym-2076179"></a>

## asio::detail::wince_thread::func_base::~func_base

Source/ThirdParty/asio/1.30.2/asio/detail/wince_thread.hpp, строка 83 · function

```
asio::detail::wince_thread::func_base::~func_base()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-2076180"></a>

## asio::detail::wince_thread::func_base::run

Source/ThirdParty/asio/1.30.2/asio/detail/wince_thread.hpp, строка 84 · prototype

```
void asio::detail::wince_thread::func_base::run()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076181"></a>

## asio::detail::wince_thread::func::func

Source/ThirdParty/asio/1.30.2/asio/detail/wince_thread.hpp, строка 92 · function

```
asio::detail::wince_thread::func::func(Function f)
```

AST · строки 92–95

```
93 Инициализирует — : f_(f)
94 Пустое тело функции.
```

<a id="sym-2076182"></a>

## asio::detail::wince_thread::func::run

Source/ThirdParty/asio/1.30.2/asio/detail/wince_thread.hpp, строка 97 · function

```
void asio::detail::wince_thread::func::run()
```

Передаёт управление f_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает f_()
```

<a id="sym-2076183"></a>

## asio::detail::wince_thread_function

Source/ThirdParty/asio/1.30.2/asio/detail/wince_thread.hpp, строка 109 · function

```
DWORD WINAPI asio::detail::wince_thread_function(LPVOID arg)
```

AST · строки 109–115

```
111 Объявляет — scoped_ptr<wince_thread::func_base> func( static_cast<wince_thread::func_base*>(arg));
113 Вызывает func->run()
114 Возвращает 0
```

<a id="sym-2076184"></a>

## asio::detail::winrt_async_manager::winrt_async_manager

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_manager.hpp, строка 44 · function

```
asio::detail::winrt_async_manager::winrt_async_manager(execution_context & context)
```

AST · строки 44–49

```
45 Инициализирует — : execution_context_service_base<winrt_async_manager>(context), scheduler_(use_service<scheduler_impl>(context)), outstanding_ops_(1)
48 Пустое тело функции.
```

<a id="sym-2076185"></a>

## asio::detail::winrt_async_manager::~winrt_async_manager

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_manager.hpp, строка 52 · function

```
asio::detail::winrt_async_manager::~winrt_async_manager()
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-2076186"></a>

## asio::detail::winrt_async_manager::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_manager.hpp, строка 57 · function

```
void asio::detail::winrt_async_manager::shutdown()
```

AST · строки 57–65

```
59 Если (--outstanding_ops_ > 0)
62   Объявляет — std::future<void> f = promise_.get_future();
63   Вызывает f.wait()
```

<a id="sym-2076187"></a>

## asio::detail::winrt_async_manager::__anonbcc1f6e90102

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_manager.hpp, строка 78 · function

```
asio::detail::winrt_async_manager::__anonbcc1f6e90102(IAsyncAction^ action, AsyncStatus status)
```

Лямбда AST · строки 78–93

```
77 Захват лямбды — [promise]
79 Выбор ветви — switch (status)
81   Ветка AsyncStatus::Canceled
82     Вызывает promise->set_value(asio::error::operation_aborted)
83     Выходит из ближайшего цикла или switch — break;
84   Ветка AsyncStatus::Error
85   Ветка AsyncStatus::Completed
86   Ветка default
87     Объявляет — asio::error_code ec( action->ErrorCode.Value, asio::system_category());
90     Вызывает promise->set_value(ec)
91     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2076188"></a>

## asio::detail::winrt_async_manager::__anonbcc1f6e90202

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_manager.hpp, строка 110 · function

```
asio::detail::winrt_async_manager::__anonbcc1f6e90202(IAsyncOperation<TResult>^ operation, AsyncStatus status)
```

Лямбда AST · строки 110–125

```
109 Захват лямбды — [promise]
111 Выбор ветви — switch (status)
113   Ветка AsyncStatus::Canceled
114     Вызывает promise->set_value(asio::error::operation_aborted)
115     Выходит из ближайшего цикла или switch — break;
116   Ветка AsyncStatus::Error
117   Ветка AsyncStatus::Completed
118   Ветка default
119     Объявляет — asio::error_code ec( operation->ErrorCode.Value, asio::system_category());
122     Вызывает promise->set_value(ec)
123     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2076189"></a>

## asio::detail::winrt_async_manager::__anonbcc1f6e90302

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_manager.hpp, строка 147 · function

```
asio::detail::winrt_async_manager::__anonbcc1f6e90302(IAsyncOperationWithProgress<TResult, TProgress>^ operation, AsyncStatus status)
```

Лямбда AST · строки 147–164

```
145 Захват лямбды — [promise]
148 Выбор ветви — switch (status)
150   Ветка AsyncStatus::Canceled
151     Вызывает promise->set_value(asio::error::operation_aborted)
152     Выходит из ближайшего цикла или switch — break;
153   Ветка AsyncStatus::Started
154     Выходит из ближайшего цикла или switch — break;
155   Ветка AsyncStatus::Error
156   Ветка AsyncStatus::Completed
157   Ветка default
158     Объявляет — asio::error_code ec( operation->ErrorCode.Value, asio::system_category());
161     Вызывает promise->set_value(ec)
162     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2076190"></a>

## asio::detail::winrt_async_manager::__anonbcc1f6e90402

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_manager.hpp, строка 178 · function

```
asio::detail::winrt_async_manager::__anonbcc1f6e90402(IAsyncAction^ action, AsyncStatus status)
```

Лямбда AST · строки 178–197

```
177 Захват лямбды — [this, handler]
179 Выбор ветви — switch (status)
181   Ветка AsyncStatus::Canceled
182     Записывает в handler->ec_ значение asio::error::operation_aborted
183     Выходит из ближайшего цикла или switch — break;
184   Ветка AsyncStatus::Started
185     Завершает вызов без значения
186   Ветка AsyncStatus::Completed
187   Ветка AsyncStatus::Error
188   Ветка default
189     Записывает в handler->ec_ значение asio::error_code( action->ErrorCode.Value, asio::system_category())
192     Выходит из ближайшего цикла или switch — break;
194 Вызывает scheduler_.post_deferred_completion(handler)
195 Если (--outstanding_ops_ == 0)
196   Вызывает promise_.set_value()
```

<a id="sym-2076191"></a>

## asio::detail::winrt_async_manager::work_started

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_manager.hpp, строка 199 · prototype

```
scheduler_. asio::detail::winrt_async_manager::work_started()
```

Реализация для этой записи пока не установлена.

<a id="sym-2076192"></a>

## asio::detail::winrt_async_manager::__anonbcc1f6e90502

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_manager.hpp, строка 213 · function

```
asio::detail::winrt_async_manager::__anonbcc1f6e90502(IAsyncOperation<TResult>^ operation, AsyncStatus status)
```

Лямбда AST · строки 213–234

```
212 Захват лямбды — [this, handler]
214 Выбор ветви — switch (status)
216   Ветка AsyncStatus::Canceled
217     Записывает в handler->ec_ значение asio::error::operation_aborted
218     Выходит из ближайшего цикла или switch — break;
219   Ветка AsyncStatus::Started
220     Завершает вызов без значения
221   Ветка AsyncStatus::Completed
222     Записывает в handler->result_ значение operation->GetResults()
224   Ветка AsyncStatus::Error
225   Ветка default
226     Записывает в handler->ec_ значение asio::error_code( operation->ErrorCode.Value, asio::system_category())
229     Выходит из ближайшего цикла или switch — break;
231 Вызывает scheduler_.post_deferred_completion(handler)
232 Если (--outstanding_ops_ == 0)
233   Вызывает promise_.set_value()
```

<a id="sym-2076193"></a>

## asio::detail::winrt_async_manager::work_started

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_manager.hpp, строка 236 · prototype

```
scheduler_. asio::detail::winrt_async_manager::work_started()
```

Реализация для этой записи пока не установлена.

<a id="sym-2076194"></a>

## asio::detail::winrt_async_manager::__anonbcc1f6e90602

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_manager.hpp, строка 254 · function

```
asio::detail::winrt_async_manager::__anonbcc1f6e90602(IAsyncOperationWithProgress< TResult, TProgress>^ operation, AsyncStatus status)
```

Лямбда AST · строки 254–275

```
252 Захват лямбды — [this, handler]
255 Выбор ветви — switch (status)
257   Ветка AsyncStatus::Canceled
258     Записывает в handler->ec_ значение asio::error::operation_aborted
259     Выходит из ближайшего цикла или switch — break;
260   Ветка AsyncStatus::Started
261     Завершает вызов без значения
262   Ветка AsyncStatus::Completed
263     Записывает в handler->result_ значение operation->GetResults()
265   Ветка AsyncStatus::Error
266   Ветка default
267     Записывает в handler->ec_ значение asio::error_code( operation->ErrorCode.Value, asio::system_category())
270     Выходит из ближайшего цикла или switch — break;
272 Вызывает scheduler_.post_deferred_completion(handler)
273 Если (--outstanding_ops_ == 0)
274   Вызывает promise_.set_value()
```

<a id="sym-2076195"></a>

## asio::detail::winrt_async_manager::work_started

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_manager.hpp, строка 277 · prototype

```
scheduler_. asio::detail::winrt_async_manager::work_started()
```

Реализация для этой записи пока не установлена.

<a id="sym-2076196"></a>

## asio::detail::winrt_async_op::winrt_async_op

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_op.hpp, строка 38 · function

```
asio::detail::winrt_async_op::winrt_async_op(func_type complete_func)
```

AST · строки 38–42

```
39 Инициализирует — : operation(complete_func), result_()
41 Пустое тело функции.
```

<a id="sym-2076197"></a>

## asio::detail::winrt_async_op::winrt_async_op

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_async_op.hpp, строка 54 · function

```
asio::detail::winrt_async_op::winrt_async_op(func_type complete_func)
```

AST · строки 54–57

```
55 Инициализирует — : operation(complete_func)
56 Пустое тело функции.
```

<a id="sym-2076198"></a>

## asio::detail::winrt_resolve_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolve_op.hpp, строка 43 · prototype

```
asio::detail::winrt_resolve_op::ASIO_DEFINE_HANDLER_PTR(winrt_resolve_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2076199"></a>

## asio::detail::winrt_resolve_op::winrt_resolve_op

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolve_op.hpp, строка 49 · function

```
asio::detail::winrt_resolve_op::winrt_resolve_op(const query_type & query,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 49–59

```
51 Инициализирует — : winrt_async_op< Windows::Foundation::Collections::IVectorView< Windows::Networking::EndpointPair^>^>( &winrt_resolve_op::do_complete), query_(query), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
58 Пустое тело функции.
```

<a id="sym-2076200"></a>

## asio::detail::winrt_resolve_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolve_op.hpp, строка 61 · function

```
void asio::detail::winrt_resolve_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST с фрагментами · строки 61–110

```
65 Вызывает ASIO_ASSUME(base != 0)
66 Объявляет — winrt_resolve_op* o(static_cast<winrt_resolve_op*>(base));
67 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
69 Вызывает ASIO_HANDLER_COMPLETION((*o))
72 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
76 Объявляет — results_type results = results_type();
77 Если (!o->ec_)
79   Защищённый блок — try
81     Записывает в results значение results_type::create(o->result_, o->query_.hints(), o->query_.host_name(), o->query_.service_name())
84     Обработчик исключения — catch (Platform::Exception^ e)
86       Записывает в o->ec_ значение asio::error_code(e->HResult, asio::system_category())
97 Объявляет — detail::binder2<Handler, asio::error_code, results_type> handler(o->handler_, o->ec_, results);
99 Записывает в p.h значение asio::detail::addressof(handler.handler_)
100 Вызывает p.reset()
103 Если (owner)
105   Объявляет — fenced_block b(fenced_block::half);
106   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
107   Вызывает w.complete(handler, handler.handler_)
108   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2076201"></a>

## asio::detail::winrt_resolver_service::winrt_resolver_service

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolver_service.hpp, строка 63 · function

```
asio::detail::winrt_resolver_service::winrt_resolver_service(execution_context & context)
```

AST · строки 63–69

```
64 Инициализирует — : execution_context_service_base< winrt_resolver_service<Protocol>>(context), scheduler_(use_service<scheduler_impl>(context)), async_manager_(use_service<winrt_async_manager>(context))
68 Пустое тело функции.
```

<a id="sym-2076202"></a>

## asio::detail::winrt_resolver_service::~winrt_resolver_service

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolver_service.hpp, строка 72 · function

```
asio::detail::winrt_resolver_service::~winrt_resolver_service()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-2076203"></a>

## asio::detail::winrt_resolver_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolver_service.hpp, строка 77 · function

```
void asio::detail::winrt_resolver_service::shutdown()
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-2076204"></a>

## asio::detail::winrt_resolver_service::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolver_service.hpp, строка 82 · function

```
void asio::detail::winrt_resolver_service::notify_fork(execution_context::fork_event)
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-2076205"></a>

## asio::detail::winrt_resolver_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolver_service.hpp, строка 87 · function

```
void asio::detail::winrt_resolver_service::construct(implementation_type &)
```

AST · строки 87–89

```
88 Пустое тело функции.
```

<a id="sym-2076206"></a>

## asio::detail::winrt_resolver_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolver_service.hpp, строка 92 · function

```
void asio::detail::winrt_resolver_service::move_construct(implementation_type &,implementation_type &)
```

AST · строки 92–95

```
94 Пустое тело функции.
```

<a id="sym-2076207"></a>

## asio::detail::winrt_resolver_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolver_service.hpp, строка 98 · function

```
void asio::detail::winrt_resolver_service::move_assign(implementation_type &,winrt_resolver_service &,implementation_type &)
```

AST · строки 98–101

```
100 Пустое тело функции.
```

<a id="sym-2076208"></a>

## asio::detail::winrt_resolver_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolver_service.hpp, строка 104 · function

```
void asio::detail::winrt_resolver_service::destroy(implementation_type &)
```

AST · строки 104–106

```
105 Пустое тело функции.
```

<a id="sym-2076209"></a>

## asio::detail::winrt_resolver_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolver_service.hpp, строка 109 · function

```
void asio::detail::winrt_resolver_service::cancel(implementation_type &)
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-2076210"></a>

## asio::detail::winrt_resolver_service::resolve

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolver_service.hpp, строка 114 · function

```
results_type asio::detail::winrt_resolver_service::resolve(implementation_type &,const query_type & query,asio::error_code & ec)
```

AST с фрагментами · строки 114–138

```
117 Защищённый блок — try
119   Объявляет — using namespace Windows::Networking::Sockets;
120   Объявляет — auto endpoint_pairs = async_manager_.sync( DatagramSocket::GetEndpointPairsAsync( winrt_utils::host_name(query.host_name()), winrt_utils::string(query.service_name())), ec);
125   Если (ec)
126     Возвращает results_type()
128   Возвращает results_type::create( endpoint_pairs, query.hints(), query.host_name(), query.service_name())
132   Обработчик исключения — catch (Platform::Exception^ e)
134     Записывает в ec значение asio::error_code(e->HResult, asio::system_category())
136     Возвращает results_type()
```

<a id="sym-2076211"></a>

## asio::detail::winrt_resolver_service::async_resolve

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolver_service.hpp, строка 142 · function

```
void asio::detail::winrt_resolver_service::async_resolve(implementation_type & impl,const query_type & query,Handler & handler,const IoExecutor & io_ex)
```

AST с фрагментами · строки 142–173

```
145 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
149 Операция — typedef winrt_resolve_op<Protocol, Handler, IoExecutor> op;
150 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
152 Записывает в p.p значение new (p.v) op(query, handler, io_ex)
154 Вызывает ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "resolver", &impl, 0, "async_resolve"))
156 Операция — (void)impl
158 Защищённый блок — try
160   Объявляет — using namespace Windows::Networking::Sockets;
161   Вызывает async_manager_.async(DatagramSocket::GetEndpointPairsAsync( winrt_utils::host_name(query.host_name()), winrt_utils::string(query.service_name())), p.p)
164   Записывает в p.v значение p.p = 0
166   Обработчик исключения — catch (Platform::Exception^ e)
168     Записывает в p.p->ec_ значение asio::error_code( e->HResult, asio::system_category())
170     Вызывает scheduler_.post_immediate_completion(p.p, is_continuation)
171     Записывает в p.v значение p.p = 0
```

<a id="sym-2076212"></a>

## asio::detail::winrt_resolver_service::resolve

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolver_service.hpp, строка 176 · function

```
results_type asio::detail::winrt_resolver_service::resolve(implementation_type &,const endpoint_type &,asio::error_code & ec)
```

AST · строки 176–181

```
179 Записывает в ec значение asio::error::operation_not_supported
180 Возвращает results_type()
```

<a id="sym-2076213"></a>

## asio::detail::winrt_resolver_service::async_resolve

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_resolver_service.hpp, строка 185 · function

```
void asio::detail::winrt_resolver_service::async_resolve(implementation_type &,const endpoint_type &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 185–191

```
188 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
189 Объявляет — const results_type results;
190 Вызывает asio::post(io_ex, detail::bind_handler(handler, ec, results))
```

<a id="sym-2076214"></a>

## asio::detail::winrt_socket_connect_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_socket_connect_op.hpp, строка 41 · prototype

```
asio::detail::winrt_socket_connect_op::ASIO_DEFINE_HANDLER_PTR(winrt_socket_connect_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2076215"></a>

## asio::detail::winrt_socket_connect_op::winrt_socket_connect_op

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_socket_connect_op.hpp, строка 43 · function

```
asio::detail::winrt_socket_connect_op::winrt_socket_connect_op(Handler & handler,const IoExecutor & io_ex)
```

AST · строки 43–48

```
44 Инициализирует — : winrt_async_op<void>(&winrt_socket_connect_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
47 Пустое тело функции.
```

<a id="sym-2076216"></a>

## asio::detail::winrt_socket_connect_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_socket_connect_op.hpp, строка 50 · function

```
void asio::detail::winrt_socket_connect_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 50–84

```
54 Вызывает ASIO_ASSUME(base != 0)
55 Объявляет — winrt_socket_connect_op* o(static_cast<winrt_socket_connect_op*>(base));
56 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
58 Вызывает ASIO_HANDLER_COMPLETION((*o))
61 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
71 Объявляет — detail::binder1<Handler, asio::error_code> handler(o->handler_, o->ec_);
73 Записывает в p.h значение asio::detail::addressof(handler.handler_)
74 Вызывает p.reset()
77 Если (owner)
79   Объявляет — fenced_block b(fenced_block::half);
80   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
81   Вызывает w.complete(handler, handler.handler_)
82   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2076217"></a>

## asio::detail::winrt_socket_recv_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_socket_recv_op.hpp, строка 41 · prototype

```
asio::detail::winrt_socket_recv_op::ASIO_DEFINE_HANDLER_PTR(winrt_socket_recv_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2076218"></a>

## asio::detail::winrt_socket_recv_op::winrt_socket_recv_op

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_socket_recv_op.hpp, строка 43 · function

```
asio::detail::winrt_socket_recv_op::winrt_socket_recv_op(const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 43–51

```
45 Инициализирует — : winrt_async_op<Windows::Storage::Streams::IBuffer^>( &winrt_socket_recv_op::do_complete), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
50 Пустое тело функции.
```

<a id="sym-2076219"></a>

## asio::detail::winrt_socket_recv_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_socket_recv_op.hpp, строка 53 · function

```
void asio::detail::winrt_socket_recv_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 53–104

```
57 Вызывает ASIO_ASSUME(base != 0)
58 Объявляет — winrt_socket_recv_op* o(static_cast<winrt_socket_recv_op*>(base));
59 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
61 Вызывает ASIO_HANDLER_COMPLETION((*o))
64 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
68 Ветка препроцессора — #if defined(ASIO_ENABLE_BUFFER_DEBUGGING)
70   Если (owner)
72     Вызывает buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::validate(o->buffers_)
77 Объявляет — std::size_t bytes_transferred = o->result_ ? o->result_->Length : 0;
78 Если (bytes_transferred == 0 && !o->ec_ && !buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::all_empty(o->buffers_))
82   Записывает в o->ec_ значение asio::error::eof
91 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, bytes_transferred);
93 Записывает в p.h значение asio::detail::addressof(handler.handler_)
94 Вызывает p.reset()
97 Если (owner)
99   Объявляет — fenced_block b(fenced_block::half);
100   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
101   Вызывает w.complete(handler, handler.handler_)
102   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2076220"></a>

## asio::detail::winrt_socket_send_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_socket_send_op.hpp, строка 41 · prototype

```
asio::detail::winrt_socket_send_op::ASIO_DEFINE_HANDLER_PTR(winrt_socket_send_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2076221"></a>

## asio::detail::winrt_socket_send_op::winrt_socket_send_op

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_socket_send_op.hpp, строка 43 · function

```
asio::detail::winrt_socket_send_op::winrt_socket_send_op(const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 43–50

```
45 Инициализирует — : winrt_async_op<unsigned int>(&winrt_socket_send_op::do_complete), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
49 Пустое тело функции.
```

<a id="sym-2076222"></a>

## asio::detail::winrt_socket_send_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_socket_send_op.hpp, строка 52 · function

```
void asio::detail::winrt_socket_send_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 52–95

```
56 Вызывает ASIO_ASSUME(base != 0)
57 Объявляет — winrt_socket_send_op* o(static_cast<winrt_socket_send_op*>(base));
58 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
60 Вызывает ASIO_HANDLER_COMPLETION((*o))
63 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
67 Ветка препроцессора — #if defined(ASIO_ENABLE_BUFFER_DEBUGGING)
69   Если (owner)
71     Вызывает buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::validate(o->buffers_)
82 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->result_);
84 Записывает в p.h значение asio::detail::addressof(handler.handler_)
85 Вызывает p.reset()
88 Если (owner)
90   Объявляет — fenced_block b(fenced_block::half);
91   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
92   Вызывает w.complete(handler, handler.handler_)
93   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2076223"></a>

## asio::detail::winrt_ssocket_service::implementation_type::implementation_type

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 53 · function

```
asio::detail::winrt_ssocket_service::implementation_type::implementation_type()
```

AST · строки 53–57

```
54 Инициализирует — : base_implementation_type(), protocol_(endpoint_type().protocol())
56 Пустое тело функции.
```

<a id="sym-2076224"></a>

## asio::detail::winrt_ssocket_service::winrt_ssocket_service

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 64 · function

```
asio::detail::winrt_ssocket_service::winrt_ssocket_service(execution_context & context)
```

AST · строки 64–68

```
65 Инициализирует — : execution_context_service_base<winrt_ssocket_service<Protocol>>(context), winrt_ssocket_service_base(context)
67 Пустое тело функции.
```

<a id="sym-2076225"></a>

## asio::detail::winrt_ssocket_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 71 · function

```
void asio::detail::winrt_ssocket_service::shutdown()
```

Передаёт управление this->base_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает this->base_shutdown()
```

<a id="sym-2076226"></a>

## asio::detail::winrt_ssocket_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 77 · function

```
void asio::detail::winrt_ssocket_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 77–84

```
80 Вызывает this->base_move_construct(impl, other_impl)
82 Записывает в impl.protocol_ значение other_impl.protocol_
83 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
```

<a id="sym-2076227"></a>

## asio::detail::winrt_ssocket_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 87 · function

```
void asio::detail::winrt_ssocket_service::move_assign(implementation_type & impl,winrt_ssocket_service & other_service,implementation_type & other_impl)
```

AST · строки 87–95

```
91 Вызывает this->base_move_assign(impl, other_service, other_impl)
93 Записывает в impl.protocol_ значение other_impl.protocol_
94 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
```

<a id="sym-2076228"></a>

## asio::detail::winrt_ssocket_service::converting_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 99 · function

```
void asio::detail::winrt_ssocket_service::converting_move_construct(implementation_type & impl,winrt_ssocket_service<Protocol1> &,typename winrt_ssocket_service<Protocol1>::implementation_type & other_impl)
```

AST с фрагментами · строки 99–108

```
104 Вызывает this->base_move_construct(impl, other_impl)
106 Записывает в impl.protocol_ значение protocol_type(other_impl.protocol_)
107 Обновляет other_impl.protocol_ операцией = typename с Protocol1::endpoint().protocol()
```

<a id="sym-2076229"></a>

## asio::detail::winrt_ssocket_service::open

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 111 · function

```
asio::error_code asio::detail::winrt_ssocket_service::open(implementation_type & impl,const protocol_type & protocol,asio::error_code & ec)
```

AST с фрагментами · строки 111–133

```
114 Если (is_open(impl))
116   Записывает в ec значение asio::error::already_open
117   Возвращает ec
120 Защищённый блок — try
122   Обновляет impl.socket_ операцией = ref с new Windows::Networking::Sockets::StreamSocket
123   Записывает в impl.protocol_ значение protocol
124   Записывает в ec значение asio::error_code()
126   Обработчик исключения — catch (Platform::Exception^ e)
128     Записывает в ec значение asio::error_code(e->HResult, asio::system_category())
132 Возвращает ec
```

<a id="sym-2076230"></a>

## asio::detail::winrt_ssocket_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 136 · function

```
asio::error_code asio::detail::winrt_ssocket_service::assign(implementation_type & impl,const protocol_type & protocol,const native_handle_type & native_socket,asio::error_code & ec)
```

AST · строки 136–151

```
140 Если (is_open(impl))
142   Записывает в ec значение asio::error::already_open
143   Возвращает ec
146 Записывает в impl.socket_ значение native_socket
147 Записывает в impl.protocol_ значение protocol
148 Записывает в ec значение asio::error_code()
150 Возвращает ec
```

<a id="sym-2076231"></a>

## asio::detail::winrt_ssocket_service::bind

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 154 · function

```
asio::error_code asio::detail::winrt_ssocket_service::bind(implementation_type &,const endpoint_type &,asio::error_code & ec)
```

AST · строки 154–159

```
157 Записывает в ec значение asio::error::operation_not_supported
158 Возвращает ec
```

<a id="sym-2076232"></a>

## asio::detail::winrt_ssocket_service::local_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 162 · function

```
endpoint_type asio::detail::winrt_ssocket_service::local_endpoint(const implementation_type & impl,asio::error_code & ec) const
```

AST · строки 162–169

```
165 Объявляет — endpoint_type endpoint;
166 Вызывает endpoint.resize(do_get_endpoint(impl, true, endpoint.data(), endpoint.size(), ec))
168 Возвращает endpoint
```

<a id="sym-2076233"></a>

## asio::detail::winrt_ssocket_service::remote_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 172 · function

```
endpoint_type asio::detail::winrt_ssocket_service::remote_endpoint(const implementation_type & impl,asio::error_code & ec) const
```

AST · строки 172–179

```
175 Объявляет — endpoint_type endpoint;
176 Вызывает endpoint.resize(do_get_endpoint(impl, false, endpoint.data(), endpoint.size(), ec))
178 Возвращает endpoint
```

<a id="sym-2076234"></a>

## asio::detail::winrt_ssocket_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 182 · function

```
asio::error_code asio::detail::winrt_ssocket_service::shutdown(implementation_type &,socket_base::shutdown_type,asio::error_code & ec)
```

AST · строки 182–187

```
185 Записывает в ec значение asio::error::operation_not_supported
186 Возвращает ec
```

<a id="sym-2076235"></a>

## asio::detail::winrt_ssocket_service::set_option

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 191 · function

```
asio::error_code asio::detail::winrt_ssocket_service::set_option(implementation_type & impl,const Option & option,asio::error_code & ec)
```

AST · строки 191–197

```
194 Возвращает do_set_option(impl, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), option.size(impl.protocol_), ec)
```

<a id="sym-2076236"></a>

## asio::detail::winrt_ssocket_service::get_option

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 201 · function

```
asio::error_code asio::detail::winrt_ssocket_service::get_option(const implementation_type & impl,Option & option,asio::error_code & ec) const
```

AST · строки 201–211

```
204 Объявляет — std::size_t size = option.size(impl.protocol_);
205 Вызывает do_get_option(impl, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), &size, ec)
208 Если (!ec)
209   Вызывает option.resize(impl.protocol_, size)
210 Возвращает ec
```

<a id="sym-2076237"></a>

## asio::detail::winrt_ssocket_service::connect

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 214 · function

```
asio::error_code asio::detail::winrt_ssocket_service::connect(implementation_type & impl,const endpoint_type & peer_endpoint,asio::error_code & ec)
```

AST · строки 214–218

```
217 Возвращает do_connect(impl, peer_endpoint.data(), ec)
```

<a id="sym-2076238"></a>

## asio::detail::winrt_ssocket_service::async_connect

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service.hpp, строка 222 · function

```
void asio::detail::winrt_ssocket_service::async_connect(implementation_type & impl,const endpoint_type & peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 222–240

```
226 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
230 Операция — typedef winrt_socket_connect_op<Handler, IoExecutor> op;
231 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
233 Записывает в p.p значение new (p.v) op(handler, io_ex)
235 Вызывает ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "socket", &impl, 0, "async_connect"))
238 Вызывает start_connect_op(impl, peer_endpoint.data(), p.p, is_continuation)
239 Записывает в p.v значение p.p = 0
```

<a id="sym-2076239"></a>

## asio::detail::winrt_ssocket_service_base::base_implementation_type::base_implementation_type

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 54 · function

```
asio::detail::winrt_ssocket_service_base::base_implementation_type::base_implementation_type()
```

AST · строки 54–59

```
55 Инициализирует — : socket_(nullptr), next_(0), prev_(0)
58 Пустое тело функции.
```

<a id="sym-2076240"></a>

## asio::detail::winrt_ssocket_service_base::winrt_ssocket_service_base

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 70 · prototype

```
ASIO_DECL asio::detail::winrt_ssocket_service_base::winrt_ssocket_service_base(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2076241"></a>

## asio::detail::winrt_ssocket_service_base::base_shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 73 · prototype

```
ASIO_DECL void asio::detail::winrt_ssocket_service_base::base_shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2076242"></a>

## asio::detail::winrt_ssocket_service_base::construct

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 76 · prototype

```
ASIO_DECL void asio::detail::winrt_ssocket_service_base::construct(base_implementation_type &)
```

Комментарий исходника

```
Construct a new socket implementation.
```

<a id="sym-2076243"></a>

## asio::detail::winrt_ssocket_service_base::base_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 79 · prototype

```
ASIO_DECL void asio::detail::winrt_ssocket_service_base::base_move_construct(base_implementation_type & impl,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new socket implementation.
```

<a id="sym-2076244"></a>

## asio::detail::winrt_ssocket_service_base::base_move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 83 · prototype

```
ASIO_DECL void asio::detail::winrt_ssocket_service_base::base_move_assign(base_implementation_type & impl,winrt_ssocket_service_base & other_service,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another socket implementation.
```

<a id="sym-2076245"></a>

## asio::detail::winrt_ssocket_service_base::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 88 · prototype

```
ASIO_DECL void asio::detail::winrt_ssocket_service_base::destroy(base_implementation_type & impl)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-2076246"></a>

## asio::detail::winrt_ssocket_service_base::is_open

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 91 · function

```
bool asio::detail::winrt_ssocket_service_base::is_open(const base_implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.socket_ и правого операнда nullptr.

AST · строки 91–94

```
93 Возвращает impl.socket_ != nullptr
```

<a id="sym-2076247"></a>

## asio::detail::winrt_ssocket_service_base::close

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 97 · prototype

```
ASIO_DECL asio::error_code asio::detail::winrt_ssocket_service_base::close(base_implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-2076248"></a>

## asio::detail::winrt_ssocket_service_base::release

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 101 · prototype

```
ASIO_DECL native_handle_type asio::detail::winrt_ssocket_service_base::release(base_implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Release ownership of the socket.
```

<a id="sym-2076249"></a>

## asio::detail::winrt_ssocket_service_base::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 105 · function

```
native_handle_type asio::detail::winrt_ssocket_service_base::native_handle(base_implementation_type & impl)
```

AST · строки 105–108

```
107 Возвращает impl.socket_
```

<a id="sym-2076250"></a>

## asio::detail::winrt_ssocket_service_base::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 111 · function

```
asio::error_code asio::detail::winrt_ssocket_service_base::cancel(base_implementation_type &,asio::error_code & ec)
```

AST · строки 111–116

```
114 Записывает в ec значение asio::error::operation_not_supported
115 Возвращает ec
```

<a id="sym-2076251"></a>

## asio::detail::winrt_ssocket_service_base::at_mark

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 119 · function

```
bool asio::detail::winrt_ssocket_service_base::at_mark(const base_implementation_type &,asio::error_code & ec) const
```

AST · строки 119–124

```
122 Записывает в ec значение asio::error::operation_not_supported
123 Возвращает false
```

<a id="sym-2076252"></a>

## asio::detail::winrt_ssocket_service_base::available

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 127 · function

```
std::size_t asio::detail::winrt_ssocket_service_base::available(const base_implementation_type &,asio::error_code & ec) const
```

AST · строки 127–132

```
130 Записывает в ec значение asio::error::operation_not_supported
131 Возвращает 0
```

<a id="sym-2076253"></a>

## asio::detail::winrt_ssocket_service_base::io_control

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 136 · function

```
asio::error_code asio::detail::winrt_ssocket_service_base::io_control(base_implementation_type &,IO_Control_Command &,asio::error_code & ec)
```

AST · строки 136–141

```
139 Записывает в ec значение asio::error::operation_not_supported
140 Возвращает ec
```

<a id="sym-2076254"></a>

## asio::detail::winrt_ssocket_service_base::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 144 · function

```
bool asio::detail::winrt_ssocket_service_base::non_blocking(const base_implementation_type &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–147

```
146 Возвращает false
```

<a id="sym-2076255"></a>

## asio::detail::winrt_ssocket_service_base::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 150 · function

```
asio::error_code asio::detail::winrt_ssocket_service_base::non_blocking(base_implementation_type &,bool,asio::error_code & ec)
```

AST · строки 150–155

```
153 Записывает в ec значение asio::error::operation_not_supported
154 Возвращает ec
```

<a id="sym-2076256"></a>

## asio::detail::winrt_ssocket_service_base::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 158 · function

```
bool asio::detail::winrt_ssocket_service_base::native_non_blocking(const base_implementation_type &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 158–161

```
160 Возвращает false
```

<a id="sym-2076257"></a>

## asio::detail::winrt_ssocket_service_base::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 164 · function

```
asio::error_code asio::detail::winrt_ssocket_service_base::native_non_blocking(base_implementation_type &,bool,asio::error_code & ec)
```

AST · строки 164–169

```
167 Записывает в ec значение asio::error::operation_not_supported
168 Возвращает ec
```

<a id="sym-2076258"></a>

## asio::detail::winrt_ssocket_service_base::send

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 173 · function

```
std::size_t asio::detail::winrt_ssocket_service_base::send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 173–180

```
177 Возвращает do_send(impl, buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::first(buffers), flags, ec)
```

<a id="sym-2076259"></a>

## asio::detail::winrt_ssocket_service_base::send

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 183 · function

```
std::size_t asio::detail::winrt_ssocket_service_base::send(base_implementation_type &,const null_buffers &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 183–188

```
186 Записывает в ec значение asio::error::operation_not_supported
187 Возвращает 0
```

<a id="sym-2076260"></a>

## asio::detail::winrt_ssocket_service_base::async_send

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 193 · function

```
void asio::detail::winrt_ssocket_service_base::async_send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 193–214

```
197 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
201 Операция — typedef winrt_socket_send_op<ConstBufferSequence, Handler, IoExecutor> op;
202 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
204 Записывает в p.p значение new (p.v) op(buffers, handler, io_ex)
206 Вызывает ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "socket", &impl, 0, "async_send"))
209 Вызывает start_send_op(impl, buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::first(buffers), flags, p.p, is_continuation)
213 Записывает в p.v значение p.p = 0
```

<a id="sym-2076261"></a>

## asio::detail::winrt_ssocket_service_base::async_send

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 218 · function

```
void asio::detail::winrt_ssocket_service_base::async_send(base_implementation_type &,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 218–225

```
221 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
222 Объявляет — const std::size_t bytes_transferred = 0;
223 Вызывает asio::post(io_ex, detail::bind_handler(handler, ec, bytes_transferred))
```

<a id="sym-2076262"></a>

## asio::detail::winrt_ssocket_service_base::receive

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 229 · function

```
std::size_t asio::detail::winrt_ssocket_service_base::receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 229–236

```
233 Возвращает do_receive(impl, buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::first(buffers), flags, ec)
```

<a id="sym-2076263"></a>

## asio::detail::winrt_ssocket_service_base::receive

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 239 · function

```
std::size_t asio::detail::winrt_ssocket_service_base::receive(base_implementation_type &,const null_buffers &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 239–244

```
242 Записывает в ec значение asio::error::operation_not_supported
243 Возвращает 0
```

<a id="sym-2076264"></a>

## asio::detail::winrt_ssocket_service_base::async_receive

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 250 · function

```
void asio::detail::winrt_ssocket_service_base::async_receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 250–271

```
254 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
258 Операция — typedef winrt_socket_recv_op<MutableBufferSequence, Handler, IoExecutor> op;
259 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
261 Записывает в p.p значение new (p.v) op(buffers, handler, io_ex)
263 Вызывает ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "socket", &impl, 0, "async_receive"))
266 Вызывает start_receive_op(impl, buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::first(buffers), flags, p.p, is_continuation)
270 Записывает в p.v значение p.p = 0
```

<a id="sym-2076265"></a>

## asio::detail::winrt_ssocket_service_base::async_receive

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 275 · function

```
void asio::detail::winrt_ssocket_service_base::async_receive(base_implementation_type &,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 275–282

```
278 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
279 Объявляет — const std::size_t bytes_transferred = 0;
280 Вызывает asio::post(io_ex, detail::bind_handler(handler, ec, bytes_transferred))
```

<a id="sym-2076266"></a>

## asio::detail::winrt_ssocket_service_base::do_get_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 286 · prototype

```
ASIO_DECL std::size_t asio::detail::winrt_ssocket_service_base::do_get_endpoint(const base_implementation_type & impl,bool local,void * addr,std::size_t addr_len,asio::error_code & ec) const
```

Комментарий исходника

```
Helper function to obtain endpoints associated with the connection.
```

<a id="sym-2076267"></a>

## asio::detail::winrt_ssocket_service_base::do_set_option

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 291 · prototype

```
ASIO_DECL asio::error_code asio::detail::winrt_ssocket_service_base::do_set_option(base_implementation_type & impl,int level,int optname,const void * optval,std::size_t optlen,asio::error_code & ec)
```

Комментарий исходника

```
Helper function to set a socket option.
```

<a id="sym-2076268"></a>

## asio::detail::winrt_ssocket_service_base::do_get_option

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 297 · prototype

```
ASIO_DECL void asio::detail::winrt_ssocket_service_base::do_get_option(const base_implementation_type & impl,int level,int optname,void * optval,std::size_t * optlen,asio::error_code & ec) const
```

Комментарий исходника

```
Helper function to get a socket option.
```

<a id="sym-2076269"></a>

## asio::detail::winrt_ssocket_service_base::do_connect

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 303 · prototype

```
ASIO_DECL asio::error_code asio::detail::winrt_ssocket_service_base::do_connect(base_implementation_type & impl,const void * addr,asio::error_code & ec)
```

Комментарий исходника

```
Helper function to perform a synchronous connect.
```

<a id="sym-2076270"></a>

## asio::detail::winrt_ssocket_service_base::start_connect_op

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 308 · prototype

```
ASIO_DECL void asio::detail::winrt_ssocket_service_base::start_connect_op(base_implementation_type & impl,const void * addr,winrt_async_op<void> * op,bool is_continuation)
```

Комментарий исходника

```
Helper function to start an asynchronous connect.
```

<a id="sym-2076271"></a>

## asio::detail::winrt_ssocket_service_base::do_send

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 313 · prototype

```
ASIO_DECL std::size_t asio::detail::winrt_ssocket_service_base::do_send(base_implementation_type & impl,const asio::const_buffer & data,socket_base::message_flags flags,asio::error_code & ec)
```

Комментарий исходника

```
Helper function to perform a synchronous send.
```

<a id="sym-2076272"></a>

## asio::detail::winrt_ssocket_service_base::start_send_op

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 318 · prototype

```
ASIO_DECL void asio::detail::winrt_ssocket_service_base::start_send_op(base_implementation_type & impl,const asio::const_buffer & data,socket_base::message_flags flags,winrt_async_op<unsigned int> * op,bool is_continuation)
```

Комментарий исходника

```
Helper function to start an asynchronous send.
```

<a id="sym-2076273"></a>

## asio::detail::winrt_ssocket_service_base::do_receive

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 323 · prototype

```
ASIO_DECL std::size_t asio::detail::winrt_ssocket_service_base::do_receive(base_implementation_type & impl,const asio::mutable_buffer & data,socket_base::message_flags flags,asio::error_code & ec)
```

Комментарий исходника

```
Helper function to perform a synchronous receive.
```

<a id="sym-2076274"></a>

## asio::detail::winrt_ssocket_service_base::start_receive_op

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_ssocket_service_base.hpp, строка 328 · prototype

```
ASIO_DECL void asio::detail::winrt_ssocket_service_base::start_receive_op(base_implementation_type & impl,const asio::mutable_buffer & data,socket_base::message_flags flags,winrt_async_op<Windows::Storage::Streams::IBuffer^> * op,bool is_continuation)
```

Комментарий исходника

```
Helper function to start an asynchronous receive.
```

<a id="sym-2076275"></a>

## asio::detail::winrt_timer_scheduler::winrt_timer_scheduler

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 53 · prototype

```
ASIO_DECL asio::detail::winrt_timer_scheduler::winrt_timer_scheduler(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2076276"></a>

## asio::detail::winrt_timer_scheduler::~winrt_timer_scheduler

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 56 · prototype

```
ASIO_DECL asio::detail::winrt_timer_scheduler::~winrt_timer_scheduler()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2076277"></a>

## asio::detail::winrt_timer_scheduler::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 59 · prototype

```
ASIO_DECL void asio::detail::winrt_timer_scheduler::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2076278"></a>

## asio::detail::winrt_timer_scheduler::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 62 · prototype

```
ASIO_DECL void asio::detail::winrt_timer_scheduler::notify_fork(execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Recreate internal descriptors following a fork.
```

<a id="sym-2076279"></a>

## asio::detail::winrt_timer_scheduler::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 65 · prototype

```
ASIO_DECL void asio::detail::winrt_timer_scheduler::init_task()
```

Комментарий исходника

```
Initialise the task. No effect as this class uses its own thread.
```

<a id="sym-2076280"></a>

## asio::detail::winrt_timer_scheduler::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 69 · prototype

```
void asio::detail::winrt_timer_scheduler::add_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074562)

Комментарий исходника

```
Add a new timer queue to the reactor.
```

<a id="sym-2076281"></a>

## asio::detail::winrt_timer_scheduler::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 73 · prototype

```
void asio::detail::winrt_timer_scheduler::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074563)

Комментарий исходника

```
Remove a timer queue from the reactor.
```

<a id="sym-2076282"></a>

## asio::detail::winrt_timer_scheduler::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 78 · prototype

```
void asio::detail::winrt_timer_scheduler::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074564)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-2076283"></a>

## asio::detail::winrt_timer_scheduler::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 85 · prototype

```
std::size_t asio::detail::winrt_timer_scheduler::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-2075.md#sym-2074565)

Комментарий исходника

```
Cancel the timer operations associated with the given token. Returns the
number of operations that have been posted or dispatched.
```

<a id="sym-2076284"></a>

## asio::detail::winrt_timer_scheduler::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 91 · prototype

```
void asio::detail::winrt_timer_scheduler::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & to,typename timer_queue<Time_Traits>::per_timer_data & from)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074566)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-2076285"></a>

## asio::detail::winrt_timer_scheduler::run_thread

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 97 · prototype

```
ASIO_DECL void asio::detail::winrt_timer_scheduler::run_thread()
```

Комментарий исходника

```
Run the select loop in the thread.
```

<a id="sym-2076286"></a>

## asio::detail::winrt_timer_scheduler::call_run_thread

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 100 · prototype

```
ASIO_DECL void asio::detail::winrt_timer_scheduler::call_run_thread(winrt_timer_scheduler * reactor)
```

Комментарий исходника

```
Entry point for the select loop thread.
```

<a id="sym-2076287"></a>

## asio::detail::winrt_timer_scheduler::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 103 · prototype

```
ASIO_DECL void asio::detail::winrt_timer_scheduler::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-2076288"></a>

## asio::detail::winrt_timer_scheduler::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_timer_scheduler.hpp, строка 106 · prototype

```
ASIO_DECL void asio::detail::winrt_timer_scheduler::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-2076289"></a>

## asio::detail::winrt_utils::asio::buffer_copy

Source/ThirdParty/asio/1.30.2/asio/detail/winrt_utils.hpp, строка 93 · prototype

```
asio::detail::winrt_utils::asio::buffer_copy(asio::buffer (bytes,size),buffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2076290"></a>

## asio::detail::winsock_init_base::startup

Source/ThirdParty/asio/1.30.2/asio/detail/winsock_init.hpp, строка 38 · prototype

```
ASIO_DECL void asio::detail::winsock_init_base::startup(data & d,unsigned char major,unsigned char minor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2076291"></a>

## asio::detail::winsock_init_base::manual_startup

Source/ThirdParty/asio/1.30.2/asio/detail/winsock_init.hpp, строка 41 · prototype

```
ASIO_DECL void asio::detail::winsock_init_base::manual_startup(data & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2076292"></a>

## asio::detail::winsock_init_base::cleanup

Source/ThirdParty/asio/1.30.2/asio/detail/winsock_init.hpp, строка 43 · prototype

```
ASIO_DECL void asio::detail::winsock_init_base::cleanup(data & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2076293"></a>

## asio::detail::winsock_init_base::manual_cleanup

Source/ThirdParty/asio/1.30.2/asio/detail/winsock_init.hpp, строка 45 · prototype

```
ASIO_DECL void asio::detail::winsock_init_base::manual_cleanup(data & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2076294"></a>

## asio::detail::winsock_init_base::throw_on_error

Source/ThirdParty/asio/1.30.2/asio/detail/winsock_init.hpp, строка 47 · prototype

```
ASIO_DECL void asio::detail::winsock_init_base::throw_on_error(data & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2076295"></a>

## asio::detail::winsock_init::winsock_init

Source/ThirdParty/asio/1.30.2/asio/detail/winsock_init.hpp, строка 54 · function

```
asio::detail::winsock_init::winsock_init(bool allow_throw=true)
```

AST · строки 54–59

```
56 Вызывает startup(data_, Major, Minor)
57 Если (allow_throw)
58   Вызывает throw_on_error(data_)
```

<a id="sym-2076296"></a>

## asio::detail::winsock_init::winsock_init

Source/ThirdParty/asio/1.30.2/asio/detail/winsock_init.hpp, строка 61 · function

```
asio::detail::winsock_init::winsock_init(const winsock_init &)
```

AST · строки 61–65

```
63 Вызывает startup(data_, Major, Minor)
64 Вызывает throw_on_error(data_)
```

<a id="sym-2076297"></a>

## asio::detail::winsock_init::~winsock_init

Source/ThirdParty/asio/1.30.2/asio/detail/winsock_init.hpp, строка 67 · function

```
asio::detail::winsock_init::~winsock_init()
```

Передаёт управление cleanup с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает cleanup(data_)
```

<a id="sym-2076298"></a>

## asio::detail::winsock_init::manual::manual

Source/ThirdParty/asio/1.30.2/asio/detail/winsock_init.hpp, строка 89 · function

```
asio::detail::winsock_init::manual::manual()
```

Передаёт управление manual_startup с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает manual_startup(data_)
```

<a id="sym-2076299"></a>

## asio::detail::winsock_init::manual::manual

Source/ThirdParty/asio/1.30.2/asio/detail/winsock_init.hpp, строка 94 · function

```
asio::detail::winsock_init::manual::manual(const manual &)
```

Передаёт управление manual_startup с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает manual_startup(data_)
```

<a id="sym-2076300"></a>

## asio::detail::winsock_init::manual::~manual

Source/ThirdParty/asio/1.30.2/asio/detail/winsock_init.hpp, строка 99 · function

```
asio::detail::winsock_init::manual::~manual()
```

Передаёт управление manual_cleanup с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает manual_cleanup(data_)
```

<a id="sym-2076301"></a>

## asio::detail::work_dispatcher::work_dispatcher

Source/ThirdParty/asio/1.30.2/asio/detail/work_dispatcher.hpp, строка 57 · function

```
asio::detail::work_dispatcher::work_dispatcher(CompletionHandler && handler,const Executor & handler_ex)
```

AST · строки 57–63

```
59 Инициализирует — : handler_(static_cast<CompletionHandler&&>(handler)), executor_(asio::prefer(handler_ex, execution::outstanding_work.tracked))
62 Пустое тело функции.
```

<a id="sym-2076302"></a>

## asio::detail::work_dispatcher::work_dispatcher

Source/ThirdParty/asio/1.30.2/asio/detail/work_dispatcher.hpp, строка 65 · function

```
asio::detail::work_dispatcher::work_dispatcher(const work_dispatcher & other)
```

AST · строки 65–69

```
66 Инициализирует — : handler_(other.handler_), executor_(other.executor_)
68 Пустое тело функции.
```

<a id="sym-2076303"></a>

## asio::detail::work_dispatcher::work_dispatcher

Source/ThirdParty/asio/1.30.2/asio/detail/work_dispatcher.hpp, строка 71 · function

```
asio::detail::work_dispatcher::work_dispatcher(work_dispatcher && other)
```

AST · строки 71–75

```
72 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), executor_(static_cast<work_executor_type&&>(other.executor_))
74 Пустое тело функции.
```

<a id="sym-2076304"></a>

## asio::detail::work_dispatcher::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/work_dispatcher.hpp, строка 77 · function

```
void asio::detail::work_dispatcher::operator ()()
```

AST · строки 77–83

```
79 Объявляет — associated_allocator_t<Handler> alloc((get_associated_allocator)(handler_));
80 Вызывает asio::prefer(executor_, execution::allocator(alloc)).execute( asio::detail::bind_handler( static_cast<Handler&&>(handler_)))
```

<a id="sym-2076305"></a>

## asio::detail::work_dispatcher::work_dispatcher

Source/ThirdParty/asio/1.30.2/asio/detail/work_dispatcher.hpp, строка 104 · function

```
asio::detail::work_dispatcher::work_dispatcher(CompletionHandler && handler,const Executor & handler_ex)
```

AST · строки 104–108

```
105 Инициализирует — : work_(handler_ex), handler_(static_cast<CompletionHandler&&>(handler))
107 Пустое тело функции.
```

<a id="sym-2076306"></a>

## asio::detail::work_dispatcher::work_dispatcher

Source/ThirdParty/asio/1.30.2/asio/detail/work_dispatcher.hpp, строка 110 · function

```
asio::detail::work_dispatcher::work_dispatcher(const work_dispatcher & other)
```

AST · строки 110–114

```
111 Инициализирует — : work_(other.work_), handler_(other.handler_)
113 Пустое тело функции.
```

<a id="sym-2076307"></a>

## asio::detail::work_dispatcher::work_dispatcher

Source/ThirdParty/asio/1.30.2/asio/detail/work_dispatcher.hpp, строка 116 · function

```
asio::detail::work_dispatcher::work_dispatcher(work_dispatcher && other)
```

AST · строки 116–120

```
117 Инициализирует — : work_(static_cast<executor_work_guard<Executor>&&>(other.work_)), handler_(static_cast<Handler&&>(other.handler_))
119 Пустое тело функции.
```

<a id="sym-2076308"></a>

## asio::detail::work_dispatcher::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/work_dispatcher.hpp, строка 122 · function

```
void asio::detail::work_dispatcher::operator ()()
```

AST · строки 122–129

```
124 Объявляет — associated_allocator_t<Handler> alloc((get_associated_allocator)(handler_));
125 Вызывает work_.get_executor().dispatch( asio::detail::bind_handler( static_cast<Handler&&>(handler_)), alloc)
128 Вызывает work_.reset()
```

<a id="sym-2076309"></a>

## asio::detail::is_continuation_delegated::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 29 · function

```
bool asio::detail::is_continuation_delegated::operator ()(Dispatcher &,Handler & handler) const
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает asio_handler_cont_helpers::is_continuation(handler)
```

<a id="sym-2076310"></a>

## asio::detail::is_continuation_if_running::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 38 · function

```
bool asio::detail::is_continuation_if_running::operator ()(Dispatcher & dispatcher,Handler &) const
```

Возвращает результат dispatcher.running_in_this_thread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает dispatcher.running_in_this_thread()
```

<a id="sym-2076311"></a>

## asio::detail::wrapped_handler::wrapped_handler

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 51 · function

```
asio::detail::wrapped_handler::wrapped_handler(Dispatcher dispatcher,Handler & handler)
```

AST · строки 51–55

```
52 Инициализирует — : dispatcher_(dispatcher), handler_(static_cast<Handler&&>(handler))
54 Пустое тело функции.
```

<a id="sym-2076312"></a>

## asio::detail::wrapped_handler::wrapped_handler

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 57 · function

```
asio::detail::wrapped_handler::wrapped_handler(const wrapped_handler & other)
```

AST · строки 57–61

```
58 Инициализирует — : dispatcher_(other.dispatcher_), handler_(other.handler_)
60 Пустое тело функции.
```

<a id="sym-2076313"></a>

## asio::detail::wrapped_handler::wrapped_handler

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 63 · function

```
asio::detail::wrapped_handler::wrapped_handler(wrapped_handler && other)
```

AST · строки 63–67

```
64 Инициализирует — : dispatcher_(other.dispatcher_), handler_(static_cast<Handler&&>(other.handler_))
66 Пустое тело функции.
```

<a id="sym-2076314"></a>

## asio::detail::wrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 69 · function

```
void asio::detail::wrapped_handler::operator ()()
```

AST · строки 69–72

```
71 Вызывает dispatcher_.dispatch(static_cast<Handler&&>(handler_))
```

<a id="sym-2076315"></a>

## asio::detail::wrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 74 · function

```
void asio::detail::wrapped_handler::operator ()() const
```

Передаёт управление dispatcher_.dispatch с аргументами handler_. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает dispatcher_.dispatch(handler_)
```

<a id="sym-2076316"></a>

## asio::detail::wrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 80 · function

```
void asio::detail::wrapped_handler::operator ()(const Arg1 & arg1)
```

AST · строки 80–83

```
82 Вызывает dispatcher_.dispatch(detail::bind_handler(handler_, arg1))
```

<a id="sym-2076317"></a>

## asio::detail::wrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 86 · function

```
void asio::detail::wrapped_handler::operator ()(const Arg1 & arg1) const
```

AST · строки 86–89

```
88 Вызывает dispatcher_.dispatch(detail::bind_handler(handler_, arg1))
```

<a id="sym-2076318"></a>

## asio::detail::wrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 92 · function

```
void asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2)
```

AST · строки 92–95

```
94 Вызывает dispatcher_.dispatch(detail::bind_handler(handler_, arg1, arg2))
```

<a id="sym-2076319"></a>

## asio::detail::wrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 98 · function

```
void asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2) const
```

AST · строки 98–101

```
100 Вызывает dispatcher_.dispatch(detail::bind_handler(handler_, arg1, arg2))
```

<a id="sym-2076320"></a>

## asio::detail::wrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 104 · function

```
void asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3)
```

AST · строки 104–107

```
106 Вызывает dispatcher_.dispatch(detail::bind_handler(handler_, arg1, arg2, arg3))
```

<a id="sym-2076321"></a>

## asio::detail::wrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 110 · function

```
void asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3) const
```

AST · строки 110–113

```
112 Вызывает dispatcher_.dispatch(detail::bind_handler(handler_, arg1, arg2, arg3))
```

<a id="sym-2076322"></a>

## asio::detail::wrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 116 · function

```
void asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4)
```

AST · строки 116–121

```
119 Вызывает dispatcher_.dispatch( detail::bind_handler(handler_, arg1, arg2, arg3, arg4))
```

<a id="sym-2076323"></a>

## asio::detail::wrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 124 · function

```
void asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4) const
```

AST · строки 124–129

```
127 Вызывает dispatcher_.dispatch( detail::bind_handler(handler_, arg1, arg2, arg3, arg4))
```

<a id="sym-2076324"></a>

## asio::detail::wrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 133 · function

```
void asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4,const Arg5 & arg5)
```

AST · строки 133–138

```
136 Вызывает dispatcher_.dispatch( detail::bind_handler(handler_, arg1, arg2, arg3, arg4, arg5))
```

<a id="sym-2076325"></a>

## asio::detail::wrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 142 · function

```
void asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4,const Arg5 & arg5) const
```

AST · строки 142–147

```
145 Вызывает dispatcher_.dispatch( detail::bind_handler(handler_, arg1, arg2, arg3, arg4, arg5))
```

<a id="sym-2076326"></a>

## asio::detail::rewrapped_handler::rewrapped_handler

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 158 · function

```
asio::detail::rewrapped_handler::rewrapped_handler(Handler & handler,const Context & context)
```

AST · строки 158–162

```
159 Инициализирует — : context_(context), handler_(static_cast<Handler&&>(handler))
161 Пустое тело функции.
```

<a id="sym-2076327"></a>

## asio::detail::rewrapped_handler::rewrapped_handler

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 164 · function

```
asio::detail::rewrapped_handler::rewrapped_handler(const Handler & handler,const Context & context)
```

AST · строки 164–168

```
165 Инициализирует — : context_(context), handler_(handler)
167 Пустое тело функции.
```

<a id="sym-2076328"></a>

## asio::detail::rewrapped_handler::rewrapped_handler

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 170 · function

```
asio::detail::rewrapped_handler::rewrapped_handler(const rewrapped_handler & other)
```

AST · строки 170–174

```
171 Инициализирует — : context_(other.context_), handler_(other.handler_)
173 Пустое тело функции.
```

<a id="sym-2076329"></a>

## asio::detail::rewrapped_handler::rewrapped_handler

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 176 · function

```
asio::detail::rewrapped_handler::rewrapped_handler(rewrapped_handler && other)
```

AST · строки 176–180

```
177 Инициализирует — : context_(static_cast<Context&&>(other.context_)), handler_(static_cast<Handler&&>(other.handler_))
179 Пустое тело функции.
```

<a id="sym-2076330"></a>

## asio::detail::rewrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 182 · function

```
void asio::detail::rewrapped_handler::operator ()()
```

Передаёт управление handler_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает handler_()
```

<a id="sym-2076331"></a>

## asio::detail::rewrapped_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 187 · function

```
void asio::detail::rewrapped_handler::operator ()() const
```

Передаёт управление handler_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает handler_()
```

<a id="sym-2076332"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 198 · function

```
bool asio::detail::asio_handler_is_continuation(wrapped_handler<Dispatcher,Handler,IsContinuation> * this_handler)
```

AST · строки 198–202

```
201 Возвращает IsContinuation()(this_handler->dispatcher_, this_handler->handler_)
```

<a id="sym-2076333"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/detail/wrapped_handler.hpp, строка 205 · function

```
bool asio::detail::asio_handler_is_continuation(rewrapped_handler<Dispatcher,Context> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->context_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–210

```
208 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->context_)
```

<a id="sym-2076334"></a>

## asio::dispatch

Source/ThirdParty/asio/1.30.2/asio/dispatch.hpp, строка 72 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_dispatch> (),token)) asio::dispatch(NullaryToken && token)
```

AST · строки 72–79

```
77 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_dispatch(), token)
```

<a id="sym-2076335"></a>

## asio::dispatch

Source/ThirdParty/asio/1.30.2/asio/dispatch.hpp, строка 146 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_dispatch_with_executor<Executor>> (),token)) asio::dispatch(const Executor & ex,NullaryToken && token=default_completion_token_t<Executor> (),constraint_t<execution::is_executor<Executor>::value||is_executor<Executor>::value>=0)
```

AST · строки 146–157

```
155 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_dispatch_with_executor<Executor>(ex), token)
```

<a id="sym-2076336"></a>

## asio::dispatch

Source/ThirdParty/asio/1.30.2/asio/dispatch.hpp, строка 176 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_dispatch_with_executor<typename ExecutionContext::executor_type>> (),token)) asio::dispatch(ExecutionContext & ctx,NullaryToken && token=default_completion_token_t<typename ExecutionContext::executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 176–191

```
187 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_dispatch_with_executor< typename ExecutionContext::executor_type>( ctx.get_executor()), token)
```

<a id="sym-2076337"></a>

## asio::error::clear

Source/ThirdParty/asio/1.30.2/asio/error.hpp, строка 256 · function

```
void asio::error::clear(asio::error_code & ec)
```

AST · строки 256–259

```
258 Вызывает ec.assign(0, ec.category())
```

<a id="sym-2076338"></a>

## asio::error::get_system_category

Source/ThirdParty/asio/1.30.2/asio/error.hpp, строка 261 · function

```
const asio::error_category & asio::error::get_system_category()
```

Возвращает результат asio::system_category без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 261–264

```
263 Возвращает asio::system_category()
```

<a id="sym-2076339"></a>

## asio::error::get_netdb_category

Source/ThirdParty/asio/1.30.2/asio/error.hpp, строка 269 · prototype

```
ASIO_DECL const asio::error_category & asio::error::get_netdb_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-2076340"></a>

## asio::error::get_addrinfo_category

Source/ThirdParty/asio/1.30.2/asio/error.hpp, строка 272 · prototype

```
ASIO_DECL const asio::error_category & asio::error::get_addrinfo_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-2076341"></a>

## asio::error::get_netdb_category

Source/ThirdParty/asio/1.30.2/asio/error.hpp, строка 276 · function

```
const asio::error_category & asio::error::get_netdb_category()
```

Возвращает результат get_system_category без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 276–279

```
278 Возвращает get_system_category()
```

<a id="sym-2076342"></a>

## asio::error::get_addrinfo_category

Source/ThirdParty/asio/1.30.2/asio/error.hpp, строка 281 · function

```
const asio::error_category & asio::error::get_addrinfo_category()
```

Возвращает результат get_system_category без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 281–284

```
283 Возвращает get_system_category()
```

<a id="sym-2076343"></a>

## asio::error::get_misc_category

Source/ThirdParty/asio/1.30.2/asio/error.hpp, строка 289 · prototype

```
ASIO_DECL const asio::error_category & asio::error::get_misc_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-2076344"></a>

## asio::error::make_error_code

Source/ThirdParty/asio/1.30.2/asio/error.hpp, строка 334 · function

```
asio::error_code asio::error::make_error_code(basic_errors e)
```

AST · строки 334–338

```
336 Возвращает asio::error_code( static_cast<int>(e), get_system_category())
```

<a id="sym-2076345"></a>

## asio::error::make_error_code

Source/ThirdParty/asio/1.30.2/asio/error.hpp, строка 340 · function

```
asio::error_code asio::error::make_error_code(netdb_errors e)
```

AST · строки 340–344

```
342 Возвращает asio::error_code( static_cast<int>(e), get_netdb_category())
```

<a id="sym-2076346"></a>

## asio::error::make_error_code

Source/ThirdParty/asio/1.30.2/asio/error.hpp, строка 346 · function

```
asio::error_code asio::error::make_error_code(addrinfo_errors e)
```

AST · строки 346–350

```
348 Возвращает asio::error_code( static_cast<int>(e), get_addrinfo_category())
```

<a id="sym-2076347"></a>

## asio::error::make_error_code

Source/ThirdParty/asio/1.30.2/asio/error.hpp, строка 352 · function

```
asio::error_code asio::error::make_error_code(misc_errors e)
```

AST · строки 352–356

```
354 Возвращает asio::error_code( static_cast<int>(e), get_misc_category())
```

<a id="sym-2076348"></a>

## asio::system_category

Source/ThirdParty/asio/1.30.2/asio/error_code.hpp, строка 29 · prototype

```
ASIO_DECL const error_category & asio::system_category()
```

Комментарий исходника

```
Returns the error category used for the system errors produced by asio.
```

<a id="sym-2076349"></a>

## asio::execution::allocator_t::allocator_t

Source/ThirdParty/asio/1.30.2/asio/execution/allocator.hpp, строка 49 · prototype

```
asio::execution::allocator_t::allocator_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076350"></a>

## asio::execution::allocator_t::value

Source/ThirdParty/asio/1.30.2/asio/execution/allocator.hpp, строка 55 · prototype

```
ProtoAllocator asio::execution::allocator_t::value() const
```

Комментарий исходника

```
Present only if @c ProtoAllocator is non-void.
```

<a id="sym-2076351"></a>

## asio::execution::any_executor::any_executor

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 51 · prototype

```
asio::execution::any_executor::any_executor()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076352"></a>

## asio::execution::any_executor::any_executor

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 54 · prototype

```
asio::execution::any_executor::any_executor(nullptr_t)
```

Комментарий исходника

```
Construct in an empty state. Equivalent effects to default constructor.
```

<a id="sym-2076353"></a>

## asio::execution::any_executor::any_executor

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 57 · prototype

```
asio::execution::any_executor::any_executor(const any_executor & e)
```

Комментарий исходника

```
Copy constructor.
```

<a id="sym-2076354"></a>

## asio::execution::any_executor::any_executor

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 60 · prototype

```
asio::execution::any_executor::any_executor(any_executor && e)
```

Комментарий исходника

```
Move constructor.
```

<a id="sym-2076355"></a>

## asio::execution::any_executor::any_executor

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 64 · prototype

```
asio::execution::any_executor::any_executor(any_executor<OtherSupportableProperties...> e)
```

Комментарий исходника

```
Construct to point to the same target as another any_executor.
```

<a id="sym-2076356"></a>

## asio::execution::any_executor::any_executor

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 68 · prototype

```
asio::execution::any_executor::any_executor(std::nothrow_t,any_executor<OtherSupportableProperties...> e)
```

Комментарий исходника

```
Construct to point to the same target as another any_executor.
```

<a id="sym-2076357"></a>

## asio::execution::any_executor::any_executor

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 72 · prototype

```
asio::execution::any_executor::any_executor(std::nothrow_t,const any_executor & e)
```

Комментарий исходника

```
Construct to point to the same target as another any_executor.
```

<a id="sym-2076358"></a>

## asio::execution::any_executor::any_executor

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 75 · prototype

```
asio::execution::any_executor::any_executor(std::nothrow_t,any_executor && e)
```

Комментарий исходника

```
Construct to point to the same target as another any_executor.
```

<a id="sym-2076359"></a>

## asio::execution::any_executor::any_executor

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 79 · prototype

```
asio::execution::any_executor::any_executor(Executor e)
```

Комментарий исходника

```
Construct a polymorphic wrapper for the specified executor.
```

<a id="sym-2076360"></a>

## asio::execution::any_executor::any_executor

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 83 · prototype

```
asio::execution::any_executor::any_executor(std::nothrow_t,Executor e)
```

Комментарий исходника

```
Construct a polymorphic wrapper for the specified executor.
```

<a id="sym-2076361"></a>

## asio::execution::any_executor::operator =

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 86 · prototype

```
any_executor & asio::execution::any_executor::operator =(const any_executor & e)
```

Комментарий исходника

```
Assignment operator.
```

<a id="sym-2076362"></a>

## asio::execution::any_executor::operator =

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 89 · prototype

```
any_executor & asio::execution::any_executor::operator =(any_executor && e)
```

Комментарий исходника

```
Move assignment operator.
```

<a id="sym-2076363"></a>

## asio::execution::any_executor::operator =

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 92 · prototype

```
any_executor & asio::execution::any_executor::operator =(nullptr_t)
```

Комментарий исходника

```
Assignment operator that sets the polymorphic wrapper to the empty state.
```

<a id="sym-2076364"></a>

## asio::execution::any_executor::operator =

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 97 · prototype

```
any_executor & asio::execution::any_executor::operator =(Executor e)
```

Комментарий исходника

```
Assignment operator to create a polymorphic wrapper for the specified
executor.
```

<a id="sym-2076365"></a>

## asio::execution::any_executor::~any_executor

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 100 · prototype

```
asio::execution::any_executor::~any_executor()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2076366"></a>

## asio::execution::any_executor::swap

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 103 · prototype

```
void asio::execution::any_executor::swap(any_executor & other)
```

Комментарий исходника

```
Swap targets with another polymorphic wrapper.
```

<a id="sym-2076367"></a>

## asio::execution::any_executor::require

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 115 · prototype

```
any_executor asio::execution::any_executor::require(Property) const
```

Комментарий исходника

```
Do not call this function directly. It is intended for use with the
asio::require and asio::prefer customisation points.

For example:
@code execution::any_executor<execution::blocking_t::possibly_t> ex = ...;
auto ex2 = asio::requre(ex, execution::blocking.possibly); @endcode
```

<a id="sym-2076368"></a>

## asio::execution::any_executor::prefer

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 127 · prototype

```
any_executor asio::execution::any_executor::prefer(Property) const
```

Комментарий исходника

```
Do not call this function directly. It is intended for use with the
asio::prefer customisation point.

For example:
@code execution::any_executor<execution::blocking_t::possibly_t> ex = ...;
auto ex2 = asio::prefer(ex, execution::blocking.possibly); @endcode
```

<a id="sym-2076369"></a>

## asio::execution::any_executor::query

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 139 · prototype

```
Property::polymorphic_query_result_type asio::execution::any_executor::query(Property) const
```

Комментарий исходника

```
Do not call this function directly. It is intended for use with the
asio::query customisation point.

For example:
@code execution::any_executor<execution::occupancy_t> ex = ...;
size_t n = asio::query(ex, execution::occupancy); @endcode
```

<a id="sym-2076370"></a>

## asio::execution::any_executor::execute

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 146 · prototype

```
void asio::execution::any_executor::execute(Function && f) const
```

Комментарий исходника

```
Throws asio::bad_executor if the polymorphic wrapper has no target.
```

<a id="sym-2076371"></a>

## asio::execution::any_executor::context

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 154 · prototype

```
automatically_determined asio::execution::any_executor::context() const
```

Комментарий исходника

```
This function is provided for backward compatibility. It is automatically
defined when the @c SupportableProperties... list includes a property of
type <tt>execution::context_as<U></tt>, for some type <tt>U</tt>.
```

<a id="sym-2076372"></a>

## asio::execution::any_executor::operator bool

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 161 · prototype

```
asio::execution::any_executor::operator bool() const
```

Комментарий исходника

```
@returns @c true if the polymorphic wrapper has a target executor,
otherwise false.
```

<a id="sym-2076373"></a>

## asio::execution::any_executor::target_type

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 164 · prototype

```
const type_info & asio::execution::any_executor::target_type() const
```

Комментарий исходника

```
Get the type of the target executor.
```

<a id="sym-2076374"></a>

## asio::execution::any_executor::target

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 167 · prototype

```
Executor * asio::execution::any_executor::target()
```

Комментарий исходника

```
Get a pointer to the target executor.
```

<a id="sym-2076375"></a>

## asio::execution::any_executor::target

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 170 · prototype

```
const Executor * asio::execution::any_executor::target() const
```

Комментарий исходника

```
Get a pointer to the target executor.
```

<a id="sym-2076376"></a>

## asio::execution::operator ==

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 178 · prototype

```
bool asio::execution::operator ==(const any_executor<SupportableProperties...> & a,const any_executor<SupportableProperties...> & b)
```

Комментарий исходника

```
@relates any_executor
```

<a id="sym-2076377"></a>

## asio::execution::operator ==

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 186 · prototype

```
bool asio::execution::operator ==(const any_executor<SupportableProperties...> & a,nullptr_t)
```

Комментарий исходника

```
@relates any_executor
```

<a id="sym-2076378"></a>

## asio::execution::operator ==

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 194 · prototype

```
bool asio::execution::operator ==(nullptr_t,const any_executor<SupportableProperties...> & b)
```

Комментарий исходника

```
@relates any_executor
```

<a id="sym-2076379"></a>

## asio::execution::operator !=

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 202 · prototype

```
bool asio::execution::operator !=(const any_executor<SupportableProperties...> & a,const any_executor<SupportableProperties...> & b)
```

Комментарий исходника

```
@relates any_executor
```

<a id="sym-2076380"></a>

## asio::execution::operator !=

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 210 · prototype

```
bool asio::execution::operator !=(const any_executor<SupportableProperties...> & a,nullptr_t)
```

Комментарий исходника

```
@relates any_executor
```

<a id="sym-2076381"></a>

## asio::execution::operator !=

Source/ThirdParty/asio/1.30.2/asio/execution/any_executor.hpp, строка 218 · prototype

```
bool asio::execution::operator !=(nullptr_t,const any_executor<SupportableProperties...> & b)
```

Комментарий исходника

```
@relates any_executor
```

<a id="sym-2076382"></a>

## asio::execution::bad_executor::bad_executor

Source/ThirdParty/asio/1.30.2/asio/execution/bad_executor.hpp, строка 31 · prototype

```
ASIO_DECL asio::execution::bad_executor::bad_executor()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2076383"></a>

## asio::execution::bad_executor::what

Source/ThirdParty/asio/1.30.2/asio/execution/bad_executor.hpp, строка 34 · prototype

```
ASIO_DECL const char * asio::execution::bad_executor::what() const
```

Комментарий исходника

```
Obtain message associated with exception.
```

<a id="sym-2076384"></a>

## asio::execution::blocking_t::possibly_t::possibly_t

Source/ThirdParty/asio/1.30.2/asio/execution/blocking.hpp, строка 76 · prototype

```
asio::execution::blocking_t::possibly_t::possibly_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076385"></a>

## asio::execution::blocking_t::possibly_t::value

Source/ThirdParty/asio/1.30.2/asio/execution/blocking.hpp, строка 82 · prototype

```
blocking_t asio::execution::blocking_t::possibly_t::value()
```

Комментарий исходника

```
@returns possibly_t();
```

<a id="sym-2076386"></a>

## asio::execution::blocking_t::always_t::always_t

Source/ThirdParty/asio/1.30.2/asio/execution/blocking.hpp, строка 104 · prototype

```
asio::execution::blocking_t::always_t::always_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076387"></a>

## asio::execution::blocking_t::always_t::value

Source/ThirdParty/asio/1.30.2/asio/execution/blocking.hpp, строка 110 · prototype

```
blocking_t asio::execution::blocking_t::always_t::value()
```

Комментарий исходника

```
@returns always_t();
```

<a id="sym-2076388"></a>

## asio::execution::blocking_t::never_t::never_t

Source/ThirdParty/asio/1.30.2/asio/execution/blocking.hpp, строка 132 · prototype

```
asio::execution::blocking_t::never_t::never_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076389"></a>

## asio::execution::blocking_t::never_t::value

Source/ThirdParty/asio/1.30.2/asio/execution/blocking.hpp, строка 138 · prototype

```
blocking_t asio::execution::blocking_t::never_t::value()
```

Комментарий исходника

```
@returns never_t();
```

<a id="sym-2076390"></a>

## asio::execution::blocking_t::blocking_t

Source/ThirdParty/asio/1.30.2/asio/execution/blocking.hpp, строка 151 · prototype

```
asio::execution::blocking_t::blocking_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076391"></a>

## asio::execution::blocking_t::blocking_t

Source/ThirdParty/asio/1.30.2/asio/execution/blocking.hpp, строка 154 · prototype

```
asio::execution::blocking_t::blocking_t(possibly_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-2076392"></a>

## asio::execution::blocking_t::blocking_t

Source/ThirdParty/asio/1.30.2/asio/execution/blocking.hpp, строка 157 · prototype

```
asio::execution::blocking_t::blocking_t(always_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-2076393"></a>

## asio::execution::blocking_t::blocking_t

Source/ThirdParty/asio/1.30.2/asio/execution/blocking.hpp, строка 160 · prototype

```
asio::execution::blocking_t::blocking_t(never_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-2076394"></a>

## asio::execution::blocking_adaptation_t::disallowed_t::disallowed_t

Source/ThirdParty/asio/1.30.2/asio/execution/blocking_adaptation.hpp, строка 77 · prototype

```
asio::execution::blocking_adaptation_t::disallowed_t::disallowed_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076395"></a>

## asio::execution::blocking_adaptation_t::disallowed_t::value

Source/ThirdParty/asio/1.30.2/asio/execution/blocking_adaptation.hpp, строка 83 · prototype

```
blocking_adaptation_t asio::execution::blocking_adaptation_t::disallowed_t::value()
```

Комментарий исходника

```
@returns disallowed_t();
```

<a id="sym-2076396"></a>

## asio::execution::blocking_adaptation_t::allowed_t::allowed_t

Source/ThirdParty/asio/1.30.2/asio/execution/blocking_adaptation.hpp, строка 103 · prototype

```
asio::execution::blocking_adaptation_t::allowed_t::allowed_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076397"></a>

## asio::execution::blocking_adaptation_t::allowed_t::value

Source/ThirdParty/asio/1.30.2/asio/execution/blocking_adaptation.hpp, строка 109 · prototype

```
blocking_adaptation_t asio::execution::blocking_adaptation_t::allowed_t::value()
```

Комментарий исходника

```
@returns allowed_t();
```

<a id="sym-2076398"></a>

## asio::execution::blocking_adaptation_t::blocking_adaptation_t

Source/ThirdParty/asio/1.30.2/asio/execution/blocking_adaptation.hpp, строка 121 · prototype

```
asio::execution::blocking_adaptation_t::blocking_adaptation_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076399"></a>

## asio::execution::blocking_adaptation_t::blocking_adaptation_t

Source/ThirdParty/asio/1.30.2/asio/execution/blocking_adaptation.hpp, строка 124 · prototype

```
asio::execution::blocking_adaptation_t::blocking_adaptation_t(disallowed_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-2076400"></a>

## asio::execution::blocking_adaptation_t::blocking_adaptation_t

Source/ThirdParty/asio/1.30.2/asio/execution/blocking_adaptation.hpp, строка 127 · prototype

```
asio::execution::blocking_adaptation_t::blocking_adaptation_t(allowed_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-2076401"></a>

## asio::execution::bad_executor::bad_executor

Source/ThirdParty/asio/1.30.2/asio/execution/impl/bad_executor.ipp, строка 26 · function

```
asio::execution::bad_executor::bad_executor()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-2076402"></a>

## asio::execution::bad_executor::what

Source/ThirdParty/asio/1.30.2/asio/execution/impl/bad_executor.ipp, строка 30 · function

```
const char * asio::execution::bad_executor::what() const
```

AST · строки 30–33

```
32 Возвращает "bad executor"
```

<a id="sym-2076403"></a>

## asio::execution::invocable_archetype::operator ()

Source/ThirdParty/asio/1.30.2/asio/execution/invocable_archetype.hpp, строка 32 · function

```
void asio::execution::invocable_archetype::operator ()(Args &&...)
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-2076404"></a>

## asio::execution::mapping_t::thread_t::thread_t

Source/ThirdParty/asio/1.30.2/asio/execution/mapping.hpp, строка 72 · prototype

```
asio::execution::mapping_t::thread_t::thread_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076405"></a>

## asio::execution::mapping_t::thread_t::value

Source/ThirdParty/asio/1.30.2/asio/execution/mapping.hpp, строка 78 · prototype

```
mapping_t asio::execution::mapping_t::thread_t::value()
```

Комментарий исходника

```
@returns thread_t();
```

<a id="sym-2076406"></a>

## asio::execution::mapping_t::new_thread_t::new_thread_t

Source/ThirdParty/asio/1.30.2/asio/execution/mapping.hpp, строка 99 · prototype

```
asio::execution::mapping_t::new_thread_t::new_thread_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076407"></a>

## asio::execution::mapping_t::new_thread_t::value

Source/ThirdParty/asio/1.30.2/asio/execution/mapping.hpp, строка 105 · prototype

```
mapping_t asio::execution::mapping_t::new_thread_t::value()
```

Комментарий исходника

```
@returns new_thread_t();
```

<a id="sym-2076408"></a>

## asio::execution::mapping_t::other_t::other_t

Source/ThirdParty/asio/1.30.2/asio/execution/mapping.hpp, строка 126 · prototype

```
asio::execution::mapping_t::other_t::other_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076409"></a>

## asio::execution::mapping_t::other_t::value

Source/ThirdParty/asio/1.30.2/asio/execution/mapping.hpp, строка 132 · prototype

```
mapping_t asio::execution::mapping_t::other_t::value()
```

Комментарий исходника

```
@returns other_t();
```

<a id="sym-2076410"></a>

## asio::execution::mapping_t::mapping_t

Source/ThirdParty/asio/1.30.2/asio/execution/mapping.hpp, строка 145 · prototype

```
asio::execution::mapping_t::mapping_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076411"></a>

## asio::execution::mapping_t::mapping_t

Source/ThirdParty/asio/1.30.2/asio/execution/mapping.hpp, строка 148 · prototype

```
asio::execution::mapping_t::mapping_t(thread_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-2076412"></a>

## asio::execution::mapping_t::mapping_t

Source/ThirdParty/asio/1.30.2/asio/execution/mapping.hpp, строка 151 · prototype

```
asio::execution::mapping_t::mapping_t(new_thread_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-2076413"></a>

## asio::execution::mapping_t::mapping_t

Source/ThirdParty/asio/1.30.2/asio/execution/mapping.hpp, строка 154 · prototype

```
asio::execution::mapping_t::mapping_t(other_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-2076414"></a>

## asio::execution::outstanding_work_t::untracked_t::untracked_t

Source/ThirdParty/asio/1.30.2/asio/execution/outstanding_work.hpp, строка 71 · prototype

```
asio::execution::outstanding_work_t::untracked_t::untracked_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076415"></a>

## asio::execution::outstanding_work_t::untracked_t::value

Source/ThirdParty/asio/1.30.2/asio/execution/outstanding_work.hpp, строка 77 · prototype

```
outstanding_work_t asio::execution::outstanding_work_t::untracked_t::value()
```

Комментарий исходника

```
@returns untracked_t();
```

<a id="sym-2076416"></a>

## asio::execution::outstanding_work_t::tracked_t::tracked_t

Source/ThirdParty/asio/1.30.2/asio/execution/outstanding_work.hpp, строка 98 · prototype

```
asio::execution::outstanding_work_t::tracked_t::tracked_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076417"></a>

## asio::execution::outstanding_work_t::tracked_t::value

Source/ThirdParty/asio/1.30.2/asio/execution/outstanding_work.hpp, строка 104 · prototype

```
outstanding_work_t asio::execution::outstanding_work_t::tracked_t::value()
```

Комментарий исходника

```
@returns tracked_t();
```

<a id="sym-2076418"></a>

## asio::execution::outstanding_work_t::outstanding_work_t

Source/ThirdParty/asio/1.30.2/asio/execution/outstanding_work.hpp, строка 116 · prototype

```
asio::execution::outstanding_work_t::outstanding_work_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076419"></a>

## asio::execution::outstanding_work_t::outstanding_work_t

Source/ThirdParty/asio/1.30.2/asio/execution/outstanding_work.hpp, строка 119 · prototype

```
asio::execution::outstanding_work_t::outstanding_work_t(untracked_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-2076420"></a>

## asio::execution::outstanding_work_t::outstanding_work_t

Source/ThirdParty/asio/1.30.2/asio/execution/outstanding_work.hpp, строка 122 · prototype

```
asio::execution::outstanding_work_t::outstanding_work_t(tracked_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-2076421"></a>

## asio::execution::relationship_t::fork_t::fork_t

Source/ThirdParty/asio/1.30.2/asio/execution/relationship.hpp, строка 72 · prototype

```
asio::execution::relationship_t::fork_t::fork_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076422"></a>

## asio::execution::relationship_t::fork_t::value

Source/ThirdParty/asio/1.30.2/asio/execution/relationship.hpp, строка 78 · prototype

```
relationship_t asio::execution::relationship_t::fork_t::value()
```

Комментарий исходника

```
@returns fork_t();
```

<a id="sym-2076423"></a>

## asio::execution::relationship_t::continuation_t::continuation_t

Source/ThirdParty/asio/1.30.2/asio/execution/relationship.hpp, строка 99 · prototype

```
asio::execution::relationship_t::continuation_t::continuation_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076424"></a>

## asio::execution::relationship_t::continuation_t::value

Source/ThirdParty/asio/1.30.2/asio/execution/relationship.hpp, строка 105 · prototype

```
relationship_t asio::execution::relationship_t::continuation_t::value()
```

Комментарий исходника

```
@returns continuation_t();
```

<a id="sym-2076425"></a>

## asio::execution::relationship_t::relationship_t

Source/ThirdParty/asio/1.30.2/asio/execution/relationship.hpp, строка 116 · prototype

```
asio::execution::relationship_t::relationship_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2076426"></a>

## asio::execution::relationship_t::relationship_t

Source/ThirdParty/asio/1.30.2/asio/execution/relationship.hpp, строка 119 · prototype

```
asio::execution::relationship_t::relationship_t(fork_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-2076427"></a>

## asio::execution::relationship_t::relationship_t

Source/ThirdParty/asio/1.30.2/asio/execution/relationship.hpp, строка 122 · prototype

```
asio::execution::relationship_t::relationship_t(continuation_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-2076428"></a>

## asio::use_service

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 32 · prototype

```
Service & asio::use_service(execution_context &)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077628)

<a id="sym-2076429"></a>

## asio::use_service

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 33 · prototype

```
Service & asio::use_service(io_context &)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077687)

<a id="sym-2076430"></a>

## asio::add_service

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 34 · prototype

```
void asio::add_service(execution_context &,Service *)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077630)

<a id="sym-2076431"></a>

## asio::has_service

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 35 · prototype

```
bool asio::has_service(execution_context &)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077631)

<a id="sym-2076432"></a>

## asio::execution_context::execution_context

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 113 · prototype

```
ASIO_DECL asio::execution_context::execution_context()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2076433"></a>

## asio::execution_context::~execution_context

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 116 · prototype

```
ASIO_DECL asio::execution_context::~execution_context()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2076434"></a>

## asio::execution_context::shutdown

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 127 · prototype

```
ASIO_DECL void asio::execution_context::shutdown()
```

Комментарий исходника

```
This function is implemented as follows:

@li For each service object @c svc in the execution_context set, in
reverse order of the beginning of service object lifetime, performs @c
svc->shutdown().
```

<a id="sym-2076435"></a>

## asio::execution_context::destroy

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 137 · prototype

```
ASIO_DECL void asio::execution_context::destroy()
```

Комментарий исходника

```
This function is implemented as follows:

@li For each service object @c svc in the execution_context set, in
reverse order * of the beginning of service object lifetime, performs
<tt>delete static_cast<execution_context::service*>(svc)</tt>.
```

<a id="sym-2076436"></a>

## asio::execution_context::notify_fork

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 193 · prototype

```
ASIO_DECL void asio::execution_context::notify_fork(fork_event event)
```

Комментарий исходника

```
This function is used to inform the execution_context that the process is
about to fork, or has just forked. This allows the execution_context, and
the services it contains, to perform any necessary housekeeping to ensure
correct operation following a fork.

This function must not be called while any other execution_context
function, or any function associated with the execution_context's derived
class, is being called in another thread. It is, however, safe to call
this function from within a completion handler, provided no other thread
is accessing the execution_context or its derived class.

@param event A fork-related event.

@throws asio::system_error Thrown on failure. If the notification
fails the execution_context object should no longer be used and should be
destroyed.

@par Example
The following code illustrates how to incorporate the notify_fork()
function:
@code my_execution_context.notify_fork(execution_context::fork_prepare);
if (fork() == 0)
{
  // This is the child process.
  my_execution_context.notify_fork(execution_context::fork_child);
}
else
{
  // This is the parent process.
  my_execution_context.notify_fork(execution_context::fork_parent);
} @endcode

@note For each service object @c svc in the execution_context set,
performs <tt>svc->notify_fork();</tt>. When processing the fork_prepare
event, services are visited in reverse order of the beginning of service
object lifetime. Otherwise, services are visited in order of the beginning
of service object lifetime.
```

<a id="sym-2076437"></a>

## asio::execution_context::id::id

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 287 · function

```
asio::execution_context::id::id()
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-2076438"></a>

## asio::execution_context::service::context

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 296 · prototype

```
execution_context & asio::execution_context::service::context()
```

[Разбор связанной реализации](symbols-2078.md#sym-2077632)

Комментарий исходника

```
Get the context object that owns the service.
```

<a id="sym-2076439"></a>

## asio::execution_context::service::service

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 303 · prototype

```
ASIO_DECL asio::execution_context::service::service(execution_context & owner)
```

Комментарий исходника

```
@param owner The execution_context object that owns the service.
```

<a id="sym-2076440"></a>

## asio::execution_context::service::~service

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 306 · prototype

```
ASIO_DECL asio::execution_context::service::~service()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2076441"></a>

## asio::execution_context::service::shutdown

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 310 · prototype

```
void asio::execution_context::service::shutdown()
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076442"></a>

## asio::execution_context::service::notify_fork

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 318 · prototype

```
ASIO_DECL void asio::execution_context::service::notify_fork(execution_context::fork_event event)
```

Комментарий исходника

```
This function is not a pure virtual so that services only have to
implement it if necessary. The default implementation does nothing.
```

<a id="sym-2076443"></a>

## asio::execution_context::service::key::key

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 324 · function

```
asio::execution_context::service::key::key()
```

AST · строки 324–324

```
324 Инициализирует — : type_info_(0), id_(0)
324 Пустое тело функции.
```

<a id="sym-2076444"></a>

## asio::service_already_exists::service_already_exists

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 339 · prototype

```
ASIO_DECL asio::service_already_exists::service_already_exists()
```

Реализация для этой записи пока не установлена.

<a id="sym-2076445"></a>

## asio::invalid_service_owner::invalid_service_owner

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 348 · prototype

```
ASIO_DECL asio::invalid_service_owner::invalid_service_owner()
```

Реализация для этой записи пока не установлена.

<a id="sym-2076446"></a>

## asio::detail::execution_context_service_base::execution_context_service_base

Source/ThirdParty/asio/1.30.2/asio/execution_context.hpp, строка 369 · function

```
asio::detail::execution_context_service_base::execution_context_service_base(execution_context & e)
```

AST · строки 369–372

```
370 Инициализирует — : execution_context::service(e)
371 Пустое тело функции.
```

<a id="sym-2076447"></a>

## asio::bad_executor::bad_executor

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 40 · prototype

```
ASIO_DECL asio::bad_executor::bad_executor()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2076448"></a>

## asio::bad_executor::what

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 43 · prototype

```
ASIO_DECL const char * asio::bad_executor::what() const
```

Комментарий исходника

```
Obtain message associated with exception.
```

<a id="sym-2076449"></a>

## asio::executor::executor

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 52 · function

```
asio::executor::executor()
```

AST · строки 52–55

```
53 Инициализирует — : impl_(0)
54 Пустое тело функции.
```

<a id="sym-2076450"></a>

## asio::executor::executor

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 58 · function

```
asio::executor::executor(nullptr_t)
```

AST · строки 58–61

```
59 Инициализирует — : impl_(0)
60 Пустое тело функции.
```

<a id="sym-2076451"></a>

## asio::executor::executor

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 64 · function

```
asio::executor::executor(const executor & other)
```

AST · строки 64–67

```
65 Инициализирует — : impl_(other.clone())
66 Пустое тело функции.
```

<a id="sym-2076452"></a>

## asio::executor::executor

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 70 · function

```
asio::executor::executor(executor && other)
```

AST · строки 70–74

```
71 Инициализирует — : impl_(other.impl_)
73 Записывает в other.impl_ значение 0
```

<a id="sym-2076453"></a>

## asio::executor::executor

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 78 · prototype

```
asio::executor::executor(Executor e)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077677)

Комментарий исходника

```
Construct a polymorphic wrapper for the specified executor.
```

<a id="sym-2076454"></a>

## asio::executor::executor

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 82 · function

```
asio::executor::executor(std::nothrow_t,const executor & other)
```

AST · строки 82–85

```
83 Инициализирует — : impl_(other.clone())
84 Пустое тело функции.
```

<a id="sym-2076455"></a>

## asio::executor::executor

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 89 · function

```
asio::executor::executor(std::nothrow_t,executor && other)
```

AST · строки 89–93

```
90 Инициализирует — : impl_(other.impl_)
92 Записывает в other.impl_ значение 0
```

<a id="sym-2076456"></a>

## asio::executor::executor

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 97 · prototype

```
asio::executor::executor(std::nothrow_t,Executor e)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077678)

Комментарий исходника

```
Construct a polymorphic wrapper for the specified executor.
```

<a id="sym-2076457"></a>

## asio::executor::executor

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 102 · prototype

```
asio::executor::executor(allocator_arg_t,const Allocator & a,Executor e)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077679)

Комментарий исходника

```
Allocator-aware constructor to create a polymorphic wrapper for the
specified executor.
```

<a id="sym-2076458"></a>

## asio::executor::~executor

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 105 · function

```
asio::executor::~executor()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает destroy()
```

<a id="sym-2076459"></a>

## asio::executor::operator =

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 111 · function

```
executor & asio::executor::operator =(const executor & other)
```

Границы Ctags · строки 111–116

```
113 Вызывает destroy()
114 Записывает в impl_ значение other.clone()
115 Возвращает *this
```

<a id="sym-2076460"></a>

## asio::executor::operator =

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 119 · function

```
executor & asio::executor::operator =(executor && other)
```

Границы Ctags · строки 119–125

```
121 Вызывает destroy()
122 Записывает в impl_ значение other.impl_
123 Записывает в other.impl_ значение 0
124 Возвращает *this
```

<a id="sym-2076461"></a>

## asio::executor::operator =

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 128 · function

```
executor & asio::executor::operator =(nullptr_t)
```

Границы Ctags · строки 128–133

```
130 Вызывает destroy()
131 Записывает в impl_ значение 0
132 Возвращает *this
```

<a id="sym-2076462"></a>

## asio::executor::operator =

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 138 · function

```
executor & asio::executor::operator =(Executor && e)
```

Границы Ctags · строки 138–145

```
140 Объявляет — executor tmp(static_cast<Executor&&>(e));
141 Вызывает destroy()
142 Записывает в impl_ значение tmp.impl_
143 Записывает в tmp.impl_ значение 0
144 Возвращает *this
```

<a id="sym-2076463"></a>

## asio::executor::context

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 148 · function

```
execution_context & asio::executor::context() const
```

Границы Ctags · строки 148–151

```
150 Возвращает get_impl()->context()
```

<a id="sym-2076464"></a>

## asio::executor::on_work_started

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 154 · function

```
void asio::executor::on_work_started() const
```

AST · строки 154–157

```
156 Вызывает get_impl()->on_work_started()
```

<a id="sym-2076465"></a>

## asio::executor::on_work_finished

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 160 · function

```
void asio::executor::on_work_finished() const
```

AST · строки 160–163

```
162 Вызывает get_impl()->on_work_finished()
```

<a id="sym-2076466"></a>

## asio::executor::dispatch

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 179 · prototype

```
void asio::executor::dispatch(Function && f,const Allocator & a) const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077680)

Комментарий исходника

```
This function is used to ask the executor to execute the given function
object. The function object is executed according to the rules of the
target executor object.

@param f The function object to be called. The executor will make a copy
of the handler object as required. The function signature of the function
object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-2076467"></a>

## asio::executor::post

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 195 · prototype

```
void asio::executor::post(Function && f,const Allocator & a) const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077681)

Комментарий исходника

```
This function is used to ask the executor to execute the given function
object. The function object is executed according to the rules of the
target executor object.

@param f The function object to be called. The executor will make
a copy of the handler object as required. The function signature of the
function object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-2076468"></a>

## asio::executor::defer

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 211 · prototype

```
void asio::executor::defer(Function && f,const Allocator & a) const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077682)

Комментарий исходника

```
This function is used to ask the executor to execute the given function
object. The function object is executed according to the rules of the
target executor object.

@param f The function object to be called. The executor will make
a copy of the handler object as required. The function signature of the
function object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-2076469"></a>

## asio::executor::unspecified_bool_true

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 215 · function

```
void asio::executor::unspecified_bool_true(unspecified_bool_type_t)
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-2076470"></a>

## asio::executor::operator unspecified_bool_type

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 218 · function

```
asio::executor::operator unspecified_bool_type() const
```

Границы Ctags · строки 218–221

```
220 Возвращает impl_ ? &executor::unspecified_bool_true : 0
```

<a id="sym-2076471"></a>

## asio::executor::target_type

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 229 · function

```
const std::type_info & asio::executor::target_type() const
```

Границы Ctags с фрагментами · строки 229–232

```
231 Возвращает impl_ ? impl_->target_type() : typeid(void)
```

<a id="sym-2076472"></a>

## asio::executor::target_type

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 234 · function

```
const void * asio::executor::target_type() const
```

AST · строки 234–237

```
236 Возвращает impl_ ? impl_->target_type() : 0
```

<a id="sym-2076473"></a>

## asio::executor::target

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 246 · prototype

```
Executor * asio::executor::target()
```

[Разбор связанной реализации](symbols-2078.md#sym-2077683)

Комментарий исходника

```
@returns If <tt>target_type() == typeid(T)</tt>, a pointer to the stored
executor target; otherwise, a null pointer.
```

<a id="sym-2076474"></a>

## asio::executor::target

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 254 · prototype

```
const Executor * asio::executor::target() const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077684)

Комментарий исходника

```
@returns If <tt>target_type() == typeid(T)</tt>, a pointer to the stored
executor target; otherwise, a null pointer.
```

<a id="sym-2076475"></a>

## asio::operator ==

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 257 · function

```
bool asio::operator ==(const executor & a,const executor & b)
```

AST · строки 257–265

```
260 Если (a.impl_ == b.impl_)
261   Возвращает true
262 Если (!a.impl_ || !b.impl_)
263   Возвращает false
264 Возвращает a.impl_->equals(b.impl_)
```

<a id="sym-2076476"></a>

## asio::operator !=

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 268 · function

```
bool asio::operator !=(const executor & a,const executor & b)
```

AST · строки 268–272

```
271 Возвращает !(a == b)
```

<a id="sym-2076477"></a>

## asio::executor::type_id

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 286 · function

```
type_id_result_type asio::executor::type_id()
```

AST · строки 286–294

```
288 Ветка препроцессора — #if !defined(ASIO_NO_TYPEID)
289   Возвращает typeid(T)
290   Ветка препроцессора — #else // !defined(ASIO_NO_TYPEID)
291     Объявляет — static int unique_id;
292     Возвращает &unique_id
```

<a id="sym-2076478"></a>

## asio::executor::impl_base::clone

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 300 · prototype

```
impl_base * asio::executor::impl_base::clone() const
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076479"></a>

## asio::executor::impl_base::destroy

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 301 · prototype

```
void asio::executor::impl_base::destroy()
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076480"></a>

## asio::executor::impl_base::context

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 302 · prototype

```
execution_context & asio::executor::impl_base::context()
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076481"></a>

## asio::executor::impl_base::on_work_started

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 303 · prototype

```
void asio::executor::impl_base::on_work_started()
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076482"></a>

## asio::executor::impl_base::on_work_finished

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 304 · prototype

```
void asio::executor::impl_base::on_work_finished()
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076483"></a>

## asio::executor::impl_base::dispatch

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 305 · prototype

```
void asio::executor::impl_base::dispatch(function &&)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076484"></a>

## asio::executor::impl_base::post

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 306 · prototype

```
void asio::executor::impl_base::post(function &&)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076485"></a>

## asio::executor::impl_base::defer

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 307 · prototype

```
void asio::executor::impl_base::defer(function &&)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076486"></a>

## asio::executor::impl_base::target_type

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 308 · prototype

```
type_id_result_type asio::executor::impl_base::target_type() const
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076487"></a>

## asio::executor::impl_base::target

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 309 · prototype

```
void * asio::executor::impl_base::target()
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076488"></a>

## asio::executor::impl_base::target

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 310 · prototype

```
const void * asio::executor::impl_base::target() const
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076489"></a>

## asio::executor::impl_base::equals

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 311 · prototype

```
bool asio::executor::impl_base::equals(const impl_base * e) const
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2076490"></a>

## asio::executor::impl_base::impl_base

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 314 · function

```
asio::executor::impl_base::impl_base(bool fast_dispatch)
```

AST · строки 314–314

```
314 Инициализирует — : fast_dispatch_(fast_dispatch)
314 Пустое тело функции.
```

<a id="sym-2076491"></a>

## asio::executor::impl_base::~impl_base

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 315 · function

```
asio::executor::impl_base::~impl_base()
```

AST · строки 315–315

```
315 Пустое тело функции.
```

<a id="sym-2076492"></a>

## asio::executor::get_impl

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 323 · function

```
impl_base * asio::executor::get_impl() const
```

AST · строки 323–331

```
325 Если (!impl_)
327   Объявляет — bad_executor ex;
328   Вызывает asio::detail::throw_exception(ex)
330 Возвращает impl_
```

<a id="sym-2076493"></a>

## asio::executor::clone

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 334 · function

```
impl_base * asio::executor::clone() const
```

AST · строки 334–337

```
336 Возвращает impl_ ? impl_->clone() : 0
```

<a id="sym-2076494"></a>

## asio::executor::destroy

Source/ThirdParty/asio/1.30.2/asio/executor.hpp, строка 340 · function

```
void asio::executor::destroy()
```

AST · строки 340–344

```
342 Если (impl_)
343   Вызывает impl_->destroy()
```

<a id="sym-2076495"></a>

## asio::executor_work_guard::executor_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 52 · prototype

```
asio::executor_work_guard::executor_work_guard(const executor_type & e)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2077.md#sym-2076502) · [вариант 2](symbols-2077.md#sym-2076510)

Комментарий исходника

```
Stores a copy of @c e and calls <tt>on_work_started()</tt> on it.
```

<a id="sym-2076496"></a>

## asio::executor_work_guard::executor_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 55 · prototype

```
asio::executor_work_guard::executor_work_guard(const executor_work_guard & other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2077.md#sym-2076503) · [вариант 2](symbols-2077.md#sym-2076511)

Комментарий исходника

```
Copy constructor.
```

<a id="sym-2076497"></a>

## asio::executor_work_guard::executor_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 58 · prototype

```
asio::executor_work_guard::executor_work_guard(executor_work_guard && other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2077.md#sym-2076504) · [вариант 2](symbols-2077.md#sym-2076512)

Комментарий исходника

```
Move constructor.
```

<a id="sym-2076498"></a>

## asio::executor_work_guard::~executor_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 65 · prototype

```
asio::executor_work_guard::~executor_work_guard()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2077.md#sym-2076505) · [вариант 2](symbols-2077.md#sym-2076513)

Комментарий исходника

```
Unless the object has already been reset, or is in a moved-from state,
calls <tt>on_work_finished()</tt> on the stored executor.
```

<a id="sym-2076499"></a>

## asio::executor_work_guard::get_executor

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 68 · prototype

```
executor_type asio::executor_work_guard::get_executor() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2077.md#sym-2076506) · [вариант 2](symbols-2077.md#sym-2076514)

Комментарий исходника

```
Obtain the associated executor.
```

<a id="sym-2076500"></a>

## asio::executor_work_guard::owns_work

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 71 · prototype

```
bool asio::executor_work_guard::owns_work() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2077.md#sym-2076507) · [вариант 2](symbols-2077.md#sym-2076515)

Комментарий исходника

```
Whether the executor_work_guard object owns some outstanding work.
```

<a id="sym-2076501"></a>

## asio::executor_work_guard::reset

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 78 · prototype

```
void asio::executor_work_guard::reset()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2077.md#sym-2076508) · [вариант 2](symbols-2077.md#sym-2076516)

Комментарий исходника

```
Unless the object has already been reset, or is in a moved-from state,
calls <tt>on_work_finished()</tt> on the stored executor.
```

<a id="sym-2076502"></a>

## asio::executor_work_guard::executor_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 96 · function

```
asio::executor_work_guard::executor_work_guard(const executor_type & e)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(ASIO_NO_TS_EXECUTORS)
```

AST · строки 96–101

```
97 Инициализирует — : executor_(e), owns_(true)
100 Вызывает executor_.on_work_started()
```

<a id="sym-2076503"></a>

## asio::executor_work_guard::executor_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 103 · function

```
asio::executor_work_guard::executor_work_guard(const executor_work_guard & other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(ASIO_NO_TS_EXECUTORS)
```

AST · строки 103–109

```
104 Инициализирует — : executor_(other.executor_), owns_(other.owns_)
107 Если (owns_)
108   Вызывает executor_.on_work_started()
```

<a id="sym-2076504"></a>

## asio::executor_work_guard::executor_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 111 · function

```
asio::executor_work_guard::executor_work_guard(executor_work_guard && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(ASIO_NO_TS_EXECUTORS)
```

AST · строки 111–116

```
112 Инициализирует — : executor_(static_cast<Executor&&>(other.executor_)), owns_(other.owns_)
115 Записывает в other.owns_ значение false
```

<a id="sym-2076505"></a>

## asio::executor_work_guard::~executor_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 118 · function

```
asio::executor_work_guard::~executor_work_guard()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(ASIO_NO_TS_EXECUTORS)
```

AST · строки 118–122

```
120 Если (owns_)
121   Вызывает executor_.on_work_finished()
```

<a id="sym-2076506"></a>

## asio::executor_work_guard::get_executor

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 124 · function

```
executor_type asio::executor_work_guard::get_executor() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(ASIO_NO_TS_EXECUTORS)
```

AST · строки 124–127

```
126 Возвращает executor_
```

<a id="sym-2076507"></a>

## asio::executor_work_guard::owns_work

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 129 · function

```
bool asio::executor_work_guard::owns_work() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(ASIO_NO_TS_EXECUTORS)
```

AST · строки 129–132

```
131 Возвращает owns_
```

<a id="sym-2076508"></a>

## asio::executor_work_guard::reset

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 134 · function

```
void asio::executor_work_guard::reset()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(ASIO_NO_TS_EXECUTORS)
```

AST · строки 134–141

```
136 Если (owns_)
138   Вызывает executor_.on_work_finished()
139   Записывает в owns_ значение false
```

<a id="sym-2076509"></a>

## asio::executor_work_guard::operator =

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 145 · prototype

```
executor_work_guard & asio::executor_work_guard::operator =(const executor_work_guard &)
```

Комментарий исходника

```
Disallow assignment.
```

<a id="sym-2076510"></a>

## asio::executor_work_guard::executor_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 165 · function

```
asio::executor_work_guard::executor_work_guard(const executor_type & e)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 165–171

```
166 Инициализирует — : executor_(e), owns_(true)
169 Операция — new (&work_) work_type(asio::prefer(executor_, execution::outstanding_work.tracked))
```

<a id="sym-2076511"></a>

## asio::executor_work_guard::executor_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 173 · function

```
asio::executor_work_guard::executor_work_guard(const executor_work_guard & other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 173–182

```
174 Инициализирует — : executor_(other.executor_), owns_(other.owns_)
177 Если (owns_)
179   Операция — new (&work_) work_type(asio::prefer(executor_, execution::outstanding_work.tracked))
```

<a id="sym-2076512"></a>

## asio::executor_work_guard::executor_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 184 · function

```
asio::executor_work_guard::executor_work_guard(executor_work_guard && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 184–196

```
185 Инициализирует — : executor_(static_cast<Executor&&>(other.executor_)), owns_(other.owns_)
188 Если (owns_)
190   Операция — new (&work_) work_type( static_cast<work_type&&>( *static_cast<work_type*>( static_cast<void*>(&other.work_))))
194   Записывает в other.owns_ значение false
```

<a id="sym-2076513"></a>

## asio::executor_work_guard::~executor_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 198 · function

```
asio::executor_work_guard::~executor_work_guard()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 198–202

```
200 Если (owns_)
201   Вызывает static_cast<work_type*>(static_cast<void*>(&work_))->~work_type()
```

<a id="sym-2076514"></a>

## asio::executor_work_guard::get_executor

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 204 · function

```
executor_type asio::executor_work_guard::get_executor() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 204–207

```
206 Возвращает executor_
```

<a id="sym-2076515"></a>

## asio::executor_work_guard::owns_work

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 209 · function

```
bool asio::executor_work_guard::owns_work() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 209–212

```
211 Возвращает owns_
```

<a id="sym-2076516"></a>

## asio::executor_work_guard::reset

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 214 · function

```
void asio::executor_work_guard::reset()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 214–221

```
216 Если (owns_)
218   Вызывает static_cast<work_type*>(static_cast<void*>(&work_))->~work_type()
219   Записывает в owns_ значение false
```

<a id="sym-2076517"></a>

## asio::executor_work_guard::operator =

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 225 · prototype

```
executor_work_guard & asio::executor_work_guard::operator =(const executor_work_guard &)
```

Комментарий исходника

```
Disallow assignment.
```

<a id="sym-2076518"></a>

## asio::make_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 249 · function

```
ASIO_NODISCARD executor_work_guard<Executor> asio::make_work_guard(const Executor & ex,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 249–255

```
254 Возвращает executor_work_guard<Executor>(ex)
```

<a id="sym-2076519"></a>

## asio::make_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 267 · function

```
ASIO_NODISCARD executor_work_guard<typename ExecutionContext::executor_type> asio::make_work_guard(ExecutionContext & ctx,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 267–274

```
272 Возвращает executor_work_guard<typename ExecutionContext::executor_type>( ctx.get_executor())
```

<a id="sym-2076520"></a>

## asio::make_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 293 · function

```
asio::make_work_guard(const T & t)
```

AST · строки 293–297

```
295 Возвращает executor_work_guard<associated_executor_t<T>>( associated_executor<T>::get(t))
```

<a id="sym-2076521"></a>

## asio::make_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 314 · function

```
ASIO_NODISCARD executor_work_guard<associated_executor_t<T,Executor>> asio::make_work_guard(const T & t,const Executor & ex,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 314–321

```
319 Возвращает executor_work_guard<associated_executor_t<T, Executor>>( associated_executor<T, Executor>::get(t, ex))
```

<a id="sym-2076522"></a>

## asio::make_work_guard

Source/ThirdParty/asio/1.30.2/asio/executor_work_guard.hpp, строка 338 · function

```
ASIO_NODISCARD executor_work_guard<associated_executor_t<T,typename ExecutionContext::executor_type>> asio::make_work_guard(const T & t,ExecutionContext & ctx,constraint_t<!is_executor<T>::value>=0,constraint_t<!execution::is_executor<T>::value>=0,constraint_t<!is_convertible<T &,execution_context &>::value>=0,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 338–356

```
352 Возвращает executor_work_guard< associated_executor_t<T, typename ExecutionContext::executor_type>>( associated_executor<T, typename ExecutionContext::executor_type>::get( t, ctx.get_executor()))
```

<a id="sym-2076523"></a>

## asio::experimental::as_single_t::as_single_t

Source/ThirdParty/asio/1.30.2/asio/experimental/as_single.hpp, строка 50 · function

```
asio::experimental::as_single_t::as_single_t(default_constructor_tag=default_constructor_tag (),CompletionToken token=CompletionToken ())
```

AST · строки 50–55

```
53 Инициализирует — : token_(static_cast<CompletionToken&&>(token))
54 Пустое тело функции.
```

<a id="sym-2076524"></a>

## asio::experimental::as_single_t::as_single_t

Source/ThirdParty/asio/1.30.2/asio/experimental/as_single.hpp, строка 59 · function

```
asio::experimental::as_single_t::as_single_t(T && completion_token)
```

AST · строки 59–63

```
61 Инициализирует — : token_(static_cast<T&&>(completion_token))
62 Пустое тело функции.
```

<a id="sym-2076525"></a>

## asio::experimental::as_single_t::executor_with_default::executor_with_default

Source/ThirdParty/asio/1.30.2/asio/experimental/as_single.hpp, строка 74 · function

```
asio::experimental::as_single_t::executor_with_default::executor_with_default(const InnerExecutor & ex)
```

AST · строки 74–77

```
75 Инициализирует — : InnerExecutor(ex)
76 Пустое тело функции.
```

<a id="sym-2076526"></a>

## asio::experimental::as_single_t::executor_with_default::executor_with_default

Source/ThirdParty/asio/1.30.2/asio/experimental/as_single.hpp, строка 82 · function

```
asio::experimental::as_single_t::executor_with_default::executor_with_default(const OtherExecutor & ex,constraint_t<is_convertible<OtherExecutor,InnerExecutor>::value>=0)
```

AST · строки 82–88

```
86 Инициализирует — : InnerExecutor(ex)
87 Пустое тело функции.
```

<a id="sym-2076527"></a>

## asio::experimental::as_single_t::as_default_on

Source/ThirdParty/asio/1.30.2/asio/experimental/as_single.hpp, строка 103 · function

```
decay_t<T>::rebind_executor::other asio::experimental::as_single_t::as_default_on(T && object)
```

AST с фрагментами · строки 103–108

```
105 Возвращает typename decay_t<T>::template rebind_executor< executor_with_default<typename decay_t<T>::executor_type> >::other(static_cast<T&&>(object))
```

<a id="sym-2076528"></a>

## asio::experimental::as_single

Source/ThirdParty/asio/1.30.2/asio/experimental/as_single.hpp, строка 119 · function

```
ASIO_NODISCARD as_single_t<decay_t<CompletionToken>> asio::experimental::as_single(CompletionToken && completion_token)
```

AST · строки 119–123

```
121 Возвращает as_single_t<decay_t<CompletionToken>>( static_cast<CompletionToken&&>(completion_token))
```

<a id="sym-2076529"></a>

## asio::experimental::awaitable_operators::detail::awaitable_wrap

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 39 · function

```
awaitable<T,Executor> asio::experimental::awaitable_operators::detail::awaitable_wrap(awaitable<T,Executor> a,constraint_t<is_constructible<T>::value> * =0)
```

AST · строки 39–43

```
42 Возвращает a
```

<a id="sym-2076530"></a>

## asio::experimental::awaitable_operators::detail::awaitable_wrap

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 46 · function

```
awaitable<std::optional<T>,Executor> asio::experimental::awaitable_operators::detail::awaitable_wrap(awaitable<T,Executor> a,constraint_t<!is_constructible<T>::value> * =0)
```

AST · строки 46–50

```
49 Завершает корутину — co_return std::optional<T>(co_await std::move(a));
```

<a id="sym-2076531"></a>

## asio::experimental::awaitable_operators::detail::awaitable_unwrap

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 53 · function

```
T & asio::experimental::awaitable_operators::detail::awaitable_unwrap(conditional_t<true,T,void> & r,constraint_t<is_constructible<T>::value> * =0)
```

Границы Ctags · строки 53–57

```
56 Возвращает r
```

<a id="sym-2076532"></a>

## asio::experimental::awaitable_operators::detail::awaitable_unwrap

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 60 · function

```
T & asio::experimental::awaitable_operators::detail::awaitable_unwrap(std::optional<conditional_t<true,T,void>> & r,constraint_t<!is_constructible<T>::value> * =0)
```

Границы Ctags · строки 60–64

```
63 Возвращает *r
```

<a id="sym-2076533"></a>

## asio::experimental::awaitable_operators::operator &&

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 74 · function

```
awaitable<void,Executor> asio::experimental::awaitable_operators::operator &&(awaitable<void,Executor> t,awaitable<void,Executor> u)
```

AST · строки 74–95

```
77 Объявляет — auto ex = co_await this_coro::executor;
79 Объявляет — auto [order, ex0, ex1] = co_await make_parallel_group( co_spawn(ex, std::move(t), deferred), co_spawn(ex, std::move(u), deferred) ).async_wait( wait_for_one_error(), deferred );
88 Если (ex0 && ex1)
89   Выбрасывает исключение — throw multiple_exceptions(ex0);
90 Если (ex0)
91   Вызывает std::rethrow_exception(ex0)
92 Если (ex1)
93   Вызывает std::rethrow_exception(ex1)
94 Завершает корутину — co_return;
```

<a id="sym-2076534"></a>

## asio::experimental::awaitable_operators::operator &&

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 103 · function

```
awaitable<U,Executor> asio::experimental::awaitable_operators::operator &&(awaitable<void,Executor> t,awaitable<U,Executor> u)
```

AST · строки 103–124

```
106 Объявляет — auto ex = co_await this_coro::executor;
108 Объявляет — auto [order, ex0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, std::move(t), deferred), co_spawn(ex, detail::awaitable_wrap(std::move(u)), deferred) ).async_wait( wait_for_one_error(), deferred );
117 Если (ex0 && ex1)
118   Выбрасывает исключение — throw multiple_exceptions(ex0);
119 Если (ex0)
120   Вызывает std::rethrow_exception(ex0)
121 Если (ex1)
122   Вызывает std::rethrow_exception(ex1)
123 Завершает корутину — co_return std::move(detail::awaitable_unwrap<U>(r1));
```

<a id="sym-2076535"></a>

## asio::experimental::awaitable_operators::operator &&

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 132 · function

```
awaitable<T,Executor> asio::experimental::awaitable_operators::operator &&(awaitable<T,Executor> t,awaitable<void,Executor> u)
```

AST · строки 132–153

```
135 Объявляет — auto ex = co_await this_coro::executor;
137 Объявляет — auto [order, ex0, r0, ex1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, std::move(u), deferred) ).async_wait( wait_for_one_error(), deferred );
146 Если (ex0 && ex1)
147   Выбрасывает исключение — throw multiple_exceptions(ex0);
148 Если (ex0)
149   Вызывает std::rethrow_exception(ex0)
150 Если (ex1)
151   Вызывает std::rethrow_exception(ex1)
152 Завершает корутину — co_return std::move(detail::awaitable_unwrap<T>(r0));
```

<a id="sym-2076536"></a>

## asio::experimental::awaitable_operators::operator &&

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 161 · function

```
awaitable<std::tuple<T,U>,Executor> asio::experimental::awaitable_operators::operator &&(awaitable<T,Executor> t,awaitable<U,Executor> u)
```

AST · строки 161–184

```
164 Объявляет — auto ex = co_await this_coro::executor;
166 Объявляет — auto [order, ex0, r0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, detail::awaitable_wrap(std::move(u)), deferred) ).async_wait( wait_for_one_error(), deferred );
175 Если (ex0 && ex1)
176   Выбрасывает исключение — throw multiple_exceptions(ex0);
177 Если (ex0)
178   Вызывает std::rethrow_exception(ex0)
179 Если (ex1)
180   Вызывает std::rethrow_exception(ex1)
181 Завершает корутину — co_return std::make_tuple( std::move(detail::awaitable_unwrap<T>(r0)), std::move(detail::awaitable_unwrap<U>(r1)));
```

<a id="sym-2076537"></a>

## asio::experimental::awaitable_operators::operator &&

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 192 · function

```
awaitable<std::tuple<T...,std::monostate>,Executor> asio::experimental::awaitable_operators::operator &&(awaitable<std::tuple<T...>,Executor> t,awaitable<void,Executor> u)
```

AST · строки 192–213

```
195 Объявляет — auto ex = co_await this_coro::executor;
197 Объявляет — auto [order, ex0, r0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, std::move(u), deferred) ).async_wait( wait_for_one_error(), deferred );
206 Если (ex0 && ex1)
207   Выбрасывает исключение — throw multiple_exceptions(ex0);
208 Если (ex0)
209   Вызывает std::rethrow_exception(ex0)
210 Если (ex1)
211   Вызывает std::rethrow_exception(ex1)
212 Завершает корутину — co_return std::move(detail::awaitable_unwrap<std::tuple<T...>>(r0));
```

<a id="sym-2076538"></a>

## asio::experimental::awaitable_operators::operator &&

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 221 · function

```
awaitable<std::tuple<T...,U>,Executor> asio::experimental::awaitable_operators::operator &&(awaitable<std::tuple<T...>,Executor> t,awaitable<U,Executor> u)
```

AST · строки 221–244

```
224 Объявляет — auto ex = co_await this_coro::executor;
226 Объявляет — auto [order, ex0, r0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, detail::awaitable_wrap(std::move(u)), deferred) ).async_wait( wait_for_one_error(), deferred );
235 Если (ex0 && ex1)
236   Выбрасывает исключение — throw multiple_exceptions(ex0);
237 Если (ex0)
238   Вызывает std::rethrow_exception(ex0)
239 Если (ex1)
240   Вызывает std::rethrow_exception(ex1)
241 Завершает корутину — co_return std::tuple_cat( std::move(detail::awaitable_unwrap<std::tuple<T...>>(r0)), std::make_tuple(std::move(detail::awaitable_unwrap<U>(r1))));
```

<a id="sym-2076539"></a>

## asio::experimental::awaitable_operators::operator ||

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 252 · function

```
awaitable<std::variant<std::monostate,std::monostate>,Executor> asio::experimental::awaitable_operators::operator ||(awaitable<void,Executor> t,awaitable<void,Executor> u)
```

AST · строки 252–286

```
255 Объявляет — auto ex = co_await this_coro::executor;
257 Объявляет — auto [order, ex0, ex1] = co_await make_parallel_group( co_spawn(ex, std::move(t), deferred), co_spawn(ex, std::move(u), deferred) ).async_wait( wait_for_one_success(), deferred );
266 Если (order[0] == 0)
268   Если (!ex0)
269     Завершает корутину — co_return std::variant<std::monostate, std::monostate>{ std::in_place_index<0>};
271   Если (!ex1)
272     Завершает корутину — co_return std::variant<std::monostate, std::monostate>{ std::in_place_index<1>};
274   Выбрасывает исключение — throw multiple_exceptions(ex0);
276 Иначе
278   Если (!ex1)
279     Завершает корутину — co_return std::variant<std::monostate, std::monostate>{ std::in_place_index<1>};
281   Если (!ex0)
282     Завершает корутину — co_return std::variant<std::monostate, std::monostate>{ std::in_place_index<0>};
284   Выбрасывает исключение — throw multiple_exceptions(ex1);
```

<a id="sym-2076540"></a>

## asio::experimental::awaitable_operators::operator ||

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 294 · function

```
awaitable<std::variant<std::monostate,U>,Executor> asio::experimental::awaitable_operators::operator ||(awaitable<void,Executor> t,awaitable<U,Executor> u)
```

AST · строки 294–330

```
297 Объявляет — auto ex = co_await this_coro::executor;
299 Объявляет — auto [order, ex0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, std::move(t), deferred), co_spawn(ex, detail::awaitable_wrap(std::move(u)), deferred) ).async_wait( wait_for_one_success(), deferred );
308 Если (order[0] == 0)
310   Если (!ex0)
311     Завершает корутину — co_return std::variant<std::monostate, U>{ std::in_place_index<0>};
313   Если (!ex1)
314     Завершает корутину — co_return std::variant<std::monostate, U>{ std::in_place_index<1>, std::move(detail::awaitable_unwrap<U>(r1))};
317   Выбрасывает исключение — throw multiple_exceptions(ex0);
319 Иначе
321   Если (!ex1)
322     Завершает корутину — co_return std::variant<std::monostate, U>{ std::in_place_index<1>, std::move(detail::awaitable_unwrap<U>(r1))};
325   Если (!ex0)
326     Завершает корутину — co_return std::variant<std::monostate, U>{ std::in_place_index<0>};
328   Выбрасывает исключение — throw multiple_exceptions(ex1);
```

<a id="sym-2076541"></a>

## asio::experimental::awaitable_operators::operator ||

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 338 · function

```
awaitable<std::variant<T,std::monostate>,Executor> asio::experimental::awaitable_operators::operator ||(awaitable<T,Executor> t,awaitable<void,Executor> u)
```

AST · строки 338–374

```
341 Объявляет — auto ex = co_await this_coro::executor;
343 Объявляет — auto [order, ex0, r0, ex1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, std::move(u), deferred) ).async_wait( wait_for_one_success(), deferred );
352 Если (order[0] == 0)
354   Если (!ex0)
355     Завершает корутину — co_return std::variant<T, std::monostate>{ std::in_place_index<0>, std::move(detail::awaitable_unwrap<T>(r0))};
358   Если (!ex1)
359     Завершает корутину — co_return std::variant<T, std::monostate>{ std::in_place_index<1>};
361   Выбрасывает исключение — throw multiple_exceptions(ex0);
363 Иначе
365   Если (!ex1)
366     Завершает корутину — co_return std::variant<T, std::monostate>{ std::in_place_index<1>};
368   Если (!ex0)
369     Завершает корутину — co_return std::variant<T, std::monostate>{ std::in_place_index<0>, std::move(detail::awaitable_unwrap<T>(r0))};
372   Выбрасывает исключение — throw multiple_exceptions(ex1);
```

<a id="sym-2076542"></a>

## asio::experimental::awaitable_operators::operator ||

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 382 · function

```
awaitable<std::variant<T,U>,Executor> asio::experimental::awaitable_operators::operator ||(awaitable<T,Executor> t,awaitable<U,Executor> u)
```

AST · строки 382–420

```
385 Объявляет — auto ex = co_await this_coro::executor;
387 Объявляет — auto [order, ex0, r0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, detail::awaitable_wrap(std::move(u)), deferred) ).async_wait( wait_for_one_success(), deferred );
396 Если (order[0] == 0)
398   Если (!ex0)
399     Завершает корутину — co_return std::variant<T, U>{ std::in_place_index<0>, std::move(detail::awaitable_unwrap<T>(r0))};
402   Если (!ex1)
403     Завершает корутину — co_return std::variant<T, U>{ std::in_place_index<1>, std::move(detail::awaitable_unwrap<U>(r1))};
406   Выбрасывает исключение — throw multiple_exceptions(ex0);
408 Иначе
410   Если (!ex1)
411     Завершает корутину — co_return std::variant<T, U>{ std::in_place_index<1>, std::move(detail::awaitable_unwrap<U>(r1))};
414   Если (!ex0)
415     Завершает корутину — co_return std::variant<T, U>{ std::in_place_index<0>, std::move(detail::awaitable_unwrap<T>(r0))};
418   Выбрасывает исключение — throw multiple_exceptions(ex1);
```

<a id="sym-2076543"></a>

## asio::experimental::awaitable_operators::detail::widen_variant::call

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 428 · function

```
std::variant<T...> asio::experimental::awaitable_operators::detail::widen_variant::call(SourceVariant & source)
```

AST · строки 428–437

```
430 Если (source.index() == I)
431   Возвращает std::variant<T...>{ std::in_place_index<I>, std::move(std::get<I>(source))}
433 Иначе
433   Если (I + 1 < std::variant_size_v<SourceVariant>)
434     Возвращает call<I + 1>(source)
435   Иначе
436     Выбрасывает исключение — throw std::logic_error("empty variant");
```

<a id="sym-2076544"></a>

## asio::experimental::awaitable_operators::operator ||

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 448 · function

```
awaitable<std::variant<T...,std::monostate>,Executor> asio::experimental::awaitable_operators::operator ||(awaitable<std::variant<T...>,Executor> t,awaitable<void,Executor> u)
```

AST · строки 448–483

```
451 Объявляет — auto ex = co_await this_coro::executor;
453 Объявляет — auto [order, ex0, r0, ex1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, std::move(u), deferred) ).async_wait( wait_for_one_success(), deferred );
462 Операция — using widen = detail::widen_variant<T..., std::monostate>;
463 Если (order[0] == 0)
465   Если (!ex0)
466     Завершает корутину — co_return widen::template call<0>( detail::awaitable_unwrap<std::variant<T...>>(r0));
468   Если (!ex1)
469     Завершает корутину — co_return std::variant<T..., std::monostate>{ std::in_place_index<sizeof...(T)>};
471   Выбрасывает исключение — throw multiple_exceptions(ex0);
473 Иначе
475   Если (!ex1)
476     Завершает корутину — co_return std::variant<T..., std::monostate>{ std::in_place_index<sizeof...(T)>};
478   Если (!ex0)
479     Завершает корутину — co_return widen::template call<0>( detail::awaitable_unwrap<std::variant<T...>>(r0));
481   Выбрасывает исключение — throw multiple_exceptions(ex1);
```

<a id="sym-2076545"></a>

## asio::experimental::awaitable_operators::operator ||

Source/ThirdParty/asio/1.30.2/asio/experimental/awaitable_operators.hpp, строка 491 · function

```
awaitable<std::variant<T...,U>,Executor> asio::experimental::awaitable_operators::operator ||(awaitable<std::variant<T...>,Executor> t,awaitable<U,Executor> u)
```

AST · строки 491–528

```
494 Объявляет — auto ex = co_await this_coro::executor;
496 Объявляет — auto [order, ex0, r0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, detail::awaitable_wrap(std::move(u)), deferred) ).async_wait( wait_for_one_success(), deferred );
505 Операция — using widen = detail::widen_variant<T..., U>;
506 Если (order[0] == 0)
508   Если (!ex0)
509     Завершает корутину — co_return widen::template call<0>( detail::awaitable_unwrap<std::variant<T...>>(r0));
511   Если (!ex1)
512     Завершает корутину — co_return std::variant<T..., U>{ std::in_place_index<sizeof...(T)>, std::move(detail::awaitable_unwrap<U>(r1))};
515   Выбрасывает исключение — throw multiple_exceptions(ex0);
517 Иначе
519   Если (!ex1)
520     Завершает корутину — co_return std::variant<T..., U>{ std::in_place_index<sizeof...(T)>, std::move(detail::awaitable_unwrap<U>(r1))};
523   Если (!ex0)
524     Завершает корутину — co_return widen::template call<0>( detail::awaitable_unwrap<std::variant<T...>>(r0));
526   Выбрасывает исключение — throw multiple_exceptions(ex1);
```

<a id="sym-2076546"></a>

## asio::experimental::basic_channel::do_async_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 113 · function

```
decltype(async_initiate<CompletionToken,PayloadSignatures...> (declval<initiate_async_receive> (),token)) asio::experimental::basic_channel::do_async_receive(detail::channel_payload<PayloadSignatures...> *,CompletionToken && token)
```

AST · строки 113–121

```
119 Возвращает async_initiate<CompletionToken, PayloadSignatures...>( initiate_async_receive(this), token)
```

<a id="sym-2076547"></a>

## asio::experimental::basic_channel::basic_channel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 148 · function

```
asio::experimental::basic_channel::basic_channel(const executor_type & ex,std::size_t max_buffer_size=0)
```

AST · строки 148–155

```
149 Инициализирует — : service_(&asio::use_service<service_type>( basic_channel::get_context(ex))), impl_(), executor_(ex)
154 Вызывает service_->construct(impl_, max_buffer_size)
```

<a id="sym-2076548"></a>

## asio::experimental::basic_channel::basic_channel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 169 · function

```
asio::experimental::basic_channel::basic_channel(ExecutionContext & context,std::size_t max_buffer_size=0,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 169–179

```
174 Инициализирует — : service_(&asio::use_service<service_type>(context)), impl_(), executor_(context.get_executor())
178 Вызывает service_->construct(impl_, max_buffer_size)
```

<a id="sym-2076549"></a>

## asio::experimental::basic_channel::basic_channel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 190 · function

```
asio::experimental::basic_channel::basic_channel(basic_channel && other)
```

AST · строки 190–195

```
191 Инициализирует — : service_(other.service_), executor_(other.executor_)
194 Вызывает service_->move_construct(impl_, other.impl_)
```

<a id="sym-2076550"></a>

## asio::experimental::basic_channel::operator =

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 209 · function

```
basic_channel & asio::experimental::basic_channel::operator =(basic_channel && other)
```

Границы Ctags · строки 209–219

```
211 Если (this != &other)
213   Вызывает service_->move_assign(impl_, *other.service_, other.impl_)
214   Вызывает executor_.~executor_type()
215   Операция — new (&executor_) executor_type(other.executor_)
216   Записывает в service_ значение other.service_
218 Возвращает *this
```

<a id="sym-2076551"></a>

## asio::experimental::basic_channel::basic_channel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 236 · function

```
asio::experimental::basic_channel::basic_channel(basic_channel<Executor1,Traits,Signatures...> && other,constraint_t<is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 236–245

```
241 Инициализирует — : service_(other.service_), executor_(other.executor_)
244 Вызывает service_->move_construct(impl_, other.impl_)
```

<a id="sym-2076552"></a>

## asio::experimental::basic_channel::operator =

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 264 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_channel &> asio::experimental::basic_channel::operator =(basic_channel<Executor1,Traits,Signatures...> && other)
```

AST · строки 264–274

```
266 Если (this != &other)
268   Вызывает service_->move_assign(impl_, *other.service_, other.impl_)
269   Вызывает executor_.~executor_type()
270   Операция — new (&executor_) executor_type(other.executor_)
271   Записывает в service_ значение other.service_
273 Возвращает *this
```

<a id="sym-2076553"></a>

## asio::experimental::basic_channel::~basic_channel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 277 · function

```
asio::experimental::basic_channel::~basic_channel()
```

Передаёт управление service_->destroy с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает service_->destroy(impl_)
```

<a id="sym-2076554"></a>

## asio::experimental::basic_channel::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 283 · function

```
const executor_type & asio::experimental::basic_channel::get_executor()
```

Границы Ctags · строки 283–286

```
285 Возвращает executor_
```

<a id="sym-2076555"></a>

## asio::experimental::basic_channel::capacity

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 289 · function

```
std::size_t asio::experimental::basic_channel::capacity()
```

Возвращает результат service_->capacity с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает service_->capacity(impl_)
```

<a id="sym-2076556"></a>

## asio::experimental::basic_channel::is_open

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 295 · function

```
bool asio::experimental::basic_channel::is_open() const
```

Возвращает результат service_->is_open с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает service_->is_open(impl_)
```

<a id="sym-2076557"></a>

## asio::experimental::basic_channel::reset

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 301 · function

```
void asio::experimental::basic_channel::reset()
```

Передаёт управление service_->reset с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает service_->reset(impl_)
```

<a id="sym-2076558"></a>

## asio::experimental::basic_channel::close

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 307 · function

```
void asio::experimental::basic_channel::close()
```

Передаёт управление service_->close с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает service_->close(impl_)
```

<a id="sym-2076559"></a>

## asio::experimental::basic_channel::cancel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 318 · function

```
void asio::experimental::basic_channel::cancel()
```

Передаёт управление service_->cancel с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает service_->cancel(impl_)
```

<a id="sym-2076560"></a>

## asio::experimental::basic_channel::ready

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 324 · function

```
bool asio::experimental::basic_channel::ready() const
```

Возвращает результат service_->ready с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает service_->ready(impl_)
```

<a id="sym-2076561"></a>

## asio::experimental::basic_channel::try_send

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 338 · prototype

```
bool asio::experimental::basic_channel::try_send(Args &&...args)
```

Комментарий исходника

```
Fails if the buffer is full and there are no waiting receive operations.

@returns @c true on success, @c false on failure.
```

<a id="sym-2076562"></a>

## asio::experimental::basic_channel::try_send_via_dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 351 · prototype

```
bool asio::experimental::basic_channel::try_send_via_dispatch(Args &&...args)
```

Комментарий исходника

```
Fails if the buffer is full and there are no waiting receive operations.

The receive operation's completion handler may be called from inside this
function.

@returns @c true on success, @c false on failure.
```

<a id="sym-2076563"></a>

## asio::experimental::basic_channel::try_send_n

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 358 · prototype

```
std::size_t asio::experimental::basic_channel::try_send_n(std::size_t count,Args &&...args)
```

Комментарий исходника

```
@returns The number of messages that were sent.
```

<a id="sym-2076564"></a>

## asio::experimental::basic_channel::try_send_n_via_dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 369 · prototype

```
std::size_t asio::experimental::basic_channel::try_send_n_via_dispatch(std::size_t count,Args &&...args)
```

Комментарий исходника

```
The receive operations' completion handlers may be called from inside this
function.

@returns The number of messages that were sent.
```

<a id="sym-2076565"></a>

## asio::experimental::basic_channel::async_send

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 379 · prototype

```
auto asio::experimental::basic_channel::async_send(Args &&...args,CompletionToken && token)
```

Реализация для этой записи пока не установлена.

<a id="sym-2076566"></a>

## asio::experimental::basic_channel::try_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 391 · function

```
bool asio::experimental::basic_channel::try_receive(Handler && handler)
```

AST · строки 391–394

```
393 Возвращает service_->try_receive(impl_, static_cast<Handler&&>(handler))
```

<a id="sym-2076567"></a>

## asio::experimental::basic_channel::async_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 404 · function

```
decltype(this->do_async_receive (static_cast<payload_type * > (0),static_cast<CompletionToken &&> (token))) asio::experimental::basic_channel::async_receive(CompletionToken && token ASIO_DEFAULT_COMPLETION_TOKEN (Executor))
```

Границы Ctags · строки 404–415

```
413 Возвращает this->do_async_receive(static_cast<payload_type*>(0), static_cast<CompletionToken&&>(token))
```

<a id="sym-2076568"></a>

## asio::experimental::basic_channel::basic_channel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 419 · prototype

```
asio::experimental::basic_channel::basic_channel(const basic_channel &)
```

Явное объявление · строки 419–419

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2076569"></a>

## asio::experimental::basic_channel::operator =

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 420 · prototype

```
basic_channel & asio::experimental::basic_channel::operator =(const basic_channel &)
```

Явное объявление · строки 420–420

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2076570"></a>

## asio::experimental::basic_channel::get_context

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 427 · function

```
execution_context & asio::experimental::basic_channel::get_context(const T & t,enable_if_t<execution::is_executor<T>::value> * =0)
```

Возвращает результат asio::query с аргументами t, execution::context. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 427–431

```
430 Возвращает asio::query(t, execution::context)
```

<a id="sym-2076571"></a>

## asio::experimental::basic_channel::get_context

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 435 · function

```
execution_context & asio::experimental::basic_channel::get_context(const T & t,enable_if_t<!execution::is_executor<T>::value> * =0)
```

Возвращает результат t.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 435–439

```
438 Возвращает t.context()
```

<a id="sym-2076572"></a>

## asio::experimental::basic_channel::initiate_async_send::initiate_async_send

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 446 · function

```
asio::experimental::basic_channel::initiate_async_send::initiate_async_send(basic_channel * self)
```

AST · строки 446–449

```
447 Инициализирует — : self_(self)
448 Пустое тело функции.
```

<a id="sym-2076573"></a>

## asio::experimental::basic_channel::initiate_async_send::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 451 · function

```
const executor_type & asio::experimental::basic_channel::initiate_async_send::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 451–454

```
453 Возвращает self_->get_executor()
```

<a id="sym-2076574"></a>

## asio::experimental::basic_channel::initiate_async_send::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 457 · function

```
void asio::experimental::basic_channel::initiate_async_send::operator ()(SendHandler && handler,payload_type && payload) const
```

AST · строки 457–464

```
460 Объявляет — asio::detail::non_const_lvalue<SendHandler> handler2(handler);
461 Вызывает self_->service_->async_send(self_->impl_, static_cast<payload_type&&>(payload), handler2.value, self_->get_executor())
```

<a id="sym-2076575"></a>

## asio::experimental::basic_channel::initiate_async_receive::initiate_async_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 475 · function

```
asio::experimental::basic_channel::initiate_async_receive::initiate_async_receive(basic_channel * self)
```

AST · строки 475–478

```
476 Инициализирует — : self_(self)
477 Пустое тело функции.
```

<a id="sym-2076576"></a>

## asio::experimental::basic_channel::initiate_async_receive::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 480 · function

```
const executor_type & asio::experimental::basic_channel::initiate_async_receive::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 480–483

```
482 Возвращает self_->get_executor()
```

<a id="sym-2076577"></a>

## asio::experimental::basic_channel::initiate_async_receive::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_channel.hpp, строка 486 · function

```
void asio::experimental::basic_channel::initiate_async_receive::operator ()(ReceiveHandler && handler) const
```

AST · строки 486–491

```
488 Объявляет — asio::detail::non_const_lvalue<ReceiveHandler> handler2(handler);
489 Вызывает self_->service_->async_receive(self_->impl_, handler2.value, self_->get_executor())
```

<a id="sym-2076578"></a>

## asio::experimental::basic_concurrent_channel::do_async_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 113 · function

```
decltype(async_initiate<CompletionToken,PayloadSignatures...> (declval<initiate_async_receive> (),token)) asio::experimental::basic_concurrent_channel::do_async_receive(detail::channel_payload<PayloadSignatures...> *,CompletionToken && token)
```

AST · строки 113–121

```
119 Возвращает async_initiate<CompletionToken, PayloadSignatures...>( initiate_async_receive(this), token)
```

<a id="sym-2076579"></a>

## asio::experimental::basic_concurrent_channel::basic_concurrent_channel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 148 · function

```
asio::experimental::basic_concurrent_channel::basic_concurrent_channel(const executor_type & ex,std::size_t max_buffer_size=0)
```

AST · строки 148–156

```
150 Инициализирует — : service_(&asio::use_service<service_type>( basic_concurrent_channel::get_context(ex))), impl_(), executor_(ex)
155 Вызывает service_->construct(impl_, max_buffer_size)
```

<a id="sym-2076580"></a>

## asio::experimental::basic_concurrent_channel::basic_concurrent_channel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 170 · function

```
asio::experimental::basic_concurrent_channel::basic_concurrent_channel(ExecutionContext & context,std::size_t max_buffer_size=0,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 170–181

```
176 Инициализирует — : service_(&asio::use_service<service_type>(context)), impl_(), executor_(context.get_executor())
180 Вызывает service_->construct(impl_, max_buffer_size)
```

<a id="sym-2076581"></a>

## asio::experimental::basic_concurrent_channel::basic_concurrent_channel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 194 · function

```
asio::experimental::basic_concurrent_channel::basic_concurrent_channel(basic_concurrent_channel && other)
```

AST · строки 194–199

```
195 Инициализирует — : service_(other.service_), executor_(other.executor_)
198 Вызывает service_->move_construct(impl_, other.impl_)
```

<a id="sym-2076582"></a>

## asio::experimental::basic_concurrent_channel::operator =

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 214 · function

```
basic_concurrent_channel & asio::experimental::basic_concurrent_channel::operator =(basic_concurrent_channel && other)
```

Границы Ctags · строки 214–224

```
216 Если (this != &other)
218   Вызывает service_->move_assign(impl_, *other.service_, other.impl_)
219   Вызывает executor_.~executor_type()
220   Операция — new (&executor_) executor_type(other.executor_)
221   Записывает в service_ значение other.service_
223 Возвращает *this
```

<a id="sym-2076583"></a>

## asio::experimental::basic_concurrent_channel::basic_concurrent_channel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 242 · function

```
asio::experimental::basic_concurrent_channel::basic_concurrent_channel(basic_concurrent_channel<Executor1,Traits,Signatures...> && other,constraint_t<is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 242–251

```
247 Инициализирует — : service_(other.service_), executor_(other.executor_)
250 Вызывает service_->move_construct(impl_, other.impl_)
```

<a id="sym-2076584"></a>

## asio::experimental::basic_concurrent_channel::operator =

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 270 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_concurrent_channel &> asio::experimental::basic_concurrent_channel::operator =(basic_concurrent_channel<Executor1,Traits,Signatures...> && other)
```

AST · строки 270–281

```
273 Если (this != &other)
275   Вызывает service_->move_assign(impl_, *other.service_, other.impl_)
276   Вызывает executor_.~executor_type()
277   Операция — new (&executor_) executor_type(other.executor_)
278   Записывает в service_ значение other.service_
280 Возвращает *this
```

<a id="sym-2076585"></a>

## asio::experimental::basic_concurrent_channel::~basic_concurrent_channel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 284 · function

```
asio::experimental::basic_concurrent_channel::~basic_concurrent_channel()
```

Передаёт управление service_->destroy с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает service_->destroy(impl_)
```

<a id="sym-2076586"></a>

## asio::experimental::basic_concurrent_channel::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 290 · function

```
const executor_type & asio::experimental::basic_concurrent_channel::get_executor()
```

Границы Ctags · строки 290–293

```
292 Возвращает executor_
```

<a id="sym-2076587"></a>

## asio::experimental::basic_concurrent_channel::capacity

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 296 · function

```
std::size_t asio::experimental::basic_concurrent_channel::capacity()
```

Возвращает результат service_->capacity с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает service_->capacity(impl_)
```

<a id="sym-2076588"></a>

## asio::experimental::basic_concurrent_channel::is_open

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 302 · function

```
bool asio::experimental::basic_concurrent_channel::is_open() const
```

Возвращает результат service_->is_open с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает service_->is_open(impl_)
```

<a id="sym-2076589"></a>

## asio::experimental::basic_concurrent_channel::reset

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 308 · function

```
void asio::experimental::basic_concurrent_channel::reset()
```

Передаёт управление service_->reset с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает service_->reset(impl_)
```

<a id="sym-2076590"></a>

## asio::experimental::basic_concurrent_channel::close

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 314 · function

```
void asio::experimental::basic_concurrent_channel::close()
```

Передаёт управление service_->close с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает service_->close(impl_)
```

<a id="sym-2076591"></a>

## asio::experimental::basic_concurrent_channel::cancel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 325 · function

```
void asio::experimental::basic_concurrent_channel::cancel()
```

Передаёт управление service_->cancel с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает service_->cancel(impl_)
```

<a id="sym-2076592"></a>

## asio::experimental::basic_concurrent_channel::ready

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 331 · function

```
bool asio::experimental::basic_concurrent_channel::ready() const
```

Возвращает результат service_->ready с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает service_->ready(impl_)
```

<a id="sym-2076593"></a>

## asio::experimental::basic_concurrent_channel::try_send

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 345 · prototype

```
bool asio::experimental::basic_concurrent_channel::try_send(Args &&...args)
```

Комментарий исходника

```
Fails if the buffer is full and there are no waiting receive operations.

@returns @c true on success, @c false on failure.
```

<a id="sym-2076594"></a>

## asio::experimental::basic_concurrent_channel::try_send_via_dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 358 · prototype

```
bool asio::experimental::basic_concurrent_channel::try_send_via_dispatch(Args &&...args)
```

Комментарий исходника

```
Fails if the buffer is full and there are no waiting receive operations.

The receive operation's completion handler may be called from inside this
function.

@returns @c true on success, @c false on failure.
```

<a id="sym-2076595"></a>

## asio::experimental::basic_concurrent_channel::try_send_n

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 365 · prototype

```
std::size_t asio::experimental::basic_concurrent_channel::try_send_n(std::size_t count,Args &&...args)
```

Комментарий исходника

```
@returns The number of messages that were sent.
```

<a id="sym-2076596"></a>

## asio::experimental::basic_concurrent_channel::try_send_n_via_dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 376 · prototype

```
std::size_t asio::experimental::basic_concurrent_channel::try_send_n_via_dispatch(std::size_t count,Args &&...args)
```

Комментарий исходника

```
The receive operations' completion handlers may be called from inside this
function.

@returns The number of messages that were sent.
```

<a id="sym-2076597"></a>

## asio::experimental::basic_concurrent_channel::async_send

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 382 · prototype

```
auto asio::experimental::basic_concurrent_channel::async_send(Args &&...args,CompletionToken && token)
```

Реализация для этой записи пока не установлена.

<a id="sym-2076598"></a>

## asio::experimental::basic_concurrent_channel::try_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 394 · function

```
bool asio::experimental::basic_concurrent_channel::try_receive(Handler && handler)
```

AST · строки 394–397

```
396 Возвращает service_->try_receive(impl_, static_cast<Handler&&>(handler))
```

<a id="sym-2076599"></a>

## asio::experimental::basic_concurrent_channel::async_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 402 · function

```
decltype(this->do_async_receive (static_cast<payload_type * > (0),static_cast<CompletionToken &&> (token))) asio::experimental::basic_concurrent_channel::async_receive(CompletionToken && token ASIO_DEFAULT_COMPLETION_TOKEN (Executor))
```

Границы Ctags · строки 402–413

```
411 Возвращает this->do_async_receive(static_cast<payload_type*>(0), static_cast<CompletionToken&&>(token))
```

<a id="sym-2076600"></a>

## asio::experimental::basic_concurrent_channel::basic_concurrent_channel

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 417 · prototype

```
asio::experimental::basic_concurrent_channel::basic_concurrent_channel(const basic_concurrent_channel &)
```

Явное объявление · строки 417–417

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2076601"></a>

## asio::experimental::basic_concurrent_channel::operator =

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 419 · prototype

```
basic_concurrent_channel & asio::experimental::basic_concurrent_channel::operator =(const basic_concurrent_channel &)
```

Явное объявление · строки 419–419

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2076602"></a>

## asio::experimental::basic_concurrent_channel::get_context

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 427 · function

```
execution_context & asio::experimental::basic_concurrent_channel::get_context(const T & t,enable_if_t<execution::is_executor<T>::value> * =0)
```

Возвращает результат asio::query с аргументами t, execution::context. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 427–431

```
430 Возвращает asio::query(t, execution::context)
```

<a id="sym-2076603"></a>

## asio::experimental::basic_concurrent_channel::get_context

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 435 · function

```
execution_context & asio::experimental::basic_concurrent_channel::get_context(const T & t,enable_if_t<!execution::is_executor<T>::value> * =0)
```

Возвращает результат t.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 435–439

```
438 Возвращает t.context()
```

<a id="sym-2076604"></a>

## asio::experimental::basic_concurrent_channel::initiate_async_send::initiate_async_send

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 446 · function

```
asio::experimental::basic_concurrent_channel::initiate_async_send::initiate_async_send(basic_concurrent_channel * self)
```

AST · строки 446–449

```
447 Инициализирует — : self_(self)
448 Пустое тело функции.
```

<a id="sym-2076605"></a>

## asio::experimental::basic_concurrent_channel::initiate_async_send::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 451 · function

```
const executor_type & asio::experimental::basic_concurrent_channel::initiate_async_send::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 451–454

```
453 Возвращает self_->get_executor()
```

<a id="sym-2076606"></a>

## asio::experimental::basic_concurrent_channel::initiate_async_send::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 457 · function

```
void asio::experimental::basic_concurrent_channel::initiate_async_send::operator ()(SendHandler && handler,payload_type && payload) const
```

AST · строки 457–464

```
460 Объявляет — asio::detail::non_const_lvalue<SendHandler> handler2(handler);
461 Вызывает self_->service_->async_send(self_->impl_, static_cast<payload_type&&>(payload), handler2.value, self_->get_executor())
```

<a id="sym-2076607"></a>

## asio::experimental::basic_concurrent_channel::initiate_async_receive::initiate_async_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 475 · function

```
asio::experimental::basic_concurrent_channel::initiate_async_receive::initiate_async_receive(basic_concurrent_channel * self)
```

AST · строки 475–478

```
476 Инициализирует — : self_(self)
477 Пустое тело функции.
```

<a id="sym-2076608"></a>

## asio::experimental::basic_concurrent_channel::initiate_async_receive::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 480 · function

```
const executor_type & asio::experimental::basic_concurrent_channel::initiate_async_receive::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 480–483

```
482 Возвращает self_->get_executor()
```

<a id="sym-2076609"></a>

## asio::experimental::basic_concurrent_channel::initiate_async_receive::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/basic_concurrent_channel.hpp, строка 486 · function

```
void asio::experimental::basic_concurrent_channel::initiate_async_receive::operator ()(ReceiveHandler && handler) const
```

AST · строки 486–491

```
488 Объявляет — asio::detail::non_const_lvalue<ReceiveHandler> handler2(handler);
489 Вызывает self_->service_->async_receive(self_->impl_, handler2.value, self_->get_executor())
```

<a id="sym-2076610"></a>

## asio::experimental::wait_for_all::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/cancellation_condition.hpp, строка 34 · function

```
cancellation_type_t asio::experimental::wait_for_all::operator ()(Args &&...) const
```

AST · строки 34–37

```
36 Возвращает cancellation_type::none
```

<a id="sym-2076611"></a>

## asio::experimental::wait_for_one::wait_for_one

Source/ThirdParty/asio/1.30.2/asio/experimental/cancellation_condition.hpp, строка 44 · function

```
asio::experimental::wait_for_one::wait_for_one(cancellation_type_t cancel_type=cancellation_type::all)
```

AST · строки 44–48

```
46 Инициализирует — : cancel_type_(cancel_type)
47 Пустое тело функции.
```

<a id="sym-2076612"></a>

## asio::experimental::wait_for_one::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/cancellation_condition.hpp, строка 51 · function

```
cancellation_type_t asio::experimental::wait_for_one::operator ()(Args &&...) const
```

AST · строки 51–54

```
53 Возвращает cancel_type_
```

<a id="sym-2076613"></a>

## asio::experimental::wait_for_one_success::wait_for_one_success

Source/ThirdParty/asio/1.30.2/asio/experimental/cancellation_condition.hpp, строка 68 · function

```
asio::experimental::wait_for_one_success::wait_for_one_success(cancellation_type_t cancel_type=cancellation_type::all)
```

AST · строки 68–72

```
70 Инициализирует — : cancel_type_(cancel_type)
71 Пустое тело функции.
```

<a id="sym-2076614"></a>

## asio::experimental::wait_for_one_success::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/cancellation_condition.hpp, строка 75 · function

```
cancellation_type_t asio::experimental::wait_for_one_success::operator ()() const
```

AST · строки 75–78

```
77 Возвращает cancel_type_
```

<a id="sym-2076615"></a>

## asio::experimental::wait_for_one_success::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/cancellation_condition.hpp, строка 85 · function

```
asio::experimental::wait_for_one_success::operator ()(const E &,Args &&...) const
```

AST · строки 85–88

```
87 Возвращает cancel_type_
```

<a id="sym-2076616"></a>

## asio::experimental::wait_for_one_success::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/cancellation_condition.hpp, строка 95 · function

```
asio::experimental::wait_for_one_success::operator ()(const E & e,Args &&...) const
```

AST · строки 95–98

```
97 Возвращает !!e ? cancellation_type::none : cancel_type_
```

<a id="sym-2076617"></a>

## asio::experimental::wait_for_one_error::wait_for_one_error

Source/ThirdParty/asio/1.30.2/asio/experimental/cancellation_condition.hpp, строка 112 · function

```
asio::experimental::wait_for_one_error::wait_for_one_error(cancellation_type_t cancel_type=cancellation_type::all)
```

AST · строки 112–116

```
114 Инициализирует — : cancel_type_(cancel_type)
115 Пустое тело функции.
```

<a id="sym-2076618"></a>

## asio::experimental::wait_for_one_error::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/cancellation_condition.hpp, строка 118 · function

```
cancellation_type_t asio::experimental::wait_for_one_error::operator ()() const
```

AST · строки 118–121

```
120 Возвращает cancellation_type::none
```

<a id="sym-2076619"></a>

## asio::experimental::wait_for_one_error::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/cancellation_condition.hpp, строка 128 · function

```
asio::experimental::wait_for_one_error::operator ()(const E &,Args &&...) const
```

AST · строки 128–131

```
130 Возвращает cancellation_type::none
```

<a id="sym-2076620"></a>

## asio::experimental::wait_for_one_error::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/cancellation_condition.hpp, строка 138 · function

```
asio::experimental::wait_for_one_error::operator ()(const E & e,Args &&...) const
```

AST · строки 138–141

```
140 Возвращает !!e ? cancel_type_ : cancellation_type::none
```

<a id="sym-2076621"></a>

## asio::experimental::error::get_channel_category

Source/ThirdParty/asio/1.30.2/asio/experimental/channel_error.hpp, строка 37 · prototype

```
ASIO_DECL const asio::error_category & asio::experimental::error::get_channel_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-2076622"></a>

## asio::experimental::error::make_error_code

Source/ThirdParty/asio/1.30.2/asio/experimental/channel_error.hpp, строка 66 · function

```
asio::error_code asio::experimental::error::make_error_code(channel_errors e)
```

AST · строки 66–70

```
68 Возвращает asio::error_code( static_cast<int>(e), get_channel_category())
```

<a id="sym-2076623"></a>

## asio::experimental::channel_traits::invoke_receive_cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/channel_traits.hpp, строка 61 · prototype

```
void asio::experimental::channel_traits::invoke_receive_cancelled(F f)
```

Комментарий исходника

```
Invoke the specified handler with a cancellation notification.
```

<a id="sym-2076624"></a>

## asio::experimental::channel_traits::invoke_receive_closed

Source/ThirdParty/asio/1.30.2/asio/experimental/channel_traits.hpp, строка 68 · prototype

```
void asio::experimental::channel_traits::invoke_receive_closed(F f)
```

Комментарий исходника

```
Invoke the specified handler with a closed notification.
```

<a id="sym-2076625"></a>

## asio::experimental::co_composed

Source/ThirdParty/asio/1.30.2/asio/experimental/co_composed.hpp, строка 135 · prototype

```
auto asio::experimental::co_composed(Implementation && implementation,IoObjectsOrExecutors &&...io_objects_or_executors)
```

[Разбор связанной реализации](symbols-2077.md#sym-2076945)

<a id="sym-2076626"></a>

## asio::experimental::detail::coro_spawn_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/co_spawn.hpp, строка 38 · function

```
void asio::experimental::detail::coro_spawn_op::operator ()(auto & self)
```

AST · строки 38–42

```
40 Объявляет — auto op = c.async_resume(deferred);
41 Вызывает std::move(op)((prepend)(std::move(self), 0))
```

<a id="sym-2076627"></a>

## asio::experimental::detail::coro_spawn_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/co_spawn.hpp, строка 44 · function

```
void asio::experimental::detail::coro_spawn_op::operator ()(auto & self,int,auto...res)
```

AST · строки 44–47

```
46 Вызывает self.complete(std::move(res)...)
```

<a id="sym-2076628"></a>

## asio::experimental::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/experimental/co_spawn.hpp, строка 64 · function

```
asio::experimental::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr,T))
```

Границы Ctags · строки 64–72

```
68 Объявляет — auto exec = c.get_executor();
69 Возвращает async_compose<CompletionToken, void(std::exception_ptr, T)>( detail::coro_spawn_op<void, T, Executor>{std::move(c)}, token, exec)
```

<a id="sym-2076629"></a>

## asio::experimental::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/experimental/co_spawn.hpp, строка 86 · function

```
asio::experimental::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr,T))
```

Границы Ctags · строки 86–94

```
90 Объявляет — auto exec = c.get_executor();
91 Возвращает async_compose<CompletionToken, void(std::exception_ptr, T)>( detail::coro_spawn_op<void(), T, Executor>{std::move(c)}, token, exec)
```

<a id="sym-2076630"></a>

## asio::experimental::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/experimental/co_spawn.hpp, строка 108 · function

```
asio::experimental::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (T))
```

Границы Ctags · строки 108–115

```
111 Объявляет — auto exec = c.get_executor();
112 Возвращает async_compose<CompletionToken, void(T)>( detail::coro_spawn_op<void() noexcept, T, Executor>{std::move(c)}, token, exec)
```

<a id="sym-2076631"></a>

## asio::experimental::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/experimental/co_spawn.hpp, строка 129 · function

```
asio::experimental::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr))
```

Границы Ctags · строки 129–137

```
133 Объявляет — auto exec = c.get_executor();
134 Возвращает async_compose<CompletionToken, void(std::exception_ptr)>( detail::coro_spawn_op<void, void, Executor>{std::move(c)}, token, exec)
```

<a id="sym-2076632"></a>

## asio::experimental::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/experimental/co_spawn.hpp, строка 151 · function

```
asio::experimental::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr))
```

Границы Ctags · строки 151–159

```
155 Объявляет — auto exec = c.get_executor();
156 Возвращает async_compose<CompletionToken, void(std::exception_ptr)>( detail::coro_spawn_op<void(), void, Executor>{std::move(c)}, token, exec)
```

<a id="sym-2076633"></a>

## asio::experimental::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/experimental/co_spawn.hpp, строка 173 · function

```
asio::experimental::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void ())
```

Границы Ctags · строки 173–180

```
176 Объявляет — auto exec = c.get_executor();
177 Возвращает async_compose<CompletionToken, void()>( detail::coro_spawn_op<void() noexcept, void, Executor>{std::move(c)}, token, exec)
```

<a id="sym-2076634"></a>

## asio::experimental::coro::coro

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 103 · prototype

```
asio::experimental::coro::coro()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2076635"></a>

## asio::experimental::coro::coro

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 106 · function

```
asio::experimental::coro::coro(coro && lhs)
```

AST · строки 106–109

```
107 Инициализирует — : coro_(std::exchange(lhs.coro_, nullptr))
108 Пустое тело функции.
```

<a id="sym-2076636"></a>

## asio::experimental::coro::coro

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 111 · prototype

```
asio::experimental::coro::coro(const coro &)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2076637"></a>

## asio::experimental::coro::operator =

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 114 · function

```
coro & asio::experimental::coro::operator =(coro && lhs)
```

Границы Ctags · строки 114–118

```
116 Вызывает std::swap(coro_, lhs.coro_)
117 Возвращает *this
```

<a id="sym-2076638"></a>

## asio::experimental::coro::operator =

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 120 · prototype

```
coro & asio::experimental::coro::operator =(const coro &)
```

Явное объявление · строки 120–120

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2076639"></a>

## asio::experimental::coro::~coro

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 128 · function

```
asio::experimental::coro::~coro()
```

AST · строки 128–161

```
130 Если (coro_ != nullptr)
132   Операция — struct destroyer { detail::coroutine_handle<promise_type> handle; destroyer(const detail::coroutine_handle<promise_type>& handle) : handle(handle) { } destroyer(destroyer&& lhs) : handle(std::exchange(lhs.handle, nullptr)) { } destroyer(const destroyer&) = delete; void operator()() {} ~destroyer() { if (handle) handle.destroy(); } }
156   Объявляет — auto handle = detail::coroutine_handle<promise_type>::from_promise(*coro_);
158   Если (handle)
159     Вызывает asio::dispatch(coro_->get_executor(), destroyer{handle})
```

<a id="sym-2076640"></a>

## asio::experimental::coro::~coro::destroyer::destroyer

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 136 · function

```
asio::experimental::coro::~coro::destroyer::destroyer(const detail::coroutine_handle<promise_type> & handle)
```

AST · строки 136–138

```
137 Инициализирует — : handle(handle)
138 Пустое тело функции.
```

<a id="sym-2076641"></a>

## asio::experimental::coro::~coro::destroyer::destroyer

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 140 · function

```
asio::experimental::coro::~coro::destroyer::destroyer(destroyer && lhs)
```

AST · строки 140–143

```
141 Инициализирует — : handle(std::exchange(lhs.handle, nullptr))
142 Пустое тело функции.
```

<a id="sym-2076642"></a>

## asio::experimental::coro::~coro::destroyer::destroyer

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 145 · prototype

```
asio::experimental::coro::~coro::destroyer::destroyer(const destroyer &)
```

Явное объявление · строки 145–145

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2076643"></a>

## asio::experimental::coro::~coro::destroyer::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 147 · function

```
void asio::experimental::coro::~coro::destroyer::operator ()()
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-2076644"></a>

## asio::experimental::coro::~coro::destroyer::~destroyer

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 149 · function

```
asio::experimental::coro::~coro::destroyer::~destroyer()
```

AST · строки 149–153

```
151 Если (handle)
152   Вызывает handle.destroy()
```

<a id="sym-2076645"></a>

## asio::experimental::coro::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 164 · function

```
executor_type asio::experimental::coro::get_executor() const
```

AST · строки 164–173

```
166 Если (coro_)
167   Возвращает coro_->get_executor()
169 Если (std::is_default_constructible_v<Executor>)
170   Возвращает Executor{}
171 Иначе
172   Выбрасывает исключение — throw std::logic_error("Coroutine has no executor");
```

<a id="sym-2076646"></a>

## asio::experimental::coro::get_allocator

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 176 · function

```
allocator_type asio::experimental::coro::get_allocator() const
```

AST · строки 176–186

```
178 Если (coro_)
179   Возвращает coro_->get_allocator()
181 Если (std::is_default_constructible_v<Allocator>)
182   Возвращает Allocator{}
183 Иначе
184   Выбрасывает исключение — throw std::logic_error( "Coroutine has no available allocator without a constructed promise");
```

<a id="sym-2076647"></a>

## asio::experimental::coro::async_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 200 · function

```
requires std::is_void_v<input_type> auto asio::experimental::coro::async_resume(CompletionToken && token)
```

AST · строки 200–205

```
202 Возвращает async_initiate<CompletionToken, typename traits::completion_handler>( initiate_async_resume(this), token)
```

<a id="sym-2076648"></a>

## asio::experimental::coro::async_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 217 · function

```
auto asio::experimental::coro::async_resume(T && ip,CompletionToken && token)
```

AST · строки 217–222

```
219 Возвращает async_initiate<CompletionToken, typename traits::completion_handler>( initiate_async_resume(this), token, std::forward<T>(ip))
```

<a id="sym-2076649"></a>

## asio::experimental::coro::operator co_await

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 225 · function

```
auto asio::experimental::coro::operator co_await()
```

AST · строки 225–228

```
227 Возвращает awaitable_t{*this}
```

<a id="sym-2076650"></a>

## asio::experimental::coro::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 244 · function

```
auto asio::experimental::coro::operator ()(T && ip)
```

AST · строки 244–248

```
246 Возвращает detail::coro_with_arg<std::decay_t<T>, coro>{ std::forward<T>(ip), *this}
```

<a id="sym-2076651"></a>

## asio::experimental::coro::is_open

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 251 · function

```
bool asio::experimental::coro::is_open() const
```

AST · строки 251–261

```
253 Если (coro_)
255   Объявляет — auto handle = detail::coroutine_handle<promise_type>::from_promise(*coro_);
257   Возвращает handle && !handle.done()
259 Иначе
260   Возвращает false
```

<a id="sym-2076652"></a>

## asio::experimental::coro::operator bool

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 264 · function

```
asio::experimental::coro::operator bool() const
```

Возвращает результат is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 264–264

```
264 Возвращает is_open()
```

<a id="sym-2076653"></a>

## asio::experimental::coro::coro

Source/ThirdParty/asio/1.30.2/asio/experimental/coro.hpp, строка 271 · function

```
asio::experimental::coro::coro(promise_type * const cr)
```

AST · строки 271–271

```
271 Инициализирует — : coro_(cr)
271 Пустое тело функции.
```

<a id="sym-2076654"></a>

## asio::experimental::detail::channel_handler::channel_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_handler.hpp, строка 32 · function

```
asio::experimental::detail::channel_handler::channel_handler(Payload && p,Handler & h)
```

AST · строки 32–36

```
33 Инициализирует — : payload_(static_cast<Payload&&>(p)), handler_(static_cast<Handler&&>(h))
35 Пустое тело функции.
```

<a id="sym-2076655"></a>

## asio::experimental::detail::channel_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_handler.hpp, строка 38 · function

```
void asio::experimental::detail::channel_handler::operator ()()
```

Передаёт управление payload_.receive с аргументами handler_. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает payload_.receive(handler_)
```

<a id="sym-2076656"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_handler.hpp, строка 58 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const experimental::detail::channel_handler<Payload,Handler> & h)
```

AST · строки 58–62

```
61 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2076657"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_handler.hpp, строка 64 · function

```
auto asio::associator::get(const experimental::detail::channel_handler<Payload,Handler> & h,const DefaultCandidate & c)
```

AST · строки 64–70

```
69 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2076658"></a>

## asio::experimental::detail::channel_message::channel_message

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_message.hpp, строка 36 · function

```
asio::experimental::detail::channel_message::channel_message(int)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-2076659"></a>

## asio::experimental::detail::channel_message::receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_message.hpp, строка 41 · function

```
void asio::experimental::detail::channel_message::receive(Handler & handler)
```

AST · строки 41–44

```
43 Вызывает static_cast<Handler&&>(handler)()
```

<a id="sym-2076660"></a>

## asio::experimental::detail::channel_message::channel_message

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_message.hpp, строка 52 · function

```
asio::experimental::detail::channel_message::channel_message(int,T0 && t0)
```

AST · строки 52–55

```
53 Инициализирует — : arg0_(static_cast<T0&&>(t0))
54 Пустое тело функции.
```

<a id="sym-2076661"></a>

## asio::experimental::detail::channel_message::receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_message.hpp, строка 58 · function

```
void asio::experimental::detail::channel_message::receive(Handler & handler)
```

AST · строки 58–62

```
60 Вызывает static_cast<Handler&&>(handler)( static_cast<arg0_type&&>(arg0_))
```

<a id="sym-2076662"></a>

## asio::experimental::detail::channel_message::channel_message

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_message.hpp, строка 74 · function

```
asio::experimental::detail::channel_message::channel_message(int,T0 && t0,T1 && t1)
```

AST · строки 74–78

```
75 Инициализирует — : arg0_(static_cast<T0&&>(t0)), arg1_(static_cast<T1&&>(t1))
77 Пустое тело функции.
```

<a id="sym-2076663"></a>

## asio::experimental::detail::channel_message::receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_message.hpp, строка 81 · function

```
void asio::experimental::detail::channel_message::receive(Handler & handler)
```

AST · строки 81–86

```
83 Вызывает static_cast<Handler&&>(handler)( static_cast<arg0_type&&>(arg0_), static_cast<arg1_type&&>(arg1_))
```

<a id="sym-2076664"></a>

## asio::experimental::detail::channel_message::channel_message

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_message.hpp, строка 100 · function

```
asio::experimental::detail::channel_message::channel_message(int,T &&...t)
```

AST · строки 100–103

```
101 Инициализирует — : args_(static_cast<T&&>(t)...)
102 Пустое тело функции.
```

<a id="sym-2076665"></a>

## asio::experimental::detail::channel_message::receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_message.hpp, строка 106 · function

```
void asio::experimental::detail::channel_message::receive(Handler & h)
```

AST · строки 106–109

```
108 Вызывает this->do_receive(h, asio::detail::index_sequence_for<Args...>())
```

<a id="sym-2076666"></a>

## asio::experimental::detail::channel_message::do_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_message.hpp, строка 113 · function

```
void asio::experimental::detail::channel_message::do_receive(Handler & h,asio::detail::index_sequence<I...>)
```

AST · строки 113–117

```
115 Вызывает static_cast<Handler&&>(h)( std::get<I>(static_cast<args_type&&>(args_))...)
```

<a id="sym-2076667"></a>

## asio::experimental::detail::ASIO_INHERIT_TRACKED_HANDLER::destroy

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 48 · function

```
void asio::experimental::detail::ASIO_INHERIT_TRACKED_HANDLER::destroy()
```

Передаёт управление func_ с аргументами this, destroy_op, 0. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает func_(this, destroy_op, 0)
```

<a id="sym-2076668"></a>

## asio::experimental::detail::ASIO_INHERIT_TRACKED_HANDLER::channel_operation

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 66 · function

```
asio::experimental::detail::ASIO_INHERIT_TRACKED_HANDLER::channel_operation(func_type func)
```

AST · строки 66–71

```
67 Инициализирует — : next_(0), func_(func), cancellation_key_(0)
70 Пустое тело функции.
```

<a id="sym-2076669"></a>

## asio::experimental::detail::ASIO_INHERIT_TRACKED_HANDLER::~channel_operation

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 74 · function

```
asio::experimental::detail::ASIO_INHERIT_TRACKED_HANDLER::~channel_operation()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-2076670"></a>

## asio::experimental::detail::channel_operation::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 97 · function

```
asio::experimental::detail::channel_operation::handler_work_base::handler_work_base(int,const Executor & ex)
```

AST · строки 97–100

```
98 Инициализирует — : executor_(asio::prefer(ex, execution::outstanding_work.tracked))
99 Пустое тело функции.
```

<a id="sym-2076671"></a>

## asio::experimental::detail::channel_operation::handler_work_base::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 102 · function

```
const executor_type & asio::experimental::detail::channel_operation::handler_work_base::get_executor() const
```

Границы Ctags · строки 102–105

```
104 Возвращает executor_
```

<a id="sym-2076672"></a>

## asio::experimental::detail::channel_operation::handler_work_base::post

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 108 · function

```
void asio::experimental::detail::channel_operation::handler_work_base::post(const IoExecutor & io_exec,Function & function,Handler &)
```

AST · строки 108–112

```
110 Вызывает (asio::detail::initiate_post_with_executor<IoExecutor>(io_exec))( static_cast<Function&&>(function))
```

<a id="sym-2076673"></a>

## asio::experimental::detail::channel_operation::handler_work_base::dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 115 · function

```
void asio::experimental::detail::channel_operation::handler_work_base::dispatch(Function & function,Handler & handler)
```

AST · строки 115–123

```
117 Объявляет — associated_allocator_t<Handler> allocator = (get_associated_allocator)(handler);
120 Вызывает asio::prefer(executor_, execution::allocator(allocator) ).execute(static_cast<Function&&>(function))
```

<a id="sym-2076674"></a>

## asio::experimental::detail::channel_operation::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 146 · function

```
asio::experimental::detail::channel_operation::handler_work_base::handler_work_base(int,const Executor & ex)
```

AST · строки 146–149

```
147 Инициализирует — : executor_(asio::prefer(ex, execution::outstanding_work.tracked))
148 Пустое тело функции.
```

<a id="sym-2076675"></a>

## asio::experimental::detail::channel_operation::handler_work_base::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 151 · function

```
const executor_type & asio::experimental::detail::channel_operation::handler_work_base::get_executor() const
```

Границы Ctags · строки 151–154

```
153 Возвращает executor_
```

<a id="sym-2076676"></a>

## asio::experimental::detail::channel_operation::handler_work_base::post

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 157 · function

```
void asio::experimental::detail::channel_operation::handler_work_base::post(const IoExecutor &,Function & function,Handler & handler)
```

AST · строки 157–166

```
159 Объявляет — associated_allocator_t<Handler> allocator = (get_associated_allocator)(handler);
162 Вызывает asio::prefer( asio::require(executor_, execution::blocking.never), execution::allocator(allocator) ).execute(static_cast<Function&&>(function))
```

<a id="sym-2076677"></a>

## asio::experimental::detail::channel_operation::handler_work_base::dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 169 · function

```
void asio::experimental::detail::channel_operation::handler_work_base::dispatch(Function & function,Handler & handler)
```

AST · строки 169–177

```
171 Объявляет — associated_allocator_t<Handler> allocator = (get_associated_allocator)(handler);
174 Вызывает asio::prefer(executor_, execution::allocator(allocator) ).execute(static_cast<Function&&>(function))
```

<a id="sym-2076678"></a>

## asio::experimental::detail::channel_operation::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 195 · function

```
asio::experimental::detail::channel_operation::handler_work_base::handler_work_base(int,const Executor & ex)
```

AST · строки 195–198

```
196 Инициализирует — : work_(ex)
197 Пустое тело функции.
```

<a id="sym-2076679"></a>

## asio::experimental::detail::channel_operation::handler_work_base::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 200 · function

```
executor_type asio::experimental::detail::channel_operation::handler_work_base::get_executor() const
```

Возвращает результат work_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает work_.get_executor()
```

<a id="sym-2076680"></a>

## asio::experimental::detail::channel_operation::handler_work_base::post

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 206 · function

```
void asio::experimental::detail::channel_operation::handler_work_base::post(const IoExecutor &,Function & function,Handler & handler)
```

AST · строки 206–213

```
208 Объявляет — associated_allocator_t<Handler> allocator = (get_associated_allocator)(handler);
211 Вызывает work_.get_executor().post( static_cast<Function&&>(function), allocator)
```

<a id="sym-2076681"></a>

## asio::experimental::detail::channel_operation::handler_work_base::dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 216 · function

```
void asio::experimental::detail::channel_operation::handler_work_base::dispatch(Function & function,Handler & handler)
```

AST · строки 216–223

```
218 Объявляет — associated_allocator_t<Handler> allocator = (get_associated_allocator)(handler);
221 Вызывает work_.get_executor().dispatch( static_cast<Function&&>(function), allocator)
```

<a id="sym-2076682"></a>

## asio::experimental::detail::channel_operation::handler_work::handler_work

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 244 · function

```
asio::experimental::detail::channel_operation::handler_work::handler_work(Handler & handler,const IoExecutor & io_ex)
```

AST · строки 244–248

```
245 Инициализирует — : base1_type(0, io_ex), base2_type(0, (get_associated_executor)(handler, io_ex))
247 Пустое тело функции.
```

<a id="sym-2076683"></a>

## asio::experimental::detail::channel_operation::handler_work::post

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 251 · function

```
void asio::experimental::detail::channel_operation::handler_work::post(Function & function,Handler & handler)
```

AST · строки 251–254

```
253 Вызывает base2_type::post(base1_type::get_executor(), function, handler)
```

<a id="sym-2076684"></a>

## asio::experimental::detail::channel_operation::handler_work::dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 257 · function

```
void asio::experimental::detail::channel_operation::handler_work::dispatch(Function & function,Handler & handler)
```

Передаёт управление base2_type::dispatch с аргументами function, handler. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает base2_type::dispatch(function, handler)
```

<a id="sym-2076685"></a>

## asio::experimental::detail::channel_operation::handler_work::immediate

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 263 · function

```
void asio::experimental::detail::channel_operation::handler_work::immediate(Function & function,Handler & handler,...)
```

AST · строки 263–273

```
265 Операция — typedef associated_immediate_executor_t<Handler, typename base1_type::executor_type> immediate_ex_type;
268 Объявляет — immediate_ex_type immediate_ex = (get_associated_immediate_executor)( handler, base1_type::get_executor());
271 Вызывает (asio::detail::initiate_dispatch_with_executor<immediate_ex_type>( immediate_ex))(static_cast<Function&&>(function))
```

<a id="sym-2076686"></a>

## asio::experimental::detail::channel_operation::handler_work::immediate

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 276 · function

```
void asio::experimental::detail::channel_operation::handler_work::immediate(Function & function,Handler &,enable_if_t<is_same<typename associated_immediate_executor<conditional_t<false,Function,Handler>,typename base1_type::executor_type>::asio_associated_immediate_executor_is_unspecialised,void>::value> *)
```

AST · строки 276–291

```
287 Вызывает (asio::detail::initiate_post_with_executor< typename base1_type::executor_type>( base1_type::get_executor()))( static_cast<Function&&>(function))
```

<a id="sym-2076687"></a>

## asio::experimental::detail::channel_operation::handler_work::handler_work

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 309 · function

```
asio::experimental::detail::channel_operation::handler_work::handler_work(Handler &,const IoExecutor & io_ex)
```

AST · строки 309–312

```
310 Инициализирует — : base1_type(0, io_ex)
311 Пустое тело функции.
```

<a id="sym-2076688"></a>

## asio::experimental::detail::channel_operation::handler_work::post

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 315 · function

```
void asio::experimental::detail::channel_operation::handler_work::post(Function & function,Handler & handler)
```

AST · строки 315–318

```
317 Вызывает base1_type::post(base1_type::get_executor(), function, handler)
```

<a id="sym-2076689"></a>

## asio::experimental::detail::channel_operation::handler_work::dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 321 · function

```
void asio::experimental::detail::channel_operation::handler_work::dispatch(Function & function,Handler & handler)
```

Передаёт управление base1_type::dispatch с аргументами function, handler. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает base1_type::dispatch(function, handler)
```

<a id="sym-2076690"></a>

## asio::experimental::detail::channel_operation::handler_work::immediate

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 327 · function

```
void asio::experimental::detail::channel_operation::handler_work::immediate(Function & function,Handler & handler,...)
```

AST · строки 327–337

```
329 Операция — typedef associated_immediate_executor_t<Handler, typename base1_type::executor_type> immediate_ex_type;
332 Объявляет — immediate_ex_type immediate_ex = (get_associated_immediate_executor)( handler, base1_type::get_executor());
335 Вызывает (asio::detail::initiate_dispatch_with_executor<immediate_ex_type>( immediate_ex))(static_cast<Function&&>(function))
```

<a id="sym-2076691"></a>

## asio::experimental::detail::channel_operation::handler_work::immediate

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_operation.hpp, строка 340 · function

```
void asio::experimental::detail::channel_operation::handler_work::immediate(Function & function,Handler & handler,enable_if_t<is_same<typename associated_immediate_executor<conditional_t<false,Function,Handler>,typename base1_type::executor_type>::asio_associated_immediate_executor_is_unspecialised,void>::value> *)
```

AST · строки 340–352

```
351 Вызывает base1_type::post(base1_type::get_executor(), function, handler)
```

<a id="sym-2076692"></a>

## asio::experimental::detail::channel_payload::channel_payload

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 42 · function

```
asio::experimental::detail::channel_payload::channel_payload(channel_message<R ()>)
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-2076693"></a>

## asio::experimental::detail::channel_payload::receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 47 · function

```
void asio::experimental::detail::channel_payload::receive(Handler & handler)
```

AST · строки 47–50

```
49 Вызывает static_cast<Handler&&>(handler)()
```

<a id="sym-2076694"></a>

## asio::experimental::detail::channel_payload::channel_payload

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 57 · function

```
asio::experimental::detail::channel_payload::channel_payload(channel_message<Signature> && m)
```

AST · строки 57–60

```
58 Инициализирует — : message_(static_cast<channel_message<Signature>&&>(m))
59 Пустое тело функции.
```

<a id="sym-2076695"></a>

## asio::experimental::detail::channel_payload::receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 63 · function

```
void asio::experimental::detail::channel_payload::receive(Handler & handler)
```

Передаёт управление message_.receive с аргументами handler. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает message_.receive(handler)
```

<a id="sym-2076696"></a>

## asio::experimental::detail::channel_payload::channel_payload

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 79 · function

```
asio::experimental::detail::channel_payload::channel_payload(channel_message<Signature> && m)
```

AST · строки 79–82

```
80 Инициализирует — : message_(static_cast<channel_message<Signature>&&>(m))
81 Пустое тело функции.
```

<a id="sym-2076697"></a>

## asio::experimental::detail::channel_payload::receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 85 · function

```
void asio::experimental::detail::channel_payload::receive(Handler & handler)
```

AST · строки 85–92

```
87 Вызывает std::visit( [&](auto& message) { message.receive(handler); }, message_)
```

<a id="sym-2076698"></a>

## asio::experimental::detail::channel_payload::receive::__anon3119fedd0102

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 89 · function

```
asio::experimental::detail::channel_payload::receive::__anon3119fedd0102(auto& message)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [&]
90 Вызывает message.receive(handler)
```

<a id="sym-2076699"></a>

## asio::experimental::detail::channel_payload::channel_payload

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 107 · function

```
asio::experimental::detail::channel_payload::channel_payload(void_message_type &&)
```

AST · строки 107–111

```
108 Инициализирует — : message_(0, asio::error_code()), empty_(true)
110 Пустое тело функции.
```

<a id="sym-2076700"></a>

## asio::experimental::detail::channel_payload::channel_payload

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 113 · function

```
asio::experimental::detail::channel_payload::channel_payload(error_message_type && m)
```

AST · строки 113–117

```
114 Инициализирует — : message_(static_cast<error_message_type&&>(m)), empty_(false)
116 Пустое тело функции.
```

<a id="sym-2076701"></a>

## asio::experimental::detail::channel_payload::receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 120 · function

```
void asio::experimental::detail::channel_payload::receive(Handler & handler)
```

AST · строки 120–126

```
122 Если (empty_)
123   Вызывает channel_message<R1()>(0).receive(handler)
124 Иначе
125   Вызывает message_.receive(handler)
```

<a id="sym-2076702"></a>

## asio::experimental::detail::channel_payload::channel_payload

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 140 · function

```
asio::experimental::detail::channel_payload::channel_payload(message_1_type && m)
```

AST · строки 140–144

```
141 Инициализирует — : index_(1)
143 Операция — new (&storage_.message_1_) message_1_type(static_cast<message_1_type&&>(m))
```

<a id="sym-2076703"></a>

## asio::experimental::detail::channel_payload::channel_payload

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 146 · function

```
asio::experimental::detail::channel_payload::channel_payload(message_2_type && m)
```

AST · строки 146–150

```
147 Инициализирует — : index_(2)
149 Операция — new (&storage_.message_2_) message_2_type(static_cast<message_2_type&&>(m))
```

<a id="sym-2076704"></a>

## asio::experimental::detail::channel_payload::channel_payload

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 152 · function

```
asio::experimental::detail::channel_payload::channel_payload(channel_payload && other)
```

AST · строки 152–168

```
153 Инициализирует — : index_(other.index_)
155 Выбор ветви — switch (index_)
157   Ветка 1
158     Операция — new (&storage_.message_1_) message_1_type( static_cast<message_1_type&&>(other.storage_.message_1_))
160     Выходит из ближайшего цикла или switch — break;
161   Ветка 2
162     Операция — new (&storage_.message_2_) message_2_type( static_cast<message_2_type&&>(other.storage_.message_2_))
164     Выходит из ближайшего цикла или switch — break;
165   Ветка default
166     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2076705"></a>

## asio::experimental::detail::channel_payload::~channel_payload

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 170 · function

```
asio::experimental::detail::channel_payload::~channel_payload()
```

AST · строки 170–183

```
172 Выбор ветви — switch (index_)
174   Ветка 1
175     Вызывает storage_.message_1_.~message_1_type()
176     Выходит из ближайшего цикла или switch — break;
177   Ветка 2
178     Вызывает storage_.message_2_.~message_2_type()
179     Выходит из ближайшего цикла или switch — break;
180   Ветка default
181     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2076706"></a>

## asio::experimental::detail::channel_payload::receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 186 · function

```
void asio::experimental::detail::channel_payload::receive(Handler & handler)
```

AST · строки 186–199

```
188 Выбор ветви — switch (index_)
190   Ветка 1
191     Вызывает storage_.message_1_.receive(handler)
192     Выходит из ближайшего цикла или switch — break;
193   Ветка 2
194     Вызывает storage_.message_2_.receive(handler)
195     Выходит из ближайшего цикла или switch — break;
196   Ветка default
197     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2076707"></a>

## asio::experimental::detail::channel_payload::storage::storage

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 204 · function

```
asio::experimental::detail::channel_payload::storage::storage()
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-2076708"></a>

## asio::experimental::detail::channel_payload::storage::~storage

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_payload.hpp, строка 205 · function

```
asio::experimental::detail::channel_payload::storage::~storage()
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-2076709"></a>

## asio::experimental::detail::channel_receive::immediate

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_receive_op.hpp, строка 36 · function

```
void asio::experimental::detail::channel_receive::immediate(Payload payload)
```

Передаёт управление func_ с аргументами this, immediate_op, &payload. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает func_(this, immediate_op, &payload)
```

<a id="sym-2076710"></a>

## asio::experimental::detail::channel_receive::post

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_receive_op.hpp, строка 41 · function

```
void asio::experimental::detail::channel_receive::post(Payload payload)
```

Передаёт управление func_ с аргументами this, post_op, &payload. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает func_(this, post_op, &payload)
```

<a id="sym-2076711"></a>

## asio::experimental::detail::channel_receive::dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_receive_op.hpp, строка 46 · function

```
void asio::experimental::detail::channel_receive::dispatch(Payload payload)
```

Передаёт управление func_ с аргументами this, dispatch_op, &payload. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает func_(this, dispatch_op, &payload)
```

<a id="sym-2076712"></a>

## asio::experimental::detail::channel_receive::channel_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_receive_op.hpp, строка 52 · function

```
asio::experimental::detail::channel_receive::channel_receive(func_type func)
```

AST · строки 52–55

```
53 Инициализирует — : channel_operation(func)
54 Пустое тело функции.
```

<a id="sym-2076713"></a>

## asio::experimental::detail::channel_receive_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_receive_op.hpp, строка 62 · prototype

```
asio::experimental::detail::channel_receive_op::ASIO_DEFINE_HANDLER_PTR(channel_receive_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2076714"></a>

## asio::experimental::detail::channel_receive_op::channel_receive_op

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_receive_op.hpp, строка 65 · function

```
asio::experimental::detail::channel_receive_op::channel_receive_op(Handler & handler,const IoExecutor & io_ex)
```

AST · строки 65–70

```
66 Инициализирует — : channel_receive<Payload>(&channel_receive_op::do_action), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
69 Пустое тело функции.
```

<a id="sym-2076715"></a>

## asio::experimental::detail::channel_receive_op::do_action

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_receive_op.hpp, строка 72 · function

```
void asio::experimental::detail::channel_receive_op::do_action(channel_operation * base,channel_operation::action a,void * v)
```

AST с фрагментами · строки 72–114

```
76 Объявляет — channel_receive_op* o(static_cast<channel_receive_op*>(base));
77 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
79 Вызывает ASIO_HANDLER_COMPLETION((*o))
82 Объявляет — channel_operation::handler_work<Handler, IoExecutor> w( static_cast<channel_operation::handler_work<Handler, IoExecutor>&&>( o->work_));
92 Если (a != channel_operation::destroy_op)
94   Объявляет — Payload* payload = static_cast<Payload*>(v);
95   Объявляет — channel_handler<Payload, Handler> handler( static_cast<Payload&&>(*payload), o->handler_);
97   Записывает в p.h значение asio::detail::addressof(handler.handler_)
98   Вызывает p.reset()
99   Вызывает ASIO_HANDLER_INVOCATION_BEGIN(())
100   Если (a == channel_operation::immediate_op)
101     Вызывает w.immediate(handler, handler.handler_, 0)
102   Иначе
102     Если (a == channel_operation::dispatch_op)
103       Вызывает w.dispatch(handler, handler.handler_)
104     Иначе
105       Вызывает w.post(handler, handler.handler_)
106   Операция — ASIO_HANDLER_INVOCATION_END
108 Иначе
110   Объявляет — asio::detail::binder0<Handler> handler(o->handler_);
111   Записывает в p.h значение asio::detail::addressof(handler.handler_)
112   Вызывает p.reset()
```

<a id="sym-2076716"></a>

## asio::experimental::detail::channel_send_functions::try_send

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_functions.hpp, строка 41 · function

```
enable_if_t<is_constructible<detail::channel_message<R (Args...)>,int,Args2...>::value,bool> asio::experimental::detail::channel_send_functions::try_send(Args2 &&...args)
```

AST · строки 41–47

```
43 Операция — typedef typename detail::channel_message<R(Args...)> message_type;
44 Объявляет — Derived* self = static_cast<Derived*>(this);
45 Возвращает self->service_->template try_send<message_type>( self->impl_, false, static_cast<Args2&&>(args)...)
```

<a id="sym-2076717"></a>

## asio::experimental::detail::channel_send_functions::try_send_via_dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_functions.hpp, строка 53 · function

```
enable_if_t<is_constructible<detail::channel_message<R (Args...)>,int,Args2...>::value,bool> asio::experimental::detail::channel_send_functions::try_send_via_dispatch(Args2 &&...args)
```

AST · строки 53–59

```
55 Операция — typedef typename detail::channel_message<R(Args...)> message_type;
56 Объявляет — Derived* self = static_cast<Derived*>(this);
57 Возвращает self->service_->template try_send<message_type>( self->impl_, true, static_cast<Args2&&>(args)...)
```

<a id="sym-2076718"></a>

## asio::experimental::detail::channel_send_functions::try_send_n

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_functions.hpp, строка 65 · function

```
enable_if_t<is_constructible<detail::channel_message<R (Args...)>,int,Args2...>::value,std::size_t> asio::experimental::detail::channel_send_functions::try_send_n(std::size_t count,Args2 &&...args)
```

AST · строки 65–71

```
67 Операция — typedef typename detail::channel_message<R(Args...)> message_type;
68 Объявляет — Derived* self = static_cast<Derived*>(this);
69 Возвращает self->service_->template try_send_n<message_type>( self->impl_, count, false, static_cast<Args2&&>(args)...)
```

<a id="sym-2076719"></a>

## asio::experimental::detail::channel_send_functions::try_send_n_via_dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_functions.hpp, строка 77 · function

```
enable_if_t<is_constructible<detail::channel_message<R (Args...)>,int,Args2...>::value,std::size_t> asio::experimental::detail::channel_send_functions::try_send_n_via_dispatch(std::size_t count,Args2 &&...args)
```

AST · строки 77–83

```
79 Операция — typedef typename detail::channel_message<R(Args...)> message_type;
80 Объявляет — Derived* self = static_cast<Derived*>(this);
81 Возвращает self->service_->template try_send_n<message_type>( self->impl_, count, true, static_cast<Args2&&>(args)...)
```

<a id="sym-2076720"></a>

## asio::experimental::detail::channel_send_functions::async_send

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_functions.hpp, строка 88 · function

```
decltype(async_initiate<CompletionToken,void (asio::error_code)> (declval<typename conditional_t<false,CompletionToken,Derived>::initiate_async_send> (),token,declval<typename conditional_t<false,CompletionToken,Derived>::payload_type> ())) asio::experimental::detail::channel_send_functions::async_send(Args...args,CompletionToken && token ASIO_DEFAULT_COMPLETION_TOKEN (Executor))
```

AST с фрагментами · строки 88–104

```
98 Операция — typedef typename Derived::payload_type payload_type;
99 Операция — typedef typename detail::channel_message<R(Args...)> message_type;
100 Объявляет — Derived* self = static_cast<Derived*>(this);
101 Возвращает async_initiate<CompletionToken, void (asio::error_code)>( typename Derived::initiate_async_send(self), token, payload_type(message_type(0, static_cast<Args&&>(args)...)))
```

<a id="sym-2076721"></a>

## asio::experimental::detail::channel_send_functions::try_send

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_functions.hpp, строка 120 · function

```
enable_if_t<is_constructible<detail::channel_message<R (Args...)>,int,Args2...>::value,bool> asio::experimental::detail::channel_send_functions::try_send(Args2 &&...args)
```

AST · строки 120–126

```
122 Операция — typedef typename detail::channel_message<R(Args...)> message_type;
123 Объявляет — Derived* self = static_cast<Derived*>(this);
124 Возвращает self->service_->template try_send<message_type>( self->impl_, false, static_cast<Args2&&>(args)...)
```

<a id="sym-2076722"></a>

## asio::experimental::detail::channel_send_functions::try_send_via_dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_functions.hpp, строка 132 · function

```
enable_if_t<is_constructible<detail::channel_message<R (Args...)>,int,Args2...>::value,bool> asio::experimental::detail::channel_send_functions::try_send_via_dispatch(Args2 &&...args)
```

AST · строки 132–138

```
134 Операция — typedef typename detail::channel_message<R(Args...)> message_type;
135 Объявляет — Derived* self = static_cast<Derived*>(this);
136 Возвращает self->service_->template try_send<message_type>( self->impl_, true, static_cast<Args2&&>(args)...)
```

<a id="sym-2076723"></a>

## asio::experimental::detail::channel_send_functions::try_send_n

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_functions.hpp, строка 144 · function

```
enable_if_t<is_constructible<detail::channel_message<R (Args...)>,int,Args2...>::value,std::size_t> asio::experimental::detail::channel_send_functions::try_send_n(std::size_t count,Args2 &&...args)
```

AST · строки 144–150

```
146 Операция — typedef typename detail::channel_message<R(Args...)> message_type;
147 Объявляет — Derived* self = static_cast<Derived*>(this);
148 Возвращает self->service_->template try_send_n<message_type>( self->impl_, count, false, static_cast<Args2&&>(args)...)
```

<a id="sym-2076724"></a>

## asio::experimental::detail::channel_send_functions::try_send_n_via_dispatch

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_functions.hpp, строка 156 · function

```
enable_if_t<is_constructible<detail::channel_message<R (Args...)>,int,Args2...>::value,std::size_t> asio::experimental::detail::channel_send_functions::try_send_n_via_dispatch(std::size_t count,Args2 &&...args)
```

AST · строки 156–162

```
158 Операция — typedef typename detail::channel_message<R(Args...)> message_type;
159 Объявляет — Derived* self = static_cast<Derived*>(this);
160 Возвращает self->service_->template try_send_n<message_type>( self->impl_, count, true, static_cast<Args2&&>(args)...)
```

<a id="sym-2076725"></a>

## asio::experimental::detail::channel_send_functions::async_send

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_functions.hpp, строка 167 · function

```
decltype(async_initiate<CompletionToken,void (asio::error_code)> (declval<typename conditional_t<false,CompletionToken,Derived>::initiate_async_send> (),token,declval<typename conditional_t<false,CompletionToken,Derived>::payload_type> ())) asio::experimental::detail::channel_send_functions::async_send(Args...args,CompletionToken && token ASIO_DEFAULT_COMPLETION_TOKEN (Executor))
```

AST с фрагментами · строки 167–183

```
177 Операция — typedef typename Derived::payload_type payload_type;
178 Операция — typedef typename detail::channel_message<R(Args...)> message_type;
179 Объявляет — Derived* self = static_cast<Derived*>(this);
180 Возвращает async_initiate<CompletionToken, void (asio::error_code)>( typename Derived::initiate_async_send(self), token, payload_type(message_type(0, static_cast<Args&&>(args)...)))
```

<a id="sym-2076726"></a>

## asio::experimental::detail::channel_send::get_payload

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_op.hpp, строка 36 · function

```
Payload asio::experimental::detail::channel_send::get_payload()
```

AST · строки 36–39

```
38 Возвращает static_cast<Payload&&>(payload_)
```

<a id="sym-2076727"></a>

## asio::experimental::detail::channel_send::immediate

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_op.hpp, строка 41 · function

```
void asio::experimental::detail::channel_send::immediate()
```

Передаёт управление func_ с аргументами this, immediate_op, 0. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает func_(this, immediate_op, 0)
```

<a id="sym-2076728"></a>

## asio::experimental::detail::channel_send::post

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_op.hpp, строка 46 · function

```
void asio::experimental::detail::channel_send::post()
```

Передаёт управление func_ с аргументами this, post_op, 0. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает func_(this, post_op, 0)
```

<a id="sym-2076729"></a>

## asio::experimental::detail::channel_send::cancel

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_op.hpp, строка 51 · function

```
void asio::experimental::detail::channel_send::cancel()
```

Передаёт управление func_ с аргументами this, cancel_op, 0. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает func_(this, cancel_op, 0)
```

<a id="sym-2076730"></a>

## asio::experimental::detail::channel_send::close

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_op.hpp, строка 56 · function

```
void asio::experimental::detail::channel_send::close()
```

Передаёт управление func_ с аргументами this, close_op, 0. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает func_(this, close_op, 0)
```

<a id="sym-2076731"></a>

## asio::experimental::detail::channel_send::channel_send

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_op.hpp, строка 62 · function

```
asio::experimental::detail::channel_send::channel_send(func_type func,Payload && payload)
```

AST · строки 62–66

```
63 Инициализирует — : channel_operation(func), payload_(static_cast<Payload&&>(payload))
65 Пустое тело функции.
```

<a id="sym-2076732"></a>

## asio::experimental::detail::channel_send_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_op.hpp, строка 76 · prototype

```
asio::experimental::detail::channel_send_op::ASIO_DEFINE_HANDLER_PTR(channel_send_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2076733"></a>

## asio::experimental::detail::channel_send_op::channel_send_op

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_op.hpp, строка 78 · function

```
asio::experimental::detail::channel_send_op::channel_send_op(Payload && payload,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 78–85

```
80 Инициализирует — : channel_send<Payload>(&channel_send_op::do_action, static_cast<Payload&&>(payload)), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
84 Пустое тело функции.
```

<a id="sym-2076734"></a>

## asio::experimental::detail::channel_send_op::do_action

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_send_op.hpp, строка 87 · function

```
void asio::experimental::detail::channel_send_op::do_action(channel_operation * base,channel_operation::action a,void *)
```

AST · строки 87–135

```
91 Объявляет — channel_send_op* o(static_cast<channel_send_op*>(base));
92 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
94 Вызывает ASIO_HANDLER_COMPLETION((*o))
97 Объявляет — channel_operation::handler_work<Handler, IoExecutor> w( static_cast<channel_operation::handler_work<Handler, IoExecutor>&&>( o->work_));
101 Объявляет — asio::error_code ec;
102 Выбор ветви — switch (a)
104   Ветка channel_operation::cancel_op
105     Записывает в ec значение error::channel_cancelled
106     Выходит из ближайшего цикла или switch — break;
107   Ветка channel_operation::close_op
108     Записывает в ec значение error::channel_closed
109     Выходит из ближайшего цикла или switch — break;
110   Ветка default
111     Выходит из ближайшего цикла или switch — break;
120 Объявляет — asio::detail::binder1<Handler, asio::error_code> handler(o->handler_, ec);
122 Записывает в p.h значение asio::detail::addressof(handler.handler_)
123 Вызывает p.reset()
126 Если (a != channel_operation::destroy_op)
128   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
129   Если (a == channel_operation::immediate_op)
130     Вызывает w.immediate(handler, handler.handler_, 0)
131   Иначе
132     Вызывает w.post(handler, handler.handler_)
133   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2076735"></a>

## asio::experimental::detail::channel_service::base_implementation_type::base_implementation_type

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 54 · function

```
asio::experimental::detail::channel_service::base_implementation_type::base_implementation_type()
```

AST · строки 54–61

```
55 Инициализирует — : receive_state_(block), send_state_(block), max_buffer_size_(0), next_(0), prev_(0)
60 Пустое тело функции.
```

<a id="sym-2076736"></a>

## asio::experimental::detail::channel_service::channel_service

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 86 · prototype

```
asio::experimental::detail::channel_service::channel_service(asio::execution_context & ctx)
```

[Разбор связанной реализации](symbols-2077.md#sym-2076815)

Комментарий исходника

```
Constructor.
```

<a id="sym-2076737"></a>

## asio::experimental::detail::channel_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 89 · prototype

```
void asio::experimental::detail::channel_service::shutdown()
```

[Разбор связанной реализации](symbols-2077.md#sym-2076816)

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2076738"></a>

## asio::experimental::detail::channel_service::construct

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 92 · prototype

```
void asio::experimental::detail::channel_service::construct(base_implementation_type & impl,std::size_t max_buffer_size)
```

Комментарий исходника

```
Construct a new channel implementation.
```

<a id="sym-2076739"></a>

## asio::experimental::detail::channel_service::destroy

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 96 · prototype

```
void asio::experimental::detail::channel_service::destroy(implementation_type<Traits,Signatures...> & impl)
```

Комментарий исходника

```
Destroy a channel implementation.
```

<a id="sym-2076740"></a>

## asio::experimental::detail::channel_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 100 · prototype

```
void asio::experimental::detail::channel_service::move_construct(implementation_type<Traits,Signatures...> & impl,implementation_type<Traits,Signatures...> & other_impl)
```

Комментарий исходника

```
Move-construct a new channel implementation.
```

<a id="sym-2076741"></a>

## asio::experimental::detail::channel_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 105 · prototype

```
void asio::experimental::detail::channel_service::move_assign(implementation_type<Traits,Signatures...> & impl,channel_service & other_service,implementation_type<Traits,Signatures...> & other_impl)
```

Комментарий исходника

```
Move-assign from another channel implementation.
```

<a id="sym-2076742"></a>

## asio::experimental::detail::channel_service::capacity

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 110 · prototype

```
std::size_t asio::experimental::detail::channel_service::capacity(const base_implementation_type & impl) const
```

Комментарий исходника

```
Get the capacity of the channel.
```

<a id="sym-2076743"></a>

## asio::experimental::detail::channel_service::is_open

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 114 · prototype

```
bool asio::experimental::detail::channel_service::is_open(const base_implementation_type & impl) const
```

Комментарий исходника

```
Determine whether the channel is open.
```

<a id="sym-2076744"></a>

## asio::experimental::detail::channel_service::reset

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 118 · prototype

```
void asio::experimental::detail::channel_service::reset(implementation_type<Traits,Signatures...> & impl)
```

Комментарий исходника

```
Reset the channel to its initial state.
```

<a id="sym-2076745"></a>

## asio::experimental::detail::channel_service::close

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 122 · prototype

```
void asio::experimental::detail::channel_service::close(implementation_type<Traits,Signatures...> & impl)
```

Комментарий исходника

```
Close the channel.
```

<a id="sym-2076746"></a>

## asio::experimental::detail::channel_service::cancel

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 126 · prototype

```
void asio::experimental::detail::channel_service::cancel(implementation_type<Traits,Signatures...> & impl)
```

Комментарий исходника

```
Cancel all operations associated with the channel.
```

<a id="sym-2076747"></a>

## asio::experimental::detail::channel_service::cancel_by_key

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 130 · prototype

```
void asio::experimental::detail::channel_service::cancel_by_key(implementation_type<Traits,Signatures...> & impl,void * cancellation_key)
```

Комментарий исходника

```
Cancel the operation associated with the channel that has the given key.
```

<a id="sym-2076748"></a>

## asio::experimental::detail::channel_service::ready

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 134 · prototype

```
bool asio::experimental::detail::channel_service::ready(const base_implementation_type & impl) const
```

Комментарий исходника

```
Determine whether a value can be read from the channel without blocking.
```

<a id="sym-2076749"></a>

## asio::experimental::detail::channel_service::try_send

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 139 · prototype

```
bool asio::experimental::detail::channel_service::try_send(implementation_type<Traits,Signatures...> & impl,bool via_dispatch,Args &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2076750"></a>

## asio::experimental::detail::channel_service::try_send_n

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 145 · prototype

```
std::size_t asio::experimental::detail::channel_service::try_send_n(implementation_type<Traits,Signatures...> & impl,std::size_t count,bool via_dispatch,Args &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2076751"></a>

## asio::experimental::detail::channel_service::async_send

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 151 · function

```
void asio::experimental::detail::channel_service::async_send(implementation_type<Traits,Signatures...> & impl,typename implementation_type<Traits,Signatures...>::payload_type && payload,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 151–181

```
156 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
160 Операция — typedef channel_send_op< typename implementation_type<Traits, Signatures...>::payload_type, Handler, IoExecutor> op;
163 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
165 Записывает в p.p значение new (p.v) op(static_cast<typename implementation_type< Traits, Signatures...>::payload_type&&>(payload), handler, io_ex)
169 Если (slot.is_connected())
171   Записывает в p.p->cancellation_key_ значение &slot.template emplace<op_cancellation<Traits, Signatures...>>( this, &impl)
176 Вызывает ASIO_HANDLER_CREATION((this->context(), *p.p, "channel", &impl, 0, "async_send"))
179 Вызывает start_send_op(impl, p.p)
180 Записывает в p.v значение p.p = 0
```

<a id="sym-2076752"></a>

## asio::experimental::detail::channel_service::try_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 185 · prototype

```
bool asio::experimental::detail::channel_service::try_receive(implementation_type<Traits,Signatures...> & impl,Handler && handler)
```

Комментарий исходника

```
Synchronously receive a value from the channel.
```

<a id="sym-2076753"></a>

## asio::experimental::detail::channel_service::async_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 191 · function

```
void asio::experimental::detail::channel_service::async_receive(implementation_type<Traits,Signatures...> & impl,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 191–218

```
194 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
198 Операция — typedef channel_receive_op< typename implementation_type<Traits, Signatures...>::payload_type, Handler, IoExecutor> op;
201 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
203 Записывает в p.p значение new (p.v) op(handler, io_ex)
206 Если (slot.is_connected())
208   Записывает в p.p->cancellation_key_ значение &slot.template emplace<op_cancellation<Traits, Signatures...>>( this, &impl)
213 Вызывает ASIO_HANDLER_CREATION((this->context(), *p.p, "channel", &impl, 0, "async_receive"))
216 Вызывает start_receive_op(impl, p.p)
217 Записывает в p.v значение p.p = 0
```

<a id="sym-2076754"></a>

## asio::experimental::detail::channel_service::post_receive::post_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 225 · function

```
asio::experimental::detail::channel_service::post_receive::post_receive(channel_receive<Payload> * op)
```

AST · строки 225–228

```
226 Инициализирует — : op_(op)
227 Пустое тело функции.
```

<a id="sym-2076755"></a>

## asio::experimental::detail::channel_service::post_receive::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 231 · function

```
void asio::experimental::detail::channel_service::post_receive::operator ()(Args &&...args)
```

AST · строки 231–236

```
233 Вызывает op_->post( channel_message<Signature>(0, static_cast<Args&&>(args)...))
```

<a id="sym-2076756"></a>

## asio::experimental::detail::channel_service::base_destroy

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 242 · prototype

```
void asio::experimental::detail::channel_service::base_destroy(base_implementation_type & impl)
```

Комментарий исходника

```
Destroy a base channel implementation.
```

<a id="sym-2076757"></a>

## asio::experimental::detail::channel_service::start_send_op

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 246 · prototype

```
void asio::experimental::detail::channel_service::start_send_op(implementation_type<Traits,Signatures...> & impl,channel_send<typename implementation_type<Traits,Signatures...>::payload_type> * send_op)
```

Комментарий исходника

```
Helper function to start an asynchronous put operation.
```

<a id="sym-2076758"></a>

## asio::experimental::detail::channel_service::start_receive_op

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 252 · prototype

```
void asio::experimental::detail::channel_service::start_receive_op(implementation_type<Traits,Signatures...> & impl,channel_receive<typename implementation_type<Traits,Signatures...>::payload_type> * receive_op)
```

Комментарий исходника

```
Helper function to start an asynchronous get operation.
```

<a id="sym-2076759"></a>

## asio::experimental::detail::channel_service::op_cancellation::op_cancellation

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 261 · function

```
asio::experimental::detail::channel_service::op_cancellation::op_cancellation(channel_service * s,implementation_type<Traits,Signatures...> * impl)
```

AST · строки 261–266

```
263 Инициализирует — : service_(s), impl_(impl)
265 Пустое тело функции.
```

<a id="sym-2076760"></a>

## asio::experimental::detail::channel_service::op_cancellation::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 268 · function

```
void asio::experimental::detail::channel_service::op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 268–277

```
270 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
275   Вызывает service_->cancel_by_key(*impl_, this)
```

<a id="sym-2076761"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_move_from

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 335 · function

```
void asio::experimental::detail::channel_service::implementation_type::buffer_move_from(implementation_type & other)
```

AST · строки 335–341

```
337 Записывает в buffer_ значение static_cast< typename traits_type::template container<payload_type>::type&&>( other.buffer_)
340 Вызывает other.buffer_clear()
```

<a id="sym-2076762"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_size

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 344 · function

```
std::size_t asio::experimental::detail::channel_service::implementation_type::buffer_size() const
```

Возвращает результат buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает buffer_.size()
```

<a id="sym-2076763"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_push

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 350 · function

```
void asio::experimental::detail::channel_service::implementation_type::buffer_push(payload_type payload)
```

AST · строки 350–353

```
352 Вызывает buffer_.push_back(static_cast<payload_type&&>(payload))
```

<a id="sym-2076764"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_push_n

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 356 · function

```
std::size_t asio::experimental::detail::channel_service::implementation_type::buffer_push_n(std::size_t count,payload_type payload)
```

AST · строки 356–362

```
358 Объявляет — std::size_t i = 0;
359 Цикл — for (; i < count && buffer_.size() < this->max_buffer_size_; ++i)
360   Вызывает buffer_.push_back(payload)
361 Возвращает i
```

<a id="sym-2076765"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_front

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 365 · function

```
payload_type asio::experimental::detail::channel_service::implementation_type::buffer_front()
```

AST · строки 365–368

```
367 Возвращает static_cast<payload_type&&>(buffer_.front())
```

<a id="sym-2076766"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_pop

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 371 · function

```
void asio::experimental::detail::channel_service::implementation_type::buffer_pop()
```

Передаёт управление buffer_.pop_front без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает buffer_.pop_front()
```

<a id="sym-2076767"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_clear

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 377 · function

```
void asio::experimental::detail::channel_service::implementation_type::buffer_clear()
```

Передаёт управление buffer_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает buffer_.clear()
```

<a id="sym-2076768"></a>

## asio::experimental::detail::channel_service::implementation_type::implementation_type

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 432 · function

```
asio::experimental::detail::channel_service::implementation_type::implementation_type()
```

AST · строки 432–435

```
433 Инициализирует — : buffer_(0)
434 Пустое тело функции.
```

<a id="sym-2076769"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_move_from

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 438 · function

```
void asio::experimental::detail::channel_service::implementation_type::buffer_move_from(implementation_type & other)
```

AST · строки 438–442

```
440 Записывает в buffer_ значение other.buffer_
441 Записывает в other.buffer_ значение 0
```

<a id="sym-2076770"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_size

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 445 · function

```
std::size_t asio::experimental::detail::channel_service::implementation_type::buffer_size() const
```

AST · строки 445–448

```
447 Возвращает buffer_
```

<a id="sym-2076771"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_push

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 451 · function

```
void asio::experimental::detail::channel_service::implementation_type::buffer_push(payload_type)
```

AST · строки 451–454

```
453 Операция — ++buffer_
```

<a id="sym-2076772"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_push_n

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 457 · function

```
std::size_t asio::experimental::detail::channel_service::implementation_type::buffer_push_n(std::size_t count,payload_type)
```

AST · строки 457–463

```
459 Объявляет — std::size_t available = this->max_buffer_size_ - buffer_;
460 Записывает в count значение (count < available) ? count : available
461 Обновляет buffer_ операцией += с count
462 Возвращает count
```

<a id="sym-2076773"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_front

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 466 · function

```
payload_type asio::experimental::detail::channel_service::implementation_type::buffer_front()
```

AST · строки 466–469

```
468 Возвращает payload_type(channel_message<R()>(0))
```

<a id="sym-2076774"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_pop

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 472 · function

```
void asio::experimental::detail::channel_service::implementation_type::buffer_pop()
```

AST · строки 472–475

```
474 Операция — --buffer_
```

<a id="sym-2076775"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_clear

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 478 · function

```
void asio::experimental::detail::channel_service::implementation_type::buffer_clear()
```

Выполняет присваивание buffer_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 478–481

```
480 Записывает в buffer_ значение 0
```

<a id="sym-2076776"></a>

## asio::experimental::detail::channel_service::implementation_type::implementation_type

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 535 · function

```
asio::experimental::detail::channel_service::implementation_type::implementation_type()
```

AST · строки 535–539

```
536 Инициализирует — : size_(0)
538 Записывает в first_.count_ значение 0
```

<a id="sym-2076777"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_move_from

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 542 · function

```
void asio::experimental::detail::channel_service::implementation_type::buffer_move_from(implementation_type & other)
```

AST · строки 542–552

```
544 Записывает в size_ значение other.buffer_
545 Записывает в other.size_ значение 0
546 Записывает в first_ значение other.first_
547 Записывает в other.first.count_ значение 0
548 Записывает в rest_ значение static_cast< typename traits_type::template container<buffered_value>::type&&>( other.rest_)
551 Вызывает other.buffer_clear()
```

<a id="sym-2076778"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_size

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 555 · function

```
std::size_t asio::experimental::detail::channel_service::implementation_type::buffer_size() const
```

AST · строки 555–558

```
557 Возвращает size_
```

<a id="sym-2076779"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_push

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 561 · function

```
void asio::experimental::detail::channel_service::implementation_type::buffer_push(payload_type payload)
```

AST · строки 561–581

```
563 Объявляет — buffered_value& last = rest_.empty() ? first_ : rest_.back();
564 Если (last.count_ == 0)
566   Объявляет — value_handler handler{last.value_};
567   Вызывает payload.receive(handler)
568   Записывает в last.count_ значение 1
570 Иначе
572   Объявляет — asio::error_code value{last.value_};
573   Объявляет — value_handler handler{value};
574   Вызывает payload.receive(handler)
575   Если (last.value_ == value)
576     Операция — ++last.count_
577   Иначе
578     Вызывает rest_.push_back({value, 1})
580 Операция — ++size_
```

<a id="sym-2076780"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_push_n

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 584 · function

```
std::size_t asio::experimental::detail::channel_service::implementation_type::buffer_push_n(std::size_t count,payload_type payload)
```

AST · строки 584–608

```
586 Объявляет — std::size_t available = this->max_buffer_size_ - size_;
587 Записывает в count значение (count < available) ? count : available
588 Если (count > 0)
590   Объявляет — buffered_value& last = rest_.empty() ? first_ : rest_.back();
591   Если (last.count_ == 0)
593     Вызывает payload.receive(value_handler{last.value_})
594     Записывает в last.count_ значение count
596   Иначе
598     Объявляет — asio::error_code value{last.value_};
599     Вызывает payload.receive(value_handler{value})
600     Если (last.value_ == value)
601       Обновляет last.count_ операцией += с count
602     Иначе
603       Вызывает rest_.push_back({value, count})
605   Обновляет size_ операцией += с count
607 Возвращает count
```

<a id="sym-2076781"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_front

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 611 · function

```
payload_type asio::experimental::detail::channel_service::implementation_type::buffer_front()
```

Возвращает результат payload_type с аргументами {0, first_.value_}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–614

```
613 Возвращает payload_type({0, first_.value_})
```

<a id="sym-2076782"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_pop

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 617 · function

```
void asio::experimental::detail::channel_service::implementation_type::buffer_pop()
```

AST · строки 617–625

```
619 Операция — --size_
620 Если (--first_.count_ == 0 && !rest_.empty())
622   Записывает в first_ значение rest_.front()
623   Вызывает rest_.pop_front()
```

<a id="sym-2076783"></a>

## asio::experimental::detail::channel_service::implementation_type::buffer_clear

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 628 · function

```
void asio::experimental::detail::channel_service::implementation_type::buffer_clear()
```

AST · строки 628–633

```
630 Записывает в size_ значение 0
631 Операция — first_.count_ == 0
632 Вызывает rest_.clear()
```

<a id="sym-2076784"></a>

## asio::experimental::detail::channel_service::implementation_type::value_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 647 · function

```
void asio::experimental::detail::channel_service::implementation_type::value_handler::operator ()(const asio::error_code & value,Args &&...)
```

Выполняет присваивание target_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 647–650

```
649 Записывает в target_ значение value
```

<a id="sym-2076785"></a>

## asio::experimental::detail::channel_service::implementation_type::last_value

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/channel_service.hpp, строка 653 · function

```
buffered_value & asio::experimental::detail::channel_service::implementation_type::last_value()
```

Границы Ctags · строки 653–656

```
655 Возвращает rest_.empty() ? first_ : rest_.back()
```

<a id="sym-2076786"></a>

## asio::experimental::detail::coro_completion_handler::coro_completion_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 32 · function

```
asio::experimental::detail::coro_completion_handler::coro_completion_handler(coroutine_handle<Promise> h,std::optional<std::tuple<Args...>> & result)
```

AST · строки 32–37

```
34 Инициализирует — : self(h), result(result)
36 Пустое тело функции.
```

<a id="sym-2076787"></a>

## asio::experimental::detail::coro_completion_handler::coro_completion_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 39 · prototype

```
asio::experimental::detail::coro_completion_handler::coro_completion_handler(coro_completion_handler &&)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2076788"></a>

## asio::experimental::detail::coro_completion_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 47 · function

```
void asio::experimental::detail::coro_completion_handler::operator ()(Args...args)
```

AST · строки 47–51

```
49 Вызывает result.emplace(std::move(args)...)
50 Вызывает self.resume()
```

<a id="sym-2076789"></a>

## asio::experimental::detail::coro_completion_handler::get_allocator

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 54 · function

```
allocator_type asio::experimental::detail::coro_completion_handler::get_allocator() const
```

AST · строки 54–57

```
56 Возвращает self.promise().get_allocator()
```

<a id="sym-2076790"></a>

## asio::experimental::detail::coro_completion_handler::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 60 · function

```
executor_type asio::experimental::detail::coro_completion_handler::get_executor() const
```

AST · строки 60–63

```
62 Возвращает self.promise().get_executor()
```

<a id="sym-2076791"></a>

## asio::experimental::detail::coro_completion_handler::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 66 · function

```
cancellation_slot_type asio::experimental::detail::coro_completion_handler::get_cancellation_slot() const
```

AST · строки 66–69

```
68 Возвращает self.promise().get_cancellation_slot()
```

<a id="sym-2076792"></a>

## asio::experimental::detail::coro_interpret_result

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 88 · function

```
void asio::experimental::detail::coro_interpret_result(std::tuple<> &&)
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-2076793"></a>

## asio::experimental::detail::coro_interpret_result

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 93 · function

```
auto asio::experimental::detail::coro_interpret_result(std::tuple<Args...> && args)
```

Возвращает результат std::move с аргументами args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает std::move(args)
```

<a id="sym-2076794"></a>

## asio::experimental::detail::coro_interpret_result

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 99 · function

```
auto asio::experimental::detail::coro_interpret_result(std::tuple<std::exception_ptr,Args...> && args)
```

AST · строки 99–109

```
101 Если (std::get<0>(args))
102   Вызывает std::rethrow_exception(std::get<0>(args))
104 Возвращает std::apply( [](auto, auto&&... rest) { return std::make_tuple(std::move(rest)...); }, std::move(args))
```

<a id="sym-2076795"></a>

## asio::experimental::detail::coro_interpret_result::__anondc1b2d440102

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 106 · function

```
asio::experimental::detail::coro_interpret_result::__anondc1b2d440102(auto, auto&&... rest)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — []
107 Возвращает std::make_tuple(std::move(rest)...)
```

<a id="sym-2076796"></a>

## asio::experimental::detail::coro_interpret_result

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 112 · function

```
auto asio::experimental::detail::coro_interpret_result(std::tuple<asio::error_code,Args...> && args)
```

AST · строки 112–124

```
115 Если (std::get<0>(args))
116   Вызывает asio::detail::throw_exception( asio::system_error(std::get<0>(args)))
119 Возвращает std::apply( [](auto, auto&&... rest) { return std::make_tuple(std::move(rest)...); }, std::move(args))
```

<a id="sym-2076797"></a>

## asio::experimental::detail::coro_interpret_result::__anondc1b2d440202

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 121 · function

```
asio::experimental::detail::coro_interpret_result::__anondc1b2d440202(auto, auto&&... rest)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — []
122 Возвращает std::make_tuple(std::move(rest)...)
```

<a id="sym-2076798"></a>

## asio::experimental::detail::coro_interpret_result

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 127 · function

```
auto asio::experimental::detail::coro_interpret_result(std::tuple<Arg> && args)
```

AST · строки 127–130

```
129 Возвращает std::get<0>(std::move(args))
```

<a id="sym-2076799"></a>

## asio::experimental::detail::coro_interpret_result

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 133 · function

```
auto asio::experimental::detail::coro_interpret_result(std::tuple<std::exception_ptr,Arg> && args)
```

AST · строки 133–138

```
135 Если (std::get<0>(args))
136   Вызывает std::rethrow_exception(std::get<0>(args))
137 Возвращает std::get<1>(std::move(args))
```

<a id="sym-2076800"></a>

## asio::experimental::detail::coro_interpret_result

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 140 · function

```
auto asio::experimental::detail::coro_interpret_result(std::tuple<asio::error_code> && args)
```

AST · строки 140–146

```
143 Если (std::get<0>(args))
144   Вызывает asio::detail::throw_exception( asio::system_error(std::get<0>(args)))
```

<a id="sym-2076801"></a>

## asio::experimental::detail::coro_interpret_result

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 148 · function

```
auto asio::experimental::detail::coro_interpret_result(std::tuple<std::exception_ptr> && args)
```

AST · строки 148–152

```
150 Если (std::get<0>(args))
151   Вызывает std::rethrow_exception(std::get<0>(args))
```

<a id="sym-2076802"></a>

## asio::experimental::detail::coro_interpret_result

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_completion_handler.hpp, строка 155 · function

```
auto asio::experimental::detail::coro_interpret_result(std::tuple<asio::error_code,Arg> && args)
```

AST · строки 155–161

```
157 Если (std::get<0>(args))
158   Вызывает asio::detail::throw_exception( asio::system_error(std::get<0>(args)))
160 Возвращает std::get<1>(std::move(args))
```

<a id="sym-2076803"></a>

## asio::experimental::detail::allocate_coroutine

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_promise_allocator.hpp, строка 24 · function

```
void * asio::experimental::detail::allocate_coroutine(const std::size_t size,AllocatorType alloc_)
```

AST · строки 24–39

```
26 Операция — using alloc_type = typename std::allocator_traits<AllocatorType>::template rebind_alloc<unsigned char>;
28 Объявляет — alloc_type alloc{alloc_};
30 Объявляет — const auto align_needed = size % alignof(alloc_type);
31 Объявляет — const auto align_offset = align_needed != 0 ? alignof(alloc_type) - align_needed : 0ull;
33 Объявляет — const auto alloc_size = size + sizeof(alloc_type) + align_offset;
34 Объявляет — const auto raw = std::allocator_traits<alloc_type>::allocate(alloc, alloc_size);
36 Операция — new(raw + size + align_offset) alloc_type(std::move(alloc))
38 Возвращает raw
```

<a id="sym-2076804"></a>

## asio::experimental::detail::deallocate_coroutine

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_promise_allocator.hpp, строка 43 · function

```
void asio::experimental::detail::deallocate_coroutine(void * raw_,const std::size_t size)
```

AST · строки 43–59

```
45 Операция — using alloc_type = typename std::allocator_traits<AllocatorType>::template rebind_alloc<unsigned char>;
48 Объявляет — const auto raw = static_cast<unsigned char *>(raw_);
50 Объявляет — const auto align_needed = size % alignof(alloc_type);
51 Объявляет — const auto align_offset = align_needed != 0 ? alignof(alloc_type) - align_needed : 0ull;
53 Объявляет — const auto alloc_size = size + sizeof(alloc_type) + align_offset;
55 Объявляет — auto alloc_p = reinterpret_cast<alloc_type *>(raw + size + align_offset);
56 Объявляет — auto alloc = std::move(*alloc_p);
57 Вызывает alloc_p->~alloc_type()
58 Вызывает std::allocator_traits<alloc_type>::deallocate(alloc, raw, alloc_size)
```

<a id="sym-2076805"></a>

## asio::experimental::detail::variadic_first

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_promise_allocator.hpp, строка 62 · function

```
std::size_t asio::experimental::detail::variadic_first(std::size_t=0u)
```

AST · строки 62–65

```
64 Возвращает std::numeric_limits<std::size_t>::max()
```

<a id="sym-2076806"></a>

## asio::experimental::detail::variadic_first

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_promise_allocator.hpp, строка 69 · function

```
std::size_t asio::experimental::detail::variadic_first(std::size_t pos=0u)
```

AST · строки 69–75

```
71 Если (std::is_same_v<std::decay_t<First>, T>)
72   Возвращает pos
73 Иначе
74   Возвращает variadic_first<T, Args...>(pos+1)
```

<a id="sym-2076807"></a>

## asio::experimental::detail::get_variadic

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_promise_allocator.hpp, строка 79 · function

```
requires (Idx<=sizeof...(Args))decltype(auto) asio::experimental::detail::get_variadic(First && first,Args &&...args)
```

AST · строки 79–85

```
81 Если (Idx == 0u)
82   Возвращает static_cast<First>(first)
83 Иначе
84   Возвращает get_variadic<Idx-1u>(static_cast<Args>(args)...)
```

<a id="sym-2076808"></a>

## asio::experimental::detail::get_variadic

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_promise_allocator.hpp, строка 88 · prototype

```
decltype(auto) asio::experimental::detail::get_variadic()
```

Реализация для этой записи пока не установлена.

<a id="sym-2076809"></a>

## asio::experimental::detail::coro_promise_allocator::get_allocator

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_promise_allocator.hpp, строка 94 · function

```
allocator_type asio::experimental::detail::coro_promise_allocator::get_allocator() const
```

AST · строки 94–94

```
94 Возвращает alloc_
```

<a id="sym-2076810"></a>

## asio::experimental::detail::coro_promise_allocator::operator new

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_promise_allocator.hpp, строка 97 · function

```
void * asio::experimental::detail::coro_promise_allocator::operator new(const std::size_t size,Args &...args)
```

AST · строки 97–102

```
99 Возвращает allocate_coroutine(size, get_variadic<variadic_first<std::allocator_arg_t, std::decay_t<Args>...>() + 1u>(args...))
```

<a id="sym-2076811"></a>

## asio::experimental::detail::coro_promise_allocator::operator delete

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_promise_allocator.hpp, строка 104 · function

```
void asio::experimental::detail::coro_promise_allocator::operator delete(void * raw,const std::size_t size)
```

AST · строки 104–107

```
106 Вызывает deallocate_coroutine<allocator_type>(raw, size)
```

<a id="sym-2076812"></a>

## asio::experimental::detail::coro_promise_allocator::coro_promise_allocator

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_promise_allocator.hpp, строка 110 · function

```
asio::experimental::detail::coro_promise_allocator::coro_promise_allocator(Args &&...args)
```

AST · строки 110–115

```
111 Инициализирует — : alloc_( get_variadic<variadic_first<std::allocator_arg_t, std::decay_t<Args>...>() + 1u>(args...))
114 Пустое тело функции.
```

<a id="sym-2076813"></a>

## asio::experimental::detail::coro_promise_allocator::coro_promise_allocator

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_promise_allocator.hpp, строка 127 · function

```
asio::experimental::detail::coro_promise_allocator::coro_promise_allocator(Args &&...)
```

AST · строки 127–129

```
128 Пустое тело функции.
```

<a id="sym-2076814"></a>

## asio::experimental::detail::coro_promise_allocator::get_allocator

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/coro_promise_allocator.hpp, строка 131 · function

```
allocator_type asio::experimental::detail::coro_promise_allocator::get_allocator() const
```

AST · строки 131–134

```
133 Возвращает {}
```

<a id="sym-2076815"></a>

## asio::experimental::detail::channel_service::channel_service

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 25 · function

```
asio::experimental::detail::channel_service::channel_service(asio::execution_context & ctx)
```

AST · строки 25–31

```
27 Инициализирует — : asio::detail::execution_context_service_base<channel_service>(ctx), mutex_(), impl_list_(0)
30 Пустое тело функции.
```

<a id="sym-2076816"></a>

## asio::experimental::detail::channel_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 34 · function

```
void asio::experimental::detail::channel_service::shutdown()
```

AST · строки 34–45

```
37 Объявляет — asio::detail::op_queue<channel_operation> ops;
38 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
39 Объявляет — base_implementation_type* impl = impl_list_;
40 Цикл с условием — while (impl)
42   Вызывает ops.push(impl->waiters_)
43   Записывает в impl значение impl->next_
```

<a id="sym-2076817"></a>

## asio::experimental::detail::channel_service::construct

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 48 · function

```
void asio::experimental::detail::channel_service::construct(channel_service<Mutex>::base_implementation_type & impl,std::size_t max_buffer_size)
```

AST · строки 48–63

```
52 Записывает в impl.max_buffer_size_ значение max_buffer_size
53 Записывает в impl.receive_state_ значение block
54 Записывает в impl.send_state_ значение max_buffer_size ? buffer : block
57 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
58 Записывает в impl.next_ значение impl_list_
59 Записывает в impl.prev_ значение 0
60 Если (impl_list_)
61   Записывает в impl_list_->prev_ значение &impl
62 Записывает в impl_list_ значение &impl
```

<a id="sym-2076818"></a>

## asio::experimental::detail::channel_service::destroy

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 67 · function

```
void asio::experimental::detail::channel_service::destroy(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl)
```

AST · строки 67–72

```
70 Вызывает cancel(impl)
71 Вызывает base_destroy(impl)
```

<a id="sym-2076819"></a>

## asio::experimental::detail::channel_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 76 · function

```
void asio::experimental::detail::channel_service::move_construct(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,channel_service<Mutex>::implementation_type<Traits,Signatures...> & other_impl)
```

AST · строки 76–95

```
81 Записывает в impl.max_buffer_size_ значение other_impl.max_buffer_size_
82 Записывает в impl.receive_state_ значение other_impl.receive_state_
83 Записывает в other_impl.receive_state_ значение block
84 Записывает в impl.send_state_ значение other_impl.send_state_
85 Записывает в other_impl.send_state_ значение other_impl.max_buffer_size_ ? buffer : block
86 Вызывает impl.buffer_move_from(other_impl)
89 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
90 Записывает в impl.next_ значение impl_list_
91 Записывает в impl.prev_ значение 0
92 Если (impl_list_)
93   Записывает в impl_list_->prev_ значение &impl
94 Записывает в impl_list_ значение &impl
```

<a id="sym-2076820"></a>

## asio::experimental::detail::channel_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 99 · function

```
void asio::experimental::detail::channel_service::move_assign(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,channel_service & other_service,channel_service<Mutex>::implementation_type<Traits,Signatures...> & other_impl)
```

AST · строки 99–138

```
105 Вызывает cancel(impl)
107 Если (this != &other_service)
110   Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
111   Если (impl_list_ == &impl)
112     Записывает в impl_list_ значение impl.next_
113   Если (impl.prev_)
114     Записывает в impl.prev_->next_ значение impl.next_
115   Если (impl.next_)
116     Записывает в impl.next_->prev_ значение impl.prev_
117   Записывает в impl.next_ значение 0
118   Записывает в impl.prev_ значение 0
121 Записывает в impl.max_buffer_size_ значение other_impl.max_buffer_size_
122 Записывает в impl.receive_state_ значение other_impl.receive_state_
123 Записывает в other_impl.receive_state_ значение block
124 Записывает в impl.send_state_ значение other_impl.send_state_
125 Записывает в other_impl.send_state_ значение other_impl.max_buffer_size_ ? buffer : block
126 Вызывает impl.buffer_move_from(other_impl)
128 Если (this != &other_service)
131   Объявляет — asio::detail::mutex::scoped_lock lock(other_service.mutex_);
132   Записывает в impl.next_ значение other_service.impl_list_
133   Записывает в impl.prev_ значение 0
134   Если (other_service.impl_list_)
135     Записывает в other_service.impl_list_->prev_ значение &impl
136   Записывает в other_service.impl_list_ значение &impl
```

<a id="sym-2076821"></a>

## asio::experimental::detail::channel_service::base_destroy

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 141 · function

```
void asio::experimental::detail::channel_service::base_destroy(channel_service<Mutex>::base_implementation_type & impl)
```

AST · строки 141–154

```
145 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
146 Если (impl_list_ == &impl)
147   Записывает в impl_list_ значение impl.next_
148 Если (impl.prev_)
149   Записывает в impl.prev_->next_ значение impl.next_
150 Если (impl.next_)
151   Записывает в impl.next_->prev_ значение impl.prev_
152 Записывает в impl.next_ значение 0
153 Записывает в impl.prev_ значение 0
```

<a id="sym-2076822"></a>

## asio::experimental::detail::channel_service::capacity

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 157 · function

```
std::size_t asio::experimental::detail::channel_service::capacity(const channel_service<Mutex>::base_implementation_type & impl) const
```

AST · строки 157–164

```
161 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
163 Возвращает impl.max_buffer_size_
```

<a id="sym-2076823"></a>

## asio::experimental::detail::channel_service::is_open

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 167 · function

```
bool asio::experimental::detail::channel_service::is_open(const channel_service<Mutex>::base_implementation_type & impl) const
```

AST · строки 167–174

```
171 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
173 Возвращает impl.send_state_ != closed
```

<a id="sym-2076824"></a>

## asio::experimental::detail::channel_service::reset

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 178 · function

```
void asio::experimental::detail::channel_service::reset(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl)
```

AST · строки 178–188

```
181 Вызывает cancel(impl)
183 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
185 Записывает в impl.receive_state_ значение block
186 Записывает в impl.send_state_ значение impl.max_buffer_size_ ? buffer : block
187 Вызывает impl.buffer_clear()
```

<a id="sym-2076825"></a>

## asio::experimental::detail::channel_service::close

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 192 · function

```
void asio::experimental::detail::channel_service::close(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl)
```

AST · строки 192–217

```
195 Операция — typedef typename implementation_type<Traits, Signatures...>::traits_type traits_type;
197 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
200 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
202 Если (impl.receive_state_ == block)
204   Цикл с условием — while (channel_operation* op = impl.waiters_.front())
206     Вызывает impl.waiters_.pop()
207     Объявляет — traits_type::invoke_receive_closed( post_receive<payload_type, typename traits_type::receive_closed_signature>( static_cast<channel_receive<payload_type>*>(op)));
214 Записывает в impl.send_state_ значение closed
215 Если (impl.receive_state_ != buffer)
216   Записывает в impl.receive_state_ значение closed
```

<a id="sym-2076826"></a>

## asio::experimental::detail::channel_service::cancel

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 221 · function

```
void asio::experimental::detail::channel_service::cancel(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl)
```

AST · строки 221–252

```
224 Операция — typedef typename implementation_type<Traits, Signatures...>::traits_type traits_type;
226 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
229 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
231 Цикл с условием — while (channel_operation* op = impl.waiters_.front())
233   Если (impl.send_state_ == block)
235     Вызывает impl.waiters_.pop()
236     Вызывает static_cast<channel_send<payload_type>*>(op)->cancel()
238   Иначе
240     Вызывает impl.waiters_.pop()
241     Объявляет — traits_type::invoke_receive_cancelled( post_receive<payload_type, typename traits_type::receive_cancelled_signature>( static_cast<channel_receive<payload_type>*>(op)));
248 Если (impl.receive_state_ == waiter)
249   Записывает в impl.receive_state_ значение block
250 Если (impl.send_state_ == waiter)
251   Записывает в impl.send_state_ значение impl.max_buffer_size_ ? buffer : block
```

<a id="sym-2076827"></a>

## asio::experimental::detail::channel_service::cancel_by_key

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 256 · function

```
void asio::experimental::detail::channel_service::cancel_by_key(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,void * cancellation_key)
```

AST · строки 256–301

```
260 Операция — typedef typename implementation_type<Traits, Signatures...>::traits_type traits_type;
262 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
265 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
267 Объявляет — asio::detail::op_queue<channel_operation> other_ops;
268 Цикл с условием — while (channel_operation* op = impl.waiters_.front())
270   Если (op->cancellation_key_ == cancellation_key)
272     Если (impl.send_state_ == block)
274       Вызывает impl.waiters_.pop()
275       Вызывает static_cast<channel_send<payload_type>*>(op)->cancel()
277     Иначе
279       Вызывает impl.waiters_.pop()
280       Объявляет — traits_type::invoke_receive_cancelled( post_receive<payload_type, typename traits_type::receive_cancelled_signature>( static_cast<channel_receive<payload_type>*>(op)));
286   Иначе
288     Вызывает impl.waiters_.pop()
289     Вызывает other_ops.push(op)
292 Вызывает impl.waiters_.push(other_ops)
294 Если (impl.waiters_.empty())
296   Если (impl.receive_state_ == waiter)
297     Записывает в impl.receive_state_ значение block
298   Если (impl.send_state_ == waiter)
299     Записывает в impl.send_state_ значение impl.max_buffer_size_ ? buffer : block
```

<a id="sym-2076828"></a>

## asio::experimental::detail::channel_service::ready

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 304 · function

```
bool asio::experimental::detail::channel_service::ready(const channel_service<Mutex>::base_implementation_type & impl) const
```

AST · строки 304–311

```
308 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
310 Возвращает impl.receive_state_ != block
```

<a id="sym-2076829"></a>

## asio::experimental::detail::channel_service::try_send

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 316 · function

```
bool asio::experimental::detail::channel_service::try_send(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,bool via_dispatch,Args &&...args)
```

AST · строки 316–360

```
320 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
323 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
325 Выбор ветви — switch (impl.send_state_)
327   Ветка block
329     Возвращает false
331   Ветка buffer
333     Вызывает impl.buffer_push(Message(0, static_cast<Args&&>(args)...))
334     Записывает в impl.receive_state_ значение buffer
335     Если (impl.buffer_size() == impl.max_buffer_size_)
336       Записывает в impl.send_state_ значение block
337     Возвращает true
339   Ветка waiter
341     Объявляет — payload_type payload(Message(0, static_cast<Args&&>(args)...));
342     Объявляет — channel_receive<payload_type>* receive_op = static_cast<channel_receive<payload_type>*>(impl.waiters_.front());
344     Вызывает impl.waiters_.pop()
345     Если (impl.waiters_.empty())
346       Записывает в impl.send_state_ значение impl.max_buffer_size_ ? buffer : block
347     Вызывает lock.unlock()
348     Если (via_dispatch)
349       Вызывает receive_op->dispatch(static_cast<payload_type&&>(payload))
350     Иначе
351       Вызывает receive_op->post(static_cast<payload_type&&>(payload))
352     Возвращает true
354   Ветка closed
355   Ветка default
357     Возвращает false
```

<a id="sym-2076830"></a>

## asio::experimental::detail::channel_service::try_send_n

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 365 · function

```
std::size_t asio::experimental::detail::channel_service::try_send_n(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,std::size_t count,bool via_dispatch,Args &&...args)
```

AST · строки 365–431

```
369 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
372 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
374 Если (count == 0)
375   Возвращает 0
377 Выбор ветви — switch (impl.send_state_)
379   Ветка block
380     Возвращает 0
381   Ветка buffer
382   Ветка waiter
383     Выходит из ближайшего цикла или switch — break;
384   Ветка closed
385   Ветка default
386     Возвращает 0
389 Объявляет — payload_type payload(Message(0, static_cast<Args&&>(args)...));
391 Цикл — for (std::size_t i = 0; i < count; ++i)
393   Выбор ветви — switch (impl.send_state_)
395     Ветка block
397       Возвращает i
399     Ветка buffer
401       Обновляет i операцией += с impl.buffer_push_n(count - i, static_cast<payload_type&&>(payload))
403       Записывает в impl.receive_state_ значение buffer
404       Если (impl.buffer_size() == impl.max_buffer_size_)
405         Записывает в impl.send_state_ значение block
406       Возвращает i
408     Ветка waiter
410       Объявляет — channel_receive<payload_type>* receive_op = static_cast<channel_receive<payload_type>*>(impl.waiters_.front());
412       Вызывает impl.waiters_.pop()
413       Если (impl.waiters_.empty())
414         Записывает в impl.send_state_ значение impl.max_buffer_size_ ? buffer : block
415       Вызывает lock.unlock()
416       Если (via_dispatch)
417         Вызывает receive_op->dispatch(payload)
418       Иначе
419         Вызывает receive_op->post(payload)
420       Выходит из ближайшего цикла или switch — break;
422     Ветка closed
423     Ветка default
425       Возвращает i
430 Возвращает count
```

<a id="sym-2076831"></a>

## asio::experimental::detail::channel_service::start_send_op

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 435 · function

```
void asio::experimental::detail::channel_service::start_send_op(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,channel_send<typename implementation_type<Traits,Signatures...>::payload_type> * send_op)
```

AST · строки 435–481

```
440 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
443 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
445 Выбор ветви — switch (impl.send_state_)
447   Ветка block
449     Вызывает impl.waiters_.push(send_op)
450     Если (impl.receive_state_ == block)
451       Записывает в impl.receive_state_ значение waiter
452     Завершает вызов без значения
454   Ветка buffer
456     Вызывает impl.buffer_push(send_op->get_payload())
457     Записывает в impl.receive_state_ значение buffer
458     Если (impl.buffer_size() == impl.max_buffer_size_)
459       Записывает в impl.send_state_ значение block
460     Вызывает send_op->immediate()
461     Выходит из ближайшего цикла или switch — break;
463   Ветка waiter
465     Объявляет — channel_receive<payload_type>* receive_op = static_cast<channel_receive<payload_type>*>(impl.waiters_.front());
467     Вызывает impl.waiters_.pop()
468     Если (impl.waiters_.empty())
469       Записывает в impl.send_state_ значение impl.max_buffer_size_ ? buffer : block
470     Вызывает receive_op->post(send_op->get_payload())
471     Вызывает send_op->immediate()
472     Выходит из ближайшего цикла или switch — break;
474   Ветка closed
475   Ветка default
477     Вызывает send_op->close()
478     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2076832"></a>

## asio::experimental::detail::channel_service::try_receive

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 485 · function

```
bool asio::experimental::detail::channel_service::try_receive(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,Handler && handler)
```

AST · строки 485–545

```
489 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
492 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
494 Выбор ветви — switch (impl.receive_state_)
496   Ветка block
498     Возвращает false
500   Ветка buffer
502     Объявляет — payload_type payload(impl.buffer_front());
503     Если (channel_send<payload_type>* send_op = static_cast<channel_send<payload_type>*>(impl.waiters_.front()))
506       Вызывает impl.buffer_pop()
507       Вызывает impl.buffer_push(send_op->get_payload())
508       Вызывает impl.waiters_.pop()
509       Вызывает send_op->post()
511     Иначе
513       Вызывает impl.buffer_pop()
514       Если (impl.buffer_size() == 0)
515         Записывает в impl.receive_state_ значение (impl.send_state_ == closed) ? closed : block
516       Записывает в impl.send_state_ значение (impl.send_state_ == closed) ? closed : buffer
518     Вызывает lock.unlock()
519     Объявляет — asio::detail::non_const_lvalue<Handler> handler2(handler);
520     Вызывает channel_handler<payload_type, decay_t<Handler>>( static_cast<payload_type&&>(payload), handler2.value)()
522     Возвращает true
524   Ветка waiter
526     Объявляет — channel_send<payload_type>* send_op = static_cast<channel_send<payload_type>*>(impl.waiters_.front());
528     Объявляет — payload_type payload = send_op->get_payload();
529     Вызывает impl.waiters_.pop()
530     Если (impl.waiters_.front() == 0)
531       Записывает в impl.receive_state_ значение (impl.send_state_ == closed) ? closed : block
532     Вызывает send_op->post()
533     Вызывает lock.unlock()
534     Объявляет — asio::detail::non_const_lvalue<Handler> handler2(handler);
535     Вызывает channel_handler<payload_type, decay_t<Handler>>( static_cast<payload_type&&>(payload), handler2.value)()
537     Возвращает true
539   Ветка closed
540   Ветка default
542     Возвращает false
```

<a id="sym-2076833"></a>

## asio::experimental::detail::channel_service::start_receive_op

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/impl/channel_service.hpp, строка 549 · function

```
void asio::experimental::detail::channel_service::start_receive_op(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,channel_receive<typename implementation_type<Traits,Signatures...>::payload_type> * receive_op)
```

AST · строки 549–613

```
554 Операция — typedef typename implementation_type<Traits, Signatures...>::traits_type traits_type;
556 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
559 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
561 Выбор ветви — switch (impl.receive_state_)
563   Ветка block
565     Вызывает impl.waiters_.push(receive_op)
566     Если (impl.send_state_ != closed)
567       Записывает в impl.send_state_ значение waiter
568     Завершает вызов без значения
570   Ветка buffer
572     Объявляет — payload_type payload( static_cast<payload_type&&>(impl.buffer_front()));
574     Если (channel_send<payload_type>* send_op = static_cast<channel_send<payload_type>*>(impl.waiters_.front()))
577       Вызывает impl.buffer_pop()
578       Вызывает impl.buffer_push(send_op->get_payload())
579       Вызывает impl.waiters_.pop()
580       Вызывает send_op->post()
582     Иначе
584       Вызывает impl.buffer_pop()
585       Если (impl.buffer_size() == 0)
586         Записывает в impl.receive_state_ значение (impl.send_state_ == closed) ? closed : block
587       Записывает в impl.send_state_ значение (impl.send_state_ == closed) ? closed : buffer
589     Вызывает receive_op->immediate(static_cast<payload_type&&>(payload))
590     Выходит из ближайшего цикла или switch — break;
592   Ветка waiter
594     Объявляет — channel_send<payload_type>* send_op = static_cast<channel_send<payload_type>*>(impl.waiters_.front());
596     Объявляет — payload_type payload = send_op->get_payload();
597     Вызывает impl.waiters_.pop()
598     Если (impl.waiters_.front() == 0)
599       Записывает в impl.receive_state_ значение (impl.send_state_ == closed) ? closed : block
600     Вызывает send_op->post()
601     Вызывает receive_op->immediate(static_cast<payload_type&&>(payload))
602     Выходит из ближайшего цикла или switch — break;
604   Ветка closed
605   Ветка default
607     Вызывает traits_type::invoke_receive_closed( post_receive<payload_type, typename traits_type::receive_closed_signature>(receive_op))
610     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2076834"></a>

## asio::experimental::detail::partial_promise_base::operator new

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 57 · function

```
void * asio::experimental::detail::partial_promise_base::operator new(const std::size_t size,Executor &,Token & tk,Args &...)
```

AST · строки 57–60

```
59 Возвращает allocate_coroutine<Allocator>(size, get_associated_allocator(tk))
```

<a id="sym-2076835"></a>

## asio::experimental::detail::partial_promise_base::operator delete

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 62 · function

```
void asio::experimental::detail::partial_promise_base::operator delete(void * raw,const std::size_t size)
```

AST · строки 62–65

```
64 Вызывает deallocate_coroutine<Allocator>(raw, size)
```

<a id="sym-2076836"></a>

## asio::experimental::detail::partial_promise::initial_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 76 · function

```
auto asio::experimental::detail::partial_promise::initial_suspend()
```

AST · строки 76–79

```
78 Возвращает asio::detail::suspend_always{}
```

<a id="sym-2076837"></a>

## asio::experimental::detail::partial_promise::final_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 81 · function

```
auto asio::experimental::detail::partial_promise::final_suspend()
```

AST · строки 81–98

```
83 Операция — struct awaitable_t { partial_promise *p; constexpr bool await_ready() noexcept { return true; } auto await_suspend(asio::detail::coroutine_handle<>) noexcept { p->get_return_object().handle.destroy(); } constexpr void await_resume() noexcept {} }
97 Возвращает awaitable_t{this}
```

<a id="sym-2076838"></a>

## asio::experimental::detail::partial_promise::final_suspend::awaitable_t::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 87 · function

```
bool asio::experimental::detail::partial_promise::final_suspend::awaitable_t::await_ready()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-2076839"></a>

## asio::experimental::detail::partial_promise::final_suspend::awaitable_t::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 89 · function

```
auto asio::experimental::detail::partial_promise::final_suspend::awaitable_t::await_suspend(asio::detail::coroutine_handle<>)
```

AST · строки 89–92

```
91 Вызывает p->get_return_object().handle.destroy()
```

<a id="sym-2076840"></a>

## asio::experimental::detail::partial_promise::final_suspend::awaitable_t::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 94 · function

```
void asio::experimental::detail::partial_promise::final_suspend::awaitable_t::await_resume()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-2076841"></a>

## asio::experimental::detail::partial_promise::return_void

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 100 · function

```
void asio::experimental::detail::partial_promise::return_void()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-2076842"></a>

## asio::experimental::detail::partial_promise::get_return_object

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 102 · function

```
partial_coro asio::experimental::detail::partial_promise::get_return_object()
```

AST · строки 102–105

```
104 Возвращает partial_coro{coroutine_handle<partial_promise>::from_promise(*this)}
```

<a id="sym-2076843"></a>

## asio::experimental::detail::partial_promise::unhandled_exception

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 107 · function

```
void asio::experimental::detail::partial_promise::unhandled_exception()
```

Передаёт управление assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает assert(false)
```

<a id="sym-2076844"></a>

## asio::experimental::detail::post_coroutine

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 159 · function

```
partial_coro asio::experimental::detail::post_coroutine(Executor exec,CompletionToken token,Args &&...args)
```

AST · строки 159–164

```
162 Вызывает post(exec, asio::append(std::move(token), std::move(args)...))
163 Завершает корутину — co_return;
```

<a id="sym-2076845"></a>

## asio::experimental::detail::post_coroutine

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 168 · function

```
partial_coro asio::experimental::detail::post_coroutine(Context & ctx,CompletionToken token,Args &&...args)
```

AST · строки 168–173

```
171 Вызывает post(ctx, asio::append(std::move(token), std::move(args)...))
172 Завершает корутину — co_return;
```

<a id="sym-2076846"></a>

## asio::experimental::detail::dispatch_coroutine

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 177 · function

```
partial_coro asio::experimental::detail::dispatch_coroutine(Executor exec,CompletionToken token,Args &&...args)
```

AST · строки 177–182

```
180 Вызывает dispatch(exec, asio::append(std::move(token), std::move(args)...))
181 Завершает корутину — co_return;
```

<a id="sym-2076847"></a>

## asio::experimental::detail::dispatch_coroutine

Source/ThirdParty/asio/1.30.2/asio/experimental/detail/partial_promise.hpp, строка 186 · function

```
partial_coro asio::experimental::detail::dispatch_coroutine(Context & ctx,CompletionToken token,Args &&...args)
```

AST · строки 186–191

```
189 Вызывает dispatch(ctx, asio::append(std::move(token), std::move(args)...))
190 Завершает корутину — co_return;
```

<a id="sym-2076848"></a>

## asio::experimental::detail::as_single_handler::as_single_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/as_single.hpp, строка 39 · function

```
asio::experimental::detail::as_single_handler::as_single_handler(as_single_t<CompletionToken> e)
```

AST · строки 39–42

```
40 Инициализирует — : handler_(static_cast<CompletionToken&&>(e.token_))
41 Пустое тело функции.
```

<a id="sym-2076849"></a>

## asio::experimental::detail::as_single_handler::as_single_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/as_single.hpp, строка 45 · function

```
asio::experimental::detail::as_single_handler::as_single_handler(RedirectedHandler && h)
```

AST · строки 45–48

```
46 Инициализирует — : handler_(static_cast<RedirectedHandler&&>(h))
47 Пустое тело функции.
```

<a id="sym-2076850"></a>

## asio::experimental::detail::as_single_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/as_single.hpp, строка 50 · function

```
void asio::experimental::detail::as_single_handler::operator ()()
```

AST · строки 50–53

```
52 Вызывает static_cast<Handler&&>(handler_)()
```

<a id="sym-2076851"></a>

## asio::experimental::detail::as_single_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/as_single.hpp, строка 56 · function

```
void asio::experimental::detail::as_single_handler::operator ()(Arg && arg)
```

AST · строки 56–59

```
58 Вызывает static_cast<Handler&&>(handler_)(static_cast<Arg&&>(arg))
```

<a id="sym-2076852"></a>

## asio::experimental::detail::as_single_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/as_single.hpp, строка 62 · function

```
void asio::experimental::detail::as_single_handler::operator ()(Args &&...args)
```

AST · строки 62–66

```
64 Вызывает static_cast<Handler&&>(handler_)( std::make_tuple(static_cast<Args&&>(args)...))
```

<a id="sym-2076853"></a>

## asio::experimental::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/as_single.hpp, строка 73 · function

```
bool asio::experimental::detail::asio_handler_is_continuation(as_single_handler<Handler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–78

```
76 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2076854"></a>

## asio::async_result::init_wrapper::init_wrapper

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/as_single.hpp, строка 115 · function

```
asio::async_result::init_wrapper::init_wrapper(Initiation init)
```

AST · строки 115–118

```
116 Инициализирует — : initiation_(static_cast<Initiation&&>(init))
117 Пустое тело функции.
```

<a id="sym-2076855"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/as_single.hpp, строка 121 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args)
```

AST · строки 121–127

```
123 Вызывает static_cast<Initiation&&>(initiation_)( experimental::detail::as_single_handler<decay_t<Handler>>( static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-2076856"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/as_single.hpp, строка 133 · function

```
decltype(async_initiate<CompletionToken,typename experimental::detail::as_single_signature<Signature>::type> (init_wrapper<decay_t<Initiation>> (static_cast<Initiation &&> (initiation)),token.token_,static_cast<Args &&> (args)...)) asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 133–147

```
142 Возвращает async_initiate<CompletionToken, typename experimental::detail::as_single_signature<Signature>::type>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.token_, static_cast<Args&&>(args)...)
```

<a id="sym-2076857"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/as_single.hpp, строка 156 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const experimental::detail::as_single_handler<Handler> & h)
```

AST · строки 156–160

```
159 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2076858"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/as_single.hpp, строка 162 · function

```
auto asio::associator::get(const experimental::detail::as_single_handler<Handler> & h,const DefaultCandidate & c)
```

AST · строки 162–167

```
166 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2076859"></a>

## asio::experimental::error::detail::channel_category::name

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/channel_error.ipp, строка 31 · function

```
const char * asio::experimental::error::detail::channel_category::name() const
```

AST · строки 31–34

```
33 Возвращает "asio.channel"
```

<a id="sym-2076860"></a>

## asio::experimental::error::detail::channel_category::message

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/channel_error.ipp, строка 36 · function

```
std::string asio::experimental::error::detail::channel_category::message(int value) const
```

AST · строки 36–44

```
38 Выбор ветви — switch (value)
40   Ветка channel_closed
40     Возвращает "Channel closed"
41   Ветка channel_cancelled
41     Возвращает "Channel cancelled"
42   Ветка default
42     Возвращает "asio.channel error"
```

<a id="sym-2076861"></a>

## asio::experimental::error::get_channel_category

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/channel_error.ipp, строка 49 · function

```
const asio::error_category & asio::experimental::error::get_channel_category()
```

Границы Ctags · строки 49–53

```
51 Объявляет — static detail::channel_category instance;
52 Возвращает instance
```

<a id="sym-2076862"></a>

## asio::experimental::detail::co_composed_completion::co_composed_completion

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 92 · function

```
asio::experimental::detail::co_composed_completion::co_composed_completion(U &&...u)
```

AST · строки 92–95

```
93 Инициализирует — : std::tuple<T&&...>(std::forward<U>(u)...)
94 Пустое тело функции.
```

<a id="sym-2076863"></a>

## asio::experimental::detail::co_composed_state_return_overload::on_cancellation_complete_with

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 112 · function

```
void asio::experimental::detail::co_composed_state_return_overload::on_cancellation_complete_with(Args...args)
```

AST · строки 112–133

```
114 Объявляет — derived_type& state = *static_cast<derived_type*>(this);
115 Записывает в state.return_value_ значение std::make_tuple(std::move(args)...)
116 Вызывает state.cancellation_on_suspend_fn( [](void* p) { auto& promise = *static_cast<promise_type*>(p); co_composed_handler_base<Executors, Handler, Return> composed_handler(promise); Handler handler(std::move(promise.state().handler_)); return_type result( std::move(std::get<return_type>(promise.state().return_value_))); co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler)); std::apply(std::move(handler), std::move(result)); })
```

<a id="sym-2076864"></a>

## asio::experimental::detail::co_composed_state_return_overload::on_cancellation_complete_with::__anonca5024650102

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 118 · function

```
asio::experimental::detail::co_composed_state_return_overload::on_cancellation_complete_with::__anonca5024650102(void* p)
```

Лямбда AST · строки 118–132

```
117 Захват лямбды — []
119 Объявляет — auto& promise = *static_cast<promise_type*>(p);
121 Объявляет — co_composed_handler_base<Executors, Handler, Return> composed_handler(promise);
124 Объявляет — Handler handler(std::move(promise.state().handler_));
125 Объявляет — return_type result( std::move(std::get<return_type>(promise.state().return_value_)));
128 Вызывает co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler))
131 Вызывает std::apply(std::move(handler), std::move(result))
```

<a id="sym-2076865"></a>

## asio::experimental::detail::co_composed_state_default_cancellation_on_suspend_impl::fn

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 170 · function

```
void (*)(void *) asio::experimental::detail::co_composed_state_default_cancellation_on_suspend_impl::fn()
```

Возвращает пустой указатель при каждом вызове этой реализации.

Границы Ctags · строки 170–173

```
172 Возвращает nullptr
```

<a id="sym-2076866"></a>

## asio::experimental::detail::co_composed_state_default_cancellation_on_suspend_impl::fn

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 181 · function

```
void (*)(void *) asio::experimental::detail::co_composed_state_default_cancellation_on_suspend_impl::fn()
```

Границы Ctags · строки 181–185

```
183 Возвращает co_composed_state_default_cancellation_on_suspend_impl< Executors, Handler, Return, Signatures...>::fn()
```

<a id="sym-2076867"></a>

## asio::experimental::detail::co_composed_state_default_cancellation_on_suspend_impl::fn

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 196 · function

```
void (*)(void *) asio::experimental::detail::co_composed_state_default_cancellation_on_suspend_impl::fn()
```

Границы Ctags · строки 196–222

```
198 Если ((is_constructible<Args>::value && ...))
200   Возвращает [](void* p) { auto& promise = *static_cast<promise_type*>(p); co_composed_handler_base<Executors, Handler, Return> composed_handler(promise); Handler handler(std::move(promise.state().handler_)); co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler)); std::move(handler)( asio::error_code(asio::error::operation_aborted), Args{}...); }
217 Иначе
219   Возвращает co_composed_state_default_cancellation_on_suspend_impl< Executors, Handler, Return, Signatures...>::fn()
```

<a id="sym-2076868"></a>

## asio::experimental::detail::co_composed_state_default_cancellation_on_suspend_impl::fn::__anonca5024650202

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 201 · function

```
asio::experimental::detail::co_composed_state_default_cancellation_on_suspend_impl::fn::__anonca5024650202(void* p)
```

Лямбда AST · строки 201–215

```
200 Захват лямбды — []
202 Объявляет — auto& promise = *static_cast<promise_type*>(p);
204 Объявляет — co_composed_handler_base<Executors, Handler, Return> composed_handler(promise);
207 Объявляет — Handler handler(std::move(promise.state().handler_));
209 Вызывает co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler))
212 Вызывает std::move(handler)( asio::error_code(asio::error::operation_aborted), Args{}...)
```

<a id="sym-2076869"></a>

## asio::experimental::detail::co_composed_state_default_cancellation_on_suspend_impl::fn

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 233 · function

```
void (*)(void *) asio::experimental::detail::co_composed_state_default_cancellation_on_suspend_impl::fn()
```

Границы Ctags · строки 233–261

```
235 Если ((is_constructible<Args>::value && ...))
237   Возвращает [](void* p) { auto& promise = *static_cast<promise_type*>(p); co_composed_handler_base<Executors, Handler, Return> composed_handler(promise); Handler handler(std::move(promise.state().handler_)); co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler)); std::move(handler)( std::make_exception_ptr( asio::system_error( asio::error::operation_aborted, "co_await")), Args{}...); }
256 Иначе
258   Возвращает co_composed_state_default_cancellation_on_suspend_impl< Executors, Handler, Return, Signatures...>::fn()
```

<a id="sym-2076870"></a>

## asio::experimental::detail::co_composed_state_default_cancellation_on_suspend_impl::fn::__anonca5024650302

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 238 · function

```
asio::experimental::detail::co_composed_state_default_cancellation_on_suspend_impl::fn::__anonca5024650302(void* p)
```

Лямбда AST · строки 238–254

```
237 Захват лямбды — []
239 Объявляет — auto& promise = *static_cast<promise_type*>(p);
241 Объявляет — co_composed_handler_base<Executors, Handler, Return> composed_handler(promise);
244 Объявляет — Handler handler(std::move(promise.state().handler_));
246 Вызывает co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler))
249 Вызывает std::move(handler)( std::make_exception_ptr( asio::system_error( asio::error::operation_aborted, "co_await")), Args{}...)
```

<a id="sym-2076871"></a>

## asio::experimental::detail::co_composed_state_cancellation::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 281 · function

```
cancellation_slot_type asio::experimental::detail::co_composed_state_cancellation::get_cancellation_slot() const
```

Возвращает результат cancellation_state_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает cancellation_state_.slot()
```

<a id="sym-2076872"></a>

## asio::experimental::detail::co_composed_state_cancellation::get_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 286 · function

```
cancellation_state asio::experimental::detail::co_composed_state_cancellation::get_cancellation_state() const
```

AST · строки 286–289

```
288 Возвращает cancellation_state_
```

<a id="sym-2076873"></a>

## asio::experimental::detail::co_composed_state_cancellation::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 291 · function

```
void asio::experimental::detail::co_composed_state_cancellation::reset_cancellation_state()
```

AST · строки 291–297

```
293 Записывает в cancellation_state_ значение cancellation_state( (get_associated_cancellation_slot)( static_cast<co_composed_state<Executors, Handler, Return>*>( this)->handler()))
```

<a id="sym-2076874"></a>

## asio::experimental::detail::co_composed_state_cancellation::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 300 · function

```
void asio::experimental::detail::co_composed_state_cancellation::reset_cancellation_state(Filter filter)
```

AST · строки 300–306

```
302 Записывает в cancellation_state_ значение cancellation_state( (get_associated_cancellation_slot)( static_cast<co_composed_state<Executors, Handler, Return>*>( this)->handler()), filter, filter)
```

<a id="sym-2076875"></a>

## asio::experimental::detail::co_composed_state_cancellation::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 309 · function

```
void asio::experimental::detail::co_composed_state_cancellation::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 309–317

```
311 Записывает в cancellation_state_ значение cancellation_state( (get_associated_cancellation_slot)( static_cast<co_composed_state<Executors, Handler, Return>*>( this)->handler()), std::forward<InFilter>(in_filter), std::forward<OutFilter>(out_filter))
```

<a id="sym-2076876"></a>

## asio::experimental::detail::co_composed_state_cancellation::cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 319 · function

```
cancellation_type_t asio::experimental::detail::co_composed_state_cancellation::cancelled() const
```

Возвращает результат cancellation_state_.cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает cancellation_state_.cancelled()
```

<a id="sym-2076877"></a>

## asio::experimental::detail::co_composed_state_cancellation::clear_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 324 · function

```
void asio::experimental::detail::co_composed_state_cancellation::clear_cancellation_slot()
```

AST · строки 324–327

```
326 Вызывает cancellation_state_.slot().clear()
```

<a id="sym-2076878"></a>

## asio::experimental::detail::co_composed_state_cancellation::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 329 · function

```
bool asio::experimental::detail::co_composed_state_cancellation::throw_if_cancelled() const
```

AST · строки 329–332

```
331 Возвращает throw_if_cancelled_
```

<a id="sym-2076879"></a>

## asio::experimental::detail::co_composed_state_cancellation::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 334 · function

```
void asio::experimental::detail::co_composed_state_cancellation::throw_if_cancelled(bool b)
```

Выполняет присваивание throw_if_cancelled_ из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 334–337

```
336 Записывает в throw_if_cancelled_ значение b
```

<a id="sym-2076880"></a>

## asio::experimental::detail::co_composed_state_cancellation::complete_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 339 · function

```
bool asio::experimental::detail::co_composed_state_cancellation::complete_if_cancelled() const
```

AST · строки 339–342

```
341 Возвращает complete_if_cancelled_
```

<a id="sym-2076881"></a>

## asio::experimental::detail::co_composed_state_cancellation::complete_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 344 · function

```
void asio::experimental::detail::co_composed_state_cancellation::complete_if_cancelled(bool b)
```

Выполняет присваивание complete_if_cancelled_ из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 344–347

```
346 Записывает в complete_if_cancelled_ значение b
```

<a id="sym-2076882"></a>

## asio::experimental::detail::co_composed_state_cancellation::cancellation_on_suspend_fn

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 355 · function

```
void asio::experimental::detail::co_composed_state_cancellation::cancellation_on_suspend_fn(void (* fn)(void *))
```

Выполняет присваивание cancellation_on_suspend_fn_ из fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 355–358

```
357 Записывает в cancellation_on_suspend_fn_ значение fn
```

<a id="sym-2076883"></a>

## asio::experimental::detail::co_composed_state_cancellation::check_for_cancellation_on_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 360 · function

```
void asio::experimental::detail::co_composed_state_cancellation::check_for_cancellation_on_transform()
```

AST · строки 360–364

```
362 Если (throw_if_cancelled_ && !!cancelled())
363   Вызывает throw_error(asio::error::operation_aborted, "co_await")
```

<a id="sym-2076884"></a>

## asio::experimental::detail::co_composed_state_cancellation::check_for_cancellation_on_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 366 · function

```
bool asio::experimental::detail::co_composed_state_cancellation::check_for_cancellation_on_suspend(co_composed_promise<Executors,Handler,Return> & promise)
```

AST · строки 366–377

```
369 Если (complete_if_cancelled_ && !!cancelled() && cancellation_on_suspend_fn_)
371   Вызывает promise.state().work_.reset()
372   Записывает в promise.state().on_suspend_->fn_ значение cancellation_on_suspend_fn_
373   Записывает в promise.state().on_suspend_->arg_ значение &promise
374   Возвращает false
376 Возвращает true
```

<a id="sym-2076885"></a>

## asio::experimental::detail::co_composed_state_cancellation::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 396 · function

```
void asio::experimental::detail::co_composed_state_cancellation::reset_cancellation_state()
```

AST · строки 396–398

```
397 Пустое тело функции.
```

<a id="sym-2076886"></a>

## asio::experimental::detail::co_composed_state_cancellation::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 401 · function

```
void asio::experimental::detail::co_composed_state_cancellation::reset_cancellation_state(Filter)
```

AST · строки 401–403

```
402 Пустое тело функции.
```

<a id="sym-2076887"></a>

## asio::experimental::detail::co_composed_state_cancellation::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 406 · function

```
void asio::experimental::detail::co_composed_state_cancellation::reset_cancellation_state(InFilter &&,OutFilter &&)
```

AST · строки 406–408

```
407 Пустое тело функции.
```

<a id="sym-2076888"></a>

## asio::experimental::detail::co_composed_state_cancellation::cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 410 · function

```
cancellation_type_t asio::experimental::detail::co_composed_state_cancellation::cancelled() const
```

AST · строки 410–413

```
412 Возвращает cancellation_type::none
```

<a id="sym-2076889"></a>

## asio::experimental::detail::co_composed_state_cancellation::clear_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 415 · function

```
void asio::experimental::detail::co_composed_state_cancellation::clear_cancellation_slot()
```

AST · строки 415–417

```
416 Пустое тело функции.
```

<a id="sym-2076890"></a>

## asio::experimental::detail::co_composed_state_cancellation::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 419 · function

```
bool asio::experimental::detail::co_composed_state_cancellation::throw_if_cancelled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 419–422

```
421 Возвращает false
```

<a id="sym-2076891"></a>

## asio::experimental::detail::co_composed_state_cancellation::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 424 · function

```
void asio::experimental::detail::co_composed_state_cancellation::throw_if_cancelled(bool)
```

AST · строки 424–426

```
425 Пустое тело функции.
```

<a id="sym-2076892"></a>

## asio::experimental::detail::co_composed_state_cancellation::complete_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 428 · function

```
bool asio::experimental::detail::co_composed_state_cancellation::complete_if_cancelled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 428–431

```
430 Возвращает false
```

<a id="sym-2076893"></a>

## asio::experimental::detail::co_composed_state_cancellation::complete_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 433 · function

```
void asio::experimental::detail::co_composed_state_cancellation::complete_if_cancelled(bool)
```

AST · строки 433–435

```
434 Пустое тело функции.
```

<a id="sym-2076894"></a>

## asio::experimental::detail::co_composed_state_cancellation::cancellation_on_suspend_fn

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 443 · function

```
void asio::experimental::detail::co_composed_state_cancellation::cancellation_on_suspend_fn(void (*)(void *))
```

AST · строки 443–445

```
444 Пустое тело функции.
```

<a id="sym-2076895"></a>

## asio::experimental::detail::co_composed_state_cancellation::check_for_cancellation_on_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 447 · function

```
void asio::experimental::detail::co_composed_state_cancellation::check_for_cancellation_on_transform()
```

AST · строки 447–449

```
448 Пустое тело функции.
```

<a id="sym-2076896"></a>

## asio::experimental::detail::co_composed_state_cancellation::check_for_cancellation_on_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 451 · function

```
bool asio::experimental::detail::co_composed_state_cancellation::check_for_cancellation_on_suspend(co_composed_promise<Executors,Handler,Return> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 451–455

```
454 Возвращает true
```

<a id="sym-2076897"></a>

## asio::experimental::detail::co_composed_state::co_composed_state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 468 · function

```
asio::experimental::detail::co_composed_state::co_composed_state(composed_io_executors<Executors> && executors,H && h,co_composed_on_suspend & on_suspend)
```

AST · строки 468–475

```
470 Инициализирует — : work_(std::move(executors)), handler_(std::forward<H>(h)), on_suspend_(&on_suspend)
474 Вызывает this->reset_cancellation_state(enable_terminal_cancellation())
```

<a id="sym-2076898"></a>

## asio::experimental::detail::co_composed_state::get_io_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 477 · function

```
io_executor_type asio::experimental::detail::co_composed_state::get_io_executor() const
```

Возвращает результат work_.head_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает work_.head_.get_executor()
```

<a id="sym-2076899"></a>

## asio::experimental::detail::co_composed_state::complete

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 483 · function

```
co_composed_completion<Args...> asio::experimental::detail::co_composed_state::complete(Args &&...args)
```

Границы Ctags · строки 483–484

```
484 Вызывает declval<Handler>()(std::forward<Args>(args)...)
```

<a id="sym-2076900"></a>

## asio::experimental::detail::co_composed_state::handler

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 489 · function

```
const Handler & asio::experimental::detail::co_composed_state::handler() const
```

Границы Ctags · строки 489–492

```
491 Возвращает handler_
```

<a id="sym-2076901"></a>

## asio::experimental::detail::co_composed_handler_cancellation::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 519 · function

```
cancellation_slot_type asio::experimental::detail::co_composed_handler_cancellation::get_cancellation_slot() const
```

AST · строки 519–524

```
521 Возвращает static_cast< const co_composed_handler_base<Executors, Handler, Return>*>( this)->promise().state().get_cancellation_slot()
```

<a id="sym-2076902"></a>

## asio::experimental::detail::co_composed_handler_base::co_composed_handler_base

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 542 · function

```
asio::experimental::detail::co_composed_handler_base::co_composed_handler_base(co_composed_promise<Executors,Handler,Return> & p)
```

AST · строки 542–546

```
544 Инициализирует — : p_(&p)
545 Пустое тело функции.
```

<a id="sym-2076903"></a>

## asio::experimental::detail::co_composed_handler_base::co_composed_handler_base

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 548 · function

```
asio::experimental::detail::co_composed_handler_base::co_composed_handler_base(co_composed_handler_base && other)
```

AST · строки 548–551

```
549 Инициализирует — : p_(std::exchange(other.p_, nullptr))
550 Пустое тело функции.
```

<a id="sym-2076904"></a>

## asio::experimental::detail::co_composed_handler_base::~co_composed_handler_base

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 553 · function

```
asio::experimental::detail::co_composed_handler_base::~co_composed_handler_base()
```

AST · строки 553–557

```
555 Если (p_)
555   Операция — [[unlikely]] p_->destroy();
```

<a id="sym-2076905"></a>

## asio::experimental::detail::co_composed_handler_base::promise

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 559 · function

```
co_composed_promise<Executors,Handler,Return> & asio::experimental::detail::co_composed_handler_base::promise() const
```

Границы Ctags · строки 559–562

```
561 Возвращает *p_
```

<a id="sym-2076906"></a>

## asio::experimental::detail::co_composed_handler_base::resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 565 · function

```
void asio::experimental::detail::co_composed_handler_base::resume(void * result)
```

AST · строки 565–571

```
567 Объявляет — co_composed_on_suspend on_suspend{};
568 Вызывает std::exchange(p_, nullptr)->resume(p_, result, on_suspend)
569 Если (on_suspend.fn_)
570   Вызывает on_suspend.fn_(on_suspend.arg_)
```

<a id="sym-2076907"></a>

## asio::experimental::detail::co_composed_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 593 · function

```
void asio::experimental::detail::co_composed_handler::operator ()(T &&...args)
```

AST · строки 593–597

```
595 Объявляет — result_type result(std::forward<T>(args)...);
596 Вызывает this->resume(&result)
```

<a id="sym-2076908"></a>

## asio::experimental::detail::co_composed_handler::on_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 599 · function

```
auto asio::experimental::detail::co_composed_handler::on_resume(void * result)
```

AST · строки 599–608

```
601 Объявляет — auto& args = *static_cast<result_type*>(result);
602 Если (sizeof...(Args) == 0)
603   Завершает вызов без значения
604 Иначе
604   Если (sizeof...(Args) == 1)
605     Возвращает std::move(std::get<0>(args))
606   Иначе
607     Возвращает std::move(args)
```

<a id="sym-2076909"></a>

## asio::experimental::detail::co_composed_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 625 · function

```
void asio::experimental::detail::co_composed_handler::operator ()(const asio::error_code & ec,T &&...args)
```

AST · строки 625–629

```
627 Объявляет — result_type result(ec, args_type(std::forward<T>(args)...));
628 Вызывает this->resume(&result)
```

<a id="sym-2076910"></a>

## asio::experimental::detail::co_composed_handler::on_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 631 · function

```
auto asio::experimental::detail::co_composed_handler::on_resume(void * result)
```

AST · строки 631–641

```
633 Объявляет — auto& [ec, args] = *static_cast<result_type*>(result);
634 Вызывает throw_error(ec)
635 Если (sizeof...(Args) == 0)
636   Завершает вызов без значения
637 Иначе
637   Если (sizeof...(Args) == 1)
638     Возвращает std::move(std::get<0>(args))
639   Иначе
640     Возвращает std::move(args)
```

<a id="sym-2076911"></a>

## asio::experimental::detail::co_composed_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 658 · function

```
void asio::experimental::detail::co_composed_handler::operator ()(std::exception_ptr ex,T &&...args)
```

AST · строки 658–662

```
660 Объявляет — result_type result(std::move(ex), args_type(std::forward<T>(args)...));
661 Вызывает this->resume(&result)
```

<a id="sym-2076912"></a>

## asio::experimental::detail::co_composed_handler::on_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 664 · function

```
auto asio::experimental::detail::co_composed_handler::on_resume(void * result)
```

AST · строки 664–675

```
666 Объявляет — auto& [ex, args] = *static_cast<result_type*>(result);
667 Если (ex)
668   Вызывает std::rethrow_exception(ex)
669 Если (sizeof...(Args) == 0)
670   Завершает вызов без значения
671 Иначе
671   Если (sizeof...(Args) == 1)
672     Возвращает std::move(std::get<0>(args))
673   Иначе
674     Возвращает std::move(args)
```

<a id="sym-2076913"></a>

## asio::experimental::detail::co_composed_promise_return_overload::return_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 708 · function

```
void asio::experimental::detail::co_composed_promise_return_overload::return_value(std::tuple<Args...> && value)
```

AST · строки 708–731

```
710 Объявляет — derived_type& promise = *static_cast<derived_type*>(this);
711 Записывает в promise.state().return_value_ значение std::move(value)
712 Вызывает promise.state().work_.reset()
713 Записывает в promise.state().on_suspend_->arg_ значение this
714 Записывает в promise.state().on_suspend_->fn_ значение [](void* p) { auto& promise = *static_cast<derived_type*>(p); co_composed_handler_base<Executors, Handler, Return> composed_handler(promise); Handler handler(std::move(promise.state().handler_)); return_type result( std::move(std::get<return_type>(promise.state().return_value_))); co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler)); std::apply(std::move(handler), std::move(result)); }
```

<a id="sym-2076914"></a>

## asio::experimental::detail::co_composed_promise_return_overload::return_value::__anonca5024650402

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 716 · function

```
asio::experimental::detail::co_composed_promise_return_overload::return_value::__anonca5024650402(void* p)
```

Лямбда AST · строки 716–730

```
715 Захват лямбды — []
717 Объявляет — auto& promise = *static_cast<derived_type*>(p);
719 Объявляет — co_composed_handler_base<Executors, Handler, Return> composed_handler(promise);
722 Объявляет — Handler handler(std::move(promise.state().handler_));
723 Объявляет — return_type result( std::move(std::get<return_type>(promise.state().return_value_)));
726 Вызывает co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler))
729 Вызывает std::apply(std::move(handler), std::move(result))
```

<a id="sym-2076915"></a>

## asio::experimental::detail::co_composed_promise_return::final_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 741 · function

```
auto asio::experimental::detail::co_composed_promise_return::final_suspend()
```

Возвращает результат suspend_always без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–744

```
743 Возвращает suspend_always()
```

<a id="sym-2076916"></a>

## asio::experimental::detail::co_composed_promise::operator new

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 760 · function

```
void * asio::experimental::detail::co_composed_promise::operator new(std::size_t size,co_composed_state<Executors,Handler,Return> & state,Args &&...)
```

AST · строки 760–773

```
763 Объявляет — block_allocator_type allocator( (get_associated_allocator)(state.handler_, recycling_allocator<void>()));
767 Объявляет — block* base_ptr = std::allocator_traits<block_allocator_type>::allocate( allocator, blocks(sizeof(allocator_type)) + blocks(size));
770 Операция — new (static_cast<void*>(base_ptr)) allocator_type(std::move(allocator))
772 Возвращает base_ptr + blocks(sizeof(allocator_type))
```

<a id="sym-2076917"></a>

## asio::experimental::detail::co_composed_promise::operator new

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 776 · function

```
void * asio::experimental::detail::co_composed_promise::operator new(std::size_t size,C &&,co_composed_state<Executors,Handler,Return> & state,Args &&...)
```

AST · строки 776–780

```
779 Возвращает co_composed_promise::operator new(size, state)
```

<a id="sym-2076918"></a>

## asio::experimental::detail::co_composed_promise::operator delete

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 782 · function

```
void asio::experimental::detail::co_composed_promise::operator delete(void * ptr,std::size_t size)
```

AST · строки 782–794

```
784 Объявляет — block* base_ptr = static_cast<block*>(ptr) - blocks(sizeof(allocator_type));
786 Объявляет — allocator_type* allocator_ptr = std::launder( static_cast<allocator_type*>(static_cast<void*>(base_ptr)));
789 Объявляет — block_allocator_type block_allocator(std::move(*allocator_ptr));
790 Вызывает allocator_ptr->~allocator_type()
792 Вызывает std::allocator_traits<block_allocator_type>::deallocate(block_allocator, base_ptr, blocks(sizeof(allocator_type)) + blocks(size))
```

<a id="sym-2076919"></a>

## asio::experimental::detail::co_composed_promise::co_composed_promise

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 797 · function

```
asio::experimental::detail::co_composed_promise::co_composed_promise(co_composed_state<Executors,Handler,Return> & state,Args &&...)
```

AST · строки 797–801

```
799 Инициализирует — : state_(state)
800 Пустое тело функции.
```

<a id="sym-2076920"></a>

## asio::experimental::detail::co_composed_promise::co_composed_promise

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 804 · function

```
asio::experimental::detail::co_composed_promise::co_composed_promise(C &&,co_composed_state<Executors,Handler,Return> & state,Args &&...)
```

AST · строки 804–808

```
806 Инициализирует — : state_(state)
807 Пустое тело функции.
```

<a id="sym-2076921"></a>

## asio::experimental::detail::co_composed_promise::destroy

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 810 · function

```
void asio::experimental::detail::co_composed_promise::destroy()
```

AST · строки 810–813

```
812 Вызывает coroutine_handle<co_composed_promise>::from_promise(*this).destroy()
```

<a id="sym-2076922"></a>

## asio::experimental::detail::co_composed_promise::resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 815 · function

```
void asio::experimental::detail::co_composed_promise::resume(co_composed_promise * & owner,void * result,co_composed_on_suspend & on_suspend)
```

AST · строки 815–823

```
818 Записывает в state_.on_suspend_ значение &on_suspend
819 Вызывает state_.clear_cancellation_slot()
820 Записывает в owner_ значение &owner
821 Записывает в result_ значение result
822 Вызывает coroutine_handle<co_composed_promise>::from_promise(*this).resume()
```

<a id="sym-2076923"></a>

## asio::experimental::detail::co_composed_promise::state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 825 · function

```
co_composed_state<Executors,Handler,Return> & asio::experimental::detail::co_composed_promise::state()
```

Границы Ctags · строки 825–828

```
827 Возвращает state_
```

<a id="sym-2076924"></a>

## asio::experimental::detail::co_composed_promise::get_return_object

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 830 · function

```
void asio::experimental::detail::co_composed_promise::get_return_object()
```

AST · строки 830–832

```
831 Пустое тело функции.
```

<a id="sym-2076925"></a>

## asio::experimental::detail::co_composed_promise::initial_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 834 · function

```
auto asio::experimental::detail::co_composed_promise::initial_suspend()
```

Возвращает результат suspend_never без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 834–837

```
836 Возвращает suspend_never()
```

<a id="sym-2076926"></a>

## asio::experimental::detail::co_composed_promise::unhandled_exception

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 839 · function

```
void asio::experimental::detail::co_composed_promise::unhandled_exception()
```

AST · строки 839–844

```
841 Если (owner_)
842   Записывает в *owner_ значение this
843 Выбрасывает исключение — throw;
```

<a id="sym-2076927"></a>

## asio::experimental::detail::co_composed_promise::await_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 847 · function

```
auto asio::experimental::detail::co_composed_promise::await_transform(Op && op,asio::detail::source_location location=asio::detail::source_location::current ())
```

Границы Ctags с фрагментами · строки 847–929

```
856 Вложенное определение — class [[nodiscard]] awaitable
881 Вложенное определение — void await_suspend(coroutine_handle<co_composed_promise>)
905 Вложенное определение — auto await_resume()
911 Операция — private: Op&& op_;
913 Объявляет — co_composed_promise& promise_;
914 Ветка препроцессора — #if defined(ASIO_ENABLE_HANDLER_TRACKING)
915   Ветка препроцессора — # if defined(ASIO_HAS_SOURCE_LOCATION)
916     Объявляет — asio::detail::source_location location_;
```

<a id="sym-2076928"></a>

## asio::experimental::detail::co_composed_promise::await_transform::awaitable::awaitable

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 859 · function

```
asio::experimental::detail::co_composed_promise::await_transform::awaitable::awaitable(Op && op,co_composed_promise & promise,const asio::detail::source_location & location)
```

Границы Ctags · строки 859–874

```
873 Пустое тело функции.
```

<a id="sym-2076929"></a>

## asio::experimental::detail::co_composed_promise::await_transform::awaitable::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 876 · function

```
bool asio::experimental::detail::co_composed_promise::await_transform::awaitable::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 876–879

```
878 Возвращает false
```

<a id="sym-2076930"></a>

## asio::experimental::detail::co_composed_promise::await_transform::awaitable::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 881 · function

```
void asio::experimental::detail::co_composed_promise::await_transform::awaitable::await_suspend(coroutine_handle<co_composed_promise>)
```

AST · строки 881–903

```
883 Если (promise_.state_.check_for_cancellation_on_suspend(promise_))
885   Записывает в promise_.state_.on_suspend_->arg_ значение this
886   Записывает в promise_.state_.on_suspend_->fn_ значение [](void* p) { #if defined(ASIO_ENABLE_HANDLER_TRACKING) # if defined(ASIO_HAS_SOURCE_LOCATION) ASIO_HANDLER_LOCATION(( static_cast<awaitable*>(p)->location_.file_name(), static_cast<awaitable*>(p)->location_.line(), static_cast<awaitable*>(p)->location_.function_name())); # endif // defined(ASIO_HAS_SOURCE_LOCATION) #endif // defined(ASIO_ENABLE_HANDLER_TRACKING) std::forward<Op>(static_cast<awaitable*>(p)->op_)( co_composed_handler<Executors, Handler, Return, completion_signature_of_t<Op>>( static_cast<awaitable*>(p)->promise_)); }
```

<a id="sym-2076931"></a>

## asio::experimental::detail::co_composed_promise::await_transform::awaitable::await_suspend::__anonca5024650502

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 888 · function

```
asio::experimental::detail::co_composed_promise::await_transform::awaitable::await_suspend::__anonca5024650502(void* p)
```

Лямбда AST · строки 888–901

```
887 Захват лямбды — []
889 Ветка препроцессора — #if defined(ASIO_ENABLE_HANDLER_TRACKING)
890   Ветка препроцессора — # if defined(ASIO_HAS_SOURCE_LOCATION)
891     Вызывает ASIO_HANDLER_LOCATION(( static_cast<awaitable*>(p)->location_.file_name(), static_cast<awaitable*>(p)->location_.line(), static_cast<awaitable*>(p)->location_.function_name()))
897 Вызывает std::forward<Op>(static_cast<awaitable*>(p)->op_)( co_composed_handler<Executors, Handler, Return, completion_signature_of_t<Op>>( static_cast<awaitable*>(p)->promise_))
```

<a id="sym-2076932"></a>

## asio::experimental::detail::co_composed_promise::await_transform::awaitable::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 905 · function

```
auto asio::experimental::detail::co_composed_promise::await_transform::awaitable::await_resume()
```

AST · строки 905–909

```
907 Возвращает co_composed_handler<Executors, Handler, Return, completion_signature_of_t<Op>>::on_resume(promise_.result_)
```

<a id="sym-2076933"></a>

## asio::experimental::detail::co_composed_promise::yield_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 932 · function

```
auto asio::experimental::detail::co_composed_promise::yield_value(co_composed_completion<Args...> && result)
```

AST · строки 932–982

```
934 Операция — class [[nodiscard]] awaitable { public: awaitable(co_composed_completion<Args...>&& result, co_composed_promise& promise) : result_(std::move(result)), promise_(promise) { } constexpr bool await_ready() const noexcept { return false; } void await_suspend(coroutine_handle<co_composed_promise>) { promise_.state_.work_.reset(); promise_.state_.on_suspend_->arg_ = this; promise_.state_.on_suspend_->fn_ = [](void* p) { awaitable& a = *static_cast<awaitable*>(p); co_composed_handler_base<Executors, Handler, Return> composed_handler(a.promise_); Handler handler(std::move(a.promise_.state_.handler_)); std::tuple<decay_t<Args>...> result( std::move(static_cast<std::tuple<Args&&...>>(a.result_))); co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler)); std::apply(std::move(handler), std::move(result)); }; } void await_resume() noexcept { } private: co_composed_completion<Args...> result_; co_composed_promise& promise_; }
981 Возвращает awaitable{std::move(result), *this}
```

<a id="sym-2076934"></a>

## asio::experimental::detail::co_composed_promise::yield_value::awaitable::awaitable

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 937 · function

```
asio::experimental::detail::co_composed_promise::yield_value::awaitable::awaitable(co_composed_completion<Args...> && result,co_composed_promise & promise)
```

AST · строки 937–942

```
939 Инициализирует — : result_(std::move(result)), promise_(promise)
941 Пустое тело функции.
```

<a id="sym-2076935"></a>

## asio::experimental::detail::co_composed_promise::yield_value::awaitable::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 944 · function

```
bool asio::experimental::detail::co_composed_promise::yield_value::awaitable::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 944–947

```
946 Возвращает false
```

<a id="sym-2076936"></a>

## asio::experimental::detail::co_composed_promise::yield_value::awaitable::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 949 · function

```
void asio::experimental::detail::co_composed_promise::yield_value::awaitable::await_suspend(coroutine_handle<co_composed_promise>)
```

AST · строки 949–970

```
951 Вызывает promise_.state_.work_.reset()
952 Записывает в promise_.state_.on_suspend_->arg_ значение this
953 Записывает в promise_.state_.on_suspend_->fn_ значение [](void* p) { awaitable& a = *static_cast<awaitable*>(p); co_composed_handler_base<Executors, Handler, Return> composed_handler(a.promise_); Handler handler(std::move(a.promise_.state_.handler_)); std::tuple<decay_t<Args>...> result( std::move(static_cast<std::tuple<Args&&...>>(a.result_))); co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler)); std::apply(std::move(handler), std::move(result)); }
```

<a id="sym-2076937"></a>

## asio::experimental::detail::co_composed_promise::yield_value::awaitable::await_suspend::__anonca5024650602

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 955 · function

```
asio::experimental::detail::co_composed_promise::yield_value::awaitable::await_suspend::__anonca5024650602(void* p)
```

Лямбда AST · строки 955–969

```
954 Захват лямбды — []
956 Объявляет — awaitable& a = *static_cast<awaitable*>(p);
958 Объявляет — co_composed_handler_base<Executors, Handler, Return> composed_handler(a.promise_);
961 Объявляет — Handler handler(std::move(a.promise_.state_.handler_));
962 Объявляет — std::tuple<decay_t<Args>...> result( std::move(static_cast<std::tuple<Args&&...>>(a.result_)));
965 Вызывает co_composed_handler_base<Executors, Handler, Return>(std::move(composed_handler))
968 Вызывает std::apply(std::move(handler), std::move(result))
```

<a id="sym-2076938"></a>

## asio::experimental::detail::co_composed_promise::yield_value::awaitable::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 972 · function

```
void asio::experimental::detail::co_composed_promise::yield_value::awaitable::await_resume()
```

AST · строки 972–974

```
973 Пустое тело функции.
```

<a id="sym-2076939"></a>

## asio::experimental::detail::co_composed_promise::blocks

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 998 · function

```
std::size_t asio::experimental::detail::co_composed_promise::blocks(std::size_t size)
```

AST · строки 998–1001

```
1000 Возвращает (size + sizeof(block) - 1) / sizeof(block)
```

<a id="sym-2076940"></a>

## asio::experimental::detail::initiate_co_composed::initiate_co_composed

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 1015 · function

```
asio::experimental::detail::initiate_co_composed::initiate_co_composed(I && impl,composed_io_executors<Executors> && executors)
```

AST · строки 1015–1019

```
1016 Инициализирует — : implementation_(std::forward<I>(impl)), executors_(std::move(executors))
1018 Пустое тело функции.
```

<a id="sym-2076941"></a>

## asio::experimental::detail::initiate_co_composed::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 1021 · function

```
executor_type asio::experimental::detail::initiate_co_composed::get_executor() const
```

AST · строки 1021–1024

```
1023 Возвращает executors_.head_
```

<a id="sym-2076942"></a>

## asio::experimental::detail::initiate_co_composed::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 1027 · function

```
void asio::experimental::detail::initiate_co_composed::operator ()(Handler && handler,InitArgs &&...init_args) const
```

AST · строки 1027–1038

```
1029 Операция — using handler_type = decay_t<Handler>;
1030 Операция — using returns_type = co_composed_returns<Signatures...>;
1031 Объявляет — co_composed_on_suspend on_suspend{};
1032 Вызывает implementation_( co_composed_state<Executors, handler_type, returns_type>( executors_, std::forward<Handler>(handler), on_suspend), std::forward<InitArgs>(init_args)...)
1036 Если (on_suspend.fn_)
1037   Вызывает on_suspend.fn_(on_suspend.arg_)
```

<a id="sym-2076943"></a>

## asio::experimental::detail::initiate_co_composed::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 1041 · function

```
void asio::experimental::detail::initiate_co_composed::operator ()(Handler && handler,InitArgs &&...init_args)
```

AST · строки 1041–1052

```
1043 Операция — using handler_type = decay_t<Handler>;
1044 Операция — using returns_type = co_composed_returns<Signatures...>;
1045 Объявляет — co_composed_on_suspend on_suspend{};
1046 Вызывает std::move(implementation_)( co_composed_state<Executors, handler_type, returns_type>( std::move(executors_), std::forward<Handler>(handler), on_suspend), std::forward<InitArgs>(init_args)...)
1050 Если (on_suspend.fn_)
1051   Вызывает on_suspend.fn_(on_suspend.arg_)
```

<a id="sym-2076944"></a>

## asio::experimental::detail::make_initiate_co_composed

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 1061 · function

```
initiate_co_composed<Implementation,Executors,Signatures...> asio::experimental::detail::make_initiate_co_composed(Implementation && implementation,composed_io_executors<Executors> && executors)
```

AST · строки 1061–1067

```
1064 Возвращает initiate_co_composed< decay_t<Implementation>, Executors, Signatures...>( std::forward<Implementation>(implementation), std::move(executors))
```

<a id="sym-2076945"></a>

## asio::experimental::co_composed

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 1073 · function

```
auto asio::experimental::co_composed(Implementation && implementation,IoObjectsOrExecutors &&...io_objects_or_executors)
```

AST · строки 1073–1082

```
1076 Возвращает detail::make_initiate_co_composed<Signatures...>( std::forward<Implementation>(implementation), detail::make_composed_io_executors( detail::get_composed_io_executor( std::forward<IoObjectsOrExecutors>( io_objects_or_executors))...))
```

<a id="sym-2076946"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 1097 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const experimental::detail::co_composed_handler<Executors,Handler,Return,Signature> & h)
```

AST · строки 1097–1103

```
1101 Возвращает Associator<Handler, DefaultCandidate>::get( h.promise().state().handler())
```

<a id="sym-2076947"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/co_composed.hpp, строка 1105 · function

```
auto asio::associator::get(const experimental::detail::co_composed_handler<Executors,Handler,Return,Signature> & h,const DefaultCandidate & c)
```

AST · строки 1105–1115

```
1113 Возвращает Associator<Handler, DefaultCandidate>::get( h.promise().state().handler(), c)
```

<a id="sym-2076948"></a>

## asio::experimental::detail::coro_cancellation_source::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 42 · function

```
void asio::experimental::detail::coro_cancellation_source::reset_cancellation_state()
```

AST · строки 42–45

```
44 Записывает в state значение cancellation_state(slot)
```

<a id="sym-2076949"></a>

## asio::experimental::detail::coro_cancellation_source::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 48 · function

```
void asio::experimental::detail::coro_cancellation_source::reset_cancellation_state(Filter && filter)
```

AST · строки 48–51

```
50 Записывает в state значение cancellation_state(slot, static_cast<Filter&&>(filter))
```

<a id="sym-2076950"></a>

## asio::experimental::detail::coro_cancellation_source::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 54 · function

```
void asio::experimental::detail::coro_cancellation_source::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 54–60

```
57 Записывает в state значение cancellation_state(slot, static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
```

<a id="sym-2076951"></a>

## asio::experimental::detail::coro_cancellation_source::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 62 · function

```
bool asio::experimental::detail::coro_cancellation_source::throw_if_cancelled() const
```

AST · строки 62–65

```
64 Возвращает throw_if_cancelled_
```

<a id="sym-2076952"></a>

## asio::experimental::detail::coro_cancellation_source::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 67 · function

```
void asio::experimental::detail::coro_cancellation_source::throw_if_cancelled(bool value)
```

Выполняет присваивание throw_if_cancelled_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в throw_if_cancelled_ значение value
```

<a id="sym-2076953"></a>

## asio::experimental::detail::coro_error::invalid

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 101 · function

```
asio::error_code asio::experimental::detail::coro_error::invalid()
```

AST · строки 101–104

```
103 Возвращает asio::error::fault
```

<a id="sym-2076954"></a>

## asio::experimental::detail::coro_error::cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 106 · function

```
asio::error_code asio::experimental::detail::coro_error::cancelled()
```

AST · строки 106–109

```
108 Возвращает asio::error::operation_aborted
```

<a id="sym-2076955"></a>

## asio::experimental::detail::coro_error::interrupted

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 111 · function

```
asio::error_code asio::experimental::detail::coro_error::interrupted()
```

AST · строки 111–114

```
113 Возвращает asio::error::interrupted
```

<a id="sym-2076956"></a>

## asio::experimental::detail::coro_error::done

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 116 · function

```
asio::error_code asio::experimental::detail::coro_error::done()
```

AST · строки 116–119

```
118 Возвращает asio::error::broken_pipe
```

<a id="sym-2076957"></a>

## asio::experimental::detail::coro_error::invalid

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 125 · function

```
std::exception_ptr asio::experimental::detail::coro_error::invalid()
```

AST · строки 125–130

```
127 Возвращает std::make_exception_ptr( asio::system_error( coro_error<asio::error_code>::invalid()))
```

<a id="sym-2076958"></a>

## asio::experimental::detail::coro_error::cancelled

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 132 · function

```
std::exception_ptr asio::experimental::detail::coro_error::cancelled()
```

AST · строки 132–137

```
134 Возвращает std::make_exception_ptr( asio::system_error( coro_error<asio::error_code>::cancelled()))
```

<a id="sym-2076959"></a>

## asio::experimental::detail::coro_error::interrupted

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 139 · function

```
std::exception_ptr asio::experimental::detail::coro_error::interrupted()
```

AST · строки 139–144

```
141 Возвращает std::make_exception_ptr( asio::system_error( coro_error<asio::error_code>::interrupted()))
```

<a id="sym-2076960"></a>

## asio::experimental::detail::coro_error::done

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 146 · function

```
std::exception_ptr asio::experimental::detail::coro_error::done()
```

AST · строки 146–151

```
148 Возвращает std::make_exception_ptr( asio::system_error( coro_error<asio::error_code>::done()))
```

<a id="sym-2076961"></a>

## asio::experimental::detail::coro_with_arg::awaitable_t::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 166 · function

```
bool asio::experimental::detail::coro_with_arg::awaitable_t::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-2076962"></a>

## asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 169 · function

```
coroutine_handle<> asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend(coroutine_handle<coro_promise<Y,R,E,A>> h)
```

AST · строки 169–241

```
172 Объявляет — auto& hp = h.promise();
174 Если (!coro_promise<Y, R, E, A>::is_noexcept)
176   Если ((hp.cancel->state.cancelled() != cancellation_type::none) && hp.cancel->throw_if_cancelled_)
179     Вызывает asio::detail::throw_error( asio::error::operation_aborted, "coro-cancelled")
184 Если (hp.get_executor() == coro.get_executor())
186   Записывает в coro.coro_->awaited_from значение h
187   Вызывает coro.coro_->reset_error()
188   Записывает в coro.coro_->input_ значение std::move(value)
189   Записывает в coro.coro_->cancel значение hp.cancel
190   Возвращает coro.coro_->get_handle()
192 Иначе
194   Записывает в coro.coro_->awaited_from значение dispatch_coroutine( asio::prefer(hp.get_executor(), execution::outstanding_work.tracked), [h]() mutable { h.resume(); }).handle
200   Вызывает coro.coro_->reset_error()
201   Записывает в coro.coro_->input_ значение std::move(value)
203   Операция — struct cancel_handler { using src = std::pair<cancellation_signal, detail::coro_cancellation_source>; std::shared_ptr<src> st = std::make_shared<src>(); cancel_handler(E e, coro_t& coro) : e(e), coro_(coro.coro_) { st->second.state = cancellation_state(st->second.slot = st->first.slot()); } E e; typename coro_t::promise_type* coro_; void operator()(cancellation_type ct) { asio::dispatch(e, [ct, st = st]() mutable { auto & [sig, state] = *st; sig.emit(ct); }); } }
229   Если (hp.cancel->state.slot().is_connected())
231     Вызывает hp.cancel->state.slot().template emplace<cancel_handler>( coro.get_executor(), coro)
235   Объявляет — auto hh = detail::coroutine_handle< typename coro_t::promise_type>::from_promise(*coro.coro_);
238   Возвращает dispatch_coroutine( coro.coro_->get_executor(), [hh]() mutable { hh.resume(); }).handle
```

<a id="sym-2076963"></a>

## asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::__anon3e0d8c8d0102

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 198 · function

```
asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::__anon3e0d8c8d0102()
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — [h]
198 Вызывает h.resume()
```

<a id="sym-2076964"></a>

## asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::cancel_handler::cancel_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 210 · function

```
asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::cancel_handler::cancel_handler(E e,coro_t & coro)
```

AST · строки 210–214

```
210 Инициализирует — : e(e), coro_(coro.coro_)
212 Записывает в st->second.state значение cancellation_state(st->second.slot = st->first.slot())
```

<a id="sym-2076965"></a>

## asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::cancel_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 219 · function

```
void asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::cancel_handler::operator ()(cancellation_type ct)
```

AST · строки 219–226

```
221 Вызывает asio::dispatch(e, [ct, st = st]() mutable { auto & [sig, state] = *st; sig.emit(ct); })
```

<a id="sym-2076966"></a>

## asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::cancel_handler::operator ()::__anon3e0d8c8d0202

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 222 · function

```
asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::cancel_handler::operator ()::__anon3e0d8c8d0202()
```

Лямбда AST · строки 222–225

```
221 Захват лямбды — [ct, st = st]
223 Объявляет — auto & [sig, state] = *st;
224 Вызывает sig.emit(ct)
```

<a id="sym-2076967"></a>

## asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::__anon3e0d8c8d0302

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 239 · function

```
asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::__anon3e0d8c8d0302()
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [hh]
239 Вызывает hh.resume()
```

<a id="sym-2076968"></a>

## asio::experimental::detail::coro_with_arg::awaitable_t::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 243 · function

```
coro_t::result_type asio::experimental::detail::coro_with_arg::awaitable_t::await_resume()
```

AST · строки 243–248

```
245 Записывает в coro.coro_->cancel значение nullptr
246 Вызывает coro.coro_->rethrow_if()
247 Возвращает std::move(coro.coro_->result_)
```

<a id="sym-2076969"></a>

## asio::experimental::detail::coro_with_arg::async_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 252 · function

```
auto asio::experimental::detail::coro_with_arg::async_resume(CompletionToken && token)
```

AST · строки 252–256

```
254 Возвращает coro.async_resume(std::move(value), std::forward<CompletionToken>(token))
```

<a id="sym-2076970"></a>

## asio::experimental::detail::coro_with_arg::operator co_await

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 258 · function

```
auto asio::experimental::detail::coro_with_arg::operator co_await()
```

AST · строки 258–261

```
260 Возвращает awaitable_t{std::move(value), coro}
```

<a id="sym-2076971"></a>

## asio::experimental::detail::coro_promise_error::reset_error

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 272 · function

```
void asio::experimental::detail::coro_promise_error::reset_error()
```

AST · строки 272–275

```
274 Записывает в error_ значение std::exception_ptr{}
```

<a id="sym-2076972"></a>

## asio::experimental::detail::coro_promise_error::unhandled_exception

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 277 · function

```
void asio::experimental::detail::coro_promise_error::unhandled_exception()
```

AST · строки 277–280

```
279 Записывает в error_ значение std::current_exception()
```

<a id="sym-2076973"></a>

## asio::experimental::detail::coro_promise_error::rethrow_if

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 282 · function

```
void asio::experimental::detail::coro_promise_error::rethrow_if()
```

AST · строки 282–286

```
284 Если (error_)
285   Вызывает std::rethrow_exception(error_)
```

<a id="sym-2076974"></a>

## asio::experimental::detail::coro_promise_error::reset_error

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 304 · function

```
void asio::experimental::detail::coro_promise_error::reset_error()
```

AST · строки 304–306

```
305 Пустое тело функции.
```

<a id="sym-2076975"></a>

## asio::experimental::detail::coro_promise_error::unhandled_exception

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 308 · function

```
void asio::experimental::detail::coro_promise_error::unhandled_exception()
```

AST · строки 308–311

```
310 Выбрасывает исключение — throw;
```

<a id="sym-2076976"></a>

## asio::experimental::detail::coro_promise_error::rethrow_if

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 313 · function

```
void asio::experimental::detail::coro_promise_error::rethrow_if()
```

AST · строки 313–315

```
314 Пустое тело функции.
```

<a id="sym-2076977"></a>

## asio::experimental::detail::yield_input::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 330 · function

```
bool asio::experimental::detail::yield_input::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 330–333

```
332 Возвращает false
```

<a id="sym-2076978"></a>

## asio::experimental::detail::yield_input::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 336 · function

```
coroutine_handle<> asio::experimental::detail::yield_input::await_suspend(coroutine_handle<U>)
```

AST · строки 336–339

```
338 Возвращает std::exchange(awaited_from, noop_coroutine())
```

<a id="sym-2076979"></a>

## asio::experimental::detail::yield_input::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 341 · function

```
T asio::experimental::detail::yield_input::await_resume() const
```

Возвращает результат std::move с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает std::move(value)
```

<a id="sym-2076980"></a>

## asio::experimental::detail::yield_input::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 352 · function

```
bool asio::experimental::detail::yield_input::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 352–355

```
354 Возвращает false
```

<a id="sym-2076981"></a>

## asio::experimental::detail::yield_input::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 357 · function

```
auto asio::experimental::detail::yield_input::await_suspend(coroutine_handle<>)
```

AST · строки 357–360

```
359 Возвращает std::exchange(awaited_from, noop_coroutine())
```

<a id="sym-2076982"></a>

## asio::experimental::detail::yield_input::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 362 · function

```
void asio::experimental::detail::yield_input::await_resume() const
```

AST · строки 362–364

```
363 Пустое тело функции.
```

<a id="sym-2076983"></a>

## asio::experimental::detail::coro_awaited_from::final_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 371 · function

```
auto asio::experimental::detail::coro_awaited_from::final_suspend()
```

AST · строки 371–393

```
373 Операция — struct suspendor { coroutine_handle<> awaited_from; constexpr static bool await_ready() noexcept { return false; } auto await_suspend(coroutine_handle<>) noexcept { return std::exchange(awaited_from, noop_coroutine()); } constexpr static void await_resume() noexcept { } }
392 Возвращает suspendor{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-2076984"></a>

## asio::experimental::detail::coro_awaited_from::final_suspend::suspendor::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 377 · function

```
bool asio::experimental::detail::coro_awaited_from::final_suspend::suspendor::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 377–380

```
379 Возвращает false
```

<a id="sym-2076985"></a>

## asio::experimental::detail::coro_awaited_from::final_suspend::suspendor::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 382 · function

```
auto asio::experimental::detail::coro_awaited_from::final_suspend::suspendor::await_suspend(coroutine_handle<>)
```

AST · строки 382–385

```
384 Возвращает std::exchange(awaited_from, noop_coroutine())
```

<a id="sym-2076986"></a>

## asio::experimental::detail::coro_awaited_from::final_suspend::suspendor::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 387 · function

```
void asio::experimental::detail::coro_awaited_from::final_suspend::suspendor::await_resume()
```

AST · строки 387–389

```
388 Пустое тело функции.
```

<a id="sym-2076987"></a>

## asio::experimental::detail::coro_awaited_from::~coro_awaited_from

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 395 · function

```
asio::experimental::detail::coro_awaited_from::~coro_awaited_from()
```

Передаёт управление awaited_from.resume без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает awaited_from.resume()
```

<a id="sym-2076988"></a>

## asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 409 · function

```
auto asio::experimental::detail::coro_promise_exchange::yield_value(Yield && y)
```

AST · строки 409–414

```
411 Записывает в result_ значение std::move(y)
412 Возвращает yield_input<Input>{std::move(input_), std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-2076989"></a>

## asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 416 · function

```
auto asio::experimental::detail::coro_promise_exchange::yield_value(const Yield & y)
```

AST · строки 416–421

```
418 Записывает в result_ значение y
419 Возвращает yield_input<Input>{std::move(input_), std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-2076990"></a>

## asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 423 · function

```
void asio::experimental::detail::coro_promise_exchange::return_value(const Return & r)
```

Выполняет присваивание result_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 423–426

```
425 Записывает в result_ значение r
```

<a id="sym-2076991"></a>

## asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 428 · function

```
void asio::experimental::detail::coro_promise_exchange::return_value(Return && r)
```

AST · строки 428–431

```
430 Записывает в result_ значение std::move(r)
```

<a id="sym-2076992"></a>

## asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 441 · function

```
auto asio::experimental::detail::coro_promise_exchange::yield_value(const YieldReturn & y)
```

AST · строки 441–445

```
443 Записывает в result_ значение y
444 Возвращает yield_input<void>{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-2076993"></a>

## asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 447 · function

```
auto asio::experimental::detail::coro_promise_exchange::yield_value(YieldReturn && y)
```

AST · строки 447–451

```
449 Записывает в result_ значение std::move(y)
450 Возвращает yield_input<void>{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-2076994"></a>

## asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 453 · function

```
void asio::experimental::detail::coro_promise_exchange::return_value(const YieldReturn & r)
```

Выполняет присваивание result_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 453–456

```
455 Записывает в result_ значение r
```

<a id="sym-2076995"></a>

## asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 458 · function

```
void asio::experimental::detail::coro_promise_exchange::return_value(YieldReturn && r)
```

AST · строки 458–461

```
460 Записывает в result_ значение std::move(r)
```

<a id="sym-2076996"></a>

## asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 471 · function

```
auto asio::experimental::detail::coro_promise_exchange::yield_value(const Yield & y)
```

AST · строки 471–475

```
473 Вызывает result_.template emplace<0>(y)
474 Возвращает yield_input<void>{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-2076997"></a>

## asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 477 · function

```
auto asio::experimental::detail::coro_promise_exchange::yield_value(Yield && y)
```

AST · строки 477–481

```
479 Вызывает result_.template emplace<0>(std::move(y))
480 Возвращает yield_input<void>{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-2076998"></a>

## asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 483 · function

```
void asio::experimental::detail::coro_promise_exchange::return_value(const Return & r)
```

AST · строки 483–486

```
485 Вызывает result_.template emplace<1>(r)
```

<a id="sym-2076999"></a>

## asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 488 · function

```
void asio::experimental::detail::coro_promise_exchange::return_value(Return && r)
```

AST · строки 488–491

```
490 Вызывает result_.template emplace<1>(std::move(r))
```

<a id="sym-2077000"></a>

## asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 502 · function

```
auto asio::experimental::detail::coro_promise_exchange::yield_value(Yield && y)
```

AST · строки 502–507

```
504 Записывает в result_ значение std::move(y)
505 Возвращает yield_input<Input>{input_, std::exchange(awaited_from, noop_coroutine())}
```

