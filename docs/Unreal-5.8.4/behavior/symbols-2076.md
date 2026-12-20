# Записи 2075001–2076000

[По модулям](README.md) · [Предыдущий том](symbols-2075.md) · [Следующий том](symbols-2077.md)

<a id="sym-2075001"></a>

## asio::detail::null_event::maybe_unlock_and_signal_one

Source/ThirdParty/asio/1.30.2/asio/detail/null_event.hpp, строка 66 · function

```
bool asio::detail::null_event::maybe_unlock_and_signal_one(Lock &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–69

```
68 Возвращает false
```

<a id="sym-2075002"></a>

## asio::detail::null_event::clear

Source/ThirdParty/asio/1.30.2/asio/detail/null_event.hpp, строка 73 · function

```
void asio::detail::null_event::clear(Lock &)
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-2075003"></a>

## asio::detail::null_event::wait

Source/ThirdParty/asio/1.30.2/asio/detail/null_event.hpp, строка 79 · function

```
void asio::detail::null_event::wait(Lock &)
```

Передаёт управление do_wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает do_wait()
```

<a id="sym-2075004"></a>

## asio::detail::null_event::wait_for_usec

Source/ThirdParty/asio/1.30.2/asio/detail/null_event.hpp, строка 86 · function

```
bool asio::detail::null_event::wait_for_usec(Lock &,long usec)
```

AST · строки 86–90

```
88 Вызывает do_wait_for_usec(usec)
89 Возвращает true
```

<a id="sym-2075005"></a>

## asio::detail::null_event::do_wait

Source/ThirdParty/asio/1.30.2/asio/detail/null_event.hpp, строка 93 · prototype

```
ASIO_DECL void asio::detail::null_event::do_wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 81](symbols-2076.md#sym-2075003)

<a id="sym-2075006"></a>

## asio::detail::null_event::do_wait_for_usec

Source/ThirdParty/asio/1.30.2/asio/detail/null_event.hpp, строка 94 · prototype

```
ASIO_DECL void asio::detail::null_event::do_wait_for_usec(long usec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 88](symbols-2076.md#sym-2075004)

<a id="sym-2075007"></a>

## asio::detail::null_fenced_block::null_fenced_block

Source/ThirdParty/asio/1.30.2/asio/detail/null_fenced_block.hpp, строка 32 · function

```
asio::detail::null_fenced_block::null_fenced_block(half_or_full_t)
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-2075008"></a>

## asio::detail::null_fenced_block::~null_fenced_block

Source/ThirdParty/asio/1.30.2/asio/detail/null_fenced_block.hpp, строка 37 · function

```
asio::detail::null_fenced_block::~null_fenced_block()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-2075009"></a>

## asio::detail::null_global_impl::null_global_impl

Source/ThirdParty/asio/1.30.2/asio/detail/null_global.hpp, строка 28 · function

```
asio::detail::null_global_impl::null_global_impl()
```

AST · строки 28–31

```
29 Инициализирует — : ptr_(0)
30 Пустое тело функции.
```

<a id="sym-2075010"></a>

## asio::detail::null_global_impl::~null_global_impl

Source/ThirdParty/asio/1.30.2/asio/detail/null_global.hpp, строка 34 · function

```
asio::detail::null_global_impl::~null_global_impl()
```

AST · строки 34–37

```
36 Операция — delete ptr_
```

<a id="sym-2075011"></a>

## asio::detail::null_global

Source/ThirdParty/asio/1.30.2/asio/detail/null_global.hpp, строка 47 · function

```
T & asio::detail::null_global()
```

Границы Ctags · строки 47–52

```
49 Если (null_global_impl<T>::instance_.ptr_ == 0)
50   Записывает в null_global_impl<T>::instance_.ptr_ значение new T
51 Возвращает *null_global_impl<T>::instance_.ptr_
```

<a id="sym-2075012"></a>

## asio::detail::null_mutex::null_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/null_mutex.hpp, строка 35 · function

```
asio::detail::null_mutex::null_mutex()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-2075013"></a>

## asio::detail::null_mutex::~null_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/null_mutex.hpp, строка 40 · function

```
asio::detail::null_mutex::~null_mutex()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-2075014"></a>

## asio::detail::null_mutex::lock

Source/ThirdParty/asio/1.30.2/asio/detail/null_mutex.hpp, строка 45 · function

```
void asio::detail::null_mutex::lock()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-2075015"></a>

## asio::detail::null_mutex::unlock

Source/ThirdParty/asio/1.30.2/asio/detail/null_mutex.hpp, строка 50 · function

```
void asio::detail::null_mutex::unlock()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-2075016"></a>

## asio::detail::null_reactor::null_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/null_reactor.hpp, строка 43 · function

```
asio::detail::null_reactor::null_reactor(asio::execution_context & ctx)
```

AST · строки 43–46

```
44 Инициализирует — : execution_context_service_base<null_reactor>(ctx)
45 Пустое тело функции.
```

<a id="sym-2075017"></a>

## asio::detail::null_reactor::~null_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/null_reactor.hpp, строка 49 · function

```
asio::detail::null_reactor::~null_reactor()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-2075018"></a>

## asio::detail::null_reactor::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/null_reactor.hpp, строка 54 · function

```
void asio::detail::null_reactor::init_task()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-2075019"></a>

## asio::detail::null_reactor::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/null_reactor.hpp, строка 59 · function

```
void asio::detail::null_reactor::shutdown()
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-2075020"></a>

## asio::detail::null_reactor::run

Source/ThirdParty/asio/1.30.2/asio/detail/null_reactor.hpp, строка 64 · function

```
void asio::detail::null_reactor::run(long,op_queue<scheduler_operation> &)
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-2075021"></a>

## asio::detail::null_reactor::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/null_reactor.hpp, строка 69 · function

```
void asio::detail::null_reactor::interrupt()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-2075022"></a>

## asio::detail::null_signal_blocker::null_signal_blocker

Source/ThirdParty/asio/1.30.2/asio/detail/null_signal_blocker.hpp, строка 38 · function

```
asio::detail::null_signal_blocker::null_signal_blocker()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-2075023"></a>

## asio::detail::null_signal_blocker::~null_signal_blocker

Source/ThirdParty/asio/1.30.2/asio/detail/null_signal_blocker.hpp, строка 43 · function

```
asio::detail::null_signal_blocker::~null_signal_blocker()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-2075024"></a>

## asio::detail::null_signal_blocker::block

Source/ThirdParty/asio/1.30.2/asio/detail/null_signal_blocker.hpp, строка 48 · function

```
void asio::detail::null_signal_blocker::block()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-2075025"></a>

## asio::detail::null_signal_blocker::unblock

Source/ThirdParty/asio/1.30.2/asio/detail/null_signal_blocker.hpp, строка 53 · function

```
void asio::detail::null_signal_blocker::unblock()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-2075026"></a>

## asio::detail::null_socket_service::null_socket_service

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 54 · function

```
asio::detail::null_socket_service::null_socket_service(execution_context & context)
```

AST · строки 54–57

```
55 Инициализирует — : execution_context_service_base<null_socket_service<Protocol>>(context)
56 Пустое тело функции.
```

<a id="sym-2075027"></a>

## asio::detail::null_socket_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 60 · function

```
void asio::detail::null_socket_service::shutdown()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-2075028"></a>

## asio::detail::null_socket_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 65 · function

```
void asio::detail::null_socket_service::construct(implementation_type &)
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-2075029"></a>

## asio::detail::null_socket_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 70 · function

```
void asio::detail::null_socket_service::move_construct(implementation_type &,implementation_type &)
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-2075030"></a>

## asio::detail::null_socket_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 75 · function

```
void asio::detail::null_socket_service::move_assign(implementation_type &,null_socket_service &,implementation_type &)
```

AST · строки 75–78

```
77 Пустое тело функции.
```

<a id="sym-2075031"></a>

## asio::detail::null_socket_service::converting_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 82 · function

```
void asio::detail::null_socket_service::converting_move_construct(implementation_type &,null_socket_service<Protocol1> &,typename null_socket_service<Protocol1>::implementation_type &)
```

AST · строки 82–86

```
85 Пустое тело функции.
```

<a id="sym-2075032"></a>

## asio::detail::null_socket_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 89 · function

```
void asio::detail::null_socket_service::destroy(implementation_type &)
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-2075033"></a>

## asio::detail::null_socket_service::open

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 94 · function

```
asio::error_code asio::detail::null_socket_service::open(implementation_type &,const protocol_type &,asio::error_code & ec)
```

AST · строки 94–99

```
97 Записывает в ec значение asio::error::operation_not_supported
98 Возвращает ec
```

<a id="sym-2075034"></a>

## asio::detail::null_socket_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 102 · function

```
asio::error_code asio::detail::null_socket_service::assign(implementation_type &,const protocol_type &,const native_handle_type &,asio::error_code & ec)
```

AST · строки 102–107

```
105 Записывает в ec значение asio::error::operation_not_supported
106 Возвращает ec
```

<a id="sym-2075035"></a>

## asio::detail::null_socket_service::is_open

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 110 · function

```
bool asio::detail::null_socket_service::is_open(const implementation_type &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–113

```
112 Возвращает false
```

<a id="sym-2075036"></a>

## asio::detail::null_socket_service::close

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 116 · function

```
asio::error_code asio::detail::null_socket_service::close(implementation_type &,asio::error_code & ec)
```

AST · строки 116–121

```
119 Записывает в ec значение asio::error::operation_not_supported
120 Возвращает ec
```

<a id="sym-2075037"></a>

## asio::detail::null_socket_service::release

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 124 · function

```
native_handle_type asio::detail::null_socket_service::release(implementation_type &,asio::error_code & ec)
```

AST · строки 124–129

```
127 Записывает в ec значение asio::error::operation_not_supported
128 Возвращает 0
```

<a id="sym-2075038"></a>

## asio::detail::null_socket_service::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 132 · function

```
native_handle_type asio::detail::null_socket_service::native_handle(implementation_type &)
```

AST · строки 132–135

```
134 Возвращает 0
```

<a id="sym-2075039"></a>

## asio::detail::null_socket_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 138 · function

```
asio::error_code asio::detail::null_socket_service::cancel(implementation_type &,asio::error_code & ec)
```

AST · строки 138–143

```
141 Записывает в ec значение asio::error::operation_not_supported
142 Возвращает ec
```

<a id="sym-2075040"></a>

## asio::detail::null_socket_service::at_mark

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 146 · function

```
bool asio::detail::null_socket_service::at_mark(const implementation_type &,asio::error_code & ec) const
```

AST · строки 146–151

```
149 Записывает в ec значение asio::error::operation_not_supported
150 Возвращает false
```

<a id="sym-2075041"></a>

## asio::detail::null_socket_service::available

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 154 · function

```
std::size_t asio::detail::null_socket_service::available(const implementation_type &,asio::error_code & ec) const
```

AST · строки 154–159

```
157 Записывает в ec значение asio::error::operation_not_supported
158 Возвращает 0
```

<a id="sym-2075042"></a>

## asio::detail::null_socket_service::listen

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 162 · function

```
asio::error_code asio::detail::null_socket_service::listen(implementation_type &,int,asio::error_code & ec)
```

AST · строки 162–167

```
165 Записывает в ec значение asio::error::operation_not_supported
166 Возвращает ec
```

<a id="sym-2075043"></a>

## asio::detail::null_socket_service::io_control

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 171 · function

```
asio::error_code asio::detail::null_socket_service::io_control(implementation_type &,IO_Control_Command &,asio::error_code & ec)
```

AST · строки 171–176

```
174 Записывает в ec значение asio::error::operation_not_supported
175 Возвращает ec
```

<a id="sym-2075044"></a>

## asio::detail::null_socket_service::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 179 · function

```
bool asio::detail::null_socket_service::non_blocking(const implementation_type &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–182

```
181 Возвращает false
```

<a id="sym-2075045"></a>

## asio::detail::null_socket_service::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 185 · function

```
asio::error_code asio::detail::null_socket_service::non_blocking(implementation_type &,bool,asio::error_code & ec)
```

AST · строки 185–190

```
188 Записывает в ec значение asio::error::operation_not_supported
189 Возвращает ec
```

<a id="sym-2075046"></a>

## asio::detail::null_socket_service::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 193 · function

```
bool asio::detail::null_socket_service::native_non_blocking(const implementation_type &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 193–196

```
195 Возвращает false
```

<a id="sym-2075047"></a>

## asio::detail::null_socket_service::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 199 · function

```
asio::error_code asio::detail::null_socket_service::native_non_blocking(implementation_type &,bool,asio::error_code & ec)
```

AST · строки 199–204

```
202 Записывает в ec значение asio::error::operation_not_supported
203 Возвращает ec
```

<a id="sym-2075048"></a>

## asio::detail::null_socket_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 207 · function

```
asio::error_code asio::detail::null_socket_service::shutdown(implementation_type &,socket_base::shutdown_type,asio::error_code & ec)
```

AST · строки 207–212

```
210 Записывает в ec значение asio::error::operation_not_supported
211 Возвращает ec
```

<a id="sym-2075049"></a>

## asio::detail::null_socket_service::bind

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 215 · function

```
asio::error_code asio::detail::null_socket_service::bind(implementation_type &,const endpoint_type &,asio::error_code & ec)
```

AST · строки 215–220

```
218 Записывает в ec значение asio::error::operation_not_supported
219 Возвращает ec
```

<a id="sym-2075050"></a>

## asio::detail::null_socket_service::set_option

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 224 · function

```
asio::error_code asio::detail::null_socket_service::set_option(implementation_type &,const Option &,asio::error_code & ec)
```

AST · строки 224–229

```
227 Записывает в ec значение asio::error::operation_not_supported
228 Возвращает ec
```

<a id="sym-2075051"></a>

## asio::detail::null_socket_service::get_option

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 233 · function

```
asio::error_code asio::detail::null_socket_service::get_option(const implementation_type &,Option &,asio::error_code & ec) const
```

AST · строки 233–238

```
236 Записывает в ec значение asio::error::operation_not_supported
237 Возвращает ec
```

<a id="sym-2075052"></a>

## asio::detail::null_socket_service::local_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 241 · function

```
endpoint_type asio::detail::null_socket_service::local_endpoint(const implementation_type &,asio::error_code & ec) const
```

AST · строки 241–246

```
244 Записывает в ec значение asio::error::operation_not_supported
245 Возвращает endpoint_type()
```

<a id="sym-2075053"></a>

## asio::detail::null_socket_service::remote_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 249 · function

```
endpoint_type asio::detail::null_socket_service::remote_endpoint(const implementation_type &,asio::error_code & ec) const
```

AST · строки 249–254

```
252 Записывает в ec значение asio::error::operation_not_supported
253 Возвращает endpoint_type()
```

<a id="sym-2075054"></a>

## asio::detail::null_socket_service::send

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 258 · function

```
std::size_t asio::detail::null_socket_service::send(implementation_type &,const ConstBufferSequence &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 258–263

```
261 Записывает в ec значение asio::error::operation_not_supported
262 Возвращает 0
```

<a id="sym-2075055"></a>

## asio::detail::null_socket_service::send

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 266 · function

```
std::size_t asio::detail::null_socket_service::send(implementation_type &,const null_buffers &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 266–271

```
269 Записывает в ec значение asio::error::operation_not_supported
270 Возвращает 0
```

<a id="sym-2075056"></a>

## asio::detail::null_socket_service::async_send

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 276 · function

```
void asio::detail::null_socket_service::async_send(implementation_type &,const ConstBufferSequence &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 276–283

```
279 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
280 Объявляет — const std::size_t bytes_transferred = 0;
281 Вызывает asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-2075057"></a>

## asio::detail::null_socket_service::async_send

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 287 · function

```
void asio::detail::null_socket_service::async_send(implementation_type &,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 287–294

```
290 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
291 Объявляет — const std::size_t bytes_transferred = 0;
292 Вызывает asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-2075058"></a>

## asio::detail::null_socket_service::receive

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 298 · function

```
std::size_t asio::detail::null_socket_service::receive(implementation_type &,const MutableBufferSequence &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 298–303

```
301 Записывает в ec значение asio::error::operation_not_supported
302 Возвращает 0
```

<a id="sym-2075059"></a>

## asio::detail::null_socket_service::receive

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 306 · function

```
std::size_t asio::detail::null_socket_service::receive(implementation_type &,const null_buffers &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 306–311

```
309 Записывает в ec значение asio::error::operation_not_supported
310 Возвращает 0
```

<a id="sym-2075060"></a>

## asio::detail::null_socket_service::async_receive

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 317 · function

```
void asio::detail::null_socket_service::async_receive(implementation_type &,const MutableBufferSequence &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 317–324

```
320 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
321 Объявляет — const std::size_t bytes_transferred = 0;
322 Вызывает asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-2075061"></a>

## asio::detail::null_socket_service::async_receive

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 328 · function

```
void asio::detail::null_socket_service::async_receive(implementation_type &,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 328–335

```
331 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
332 Объявляет — const std::size_t bytes_transferred = 0;
333 Вызывает asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-2075062"></a>

## asio::detail::null_socket_service::receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 340 · function

```
std::size_t asio::detail::null_socket_service::receive_with_flags(implementation_type &,const MutableBufferSequence &,socket_base::message_flags,socket_base::message_flags &,asio::error_code & ec)
```

AST · строки 340–346

```
344 Записывает в ec значение asio::error::operation_not_supported
345 Возвращает 0
```

<a id="sym-2075063"></a>

## asio::detail::null_socket_service::receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 349 · function

```
std::size_t asio::detail::null_socket_service::receive_with_flags(implementation_type &,const null_buffers &,socket_base::message_flags,socket_base::message_flags &,asio::error_code & ec)
```

AST · строки 349–355

```
353 Записывает в ec значение asio::error::operation_not_supported
354 Возвращает 0
```

<a id="sym-2075064"></a>

## asio::detail::null_socket_service::async_receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 361 · function

```
void asio::detail::null_socket_service::async_receive_with_flags(implementation_type &,const MutableBufferSequence &,socket_base::message_flags,socket_base::message_flags &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 361–369

```
365 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
366 Объявляет — const std::size_t bytes_transferred = 0;
367 Вызывает asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-2075065"></a>

## asio::detail::null_socket_service::async_receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 373 · function

```
void asio::detail::null_socket_service::async_receive_with_flags(implementation_type &,const null_buffers &,socket_base::message_flags,socket_base::message_flags &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 373–381

```
377 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
378 Объявляет — const std::size_t bytes_transferred = 0;
379 Вызывает asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-2075066"></a>

## asio::detail::null_socket_service::send_to

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 386 · function

```
std::size_t asio::detail::null_socket_service::send_to(implementation_type &,const ConstBufferSequence &,const endpoint_type &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 386–392

```
390 Записывает в ec значение asio::error::operation_not_supported
391 Возвращает 0
```

<a id="sym-2075067"></a>

## asio::detail::null_socket_service::send_to

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 395 · function

```
std::size_t asio::detail::null_socket_service::send_to(implementation_type &,const null_buffers &,const endpoint_type &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 395–401

```
399 Записывает в ec значение asio::error::operation_not_supported
400 Возвращает 0
```

<a id="sym-2075068"></a>

## asio::detail::null_socket_service::async_send_to

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 406 · function

```
void asio::detail::null_socket_service::async_send_to(implementation_type &,const ConstBufferSequence &,const endpoint_type &,socket_base::message_flags,Handler & handler)
```

AST · строки 406–414

```
410 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
411 Объявляет — const std::size_t bytes_transferred = 0;
412 Вызывает asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-2075069"></a>

## asio::detail::null_socket_service::async_send_to

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 418 · function

```
void asio::detail::null_socket_service::async_send_to(implementation_type &,const null_buffers &,const endpoint_type &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 418–426

```
422 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
423 Объявляет — const std::size_t bytes_transferred = 0;
424 Вызывает asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-2075070"></a>

## asio::detail::null_socket_service::receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 431 · function

```
std::size_t asio::detail::null_socket_service::receive_from(implementation_type &,const MutableBufferSequence &,endpoint_type &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 431–437

```
435 Записывает в ec значение asio::error::operation_not_supported
436 Возвращает 0
```

<a id="sym-2075071"></a>

## asio::detail::null_socket_service::receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 440 · function

```
std::size_t asio::detail::null_socket_service::receive_from(implementation_type &,const null_buffers &,endpoint_type &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 440–446

```
444 Записывает в ec значение asio::error::operation_not_supported
445 Возвращает 0
```

<a id="sym-2075072"></a>

## asio::detail::null_socket_service::async_receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 453 · function

```
void asio::detail::null_socket_service::async_receive_from(implementation_type &,const MutableBufferSequence &,endpoint_type &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 453–461

```
457 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
458 Объявляет — const std::size_t bytes_transferred = 0;
459 Вызывает asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-2075073"></a>

## asio::detail::null_socket_service::async_receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 465 · function

```
void asio::detail::null_socket_service::async_receive_from(implementation_type &,const null_buffers &,endpoint_type &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 465–473

```
469 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
470 Объявляет — const std::size_t bytes_transferred = 0;
471 Вызывает asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-2075074"></a>

## asio::detail::null_socket_service::accept

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 477 · function

```
asio::error_code asio::detail::null_socket_service::accept(implementation_type &,Socket &,endpoint_type *,asio::error_code & ec)
```

AST · строки 477–482

```
480 Записывает в ec значение asio::error::operation_not_supported
481 Возвращает ec
```

<a id="sym-2075075"></a>

## asio::detail::null_socket_service::async_accept

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 487 · function

```
void asio::detail::null_socket_service::async_accept(implementation_type &,Socket &,endpoint_type *,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 487–492

```
490 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
491 Вызывает asio::post(io_ex, detail::bind_handler(handler, ec))
```

<a id="sym-2075076"></a>

## asio::detail::null_socket_service::connect

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 495 · function

```
asio::error_code asio::detail::null_socket_service::connect(implementation_type &,const endpoint_type &,asio::error_code & ec)
```

AST · строки 495–500

```
498 Записывает в ec значение asio::error::operation_not_supported
499 Возвращает ec
```

<a id="sym-2075077"></a>

## asio::detail::null_socket_service::async_connect

Source/ThirdParty/asio/1.30.2/asio/detail/null_socket_service.hpp, строка 504 · function

```
void asio::detail::null_socket_service::async_connect(implementation_type &,const endpoint_type &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 504–509

```
507 Объявляет — asio::error_code ec = asio::error::operation_not_supported;
508 Вызывает asio::post(io_ex, detail::bind_handler(handler, ec))
```

<a id="sym-2075078"></a>

## asio::detail::null_static_mutex::init

Source/ThirdParty/asio/1.30.2/asio/detail/null_static_mutex.hpp, строка 34 · function

```
void asio::detail::null_static_mutex::init()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-2075079"></a>

## asio::detail::null_static_mutex::lock

Source/ThirdParty/asio/1.30.2/asio/detail/null_static_mutex.hpp, строка 39 · function

```
void asio::detail::null_static_mutex::lock()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-2075080"></a>

## asio::detail::null_static_mutex::unlock

Source/ThirdParty/asio/1.30.2/asio/detail/null_static_mutex.hpp, строка 44 · function

```
void asio::detail::null_static_mutex::unlock()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-2075081"></a>

## asio::detail::null_thread::null_thread

Source/ThirdParty/asio/1.30.2/asio/detail/null_thread.hpp, строка 37 · function

```
asio::detail::null_thread::null_thread(Function,unsigned int=0)
```

Передаёт управление asio::detail::throw_error с аргументами  asio::error::operation_not_supported, "thread". Сам вызов записан как отдельная инструкция.

AST · строки 37–41

```
39 Вызывает asio::detail::throw_error( asio::error::operation_not_supported, "thread")
```

<a id="sym-2075082"></a>

## asio::detail::null_thread::~null_thread

Source/ThirdParty/asio/1.30.2/asio/detail/null_thread.hpp, строка 44 · function

```
asio::detail::null_thread::~null_thread()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-2075083"></a>

## asio::detail::null_thread::join

Source/ThirdParty/asio/1.30.2/asio/detail/null_thread.hpp, строка 49 · function

```
void asio::detail::null_thread::join()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-2075084"></a>

## asio::detail::null_thread::hardware_concurrency

Source/ThirdParty/asio/1.30.2/asio/detail/null_thread.hpp, строка 54 · function

```
std::size_t asio::detail::null_thread::hardware_concurrency()
```

AST · строки 54–57

```
56 Возвращает 1
```

<a id="sym-2075085"></a>

## asio::detail::null_tss_ptr::null_tss_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/null_tss_ptr.hpp, строка 35 · function

```
asio::detail::null_tss_ptr::null_tss_ptr()
```

AST · строки 35–38

```
36 Инициализирует — : value_(0)
37 Пустое тело функции.
```

<a id="sym-2075086"></a>

## asio::detail::null_tss_ptr::~null_tss_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/null_tss_ptr.hpp, строка 41 · function

```
asio::detail::null_tss_ptr::~null_tss_ptr()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-2075087"></a>

## asio::detail::null_tss_ptr::operator T*

Source/ThirdParty/asio/1.30.2/asio/detail/null_tss_ptr.hpp, строка 46 · function

```
asio::detail::null_tss_ptr::operator T*() const
```

Границы Ctags · строки 46–49

```
48 Возвращает value_
```

<a id="sym-2075088"></a>

## asio::detail::null_tss_ptr::operator =

Source/ThirdParty/asio/1.30.2/asio/detail/null_tss_ptr.hpp, строка 52 · function

```
void asio::detail::null_tss_ptr::operator =(T * value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в value_ значение value
```

<a id="sym-2075089"></a>

## asio::detail::object_pool_access::create

Source/ThirdParty/asio/1.30.2/asio/detail/object_pool.hpp, строка 32 · function

```
Object * asio::detail::object_pool_access::create()
```

AST · строки 32–35

```
34 Возвращает new Object
```

<a id="sym-2075090"></a>

## asio::detail::object_pool_access::create

Source/ThirdParty/asio/1.30.2/asio/detail/object_pool.hpp, строка 38 · function

```
Object * asio::detail::object_pool_access::create(Arg arg)
```

AST · строки 38–41

```
40 Возвращает new Object(arg)
```

<a id="sym-2075091"></a>

## asio::detail::object_pool_access::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/object_pool.hpp, строка 44 · function

```
void asio::detail::object_pool_access::destroy(Object * o)
```

AST · строки 44–47

```
46 Операция — delete o
```

<a id="sym-2075092"></a>

## asio::detail::object_pool_access::next

Source/ThirdParty/asio/1.30.2/asio/detail/object_pool.hpp, строка 50 · function

```
Object * & asio::detail::object_pool_access::next(Object * o)
```

Границы Ctags · строки 50–53

```
52 Возвращает o->next_
```

<a id="sym-2075093"></a>

## asio::detail::object_pool_access::prev

Source/ThirdParty/asio/1.30.2/asio/detail/object_pool.hpp, строка 56 · function

```
Object * & asio::detail::object_pool_access::prev(Object * o)
```

Границы Ctags · строки 56–59

```
58 Возвращает o->prev_
```

<a id="sym-2075094"></a>

## asio::detail::object_pool::object_pool

Source/ThirdParty/asio/1.30.2/asio/detail/object_pool.hpp, строка 68 · function

```
asio::detail::object_pool::object_pool()
```

AST · строки 68–72

```
69 Инициализирует — : live_list_(0), free_list_(0)
71 Пустое тело функции.
```

<a id="sym-2075095"></a>

## asio::detail::object_pool::~object_pool

Source/ThirdParty/asio/1.30.2/asio/detail/object_pool.hpp, строка 75 · function

```
asio::detail::object_pool::~object_pool()
```

AST · строки 75–79

```
77 Вызывает destroy_list(live_list_)
78 Вызывает destroy_list(free_list_)
```

<a id="sym-2075096"></a>

## asio::detail::object_pool::first

Source/ThirdParty/asio/1.30.2/asio/detail/object_pool.hpp, строка 82 · function

```
Object * asio::detail::object_pool::first()
```

AST · строки 82–85

```
84 Возвращает live_list_
```

<a id="sym-2075097"></a>

## asio::detail::object_pool::alloc

Source/ThirdParty/asio/1.30.2/asio/detail/object_pool.hpp, строка 88 · function

```
Object * asio::detail::object_pool::alloc()
```

AST · строки 88–103

```
90 Объявляет — Object* o = free_list_;
91 Если (o)
92   Записывает в free_list_ значение object_pool_access::next(free_list_)
93 Иначе
94   Записывает в o значение object_pool_access::create<Object>()
96 Записывает в object_pool_access::next(o) значение live_list_
97 Вложенное определение — object_pool_access::prev(o) = 0;
98 Если (live_list_)
99   Записывает в object_pool_access::prev(live_list_) значение o
100 Записывает в live_list_ значение o
102 Возвращает o
```

<a id="sym-2075098"></a>

## asio::detail::object_pool::alloc

Source/ThirdParty/asio/1.30.2/asio/detail/object_pool.hpp, строка 107 · function

```
Object * asio::detail::object_pool::alloc(Arg arg)
```

AST · строки 107–122

```
109 Объявляет — Object* o = free_list_;
110 Если (o)
111   Записывает в free_list_ значение object_pool_access::next(free_list_)
112 Иначе
113   Записывает в o значение object_pool_access::create<Object>(arg)
115 Записывает в object_pool_access::next(o) значение live_list_
116 Вложенное определение — object_pool_access::prev(o) = 0;
117 Если (live_list_)
118   Записывает в object_pool_access::prev(live_list_) значение o
119 Записывает в live_list_ значение o
121 Возвращает o
```

<a id="sym-2075099"></a>

## asio::detail::object_pool::free

Source/ThirdParty/asio/1.30.2/asio/detail/object_pool.hpp, строка 125 · function

```
void asio::detail::object_pool::free(Object * o)
```

AST · строки 125–145

```
127 Если (live_list_ == o)
128   Записывает в live_list_ значение object_pool_access::next(o)
130 Если (object_pool_access::prev(o))
132   Записывает в object_pool_access::next(object_pool_access::prev(o)) значение object_pool_access::next(o)
136 Если (object_pool_access::next(o))
138   Записывает в object_pool_access::prev(object_pool_access::next(o)) значение object_pool_access::prev(o)
142 Записывает в object_pool_access::next(o) значение free_list_
143 Вложенное определение — object_pool_access::prev(o) = 0;
144 Записывает в free_list_ значение o
```

<a id="sym-2075100"></a>

## asio::detail::object_pool::destroy_list

Source/ThirdParty/asio/1.30.2/asio/detail/object_pool.hpp, строка 149 · function

```
void asio::detail::object_pool::destroy_list(Object * list)
```

AST · строки 149–157

```
151 Цикл с условием — while (list)
153   Объявляет — Object* o = list;
154   Записывает в list значение object_pool_access::next(o)
155   Вызывает object_pool_access::destroy(o)
```

<a id="sym-2075101"></a>

## asio::detail::op_queue_access::next

Source/ThirdParty/asio/1.30.2/asio/detail/op_queue.hpp, строка 32 · function

```
Operation * asio::detail::op_queue_access::next(Operation * o)
```

AST · строки 32–35

```
34 Возвращает static_cast<Operation*>(o->next_)
```

<a id="sym-2075102"></a>

## asio::detail::op_queue_access::next

Source/ThirdParty/asio/1.30.2/asio/detail/op_queue.hpp, строка 38 · function

```
void asio::detail::op_queue_access::next(Operation1 * & o1,Operation2 * o2)
```

Выполняет присваивание o1->next_ из o2. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в o1->next_ значение o2
```

<a id="sym-2075103"></a>

## asio::detail::op_queue_access::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/op_queue.hpp, строка 44 · function

```
void asio::detail::op_queue_access::destroy(Operation * o)
```

Передаёт управление o->destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает o->destroy()
```

<a id="sym-2075104"></a>

## asio::detail::op_queue_access::front

Source/ThirdParty/asio/1.30.2/asio/detail/op_queue.hpp, строка 50 · function

```
Operation * & asio::detail::op_queue_access::front(op_queue<Operation> & q)
```

Границы Ctags · строки 50–53

```
52 Возвращает q.front_
```

<a id="sym-2075105"></a>

## asio::detail::op_queue_access::back

Source/ThirdParty/asio/1.30.2/asio/detail/op_queue.hpp, строка 56 · function

```
Operation * & asio::detail::op_queue_access::back(op_queue<Operation> & q)
```

Границы Ctags · строки 56–59

```
58 Возвращает q.back_
```

<a id="sym-2075106"></a>

## asio::detail::op_queue::op_queue

Source/ThirdParty/asio/1.30.2/asio/detail/op_queue.hpp, строка 68 · function

```
asio::detail::op_queue::op_queue()
```

AST · строки 68–72

```
69 Инициализирует — : front_(0), back_(0)
71 Пустое тело функции.
```

<a id="sym-2075107"></a>

## asio::detail::op_queue::~op_queue

Source/ThirdParty/asio/1.30.2/asio/detail/op_queue.hpp, строка 75 · function

```
asio::detail::op_queue::~op_queue()
```

AST · строки 75–82

```
77 Цикл с условием — while (Operation* op = front_)
79   Вызывает pop()
80   Вызывает op_queue_access::destroy(op)
```

<a id="sym-2075108"></a>

## asio::detail::op_queue::front

Source/ThirdParty/asio/1.30.2/asio/detail/op_queue.hpp, строка 85 · function

```
Operation * asio::detail::op_queue::front()
```

AST · строки 85–88

```
87 Возвращает front_
```

<a id="sym-2075109"></a>

## asio::detail::op_queue::pop

Source/ThirdParty/asio/1.30.2/asio/detail/op_queue.hpp, строка 91 · function

```
void asio::detail::op_queue::pop()
```

AST · строки 91–101

```
93 Если (front_)
95   Объявляет — Operation* tmp = front_;
96   Записывает в front_ значение op_queue_access::next(front_)
97   Если (front_ == 0)
98     Записывает в back_ значение 0
99   Вызывает op_queue_access::next(tmp, static_cast<Operation*>(0))
```

<a id="sym-2075110"></a>

## asio::detail::op_queue::push

Source/ThirdParty/asio/1.30.2/asio/detail/op_queue.hpp, строка 104 · function

```
void asio::detail::op_queue::push(Operation * h)
```

AST · строки 104–116

```
106 Вызывает op_queue_access::next(h, static_cast<Operation*>(0))
107 Если (back_)
109   Вызывает op_queue_access::next(back_, h)
110   Записывает в back_ значение h
112 Иначе
114   Записывает в front_ значение back_ = h
```

<a id="sym-2075111"></a>

## asio::detail::op_queue::push

Source/ThirdParty/asio/1.30.2/asio/detail/op_queue.hpp, строка 121 · function

```
void asio::detail::op_queue::push(op_queue<OtherOperation> & q)
```

AST · строки 121–133

```
123 Если (Operation* other_front = op_queue_access::front(q))
125   Если (back_)
126     Вызывает op_queue_access::next(back_, other_front)
127   Иначе
128     Записывает в front_ значение other_front
129   Записывает в back_ значение op_queue_access::back(q)
130   Вложенное определение — op_queue_access::front(q) = 0;
131   Вложенное определение — op_queue_access::back(q) = 0;
```

<a id="sym-2075112"></a>

## asio::detail::op_queue::empty

Source/ThirdParty/asio/1.30.2/asio/detail/op_queue.hpp, строка 136 · function

```
bool asio::detail::op_queue::empty() const
```

Результат определяет оператор == для левого операнда front_ и правого операнда 0.

AST · строки 136–139

```
138 Возвращает front_ == 0
```

<a id="sym-2075113"></a>

## asio::detail::op_queue::is_enqueued

Source/ThirdParty/asio/1.30.2/asio/detail/op_queue.hpp, строка 142 · function

```
bool asio::detail::op_queue::is_enqueued(Operation * o) const
```

AST · строки 142–145

```
144 Возвращает op_queue_access::next(o) != 0 || back_ == o
```

<a id="sym-2075114"></a>

## asio::detail::pipe_select_interrupter::pipe_select_interrupter

Source/ThirdParty/asio/1.30.2/asio/detail/pipe_select_interrupter.hpp, строка 35 · prototype

```
ASIO_DECL asio::detail::pipe_select_interrupter::pipe_select_interrupter()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075115"></a>

## asio::detail::pipe_select_interrupter::~pipe_select_interrupter

Source/ThirdParty/asio/1.30.2/asio/detail/pipe_select_interrupter.hpp, строка 38 · prototype

```
ASIO_DECL asio::detail::pipe_select_interrupter::~pipe_select_interrupter()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2075116"></a>

## asio::detail::pipe_select_interrupter::recreate

Source/ThirdParty/asio/1.30.2/asio/detail/pipe_select_interrupter.hpp, строка 41 · prototype

```
ASIO_DECL void asio::detail::pipe_select_interrupter::recreate()
```

Комментарий исходника

```
Recreate the interrupter's descriptors. Used after a fork.
```

<a id="sym-2075117"></a>

## asio::detail::pipe_select_interrupter::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/pipe_select_interrupter.hpp, строка 44 · prototype

```
ASIO_DECL void asio::detail::pipe_select_interrupter::interrupt()
```

Комментарий исходника

```
Interrupt the select call.
```

<a id="sym-2075118"></a>

## asio::detail::pipe_select_interrupter::reset

Source/ThirdParty/asio/1.30.2/asio/detail/pipe_select_interrupter.hpp, строка 47 · prototype

```
ASIO_DECL bool asio::detail::pipe_select_interrupter::reset()
```

Комментарий исходника

```
Reset the select interrupter. Returns true if the reset was successful.
```

<a id="sym-2075119"></a>

## asio::detail::pipe_select_interrupter::read_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/pipe_select_interrupter.hpp, строка 50 · function

```
int asio::detail::pipe_select_interrupter::read_descriptor() const
```

AST · строки 50–53

```
52 Возвращает read_descriptor_
```

<a id="sym-2075120"></a>

## asio::detail::pipe_select_interrupter::open_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/pipe_select_interrupter.hpp, строка 57 · prototype

```
ASIO_DECL void asio::detail::pipe_select_interrupter::open_descriptors()
```

Комментарий исходника

```
Open the descriptors. Throws on error.
```

<a id="sym-2075121"></a>

## asio::detail::pipe_select_interrupter::close_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/pipe_select_interrupter.hpp, строка 60 · prototype

```
ASIO_DECL void asio::detail::pipe_select_interrupter::close_descriptors()
```

Комментарий исходника

```
Close the descriptors.
```

<a id="sym-2075122"></a>

## asio::detail::posix_event::posix_event

Source/ThirdParty/asio/1.30.2/asio/detail/posix_event.hpp, строка 37 · prototype

```
ASIO_DECL asio::detail::posix_event::posix_event()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075123"></a>

## asio::detail::posix_event::~posix_event

Source/ThirdParty/asio/1.30.2/asio/detail/posix_event.hpp, строка 40 · function

```
asio::detail::posix_event::~posix_event()
```

AST · строки 40–43

```
42 Вызывает ::pthread_cond_destroy(&cond_)
```

<a id="sym-2075124"></a>

## asio::detail::posix_event::signal

Source/ThirdParty/asio/1.30.2/asio/detail/posix_event.hpp, строка 47 · function

```
void asio::detail::posix_event::signal(Lock & lock)
```

Передаёт управление this->signal_all с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает this->signal_all(lock)
```

<a id="sym-2075125"></a>

## asio::detail::posix_event::signal_all

Source/ThirdParty/asio/1.30.2/asio/detail/posix_event.hpp, строка 54 · function

```
void asio::detail::posix_event::signal_all(Lock & lock)
```

AST · строки 54–60

```
56 Вызывает ASIO_ASSERT(lock.locked())
57 Операция — (void)lock
58 Обновляет state_ операцией |= с 1
59 Вызывает ::pthread_cond_broadcast(&cond_)
```

<a id="sym-2075126"></a>

## asio::detail::posix_event::unlock_and_signal_one

Source/ThirdParty/asio/1.30.2/asio/detail/posix_event.hpp, строка 64 · function

```
void asio::detail::posix_event::unlock_and_signal_one(Lock & lock)
```

AST · строки 64–72

```
66 Вызывает ASIO_ASSERT(lock.locked())
67 Обновляет state_ операцией |= с 1
68 Объявляет — bool have_waiters = (state_ > 1);
69 Вызывает lock.unlock()
70 Если (have_waiters)
71   Вызывает ::pthread_cond_signal(&cond_)
```

<a id="sym-2075127"></a>

## asio::detail::posix_event::unlock_and_signal_one_for_destruction

Source/ThirdParty/asio/1.30.2/asio/detail/posix_event.hpp, строка 76 · function

```
void asio::detail::posix_event::unlock_and_signal_one_for_destruction(Lock & lock)
```

AST · строки 76–84

```
78 Вызывает ASIO_ASSERT(lock.locked())
79 Обновляет state_ операцией |= с 1
80 Объявляет — bool have_waiters = (state_ > 1);
81 Если (have_waiters)
82   Вызывает ::pthread_cond_signal(&cond_)
83 Вызывает lock.unlock()
```

<a id="sym-2075128"></a>

## asio::detail::posix_event::maybe_unlock_and_signal_one

Source/ThirdParty/asio/1.30.2/asio/detail/posix_event.hpp, строка 88 · function

```
bool asio::detail::posix_event::maybe_unlock_and_signal_one(Lock & lock)
```

AST · строки 88–99

```
90 Вызывает ASIO_ASSERT(lock.locked())
91 Обновляет state_ операцией |= с 1
92 Если (state_ > 1)
94   Вызывает lock.unlock()
95   Вызывает ::pthread_cond_signal(&cond_)
96   Возвращает true
98 Возвращает false
```

<a id="sym-2075129"></a>

## asio::detail::posix_event::clear

Source/ThirdParty/asio/1.30.2/asio/detail/posix_event.hpp, строка 103 · function

```
void asio::detail::posix_event::clear(Lock & lock)
```

AST · строки 103–108

```
105 Вызывает ASIO_ASSERT(lock.locked())
106 Операция — (void)lock
107 Обновляет state_ операцией &= с ~std::size_t(1)
```

<a id="sym-2075130"></a>

## asio::detail::posix_event::wait

Source/ThirdParty/asio/1.30.2/asio/detail/posix_event.hpp, строка 112 · function

```
void asio::detail::posix_event::wait(Lock & lock)
```

AST · строки 112–121

```
114 Вызывает ASIO_ASSERT(lock.locked())
115 Цикл с условием — while ((state_ & 1) == 0)
117   Обновляет state_ операцией += с 2
118   Вызывает ::pthread_cond_wait(&cond_, &lock.mutex().mutex_)
119   Обновляет state_ операцией -= с 2
```

<a id="sym-2075131"></a>

## asio::detail::posix_event::wait_for_usec

Source/ThirdParty/asio/1.30.2/asio/detail/posix_event.hpp, строка 125 · function

```
bool asio::detail::posix_event::wait_for_usec(Lock & lock,long usec)
```

AST · строки 125–157

```
127 Вызывает ASIO_ASSERT(lock.locked())
128 Если ((state_ & 1) == 0)
130   Обновляет state_ операцией += с 2
131   Объявляет — timespec ts;
132   Ветка препроцессора — #if (defined(__MACH__) && defined(__APPLE__)) \
135     Записывает в ts.tv_sec значение usec / 1000000
136     Записывает в ts.tv_nsec значение (usec % 1000000) * 1000
137     Вызывает ::pthread_cond_timedwait_relative_np( &cond_, &lock.mutex().mutex_, &ts)
139     Ветка препроцессора — #else // (defined(__MACH__) && defined(__APPLE__))
142       Если (::clock_gettime(CLOCK_MONOTONIC, &ts) == 0)
144         Обновляет ts.tv_sec операцией += с usec / 1000000
145         Обновляет ts.tv_nsec операцией += с (usec % 1000000) * 1000
146         Обновляет ts.tv_sec операцией += с ts.tv_nsec / 1000000000
147         Записывает в ts.tv_nsec значение ts.tv_nsec % 1000000000
148         Вызывает ::pthread_cond_timedwait(&cond_, &lock.mutex().mutex_, &ts)
154   Обновляет state_ операцией -= с 2
156 Возвращает (state_ & 1) != 0
```

<a id="sym-2075132"></a>

## asio::detail::posix_fd_set_adapter::posix_fd_set_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/posix_fd_set_adapter.hpp, строка 38 · function

```
asio::detail::posix_fd_set_adapter::posix_fd_set_adapter()
```

AST · строки 38–43

```
39 Инициализирует — : max_descriptor_(invalid_socket)
41 Объявляет — using namespace std;
42 Вызывает FD_ZERO(&fd_set_)
```

<a id="sym-2075133"></a>

## asio::detail::posix_fd_set_adapter::reset

Source/ThirdParty/asio/1.30.2/asio/detail/posix_fd_set_adapter.hpp, строка 45 · function

```
void asio::detail::posix_fd_set_adapter::reset()
```

AST · строки 45–49

```
47 Объявляет — using namespace std;
48 Вызывает FD_ZERO(&fd_set_)
```

<a id="sym-2075134"></a>

## asio::detail::posix_fd_set_adapter::set

Source/ThirdParty/asio/1.30.2/asio/detail/posix_fd_set_adapter.hpp, строка 51 · function

```
bool asio::detail::posix_fd_set_adapter::set(socket_type descriptor)
```

AST · строки 51–61

```
53 Если (descriptor < (socket_type)FD_SETSIZE)
55   Если (max_descriptor_ == invalid_socket || descriptor > max_descriptor_)
56     Записывает в max_descriptor_ значение descriptor
57   Вызывает FD_SET(descriptor, &fd_set_)
58   Возвращает true
60 Возвращает false
```

<a id="sym-2075135"></a>

## asio::detail::posix_fd_set_adapter::set

Source/ThirdParty/asio/1.30.2/asio/detail/posix_fd_set_adapter.hpp, строка 63 · function

```
void asio::detail::posix_fd_set_adapter::set(reactor_op_queue<socket_type> & operations,op_queue<operation> & ops)
```

AST · строки 63–75

```
65 Объявляет — reactor_op_queue<socket_type>::iterator i = operations.begin();
66 Цикл с условием — while (i != operations.end())
68   Объявляет — reactor_op_queue<socket_type>::iterator op_iter = i++;
69   Если (!set(op_iter->first))
71     Объявляет — asio::error_code ec(error::fd_set_failure);
72     Вызывает operations.cancel_operations(op_iter, ops, ec)
```

<a id="sym-2075136"></a>

## asio::detail::posix_fd_set_adapter::is_set

Source/ThirdParty/asio/1.30.2/asio/detail/posix_fd_set_adapter.hpp, строка 77 · function

```
bool asio::detail::posix_fd_set_adapter::is_set(socket_type descriptor) const
```

AST · строки 77–80

```
79 Возвращает FD_ISSET(descriptor, &fd_set_) != 0
```

<a id="sym-2075137"></a>

## asio::detail::posix_fd_set_adapter::operator fd_set*

Source/ThirdParty/asio/1.30.2/asio/detail/posix_fd_set_adapter.hpp, строка 82 · function

```
asio::detail::posix_fd_set_adapter::operator fd_set*()
```

Применяет унарный оператор & к fd_set_ и возвращает результат.

Границы Ctags · строки 82–85

```
84 Возвращает &fd_set_
```

<a id="sym-2075138"></a>

## asio::detail::posix_fd_set_adapter::max_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/posix_fd_set_adapter.hpp, строка 87 · function

```
socket_type asio::detail::posix_fd_set_adapter::max_descriptor() const
```

AST · строки 87–90

```
89 Возвращает max_descriptor_
```

<a id="sym-2075139"></a>

## asio::detail::posix_fd_set_adapter::perform

Source/ThirdParty/asio/1.30.2/asio/detail/posix_fd_set_adapter.hpp, строка 92 · function

```
void asio::detail::posix_fd_set_adapter::perform(reactor_op_queue<socket_type> & operations,op_queue<operation> & ops) const
```

AST · строки 92–102

```
95 Объявляет — reactor_op_queue<socket_type>::iterator i = operations.begin();
96 Цикл с условием — while (i != operations.end())
98   Объявляет — reactor_op_queue<socket_type>::iterator op_iter = i++;
99   Если (is_set(op_iter->first))
100     Вызывает operations.perform_operations(op_iter, ops)
```

<a id="sym-2075140"></a>

## asio::detail::posix_global_impl::do_init

Source/ThirdParty/asio/1.30.2/asio/detail/posix_global.hpp, строка 34 · function

```
void asio::detail::posix_global_impl::do_init()
```

AST · строки 34–37

```
36 Записывает в instance_.static_ptr_ значение instance_.ptr_ = new T
```

<a id="sym-2075141"></a>

## asio::detail::posix_global_impl::~posix_global_impl

Source/ThirdParty/asio/1.30.2/asio/detail/posix_global.hpp, строка 40 · function

```
asio::detail::posix_global_impl::~posix_global_impl()
```

AST · строки 40–43

```
42 Операция — delete static_ptr_
```

<a id="sym-2075142"></a>

## asio::detail::posix_global

Source/ThirdParty/asio/1.30.2/asio/detail/posix_global.hpp, строка 61 · function

```
T & asio::detail::posix_global()
```

Границы Ctags · строки 61–71

```
63 Объявляет — int result = ::pthread_once( &posix_global_impl<T>::init_once_, &posix_global_impl<T>::do_init);
67 Если (result != 0)
68   Вызывает std::terminate()
70 Возвращает *posix_global_impl<T>::instance_.ptr_
```

<a id="sym-2075143"></a>

## asio::detail::posix_mutex::posix_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/posix_mutex.hpp, строка 40 · prototype

```
ASIO_DECL asio::detail::posix_mutex::posix_mutex()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075144"></a>

## asio::detail::posix_mutex::~posix_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/posix_mutex.hpp, строка 43 · function

```
asio::detail::posix_mutex::~posix_mutex()
```

AST · строки 43–46

```
45 Вызывает ::pthread_mutex_destroy(&mutex_)
```

<a id="sym-2075145"></a>

## asio::detail::posix_mutex::lock

Source/ThirdParty/asio/1.30.2/asio/detail/posix_mutex.hpp, строка 49 · function

```
void asio::detail::posix_mutex::lock()
```

AST · строки 49–52

```
51 Операция — (void)::pthread_mutex_lock(&mutex_)
```

<a id="sym-2075146"></a>

## asio::detail::posix_mutex::unlock

Source/ThirdParty/asio/1.30.2/asio/detail/posix_mutex.hpp, строка 55 · function

```
void asio::detail::posix_mutex::unlock()
```

AST · строки 55–58

```
57 Операция — (void)::pthread_mutex_unlock(&mutex_)
```

<a id="sym-2075147"></a>

## asio::detail::posix_serial_port_service::posix_serial_port_service

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 58 · prototype

```
ASIO_DECL asio::detail::posix_serial_port_service::posix_serial_port_service(execution_context & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075148"></a>

## asio::detail::posix_serial_port_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 61 · prototype

```
ASIO_DECL void asio::detail::posix_serial_port_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2075149"></a>

## asio::detail::posix_serial_port_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 64 · function

```
void asio::detail::posix_serial_port_service::construct(implementation_type & impl)
```

Передаёт управление descriptor_service_.construct с аргументами impl. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает descriptor_service_.construct(impl)
```

<a id="sym-2075150"></a>

## asio::detail::posix_serial_port_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 70 · function

```
void asio::detail::posix_serial_port_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Передаёт управление descriptor_service_.move_construct с аргументами impl, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 70–74

```
73 Вызывает descriptor_service_.move_construct(impl, other_impl)
```

<a id="sym-2075151"></a>

## asio::detail::posix_serial_port_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 77 · function

```
void asio::detail::posix_serial_port_service::move_assign(implementation_type & impl,posix_serial_port_service & other_service,implementation_type & other_impl)
```

Передаёт управление descriptor_service_.move_assign с аргументами impl, other_service.descriptor_service_, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 77–83

```
81 Вызывает descriptor_service_.move_assign(impl, other_service.descriptor_service_, other_impl)
```

<a id="sym-2075152"></a>

## asio::detail::posix_serial_port_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 86 · function

```
void asio::detail::posix_serial_port_service::destroy(implementation_type & impl)
```

Передаёт управление descriptor_service_.destroy с аргументами impl. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает descriptor_service_.destroy(impl)
```

<a id="sym-2075153"></a>

## asio::detail::posix_serial_port_service::open

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 92 · prototype

```
ASIO_DECL asio::error_code asio::detail::posix_serial_port_service::open(implementation_type & impl,const std::string & device,asio::error_code & ec)
```

Комментарий исходника

```
Open the serial port using the specified device name.
```

<a id="sym-2075154"></a>

## asio::detail::posix_serial_port_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 96 · function

```
asio::error_code asio::detail::posix_serial_port_service::assign(implementation_type & impl,const native_handle_type & native_descriptor,asio::error_code & ec)
```

Возвращает результат descriptor_service_.assign с аргументами impl, native_descriptor, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–101

```
100 Возвращает descriptor_service_.assign(impl, native_descriptor, ec)
```

<a id="sym-2075155"></a>

## asio::detail::posix_serial_port_service::is_open

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 104 · function

```
bool asio::detail::posix_serial_port_service::is_open(const implementation_type & impl) const
```

Возвращает результат descriptor_service_.is_open с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает descriptor_service_.is_open(impl)
```

<a id="sym-2075156"></a>

## asio::detail::posix_serial_port_service::close

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 110 · function

```
asio::error_code asio::detail::posix_serial_port_service::close(implementation_type & impl,asio::error_code & ec)
```

Возвращает результат descriptor_service_.close с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–114

```
113 Возвращает descriptor_service_.close(impl, ec)
```

<a id="sym-2075157"></a>

## asio::detail::posix_serial_port_service::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 117 · function

```
native_handle_type asio::detail::posix_serial_port_service::native_handle(implementation_type & impl)
```

Возвращает результат descriptor_service_.native_handle с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает descriptor_service_.native_handle(impl)
```

<a id="sym-2075158"></a>

## asio::detail::posix_serial_port_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 123 · function

```
asio::error_code asio::detail::posix_serial_port_service::cancel(implementation_type & impl,asio::error_code & ec)
```

Возвращает результат descriptor_service_.cancel с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–127

```
126 Возвращает descriptor_service_.cancel(impl, ec)
```

<a id="sym-2075159"></a>

## asio::detail::posix_serial_port_service::set_option

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 131 · function

```
asio::error_code asio::detail::posix_serial_port_service::set_option(implementation_type & impl,const SettableSerialPortOption & option,asio::error_code & ec)
```

Возвращает результат do_set_option с аргументами impl, &posix_serial_port_service::store_option<SettableSerialPortOption>, &option, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–137

```
134 Возвращает do_set_option(impl, &posix_serial_port_service::store_option<SettableSerialPortOption>, &option, ec)
```

<a id="sym-2075160"></a>

## asio::detail::posix_serial_port_service::get_option

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 141 · function

```
asio::error_code asio::detail::posix_serial_port_service::get_option(const implementation_type & impl,GettableSerialPortOption & option,asio::error_code & ec) const
```

Возвращает результат do_get_option с аргументами impl, &posix_serial_port_service::load_option<GettableSerialPortOption>, &option, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–147

```
144 Возвращает do_get_option(impl, &posix_serial_port_service::load_option<GettableSerialPortOption>, &option, ec)
```

<a id="sym-2075161"></a>

## asio::detail::posix_serial_port_service::send_break

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 150 · function

```
asio::error_code asio::detail::posix_serial_port_service::send_break(implementation_type & impl,asio::error_code & ec)
```

AST · строки 150–157

```
153 Объявляет — int result = ::tcsendbreak(descriptor_service_.native_handle(impl), 0);
154 Вызывает descriptor_ops::get_last_error(ec, result < 0)
155 Вызывает ASIO_ERROR_LOCATION(ec)
156 Возвращает ec
```

<a id="sym-2075162"></a>

## asio::detail::posix_serial_port_service::write_some

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 161 · function

```
size_t asio::detail::posix_serial_port_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат descriptor_service_.write_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–165

```
164 Возвращает descriptor_service_.write_some(impl, buffers, ec)
```

<a id="sym-2075163"></a>

## asio::detail::posix_serial_port_service::async_write_some

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 170 · function

```
void asio::detail::posix_serial_port_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление descriptor_service_.async_write_some с аргументами impl, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 170–175

```
174 Вызывает descriptor_service_.async_write_some(impl, buffers, handler, io_ex)
```

<a id="sym-2075164"></a>

## asio::detail::posix_serial_port_service::read_some

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 179 · function

```
size_t asio::detail::posix_serial_port_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат descriptor_service_.read_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–183

```
182 Возвращает descriptor_service_.read_some(impl, buffers, ec)
```

<a id="sym-2075165"></a>

## asio::detail::posix_serial_port_service::async_read_some

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 189 · function

```
void asio::detail::posix_serial_port_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление descriptor_service_.async_read_some с аргументами impl, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 189–194

```
193 Вызывает descriptor_service_.async_read_some(impl, buffers, handler, io_ex)
```

<a id="sym-2075166"></a>

## asio::detail::posix_serial_port_service::store_option

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 203 · function

```
asio::error_code asio::detail::posix_serial_port_service::store_option(const void * option,termios & storage,asio::error_code & ec)
```

AST · строки 203–208

```
206 Вызывает static_cast<const SettableSerialPortOption*>(option)->store(storage, ec)
207 Возвращает ec
```

<a id="sym-2075167"></a>

## asio::detail::posix_serial_port_service::do_set_option

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 211 · prototype

```
ASIO_DECL asio::error_code asio::detail::posix_serial_port_service::do_set_option(implementation_type & impl,store_function_type store,const void * option,asio::error_code & ec)
```

Комментарий исходника

```
Helper function to set a serial port option.
```

<a id="sym-2075168"></a>

## asio::detail::posix_serial_port_service::load_option

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 221 · function

```
asio::error_code asio::detail::posix_serial_port_service::load_option(void * option,const termios & storage,asio::error_code & ec)
```

AST · строки 221–226

```
224 Вызывает static_cast<GettableSerialPortOption*>(option)->load(storage, ec)
225 Возвращает ec
```

<a id="sym-2075169"></a>

## asio::detail::posix_serial_port_service::do_get_option

Source/ThirdParty/asio/1.30.2/asio/detail/posix_serial_port_service.hpp, строка 229 · prototype

```
ASIO_DECL asio::error_code asio::detail::posix_serial_port_service::do_get_option(const implementation_type & impl,load_function_type load,void * option,asio::error_code & ec) const
```

Комментарий исходника

```
Helper function to get a serial port option.
```

<a id="sym-2075170"></a>

## asio::detail::posix_signal_blocker::posix_signal_blocker

Source/ThirdParty/asio/1.30.2/asio/detail/posix_signal_blocker.hpp, строка 37 · function

```
asio::detail::posix_signal_blocker::posix_signal_blocker()
```

AST · строки 37–43

```
38 Инициализирует — : blocked_(false)
40 Объявляет — sigset_t new_mask;
41 Вызывает sigfillset(&new_mask)
42 Записывает в blocked_ значение (pthread_sigmask(SIG_BLOCK, &new_mask, &old_mask_) == 0)
```

<a id="sym-2075171"></a>

## asio::detail::posix_signal_blocker::~posix_signal_blocker

Source/ThirdParty/asio/1.30.2/asio/detail/posix_signal_blocker.hpp, строка 46 · function

```
asio::detail::posix_signal_blocker::~posix_signal_blocker()
```

AST · строки 46–50

```
48 Если (blocked_)
49   Вызывает pthread_sigmask(SIG_SETMASK, &old_mask_, 0)
```

<a id="sym-2075172"></a>

## asio::detail::posix_signal_blocker::block

Source/ThirdParty/asio/1.30.2/asio/detail/posix_signal_blocker.hpp, строка 53 · function

```
void asio::detail::posix_signal_blocker::block()
```

AST · строки 53–61

```
55 Если (!blocked_)
57   Объявляет — sigset_t new_mask;
58   Вызывает sigfillset(&new_mask)
59   Записывает в blocked_ значение (pthread_sigmask(SIG_BLOCK, &new_mask, &old_mask_) == 0)
```

<a id="sym-2075173"></a>

## asio::detail::posix_signal_blocker::unblock

Source/ThirdParty/asio/1.30.2/asio/detail/posix_signal_blocker.hpp, строка 64 · function

```
void asio::detail::posix_signal_blocker::unblock()
```

AST · строки 64–68

```
66 Если (blocked_)
67   Записывает в blocked_ значение (pthread_sigmask(SIG_SETMASK, &old_mask_, 0) != 0)
```

<a id="sym-2075174"></a>

## asio::detail::posix_static_mutex::init

Source/ThirdParty/asio/1.30.2/asio/detail/posix_static_mutex.hpp, строка 35 · function

```
void asio::detail::posix_static_mutex::init()
```

AST · строки 35–38

```
36 Пустое тело функции.
```

<a id="sym-2075175"></a>

## asio::detail::posix_static_mutex::lock

Source/ThirdParty/asio/1.30.2/asio/detail/posix_static_mutex.hpp, строка 41 · function

```
void asio::detail::posix_static_mutex::lock()
```

AST · строки 41–44

```
43 Операция — (void)::pthread_mutex_lock(&mutex_)
```

<a id="sym-2075176"></a>

## asio::detail::posix_static_mutex::unlock

Source/ThirdParty/asio/1.30.2/asio/detail/posix_static_mutex.hpp, строка 47 · function

```
void asio::detail::posix_static_mutex::unlock()
```

AST · строки 47–50

```
49 Операция — (void)::pthread_mutex_unlock(&mutex_)
```

<a id="sym-2075177"></a>

## asio::detail::asio_detail_posix_thread_function

Source/ThirdParty/asio/1.30.2/asio/detail/posix_thread.hpp, строка 33 · prototype

```
ASIO_DECL void * asio::detail::asio_detail_posix_thread_function(void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075178"></a>

## asio::detail::posix_thread::posix_thread

Source/ThirdParty/asio/1.30.2/asio/detail/posix_thread.hpp, строка 42 · function

```
asio::detail::posix_thread::posix_thread(Function f,unsigned int=0)
```

AST · строки 42–46

```
43 Инициализирует — : joined_(false)
45 Вызывает start_thread(new func<Function>(f))
```

<a id="sym-2075179"></a>

## asio::detail::posix_thread::~posix_thread

Source/ThirdParty/asio/1.30.2/asio/detail/posix_thread.hpp, строка 49 · prototype

```
ASIO_DECL asio::detail::posix_thread::~posix_thread()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2075180"></a>

## asio::detail::posix_thread::join

Source/ThirdParty/asio/1.30.2/asio/detail/posix_thread.hpp, строка 52 · prototype

```
ASIO_DECL void asio::detail::posix_thread::join()
```

Комментарий исходника

```
Wait for the thread to exit.
```

<a id="sym-2075181"></a>

## asio::detail::posix_thread::hardware_concurrency

Source/ThirdParty/asio/1.30.2/asio/detail/posix_thread.hpp, строка 55 · prototype

```
ASIO_DECL std::size_t asio::detail::posix_thread::hardware_concurrency()
```

Комментарий исходника

```
Get number of CPUs.
```

<a id="sym-2075182"></a>

## asio::detail::posix_thread::func_base::~func_base

Source/ThirdParty/asio/1.30.2/asio/detail/posix_thread.hpp, строка 63 · function

```
asio::detail::posix_thread::func_base::~func_base()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-2075183"></a>

## asio::detail::posix_thread::func_base::run

Source/ThirdParty/asio/1.30.2/asio/detail/posix_thread.hpp, строка 64 · prototype

```
void asio::detail::posix_thread::func_base::run()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2075184"></a>

## asio::detail::posix_thread::auto_func_base_ptr::~auto_func_base_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/posix_thread.hpp, строка 70 · function

```
asio::detail::posix_thread::auto_func_base_ptr::~auto_func_base_ptr()
```

AST · строки 70–70

```
70 Операция — delete ptr
```

<a id="sym-2075185"></a>

## asio::detail::posix_thread::func::func

Source/ThirdParty/asio/1.30.2/asio/detail/posix_thread.hpp, строка 78 · function

```
asio::detail::posix_thread::func::func(Function f)
```

AST · строки 78–81

```
79 Инициализирует — : f_(f)
80 Пустое тело функции.
```

<a id="sym-2075186"></a>

## asio::detail::posix_thread::func::run

Source/ThirdParty/asio/1.30.2/asio/detail/posix_thread.hpp, строка 83 · function

```
void asio::detail::posix_thread::func::run()
```

Передаёт управление f_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает f_()
```

<a id="sym-2075187"></a>

## asio::detail::posix_thread::start_thread

Source/ThirdParty/asio/1.30.2/asio/detail/posix_thread.hpp, строка 92 · prototype

```
ASIO_DECL void asio::detail::posix_thread::start_thread(func_base * arg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 45](symbols-2076.md#sym-2075178)

<a id="sym-2075188"></a>

## asio::detail::posix_tss_ptr_create

Source/ThirdParty/asio/1.30.2/asio/detail/posix_tss_ptr.hpp, строка 31 · prototype

```
ASIO_DECL void asio::detail::posix_tss_ptr_create(pthread_key_t & key)
```

Комментарий исходника

```
Helper function to create thread-specific storage.
```

<a id="sym-2075189"></a>

## asio::detail::posix_tss_ptr::posix_tss_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/posix_tss_ptr.hpp, строка 39 · function

```
asio::detail::posix_tss_ptr::posix_tss_ptr()
```

Передаёт управление posix_tss_ptr_create с аргументами tss_key_. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает posix_tss_ptr_create(tss_key_)
```

<a id="sym-2075190"></a>

## asio::detail::posix_tss_ptr::~posix_tss_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/posix_tss_ptr.hpp, строка 45 · function

```
asio::detail::posix_tss_ptr::~posix_tss_ptr()
```

AST · строки 45–48

```
47 Вызывает ::pthread_key_delete(tss_key_)
```

<a id="sym-2075191"></a>

## asio::detail::posix_tss_ptr::operator T*

Source/ThirdParty/asio/1.30.2/asio/detail/posix_tss_ptr.hpp, строка 51 · function

```
asio::detail::posix_tss_ptr::operator T*() const
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<T*>(::pthread_getspecific(tss_key_))
```

<a id="sym-2075192"></a>

## asio::detail::posix_tss_ptr::operator =

Source/ThirdParty/asio/1.30.2/asio/detail/posix_tss_ptr.hpp, строка 57 · function

```
void asio::detail::posix_tss_ptr::operator =(T * value)
```

AST · строки 57–60

```
59 Вызывает ::pthread_setspecific(tss_key_, value)
```

<a id="sym-2075193"></a>

## asio::detail::reactive_descriptor_service::implementation_type::implementation_type

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 61 · function

```
asio::detail::reactive_descriptor_service::implementation_type::implementation_type()
```

AST · строки 61–65

```
62 Инициализирует — : descriptor_(-1), state_(0)
64 Пустое тело функции.
```

<a id="sym-2075194"></a>

## asio::detail::reactive_descriptor_service::reactive_descriptor_service

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 82 · prototype

```
ASIO_DECL asio::detail::reactive_descriptor_service::reactive_descriptor_service(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075195"></a>

## asio::detail::reactive_descriptor_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 85 · prototype

```
ASIO_DECL void asio::detail::reactive_descriptor_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2075196"></a>

## asio::detail::reactive_descriptor_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 88 · prototype

```
ASIO_DECL void asio::detail::reactive_descriptor_service::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new descriptor implementation.
```

<a id="sym-2075197"></a>

## asio::detail::reactive_descriptor_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 91 · prototype

```
ASIO_DECL void asio::detail::reactive_descriptor_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new descriptor implementation.
```

<a id="sym-2075198"></a>

## asio::detail::reactive_descriptor_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 95 · prototype

```
ASIO_DECL void asio::detail::reactive_descriptor_service::move_assign(implementation_type & impl,reactive_descriptor_service & other_service,implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another descriptor implementation.
```

<a id="sym-2075199"></a>

## asio::detail::reactive_descriptor_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 100 · prototype

```
ASIO_DECL void asio::detail::reactive_descriptor_service::destroy(implementation_type & impl)
```

Комментарий исходника

```
Destroy a descriptor implementation.
```

<a id="sym-2075200"></a>

## asio::detail::reactive_descriptor_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 103 · prototype

```
ASIO_DECL asio::error_code asio::detail::reactive_descriptor_service::assign(implementation_type & impl,const native_handle_type & native_descriptor,asio::error_code & ec)
```

Комментарий исходника

```
Assign a native descriptor to a descriptor implementation.
```

<a id="sym-2075201"></a>

## asio::detail::reactive_descriptor_service::is_open

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 108 · function

```
bool asio::detail::reactive_descriptor_service::is_open(const implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.descriptor_ и правого операнда -1.

AST · строки 108–111

```
110 Возвращает impl.descriptor_ != -1
```

<a id="sym-2075202"></a>

## asio::detail::reactive_descriptor_service::close

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 114 · prototype

```
ASIO_DECL asio::error_code asio::detail::reactive_descriptor_service::close(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Destroy a descriptor implementation.
```

<a id="sym-2075203"></a>

## asio::detail::reactive_descriptor_service::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 118 · function

```
native_handle_type asio::detail::reactive_descriptor_service::native_handle(const implementation_type & impl) const
```

AST · строки 118–121

```
120 Возвращает impl.descriptor_
```

<a id="sym-2075204"></a>

## asio::detail::reactive_descriptor_service::release

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 124 · prototype

```
ASIO_DECL native_handle_type asio::detail::reactive_descriptor_service::release(implementation_type & impl)
```

Комментарий исходника

```
Release ownership of the native descriptor representation.
```

<a id="sym-2075205"></a>

## asio::detail::reactive_descriptor_service::release

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 127 · function

```
native_handle_type asio::detail::reactive_descriptor_service::release(implementation_type & impl,asio::error_code & ec)
```

AST · строки 127–132

```
130 Записывает в ec значение success_ec_
131 Возвращает release(impl)
```

<a id="sym-2075206"></a>

## asio::detail::reactive_descriptor_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 135 · prototype

```
ASIO_DECL asio::error_code asio::detail::reactive_descriptor_service::cancel(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the descriptor.
```

<a id="sym-2075207"></a>

## asio::detail::reactive_descriptor_service::io_control

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 140 · function

```
asio::error_code asio::detail::reactive_descriptor_service::io_control(implementation_type & impl,IO_Control_Command & command,asio::error_code & ec)
```

AST · строки 140–147

```
143 Вызывает descriptor_ops::ioctl(impl.descriptor_, impl.state_, command.name(), static_cast<ioctl_arg_type*>(command.data()), ec)
145 Вызывает ASIO_ERROR_LOCATION(ec)
146 Возвращает ec
```

<a id="sym-2075208"></a>

## asio::detail::reactive_descriptor_service::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 150 · function

```
bool asio::detail::reactive_descriptor_service::non_blocking(const implementation_type & impl) const
```

AST · строки 150–153

```
152 Возвращает (impl.state_ & descriptor_ops::user_set_non_blocking) != 0
```

<a id="sym-2075209"></a>

## asio::detail::reactive_descriptor_service::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 156 · function

```
asio::error_code asio::detail::reactive_descriptor_service::non_blocking(implementation_type & impl,bool mode,asio::error_code & ec)
```

AST · строки 156–163

```
159 Вызывает descriptor_ops::set_user_non_blocking( impl.descriptor_, impl.state_, mode, ec)
161 Вызывает ASIO_ERROR_LOCATION(ec)
162 Возвращает ec
```

<a id="sym-2075210"></a>

## asio::detail::reactive_descriptor_service::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 166 · function

```
bool asio::detail::reactive_descriptor_service::native_non_blocking(const implementation_type & impl) const
```

AST · строки 166–169

```
168 Возвращает (impl.state_ & descriptor_ops::internal_non_blocking) != 0
```

<a id="sym-2075211"></a>

## asio::detail::reactive_descriptor_service::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 172 · function

```
asio::error_code asio::detail::reactive_descriptor_service::native_non_blocking(implementation_type & impl,bool mode,asio::error_code & ec)
```

AST · строки 172–178

```
175 Вызывает descriptor_ops::set_internal_non_blocking( impl.descriptor_, impl.state_, mode, ec)
177 Возвращает ec
```

<a id="sym-2075212"></a>

## asio::detail::reactive_descriptor_service::wait

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 182 · function

```
asio::error_code asio::detail::reactive_descriptor_service::wait(implementation_type & impl,posix::descriptor_base::wait_type w,asio::error_code & ec)
```

AST · строки 182–203

```
185 Выбор ветви — switch (w)
187   Ветка posix::descriptor_base::wait_read
188     Вызывает descriptor_ops::poll_read(impl.descriptor_, impl.state_, ec)
189     Выходит из ближайшего цикла или switch — break;
190   Ветка posix::descriptor_base::wait_write
191     Вызывает descriptor_ops::poll_write(impl.descriptor_, impl.state_, ec)
192     Выходит из ближайшего цикла или switch — break;
193   Ветка posix::descriptor_base::wait_error
194     Вызывает descriptor_ops::poll_error(impl.descriptor_, impl.state_, ec)
195     Выходит из ближайшего цикла или switch — break;
196   Ветка default
197     Записывает в ec значение asio::error::invalid_argument
198     Выходит из ближайшего цикла или switch — break;
201 Вызывает ASIO_ERROR_LOCATION(ec)
202 Возвращает ec
```

<a id="sym-2075213"></a>

## asio::detail::reactive_descriptor_service::async_wait

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 208 · function

```
void asio::detail::reactive_descriptor_service::async_wait(implementation_type & impl,posix::descriptor_base::wait_type w,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 208–257

```
212 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
215 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
219 Операция — typedef reactive_wait_op<Handler, IoExecutor> op;
220 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
222 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
224 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_wait"))
227 Объявляет — int op_type;
228 Выбор ветви — switch (w)
230   Ветка posix::descriptor_base::wait_read
231     Записывает в op_type значение reactor::read_op
232     Выходит из ближайшего цикла или switch — break;
233   Ветка posix::descriptor_base::wait_write
234     Записывает в op_type значение reactor::write_op
235     Выходит из ближайшего цикла или switch — break;
236   Ветка posix::descriptor_base::wait_error
237     Записывает в op_type значение reactor::except_op
238     Выходит из ближайшего цикла или switch — break;
239   Ветка default
240     Записывает в p.p->ec_ значение asio::error::invalid_argument
241     Вызывает start_op(impl, reactor::read_op, p.p, is_continuation, false, true, &io_ex, 0)
243     Записывает в p.v значение p.p = 0
244     Завершает вызов без значения
248 Если (slot.is_connected())
250   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.descriptor_, op_type)
255 Вызывает start_op(impl, op_type, p.p, is_continuation, false, false, &io_ex, 0)
256 Записывает в p.v значение p.p = 0
```

<a id="sym-2075214"></a>

## asio::detail::reactive_descriptor_service::write_some

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 261 · function

```
size_t asio::detail::reactive_descriptor_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 261–284

```
264 Операция — typedef buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs_type;
267 Объявляет — size_t n;
268 Если (bufs_type::is_single_buffer)
270   Записывает в n значение descriptor_ops::sync_write1(impl.descriptor_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), ec)
274 Иначе
276   Объявляет — bufs_type bufs(buffers);
278   Записывает в n значение descriptor_ops::sync_write(impl.descriptor_, impl.state_, bufs.buffers(), bufs.count(), bufs.all_empty(), ec)
282 Вызывает ASIO_ERROR_LOCATION(ec)
283 Возвращает n
```

<a id="sym-2075215"></a>

## asio::detail::reactive_descriptor_service::write_some

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 287 · function

```
size_t asio::detail::reactive_descriptor_service::write_some(implementation_type & impl,const null_buffers &,asio::error_code & ec)
```

AST · строки 287–294

```
291 Вызывает descriptor_ops::poll_write(impl.descriptor_, impl.state_, ec)
292 Вызывает ASIO_ERROR_LOCATION(ec)
293 Возвращает 0
```

<a id="sym-2075216"></a>

## asio::detail::reactive_descriptor_service::async_write_some

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 299 · function

```
void asio::detail::reactive_descriptor_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 299–331

```
303 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
306 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
310 Операция — typedef descriptor_write_op<ConstBufferSequence, Handler, IoExecutor> op;
311 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
313 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, buffers, handler, io_ex)
316 Если (slot.is_connected())
318   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.descriptor_, reactor::write_op)
324 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_write_some"))
327 Вызывает start_op(impl, reactor::write_op, p.p, is_continuation, true, buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::all_empty(buffers), &io_ex, 0)
330 Записывает в p.v значение p.p = 0
```

<a id="sym-2075217"></a>

## asio::detail::reactive_descriptor_service::async_write_some

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 335 · function

```
void asio::detail::reactive_descriptor_service::async_write_some(implementation_type & impl,const null_buffers &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 335–365

```
338 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
341 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
345 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
346 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
348 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
351 Если (slot.is_connected())
353   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.descriptor_, reactor::write_op)
359 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_write_some(null_buffers)"))
362 Вызывает start_op(impl, reactor::write_op, p.p, is_continuation, false, false, &io_ex, 0)
364 Записывает в p.v значение p.p = 0
```

<a id="sym-2075218"></a>

## asio::detail::reactive_descriptor_service::read_some

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 369 · function

```
size_t asio::detail::reactive_descriptor_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 369–392

```
372 Операция — typedef buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs_type;
375 Объявляет — size_t n;
376 Если (bufs_type::is_single_buffer)
378   Записывает в n значение descriptor_ops::sync_read1(impl.descriptor_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), ec)
382 Иначе
384   Объявляет — bufs_type bufs(buffers);
386   Записывает в n значение descriptor_ops::sync_read(impl.descriptor_, impl.state_, bufs.buffers(), bufs.count(), bufs.all_empty(), ec)
390 Вызывает ASIO_ERROR_LOCATION(ec)
391 Возвращает n
```

<a id="sym-2075219"></a>

## asio::detail::reactive_descriptor_service::read_some

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 395 · function

```
size_t asio::detail::reactive_descriptor_service::read_some(implementation_type & impl,const null_buffers &,asio::error_code & ec)
```

AST · строки 395–402

```
399 Вызывает descriptor_ops::poll_read(impl.descriptor_, impl.state_, ec)
400 Вызывает ASIO_ERROR_LOCATION(ec)
401 Возвращает 0
```

<a id="sym-2075220"></a>

## asio::detail::reactive_descriptor_service::async_read_some

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 408 · function

```
void asio::detail::reactive_descriptor_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 408–440

```
412 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
415 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
419 Операция — typedef descriptor_read_op<MutableBufferSequence, Handler, IoExecutor> op;
420 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
422 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, buffers, handler, io_ex)
425 Если (slot.is_connected())
427   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.descriptor_, reactor::read_op)
433 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_read_some"))
436 Вызывает start_op(impl, reactor::read_op, p.p, is_continuation, true, buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::all_empty(buffers), &io_ex, 0)
439 Записывает в p.v значение p.p = 0
```

<a id="sym-2075221"></a>

## asio::detail::reactive_descriptor_service::async_read_some

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 444 · function

```
void asio::detail::reactive_descriptor_service::async_read_some(implementation_type & impl,const null_buffers &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 444–474

```
447 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
450 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
454 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
455 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
457 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
460 Если (slot.is_connected())
462   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.descriptor_, reactor::read_op)
468 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_read_some(null_buffers)"))
471 Вызывает start_op(impl, reactor::read_op, p.p, is_continuation, false, false, &io_ex, 0)
473 Записывает в p.v значение p.p = 0
```

<a id="sym-2075222"></a>

## asio::detail::reactive_descriptor_service::do_start_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 478 · prototype

```
ASIO_DECL void asio::detail::reactive_descriptor_service::do_start_op(implementation_type & impl,int op_type,reactor_op * op,bool is_continuation,bool is_non_blocking,bool noop,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start the asynchronous operation.
```

<a id="sym-2075223"></a>

## asio::detail::reactive_descriptor_service::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 486 · function

```
void asio::detail::reactive_descriptor_service::start_op(implementation_type & impl,int op_type,Op * op,bool is_continuation,bool is_non_blocking,bool noop,const void * io_ex,...)
```

Возвращает результат do_start_op с аргументами impl, op_type, op, is_continuation, is_non_blocking, noop, &Op::do_immediate, io_ex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–492

```
490 Возвращает do_start_op(impl, op_type, op, is_continuation, is_non_blocking, noop, &Op::do_immediate, io_ex)
```

<a id="sym-2075224"></a>

## asio::detail::reactive_descriptor_service::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 497 · function

```
void asio::detail::reactive_descriptor_service::start_op(implementation_type & impl,int op_type,Op * op,bool is_continuation,bool is_non_blocking,bool noop,const void *,enable_if_t<is_same<typename associated_immediate_executor<typename Op::handler_type,typename Op::io_executor_type>::asio_associated_immediate_executor_is_unspecialised,void>::value> *)
```

Возвращает результат do_start_op с аргументами impl, op_type, op, is_continuation, is_non_blocking, noop, &reactor::call_post_immediate_completion, &reactor_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–511

```
509 Возвращает do_start_op(impl, op_type, op, is_continuation, is_non_blocking, noop, &reactor::call_post_immediate_completion, &reactor_)
```

<a id="sym-2075225"></a>

## asio::detail::reactive_descriptor_service::reactor_op_cancellation::reactor_op_cancellation

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 517 · function

```
asio::detail::reactive_descriptor_service::reactor_op_cancellation::reactor_op_cancellation(reactor * r,reactor::per_descriptor_data * p,int d,int o)
```

AST · строки 517–524

```
519 Инициализирует — : reactor_(r), reactor_data_(p), descriptor_(d), op_type_(o)
523 Пустое тело функции.
```

<a id="sym-2075226"></a>

## asio::detail::reactive_descriptor_service::reactor_op_cancellation::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_descriptor_service.hpp, строка 526 · function

```
void asio::detail::reactive_descriptor_service::reactor_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 526–536

```
528 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
533   Вызывает reactor_->cancel_ops_by_key(descriptor_, *reactor_data_, op_type_, this)
```

<a id="sym-2075227"></a>

## asio::detail::reactive_null_buffers_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_null_buffers_op.hpp, строка 38 · prototype

```
asio::detail::reactive_null_buffers_op::ASIO_DEFINE_HANDLER_PTR(reactive_null_buffers_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075228"></a>

## asio::detail::reactive_null_buffers_op::reactive_null_buffers_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_null_buffers_op.hpp, строка 40 · function

```
asio::detail::reactive_null_buffers_op::reactive_null_buffers_op(const asio::error_code & success_ec,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 40–47

```
42 Инициализирует — : reactor_op(success_ec, &reactive_null_buffers_op::do_perform, &reactive_null_buffers_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
46 Пустое тело функции.
```

<a id="sym-2075229"></a>

## asio::detail::reactive_null_buffers_op::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_null_buffers_op.hpp, строка 49 · function

```
status asio::detail::reactive_null_buffers_op::do_perform(reactor_op *)
```

AST · строки 49–52

```
51 Возвращает done
```

<a id="sym-2075230"></a>

## asio::detail::reactive_null_buffers_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_null_buffers_op.hpp, строка 54 · function

```
void asio::detail::reactive_null_buffers_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 54–89

```
59 Вызывает ASIO_ASSUME(base != 0)
60 Объявляет — reactive_null_buffers_op* o(static_cast<reactive_null_buffers_op*>(base));
61 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
63 Вызывает ASIO_HANDLER_COMPLETION((*o))
66 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
76 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
78 Записывает в p.h значение asio::detail::addressof(handler.handler_)
79 Вызывает p.reset()
82 Если (owner)
84   Объявляет — fenced_block b(fenced_block::half);
85   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
86   Вызывает w.complete(handler, handler.handler_)
87   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075231"></a>

## asio::detail::reactive_null_buffers_op::do_immediate

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_null_buffers_op.hpp, строка 91 · function

```
void asio::detail::reactive_null_buffers_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 91–119

```
94 Вызывает ASIO_ASSUME(base != 0)
95 Объявляет — reactive_null_buffers_op* o(static_cast<reactive_null_buffers_op*>(base));
96 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
98 Вызывает ASIO_HANDLER_COMPLETION((*o))
101 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
111 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
113 Записывает в p.h значение asio::detail::addressof(handler.handler_)
114 Вызывает p.reset()
116 Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
117 Вызывает w.complete(handler, handler.handler_, io_ex)
118 Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075232"></a>

## asio::detail::reactive_socket_accept_op_base::reactive_socket_accept_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_accept_op.hpp, строка 37 · function

```
asio::detail::reactive_socket_accept_op_base::reactive_socket_accept_op_base(const asio::error_code & success_ec,socket_type socket,socket_ops::state_type state,Socket & peer,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,func_type complete_func)
```

AST · строки 37–50

```
41 Инициализирует — : reactor_op(success_ec, &reactive_socket_accept_op_base::do_perform, complete_func), socket_(socket), state_(state), peer_(peer), protocol_(protocol), peer_endpoint_(peer_endpoint), addrlen_(peer_endpoint ? peer_endpoint->capacity() : 0)
49 Пустое тело функции.
```

<a id="sym-2075233"></a>

## asio::detail::reactive_socket_accept_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_accept_op.hpp, строка 52 · function

```
status asio::detail::reactive_socket_accept_op_base::do_perform(reactor_op * base)
```

AST · строки 52–68

```
54 Вызывает ASIO_ASSUME(base != 0)
55 Объявляет — reactive_socket_accept_op_base* o( static_cast<reactive_socket_accept_op_base*>(base));
58 Объявляет — socket_type new_socket = invalid_socket;
59 Объявляет — status result = socket_ops::non_blocking_accept(o->socket_, o->state_, o->peer_endpoint_ ? o->peer_endpoint_->data() : 0, o->peer_endpoint_ ? &o->addrlen_ : 0, o->ec_, new_socket) ? done : not_done;
63 Вызывает o->new_socket_.reset(new_socket)
65 Вызывает ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_accept", o->ec_))
67 Возвращает result
```

<a id="sym-2075234"></a>

## asio::detail::reactive_socket_accept_op_base::do_assign

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_accept_op.hpp, строка 70 · function

```
void asio::detail::reactive_socket_accept_op_base::do_assign()
```

AST · строки 70–80

```
72 Если (new_socket_.get() != invalid_socket)
74   Если (peer_endpoint_)
75     Вызывает peer_endpoint_->resize(addrlen_)
76   Вызывает peer_.assign(protocol_, new_socket_.get(), ec_)
77   Если (!ec_)
78     Вызывает new_socket_.release()
```

<a id="sym-2075235"></a>

## asio::detail::reactive_socket_accept_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_accept_op.hpp, строка 101 · prototype

```
asio::detail::reactive_socket_accept_op::ASIO_DEFINE_HANDLER_PTR(reactive_socket_accept_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075236"></a>

## asio::detail::reactive_socket_accept_op::reactive_socket_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_accept_op.hpp, строка 103 · function

```
asio::detail::reactive_socket_accept_op::reactive_socket_accept_op(const asio::error_code & success_ec,socket_type socket,socket_ops::state_type state,Socket & peer,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 103–113

```
107 Инициализирует — : reactive_socket_accept_op_base<Socket, Protocol>( success_ec, socket, state, peer, protocol, peer_endpoint, &reactive_socket_accept_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
112 Пустое тело функции.
```

<a id="sym-2075237"></a>

## asio::detail::reactive_socket_accept_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_accept_op.hpp, строка 115 · function

```
void asio::detail::reactive_socket_accept_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 115–156

```
120 Вызывает ASIO_ASSUME(base != 0)
121 Объявляет — reactive_socket_accept_op* o(static_cast<reactive_socket_accept_op*>(base));
122 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
125 Если (owner)
126   Вызывает o->do_assign()
128 Вызывает ASIO_HANDLER_COMPLETION((*o))
131 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
135 Вызывает ASIO_ERROR_LOCATION(o->ec_)
143 Объявляет — detail::binder1<Handler, asio::error_code> handler(o->handler_, o->ec_);
145 Записывает в p.h значение asio::detail::addressof(handler.handler_)
146 Вызывает p.reset()
149 Если (owner)
151   Объявляет — fenced_block b(fenced_block::half);
152   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
153   Вызывает w.complete(handler, handler.handler_)
154   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075238"></a>

## asio::detail::reactive_socket_accept_op::do_immediate

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_accept_op.hpp, строка 158 · function

```
void asio::detail::reactive_socket_accept_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 158–191

```
161 Вызывает ASIO_ASSUME(base != 0)
162 Объявляет — reactive_socket_accept_op* o(static_cast<reactive_socket_accept_op*>(base));
163 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
166 Вызывает o->do_assign()
168 Вызывает ASIO_HANDLER_COMPLETION((*o))
171 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
175 Вызывает ASIO_ERROR_LOCATION(o->ec_)
183 Объявляет — detail::binder1<Handler, asio::error_code> handler(o->handler_, o->ec_);
185 Записывает в p.h значение asio::detail::addressof(handler.handler_)
186 Вызывает p.reset()
188 Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
189 Вызывает w.complete(handler, handler.handler_, io_ex)
190 Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075239"></a>

## asio::detail::reactive_socket_move_accept_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_accept_op.hpp, строка 210 · prototype

```
asio::detail::reactive_socket_move_accept_op::ASIO_DEFINE_HANDLER_PTR(reactive_socket_move_accept_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075240"></a>

## asio::detail::reactive_socket_move_accept_op::reactive_socket_move_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_accept_op.hpp, строка 212 · function

```
asio::detail::reactive_socket_move_accept_op::reactive_socket_move_accept_op(const asio::error_code & success_ec,const PeerIoExecutor & peer_io_ex,socket_type socket,socket_ops::state_type state,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 212–224

```
217 Инициализирует — : peer_socket_type(peer_io_ex), reactive_socket_accept_op_base<peer_socket_type, Protocol>( success_ec, socket, state, *this, protocol, peer_endpoint, &reactive_socket_move_accept_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
223 Пустое тело функции.
```

<a id="sym-2075241"></a>

## asio::detail::reactive_socket_move_accept_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_accept_op.hpp, строка 226 · function

```
void asio::detail::reactive_socket_move_accept_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 226–270

```
231 Вызывает ASIO_ASSUME(base != 0)
232 Объявляет — reactive_socket_move_accept_op* o( static_cast<reactive_socket_move_accept_op*>(base));
234 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
237 Если (owner)
238   Вызывает o->do_assign()
240 Вызывает ASIO_HANDLER_COMPLETION((*o))
243 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
247 Вызывает ASIO_ERROR_LOCATION(o->ec_)
255 Объявляет — detail::move_binder2<Handler, asio::error_code, peer_socket_type> handler(0, static_cast<Handler&&>(o->handler_), o->ec_, static_cast<peer_socket_type&&>(*o));
259 Записывает в p.h значение asio::detail::addressof(handler.handler_)
260 Вызывает p.reset()
263 Если (owner)
265   Объявляет — fenced_block b(fenced_block::half);
266   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
267   Вызывает w.complete(handler, handler.handler_)
268   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075242"></a>

## asio::detail::reactive_socket_move_accept_op::do_immediate

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_accept_op.hpp, строка 272 · function

```
void asio::detail::reactive_socket_move_accept_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 272–308

```
275 Вызывает ASIO_ASSUME(base != 0)
276 Объявляет — reactive_socket_move_accept_op* o( static_cast<reactive_socket_move_accept_op*>(base));
278 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
281 Вызывает o->do_assign()
283 Вызывает ASIO_HANDLER_COMPLETION((*o))
286 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
290 Вызывает ASIO_ERROR_LOCATION(o->ec_)
298 Объявляет — detail::move_binder2<Handler, asio::error_code, peer_socket_type> handler(0, static_cast<Handler&&>(o->handler_), o->ec_, static_cast<peer_socket_type&&>(*o));
302 Записывает в p.h значение asio::detail::addressof(handler.handler_)
303 Вызывает p.reset()
305 Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
306 Вызывает w.complete(handler, handler.handler_, io_ex)
307 Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075243"></a>

## asio::detail::reactive_socket_connect_op_base::reactive_socket_connect_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_connect_op.hpp, строка 35 · function

```
asio::detail::reactive_socket_connect_op_base::reactive_socket_connect_op_base(const asio::error_code & success_ec,socket_type socket,func_type complete_func)
```

AST · строки 35–41

```
37 Инициализирует — : reactor_op(success_ec, &reactive_socket_connect_op_base::do_perform, complete_func), socket_(socket)
40 Пустое тело функции.
```

<a id="sym-2075244"></a>

## asio::detail::reactive_socket_connect_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_connect_op.hpp, строка 43 · function

```
status asio::detail::reactive_socket_connect_op_base::do_perform(reactor_op * base)
```

AST · строки 43–55

```
45 Вызывает ASIO_ASSUME(base != 0)
46 Объявляет — reactive_socket_connect_op_base* o( static_cast<reactive_socket_connect_op_base*>(base));
49 Объявляет — status result = socket_ops::non_blocking_connect( o->socket_, o->ec_) ? done : not_done;
52 Вызывает ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_connect", o->ec_))
54 Возвращает result
```

<a id="sym-2075245"></a>

## asio::detail::reactive_socket_connect_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_connect_op.hpp, строка 68 · prototype

```
asio::detail::reactive_socket_connect_op::ASIO_DEFINE_HANDLER_PTR(reactive_socket_connect_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075246"></a>

## asio::detail::reactive_socket_connect_op::reactive_socket_connect_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_connect_op.hpp, строка 70 · function

```
asio::detail::reactive_socket_connect_op::reactive_socket_connect_op(const asio::error_code & success_ec,socket_type socket,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 70–77

```
72 Инициализирует — : reactive_socket_connect_op_base(success_ec, socket, &reactive_socket_connect_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
76 Пустое тело функции.
```

<a id="sym-2075247"></a>

## asio::detail::reactive_socket_connect_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_connect_op.hpp, строка 79 · function

```
void asio::detail::reactive_socket_connect_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 79–117

```
84 Вызывает ASIO_ASSUME(base != 0)
85 Объявляет — reactive_socket_connect_op* o (static_cast<reactive_socket_connect_op*>(base));
87 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
89 Вызывает ASIO_HANDLER_COMPLETION((*o))
92 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
96 Вызывает ASIO_ERROR_LOCATION(o->ec_)
104 Объявляет — detail::binder1<Handler, asio::error_code> handler(o->handler_, o->ec_);
106 Записывает в p.h значение asio::detail::addressof(handler.handler_)
107 Вызывает p.reset()
110 Если (owner)
112   Объявляет — fenced_block b(fenced_block::half);
113   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
114   Вызывает w.complete(handler, handler.handler_)
115   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075248"></a>

## asio::detail::reactive_socket_connect_op::do_immediate

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_connect_op.hpp, строка 119 · function

```
void asio::detail::reactive_socket_connect_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 119–150

```
122 Вызывает ASIO_ASSUME(base != 0)
123 Объявляет — reactive_socket_connect_op* o (static_cast<reactive_socket_connect_op*>(base));
125 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
127 Вызывает ASIO_HANDLER_COMPLETION((*o))
130 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
134 Вызывает ASIO_ERROR_LOCATION(o->ec_)
142 Объявляет — detail::binder1<Handler, asio::error_code> handler(o->handler_, o->ec_);
144 Записывает в p.h значение asio::detail::addressof(handler.handler_)
145 Вызывает p.reset()
147 Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
148 Вызывает w.complete(handler, handler.handler_, io_ex)
149 Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075249"></a>

## asio::detail::reactive_socket_recv_op_base::reactive_socket_recv_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recv_op.hpp, строка 37 · function

```
asio::detail::reactive_socket_recv_op_base::reactive_socket_recv_op_base(const asio::error_code & success_ec,socket_type socket,socket_ops::state_type state,const MutableBufferSequence & buffers,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 37–48

```
41 Инициализирует — : reactor_op(success_ec, &reactive_socket_recv_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), flags_(flags)
47 Пустое тело функции.
```

<a id="sym-2075250"></a>

## asio::detail::reactive_socket_recv_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recv_op.hpp, строка 50 · function

```
status asio::detail::reactive_socket_recv_op_base::do_perform(reactor_op * base)
```

AST · строки 50–86

```
52 Вызывает ASIO_ASSUME(base != 0)
53 Объявляет — reactive_socket_recv_op_base* o( static_cast<reactive_socket_recv_op_base*>(base));
56 Операция — typedef buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs_type;
59 Объявляет — status result;
60 Если (bufs_type::is_single_buffer)
62   Записывает в result значение socket_ops::non_blocking_recv1(o->socket_, bufs_type::first(o->buffers_).data(), bufs_type::first(o->buffers_).size(), o->flags_, (o->state_ & socket_ops::stream_oriented) != 0, o->ec_, o->bytes_transferred_) ? done : not_done
68 Иначе
70   Объявляет — bufs_type bufs(o->buffers_);
71   Записывает в result значение socket_ops::non_blocking_recv(o->socket_, bufs.buffers(), bufs.count(), o->flags_, (o->state_ & socket_ops::stream_oriented) != 0, o->ec_, o->bytes_transferred_) ? done : not_done
77 Если (result == done)
78   Если ((o->state_ & socket_ops::stream_oriented) != 0)
79     Если (o->bytes_transferred_ == 0)
80       Записывает в result значение done_and_exhausted
82 Вызывает ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_recv", o->ec_, o->bytes_transferred_))
85 Возвращает result
```

<a id="sym-2075251"></a>

## asio::detail::reactive_socket_recv_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recv_op.hpp, строка 103 · prototype

```
asio::detail::reactive_socket_recv_op::ASIO_DEFINE_HANDLER_PTR(reactive_socket_recv_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075252"></a>

## asio::detail::reactive_socket_recv_op::reactive_socket_recv_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recv_op.hpp, строка 105 · function

```
asio::detail::reactive_socket_recv_op::reactive_socket_recv_op(const asio::error_code & success_ec,socket_type socket,socket_ops::state_type state,const MutableBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 105–114

```
109 Инициализирует — : reactive_socket_recv_op_base<MutableBufferSequence>(success_ec, socket, state, buffers, flags, &reactive_socket_recv_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
113 Пустое тело функции.
```

<a id="sym-2075253"></a>

## asio::detail::reactive_socket_recv_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recv_op.hpp, строка 116 · function

```
void asio::detail::reactive_socket_recv_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 116–153

```
121 Вызывает ASIO_ASSUME(base != 0)
122 Объявляет — reactive_socket_recv_op* o(static_cast<reactive_socket_recv_op*>(base));
123 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
125 Вызывает ASIO_HANDLER_COMPLETION((*o))
128 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
132 Вызывает ASIO_ERROR_LOCATION(o->ec_)
140 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
142 Записывает в p.h значение asio::detail::addressof(handler.handler_)
143 Вызывает p.reset()
146 Если (owner)
148   Объявляет — fenced_block b(fenced_block::half);
149   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
150   Вызывает w.complete(handler, handler.handler_)
151   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075254"></a>

## asio::detail::reactive_socket_recv_op::do_immediate

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recv_op.hpp, строка 155 · function

```
void asio::detail::reactive_socket_recv_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 155–185

```
158 Вызывает ASIO_ASSUME(base != 0)
159 Объявляет — reactive_socket_recv_op* o(static_cast<reactive_socket_recv_op*>(base));
160 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
162 Вызывает ASIO_HANDLER_COMPLETION((*o))
165 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
169 Вызывает ASIO_ERROR_LOCATION(o->ec_)
177 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
179 Записывает в p.h значение asio::detail::addressof(handler.handler_)
180 Вызывает p.reset()
182 Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
183 Вызывает w.complete(handler, handler.handler_, io_ex)
184 Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075255"></a>

## asio::detail::reactive_socket_recvfrom_op_base::reactive_socket_recvfrom_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recvfrom_op.hpp, строка 37 · function

```
asio::detail::reactive_socket_recvfrom_op_base::reactive_socket_recvfrom_op_base(const asio::error_code & success_ec,socket_type socket,int protocol_type,const MutableBufferSequence & buffers,Endpoint & endpoint,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 37–49

```
41 Инициализирует — : reactor_op(success_ec, &reactive_socket_recvfrom_op_base::do_perform, complete_func), socket_(socket), protocol_type_(protocol_type), buffers_(buffers), sender_endpoint_(endpoint), flags_(flags)
48 Пустое тело функции.
```

<a id="sym-2075256"></a>

## asio::detail::reactive_socket_recvfrom_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recvfrom_op.hpp, строка 51 · function

```
status asio::detail::reactive_socket_recvfrom_op_base::do_perform(reactor_op * base)
```

AST · строки 51–86

```
53 Вызывает ASIO_ASSUME(base != 0)
54 Объявляет — reactive_socket_recvfrom_op_base* o( static_cast<reactive_socket_recvfrom_op_base*>(base));
57 Операция — typedef buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs_type;
60 Объявляет — std::size_t addr_len = o->sender_endpoint_.capacity();
61 Объявляет — status result;
62 Если (bufs_type::is_single_buffer)
64   Записывает в result значение socket_ops::non_blocking_recvfrom1( o->socket_, bufs_type::first(o->buffers_).data(), bufs_type::first(o->buffers_).size(), o->flags_, o->sender_endpoint_.data(), &addr_len, o->ec_, o->bytes_transferred_) ? done : not_done
70 Иначе
72   Объявляет — bufs_type bufs(o->buffers_);
73   Записывает в result значение socket_ops::non_blocking_recvfrom(o->socket_, bufs.buffers(), bufs.count(), o->flags_, o->sender_endpoint_.data(), &addr_len, o->ec_, o->bytes_transferred_) ? done : not_done
79 Если (result && !o->ec_)
80   Вызывает o->sender_endpoint_.resize(addr_len)
82 Вызывает ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_recvfrom", o->ec_, o->bytes_transferred_))
85 Возвращает result
```

<a id="sym-2075257"></a>

## asio::detail::reactive_socket_recvfrom_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recvfrom_op.hpp, строка 105 · prototype

```
asio::detail::reactive_socket_recvfrom_op::ASIO_DEFINE_HANDLER_PTR(reactive_socket_recvfrom_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075258"></a>

## asio::detail::reactive_socket_recvfrom_op::reactive_socket_recvfrom_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recvfrom_op.hpp, строка 107 · function

```
asio::detail::reactive_socket_recvfrom_op::reactive_socket_recvfrom_op(const asio::error_code & success_ec,socket_type socket,int protocol_type,const MutableBufferSequence & buffers,Endpoint & endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 107–118

```
112 Инициализирует — : reactive_socket_recvfrom_op_base<MutableBufferSequence, Endpoint>( success_ec, socket, protocol_type, buffers, endpoint, flags, &reactive_socket_recvfrom_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
117 Пустое тело функции.
```

<a id="sym-2075259"></a>

## asio::detail::reactive_socket_recvfrom_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recvfrom_op.hpp, строка 120 · function

```
void asio::detail::reactive_socket_recvfrom_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 120–158

```
125 Вызывает ASIO_ASSUME(base != 0)
126 Объявляет — reactive_socket_recvfrom_op* o( static_cast<reactive_socket_recvfrom_op*>(base));
128 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
130 Вызывает ASIO_HANDLER_COMPLETION((*o))
133 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
137 Вызывает ASIO_ERROR_LOCATION(o->ec_)
145 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
147 Записывает в p.h значение asio::detail::addressof(handler.handler_)
148 Вызывает p.reset()
151 Если (owner)
153   Объявляет — fenced_block b(fenced_block::half);
154   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
155   Вызывает w.complete(handler, handler.handler_)
156   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075260"></a>

## asio::detail::reactive_socket_recvfrom_op::do_immediate

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recvfrom_op.hpp, строка 160 · function

```
void asio::detail::reactive_socket_recvfrom_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 160–191

```
163 Вызывает ASIO_ASSUME(base != 0)
164 Объявляет — reactive_socket_recvfrom_op* o( static_cast<reactive_socket_recvfrom_op*>(base));
166 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
168 Вызывает ASIO_HANDLER_COMPLETION((*o))
171 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
175 Вызывает ASIO_ERROR_LOCATION(o->ec_)
183 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
185 Записывает в p.h значение asio::detail::addressof(handler.handler_)
186 Вызывает p.reset()
188 Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
189 Вызывает w.complete(handler, handler.handler_, io_ex)
190 Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075261"></a>

## asio::detail::reactive_socket_recvmsg_op_base::reactive_socket_recvmsg_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recvmsg_op.hpp, строка 38 · function

```
asio::detail::reactive_socket_recvmsg_op_base::reactive_socket_recvmsg_op_base(const asio::error_code & success_ec,socket_type socket,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,func_type complete_func)
```

AST · строки 38–49

```
42 Инициализирует — : reactor_op(success_ec, &reactive_socket_recvmsg_op_base::do_perform, complete_func), socket_(socket), buffers_(buffers), in_flags_(in_flags), out_flags_(out_flags)
48 Пустое тело функции.
```

<a id="sym-2075262"></a>

## asio::detail::reactive_socket_recvmsg_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recvmsg_op.hpp, строка 51 · function

```
status asio::detail::reactive_socket_recvmsg_op_base::do_perform(reactor_op * base)
```

AST · строки 51–69

```
53 Вызывает ASIO_ASSUME(base != 0)
54 Объявляет — reactive_socket_recvmsg_op_base* o( static_cast<reactive_socket_recvmsg_op_base*>(base));
57 Объявляет — buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs(o->buffers_);
60 Объявляет — status result = socket_ops::non_blocking_recvmsg(o->socket_, bufs.buffers(), bufs.count(), o->in_flags_, o->out_flags_, o->ec_, o->bytes_transferred_) ? done : not_done;
65 Вызывает ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_recvmsg", o->ec_, o->bytes_transferred_))
68 Возвращает result
```

<a id="sym-2075263"></a>

## asio::detail::reactive_socket_recvmsg_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recvmsg_op.hpp, строка 86 · prototype

```
asio::detail::reactive_socket_recvmsg_op::ASIO_DEFINE_HANDLER_PTR(reactive_socket_recvmsg_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075264"></a>

## asio::detail::reactive_socket_recvmsg_op::reactive_socket_recvmsg_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recvmsg_op.hpp, строка 88 · function

```
asio::detail::reactive_socket_recvmsg_op::reactive_socket_recvmsg_op(const asio::error_code & success_ec,socket_type socket,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 88–99

```
93 Инициализирует — : reactive_socket_recvmsg_op_base<MutableBufferSequence>( success_ec, socket, buffers, in_flags, out_flags, &reactive_socket_recvmsg_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
98 Пустое тело функции.
```

<a id="sym-2075265"></a>

## asio::detail::reactive_socket_recvmsg_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recvmsg_op.hpp, строка 101 · function

```
void asio::detail::reactive_socket_recvmsg_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 101–139

```
106 Вызывает ASIO_ASSUME(base != 0)
107 Объявляет — reactive_socket_recvmsg_op* o( static_cast<reactive_socket_recvmsg_op*>(base));
109 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
111 Вызывает ASIO_HANDLER_COMPLETION((*o))
114 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
118 Вызывает ASIO_ERROR_LOCATION(o->ec_)
126 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
128 Записывает в p.h значение asio::detail::addressof(handler.handler_)
129 Вызывает p.reset()
132 Если (owner)
134   Объявляет — fenced_block b(fenced_block::half);
135   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
136   Вызывает w.complete(handler, handler.handler_)
137   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075266"></a>

## asio::detail::reactive_socket_recvmsg_op::do_immediate

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_recvmsg_op.hpp, строка 141 · function

```
void asio::detail::reactive_socket_recvmsg_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 141–172

```
144 Вызывает ASIO_ASSUME(base != 0)
145 Объявляет — reactive_socket_recvmsg_op* o( static_cast<reactive_socket_recvmsg_op*>(base));
147 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
149 Вызывает ASIO_HANDLER_COMPLETION((*o))
152 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
156 Вызывает ASIO_ERROR_LOCATION(o->ec_)
164 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
166 Записывает в p.h значение asio::detail::addressof(handler.handler_)
167 Вызывает p.reset()
169 Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
170 Вызывает w.complete(handler, handler.handler_, io_ex)
171 Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075267"></a>

## asio::detail::reactive_socket_send_op_base::reactive_socket_send_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_send_op.hpp, строка 37 · function

```
asio::detail::reactive_socket_send_op_base::reactive_socket_send_op_base(const asio::error_code & success_ec,socket_type socket,socket_ops::state_type state,const ConstBufferSequence & buffers,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 37–48

```
41 Инициализирует — : reactor_op(success_ec, &reactive_socket_send_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), flags_(flags)
47 Пустое тело функции.
```

<a id="sym-2075268"></a>

## asio::detail::reactive_socket_send_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_send_op.hpp, строка 50 · function

```
status asio::detail::reactive_socket_send_op_base::do_perform(reactor_op * base)
```

AST · строки 50–89

```
52 Вызывает ASIO_ASSUME(base != 0)
53 Объявляет — reactive_socket_send_op_base* o( static_cast<reactive_socket_send_op_base*>(base));
56 Операция — typedef buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs_type;
59 Объявляет — status result;
60 Если (bufs_type::is_single_buffer)
62   Записывает в result значение socket_ops::non_blocking_send1(o->socket_, bufs_type::first(o->buffers_).data(), bufs_type::first(o->buffers_).size(), o->flags_, o->ec_, o->bytes_transferred_) ? done : not_done
67   Если (result == done)
68     Если ((o->state_ & socket_ops::stream_oriented) != 0)
69       Если (o->bytes_transferred_ < bufs_type::first(o->buffers_).size())
70         Записывает в result значение done_and_exhausted
72 Иначе
74   Объявляет — bufs_type bufs(o->buffers_);
75   Записывает в result значение socket_ops::non_blocking_send(o->socket_, bufs.buffers(), bufs.count(), o->flags_, o->ec_, o->bytes_transferred_) ? done : not_done
79   Если (result == done)
80     Если ((o->state_ & socket_ops::stream_oriented) != 0)
81       Если (o->bytes_transferred_ < bufs.total_size())
82         Записывает в result значение done_and_exhausted
85 Вызывает ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_send", o->ec_, o->bytes_transferred_))
88 Возвращает result
```

<a id="sym-2075269"></a>

## asio::detail::reactive_socket_send_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_send_op.hpp, строка 106 · prototype

```
asio::detail::reactive_socket_send_op::ASIO_DEFINE_HANDLER_PTR(reactive_socket_send_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075270"></a>

## asio::detail::reactive_socket_send_op::reactive_socket_send_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_send_op.hpp, строка 108 · function

```
asio::detail::reactive_socket_send_op::reactive_socket_send_op(const asio::error_code & success_ec,socket_type socket,socket_ops::state_type state,const ConstBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 108–117

```
112 Инициализирует — : reactive_socket_send_op_base<ConstBufferSequence>(success_ec, socket, state, buffers, flags, &reactive_socket_send_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
116 Пустое тело функции.
```

<a id="sym-2075271"></a>

## asio::detail::reactive_socket_send_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_send_op.hpp, строка 119 · function

```
void asio::detail::reactive_socket_send_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 119–156

```
124 Вызывает ASIO_ASSUME(base != 0)
125 Объявляет — reactive_socket_send_op* o(static_cast<reactive_socket_send_op*>(base));
126 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
128 Вызывает ASIO_HANDLER_COMPLETION((*o))
131 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
135 Вызывает ASIO_ERROR_LOCATION(o->ec_)
143 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
145 Записывает в p.h значение asio::detail::addressof(handler.handler_)
146 Вызывает p.reset()
149 Если (owner)
151   Объявляет — fenced_block b(fenced_block::half);
152   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
153   Вызывает w.complete(handler, handler.handler_)
154   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075272"></a>

## asio::detail::reactive_socket_send_op::do_immediate

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_send_op.hpp, строка 158 · function

```
void asio::detail::reactive_socket_send_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 158–188

```
161 Вызывает ASIO_ASSUME(base != 0)
162 Объявляет — reactive_socket_send_op* o(static_cast<reactive_socket_send_op*>(base));
163 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
165 Вызывает ASIO_HANDLER_COMPLETION((*o))
168 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
172 Вызывает ASIO_ERROR_LOCATION(o->ec_)
180 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
182 Записывает в p.h значение asio::detail::addressof(handler.handler_)
183 Вызывает p.reset()
185 Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
186 Вызывает w.complete(handler, handler.handler_, io_ex)
187 Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075273"></a>

## asio::detail::reactive_socket_sendto_op_base::reactive_socket_sendto_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_sendto_op.hpp, строка 37 · function

```
asio::detail::reactive_socket_sendto_op_base::reactive_socket_sendto_op_base(const asio::error_code & success_ec,socket_type socket,const ConstBufferSequence & buffers,const Endpoint & endpoint,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 37–48

```
41 Инициализирует — : reactor_op(success_ec, &reactive_socket_sendto_op_base::do_perform, complete_func), socket_(socket), buffers_(buffers), destination_(endpoint), flags_(flags)
47 Пустое тело функции.
```

<a id="sym-2075274"></a>

## asio::detail::reactive_socket_sendto_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_sendto_op.hpp, строка 50 · function

```
status asio::detail::reactive_socket_sendto_op_base::do_perform(reactor_op * base)
```

AST · строки 50–81

```
52 Вызывает ASIO_ASSUME(base != 0)
53 Объявляет — reactive_socket_sendto_op_base* o( static_cast<reactive_socket_sendto_op_base*>(base));
56 Операция — typedef buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs_type;
59 Объявляет — status result;
60 Если (bufs_type::is_single_buffer)
62   Записывает в result значение socket_ops::non_blocking_sendto1(o->socket_, bufs_type::first(o->buffers_).data(), bufs_type::first(o->buffers_).size(), o->flags_, o->destination_.data(), o->destination_.size(), o->ec_, o->bytes_transferred_) ? done : not_done
68 Иначе
70   Объявляет — bufs_type bufs(o->buffers_);
71   Записывает в result значение socket_ops::non_blocking_sendto(o->socket_, bufs.buffers(), bufs.count(), o->flags_, o->destination_.data(), o->destination_.size(), o->ec_, o->bytes_transferred_) ? done : not_done
77 Вызывает ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_sendto", o->ec_, o->bytes_transferred_))
80 Возвращает result
```

<a id="sym-2075275"></a>

## asio::detail::reactive_socket_sendto_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_sendto_op.hpp, строка 99 · prototype

```
asio::detail::reactive_socket_sendto_op::ASIO_DEFINE_HANDLER_PTR(reactive_socket_sendto_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075276"></a>

## asio::detail::reactive_socket_sendto_op::reactive_socket_sendto_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_sendto_op.hpp, строка 101 · function

```
asio::detail::reactive_socket_sendto_op::reactive_socket_sendto_op(const asio::error_code & success_ec,socket_type socket,const ConstBufferSequence & buffers,const Endpoint & endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 101–111

```
105 Инициализирует — : reactive_socket_sendto_op_base<ConstBufferSequence, Endpoint>( success_ec, socket, buffers, endpoint, flags, &reactive_socket_sendto_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
110 Пустое тело функции.
```

<a id="sym-2075277"></a>

## asio::detail::reactive_socket_sendto_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_sendto_op.hpp, строка 113 · function

```
void asio::detail::reactive_socket_sendto_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 113–150

```
118 Вызывает ASIO_ASSUME(base != 0)
119 Объявляет — reactive_socket_sendto_op* o(static_cast<reactive_socket_sendto_op*>(base));
120 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
122 Вызывает ASIO_HANDLER_COMPLETION((*o))
125 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
129 Вызывает ASIO_ERROR_LOCATION(o->ec_)
137 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
139 Записывает в p.h значение asio::detail::addressof(handler.handler_)
140 Вызывает p.reset()
143 Если (owner)
145   Объявляет — fenced_block b(fenced_block::half);
146   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
147   Вызывает w.complete(handler, handler.handler_)
148   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075278"></a>

## asio::detail::reactive_socket_sendto_op::do_immediate

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_sendto_op.hpp, строка 152 · function

```
void asio::detail::reactive_socket_sendto_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 152–182

```
155 Вызывает ASIO_ASSUME(base != 0)
156 Объявляет — reactive_socket_sendto_op* o(static_cast<reactive_socket_sendto_op*>(base));
157 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
159 Вызывает ASIO_HANDLER_COMPLETION((*o))
162 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
166 Вызывает ASIO_ERROR_LOCATION(o->ec_)
174 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
176 Записывает в p.h значение asio::detail::addressof(handler.handler_)
177 Вызывает p.reset()
179 Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
180 Вызывает w.complete(handler, handler.handler_, io_ex)
181 Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075279"></a>

## asio::detail::reactive_socket_service::implementation_type::implementation_type

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 67 · function

```
asio::detail::reactive_socket_service::implementation_type::implementation_type()
```

AST · строки 67–70

```
68 Инициализирует — : protocol_(endpoint_type().protocol())
69 Пустое тело функции.
```

<a id="sym-2075280"></a>

## asio::detail::reactive_socket_service::reactive_socket_service

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 77 · function

```
asio::detail::reactive_socket_service::reactive_socket_service(execution_context & context)
```

AST · строки 77–82

```
78 Инициализирует — : execution_context_service_base< reactive_socket_service<Protocol>>(context), reactive_socket_service_base(context)
81 Пустое тело функции.
```

<a id="sym-2075281"></a>

## asio::detail::reactive_socket_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 85 · function

```
void asio::detail::reactive_socket_service::shutdown()
```

Передаёт управление this->base_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает this->base_shutdown()
```

<a id="sym-2075282"></a>

## asio::detail::reactive_socket_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 91 · function

```
void asio::detail::reactive_socket_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 91–98

```
94 Вызывает this->base_move_construct(impl, other_impl)
96 Записывает в impl.protocol_ значение other_impl.protocol_
97 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
```

<a id="sym-2075283"></a>

## asio::detail::reactive_socket_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 101 · function

```
void asio::detail::reactive_socket_service::move_assign(implementation_type & impl,reactive_socket_service_base & other_service,implementation_type & other_impl)
```

AST · строки 101–109

```
105 Вызывает this->base_move_assign(impl, other_service, other_impl)
107 Записывает в impl.protocol_ значение other_impl.protocol_
108 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
```

<a id="sym-2075284"></a>

## asio::detail::reactive_socket_service::converting_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 113 · function

```
void asio::detail::reactive_socket_service::converting_move_construct(implementation_type & impl,reactive_socket_service<Protocol1> &,typename reactive_socket_service<Protocol1>::implementation_type & other_impl)
```

AST с фрагментами · строки 113–122

```
118 Вызывает this->base_move_construct(impl, other_impl)
120 Записывает в impl.protocol_ значение protocol_type(other_impl.protocol_)
121 Обновляет other_impl.protocol_ операцией = typename с Protocol1::endpoint().protocol()
```

<a id="sym-2075285"></a>

## asio::detail::reactive_socket_service::open

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 125 · function

```
asio::error_code asio::detail::reactive_socket_service::open(implementation_type & impl,const protocol_type & protocol,asio::error_code & ec)
```

AST · строки 125–134

```
128 Если (!do_open(impl, protocol.family(), protocol.type(), protocol.protocol(), ec))
130   Записывает в impl.protocol_ значение protocol
132 Вызывает ASIO_ERROR_LOCATION(ec)
133 Возвращает ec
```

<a id="sym-2075286"></a>

## asio::detail::reactive_socket_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 137 · function

```
asio::error_code asio::detail::reactive_socket_service::assign(implementation_type & impl,const protocol_type & protocol,const native_handle_type & native_socket,asio::error_code & ec)
```

AST · строки 137–146

```
141 Если (!do_assign(impl, protocol.type(), native_socket, ec))
142   Записывает в impl.protocol_ значение protocol
144 Вызывает ASIO_ERROR_LOCATION(ec)
145 Возвращает ec
```

<a id="sym-2075287"></a>

## asio::detail::reactive_socket_service::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 149 · function

```
native_handle_type asio::detail::reactive_socket_service::native_handle(implementation_type & impl)
```

AST · строки 149–152

```
151 Возвращает impl.socket_
```

<a id="sym-2075288"></a>

## asio::detail::reactive_socket_service::bind

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 155 · function

```
asio::error_code asio::detail::reactive_socket_service::bind(implementation_type & impl,const endpoint_type & endpoint,asio::error_code & ec)
```

AST · строки 155–162

```
158 Вызывает socket_ops::bind(impl.socket_, endpoint.data(), endpoint.size(), ec)
160 Вызывает ASIO_ERROR_LOCATION(ec)
161 Возвращает ec
```

<a id="sym-2075289"></a>

## asio::detail::reactive_socket_service::set_option

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 166 · function

```
asio::error_code asio::detail::reactive_socket_service::set_option(implementation_type & impl,const Option & option,asio::error_code & ec)
```

AST · строки 166–175

```
169 Вызывает socket_ops::setsockopt(impl.socket_, impl.state_, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), option.size(impl.protocol_), ec)
173 Вызывает ASIO_ERROR_LOCATION(ec)
174 Возвращает ec
```

<a id="sym-2075290"></a>

## asio::detail::reactive_socket_service::get_option

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 179 · function

```
asio::error_code asio::detail::reactive_socket_service::get_option(const implementation_type & impl,Option & option,asio::error_code & ec) const
```

AST · строки 179–191

```
182 Объявляет — std::size_t size = option.size(impl.protocol_);
183 Вызывает socket_ops::getsockopt(impl.socket_, impl.state_, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), &size, ec)
186 Если (!ec)
187   Вызывает option.resize(impl.protocol_, size)
189 Вызывает ASIO_ERROR_LOCATION(ec)
190 Возвращает ec
```

<a id="sym-2075291"></a>

## asio::detail::reactive_socket_service::local_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 194 · function

```
endpoint_type asio::detail::reactive_socket_service::local_endpoint(const implementation_type & impl,asio::error_code & ec) const
```

AST · строки 194–206

```
197 Объявляет — endpoint_type endpoint;
198 Объявляет — std::size_t addr_len = endpoint.capacity();
199 Если (socket_ops::getsockname(impl.socket_, endpoint.data(), &addr_len, ec))
201   Вызывает ASIO_ERROR_LOCATION(ec)
202   Возвращает endpoint_type()
204 Вызывает endpoint.resize(addr_len)
205 Возвращает endpoint
```

<a id="sym-2075292"></a>

## asio::detail::reactive_socket_service::remote_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 209 · function

```
endpoint_type asio::detail::reactive_socket_service::remote_endpoint(const implementation_type & impl,asio::error_code & ec) const
```

AST · строки 209–222

```
212 Объявляет — endpoint_type endpoint;
213 Объявляет — std::size_t addr_len = endpoint.capacity();
214 Если (socket_ops::getpeername(impl.socket_, endpoint.data(), &addr_len, false, ec))
217   Вызывает ASIO_ERROR_LOCATION(ec)
218   Возвращает endpoint_type()
220 Вызывает endpoint.resize(addr_len)
221 Возвращает endpoint
```

<a id="sym-2075293"></a>

## asio::detail::reactive_socket_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 225 · function

```
asio::error_code asio::detail::reactive_socket_service::shutdown(base_implementation_type & impl,socket_base::shutdown_type what,asio::error_code & ec)
```

AST · строки 225–232

```
228 Вызывает socket_ops::shutdown(impl.socket_, what, ec)
230 Вызывает ASIO_ERROR_LOCATION(ec)
231 Возвращает ec
```

<a id="sym-2075294"></a>

## asio::detail::reactive_socket_service::send_to

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 237 · function

```
size_t asio::detail::reactive_socket_service::send_to(implementation_type & impl,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 237–262

```
241 Операция — typedef buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs_type;
244 Объявляет — size_t n;
245 Если (bufs_type::is_single_buffer)
247   Записывает в n значение socket_ops::sync_sendto1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, destination.data(), destination.size(), ec)
252 Иначе
254   Объявляет — bufs_type bufs(buffers);
255   Записывает в n значение socket_ops::sync_sendto(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, destination.data(), destination.size(), ec)
260 Вызывает ASIO_ERROR_LOCATION(ec)
261 Возвращает n
```

<a id="sym-2075295"></a>

## asio::detail::reactive_socket_service::send_to

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 265 · function

```
size_t asio::detail::reactive_socket_service::send_to(implementation_type & impl,const null_buffers &,const endpoint_type &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 265–274

```
270 Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
272 Вызывает ASIO_ERROR_LOCATION(ec)
273 Возвращает 0
```

<a id="sym-2075296"></a>

## asio::detail::reactive_socket_service::async_send_to

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 279 · function

```
void asio::detail::reactive_socket_service::async_send_to(implementation_type & impl,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 279–312

```
284 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
287 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
291 Операция — typedef reactive_socket_sendto_op<ConstBufferSequence, endpoint_type, Handler, IoExecutor> op;
293 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
295 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, buffers, destination, flags, handler, io_ex)
299 Если (slot.is_connected())
301   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::write_op)
306 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_send_to"))
309 Вызывает start_op(impl, reactor::write_op, p.p, is_continuation, true, false, &io_ex, 0)
311 Записывает в p.v значение p.p = 0
```

<a id="sym-2075297"></a>

## asio::detail::reactive_socket_service::async_send_to

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 316 · function

```
void asio::detail::reactive_socket_service::async_send_to(implementation_type & impl,const null_buffers &,const endpoint_type &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 316–346

```
320 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
323 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
327 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
328 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
330 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
333 Если (slot.is_connected())
335   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::write_op)
340 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_send_to(null_buffers)"))
343 Вызывает start_op(impl, reactor::write_op, p.p, is_continuation, false, false, &io_ex, 0)
345 Записывает в p.v значение p.p = 0
```

<a id="sym-2075298"></a>

## asio::detail::reactive_socket_service::receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 351 · function

```
size_t asio::detail::reactive_socket_service::receive_from(implementation_type & impl,const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 351–379

```
356 Операция — typedef buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs_type;
359 Объявляет — std::size_t addr_len = sender_endpoint.capacity();
360 Объявляет — std::size_t n;
361 Если (bufs_type::is_single_buffer)
363   Записывает в n значение socket_ops::sync_recvfrom1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, sender_endpoint.data(), &addr_len, ec)
367 Иначе
369   Объявляет — bufs_type bufs(buffers);
370   Записывает в n значение socket_ops::sync_recvfrom(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, sender_endpoint.data(), &addr_len, ec)
374 Если (!ec)
375   Вызывает sender_endpoint.resize(addr_len)
377 Вызывает ASIO_ERROR_LOCATION(ec)
378 Возвращает n
```

<a id="sym-2075299"></a>

## asio::detail::reactive_socket_service::receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 382 · function

```
size_t asio::detail::reactive_socket_service::receive_from(implementation_type & impl,const null_buffers &,endpoint_type & sender_endpoint,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 382–394

```
387 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
390 Записывает в sender_endpoint значение endpoint_type()
392 Вызывает ASIO_ERROR_LOCATION(ec)
393 Возвращает 0
```

<a id="sym-2075300"></a>

## asio::detail::reactive_socket_service::async_receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 401 · function

```
void asio::detail::reactive_socket_service::async_receive_from(implementation_type & impl,const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 401–437

```
406 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
409 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
413 Операция — typedef reactive_socket_recvfrom_op<MutableBufferSequence, endpoint_type, Handler, IoExecutor> op;
415 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
417 Объявляет — int protocol = impl.protocol_.type();
418 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, protocol, buffers, sender_endpoint, flags, handler, io_ex)
422 Если (slot.is_connected())
424   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
429 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_from"))
432 Вызывает start_op(impl, (flags & socket_base::message_out_of_band) ? reactor::except_op : reactor::read_op, p.p, is_continuation, true, false, &io_ex, 0)
436 Записывает в p.v значение p.p = 0
```

<a id="sym-2075301"></a>

## asio::detail::reactive_socket_service::async_receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 441 · function

```
void asio::detail::reactive_socket_service::async_receive_from(implementation_type & impl,const null_buffers &,endpoint_type & sender_endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 441–476

```
445 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
448 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
452 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
453 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
455 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
458 Если (slot.is_connected())
460   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
465 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_from(null_buffers)"))
469 Записывает в sender_endpoint значение endpoint_type()
471 Вызывает start_op(impl, (flags & socket_base::message_out_of_band) ? reactor::except_op : reactor::read_op, p.p, is_continuation, false, false, &io_ex, 0)
475 Записывает в p.v значение p.p = 0
```

<a id="sym-2075302"></a>

## asio::detail::reactive_socket_service::accept

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 480 · function

```
asio::error_code asio::detail::reactive_socket_service::accept(implementation_type & impl,Socket & peer,endpoint_type * peer_endpoint,asio::error_code & ec)
```

AST · строки 480–508

```
484 Если (peer.is_open())
486   Записывает в ec значение asio::error::already_open
487   Вызывает ASIO_ERROR_LOCATION(ec)
488   Возвращает ec
491 Объявляет — std::size_t addr_len = peer_endpoint ? peer_endpoint->capacity() : 0;
492 Объявляет — socket_holder new_socket(socket_ops::sync_accept(impl.socket_, impl.state_, peer_endpoint ? peer_endpoint->data() : 0, peer_endpoint ? &addr_len : 0, ec));
497 Если (new_socket.get() != invalid_socket)
499   Если (peer_endpoint)
500     Вызывает peer_endpoint->resize(addr_len)
501   Вызывает peer.assign(impl.protocol_, new_socket.get(), ec)
502   Если (!ec)
503     Вызывает new_socket.release()
506 Вызывает ASIO_ERROR_LOCATION(ec)
507 Возвращает ec
```

<a id="sym-2075303"></a>

## asio::detail::reactive_socket_service::async_accept

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 513 · function

```
void asio::detail::reactive_socket_service::async_accept(implementation_type & impl,Socket & peer,endpoint_type * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 513–542

```
516 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
519 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
523 Операция — typedef reactive_socket_accept_op<Socket, Protocol, Handler, IoExecutor> op;
524 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
526 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, peer, impl.protocol_, peer_endpoint, handler, io_ex)
530 Если (slot.is_connected() && !peer.is_open())
532   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
537 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_accept"))
540 Вызывает start_accept_op(impl, p.p, is_continuation, peer.is_open(), &io_ex, 0)
541 Записывает в p.v значение p.p = 0
```

<a id="sym-2075304"></a>

## asio::detail::reactive_socket_service::async_move_accept

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 547 · function

```
void asio::detail::reactive_socket_service::async_move_accept(implementation_type & impl,const PeerIoExecutor & peer_io_ex,endpoint_type * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 547–578

```
551 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
554 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
558 Операция — typedef reactive_socket_move_accept_op<Protocol, PeerIoExecutor, Handler, IoExecutor> op;
560 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
562 Записывает в p.p значение new (p.v) op(success_ec_, peer_io_ex, impl.socket_, impl.state_, impl.protocol_, peer_endpoint, handler, io_ex)
566 Если (slot.is_connected())
568   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
573 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_accept"))
576 Вызывает start_accept_op(impl, p.p, is_continuation, false, &io_ex, 0)
577 Записывает в p.v значение p.p = 0
```

<a id="sym-2075305"></a>

## asio::detail::reactive_socket_service::connect

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 581 · function

```
asio::error_code asio::detail::reactive_socket_service::connect(implementation_type & impl,const endpoint_type & peer_endpoint,asio::error_code & ec)
```

AST · строки 581–588

```
584 Вызывает socket_ops::sync_connect(impl.socket_, peer_endpoint.data(), peer_endpoint.size(), ec)
586 Вызывает ASIO_ERROR_LOCATION(ec)
587 Возвращает ec
```

<a id="sym-2075306"></a>

## asio::detail::reactive_socket_service::async_connect

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service.hpp, строка 592 · function

```
void asio::detail::reactive_socket_service::async_connect(implementation_type & impl,const endpoint_type & peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 592–622

```
596 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
599 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
603 Операция — typedef reactive_socket_connect_op<Handler, IoExecutor> op;
604 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
606 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, handler, io_ex)
609 Если (slot.is_connected())
611   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::connect_op)
616 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_connect"))
619 Вызывает start_connect_op(impl, p.p, is_continuation, peer_endpoint.data(), peer_endpoint.size(), &io_ex, 0)
621 Записывает в p.v значение p.p = 0
```

<a id="sym-2075307"></a>

## asio::detail::reactive_socket_service_base::reactive_socket_service_base

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 68 · prototype

```
ASIO_DECL asio::detail::reactive_socket_service_base::reactive_socket_service_base(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075308"></a>

## asio::detail::reactive_socket_service_base::base_shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 71 · prototype

```
ASIO_DECL void asio::detail::reactive_socket_service_base::base_shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2075309"></a>

## asio::detail::reactive_socket_service_base::construct

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 74 · prototype

```
ASIO_DECL void asio::detail::reactive_socket_service_base::construct(base_implementation_type & impl)
```

Комментарий исходника

```
Construct a new socket implementation.
```

<a id="sym-2075310"></a>

## asio::detail::reactive_socket_service_base::base_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 77 · prototype

```
ASIO_DECL void asio::detail::reactive_socket_service_base::base_move_construct(base_implementation_type & impl,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new socket implementation.
```

<a id="sym-2075311"></a>

## asio::detail::reactive_socket_service_base::base_move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 81 · prototype

```
ASIO_DECL void asio::detail::reactive_socket_service_base::base_move_assign(base_implementation_type & impl,reactive_socket_service_base & other_service,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another socket implementation.
```

<a id="sym-2075312"></a>

## asio::detail::reactive_socket_service_base::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 86 · prototype

```
ASIO_DECL void asio::detail::reactive_socket_service_base::destroy(base_implementation_type & impl)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-2075313"></a>

## asio::detail::reactive_socket_service_base::is_open

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 89 · function

```
bool asio::detail::reactive_socket_service_base::is_open(const base_implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.socket_ и правого операнда invalid_socket.

AST · строки 89–92

```
91 Возвращает impl.socket_ != invalid_socket
```

<a id="sym-2075314"></a>

## asio::detail::reactive_socket_service_base::close

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 95 · prototype

```
ASIO_DECL asio::error_code asio::detail::reactive_socket_service_base::close(base_implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-2075315"></a>

## asio::detail::reactive_socket_service_base::release

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 99 · prototype

```
ASIO_DECL socket_type asio::detail::reactive_socket_service_base::release(base_implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Release ownership of the socket.
```

<a id="sym-2075316"></a>

## asio::detail::reactive_socket_service_base::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 103 · function

```
native_handle_type asio::detail::reactive_socket_service_base::native_handle(base_implementation_type & impl)
```

AST · строки 103–106

```
105 Возвращает impl.socket_
```

<a id="sym-2075317"></a>

## asio::detail::reactive_socket_service_base::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 109 · prototype

```
ASIO_DECL asio::error_code asio::detail::reactive_socket_service_base::cancel(base_implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the socket.
```

<a id="sym-2075318"></a>

## asio::detail::reactive_socket_service_base::at_mark

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 113 · function

```
bool asio::detail::reactive_socket_service_base::at_mark(const base_implementation_type & impl,asio::error_code & ec) const
```

Возвращает результат socket_ops::sockatmark с аргументами impl.socket_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–117

```
116 Возвращает socket_ops::sockatmark(impl.socket_, ec)
```

<a id="sym-2075319"></a>

## asio::detail::reactive_socket_service_base::available

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 120 · function

```
std::size_t asio::detail::reactive_socket_service_base::available(const base_implementation_type & impl,asio::error_code & ec) const
```

Возвращает результат socket_ops::available с аргументами impl.socket_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–124

```
123 Возвращает socket_ops::available(impl.socket_, ec)
```

<a id="sym-2075320"></a>

## asio::detail::reactive_socket_service_base::listen

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 127 · function

```
asio::error_code asio::detail::reactive_socket_service_base::listen(base_implementation_type & impl,int backlog,asio::error_code & ec)
```

AST · строки 127–132

```
130 Вызывает socket_ops::listen(impl.socket_, backlog, ec)
131 Возвращает ec
```

<a id="sym-2075321"></a>

## asio::detail::reactive_socket_service_base::io_control

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 136 · function

```
asio::error_code asio::detail::reactive_socket_service_base::io_control(base_implementation_type & impl,IO_Control_Command & command,asio::error_code & ec)
```

AST · строки 136–142

```
139 Вызывает socket_ops::ioctl(impl.socket_, impl.state_, command.name(), static_cast<ioctl_arg_type*>(command.data()), ec)
141 Возвращает ec
```

<a id="sym-2075322"></a>

## asio::detail::reactive_socket_service_base::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 145 · function

```
bool asio::detail::reactive_socket_service_base::non_blocking(const base_implementation_type & impl) const
```

AST · строки 145–148

```
147 Возвращает (impl.state_ & socket_ops::user_set_non_blocking) != 0
```

<a id="sym-2075323"></a>

## asio::detail::reactive_socket_service_base::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 151 · function

```
asio::error_code asio::detail::reactive_socket_service_base::non_blocking(base_implementation_type & impl,bool mode,asio::error_code & ec)
```

AST · строки 151–156

```
154 Вызывает socket_ops::set_user_non_blocking(impl.socket_, impl.state_, mode, ec)
155 Возвращает ec
```

<a id="sym-2075324"></a>

## asio::detail::reactive_socket_service_base::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 159 · function

```
bool asio::detail::reactive_socket_service_base::native_non_blocking(const base_implementation_type & impl) const
```

AST · строки 159–162

```
161 Возвращает (impl.state_ & socket_ops::internal_non_blocking) != 0
```

<a id="sym-2075325"></a>

## asio::detail::reactive_socket_service_base::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 165 · function

```
asio::error_code asio::detail::reactive_socket_service_base::native_non_blocking(base_implementation_type & impl,bool mode,asio::error_code & ec)
```

AST · строки 165–170

```
168 Вызывает socket_ops::set_internal_non_blocking(impl.socket_, impl.state_, mode, ec)
169 Возвращает ec
```

<a id="sym-2075326"></a>

## asio::detail::reactive_socket_service_base::wait

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 174 · function

```
asio::error_code asio::detail::reactive_socket_service_base::wait(base_implementation_type & impl,socket_base::wait_type w,asio::error_code & ec)
```

AST · строки 174–194

```
177 Выбор ветви — switch (w)
179   Ветка socket_base::wait_read
180     Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
181     Выходит из ближайшего цикла или switch — break;
182   Ветка socket_base::wait_write
183     Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
184     Выходит из ближайшего цикла или switch — break;
185   Ветка socket_base::wait_error
186     Вызывает socket_ops::poll_error(impl.socket_, impl.state_, -1, ec)
187     Выходит из ближайшего цикла или switch — break;
188   Ветка default
189     Записывает в ec значение asio::error::invalid_argument
190     Выходит из ближайшего цикла или switch — break;
193 Возвращает ec
```

<a id="sym-2075327"></a>

## asio::detail::reactive_socket_service_base::async_wait

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 199 · function

```
void asio::detail::reactive_socket_service_base::async_wait(base_implementation_type & impl,socket_base::wait_type w,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 199–247

```
202 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
205 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
209 Операция — typedef reactive_wait_op<Handler, IoExecutor> op;
210 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
212 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
214 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_wait"))
217 Объявляет — int op_type;
218 Выбор ветви — switch (w)
220   Ветка socket_base::wait_read
221     Записывает в op_type значение reactor::read_op
222     Выходит из ближайшего цикла или switch — break;
223   Ветка socket_base::wait_write
224     Записывает в op_type значение reactor::write_op
225     Выходит из ближайшего цикла или switch — break;
226   Ветка socket_base::wait_error
227     Записывает в op_type значение reactor::except_op
228     Выходит из ближайшего цикла или switch — break;
229   Ветка default
230     Записывает в p.p->ec_ значение asio::error::invalid_argument
231     Вызывает start_op(impl, reactor::read_op, p.p, is_continuation, false, true, &io_ex, 0)
233     Записывает в p.v значение p.p = 0
234     Завершает вызов без значения
238 Если (slot.is_connected())
240   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, op_type)
245 Вызывает start_op(impl, op_type, p.p, is_continuation, false, false, &io_ex, 0)
246 Записывает в p.v значение p.p = 0
```

<a id="sym-2075328"></a>

## asio::detail::reactive_socket_service_base::send

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 251 · function

```
size_t asio::detail::reactive_socket_service_base::send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 251–270

```
255 Операция — typedef buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs_type;
258 Если (bufs_type::is_single_buffer)
260   Возвращает socket_ops::sync_send1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, ec)
264 Иначе
266   Объявляет — bufs_type bufs(buffers);
267   Возвращает socket_ops::sync_send(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, bufs.all_empty(), ec)
```

<a id="sym-2075329"></a>

## asio::detail::reactive_socket_service_base::send

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 273 · function

```
size_t asio::detail::reactive_socket_service_base::send(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 273–280

```
277 Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
279 Возвращает 0
```

<a id="sym-2075330"></a>

## asio::detail::reactive_socket_service_base::async_send

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 285 · function

```
void asio::detail::reactive_socket_service_base::async_send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 285–319

```
289 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
292 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
296 Операция — typedef reactive_socket_send_op< ConstBufferSequence, Handler, IoExecutor> op;
298 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
300 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, flags, handler, io_ex)
304 Если (slot.is_connected())
306   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::write_op)
311 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_send"))
314 Вызывает start_op(impl, reactor::write_op, p.p, is_continuation, true, ((impl.state_ & socket_ops::stream_oriented) && buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::all_empty(buffers)), &io_ex, 0)
318 Записывает в p.v значение p.p = 0
```

<a id="sym-2075331"></a>

## asio::detail::reactive_socket_service_base::async_send

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 323 · function

```
void asio::detail::reactive_socket_service_base::async_send(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 323–352

```
326 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
329 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
333 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
334 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
336 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
339 Если (slot.is_connected())
341   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::write_op)
346 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_send(null_buffers)"))
349 Вызывает start_op(impl, reactor::write_op, p.p, is_continuation, false, false, &io_ex, 0)
351 Записывает в p.v значение p.p = 0
```

<a id="sym-2075332"></a>

## asio::detail::reactive_socket_service_base::receive

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 356 · function

```
size_t asio::detail::reactive_socket_service_base::receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 356–375

```
360 Операция — typedef buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs_type;
363 Если (bufs_type::is_single_buffer)
365   Возвращает socket_ops::sync_recv1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, ec)
369 Иначе
371   Объявляет — bufs_type bufs(buffers);
372   Возвращает socket_ops::sync_recv(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, bufs.all_empty(), ec)
```

<a id="sym-2075333"></a>

## asio::detail::reactive_socket_service_base::receive

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 378 · function

```
size_t asio::detail::reactive_socket_service_base::receive(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 378–385

```
382 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
384 Возвращает 0
```

<a id="sym-2075334"></a>

## asio::detail::reactive_socket_service_base::async_receive

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 391 · function

```
void asio::detail::reactive_socket_service_base::async_receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 391–429

```
395 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
398 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
402 Операция — typedef reactive_socket_recv_op< MutableBufferSequence, Handler, IoExecutor> op;
404 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
406 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, flags, handler, io_ex)
410 Если (slot.is_connected())
412   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
417 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive"))
420 Вызывает start_op(impl, (flags & socket_base::message_out_of_band) ? reactor::except_op : reactor::read_op, p.p, is_continuation, (flags & socket_base::message_out_of_band) == 0, ((impl.state_ & socket_ops::stream_oriented) && buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::all_empty(buffers)), &io_ex, 0)
428 Записывает в p.v значение p.p = 0
```

<a id="sym-2075335"></a>

## asio::detail::reactive_socket_service_base::async_receive

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 433 · function

```
void asio::detail::reactive_socket_service_base::async_receive(base_implementation_type & impl,const null_buffers &,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 433–465

```
437 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
440 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
444 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
445 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
447 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
450 Если (slot.is_connected())
452   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
457 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive(null_buffers)"))
460 Вызывает start_op(impl, (flags & socket_base::message_out_of_band) ? reactor::except_op : reactor::read_op, p.p, is_continuation, false, false, &io_ex, 0)
464 Записывает в p.v значение p.p = 0
```

<a id="sym-2075336"></a>

## asio::detail::reactive_socket_service_base::receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 470 · function

```
size_t asio::detail::reactive_socket_service_base::receive_with_flags(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,asio::error_code & ec)
```

AST · строки 470–480

```
475 Объявляет — buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
478 Возвращает socket_ops::sync_recvmsg(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), in_flags, out_flags, ec)
```

<a id="sym-2075337"></a>

## asio::detail::reactive_socket_service_base::receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 483 · function

```
size_t asio::detail::reactive_socket_service_base::receive_with_flags(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,socket_base::message_flags & out_flags,asio::error_code & ec)
```

AST · строки 483–495

```
488 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
492 Записывает в out_flags значение 0
494 Возвращает 0
```

<a id="sym-2075338"></a>

## asio::detail::reactive_socket_service_base::async_receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 501 · function

```
void asio::detail::reactive_socket_service_base::async_receive_with_flags(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 501–537

```
506 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
509 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
513 Операция — typedef reactive_socket_recvmsg_op< MutableBufferSequence, Handler, IoExecutor> op;
515 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
517 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, buffers, in_flags, out_flags, handler, io_ex)
521 Если (slot.is_connected())
523   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
528 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_with_flags"))
531 Вызывает start_op(impl, (in_flags & socket_base::message_out_of_band) ? reactor::except_op : reactor::read_op, p.p, is_continuation, (in_flags & socket_base::message_out_of_band) == 0, false, &io_ex, 0)
536 Записывает в p.v значение p.p = 0
```

<a id="sym-2075339"></a>

## asio::detail::reactive_socket_service_base::async_receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 541 · function

```
void asio::detail::reactive_socket_service_base::async_receive_with_flags(base_implementation_type & impl,const null_buffers &,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 541–578

```
546 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
549 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
553 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
554 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
556 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
559 Если (slot.is_connected())
561   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
566 Вызывает ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_with_flags(null_buffers)"))
571 Записывает в out_flags значение 0
573 Вызывает start_op(impl, (in_flags & socket_base::message_out_of_band) ? reactor::except_op : reactor::read_op, p.p, is_continuation, false, false, &io_ex, 0)
577 Записывает в p.v значение p.p = 0
```

<a id="sym-2075340"></a>

## asio::detail::reactive_socket_service_base::do_open

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 582 · prototype

```
ASIO_DECL asio::error_code asio::detail::reactive_socket_service_base::do_open(base_implementation_type & impl,int af,int type,int protocol,asio::error_code & ec)
```

Комментарий исходника

```
Open a new socket implementation.
```

<a id="sym-2075341"></a>

## asio::detail::reactive_socket_service_base::do_assign

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 587 · prototype

```
ASIO_DECL asio::error_code asio::detail::reactive_socket_service_base::do_assign(base_implementation_type & impl,int type,const native_handle_type & native_socket,asio::error_code & ec)
```

Комментарий исходника

```
Assign a native socket to a socket implementation.
```

<a id="sym-2075342"></a>

## asio::detail::reactive_socket_service_base::do_start_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 592 · prototype

```
ASIO_DECL void asio::detail::reactive_socket_service_base::do_start_op(base_implementation_type & impl,int op_type,reactor_op * op,bool is_continuation,bool is_non_blocking,bool noop,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start the asynchronous read or write operation.
```

<a id="sym-2075343"></a>

## asio::detail::reactive_socket_service_base::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 600 · function

```
void asio::detail::reactive_socket_service_base::start_op(base_implementation_type & impl,int op_type,Op * op,bool is_continuation,bool is_non_blocking,bool noop,const void * io_ex,...)
```

Возвращает результат do_start_op с аргументами impl, op_type, op, is_continuation, is_non_blocking, noop, &Op::do_immediate, io_ex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–606

```
604 Возвращает do_start_op(impl, op_type, op, is_continuation, is_non_blocking, noop, &Op::do_immediate, io_ex)
```

<a id="sym-2075344"></a>

## asio::detail::reactive_socket_service_base::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 611 · function

```
void asio::detail::reactive_socket_service_base::start_op(base_implementation_type & impl,int op_type,Op * op,bool is_continuation,bool is_non_blocking,bool noop,const void *,enable_if_t<is_same<typename associated_immediate_executor<typename Op::handler_type,typename Op::io_executor_type>::asio_associated_immediate_executor_is_unspecialised,void>::value> *)
```

Возвращает результат do_start_op с аргументами impl, op_type, op, is_continuation, is_non_blocking, noop, &reactor::call_post_immediate_completion, &reactor_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–625

```
623 Возвращает do_start_op(impl, op_type, op, is_continuation, is_non_blocking, noop, &reactor::call_post_immediate_completion, &reactor_)
```

<a id="sym-2075345"></a>

## asio::detail::reactive_socket_service_base::do_start_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 628 · prototype

```
ASIO_DECL void asio::detail::reactive_socket_service_base::do_start_accept_op(base_implementation_type & impl,reactor_op * op,bool is_continuation,bool peer_is_open,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start the asynchronous accept operation.
```

<a id="sym-2075346"></a>

## asio::detail::reactive_socket_service_base::start_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 636 · function

```
void asio::detail::reactive_socket_service_base::start_accept_op(base_implementation_type & impl,Op * op,bool is_continuation,bool peer_is_open,const void * io_ex,...)
```

Возвращает результат do_start_accept_op с аргументами impl, op, is_continuation, peer_is_open, &Op::do_immediate, io_ex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–641

```
639 Возвращает do_start_accept_op(impl, op, is_continuation, peer_is_open, &Op::do_immediate, io_ex)
```

<a id="sym-2075347"></a>

## asio::detail::reactive_socket_service_base::start_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 646 · function

```
void asio::detail::reactive_socket_service_base::start_accept_op(base_implementation_type & impl,Op * op,bool is_continuation,bool peer_is_open,const void *,enable_if_t<is_same<typename associated_immediate_executor<typename Op::handler_type,typename Op::io_executor_type>::asio_associated_immediate_executor_is_unspecialised,void>::value> *)
```

Возвращает результат do_start_accept_op с аргументами impl, op, is_continuation, peer_is_open, &reactor::call_post_immediate_completion, &reactor_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–660

```
658 Возвращает do_start_accept_op(impl, op, is_continuation, peer_is_open, &reactor::call_post_immediate_completion, &reactor_)
```

<a id="sym-2075348"></a>

## asio::detail::reactive_socket_service_base::do_start_connect_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 663 · prototype

```
ASIO_DECL void asio::detail::reactive_socket_service_base::do_start_connect_op(base_implementation_type & impl,reactor_op * op,bool is_continuation,const void * addr,size_t addrlen,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start the asynchronous connect operation.
```

<a id="sym-2075349"></a>

## asio::detail::reactive_socket_service_base::start_connect_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 671 · function

```
void asio::detail::reactive_socket_service_base::start_connect_op(base_implementation_type & impl,Op * op,bool is_continuation,const void * addr,size_t addrlen,const void * io_ex,...)
```

Возвращает результат do_start_connect_op с аргументами impl, op, is_continuation, addr, addrlen, &Op::do_immediate, io_ex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–677

```
675 Возвращает do_start_connect_op(impl, op, is_continuation, addr, addrlen, &Op::do_immediate, io_ex)
```

<a id="sym-2075350"></a>

## asio::detail::reactive_socket_service_base::start_connect_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 682 · function

```
void asio::detail::reactive_socket_service_base::start_connect_op(base_implementation_type & impl,Op * op,bool is_continuation,const void * addr,size_t addrlen,const void *,enable_if_t<is_same<typename associated_immediate_executor<typename Op::handler_type,typename Op::io_executor_type>::asio_associated_immediate_executor_is_unspecialised,void>::value> *)
```

Возвращает результат do_start_connect_op с аргументами impl, op, is_continuation, addr, addrlen, &reactor::call_post_immediate_completion, &reactor_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–696

```
694 Возвращает do_start_connect_op(impl, op, is_continuation, addr, addrlen, &reactor::call_post_immediate_completion, &reactor_)
```

<a id="sym-2075351"></a>

## asio::detail::reactive_socket_service_base::reactor_op_cancellation::reactor_op_cancellation

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 702 · function

```
asio::detail::reactive_socket_service_base::reactor_op_cancellation::reactor_op_cancellation(reactor * r,reactor::per_descriptor_data * p,socket_type d,int o)
```

AST · строки 702–709

```
704 Инициализирует — : reactor_(r), reactor_data_(p), descriptor_(d), op_type_(o)
708 Пустое тело функции.
```

<a id="sym-2075352"></a>

## asio::detail::reactive_socket_service_base::reactor_op_cancellation::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_socket_service_base.hpp, строка 711 · function

```
void asio::detail::reactive_socket_service_base::reactor_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 711–721

```
713 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
718   Вызывает reactor_->cancel_ops_by_key(descriptor_, *reactor_data_, op_type_, this)
```

<a id="sym-2075353"></a>

## asio::detail::reactive_wait_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_wait_op.hpp, строка 38 · prototype

```
asio::detail::reactive_wait_op::ASIO_DEFINE_HANDLER_PTR(reactive_wait_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075354"></a>

## asio::detail::reactive_wait_op::reactive_wait_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_wait_op.hpp, строка 40 · function

```
asio::detail::reactive_wait_op::reactive_wait_op(const asio::error_code & success_ec,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 40–47

```
42 Инициализирует — : reactor_op(success_ec, &reactive_wait_op::do_perform, &reactive_wait_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
46 Пустое тело функции.
```

<a id="sym-2075355"></a>

## asio::detail::reactive_wait_op::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_wait_op.hpp, строка 49 · function

```
status asio::detail::reactive_wait_op::do_perform(reactor_op *)
```

AST · строки 49–52

```
51 Возвращает done
```

<a id="sym-2075356"></a>

## asio::detail::reactive_wait_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_wait_op.hpp, строка 54 · function

```
void asio::detail::reactive_wait_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 54–89

```
59 Вызывает ASIO_ASSUME(base != 0)
60 Объявляет — reactive_wait_op* o(static_cast<reactive_wait_op*>(base));
61 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
63 Вызывает ASIO_HANDLER_COMPLETION((*o))
66 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
76 Объявляет — detail::binder1<Handler, asio::error_code> handler(o->handler_, o->ec_);
78 Записывает в p.h значение asio::detail::addressof(handler.handler_)
79 Вызывает p.reset()
82 Если (owner)
84   Объявляет — fenced_block b(fenced_block::half);
85   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
86   Вызывает w.complete(handler, handler.handler_)
87   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075357"></a>

## asio::detail::reactive_wait_op::do_immediate

Source/ThirdParty/asio/1.30.2/asio/detail/reactive_wait_op.hpp, строка 91 · function

```
void asio::detail::reactive_wait_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 91–119

```
94 Вызывает ASIO_ASSUME(base != 0)
95 Объявляет — reactive_wait_op* o(static_cast<reactive_wait_op*>(base));
96 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
98 Вызывает ASIO_HANDLER_COMPLETION((*o))
101 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
111 Объявляет — detail::binder1<Handler, asio::error_code> handler(o->handler_, o->ec_);
113 Записывает в p.h значение asio::detail::addressof(handler.handler_)
114 Вызывает p.reset()
116 Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
117 Вызывает w.complete(handler, handler.handler_, io_ex)
118 Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075358"></a>

## asio::detail::reactor_op::perform

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op.hpp, строка 44 · function

```
status asio::detail::reactor_op::perform()
```

Возвращает результат perform_func_ с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает perform_func_(this)
```

<a id="sym-2075359"></a>

## asio::detail::reactor_op::reactor_op

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op.hpp, строка 52 · function

```
asio::detail::reactor_op::reactor_op(const asio::error_code & success_ec,perform_func_type perform_func,func_type complete_func)
```

AST · строки 52–60

```
54 Инициализирует — : operation(complete_func), ec_(success_ec), cancellation_key_(0), bytes_transferred_(0), perform_func_(perform_func)
59 Пустое тело функции.
```

<a id="sym-2075360"></a>

## asio::detail::reactor_op_queue::mapped_type::mapped_type

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 39 · function

```
asio::detail::reactor_op_queue::mapped_type::mapped_type()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-2075361"></a>

## asio::detail::reactor_op_queue::mapped_type::mapped_type

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 40 · function

```
asio::detail::reactor_op_queue::mapped_type::mapped_type(const mapped_type &)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-2075362"></a>

## asio::detail::reactor_op_queue::mapped_type::operator =

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 41 · function

```
void asio::detail::reactor_op_queue::mapped_type::operator =(const mapped_type &)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-2075363"></a>

## asio::detail::reactor_op_queue::reactor_op_queue

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 48 · function

```
asio::detail::reactor_op_queue::reactor_op_queue()
```

AST · строки 48–51

```
49 Инициализирует — : operations_()
50 Пустое тело функции.
```

<a id="sym-2075364"></a>

## asio::detail::reactor_op_queue::begin

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 54 · function

```
iterator asio::detail::reactor_op_queue::begin()
```

Возвращает результат operations_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает operations_.begin()
```

<a id="sym-2075365"></a>

## asio::detail::reactor_op_queue::end

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 55 · function

```
iterator asio::detail::reactor_op_queue::end()
```

Возвращает результат operations_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает operations_.end()
```

<a id="sym-2075366"></a>

## asio::detail::reactor_op_queue::enqueue_operation

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 60 · function

```
bool asio::detail::reactor_op_queue::enqueue_operation(Descriptor descriptor,reactor_op * op)
```

AST · строки 60–66

```
62 Объявляет — std::pair<iterator, bool> entry = operations_.insert(value_type(descriptor, mapped_type()));
64 Вызывает entry.first->second.push(op)
65 Возвращает entry.second
```

<a id="sym-2075367"></a>

## asio::detail::reactor_op_queue::cancel_operations

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 73 · function

```
bool asio::detail::reactor_op_queue::cancel_operations(iterator i,op_queue<operation> & ops,const asio::error_code & ec=asio::error::operation_aborted)
```

AST · строки 73–90

```
77 Если (i != operations_.end())
79   Цикл с условием — while (reactor_op* op = i->second.front())
81     Записывает в op->ec_ значение ec
82     Вызывает i->second.pop()
83     Вызывает ops.push(op)
85   Вызывает operations_.erase(i)
86   Возвращает true
89 Возвращает false
```

<a id="sym-2075368"></a>

## asio::detail::reactor_op_queue::cancel_operations

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 96 · function

```
bool asio::detail::reactor_op_queue::cancel_operations(Descriptor descriptor,op_queue<operation> & ops,const asio::error_code & ec=asio::error::operation_aborted)
```

AST · строки 96–101

```
100 Возвращает this->cancel_operations(operations_.find(descriptor), ops, ec)
```

<a id="sym-2075369"></a>

## asio::detail::reactor_op_queue::cancel_operations_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 108 · function

```
bool asio::detail::reactor_op_queue::cancel_operations_by_key(iterator i,op_queue<operation> & ops,void * cancellation_key,const asio::error_code & ec=asio::error::operation_aborted)
```

AST · строки 108–133

```
112 Объявляет — bool result = false;
113 Если (i != operations_.end())
115   Объявляет — op_queue<reactor_op> other_ops;
116   Цикл с условием — while (reactor_op* op = i->second.front())
118     Вызывает i->second.pop()
119     Если (op->cancellation_key_ == cancellation_key)
121       Записывает в op->ec_ значение ec
122       Вызывает ops.push(op)
123       Записывает в result значение true
125     Иначе
126       Вызывает other_ops.push(op)
128   Вызывает i->second.push(other_ops)
129   Если (i->second.empty())
130     Вызывает operations_.erase(i)
132 Возвращает result
```

<a id="sym-2075370"></a>

## asio::detail::reactor_op_queue::cancel_operations_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 139 · function

```
bool asio::detail::reactor_op_queue::cancel_operations_by_key(Descriptor descriptor,op_queue<operation> & ops,void * cancellation_key,const asio::error_code & ec=asio::error::operation_aborted)
```

AST · строки 139–145

```
143 Возвращает this->cancel_operations_by_key( operations_.find(descriptor), ops, cancellation_key, ec)
```

<a id="sym-2075371"></a>

## asio::detail::reactor_op_queue::empty

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 148 · function

```
bool asio::detail::reactor_op_queue::empty() const
```

Возвращает результат operations_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает operations_.empty()
```

<a id="sym-2075372"></a>

## asio::detail::reactor_op_queue::has_operation

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 154 · function

```
bool asio::detail::reactor_op_queue::has_operation(Descriptor descriptor) const
```

AST · строки 154–157

```
156 Возвращает operations_.find(descriptor) != operations_.end()
```

<a id="sym-2075373"></a>

## asio::detail::reactor_op_queue::perform_operations

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 162 · function

```
bool asio::detail::reactor_op_queue::perform_operations(iterator i,op_queue<operation> & ops)
```

AST · строки 162–181

```
164 Если (i != operations_.end())
166   Цикл с условием — while (reactor_op* op = i->second.front())
168     Если (op->perform())
170       Вызывает i->second.pop()
171       Вызывает ops.push(op)
173     Иначе
175       Возвращает true
178   Вызывает operations_.erase(i)
180 Возвращает false
```

<a id="sym-2075374"></a>

## asio::detail::reactor_op_queue::perform_operations

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 185 · function

```
bool asio::detail::reactor_op_queue::perform_operations(Descriptor descriptor,op_queue<operation> & ops)
```

AST · строки 185–188

```
187 Возвращает this->perform_operations(operations_.find(descriptor), ops)
```

<a id="sym-2075375"></a>

## asio::detail::reactor_op_queue::get_all_operations

Source/ThirdParty/asio/1.30.2/asio/detail/reactor_op_queue.hpp, строка 191 · function

```
void asio::detail::reactor_op_queue::get_all_operations(op_queue<operation> & ops)
```

AST · строки 191–200

```
193 Объявляет — iterator i = operations_.begin();
194 Цикл с условием — while (i != operations_.end())
196   Объявляет — iterator op_iter = i++;
197   Вызывает ops.push(op_iter->second)
198   Вызывает operations_.erase(op_iter)
```

<a id="sym-2075376"></a>

## asio::detail::recycling_allocator::recycling_allocator

Source/ThirdParty/asio/1.30.2/asio/detail/recycling_allocator.hpp, строка 40 · function

```
asio::detail::recycling_allocator::recycling_allocator()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-2075377"></a>

## asio::detail::recycling_allocator::recycling_allocator

Source/ThirdParty/asio/1.30.2/asio/detail/recycling_allocator.hpp, строка 45 · function

```
asio::detail::recycling_allocator::recycling_allocator(const recycling_allocator<U,Purpose> &)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-2075378"></a>

## asio::detail::recycling_allocator::allocate

Source/ThirdParty/asio/1.30.2/asio/detail/recycling_allocator.hpp, строка 49 · function

```
T * asio::detail::recycling_allocator::allocate(std::size_t n)
```

AST · строки 49–55

```
51 Объявляет — void* p = thread_info_base::allocate(Purpose(), thread_context::top_of_thread_call_stack(), sizeof(T) * n, alignof(T));
54 Возвращает static_cast<T*>(p)
```

<a id="sym-2075379"></a>

## asio::detail::recycling_allocator::deallocate

Source/ThirdParty/asio/1.30.2/asio/detail/recycling_allocator.hpp, строка 57 · function

```
void asio::detail::recycling_allocator::deallocate(T * p,std::size_t n)
```

AST · строки 57–61

```
59 Вызывает thread_info_base::deallocate(Purpose(), thread_context::top_of_thread_call_stack(), p, sizeof(T) * n)
```

<a id="sym-2075380"></a>

## asio::detail::recycling_allocator::recycling_allocator

Source/ThirdParty/asio/1.30.2/asio/detail/recycling_allocator.hpp, строка 76 · function

```
asio::detail::recycling_allocator::recycling_allocator()
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-2075381"></a>

## asio::detail::recycling_allocator::recycling_allocator

Source/ThirdParty/asio/1.30.2/asio/detail/recycling_allocator.hpp, строка 81 · function

```
asio::detail::recycling_allocator::recycling_allocator(const recycling_allocator<U,Purpose> &)
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-2075382"></a>

## asio::detail::get_recycling_allocator::get

Source/ThirdParty/asio/1.30.2/asio/detail/recycling_allocator.hpp, строка 90 · function

```
type asio::detail::get_recycling_allocator::get(const Allocator & a)
```

AST · строки 90–90

```
90 Возвращает a
```

<a id="sym-2075383"></a>

## asio::detail::get_recycling_allocator::get

Source/ThirdParty/asio/1.30.2/asio/detail/recycling_allocator.hpp, строка 97 · function

```
type asio::detail::get_recycling_allocator::get(const std::allocator<T> &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает type()
```

<a id="sym-2075384"></a>

## asio::detail::resolve_endpoint_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/resolve_endpoint_op.hpp, строка 44 · prototype

```
asio::detail::resolve_endpoint_op::ASIO_DEFINE_HANDLER_PTR(resolve_endpoint_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075385"></a>

## asio::detail::resolve_endpoint_op::resolve_endpoint_op

Source/ThirdParty/asio/1.30.2/asio/detail/resolve_endpoint_op.hpp, строка 55 · function

```
asio::detail::resolve_endpoint_op::resolve_endpoint_op(socket_ops::weak_cancel_token_type cancel_token,const endpoint_type & endpoint,scheduler_impl & sched,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 55–65

```
58 Инициализирует — : resolve_op(&resolve_endpoint_op::do_complete), cancel_token_(cancel_token), endpoint_(endpoint), scheduler_(sched), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
64 Пустое тело функции.
```

<a id="sym-2075386"></a>

## asio::detail::resolve_endpoint_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/resolve_endpoint_op.hpp, строка 67 · function

```
void asio::detail::resolve_endpoint_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 67–124

```
72 Вызывает ASIO_ASSUME(base != 0)
73 Объявляет — resolve_endpoint_op* o(static_cast<resolve_endpoint_op*>(base));
74 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
76 Если (owner && owner != &o->scheduler_)
82   Объявляет — char host_name[NI_MAXHOST] = "";
83   Объявляет — char service_name[NI_MAXSERV] = "";
84   Вызывает socket_ops::background_getnameinfo(o->cancel_token_, o->endpoint_.data(), o->endpoint_.size(), host_name, NI_MAXHOST, service_name, NI_MAXSERV, o->endpoint_.protocol().type(), o->ec_)
87   Записывает в o->results_ значение results_type::create(o->endpoint_, host_name, service_name)
90   Вызывает o->scheduler_.post_deferred_completion(o)
91   Записывает в p.v значение p.p = 0
93 Иначе
98   Вызывает ASIO_HANDLER_COMPLETION((*o))
101   Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
111   Объявляет — detail::binder2<Handler, asio::error_code, results_type> handler(o->handler_, o->ec_, o->results_);
113   Записывает в p.h значение asio::detail::addressof(handler.handler_)
114   Вызывает p.reset()
116   Если (owner)
118     Объявляет — fenced_block b(fenced_block::half);
119     Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
120     Вызывает w.complete(handler, handler.handler_)
121     Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075387"></a>

## asio::detail::resolve_op::resolve_op

Source/ThirdParty/asio/1.30.2/asio/detail/resolve_op.hpp, строка 34 · function

```
asio::detail::resolve_op::resolve_op(func_type complete_func)
```

AST · строки 34–37

```
35 Инициализирует — : operation(complete_func)
36 Пустое тело функции.
```

<a id="sym-2075388"></a>

## asio::detail::resolve_query_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/resolve_query_op.hpp, строка 45 · prototype

```
asio::detail::resolve_query_op::ASIO_DEFINE_HANDLER_PTR(resolve_query_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075389"></a>

## asio::detail::resolve_query_op::resolve_query_op

Source/ThirdParty/asio/1.30.2/asio/detail/resolve_query_op.hpp, строка 56 · function

```
asio::detail::resolve_query_op::resolve_query_op(socket_ops::weak_cancel_token_type cancel_token,const query_type & qry,scheduler_impl & sched,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 56–67

```
59 Инициализирует — : resolve_op(&resolve_query_op::do_complete), cancel_token_(cancel_token), query_(qry), scheduler_(sched), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex), addrinfo_(0)
66 Пустое тело функции.
```

<a id="sym-2075390"></a>

## asio::detail::resolve_query_op::~resolve_query_op

Source/ThirdParty/asio/1.30.2/asio/detail/resolve_query_op.hpp, строка 69 · function

```
asio::detail::resolve_query_op::~resolve_query_op()
```

AST · строки 69–73

```
71 Если (addrinfo_)
72   Вызывает socket_ops::freeaddrinfo(addrinfo_)
```

<a id="sym-2075391"></a>

## asio::detail::resolve_query_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/resolve_query_op.hpp, строка 75 · function

```
void asio::detail::resolve_query_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 75–134

```
80 Вызывает ASIO_ASSUME(base != 0)
81 Объявляет — resolve_query_op* o(static_cast<resolve_query_op*>(base));
82 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
84 Если (owner && owner != &o->scheduler_)
90   Вызывает socket_ops::background_getaddrinfo(o->cancel_token_, o->query_.host_name().c_str(), o->query_.service_name().c_str(), o->query_.hints(), &o->addrinfo_, o->ec_)
95   Вызывает o->scheduler_.post_deferred_completion(o)
96   Записывает в p.v значение p.p = 0
98 Иначе
103   Вызывает ASIO_HANDLER_COMPLETION((*o))
106   Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
116   Объявляет — detail::binder2<Handler, asio::error_code, results_type> handler(o->handler_, o->ec_, results_type());
118   Записывает в p.h значение asio::detail::addressof(handler.handler_)
119   Если (o->addrinfo_)
121     Записывает в handler.arg2_ значение results_type::create(o->addrinfo_, o->query_.host_name(), o->query_.service_name())
124   Вызывает p.reset()
126   Если (owner)
128     Объявляет — fenced_block b(fenced_block::half);
129     Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
130     Вызывает w.complete(handler, handler.handler_)
131     Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075392"></a>

## asio::detail::resolver_service::resolver_service

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service.hpp, строка 55 · function

```
asio::detail::resolver_service::resolver_service(execution_context & context)
```

AST · строки 55–59

```
56 Инициализирует — : execution_context_service_base<resolver_service<Protocol>>(context), resolver_service_base(context)
58 Пустое тело функции.
```

<a id="sym-2075393"></a>

## asio::detail::resolver_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service.hpp, строка 62 · function

```
void asio::detail::resolver_service::shutdown()
```

Передаёт управление this->base_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает this->base_shutdown()
```

<a id="sym-2075394"></a>

## asio::detail::resolver_service::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service.hpp, строка 68 · function

```
void asio::detail::resolver_service::notify_fork(execution_context::fork_event fork_ev)
```

Передаёт управление this->base_notify_fork с аргументами fork_ev. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает this->base_notify_fork(fork_ev)
```

<a id="sym-2075395"></a>

## asio::detail::resolver_service::resolve

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service.hpp, строка 74 · function

```
results_type asio::detail::resolver_service::resolve(implementation_type &,const query_type & qry,asio::error_code & ec)
```

AST · строки 74–86

```
77 Объявляет — asio::detail::addrinfo_type* address_info = 0;
79 Вызывает socket_ops::getaddrinfo(qry.host_name().c_str(), qry.service_name().c_str(), qry.hints(), &address_info, ec)
81 Объявляет — auto_addrinfo auto_address_info(address_info);
83 Вызывает ASIO_ERROR_LOCATION(ec)
84 Возвращает ec ? results_type() : results_type::create( address_info, qry.host_name(), qry.service_name())
```

<a id="sym-2075396"></a>

## asio::detail::resolver_service::async_resolve

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service.hpp, строка 90 · function

```
void asio::detail::resolver_service::async_resolve(implementation_type & impl,const query_type & qry,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 90–104

```
94 Операция — typedef resolve_query_op<Protocol, Handler, IoExecutor> op;
95 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
97 Записывает в p.p значение new (p.v) op(impl, qry, scheduler_, handler, io_ex)
99 Вызывает ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "resolver", &impl, 0, "async_resolve"))
102 Вызывает start_resolve_op(p.p)
103 Записывает в p.v значение p.p = 0
```

<a id="sym-2075397"></a>

## asio::detail::resolver_service::resolve

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service.hpp, строка 107 · function

```
results_type asio::detail::resolver_service::resolve(implementation_type &,const endpoint_type & endpoint,asio::error_code & ec)
```

AST · строки 107–119

```
110 Объявляет — char host_name[NI_MAXHOST];
111 Объявляет — char service_name[NI_MAXSERV];
112 Вызывает socket_ops::sync_getnameinfo(endpoint.data(), endpoint.size(), host_name, NI_MAXHOST, service_name, NI_MAXSERV, endpoint.protocol().type(), ec)
116 Вызывает ASIO_ERROR_LOCATION(ec)
117 Возвращает ec ? results_type() : results_type::create( endpoint, host_name, service_name)
```

<a id="sym-2075398"></a>

## asio::detail::resolver_service::async_resolve

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service.hpp, строка 123 · function

```
void asio::detail::resolver_service::async_resolve(implementation_type & impl,const endpoint_type & endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 123–137

```
127 Операция — typedef resolve_endpoint_op<Protocol, Handler, IoExecutor> op;
128 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
130 Записывает в p.p значение new (p.v) op(impl, endpoint, scheduler_, handler, io_ex)
132 Вызывает ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "resolver", &impl, 0, "async_resolve"))
135 Вызывает start_resolve_op(p.p)
136 Записывает в p.v значение p.p = 0
```

<a id="sym-2075399"></a>

## asio::detail::resolver_service_base::resolver_service_base

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 48 · prototype

```
ASIO_DECL asio::detail::resolver_service_base::resolver_service_base(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075400"></a>

## asio::detail::resolver_service_base::~resolver_service_base

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 51 · prototype

```
ASIO_DECL asio::detail::resolver_service_base::~resolver_service_base()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2075401"></a>

## asio::detail::resolver_service_base::base_shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 54 · prototype

```
ASIO_DECL void asio::detail::resolver_service_base::base_shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2075402"></a>

## asio::detail::resolver_service_base::base_notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 57 · prototype

```
ASIO_DECL void asio::detail::resolver_service_base::base_notify_fork(execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Perform any fork-related housekeeping.
```

<a id="sym-2075403"></a>

## asio::detail::resolver_service_base::construct

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 61 · prototype

```
ASIO_DECL void asio::detail::resolver_service_base::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new resolver implementation.
```

<a id="sym-2075404"></a>

## asio::detail::resolver_service_base::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 64 · prototype

```
ASIO_DECL void asio::detail::resolver_service_base::destroy(implementation_type &)
```

Комментарий исходника

```
Destroy a resolver implementation.
```

<a id="sym-2075405"></a>

## asio::detail::resolver_service_base::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 67 · prototype

```
ASIO_DECL void asio::detail::resolver_service_base::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new resolver implementation.
```

<a id="sym-2075406"></a>

## asio::detail::resolver_service_base::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 71 · prototype

```
ASIO_DECL void asio::detail::resolver_service_base::move_assign(implementation_type & impl,resolver_service_base & other_service,implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another resolver implementation.
```

<a id="sym-2075407"></a>

## asio::detail::resolver_service_base::converting_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 76 · function

```
void asio::detail::resolver_service_base::converting_move_construct(implementation_type & impl,resolver_service_base &,implementation_type & other_impl)
```

Передаёт управление move_construct с аргументами impl, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 76–80

```
79 Вызывает move_construct(impl, other_impl)
```

<a id="sym-2075408"></a>

## asio::detail::resolver_service_base::converting_move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 83 · function

```
void asio::detail::resolver_service_base::converting_move_assign(implementation_type & impl,resolver_service_base & other_service,implementation_type & other_impl)
```

Передаёт управление move_assign с аргументами impl, other_service, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 83–88

```
87 Вызывает move_assign(impl, other_service, other_impl)
```

<a id="sym-2075409"></a>

## asio::detail::resolver_service_base::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 91 · prototype

```
ASIO_DECL void asio::detail::resolver_service_base::cancel(implementation_type & impl)
```

Комментарий исходника

```
Cancel pending asynchronous operations.
```

<a id="sym-2075410"></a>

## asio::detail::resolver_service_base::start_resolve_op

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 95 · prototype

```
ASIO_DECL void asio::detail::resolver_service_base::start_resolve_op(resolve_op * op)
```

Комментарий исходника

```
Helper function to start an asynchronous resolve operation.
```

<a id="sym-2075411"></a>

## asio::detail::resolver_service_base::auto_addrinfo::auto_addrinfo

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 103 · function

```
asio::detail::resolver_service_base::auto_addrinfo::auto_addrinfo(asio::detail::addrinfo_type * ai)
```

AST · строки 103–106

```
104 Инициализирует — : ai_(ai)
105 Пустое тело функции.
```

<a id="sym-2075412"></a>

## asio::detail::resolver_service_base::auto_addrinfo::~auto_addrinfo

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 108 · function

```
asio::detail::resolver_service_base::auto_addrinfo::~auto_addrinfo()
```

AST · строки 108–112

```
110 Если (ai_)
111   Вызывает socket_ops::freeaddrinfo(ai_)
```

<a id="sym-2075413"></a>

## asio::detail::resolver_service_base::auto_addrinfo::operator asio::detail::addrinfo_type*

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 114 · function

```
asio::detail::resolver_service_base::auto_addrinfo::operator asio::detail::addrinfo_type*()
```

Границы Ctags · строки 114–117

```
116 Возвращает ai_
```

<a id="sym-2075414"></a>

## asio::detail::resolver_service_base::start_work_thread

Source/ThirdParty/asio/1.30.2/asio/detail/resolver_service_base.hpp, строка 128 · prototype

```
ASIO_DECL void asio::detail::resolver_service_base::start_work_thread()
```

Комментарий исходника

```
Start the work scheduler if it's not already running.
```

<a id="sym-2075415"></a>

## asio::detail::scheduler::scheduler

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 51 · prototype

```
ASIO_DECL asio::detail::scheduler::scheduler(asio::execution_context & ctx,int concurrency_hint=0,bool own_thread=true,get_task_func_type get_task=& scheduler::get_default_task)
```

Комментарий исходника

```
Constructor. Specifies the number of concurrent threads that are likely to
run the scheduler. If set to 1 certain optimisation are performed.
```

<a id="sym-2075416"></a>

## asio::detail::scheduler::~scheduler

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 56 · prototype

```
ASIO_DECL asio::detail::scheduler::~scheduler()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2075417"></a>

## asio::detail::scheduler::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 59 · prototype

```
ASIO_DECL void asio::detail::scheduler::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2075418"></a>

## asio::detail::scheduler::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 62 · prototype

```
ASIO_DECL void asio::detail::scheduler::init_task()
```

Комментарий исходника

```
Initialise the task, if required.
```

<a id="sym-2075419"></a>

## asio::detail::scheduler::run

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 65 · prototype

```
ASIO_DECL std::size_t asio::detail::scheduler::run(asio::error_code & ec)
```

Комментарий исходника

```
Run the event loop until interrupted or no more work.
```

<a id="sym-2075420"></a>

## asio::detail::scheduler::run_one

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 68 · prototype

```
ASIO_DECL std::size_t asio::detail::scheduler::run_one(asio::error_code & ec)
```

Комментарий исходника

```
Run until interrupted or one operation is performed.
```

<a id="sym-2075421"></a>

## asio::detail::scheduler::wait_one

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 71 · prototype

```
ASIO_DECL std::size_t asio::detail::scheduler::wait_one(long usec,asio::error_code & ec)
```

Комментарий исходника

```
Run until timeout, interrupted, or one operation is performed.
```

<a id="sym-2075422"></a>

## asio::detail::scheduler::poll

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 75 · prototype

```
ASIO_DECL std::size_t asio::detail::scheduler::poll(asio::error_code & ec)
```

Комментарий исходника

```
Poll for operations without blocking.
```

<a id="sym-2075423"></a>

## asio::detail::scheduler::poll_one

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 78 · prototype

```
ASIO_DECL std::size_t asio::detail::scheduler::poll_one(asio::error_code & ec)
```

Комментарий исходника

```
Poll for one operation without blocking.
```

<a id="sym-2075424"></a>

## asio::detail::scheduler::stop

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 81 · prototype

```
ASIO_DECL void asio::detail::scheduler::stop()
```

Комментарий исходника

```
Interrupt the event processing loop.
```

<a id="sym-2075425"></a>

## asio::detail::scheduler::stopped

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 84 · prototype

```
ASIO_DECL bool asio::detail::scheduler::stopped() const
```

Комментарий исходника

```
Determine whether the scheduler is stopped.
```

<a id="sym-2075426"></a>

## asio::detail::scheduler::restart

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 87 · prototype

```
ASIO_DECL void asio::detail::scheduler::restart()
```

Комментарий исходника

```
Restart in preparation for a subsequent run invocation.
```

<a id="sym-2075427"></a>

## asio::detail::scheduler::work_started

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 90 · function

```
void asio::detail::scheduler::work_started()
```

AST · строки 90–93

```
92 Операция — ++outstanding_work_
```

<a id="sym-2075428"></a>

## asio::detail::scheduler::compensating_work_started

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 97 · prototype

```
ASIO_DECL void asio::detail::scheduler::compensating_work_started()
```

Комментарий исходника

```
Used to compensate for a forthcoming work_finished call. Must be called
from within a scheduler-owned thread.
```

<a id="sym-2075429"></a>

## asio::detail::scheduler::work_finished

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 100 · function

```
void asio::detail::scheduler::work_finished()
```

AST · строки 100–104

```
102 Если (--outstanding_work_ == 0)
103   Вызывает stop()
```

<a id="sym-2075430"></a>

## asio::detail::scheduler::can_dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 107 · prototype

```
ASIO_DECL bool asio::detail::scheduler::can_dispatch()
```

Комментарий исходника

```
Return whether a handler can be dispatched immediately.
```

<a id="sym-2075431"></a>

## asio::detail::scheduler::capture_current_exception

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 110 · prototype

```
ASIO_DECL void asio::detail::scheduler::capture_current_exception()
```

Комментарий исходника

```
Capture the current exception so it can be rethrown from a run function.
```

<a id="sym-2075432"></a>

## asio::detail::scheduler::post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 114 · prototype

```
ASIO_DECL void asio::detail::scheduler::post_immediate_completion(operation * op,bool is_continuation)
```

Комментарий исходника

```
Request invocation of the given operation and return immediately. Assumes
that work_started() has not yet been called for the operation.
```

<a id="sym-2075433"></a>

## asio::detail::scheduler::post_immediate_completions

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 119 · prototype

```
ASIO_DECL void asio::detail::scheduler::post_immediate_completions(std::size_t n,op_queue<operation> & ops,bool is_continuation)
```

Комментарий исходника

```
Request invocation of the given operations and return immediately. Assumes
that work_started() has not yet been called for the operations.
```

<a id="sym-2075434"></a>

## asio::detail::scheduler::post_deferred_completion

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 124 · prototype

```
ASIO_DECL void asio::detail::scheduler::post_deferred_completion(operation * op)
```

Комментарий исходника

```
Request invocation of the given operation and return immediately. Assumes
that work_started() was previously called for the operation.
```

<a id="sym-2075435"></a>

## asio::detail::scheduler::post_deferred_completions

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 128 · prototype

```
ASIO_DECL void asio::detail::scheduler::post_deferred_completions(op_queue<operation> & ops)
```

Комментарий исходника

```
Request invocation of the given operations and return immediately. Assumes
that work_started() was previously called for each operation.
```

<a id="sym-2075436"></a>

## asio::detail::scheduler::do_dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 132 · prototype

```
ASIO_DECL void asio::detail::scheduler::do_dispatch(operation * op)
```

Комментарий исходника

```
Enqueue the given operation following a failed attempt to dispatch the
operation for immediate invocation.
```

<a id="sym-2075437"></a>

## asio::detail::scheduler::abandon_operations

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 136 · prototype

```
ASIO_DECL void asio::detail::scheduler::abandon_operations(op_queue<operation> & ops)
```

Комментарий исходника

```
Process unfinished operations as part of a shutdownoperation. Assumes that
work_started() was previously called for the operations.
```

<a id="sym-2075438"></a>

## asio::detail::scheduler::concurrency_hint

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 139 · function

```
int asio::detail::scheduler::concurrency_hint() const
```

AST · строки 139–142

```
141 Возвращает concurrency_hint_
```

<a id="sym-2075439"></a>

## asio::detail::scheduler::do_run_one

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 155 · prototype

```
ASIO_DECL std::size_t asio::detail::scheduler::do_run_one(mutex::scoped_lock & lock,thread_info & this_thread,const asio::error_code & ec)
```

Комментарий исходника

```
Run at most one operation. May block.
```

<a id="sym-2075440"></a>

## asio::detail::scheduler::do_wait_one

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 159 · prototype

```
ASIO_DECL std::size_t asio::detail::scheduler::do_wait_one(mutex::scoped_lock & lock,thread_info & this_thread,long usec,const asio::error_code & ec)
```

Комментарий исходника

```
Run at most one operation with a timeout. May block.
```

<a id="sym-2075441"></a>

## asio::detail::scheduler::do_poll_one

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 163 · prototype

```
ASIO_DECL std::size_t asio::detail::scheduler::do_poll_one(mutex::scoped_lock & lock,thread_info & this_thread,const asio::error_code & ec)
```

Комментарий исходника

```
Poll for at most one operation.
```

<a id="sym-2075442"></a>

## asio::detail::scheduler::stop_all_threads

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 167 · prototype

```
ASIO_DECL void asio::detail::scheduler::stop_all_threads(mutex::scoped_lock & lock)
```

Комментарий исходника

```
Stop the task and all idle threads.
```

<a id="sym-2075443"></a>

## asio::detail::scheduler::wake_one_thread_and_unlock

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 170 · prototype

```
ASIO_DECL void asio::detail::scheduler::wake_one_thread_and_unlock(mutex::scoped_lock & lock)
```

Комментарий исходника

```
Wake a single idle thread, or the task, and always unlock the mutex.
```

<a id="sym-2075444"></a>

## asio::detail::scheduler::get_default_task

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 174 · prototype

```
ASIO_DECL scheduler_task * asio::detail::scheduler::get_default_task(asio::execution_context & ctx)
```

Комментарий исходника

```
Get the default task.
```

<a id="sym-2075445"></a>

## asio::detail::scheduler::task_operation::task_operation

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler.hpp, строка 207 · function

```
asio::detail::scheduler::task_operation::task_operation()
```

AST · строки 207–207

```
207 Инициализирует — : operation(0)
207 Пустое тело функции.
```

<a id="sym-2075446"></a>

## asio::detail::ASIO_INHERIT_TRACKED_HANDLER::complete

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler_operation.hpp, строка 36 · function

```
void asio::detail::ASIO_INHERIT_TRACKED_HANDLER::complete(void * owner,const asio::error_code & ec,std::size_t bytes_transferred)
```

Передаёт управление func_ с аргументами owner, this, ec, bytes_transferred. Сам вызов записан как отдельная инструкция.

AST · строки 36–40

```
39 Вызывает func_(owner, this, ec, bytes_transferred)
```

<a id="sym-2075447"></a>

## asio::detail::ASIO_INHERIT_TRACKED_HANDLER::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler_operation.hpp, строка 42 · function

```
void asio::detail::ASIO_INHERIT_TRACKED_HANDLER::destroy()
```

AST · строки 42–45

```
44 Вызывает func_(0, this, asio::error_code(), 0)
```

<a id="sym-2075448"></a>

## asio::detail::ASIO_INHERIT_TRACKED_HANDLER::scheduler_operation

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler_operation.hpp, строка 52 · function

```
asio::detail::ASIO_INHERIT_TRACKED_HANDLER::scheduler_operation(func_type func)
```

AST · строки 52–57

```
53 Инициализирует — : next_(0), func_(func), task_result_(0)
56 Пустое тело функции.
```

<a id="sym-2075449"></a>

## asio::detail::ASIO_INHERIT_TRACKED_HANDLER::~scheduler_operation

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler_operation.hpp, строка 60 · function

```
asio::detail::ASIO_INHERIT_TRACKED_HANDLER::~scheduler_operation()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-2075450"></a>

## asio::detail::scheduler_task::run

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler_task.hpp, строка 32 · prototype

```
void asio::detail::scheduler_task::run(long usec,op_queue<scheduler_operation> & ops)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2075451"></a>

## asio::detail::scheduler_task::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler_task.hpp, строка 35 · prototype

```
void asio::detail::scheduler_task::interrupt()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2075452"></a>

## asio::detail::scheduler_task::~scheduler_task

Source/ThirdParty/asio/1.30.2/asio/detail/scheduler_task.hpp, строка 39 · function

```
asio::detail::scheduler_task::~scheduler_task()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-2075453"></a>

## asio::detail::scoped_lock::scoped_lock

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_lock.hpp, строка 35 · function

```
asio::detail::scoped_lock::scoped_lock(Mutex & m,adopt_lock_t)
```

AST · строки 35–39

```
36 Инициализирует — : mutex_(m), locked_(true)
38 Пустое тело функции.
```

<a id="sym-2075454"></a>

## asio::detail::scoped_lock::scoped_lock

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_lock.hpp, строка 42 · function

```
asio::detail::scoped_lock::scoped_lock(Mutex & m)
```

AST · строки 42–47

```
43 Инициализирует — : mutex_(m)
45 Вызывает mutex_.lock()
46 Записывает в locked_ значение true
```

<a id="sym-2075455"></a>

## asio::detail::scoped_lock::~scoped_lock

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_lock.hpp, строка 50 · function

```
asio::detail::scoped_lock::~scoped_lock()
```

AST · строки 50–54

```
52 Если (locked_)
53   Вызывает mutex_.unlock()
```

<a id="sym-2075456"></a>

## asio::detail::scoped_lock::lock

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_lock.hpp, строка 57 · function

```
void asio::detail::scoped_lock::lock()
```

AST · строки 57–64

```
59 Если (!locked_)
61   Вызывает mutex_.lock()
62   Записывает в locked_ значение true
```

<a id="sym-2075457"></a>

## asio::detail::scoped_lock::unlock

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_lock.hpp, строка 67 · function

```
void asio::detail::scoped_lock::unlock()
```

AST · строки 67–74

```
69 Если (locked_)
71   Вызывает mutex_.unlock()
72   Записывает в locked_ значение false
```

<a id="sym-2075458"></a>

## asio::detail::scoped_lock::locked

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_lock.hpp, строка 77 · function

```
bool asio::detail::scoped_lock::locked() const
```

AST · строки 77–80

```
79 Возвращает locked_
```

<a id="sym-2075459"></a>

## asio::detail::scoped_lock::mutex

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_lock.hpp, строка 83 · function

```
Mutex & asio::detail::scoped_lock::mutex()
```

Границы Ctags · строки 83–86

```
85 Возвращает mutex_
```

<a id="sym-2075460"></a>

## asio::detail::scoped_ptr::scoped_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_ptr.hpp, строка 30 · function

```
asio::detail::scoped_ptr::scoped_ptr(T * p=0)
```

AST · строки 30–33

```
31 Инициализирует — : p_(p)
32 Пустое тело функции.
```

<a id="sym-2075461"></a>

## asio::detail::scoped_ptr::~scoped_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_ptr.hpp, строка 36 · function

```
asio::detail::scoped_ptr::~scoped_ptr()
```

AST · строки 36–39

```
38 Операция — delete p_
```

<a id="sym-2075462"></a>

## asio::detail::scoped_ptr::get

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_ptr.hpp, строка 42 · function

```
T * asio::detail::scoped_ptr::get()
```

AST · строки 42–45

```
44 Возвращает p_
```

<a id="sym-2075463"></a>

## asio::detail::scoped_ptr::operator ->

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_ptr.hpp, строка 48 · function

```
T * asio::detail::scoped_ptr::operator ->()
```

AST · строки 48–51

```
50 Возвращает p_
```

<a id="sym-2075464"></a>

## asio::detail::scoped_ptr::operator *

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_ptr.hpp, строка 54 · function

```
T & asio::detail::scoped_ptr::operator *()
```

Границы Ctags · строки 54–57

```
56 Возвращает *p_
```

<a id="sym-2075465"></a>

## asio::detail::scoped_ptr::reset

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_ptr.hpp, строка 60 · function

```
void asio::detail::scoped_ptr::reset(T * p=0)
```

AST · строки 60–64

```
62 Операция — delete p_
63 Записывает в p_ значение p
```

<a id="sym-2075466"></a>

## asio::detail::scoped_ptr::release

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_ptr.hpp, строка 67 · function

```
T * asio::detail::scoped_ptr::release()
```

AST · строки 67–72

```
69 Объявляет — T* tmp = p_;
70 Записывает в p_ значение 0
71 Возвращает tmp
```

<a id="sym-2075467"></a>

## asio::detail::scoped_ptr::scoped_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_ptr.hpp, строка 76 · prototype

```
asio::detail::scoped_ptr::scoped_ptr(const scoped_ptr &)
```

Комментарий исходника

```
Disallow copying and assignment.
```

<a id="sym-2075468"></a>

## asio::detail::scoped_ptr::operator =

Source/ThirdParty/asio/1.30.2/asio/detail/scoped_ptr.hpp, строка 77 · prototype

```
scoped_ptr & asio::detail::scoped_ptr::operator =(const scoped_ptr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075469"></a>

## asio::detail::select_reactor::select_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 71 · prototype

```
ASIO_DECL asio::detail::select_reactor::select_reactor(asio::execution_context & ctx)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075470"></a>

## asio::detail::select_reactor::~select_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 74 · prototype

```
ASIO_DECL asio::detail::select_reactor::~select_reactor()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2075471"></a>

## asio::detail::select_reactor::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 77 · prototype

```
ASIO_DECL void asio::detail::select_reactor::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2075472"></a>

## asio::detail::select_reactor::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 80 · prototype

```
ASIO_DECL void asio::detail::select_reactor::notify_fork(asio::execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Recreate internal descriptors following a fork.
```

<a id="sym-2075473"></a>

## asio::detail::select_reactor::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 84 · prototype

```
ASIO_DECL void asio::detail::select_reactor::init_task()
```

Комментарий исходника

```
Initialise the task, but only if the reactor is not in its own thread.
```

<a id="sym-2075474"></a>

## asio::detail::select_reactor::register_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 88 · prototype

```
ASIO_DECL int asio::detail::select_reactor::register_descriptor(socket_type,per_descriptor_data &)
```

Комментарий исходника

```
Register a socket with the reactor. Returns 0 on success, system error
code on failure.
```

<a id="sym-2075475"></a>

## asio::detail::select_reactor::register_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 92 · prototype

```
ASIO_DECL int asio::detail::select_reactor::register_internal_descriptor(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op)
```

Комментарий исходника

```
Register a descriptor with an associated single operation. Returns 0 on
success, system error code on failure.
```

<a id="sym-2075476"></a>

## asio::detail::select_reactor::post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 97 · prototype

```
void asio::detail::select_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

[Разбор связанной реализации](symbols-2075.md#sym-2074170)

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-2075477"></a>

## asio::detail::select_reactor::call_post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 100 · prototype

```
ASIO_DECL void asio::detail::select_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-2075478"></a>

## asio::detail::select_reactor::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 105 · prototype

```
ASIO_DECL void asio::detail::select_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data &,reactor_op * op,bool is_continuation,bool,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start a new operation. The reactor operation will be performed when the
given descriptor is flagged as ready, or an error has occurred.
```

<a id="sym-2075479"></a>

## asio::detail::select_reactor::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 112 · function

```
void asio::detail::select_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative)
```

Передаёт управление start_op с аргументами op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &select_reactor::call_post_immediate_completion, this. Сам вызов записан как отдельная инструкция.

AST · строки 112–119

```
116 Вызывает start_op(op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &select_reactor::call_post_immediate_completion, this)
```

<a id="sym-2075480"></a>

## asio::detail::select_reactor::cancel_ops

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 124 · prototype

```
ASIO_DECL void asio::detail::select_reactor::cancel_ops(socket_type descriptor,per_descriptor_data &)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-2075481"></a>

## asio::detail::select_reactor::cancel_ops_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 129 · prototype

```
ASIO_DECL void asio::detail::select_reactor::cancel_ops_by_key(socket_type descriptor,per_descriptor_data & descriptor_data,int op_type,void * cancellation_key)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor and key. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-2075482"></a>

## asio::detail::select_reactor::deregister_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 136 · prototype

```
ASIO_DECL void asio::detail::select_reactor::deregister_descriptor(socket_type descriptor,per_descriptor_data &,bool closing)
```

Комментарий исходника

```
Cancel any operations that are running against the descriptor and remove
its registration from the reactor. The reactor resources associated with
the descriptor must be released by calling cleanup_descriptor_data.
```

<a id="sym-2075483"></a>

## asio::detail::select_reactor::deregister_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 142 · prototype

```
ASIO_DECL void asio::detail::select_reactor::deregister_internal_descriptor(socket_type descriptor,per_descriptor_data &)
```

Комментарий исходника

```
Remove the descriptor's registration from the reactor. The reactor
resources associated with the descriptor must be released by calling
cleanup_descriptor_data.
```

<a id="sym-2075484"></a>

## asio::detail::select_reactor::cleanup_descriptor_data

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 147 · prototype

```
ASIO_DECL void asio::detail::select_reactor::cleanup_descriptor_data(per_descriptor_data &)
```

Комментарий исходника

```
Perform any post-deregistration cleanup tasks associated with the
descriptor data.
```

<a id="sym-2075485"></a>

## asio::detail::select_reactor::move_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 150 · prototype

```
ASIO_DECL void asio::detail::select_reactor::move_descriptor(socket_type descriptor,per_descriptor_data & target_descriptor_data,per_descriptor_data & source_descriptor_data)
```

Комментарий исходника

```
Move descriptor registration from one descriptor_data object to another.
```

<a id="sym-2075486"></a>

## asio::detail::select_reactor::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 156 · prototype

```
void asio::detail::select_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074171)

Комментарий исходника

```
Add a new timer queue to the reactor.
```

<a id="sym-2075487"></a>

## asio::detail::select_reactor::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 160 · prototype

```
void asio::detail::select_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074172)

Комментарий исходника

```
Remove a timer queue from the reactor.
```

<a id="sym-2075488"></a>

## asio::detail::select_reactor::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 165 · prototype

```
void asio::detail::select_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074173)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-2075489"></a>

## asio::detail::select_reactor::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 172 · prototype

```
std::size_t asio::detail::select_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-2075.md#sym-2074174)

Комментарий исходника

```
Cancel the timer operations associated with the given token. Returns the
number of operations that have been posted or dispatched.
```

<a id="sym-2075490"></a>

## asio::detail::select_reactor::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 178 · prototype

```
void asio::detail::select_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074175)

Комментарий исходника

```
Cancel the timer operations associated with the given key.
```

<a id="sym-2075491"></a>

## asio::detail::select_reactor::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 184 · prototype

```
void asio::detail::select_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074176)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-2075492"></a>

## asio::detail::select_reactor::run

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 189 · prototype

```
ASIO_DECL void asio::detail::select_reactor::run(long usec,op_queue<operation> & ops)
```

Комментарий исходника

```
Run select once until interrupted or events are ready to be dispatched.
```

<a id="sym-2075493"></a>

## asio::detail::select_reactor::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 192 · prototype

```
ASIO_DECL void asio::detail::select_reactor::interrupt()
```

Комментарий исходника

```
Interrupt the select loop.
```

<a id="sym-2075494"></a>

## asio::detail::select_reactor::run_thread

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 197 · prototype

```
ASIO_DECL void asio::detail::select_reactor::run_thread()
```

Комментарий исходника

```
Run the select loop in the thread.
```

<a id="sym-2075495"></a>

## asio::detail::select_reactor::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 201 · prototype

```
ASIO_DECL void asio::detail::select_reactor::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-2075496"></a>

## asio::detail::select_reactor::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 204 · prototype

```
ASIO_DECL void asio::detail::select_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-2075497"></a>

## asio::detail::select_reactor::get_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 207 · prototype

```
ASIO_DECL timeval * asio::detail::select_reactor::get_timeout(long usec,timeval & tv)
```

Комментарий исходника

```
Get the timeout value for the select call.
```

<a id="sym-2075498"></a>

## asio::detail::select_reactor::cancel_ops_unlocked

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 211 · prototype

```
ASIO_DECL void asio::detail::select_reactor::cancel_ops_unlocked(socket_type descriptor,const asio::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor. This function
does not acquire the select_reactor's mutex.
```

<a id="sym-2075499"></a>

## asio::detail::select_reactor::restart_reactor::restart_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 252 · function

```
asio::detail::select_reactor::restart_reactor::restart_reactor(select_reactor * r)
```

AST · строки 252–256

```
253 Инициализирует — : operation(&restart_reactor::do_complete), reactor_(r)
255 Пустое тело функции.
```

<a id="sym-2075500"></a>

## asio::detail::select_reactor::restart_reactor::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/select_reactor.hpp, строка 258 · prototype

```
ASIO_DECL void asio::detail::select_reactor::restart_reactor::do_complete(void * owner,operation * base,const asio::error_code & ec,std::size_t bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075501"></a>

## asio::detail::service_registry::service_registry

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 41 · prototype

```
ASIO_DECL asio::detail::service_registry::service_registry(execution_context & owner)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075502"></a>

## asio::detail::service_registry::~service_registry

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 44 · prototype

```
ASIO_DECL asio::detail::service_registry::~service_registry()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2075503"></a>

## asio::detail::service_registry::shutdown_services

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 47 · prototype

```
ASIO_DECL void asio::detail::service_registry::shutdown_services()
```

Комментарий исходника

```
Shutdown all services.
```

<a id="sym-2075504"></a>

## asio::detail::service_registry::destroy_services

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 50 · prototype

```
ASIO_DECL void asio::detail::service_registry::destroy_services()
```

Комментарий исходника

```
Destroy all services.
```

<a id="sym-2075505"></a>

## asio::detail::service_registry::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 53 · prototype

```
ASIO_DECL void asio::detail::service_registry::notify_fork(execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Notify all services of a fork event.
```

<a id="sym-2075506"></a>

## asio::detail::service_registry::use_service

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 59 · prototype

```
Service & asio::detail::service_registry::use_service()
```

[Разбор связанной реализации](symbols-2075.md#sym-2074202)

Комментарий исходника

```
Get the service object corresponding to the specified service type. Will
create a new service object automatically if no such object already
exists. Ownership of the service object is not transferred to the caller.
```

<a id="sym-2075507"></a>

## asio::detail::service_registry::use_service

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 67 · prototype

```
Service & asio::detail::service_registry::use_service(io_context & owner)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074203)

Комментарий исходника

```
Get the service object corresponding to the specified service type. Will
create a new service object automatically if no such object already
exists. Ownership of the service object is not transferred to the caller.
This overload is used for backwards compatibility with services that
inherit from io_context::service.
```

<a id="sym-2075508"></a>

## asio::detail::service_registry::add_service

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 72 · prototype

```
void asio::detail::service_registry::add_service(Service * new_service)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074204)

Комментарий исходника

```
Add a service object. Throws on error, in which case ownership of the
object is retained by the caller.
```

<a id="sym-2075509"></a>

## asio::detail::service_registry::has_service

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 76 · prototype

```
bool asio::detail::service_registry::has_service() const
```

[Разбор связанной реализации](symbols-2075.md#sym-2074205)

Комментарий исходника

```
Check whether a service object of the specified type already exists.
```

<a id="sym-2075510"></a>

## asio::detail::service_registry::init_key

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 81 · prototype

```
void asio::detail::service_registry::init_key(execution_context::service::key & key,...)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074206)

Комментарий исходника

```
Initalise a service's key when the key_type typedef is not available.
```

<a id="sym-2075511"></a>

## asio::detail::service_registry::init_key

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 86 · prototype

```
void asio::detail::service_registry::init_key(execution_context::service::key & key,enable_if_t<is_base_of<typename Service::key_type,Service>::value> *)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074207)

Комментарий исходника

```
Initalise a service's key when the key_type typedef is available.
```

<a id="sym-2075512"></a>

## asio::detail::service_registry::init_key_from_id

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 91 · prototype

```
ASIO_DECL void asio::detail::service_registry::init_key_from_id(execution_context::service::key & key,const execution_context::id & id)
```

Комментарий исходника

```
Initialise a service's key based on its id.
```

<a id="sym-2075513"></a>

## asio::detail::service_registry::init_key_from_id

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 98 · prototype

```
void asio::detail::service_registry::init_key_from_id(execution_context::service::key & key,const service_id<Service> &)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074208)

Комментарий исходника

```
Initialise a service's key based on its id.
```

<a id="sym-2075514"></a>

## asio::detail::service_registry::keys_match

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 103 · prototype

```
ASIO_DECL bool asio::detail::service_registry::keys_match(const execution_context::service::key & key1,const execution_context::service::key & key2)
```

Комментарий исходника

```
Check if a service matches the given id.
```

<a id="sym-2075515"></a>

## asio::detail::service_registry::create

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 112 · prototype

```
execution_context::service * asio::detail::service_registry::create(void * owner)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074209)

Комментарий исходника

```
Factory function for creating a service instance.
```

<a id="sym-2075516"></a>

## asio::detail::service_registry::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 115 · prototype

```
ASIO_DECL void asio::detail::service_registry::destroy(execution_context::service * service)
```

Комментарий исходника

```
Destroy a service instance.
```

<a id="sym-2075517"></a>

## asio::detail::service_registry::auto_service_ptr::~auto_service_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 123 · function

```
asio::detail::service_registry::auto_service_ptr::~auto_service_ptr()
```

Передаёт управление destroy с аргументами ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 123–123

```
123 Вызывает destroy(ptr_)
```

<a id="sym-2075518"></a>

## asio::detail::service_registry::do_use_service

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 129 · prototype

```
ASIO_DECL execution_context::service * asio::detail::service_registry::do_use_service(const execution_context::service::key & key,factory_type factory,void * owner)
```

Комментарий исходника

```
Get the service object corresponding to the specified service key. Will
create a new service object automatically if no such object already
exists. Ownership of the service object is not transferred to the caller.
```

<a id="sym-2075519"></a>

## asio::detail::service_registry::do_add_service

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 135 · prototype

```
ASIO_DECL void asio::detail::service_registry::do_add_service(const execution_context::service::key & key,execution_context::service * new_service)
```

Комментарий исходника

```
Add a service object. Throws on error, in which case ownership of the
object is retained by the caller.
```

<a id="sym-2075520"></a>

## asio::detail::service_registry::do_has_service

Source/ThirdParty/asio/1.30.2/asio/detail/service_registry.hpp, строка 140 · prototype

```
ASIO_DECL bool asio::detail::service_registry::do_has_service(const execution_context::service::key & key) const
```

Комментарий исходника

```
Check whether a service object with the specified key already exists.
```

<a id="sym-2075521"></a>

## asio::detail::signal_handler::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/signal_handler.hpp, строка 35 · prototype

```
asio::detail::signal_handler::ASIO_DEFINE_HANDLER_PTR(signal_handler)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075522"></a>

## asio::detail::signal_handler::signal_handler

Source/ThirdParty/asio/1.30.2/asio/detail/signal_handler.hpp, строка 37 · function

```
asio::detail::signal_handler::signal_handler(Handler & h,const IoExecutor & io_ex)
```

AST · строки 37–42

```
38 Инициализирует — : signal_op(&signal_handler::do_complete), handler_(static_cast<Handler&&>(h)), work_(handler_, io_ex)
41 Пустое тело функции.
```

<a id="sym-2075523"></a>

## asio::detail::signal_handler::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/signal_handler.hpp, строка 44 · function

```
void asio::detail::signal_handler::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 44–78

```
49 Объявляет — signal_handler* h(static_cast<signal_handler*>(base));
50 Объявляет — ptr p = { asio::detail::addressof(h->handler_), h, h };
52 Вызывает ASIO_HANDLER_COMPLETION((*h))
55 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( h->work_));
65 Объявляет — detail::binder2<Handler, asio::error_code, int> handler(h->handler_, h->ec_, h->signal_number_);
67 Записывает в p.h значение asio::detail::addressof(handler.handler_)
68 Вызывает p.reset()
71 Если (owner)
73   Объявляет — fenced_block b(fenced_block::half);
74   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
75   Вызывает w.complete(handler, handler.handler_)
76   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075524"></a>

## asio::detail::signal_init::signal_init

Source/ThirdParty/asio/1.30.2/asio/detail/signal_init.hpp, строка 34 · function

```
asio::detail::signal_init::signal_init()
```

Передаёт управление std::signal с аргументами Signal, SIG_IGN. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает std::signal(Signal, SIG_IGN)
```

<a id="sym-2075525"></a>

## asio::detail::signal_op::signal_op

Source/ThirdParty/asio/1.30.2/asio/detail/signal_op.hpp, строка 40 · function

```
asio::detail::signal_op::signal_op(func_type func)
```

AST · строки 40–45

```
41 Инициализирует — : operation(func), cancellation_key_(0), signal_number_(0)
44 Пустое тело функции.
```

<a id="sym-2075526"></a>

## asio::detail::get_signal_state

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 59 · prototype

```
ASIO_DECL struct signal_state * asio::detail::get_signal_state()
```

Реализация для этой записи пока не установлена.

<a id="sym-2075527"></a>

## asio::detail::asio_signal_handler

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 61 · prototype

```
ASIO_DECL void asio::detail::asio_signal_handler(int signal_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075528"></a>

## asio::detail::signal_set_service::registration::registration

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 72 · function

```
asio::detail::signal_set_service::registration::registration()
```

AST · строки 72–80

```
73 Инициализирует — : signal_number_(0), queue_(0), undelivered_(0), next_in_table_(0), prev_in_table_(0), next_in_set_(0)
79 Пустое тело функции.
```

<a id="sym-2075529"></a>

## asio::detail::signal_set_service::implementation_type::implementation_type

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 108 · function

```
asio::detail::signal_set_service::implementation_type::implementation_type()
```

AST · строки 108–111

```
109 Инициализирует — : signals_(0)
110 Пустое тело функции.
```

<a id="sym-2075530"></a>

## asio::detail::signal_set_service::signal_set_service

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 125 · prototype

```
ASIO_DECL asio::detail::signal_set_service::signal_set_service(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075531"></a>

## asio::detail::signal_set_service::~signal_set_service

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 128 · prototype

```
ASIO_DECL asio::detail::signal_set_service::~signal_set_service()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2075532"></a>

## asio::detail::signal_set_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 131 · prototype

```
ASIO_DECL void asio::detail::signal_set_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2075533"></a>

## asio::detail::signal_set_service::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 134 · prototype

```
ASIO_DECL void asio::detail::signal_set_service::notify_fork(asio::execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Perform fork-related housekeeping.
```

<a id="sym-2075534"></a>

## asio::detail::signal_set_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 138 · prototype

```
ASIO_DECL void asio::detail::signal_set_service::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new signal_set implementation.
```

<a id="sym-2075535"></a>

## asio::detail::signal_set_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 141 · prototype

```
ASIO_DECL void asio::detail::signal_set_service::destroy(implementation_type & impl)
```

Комментарий исходника

```
Destroy a signal_set implementation.
```

<a id="sym-2075536"></a>

## asio::detail::signal_set_service::add

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 144 · function

```
asio::error_code asio::detail::signal_set_service::add(implementation_type & impl,int signal_number,asio::error_code & ec)
```

Возвращает результат add с аргументами impl, signal_number, signal_set_base::flags::dont_care, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–148

```
147 Возвращает add(impl, signal_number, signal_set_base::flags::dont_care, ec)
```

<a id="sym-2075537"></a>

## asio::detail::signal_set_service::add

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 151 · prototype

```
ASIO_DECL asio::error_code asio::detail::signal_set_service::add(implementation_type & impl,int signal_number,signal_set_base::flags_t f,asio::error_code & ec)
```

Комментарий исходника

```
Add a signal to a signal_set with the specified flags.
```

<a id="sym-2075538"></a>

## asio::detail::signal_set_service::remove

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 156 · prototype

```
ASIO_DECL asio::error_code asio::detail::signal_set_service::remove(implementation_type & impl,int signal_number,asio::error_code & ec)
```

Комментарий исходника

```
Remove a signal to a signal_set.
```

<a id="sym-2075539"></a>

## asio::detail::signal_set_service::clear

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 160 · prototype

```
ASIO_DECL asio::error_code asio::detail::signal_set_service::clear(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Remove all signals from a signal_set.
```

<a id="sym-2075540"></a>

## asio::detail::signal_set_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 164 · prototype

```
ASIO_DECL asio::error_code asio::detail::signal_set_service::cancel(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the signal set.
```

<a id="sym-2075541"></a>

## asio::detail::signal_set_service::cancel_ops_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 168 · prototype

```
ASIO_DECL void asio::detail::signal_set_service::cancel_ops_by_key(implementation_type & impl,void * cancellation_key)
```

Комментарий исходника

```
Cancel a specific operation associated with the signal set.
```

<a id="sym-2075542"></a>

## asio::detail::signal_set_service::async_wait

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 173 · function

```
void asio::detail::signal_set_service::async_wait(implementation_type & impl,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 173–197

```
176 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
180 Операция — typedef signal_handler<Handler, IoExecutor> op;
181 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
183 Записывает в p.p значение new (p.v) op(handler, io_ex)
186 Если (slot.is_connected())
188   Записывает в p.p->cancellation_key_ значение &slot.template emplace<signal_op_cancellation>(this, &impl)
192 Вызывает ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "signal_set", &impl, 0, "async_wait"))
195 Вызывает start_wait_op(impl, p.p)
196 Записывает в p.v значение p.p = 0
```

<a id="sym-2075543"></a>

## asio::detail::signal_set_service::deliver_signal

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 200 · prototype

```
ASIO_DECL void asio::detail::signal_set_service::deliver_signal(int signal_number)
```

Комментарий исходника

```
Deliver notification that a particular signal occurred.
```

<a id="sym-2075544"></a>

## asio::detail::signal_set_service::add_service

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 204 · prototype

```
ASIO_DECL void asio::detail::signal_set_service::add_service(signal_set_service * service)
```

Комментарий исходника

```
Helper function to add a service to the global signal state.
```

<a id="sym-2075545"></a>

## asio::detail::signal_set_service::remove_service

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 207 · prototype

```
ASIO_DECL void asio::detail::signal_set_service::remove_service(signal_set_service * service)
```

Комментарий исходника

```
Helper function to remove a service from the global signal state.
```

<a id="sym-2075546"></a>

## asio::detail::signal_set_service::open_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 210 · prototype

```
ASIO_DECL void asio::detail::signal_set_service::open_descriptors()
```

Комментарий исходника

```
Helper function to create the pipe descriptors.
```

<a id="sym-2075547"></a>

## asio::detail::signal_set_service::close_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 213 · prototype

```
ASIO_DECL void asio::detail::signal_set_service::close_descriptors()
```

Комментарий исходника

```
Helper function to close the pipe descriptors.
```

<a id="sym-2075548"></a>

## asio::detail::signal_set_service::start_wait_op

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 216 · prototype

```
ASIO_DECL void asio::detail::signal_set_service::start_wait_op(implementation_type & impl,signal_op * op)
```

Комментарий исходника

```
Helper function to start a wait operation.
```

<a id="sym-2075549"></a>

## asio::detail::signal_set_service::signal_op_cancellation::signal_op_cancellation

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 222 · function

```
asio::detail::signal_set_service::signal_op_cancellation::signal_op_cancellation(signal_set_service * s,implementation_type * i)
```

AST · строки 222–226

```
223 Инициализирует — : service_(s), implementation_(i)
225 Пустое тело функции.
```

<a id="sym-2075550"></a>

## asio::detail::signal_set_service::signal_op_cancellation::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/signal_set_service.hpp, строка 228 · function

```
void asio::detail::signal_set_service::signal_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 228–237

```
230 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
235   Вызывает service_->cancel_ops_by_key(*implementation_, this)
```

<a id="sym-2075551"></a>

## asio::detail::socket_holder::socket_holder

Source/ThirdParty/asio/1.30.2/asio/detail/socket_holder.hpp, строка 33 · function

```
asio::detail::socket_holder::socket_holder()
```

AST · строки 33–36

```
34 Инициализирует — : socket_(invalid_socket)
35 Пустое тело функции.
```

<a id="sym-2075552"></a>

## asio::detail::socket_holder::socket_holder

Source/ThirdParty/asio/1.30.2/asio/detail/socket_holder.hpp, строка 39 · function

```
asio::detail::socket_holder::socket_holder(socket_type s)
```

AST · строки 39–42

```
40 Инициализирует — : socket_(s)
41 Пустое тело функции.
```

<a id="sym-2075553"></a>

## asio::detail::socket_holder::~socket_holder

Source/ThirdParty/asio/1.30.2/asio/detail/socket_holder.hpp, строка 45 · function

```
asio::detail::socket_holder::~socket_holder()
```

AST · строки 45–53

```
47 Если (socket_ != invalid_socket)
49   Объявляет — asio::error_code ec;
50   Объявляет — socket_ops::state_type state = 0;
51   Вызывает socket_ops::close(socket_, state, true, ec)
```

<a id="sym-2075554"></a>

## asio::detail::socket_holder::get

Source/ThirdParty/asio/1.30.2/asio/detail/socket_holder.hpp, строка 56 · function

```
socket_type asio::detail::socket_holder::get() const
```

AST · строки 56–59

```
58 Возвращает socket_
```

<a id="sym-2075555"></a>

## asio::detail::socket_holder::reset

Source/ThirdParty/asio/1.30.2/asio/detail/socket_holder.hpp, строка 62 · function

```
void asio::detail::socket_holder::reset()
```

AST · строки 62–71

```
64 Если (socket_ != invalid_socket)
66   Объявляет — asio::error_code ec;
67   Объявляет — socket_ops::state_type state = 0;
68   Вызывает socket_ops::close(socket_, state, true, ec)
69   Записывает в socket_ значение invalid_socket
```

<a id="sym-2075556"></a>

## asio::detail::socket_holder::reset

Source/ThirdParty/asio/1.30.2/asio/detail/socket_holder.hpp, строка 74 · function

```
void asio::detail::socket_holder::reset(socket_type s)
```

AST · строки 74–78

```
76 Вызывает reset()
77 Записывает в socket_ значение s
```

<a id="sym-2075557"></a>

## asio::detail::socket_holder::release

Source/ThirdParty/asio/1.30.2/asio/detail/socket_holder.hpp, строка 81 · function

```
socket_type asio::detail::socket_holder::release()
```

AST · строки 81–86

```
83 Объявляет — socket_type tmp = socket_;
84 Записывает в socket_ значение invalid_socket
85 Возвращает tmp
```

<a id="sym-2075558"></a>

## asio::detail::socket_ops::noop_deleter::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 60 · function

```
void asio::detail::socket_ops::noop_deleter::operator ()(void *)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-2075559"></a>

## asio::detail::socket_ops::accept

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 66 · prototype

```
ASIO_DECL socket_type asio::detail::socket_ops::accept(socket_type s,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075560"></a>

## asio::detail::socket_ops::sync_accept

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 69 · prototype

```
ASIO_DECL socket_type asio::detail::socket_ops::sync_accept(socket_type s,state_type state,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075561"></a>

## asio::detail::socket_ops::complete_iocp_accept

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 74 · prototype

```
ASIO_DECL void asio::detail::socket_ops::complete_iocp_accept(socket_type s,void * output_buffer,DWORD address_length,void * addr,std::size_t * addrlen,socket_type new_socket,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075562"></a>

## asio::detail::socket_ops::non_blocking_accept

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 80 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::non_blocking_accept(socket_type s,state_type state,void * addr,std::size_t * addrlen,asio::error_code & ec,socket_type & new_socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075563"></a>

## asio::detail::socket_ops::bind

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 86 · prototype

```
ASIO_DECL int asio::detail::socket_ops::bind(socket_type s,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075564"></a>

## asio::detail::socket_ops::close

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 89 · prototype

```
ASIO_DECL int asio::detail::socket_ops::close(socket_type s,state_type & state,bool destruction,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 75](symbols-2079.md#sym-2078968)

<a id="sym-2075565"></a>

## asio::detail::socket_ops::set_user_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 92 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::set_user_non_blocking(socket_type s,state_type & state,bool value,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075566"></a>

## asio::detail::socket_ops::set_internal_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 95 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::set_internal_non_blocking(socket_type s,state_type & state,bool value,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075567"></a>

## asio::detail::socket_ops::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 98 · prototype

```
ASIO_DECL int asio::detail::socket_ops::shutdown(socket_type s,int what,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075568"></a>

## asio::detail::socket_ops::connect

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 101 · prototype

```
ASIO_DECL int asio::detail::socket_ops::connect(socket_type s,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075569"></a>

## asio::detail::socket_ops::sync_connect

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 104 · prototype

```
ASIO_DECL void asio::detail::socket_ops::sync_connect(socket_type s,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075570"></a>

## asio::detail::socket_ops::complete_iocp_connect

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 109 · prototype

```
ASIO_DECL void asio::detail::socket_ops::complete_iocp_connect(socket_type s,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075571"></a>

## asio::detail::socket_ops::non_blocking_connect

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 114 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::non_blocking_connect(socket_type s,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075572"></a>

## asio::detail::socket_ops::socketpair

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 117 · prototype

```
ASIO_DECL int asio::detail::socket_ops::socketpair(int af,int type,int protocol,socket_type sv[2],asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075573"></a>

## asio::detail::socket_ops::sockatmark

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 120 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::sockatmark(socket_type s,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075574"></a>

## asio::detail::socket_ops::available

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 122 · prototype

```
ASIO_DECL size_t asio::detail::socket_ops::available(socket_type s,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075575"></a>

## asio::detail::socket_ops::listen

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 124 · prototype

```
ASIO_DECL int asio::detail::socket_ops::listen(socket_type s,int backlog,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075576"></a>

## asio::detail::socket_ops::init_buf

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 133 · prototype

```
ASIO_DECL void asio::detail::socket_ops::init_buf(buf & b,void * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075577"></a>

## asio::detail::socket_ops::init_buf

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 135 · prototype

```
ASIO_DECL void asio::detail::socket_ops::init_buf(buf & b,const void * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075578"></a>

## asio::detail::socket_ops::recv

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 137 · prototype

```
ASIO_DECL signed_size_type asio::detail::socket_ops::recv(socket_type s,buf * bufs,size_t count,int flags,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075579"></a>

## asio::detail::socket_ops::recv1

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 140 · prototype

```
ASIO_DECL signed_size_type asio::detail::socket_ops::recv1(socket_type s,void * data,size_t size,int flags,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075580"></a>

## asio::detail::socket_ops::sync_recv

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 143 · prototype

```
ASIO_DECL size_t asio::detail::socket_ops::sync_recv(socket_type s,state_type state,buf * bufs,size_t count,int flags,bool all_empty,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075581"></a>

## asio::detail::socket_ops::sync_recv1

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 146 · prototype

```
ASIO_DECL size_t asio::detail::socket_ops::sync_recv1(socket_type s,state_type state,void * data,size_t size,int flags,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075582"></a>

## asio::detail::socket_ops::complete_iocp_recv

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 151 · prototype

```
ASIO_DECL void asio::detail::socket_ops::complete_iocp_recv(state_type state,const weak_cancel_token_type & cancel_token,bool all_empty,asio::error_code & ec,size_t bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075583"></a>

## asio::detail::socket_ops::non_blocking_recv

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 157 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::non_blocking_recv(socket_type s,buf * bufs,size_t count,int flags,bool is_stream,asio::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075584"></a>

## asio::detail::socket_ops::non_blocking_recv1

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 161 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::non_blocking_recv1(socket_type s,void * data,size_t size,int flags,bool is_stream,asio::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075585"></a>

## asio::detail::socket_ops::recvfrom

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 167 · prototype

```
ASIO_DECL signed_size_type asio::detail::socket_ops::recvfrom(socket_type s,buf * bufs,size_t count,int flags,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075586"></a>

## asio::detail::socket_ops::recvfrom1

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 171 · prototype

```
ASIO_DECL signed_size_type asio::detail::socket_ops::recvfrom1(socket_type s,void * data,size_t size,int flags,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075587"></a>

## asio::detail::socket_ops::sync_recvfrom

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 175 · prototype

```
ASIO_DECL size_t asio::detail::socket_ops::sync_recvfrom(socket_type s,state_type state,buf * bufs,size_t count,int flags,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075588"></a>

## asio::detail::socket_ops::sync_recvfrom1

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 179 · prototype

```
ASIO_DECL size_t asio::detail::socket_ops::sync_recvfrom1(socket_type s,state_type state,void * data,size_t size,int flags,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075589"></a>

## asio::detail::socket_ops::complete_iocp_recvfrom

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 185 · prototype

```
ASIO_DECL void asio::detail::socket_ops::complete_iocp_recvfrom(const weak_cancel_token_type & cancel_token,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075590"></a>

## asio::detail::socket_ops::non_blocking_recvfrom

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 191 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::non_blocking_recvfrom(socket_type s,buf * bufs,size_t count,int flags,void * addr,std::size_t * addrlen,asio::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075591"></a>

## asio::detail::socket_ops::non_blocking_recvfrom1

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 195 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::non_blocking_recvfrom1(socket_type s,void * data,size_t size,int flags,void * addr,std::size_t * addrlen,asio::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075592"></a>

## asio::detail::socket_ops::recvmsg

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 201 · prototype

```
ASIO_DECL signed_size_type asio::detail::socket_ops::recvmsg(socket_type s,buf * bufs,size_t count,int in_flags,int & out_flags,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075593"></a>

## asio::detail::socket_ops::sync_recvmsg

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 205 · prototype

```
ASIO_DECL size_t asio::detail::socket_ops::sync_recvmsg(socket_type s,state_type state,buf * bufs,size_t count,int in_flags,int & out_flags,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075594"></a>

## asio::detail::socket_ops::complete_iocp_recvmsg

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 211 · prototype

```
ASIO_DECL void asio::detail::socket_ops::complete_iocp_recvmsg(const weak_cancel_token_type & cancel_token,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075595"></a>

## asio::detail::socket_ops::non_blocking_recvmsg

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 217 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::non_blocking_recvmsg(socket_type s,buf * bufs,size_t count,int in_flags,int & out_flags,asio::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075596"></a>

## asio::detail::socket_ops::send

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 223 · prototype

```
ASIO_DECL signed_size_type asio::detail::socket_ops::send(socket_type s,const buf * bufs,size_t count,int flags,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075597"></a>

## asio::detail::socket_ops::send1

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 226 · prototype

```
ASIO_DECL signed_size_type asio::detail::socket_ops::send1(socket_type s,const void * data,size_t size,int flags,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075598"></a>

## asio::detail::socket_ops::sync_send

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 229 · prototype

```
ASIO_DECL size_t asio::detail::socket_ops::sync_send(socket_type s,state_type state,const buf * bufs,size_t count,int flags,bool all_empty,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075599"></a>

## asio::detail::socket_ops::sync_send1

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 233 · prototype

```
ASIO_DECL size_t asio::detail::socket_ops::sync_send1(socket_type s,state_type state,const void * data,size_t size,int flags,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075600"></a>

## asio::detail::socket_ops::complete_iocp_send

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 238 · prototype

```
ASIO_DECL void asio::detail::socket_ops::complete_iocp_send(const weak_cancel_token_type & cancel_token,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075601"></a>

## asio::detail::socket_ops::non_blocking_send

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 244 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::non_blocking_send(socket_type s,const buf * bufs,size_t count,int flags,asio::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075602"></a>

## asio::detail::socket_ops::non_blocking_send1

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 248 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::non_blocking_send1(socket_type s,const void * data,size_t size,int flags,asio::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075603"></a>

## asio::detail::socket_ops::sendto

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 254 · prototype

```
ASIO_DECL signed_size_type asio::detail::socket_ops::sendto(socket_type s,const buf * bufs,size_t count,int flags,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075604"></a>

## asio::detail::socket_ops::sendto1

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 258 · prototype

```
ASIO_DECL signed_size_type asio::detail::socket_ops::sendto1(socket_type s,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075605"></a>

## asio::detail::socket_ops::sync_sendto

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 262 · prototype

```
ASIO_DECL size_t asio::detail::socket_ops::sync_sendto(socket_type s,state_type state,const buf * bufs,size_t count,int flags,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075606"></a>

## asio::detail::socket_ops::sync_sendto1

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 266 · prototype

```
ASIO_DECL size_t asio::detail::socket_ops::sync_sendto1(socket_type s,state_type state,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075607"></a>

## asio::detail::socket_ops::non_blocking_sendto

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 272 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::non_blocking_sendto(socket_type s,const buf * bufs,size_t count,int flags,const void * addr,std::size_t addrlen,asio::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075608"></a>

## asio::detail::socket_ops::non_blocking_sendto1

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 276 · prototype

```
ASIO_DECL bool asio::detail::socket_ops::non_blocking_sendto1(socket_type s,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen,asio::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075609"></a>

## asio::detail::socket_ops::socket

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 282 · prototype

```
ASIO_DECL socket_type asio::detail::socket_ops::socket(int af,int type,int protocol,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075610"></a>

## asio::detail::socket_ops::setsockopt

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 285 · prototype

```
ASIO_DECL int asio::detail::socket_ops::setsockopt(socket_type s,state_type & state,int level,int optname,const void * optval,std::size_t optlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075611"></a>

## asio::detail::socket_ops::getsockopt

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 289 · prototype

```
ASIO_DECL int asio::detail::socket_ops::getsockopt(socket_type s,state_type state,int level,int optname,void * optval,size_t * optlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075612"></a>

## asio::detail::socket_ops::getpeername

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 293 · prototype

```
ASIO_DECL int asio::detail::socket_ops::getpeername(socket_type s,void * addr,std::size_t * addrlen,bool cached,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075613"></a>

## asio::detail::socket_ops::getsockname

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 296 · prototype

```
ASIO_DECL int asio::detail::socket_ops::getsockname(socket_type s,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075614"></a>

## asio::detail::socket_ops::ioctl

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 299 · prototype

```
ASIO_DECL int asio::detail::socket_ops::ioctl(socket_type s,state_type & state,int cmd,ioctl_arg_type * arg,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075615"></a>

## asio::detail::socket_ops::select

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 302 · prototype

```
ASIO_DECL int asio::detail::socket_ops::select(int nfds,fd_set * readfds,fd_set * writefds,fd_set * exceptfds,timeval * timeout,asio::error_code & ec)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-2075616"></a>

## asio::detail::socket_ops::poll_read

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 305 · prototype

```
ASIO_DECL int asio::detail::socket_ops::poll_read(socket_type s,state_type state,int msec,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075617"></a>

## asio::detail::socket_ops::poll_write

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 308 · prototype

```
ASIO_DECL int asio::detail::socket_ops::poll_write(socket_type s,state_type state,int msec,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075618"></a>

## asio::detail::socket_ops::poll_error

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 311 · prototype

```
ASIO_DECL int asio::detail::socket_ops::poll_error(socket_type s,state_type state,int msec,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075619"></a>

## asio::detail::socket_ops::poll_connect

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 314 · prototype

```
ASIO_DECL int asio::detail::socket_ops::poll_connect(socket_type s,int msec,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075620"></a>

## asio::detail::socket_ops::inet_ntop

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 319 · prototype

```
ASIO_DECL const char * asio::detail::socket_ops::inet_ntop(int af,const void * src,char * dest,size_t length,unsigned long scope_id,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075621"></a>

## asio::detail::socket_ops::inet_pton

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 322 · prototype

```
ASIO_DECL int asio::detail::socket_ops::inet_pton(int af,const char * src,void * dest,unsigned long * scope_id,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075622"></a>

## asio::detail::socket_ops::gethostname

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 325 · prototype

```
ASIO_DECL int asio::detail::socket_ops::gethostname(char * name,int namelen,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075623"></a>

## asio::detail::socket_ops::getaddrinfo

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 330 · prototype

```
ASIO_DECL asio::error_code asio::detail::socket_ops::getaddrinfo(const char * host,const char * service,const addrinfo_type & hints,addrinfo_type ** result,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075624"></a>

## asio::detail::socket_ops::background_getaddrinfo

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 334 · prototype

```
ASIO_DECL asio::error_code asio::detail::socket_ops::background_getaddrinfo(const weak_cancel_token_type & cancel_token,const char * host,const char * service,const addrinfo_type & hints,addrinfo_type ** result,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075625"></a>

## asio::detail::socket_ops::freeaddrinfo

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 339 · prototype

```
ASIO_DECL void asio::detail::socket_ops::freeaddrinfo(addrinfo_type * ai)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075626"></a>

## asio::detail::socket_ops::getnameinfo

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 341 · prototype

```
ASIO_DECL asio::error_code asio::detail::socket_ops::getnameinfo(const void * addr,std::size_t addrlen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int flags,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075627"></a>

## asio::detail::socket_ops::sync_getnameinfo

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 345 · prototype

```
ASIO_DECL asio::error_code asio::detail::socket_ops::sync_getnameinfo(const void * addr,std::size_t addrlen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int sock_type,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075628"></a>

## asio::detail::socket_ops::background_getnameinfo

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 349 · prototype

```
ASIO_DECL asio::error_code asio::detail::socket_ops::background_getnameinfo(const weak_cancel_token_type & cancel_token,const void * addr,std::size_t addrlen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int sock_type,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075629"></a>

## asio::detail::socket_ops::network_to_host_long

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 357 · prototype

```
ASIO_DECL u_long_type asio::detail::socket_ops::network_to_host_long(u_long_type value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 70](symbols-2079.md#sym-2078775) · [строка 76](symbols-2079.md#sym-2078776)

<a id="sym-2075630"></a>

## asio::detail::socket_ops::host_to_network_long

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 359 · prototype

```
ASIO_DECL u_long_type asio::detail::socket_ops::host_to_network_long(u_long_type value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075631"></a>

## asio::detail::socket_ops::network_to_host_short

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 361 · prototype

```
ASIO_DECL u_short_type asio::detail::socket_ops::network_to_host_short(u_short_type value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 113](symbols-2079.md#sym-2078674)

<a id="sym-2075632"></a>

## asio::detail::socket_ops::host_to_network_short

Source/ThirdParty/asio/1.30.2/asio/detail/socket_ops.hpp, строка 363 · prototype

```
ASIO_DECL u_short_type asio::detail::socket_ops::host_to_network_short(u_short_type value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075633"></a>

## asio::detail::socket_option::boolean::boolean

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 36 · function

```
asio::detail::socket_option::boolean::boolean()
```

AST · строки 36–39

```
37 Инициализирует — : value_(0)
38 Пустое тело функции.
```

<a id="sym-2075634"></a>

## asio::detail::socket_option::boolean::boolean

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 42 · function

```
asio::detail::socket_option::boolean::boolean(bool v)
```

AST · строки 42–45

```
43 Инициализирует — : value_(v ? 1 : 0)
44 Пустое тело функции.
```

<a id="sym-2075635"></a>

## asio::detail::socket_option::boolean::operator =

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 48 · function

```
boolean & asio::detail::socket_option::boolean::operator =(bool v)
```

Границы Ctags · строки 48–52

```
50 Записывает в value_ значение v ? 1 : 0
51 Возвращает *this
```

<a id="sym-2075636"></a>

## asio::detail::socket_option::boolean::value

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 55 · function

```
bool asio::detail::socket_option::boolean::value() const
```

AST · строки 55–58

```
57 Возвращает !!value_
```

<a id="sym-2075637"></a>

## asio::detail::socket_option::boolean::operator bool

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 61 · function

```
asio::detail::socket_option::boolean::operator bool() const
```

Границы Ctags · строки 61–64

```
63 Возвращает !!value_
```

<a id="sym-2075638"></a>

## asio::detail::socket_option::boolean::operator !

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 67 · function

```
bool asio::detail::socket_option::boolean::operator !() const
```

Возвращает результат применения оператора ! к value_.

AST · строки 67–70

```
69 Возвращает !value_
```

<a id="sym-2075639"></a>

## asio::detail::socket_option::boolean::level

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 74 · function

```
int asio::detail::socket_option::boolean::level(const Protocol &) const
```

AST · строки 74–77

```
76 Возвращает Level
```

<a id="sym-2075640"></a>

## asio::detail::socket_option::boolean::name

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 81 · function

```
int asio::detail::socket_option::boolean::name(const Protocol &) const
```

AST · строки 81–84

```
83 Возвращает Name
```

<a id="sym-2075641"></a>

## asio::detail::socket_option::boolean::data

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 88 · function

```
int * asio::detail::socket_option::boolean::data(const Protocol &)
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 88–91

```
90 Возвращает &value_
```

<a id="sym-2075642"></a>

## asio::detail::socket_option::boolean::data

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 95 · function

```
const int * asio::detail::socket_option::boolean::data(const Protocol &) const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 95–98

```
97 Возвращает &value_
```

<a id="sym-2075643"></a>

## asio::detail::socket_option::boolean::size

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 102 · function

```
std::size_t asio::detail::socket_option::boolean::size(const Protocol &) const
```

Возвращает результат sizeof с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает sizeof(value_)
```

<a id="sym-2075644"></a>

## asio::detail::socket_option::boolean::resize

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 109 · function

```
void asio::detail::socket_option::boolean::resize(const Protocol &,std::size_t s)
```

AST · строки 109–127

```
114 Выбор ветви — switch (s)
116   Ветка sizeof(char)
117     Записывает в value_ значение *reinterpret_cast<char*>(&value_) ? 1 : 0
118     Выходит из ближайшего цикла или switch — break;
119   Ветка sizeof(value_)
120     Выходит из ближайшего цикла или switch — break;
121   Ветка default
123     Объявляет — std::length_error ex("boolean socket option resize");
124     Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2075645"></a>

## asio::detail::socket_option::integer::integer

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 139 · function

```
asio::detail::socket_option::integer::integer()
```

AST · строки 139–142

```
140 Инициализирует — : value_(0)
141 Пустое тело функции.
```

<a id="sym-2075646"></a>

## asio::detail::socket_option::integer::integer

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 145 · function

```
asio::detail::socket_option::integer::integer(int v)
```

AST · строки 145–148

```
146 Инициализирует — : value_(v)
147 Пустое тело функции.
```

<a id="sym-2075647"></a>

## asio::detail::socket_option::integer::operator =

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 151 · function

```
integer & asio::detail::socket_option::integer::operator =(int v)
```

Границы Ctags · строки 151–155

```
153 Записывает в value_ значение v
154 Возвращает *this
```

<a id="sym-2075648"></a>

## asio::detail::socket_option::integer::value

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 158 · function

```
int asio::detail::socket_option::integer::value() const
```

AST · строки 158–161

```
160 Возвращает value_
```

<a id="sym-2075649"></a>

## asio::detail::socket_option::integer::level

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 165 · function

```
int asio::detail::socket_option::integer::level(const Protocol &) const
```

AST · строки 165–168

```
167 Возвращает Level
```

<a id="sym-2075650"></a>

## asio::detail::socket_option::integer::name

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 172 · function

```
int asio::detail::socket_option::integer::name(const Protocol &) const
```

AST · строки 172–175

```
174 Возвращает Name
```

<a id="sym-2075651"></a>

## asio::detail::socket_option::integer::data

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 179 · function

```
int * asio::detail::socket_option::integer::data(const Protocol &)
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 179–182

```
181 Возвращает &value_
```

<a id="sym-2075652"></a>

## asio::detail::socket_option::integer::data

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 186 · function

```
const int * asio::detail::socket_option::integer::data(const Protocol &) const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 186–189

```
188 Возвращает &value_
```

<a id="sym-2075653"></a>

## asio::detail::socket_option::integer::size

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 193 · function

```
std::size_t asio::detail::socket_option::integer::size(const Protocol &) const
```

Возвращает результат sizeof с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает sizeof(value_)
```

<a id="sym-2075654"></a>

## asio::detail::socket_option::integer::resize

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 200 · function

```
void asio::detail::socket_option::integer::resize(const Protocol &,std::size_t s)
```

AST · строки 200–207

```
202 Если (s != sizeof(value_))
204   Объявляет — std::length_error ex("integer socket option resize");
205   Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2075655"></a>

## asio::detail::socket_option::linger::linger

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 219 · function

```
asio::detail::socket_option::linger::linger()
```

AST · строки 219–223

```
221 Записывает в value_.l_onoff значение 0
222 Записывает в value_.l_linger значение 0
```

<a id="sym-2075656"></a>

## asio::detail::socket_option::linger::linger

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 226 · function

```
asio::detail::socket_option::linger::linger(bool e,int t)
```

AST · строки 226–230

```
228 Вызывает enabled(e)
229 Объявляет — timeout ASIO_PREVENT_MACRO_SUBSTITUTION(t);
```

<a id="sym-2075657"></a>

## asio::detail::socket_option::linger::enabled

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 233 · function

```
void asio::detail::socket_option::linger::enabled(bool value)
```

AST · строки 233–236

```
235 Записывает в value_.l_onoff значение value ? 1 : 0
```

<a id="sym-2075658"></a>

## asio::detail::socket_option::linger::enabled

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 239 · function

```
bool asio::detail::socket_option::linger::enabled() const
```

Результат определяет оператор != для левого операнда value_.l_onoff и правого операнда 0.

AST · строки 239–242

```
241 Возвращает value_.l_onoff != 0
```

<a id="sym-2075659"></a>

## asio::detail::socket_option::linger::ASIO_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 245 · function

```
void timeout asio::detail::socket_option::linger::ASIO_PREVENT_MACRO_SUBSTITUTION(int value)
```

AST · строки 245–252

```
247 Ветка препроцессора — #if defined(WIN32)
248   Записывает в value_.l_linger значение static_cast<u_short>(value)
249   Ветка препроцессора — #else
250     Записывает в value_.l_linger значение value
```

<a id="sym-2075660"></a>

## asio::detail::socket_option::linger::ASIO_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 255 · function

```
int timeout asio::detail::socket_option::linger::ASIO_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 255–258

```
257 Возвращает static_cast<int>(value_.l_linger)
```

<a id="sym-2075661"></a>

## asio::detail::socket_option::linger::level

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 262 · function

```
int asio::detail::socket_option::linger::level(const Protocol &) const
```

AST · строки 262–265

```
264 Возвращает Level
```

<a id="sym-2075662"></a>

## asio::detail::socket_option::linger::name

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 269 · function

```
int asio::detail::socket_option::linger::name(const Protocol &) const
```

AST · строки 269–272

```
271 Возвращает Name
```

<a id="sym-2075663"></a>

## asio::detail::socket_option::linger::data

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 276 · function

```
detail::linger_type * asio::detail::socket_option::linger::data(const Protocol &)
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 276–279

```
278 Возвращает &value_
```

<a id="sym-2075664"></a>

## asio::detail::socket_option::linger::data

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 283 · function

```
const detail::linger_type * asio::detail::socket_option::linger::data(const Protocol &) const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 283–286

```
285 Возвращает &value_
```

<a id="sym-2075665"></a>

## asio::detail::socket_option::linger::size

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 290 · function

```
std::size_t asio::detail::socket_option::linger::size(const Protocol &) const
```

Возвращает результат sizeof с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает sizeof(value_)
```

<a id="sym-2075666"></a>

## asio::detail::socket_option::linger::resize

Source/ThirdParty/asio/1.30.2/asio/detail/socket_option.hpp, строка 297 · function

```
void asio::detail::socket_option::linger::resize(const Protocol &,std::size_t s)
```

AST · строки 297–304

```
299 Если (s != sizeof(value_))
301   Объявляет — std::length_error ex("linger socket option resize");
302   Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2075667"></a>

## asio::detail::socket_select_interrupter::socket_select_interrupter

Source/ThirdParty/asio/1.30.2/asio/detail/socket_select_interrupter.hpp, строка 37 · prototype

```
ASIO_DECL asio::detail::socket_select_interrupter::socket_select_interrupter()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075668"></a>

## asio::detail::socket_select_interrupter::~socket_select_interrupter

Source/ThirdParty/asio/1.30.2/asio/detail/socket_select_interrupter.hpp, строка 40 · prototype

```
ASIO_DECL asio::detail::socket_select_interrupter::~socket_select_interrupter()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2075669"></a>

## asio::detail::socket_select_interrupter::recreate

Source/ThirdParty/asio/1.30.2/asio/detail/socket_select_interrupter.hpp, строка 43 · prototype

```
ASIO_DECL void asio::detail::socket_select_interrupter::recreate()
```

Комментарий исходника

```
Recreate the interrupter's descriptors. Used after a fork.
```

<a id="sym-2075670"></a>

## asio::detail::socket_select_interrupter::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/socket_select_interrupter.hpp, строка 46 · prototype

```
ASIO_DECL void asio::detail::socket_select_interrupter::interrupt()
```

Комментарий исходника

```
Interrupt the select call.
```

<a id="sym-2075671"></a>

## asio::detail::socket_select_interrupter::reset

Source/ThirdParty/asio/1.30.2/asio/detail/socket_select_interrupter.hpp, строка 49 · prototype

```
ASIO_DECL bool asio::detail::socket_select_interrupter::reset()
```

Комментарий исходника

```
Reset the select interrupter. Returns true if the reset was successful.
```

<a id="sym-2075672"></a>

## asio::detail::socket_select_interrupter::read_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/socket_select_interrupter.hpp, строка 52 · function

```
socket_type asio::detail::socket_select_interrupter::read_descriptor() const
```

AST · строки 52–55

```
54 Возвращает read_descriptor_
```

<a id="sym-2075673"></a>

## asio::detail::socket_select_interrupter::open_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/socket_select_interrupter.hpp, строка 59 · prototype

```
ASIO_DECL void asio::detail::socket_select_interrupter::open_descriptors()
```

Комментарий исходника

```
Open the descriptors. Throws on error.
```

<a id="sym-2075674"></a>

## asio::detail::socket_select_interrupter::close_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/socket_select_interrupter.hpp, строка 62 · prototype

```
ASIO_DECL void asio::detail::socket_select_interrupter::close_descriptors()
```

Комментарий исходника

```
Close the descriptors.
```

<a id="sym-2075675"></a>

## asio::detail::std_event::std_event

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 34 · function

```
asio::detail::std_event::std_event()
```

AST · строки 34–37

```
35 Инициализирует — : state_(0)
36 Пустое тело функции.
```

<a id="sym-2075676"></a>

## asio::detail::std_event::~std_event

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 40 · function

```
asio::detail::std_event::~std_event()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-2075677"></a>

## asio::detail::std_event::signal

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 46 · function

```
void asio::detail::std_event::signal(Lock & lock)
```

Передаёт управление this->signal_all с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает this->signal_all(lock)
```

<a id="sym-2075678"></a>

## asio::detail::std_event::signal_all

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 53 · function

```
void asio::detail::std_event::signal_all(Lock & lock)
```

AST · строки 53–59

```
55 Вызывает ASIO_ASSERT(lock.locked())
56 Операция — (void)lock
57 Обновляет state_ операцией |= с 1
58 Вызывает cond_.notify_all()
```

<a id="sym-2075679"></a>

## asio::detail::std_event::unlock_and_signal_one

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 63 · function

```
void asio::detail::std_event::unlock_and_signal_one(Lock & lock)
```

AST · строки 63–71

```
65 Вызывает ASIO_ASSERT(lock.locked())
66 Обновляет state_ операцией |= с 1
67 Объявляет — bool have_waiters = (state_ > 1);
68 Вызывает lock.unlock()
69 Если (have_waiters)
70   Вызывает cond_.notify_one()
```

<a id="sym-2075680"></a>

## asio::detail::std_event::unlock_and_signal_one_for_destruction

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 75 · function

```
void asio::detail::std_event::unlock_and_signal_one_for_destruction(Lock & lock)
```

AST · строки 75–83

```
77 Вызывает ASIO_ASSERT(lock.locked())
78 Обновляет state_ операцией |= с 1
79 Объявляет — bool have_waiters = (state_ > 1);
80 Если (have_waiters)
81   Вызывает cond_.notify_one()
82 Вызывает lock.unlock()
```

<a id="sym-2075681"></a>

## asio::detail::std_event::maybe_unlock_and_signal_one

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 87 · function

```
bool asio::detail::std_event::maybe_unlock_and_signal_one(Lock & lock)
```

AST · строки 87–98

```
89 Вызывает ASIO_ASSERT(lock.locked())
90 Обновляет state_ операцией |= с 1
91 Если (state_ > 1)
93   Вызывает lock.unlock()
94   Вызывает cond_.notify_one()
95   Возвращает true
97 Возвращает false
```

<a id="sym-2075682"></a>

## asio::detail::std_event::clear

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 102 · function

```
void asio::detail::std_event::clear(Lock & lock)
```

AST · строки 102–107

```
104 Вызывает ASIO_ASSERT(lock.locked())
105 Операция — (void)lock
106 Обновляет state_ операцией &= с ~std::size_t(1)
```

<a id="sym-2075683"></a>

## asio::detail::std_event::wait

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 111 · function

```
void asio::detail::std_event::wait(Lock & lock)
```

AST · строки 111–120

```
113 Вызывает ASIO_ASSERT(lock.locked())
114 Объявляет — unique_lock_adapter u_lock(lock);
115 Цикл с условием — while ((state_ & 1) == 0)
117   Объявляет — waiter w(state_);
118   Вызывает cond_.wait(u_lock.unique_lock_)
```

<a id="sym-2075684"></a>

## asio::detail::std_event::wait_for_usec

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 124 · function

```
bool asio::detail::std_event::wait_for_usec(Lock & lock,long usec)
```

AST · строки 124–134

```
126 Вызывает ASIO_ASSERT(lock.locked())
127 Объявляет — unique_lock_adapter u_lock(lock);
128 Если ((state_ & 1) == 0)
130   Объявляет — waiter w(state_);
131   Вызывает cond_.wait_for(u_lock.unique_lock_, std::chrono::microseconds(usec))
133 Возвращает (state_ & 1) != 0
```

<a id="sym-2075685"></a>

## asio::detail::std_event::unique_lock_adapter::unique_lock_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 142 · function

```
asio::detail::std_event::unique_lock_adapter::unique_lock_adapter(Lock & lock)
```

AST · строки 142–145

```
143 Инициализирует — : unique_lock_(lock.mutex().mutex_, std::adopt_lock)
144 Пустое тело функции.
```

<a id="sym-2075686"></a>

## asio::detail::std_event::unique_lock_adapter::~unique_lock_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 147 · function

```
asio::detail::std_event::unique_lock_adapter::~unique_lock_adapter()
```

Передаёт управление unique_lock_.release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает unique_lock_.release()
```

<a id="sym-2075687"></a>

## asio::detail::std_event::waiter::waiter

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 159 · function

```
asio::detail::std_event::waiter::waiter(std::size_t & state)
```

AST · строки 159–163

```
160 Инициализирует — : state_(state)
162 Обновляет state_ операцией += с 2
```

<a id="sym-2075688"></a>

## asio::detail::std_event::waiter::~waiter

Source/ThirdParty/asio/1.30.2/asio/detail/std_event.hpp, строка 165 · function

```
asio::detail::std_event::waiter::~waiter()
```

AST · строки 165–168

```
167 Обновляет state_ операцией -= с 2
```

<a id="sym-2075689"></a>

## asio::detail::std_fenced_block::std_fenced_block

Source/ThirdParty/asio/1.30.2/asio/detail/std_fenced_block.hpp, строка 35 · function

```
asio::detail::std_fenced_block::std_fenced_block(half_t)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-2075690"></a>

## asio::detail::std_fenced_block::std_fenced_block

Source/ThirdParty/asio/1.30.2/asio/detail/std_fenced_block.hpp, строка 40 · function

```
asio::detail::std_fenced_block::std_fenced_block(full_t)
```

Передаёт управление std::atomic_thread_fence с аргументами std::memory_order_acquire. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает std::atomic_thread_fence(std::memory_order_acquire)
```

<a id="sym-2075691"></a>

## asio::detail::std_fenced_block::~std_fenced_block

Source/ThirdParty/asio/1.30.2/asio/detail/std_fenced_block.hpp, строка 46 · function

```
asio::detail::std_fenced_block::~std_fenced_block()
```

Передаёт управление std::atomic_thread_fence с аргументами std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает std::atomic_thread_fence(std::memory_order_release)
```

<a id="sym-2075692"></a>

## asio::detail::std_global_impl::do_init

Source/ThirdParty/asio/1.30.2/asio/detail/std_global.hpp, строка 31 · function

```
void asio::detail::std_global_impl::do_init()
```

AST · строки 31–34

```
33 Записывает в instance_.ptr_ значение new T
```

<a id="sym-2075693"></a>

## asio::detail::std_global_impl::~std_global_impl

Source/ThirdParty/asio/1.30.2/asio/detail/std_global.hpp, строка 37 · function

```
asio::detail::std_global_impl::~std_global_impl()
```

AST · строки 37–40

```
39 Операция — delete ptr_
```

<a id="sym-2075694"></a>

## asio::detail::std_global

Source/ThirdParty/asio/1.30.2/asio/detail/std_global.hpp, строка 54 · function

```
T & asio::detail::std_global()
```

Границы Ctags · строки 54–58

```
56 Вызывает std::call_once(std_global_impl<T>::init_once_, &std_global_impl<T>::do_init)
57 Возвращает *std_global_impl<T>::instance_.ptr_
```

<a id="sym-2075695"></a>

## asio::detail::std_mutex::std_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/std_mutex.hpp, строка 37 · function

```
asio::detail::std_mutex::std_mutex()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-2075696"></a>

## asio::detail::std_mutex::~std_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/std_mutex.hpp, строка 42 · function

```
asio::detail::std_mutex::~std_mutex()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-2075697"></a>

## asio::detail::std_mutex::lock

Source/ThirdParty/asio/1.30.2/asio/detail/std_mutex.hpp, строка 47 · function

```
void asio::detail::std_mutex::lock()
```

Передаёт управление mutex_.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает mutex_.lock()
```

<a id="sym-2075698"></a>

## asio::detail::std_mutex::unlock

Source/ThirdParty/asio/1.30.2/asio/detail/std_mutex.hpp, строка 53 · function

```
void asio::detail::std_mutex::unlock()
```

Передаёт управление mutex_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает mutex_.unlock()
```

<a id="sym-2075699"></a>

## asio::detail::std_static_mutex::std_static_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/std_static_mutex.hpp, строка 37 · function

```
asio::detail::std_static_mutex::std_static_mutex(int)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-2075700"></a>

## asio::detail::std_static_mutex::~std_static_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/std_static_mutex.hpp, строка 42 · function

```
asio::detail::std_static_mutex::~std_static_mutex()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-2075701"></a>

## asio::detail::std_static_mutex::init

Source/ThirdParty/asio/1.30.2/asio/detail/std_static_mutex.hpp, строка 47 · function

```
void asio::detail::std_static_mutex::init()
```

AST · строки 47–50

```
48 Пустое тело функции.
```

<a id="sym-2075702"></a>

## asio::detail::std_static_mutex::lock

Source/ThirdParty/asio/1.30.2/asio/detail/std_static_mutex.hpp, строка 53 · function

```
void asio::detail::std_static_mutex::lock()
```

Передаёт управление mutex_.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает mutex_.lock()
```

<a id="sym-2075703"></a>

## asio::detail::std_static_mutex::unlock

Source/ThirdParty/asio/1.30.2/asio/detail/std_static_mutex.hpp, строка 59 · function

```
void asio::detail::std_static_mutex::unlock()
```

Передаёт управление mutex_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает mutex_.unlock()
```

<a id="sym-2075704"></a>

## asio::detail::std_thread::std_thread

Source/ThirdParty/asio/1.30.2/asio/detail/std_thread.hpp, строка 33 · function

```
asio::detail::std_thread::std_thread(Function f,unsigned int=0)
```

AST · строки 33–36

```
34 Инициализирует — : thread_(f)
35 Пустое тело функции.
```

<a id="sym-2075705"></a>

## asio::detail::std_thread::~std_thread

Source/ThirdParty/asio/1.30.2/asio/detail/std_thread.hpp, строка 39 · function

```
asio::detail::std_thread::~std_thread()
```

Передаёт управление join без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает join()
```

<a id="sym-2075706"></a>

## asio::detail::std_thread::join

Source/ThirdParty/asio/1.30.2/asio/detail/std_thread.hpp, строка 45 · function

```
void asio::detail::std_thread::join()
```

AST · строки 45–49

```
47 Если (thread_.joinable())
48   Вызывает thread_.join()
```

<a id="sym-2075707"></a>

## asio::detail::std_thread::hardware_concurrency

Source/ThirdParty/asio/1.30.2/asio/detail/std_thread.hpp, строка 52 · function

```
std::size_t asio::detail::std_thread::hardware_concurrency()
```

Возвращает результат std::thread::hardware_concurrency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает std::thread::hardware_concurrency()
```

<a id="sym-2075708"></a>

## asio::detail::strand_executor_service::strand_impl::~strand_impl

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 44 · prototype

```
ASIO_DECL asio::detail::strand_executor_service::strand_impl::~strand_impl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2075709"></a>

## asio::detail::strand_executor_service::strand_executor_service

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 82 · prototype

```
ASIO_DECL asio::detail::strand_executor_service::strand_executor_service(execution_context & context)
```

Комментарий исходника

```
Construct a new strand service for the specified context.
```

<a id="sym-2075710"></a>

## asio::detail::strand_executor_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 85 · prototype

```
ASIO_DECL void asio::detail::strand_executor_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2075711"></a>

## asio::detail::strand_executor_service::create_implementation

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 88 · prototype

```
ASIO_DECL implementation_type asio::detail::strand_executor_service::create_implementation()
```

Комментарий исходника

```
Create a new strand_executor implementation.
```

<a id="sym-2075712"></a>

## asio::detail::strand_executor_service::execute

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 92 · prototype

```
void asio::detail::strand_executor_service::execute(const implementation_type & impl,Executor & ex,Function && function,enable_if_t<can_query<Executor,execution::allocator_t<void>>::value> * =0)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074376)

Комментарий исходника

```
Request invocation of the given function.
```

<a id="sym-2075713"></a>

## asio::detail::strand_executor_service::execute

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 100 · prototype

```
void asio::detail::strand_executor_service::execute(const implementation_type & impl,Executor & ex,Function && function,enable_if_t<!can_query<Executor,execution::allocator_t<void>>::value> * =0)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074377)

Комментарий исходника

```
Request invocation of the given function.
```

<a id="sym-2075714"></a>

## asio::detail::strand_executor_service::dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 108 · prototype

```
void asio::detail::strand_executor_service::dispatch(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074379)

Комментарий исходника

```
Request invocation of the given function.
```

<a id="sym-2075715"></a>

## asio::detail::strand_executor_service::post

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 113 · prototype

```
void asio::detail::strand_executor_service::post(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074380)

Комментарий исходника

```
Request invocation of the given function and return immediately.
```

<a id="sym-2075716"></a>

## asio::detail::strand_executor_service::defer

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 118 · prototype

```
void asio::detail::strand_executor_service::defer(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074381)

Комментарий исходника

```
Request invocation of the given function and return immediately.
```

<a id="sym-2075717"></a>

## asio::detail::strand_executor_service::running_in_this_thread

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 122 · prototype

```
ASIO_DECL bool asio::detail::strand_executor_service::running_in_this_thread(const implementation_type & impl)
```

Комментарий исходника

```
Determine whether the strand is running in the current thread.
```

<a id="sym-2075718"></a>

## asio::detail::strand_executor_service::enqueue

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 131 · prototype

```
ASIO_DECL bool asio::detail::strand_executor_service::enqueue(const implementation_type & impl,scheduler_operation * op)
```

Комментарий исходника

```
Adds a function to the strand. Returns true if it acquires the lock.
```

<a id="sym-2075719"></a>

## asio::detail::strand_executor_service::push_waiting_to_ready

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 136 · prototype

```
ASIO_DECL bool asio::detail::strand_executor_service::push_waiting_to_ready(implementation_type & impl)
```

Комментарий исходника

```
Transfers waiting handlers to the ready queue. Returns true if one or more
handlers were transferred.
```

<a id="sym-2075720"></a>

## asio::detail::strand_executor_service::run_ready_handlers

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 139 · prototype

```
ASIO_DECL void asio::detail::strand_executor_service::run_ready_handlers(implementation_type & impl)
```

Комментарий исходника

```
Invokes all ready-to-run handlers.
```

<a id="sym-2075721"></a>

## asio::detail::strand_executor_service::do_execute

Source/ThirdParty/asio/1.30.2/asio/detail/strand_executor_service.hpp, строка 143 · prototype

```
void asio::detail::strand_executor_service::do_execute(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074378)

Комментарий исходника

```
Helper function to request invocation of the given function.
```

<a id="sym-2075722"></a>

## asio::detail::strand_service::strand_impl::strand_impl

Source/ThirdParty/asio/1.30.2/asio/detail/strand_service.hpp, строка 48 · prototype

```
asio::detail::strand_service::strand_impl::strand_impl()
```

[Разбор связанной реализации](symbols-2075.md#sym-2074390)

<a id="sym-2075723"></a>

## asio::detail::strand_service::strand_service

Source/ThirdParty/asio/1.30.2/asio/detail/strand_service.hpp, строка 78 · prototype

```
ASIO_DECL asio::detail::strand_service::strand_service(asio::io_context & io_context)
```

Комментарий исходника

```
Construct a new strand service for the specified io_context.
```

<a id="sym-2075724"></a>

## asio::detail::strand_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/strand_service.hpp, строка 81 · prototype

```
ASIO_DECL void asio::detail::strand_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2075725"></a>

## asio::detail::strand_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/strand_service.hpp, строка 84 · prototype

```
ASIO_DECL void asio::detail::strand_service::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new strand implementation.
```

<a id="sym-2075726"></a>

## asio::detail::strand_service::dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/strand_service.hpp, строка 88 · prototype

```
void asio::detail::strand_service::dispatch(implementation_type & impl,Handler & handler)
```

Комментарий исходника

```
Request the io_context to invoke the given handler.
```

<a id="sym-2075727"></a>

## asio::detail::strand_service::post

Source/ThirdParty/asio/1.30.2/asio/detail/strand_service.hpp, строка 92 · prototype

```
void asio::detail::strand_service::post(implementation_type & impl,Handler & handler)
```

Комментарий исходника

```
Request the io_context to invoke the given handler and return immediately.
```

<a id="sym-2075728"></a>

## asio::detail::strand_service::running_in_this_thread

Source/ThirdParty/asio/1.30.2/asio/detail/strand_service.hpp, строка 95 · prototype

```
ASIO_DECL bool asio::detail::strand_service::running_in_this_thread(const implementation_type & impl) const
```

Комментарий исходника

```
Determine whether the strand is running in the current thread.
```

<a id="sym-2075729"></a>

## asio::detail::strand_service::do_dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/strand_service.hpp, строка 100 · prototype

```
ASIO_DECL void asio::detail::strand_service::do_dispatch(implementation_type & impl,operation * op)
```

Комментарий исходника

```
Helper function to dispatch a handler.
```

<a id="sym-2075730"></a>

## asio::detail::strand_service::do_post

Source/ThirdParty/asio/1.30.2/asio/detail/strand_service.hpp, строка 103 · prototype

```
ASIO_DECL void asio::detail::strand_service::do_post(implementation_type & impl,operation * op,bool is_continuation)
```

Комментарий исходника

```
Helper function to post a handler.
```

<a id="sym-2075731"></a>

## asio::detail::strand_service::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/strand_service.hpp, строка 106 · prototype

```
ASIO_DECL void asio::detail::strand_service::do_complete(void * owner,operation * base,const asio::error_code & ec,std::size_t bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075732"></a>

## asio::detail::thread_context::top_of_thread_call_stack

Source/ThirdParty/asio/1.30.2/asio/detail/thread_context.hpp, строка 35 · prototype

```
ASIO_DECL thread_info_base * asio::detail::thread_context::top_of_thread_call_stack()
```

Комментарий исходника

```
Obtain a pointer to the top of the thread call stack. Returns null when
not running inside a thread context.
```

<a id="sym-2075733"></a>

## asio::detail::thread_group::thread_group

Source/ThirdParty/asio/1.30.2/asio/detail/thread_group.hpp, строка 31 · function

```
asio::detail::thread_group::thread_group()
```

AST · строки 31–34

```
32 Инициализирует — : first_(0)
33 Пустое тело функции.
```

<a id="sym-2075734"></a>

## asio::detail::thread_group::~thread_group

Source/ThirdParty/asio/1.30.2/asio/detail/thread_group.hpp, строка 37 · function

```
asio::detail::thread_group::~thread_group()
```

Передаёт управление join без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает join()
```

<a id="sym-2075735"></a>

## asio::detail::thread_group::create_thread

Source/ThirdParty/asio/1.30.2/asio/detail/thread_group.hpp, строка 44 · function

```
void asio::detail::thread_group::create_thread(Function f)
```

AST · строки 44–47

```
46 Записывает в first_ значение new item(f, first_)
```

<a id="sym-2075736"></a>

## asio::detail::thread_group::create_threads

Source/ThirdParty/asio/1.30.2/asio/detail/thread_group.hpp, строка 51 · function

```
void asio::detail::thread_group::create_threads(Function f,std::size_t num_threads)
```

AST · строки 51–55

```
53 Цикл — for (std::size_t i = 0; i < num_threads; ++i)
54   Вызывает create_thread(f)
```

<a id="sym-2075737"></a>

## asio::detail::thread_group::join

Source/ThirdParty/asio/1.30.2/asio/detail/thread_group.hpp, строка 58 · function

```
void asio::detail::thread_group::join()
```

AST · строки 58–67

```
60 Цикл с условием — while (first_)
62   Вызывает first_->thread_.join()
63   Объявляет — item* tmp = first_;
64   Записывает в first_ значение first_->next_
65   Операция — delete tmp
```

<a id="sym-2075738"></a>

## asio::detail::thread_group::empty

Source/ThirdParty/asio/1.30.2/asio/detail/thread_group.hpp, строка 70 · function

```
bool asio::detail::thread_group::empty() const
```

Результат определяет оператор == для левого операнда first_ и правого операнда 0.

AST · строки 70–73

```
72 Возвращает first_ == 0
```

<a id="sym-2075739"></a>

## asio::detail::thread_group::item::item

Source/ThirdParty/asio/1.30.2/asio/detail/thread_group.hpp, строка 80 · function

```
asio::detail::thread_group::item::item(Function f,item * next)
```

AST · строки 80–84

```
81 Инициализирует — : thread_(f), next_(next)
83 Пустое тело функции.
```

<a id="sym-2075740"></a>

## asio::detail::thread_info_base::thread_info_base

Source/ThirdParty/asio/1.30.2/asio/detail/thread_info_base.hpp, строка 94 · function

```
asio::detail::thread_info_base::thread_info_base()
```

Границы Ctags · строки 94–101

```
99 Цикл — for (int i = 0; i < max_mem_index; ++i)
100   Записывает в reusable_memory_[i] значение 0
```

<a id="sym-2075741"></a>

## asio::detail::thread_info_base::~thread_info_base

Source/ThirdParty/asio/1.30.2/asio/detail/thread_info_base.hpp, строка 103 · function

```
asio::detail::thread_info_base::~thread_info_base()
```

AST · строки 103–113

```
105 Цикл — for (int i = 0; i < max_mem_index; ++i)
110   Если (reusable_memory_[i])
111     Вызывает aligned_delete(reusable_memory_[i])
```

<a id="sym-2075742"></a>

## asio::detail::thread_info_base::allocate

Source/ThirdParty/asio/1.30.2/asio/detail/thread_info_base.hpp, строка 115 · function

```
void * asio::detail::thread_info_base::allocate(thread_info_base * this_thread,std::size_t size,std::size_t align=ASIO_DEFAULT_ALIGN)
```

AST · строки 115–119

```
118 Возвращает allocate(default_tag(), this_thread, size, align)
```

<a id="sym-2075743"></a>

## asio::detail::thread_info_base::deallocate

Source/ThirdParty/asio/1.30.2/asio/detail/thread_info_base.hpp, строка 121 · function

```
void asio::detail::thread_info_base::deallocate(thread_info_base * this_thread,void * pointer,std::size_t size)
```

AST · строки 121–125

```
124 Вызывает deallocate(default_tag(), this_thread, pointer, size)
```

<a id="sym-2075744"></a>

## asio::detail::thread_info_base::allocate

Source/ThirdParty/asio/1.30.2/asio/detail/thread_info_base.hpp, строка 128 · function

```
void * asio::detail::thread_info_base::allocate(Purpose,thread_info_base * this_thread,std::size_t size,std::size_t align=ASIO_DEFAULT_ALIGN)
```

AST · строки 128–169

```
131 Объявляет — std::size_t chunks = (size + chunk_size - 1) / chunk_size;
133 Если (this_thread)
135   Цикл — for (int mem_index = Purpose::begin_mem_index; mem_index < Purpose::end_mem_index; ++mem_index)
138     Если (this_thread->reusable_memory_[mem_index])
140       Объявляет — void* const pointer = this_thread->reusable_memory_[mem_index];
141       Объявляет — unsigned char* const mem = static_cast<unsigned char*>(pointer);
142       Если (static_cast<std::size_t>(mem[0]) >= chunks && reinterpret_cast<std::size_t>(pointer) % align == 0)
145         Записывает в this_thread->reusable_memory_[mem_index] значение 0
146         Записывает в mem[size] значение mem[0]
147         Возвращает pointer
152   Цикл — for (int mem_index = Purpose::begin_mem_index; mem_index < Purpose::end_mem_index; ++mem_index)
155     Если (this_thread->reusable_memory_[mem_index])
157       Объявляет — void* const pointer = this_thread->reusable_memory_[mem_index];
158       Записывает в this_thread->reusable_memory_[mem_index] значение 0
159       Вызывает aligned_delete(pointer)
160       Выходит из ближайшего цикла или switch — break;
165 Объявляет — void* const pointer = aligned_new(align, chunks * chunk_size + 1);
166 Объявляет — unsigned char* const mem = static_cast<unsigned char*>(pointer);
167 Записывает в mem[size] значение (chunks <= UCHAR_MAX) ? static_cast<unsigned char>(chunks) : 0
168 Возвращает pointer
```

<a id="sym-2075745"></a>

## asio::detail::thread_info_base::deallocate

Source/ThirdParty/asio/1.30.2/asio/detail/thread_info_base.hpp, строка 172 · function

```
void asio::detail::thread_info_base::deallocate(Purpose,thread_info_base * this_thread,void * pointer,std::size_t size)
```

AST · строки 172–194

```
175 Если (size <= chunk_size * UCHAR_MAX)
177   Если (this_thread)
179     Цикл — for (int mem_index = Purpose::begin_mem_index; mem_index < Purpose::end_mem_index; ++mem_index)
182       Если (this_thread->reusable_memory_[mem_index] == 0)
184         Объявляет — unsigned char* const mem = static_cast<unsigned char*>(pointer);
185         Записывает в mem[0] значение mem[size]
186         Записывает в this_thread->reusable_memory_[mem_index] значение pointer
187         Завершает вызов без значения
193 Вызывает aligned_delete(pointer)
```

<a id="sym-2075746"></a>

## asio::detail::thread_info_base::capture_current_exception

Source/ThirdParty/asio/1.30.2/asio/detail/thread_info_base.hpp, строка 196 · function

```
void asio::detail::thread_info_base::capture_current_exception()
```

AST · строки 196–215

```
198 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
199   Выбор ветви — switch (has_pending_exception_)
201     Ветка 0
202       Записывает в has_pending_exception_ значение 1
203       Записывает в pending_exception_ значение std::current_exception()
204       Выходит из ближайшего цикла или switch — break;
205     Ветка 1
206       Записывает в has_pending_exception_ значение 2
207       Записывает в pending_exception_ значение std::make_exception_ptr<multiple_exceptions>( multiple_exceptions(pending_exception_))
210       Выходит из ближайшего цикла или switch — break;
211     Ветка default
212       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2075747"></a>

## asio::detail::thread_info_base::rethrow_pending_exception

Source/ThirdParty/asio/1.30.2/asio/detail/thread_info_base.hpp, строка 217 · function

```
void asio::detail::thread_info_base::rethrow_pending_exception()
```

AST · строки 217–229

```
219 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
220   Если (has_pending_exception_ > 0)
222     Записывает в has_pending_exception_ значение 0
223     Объявляет — std::exception_ptr ex( static_cast<std::exception_ptr&&>( pending_exception_));
226     Вызывает std::rethrow_exception(ex)
```

<a id="sym-2075748"></a>

## asio::detail::do_throw_error

Source/ThirdParty/asio/1.30.2/asio/detail/throw_error.hpp, строка 27 · prototype

```
ASIO_DECL void asio::detail::do_throw_error(const asio::error_code & err ASIO_SOURCE_LOCATION_PARAM)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 41](symbols-2076.md#sym-2075750) · [строка 50](symbols-2076.md#sym-2075751)

<a id="sym-2075749"></a>

## asio::detail::do_throw_error

Source/ThirdParty/asio/1.30.2/asio/detail/throw_error.hpp, строка 31 · prototype

```
ASIO_DECL void asio::detail::do_throw_error(const asio::error_code & err,const char * location ASIO_SOURCE_LOCATION_PARAM)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 41](symbols-2076.md#sym-2075750) · [строка 50](symbols-2076.md#sym-2075751)

<a id="sym-2075750"></a>

## asio::detail::throw_error

Source/ThirdParty/asio/1.30.2/asio/detail/throw_error.hpp, строка 36 · function

```
void asio::detail::throw_error(const asio::error_code & err ASIO_SOURCE_LOCATION_DEFAULTED_PARAM)
```

AST с фрагментами · строки 36–42

```
40 Если (err)
41   Вызывает do_throw_error(err ASIO_SOURCE_LOCATION_ARG)
```

<a id="sym-2075751"></a>

## asio::detail::throw_error

Source/ThirdParty/asio/1.30.2/asio/detail/throw_error.hpp, строка 44 · function

```
void asio::detail::throw_error(const asio::error_code & err,const char * location ASIO_SOURCE_LOCATION_DEFAULTED_PARAM)
```

AST с фрагментами · строки 44–51

```
49 Если (err)
50   Вызывает do_throw_error(err, location ASIO_SOURCE_LOCATION_ARG)
```

<a id="sym-2075752"></a>

## asio::detail::timer_queue::per_timer_data::per_timer_data

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 49 · function

```
asio::detail::timer_queue::per_timer_data::per_timer_data()
```

AST · строки 49–53

```
49 Инициализирует — : heap_index_((std::numeric_limits<std::size_t>::max)()), next_(0), prev_(0)
52 Пустое тело функции.
```

<a id="sym-2075753"></a>

## asio::detail::timer_queue::timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 70 · function

```
asio::detail::timer_queue::timer_queue()
```

AST · строки 70–74

```
71 Инициализирует — : timers_(), heap_()
73 Пустое тело функции.
```

<a id="sym-2075754"></a>

## asio::detail::timer_queue::enqueue_timer

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 79 · function

```
bool asio::detail::timer_queue::enqueue_timer(const time_type & time,per_timer_data & timer,wait_op * op)
```

AST · строки 79–112

```
82 Если (timer.prev_ == 0 && &timer != timers_)
84   Если (this->is_positive_infinity(time))
87     Записывает в timer.heap_index_ значение (std::numeric_limits<std::size_t>::max)()
89   Иначе
93     Записывает в timer.heap_index_ значение heap_.size()
94     Объявляет — heap_entry entry = { time, &timer };
95     Вызывает heap_.push_back(entry)
96     Вызывает up_heap(heap_.size() - 1)
100   Записывает в timer.next_ значение timers_
101   Записывает в timer.prev_ значение 0
102   Если (timers_)
103     Записывает в timers_->prev_ значение &timer
104   Записывает в timers_ значение &timer
108 Вызывает timer.op_queue_.push(op)
111 Возвращает timer.heap_index_ == 0 && timer.op_queue_.front() == op
```

<a id="sym-2075755"></a>

## asio::detail::timer_queue::empty

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 115 · function

```
bool asio::detail::timer_queue::empty() const
```

Результат определяет оператор == для левого операнда timers_ и правого операнда 0.

AST · строки 115–118

```
117 Возвращает timers_ == 0
```

<a id="sym-2075756"></a>

## asio::detail::timer_queue::wait_duration_msec

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 121 · function

```
long asio::detail::timer_queue::wait_duration_msec(long max_duration) const
```

AST · строки 121–130

```
123 Если (heap_.empty())
124   Возвращает max_duration
126 Возвращает this->to_msec( Time_Traits::to_posix_duration( Time_Traits::subtract(heap_[0].time_, Time_Traits::now())), max_duration)
```

<a id="sym-2075757"></a>

## asio::detail::timer_queue::wait_duration_usec

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 133 · function

```
long asio::detail::timer_queue::wait_duration_usec(long max_duration) const
```

AST · строки 133–142

```
135 Если (heap_.empty())
136   Возвращает max_duration
138 Возвращает this->to_usec( Time_Traits::to_posix_duration( Time_Traits::subtract(heap_[0].time_, Time_Traits::now())), max_duration)
```

<a id="sym-2075758"></a>

## asio::detail::timer_queue::get_ready_timers

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 145 · function

```
void asio::detail::timer_queue::get_ready_timers(op_queue<operation> & ops)
```

AST · строки 145–162

```
147 Если (!heap_.empty())
149   Объявляет — const time_type now = Time_Traits::now();
150   Цикл с условием — while (!heap_.empty() && !Time_Traits::less_than(now, heap_[0].time_))
152     Объявляет — per_timer_data* timer = heap_[0].timer_;
153     Цикл с условием — while (wait_op* op = timer->op_queue_.front())
155       Вызывает timer->op_queue_.pop()
156       Записывает в op->ec_ значение asio::error_code()
157       Вызывает ops.push(op)
159     Вызывает remove_timer(*timer)
```

<a id="sym-2075759"></a>

## asio::detail::timer_queue::get_all_timers

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 165 · function

```
void asio::detail::timer_queue::get_all_timers(op_queue<operation> & ops)
```

AST · строки 165–177

```
167 Цикл с условием — while (timers_)
169   Объявляет — per_timer_data* timer = timers_;
170   Записывает в timers_ значение timers_->next_
171   Вызывает ops.push(timer->op_queue_)
172   Записывает в timer->next_ значение 0
173   Записывает в timer->prev_ значение 0
176 Вызывает heap_.clear()
```

<a id="sym-2075760"></a>

## asio::detail::timer_queue::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 180 · function

```
std::size_t asio::detail::timer_queue::cancel_timer(per_timer_data & timer,op_queue<operation> & ops,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

AST · строки 180–198

```
183 Объявляет — std::size_t num_cancelled = 0;
184 Если (timer.prev_ != 0 || &timer == timers_)
186   Цикл с условием — while (wait_op* op = (num_cancelled != max_cancelled) ? timer.op_queue_.front() : 0)
189     Записывает в op->ec_ значение asio::error::operation_aborted
190     Вызывает timer.op_queue_.pop()
191     Вызывает ops.push(op)
192     Операция — ++num_cancelled
194   Если (timer.op_queue_.empty())
195     Вызывает remove_timer(timer)
197 Возвращает num_cancelled
```

<a id="sym-2075761"></a>

## asio::detail::timer_queue::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 201 · function

```
void asio::detail::timer_queue::cancel_timer_by_key(per_timer_data * timer,op_queue<operation> & ops,void * cancellation_key)
```

AST · строки 201–222

```
204 Если (timer->prev_ != 0 || timer == timers_)
206   Объявляет — op_queue<wait_op> other_ops;
207   Цикл с условием — while (wait_op* op = timer->op_queue_.front())
209     Вызывает timer->op_queue_.pop()
210     Если (op->cancellation_key_ == cancellation_key)
212       Записывает в op->ec_ значение asio::error::operation_aborted
213       Вызывает ops.push(op)
215     Иначе
216       Вызывает other_ops.push(op)
218   Вызывает timer->op_queue_.push(other_ops)
219   Если (timer->op_queue_.empty())
220     Вызывает remove_timer(*timer)
```

<a id="sym-2075762"></a>

## asio::detail::timer_queue::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 225 · function

```
void asio::detail::timer_queue::move_timer(per_timer_data & target,per_timer_data & source)
```

AST · строки 225–245

```
227 Вызывает target.op_queue_.push(source.op_queue_)
229 Записывает в target.heap_index_ значение source.heap_index_
230 Записывает в source.heap_index_ значение (std::numeric_limits<std::size_t>::max)()
232 Если (target.heap_index_ < heap_.size())
233   Записывает в heap_[target.heap_index_].timer_ значение &target
235 Если (timers_ == &source)
236   Записывает в timers_ значение &target
237 Если (source.prev_)
238   Записывает в source.prev_->next_ значение &target
239 Если (source.next_)
240   Записывает в source.next_->prev_ значение &target
241 Записывает в target.next_ значение source.next_
242 Записывает в target.prev_ значение source.prev_
243 Записывает в source.next_ значение 0
244 Записывает в source.prev_ значение 0
```

<a id="sym-2075763"></a>

## asio::detail::timer_queue::up_heap

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 249 · function

```
void asio::detail::timer_queue::up_heap(std::size_t index)
```

AST · строки 249–259

```
251 Цикл с условием — while (index > 0)
253   Объявляет — std::size_t parent = (index - 1) / 2;
254   Если (!Time_Traits::less_than(heap_[index].time_, heap_[parent].time_))
255     Выходит из ближайшего цикла или switch — break;
256   Вызывает swap_heap(index, parent)
257   Записывает в index значение parent
```

<a id="sym-2075764"></a>

## asio::detail::timer_queue::down_heap

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 262 · function

```
void asio::detail::timer_queue::down_heap(std::size_t index)
```

AST · строки 262–277

```
264 Объявляет — std::size_t child = index * 2 + 1;
265 Цикл с условием — while (child < heap_.size())
267   Объявляет — std::size_t min_child = (child + 1 == heap_.size() || Time_Traits::less_than( heap_[child].time_, heap_[child + 1].time_)) ? child : child + 1;
271   Если (Time_Traits::less_than(heap_[index].time_, heap_[min_child].time_))
272     Выходит из ближайшего цикла или switch — break;
273   Вызывает swap_heap(index, min_child)
274   Записывает в index значение min_child
275   Записывает в child значение index * 2 + 1
```

<a id="sym-2075765"></a>

## asio::detail::timer_queue::swap_heap

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 280 · function

```
void asio::detail::timer_queue::swap_heap(std::size_t index1,std::size_t index2)
```

AST · строки 280–287

```
282 Объявляет — heap_entry tmp = heap_[index1];
283 Записывает в heap_[index1] значение heap_[index2]
284 Записывает в heap_[index2] значение tmp
285 Записывает в heap_[index1].timer_->heap_index_ значение index1
286 Записывает в heap_[index2].timer_->heap_index_ значение index2
```

<a id="sym-2075766"></a>

## asio::detail::timer_queue::remove_timer

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 290 · function

```
void asio::detail::timer_queue::remove_timer(per_timer_data & timer)
```

AST · строки 290–323

```
293 Объявляет — std::size_t index = timer.heap_index_;
294 Если (!heap_.empty() && index < heap_.size())
296   Если (index == heap_.size() - 1)
298     Записывает в timer.heap_index_ значение (std::numeric_limits<std::size_t>::max)()
299     Вызывает heap_.pop_back()
301   Иначе
303     Вызывает swap_heap(index, heap_.size() - 1)
304     Записывает в timer.heap_index_ значение (std::numeric_limits<std::size_t>::max)()
305     Вызывает heap_.pop_back()
306     Если (index > 0 && Time_Traits::less_than( heap_[index].time_, heap_[(index - 1) / 2].time_))
308       Вызывает up_heap(index)
309     Иначе
310       Вызывает down_heap(index)
315 Если (timers_ == &timer)
316   Записывает в timers_ значение timer.next_
317 Если (timer.prev_)
318   Записывает в timer.prev_->next_ значение timer.next_
319 Если (timer.next_)
320   Записывает в timer.next_->prev_ значение timer.prev_
321 Записывает в timer.next_ значение 0
322 Записывает в timer.prev_ значение 0
```

<a id="sym-2075767"></a>

## asio::detail::timer_queue::is_positive_infinity

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 327 · function

```
bool asio::detail::timer_queue::is_positive_infinity(const Time_Type &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 327–330

```
329 Возвращает false
```

<a id="sym-2075768"></a>

## asio::detail::timer_queue::is_positive_infinity

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 334 · function

```
bool asio::detail::timer_queue::is_positive_infinity(const boost::date_time::base_time<T,TimeSystem> & time)
```

Возвращает результат time.is_pos_infinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–338

```
337 Возвращает time.is_pos_infinity()
```

<a id="sym-2075769"></a>

## asio::detail::timer_queue::to_msec

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 342 · function

```
long asio::detail::timer_queue::to_msec(const Duration & d,long max_duration) const
```

AST · строки 342–352

```
344 Если (d.ticks() <= 0)
345   Возвращает 0
346 Объявляет — int64_t msec = d.total_milliseconds();
347 Если (msec == 0)
348   Возвращает 1
349 Если (msec > max_duration)
350   Возвращает max_duration
351 Возвращает static_cast<long>(msec)
```

<a id="sym-2075770"></a>

## asio::detail::timer_queue::to_usec

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue.hpp, строка 356 · function

```
long asio::detail::timer_queue::to_usec(const Duration & d,long max_duration) const
```

AST · строки 356–366

```
358 Если (d.ticks() <= 0)
359   Возвращает 0
360 Объявляет — int64_t usec = d.total_microseconds();
361 Если (usec == 0)
362   Возвращает 1
363 Если (usec > max_duration)
364   Возвращает max_duration
365 Возвращает static_cast<long>(usec)
```

<a id="sym-2075771"></a>

## asio::detail::timer_queue_base::timer_queue_base

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_base.hpp, строка 33 · function

```
asio::detail::timer_queue_base::timer_queue_base()
```

AST · строки 33–33

```
33 Инициализирует — : next_(0)
33 Пустое тело функции.
```

<a id="sym-2075772"></a>

## asio::detail::timer_queue_base::~timer_queue_base

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_base.hpp, строка 36 · function

```
asio::detail::timer_queue_base::~timer_queue_base()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-2075773"></a>

## asio::detail::timer_queue_base::empty

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_base.hpp, строка 39 · prototype

```
bool asio::detail::timer_queue_base::empty() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2075774"></a>

## asio::detail::timer_queue_base::wait_duration_msec

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_base.hpp, строка 42 · prototype

```
long asio::detail::timer_queue_base::wait_duration_msec(long max_duration) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2075775"></a>

## asio::detail::timer_queue_base::wait_duration_usec

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_base.hpp, строка 45 · prototype

```
long asio::detail::timer_queue_base::wait_duration_usec(long max_duration) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2075776"></a>

## asio::detail::timer_queue_base::get_ready_timers

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_base.hpp, строка 48 · prototype

```
void asio::detail::timer_queue_base::get_ready_timers(op_queue<operation> & ops)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2075777"></a>

## asio::detail::timer_queue_base::get_all_timers

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_base.hpp, строка 51 · prototype

```
void asio::detail::timer_queue_base::get_all_timers(op_queue<operation> & ops)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2075778"></a>

## asio::detail::timer_queue::timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_ptime.hpp, строка 49 · prototype

```
ASIO_DECL asio::detail::timer_queue::timer_queue()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075779"></a>

## asio::detail::timer_queue::~timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_ptime.hpp, строка 52 · prototype

```
ASIO_DECL asio::detail::timer_queue::~timer_queue()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2075780"></a>

## asio::detail::timer_queue::enqueue_timer

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_ptime.hpp, строка 57 · prototype

```
ASIO_DECL bool asio::detail::timer_queue::enqueue_timer(const time_type & time,per_timer_data & timer,wait_op * op)
```

Комментарий исходника

```
Add a new timer to the queue. Returns true if this is the timer that is
earliest in the queue, in which case the reactor's event demultiplexing
function call may need to be interrupted and restarted.
```

<a id="sym-2075781"></a>

## asio::detail::timer_queue::empty

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_ptime.hpp, строка 61 · prototype

```
ASIO_DECL bool asio::detail::timer_queue::empty() const
```

Комментарий исходника

```
Whether there are no timers in the queue.
```

<a id="sym-2075782"></a>

## asio::detail::timer_queue::wait_duration_msec

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_ptime.hpp, строка 64 · prototype

```
ASIO_DECL long asio::detail::timer_queue::wait_duration_msec(long max_duration) const
```

Комментарий исходника

```
Get the time for the timer that is earliest in the queue.
```

<a id="sym-2075783"></a>

## asio::detail::timer_queue::wait_duration_usec

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_ptime.hpp, строка 67 · prototype

```
ASIO_DECL long asio::detail::timer_queue::wait_duration_usec(long max_duration) const
```

Комментарий исходника

```
Get the time for the timer that is earliest in the queue.
```

<a id="sym-2075784"></a>

## asio::detail::timer_queue::get_ready_timers

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_ptime.hpp, строка 70 · prototype

```
ASIO_DECL void asio::detail::timer_queue::get_ready_timers(op_queue<operation> & ops)
```

Комментарий исходника

```
Dequeue all timers not later than the current time.
```

<a id="sym-2075785"></a>

## asio::detail::timer_queue::get_all_timers

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_ptime.hpp, строка 73 · prototype

```
ASIO_DECL void asio::detail::timer_queue::get_all_timers(op_queue<operation> & ops)
```

Комментарий исходника

```
Dequeue all timers.
```

<a id="sym-2075786"></a>

## asio::detail::timer_queue::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_ptime.hpp, строка 76 · prototype

```
ASIO_DECL std::size_t asio::detail::timer_queue::cancel_timer(per_timer_data & timer,op_queue<operation> & ops,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

Комментарий исходника

```
Cancel and dequeue operations for the given timer.
```

<a id="sym-2075787"></a>

## asio::detail::timer_queue::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_ptime.hpp, строка 81 · prototype

```
ASIO_DECL void asio::detail::timer_queue::cancel_timer_by_key(per_timer_data * timer,op_queue<operation> & ops,void * cancellation_key)
```

Комментарий исходника

```
Cancel and dequeue operations for the given timer and key.
```

<a id="sym-2075788"></a>

## asio::detail::timer_queue::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_ptime.hpp, строка 85 · prototype

```
ASIO_DECL void asio::detail::timer_queue::move_timer(per_timer_data & target,per_timer_data & source)
```

Комментарий исходника

```
Move operations from one timer to another, empty timer.
```

<a id="sym-2075789"></a>

## asio::detail::timer_queue_set::timer_queue_set

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_set.hpp, строка 30 · prototype

```
ASIO_DECL asio::detail::timer_queue_set::timer_queue_set()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075790"></a>

## asio::detail::timer_queue_set::insert

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_set.hpp, строка 33 · prototype

```
ASIO_DECL void asio::detail::timer_queue_set::insert(timer_queue_base * q)
```

Комментарий исходника

```
Add a timer queue to the set.
```

<a id="sym-2075791"></a>

## asio::detail::timer_queue_set::erase

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_set.hpp, строка 36 · prototype

```
ASIO_DECL void asio::detail::timer_queue_set::erase(timer_queue_base * q)
```

Комментарий исходника

```
Remove a timer queue from the set.
```

<a id="sym-2075792"></a>

## asio::detail::timer_queue_set::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_set.hpp, строка 39 · prototype

```
ASIO_DECL bool asio::detail::timer_queue_set::all_empty() const
```

Комментарий исходника

```
Determine whether all queues are empty.
```

<a id="sym-2075793"></a>

## asio::detail::timer_queue_set::wait_duration_msec

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_set.hpp, строка 42 · prototype

```
ASIO_DECL long asio::detail::timer_queue_set::wait_duration_msec(long max_duration) const
```

Комментарий исходника

```
Get the wait duration in milliseconds.
```

<a id="sym-2075794"></a>

## asio::detail::timer_queue_set::wait_duration_usec

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_set.hpp, строка 45 · prototype

```
ASIO_DECL long asio::detail::timer_queue_set::wait_duration_usec(long max_duration) const
```

Комментарий исходника

```
Get the wait duration in microseconds.
```

<a id="sym-2075795"></a>

## asio::detail::timer_queue_set::get_ready_timers

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_set.hpp, строка 48 · prototype

```
ASIO_DECL void asio::detail::timer_queue_set::get_ready_timers(op_queue<operation> & ops)
```

Комментарий исходника

```
Dequeue all ready timers.
```

<a id="sym-2075796"></a>

## asio::detail::timer_queue_set::get_all_timers

Source/ThirdParty/asio/1.30.2/asio/detail/timer_queue_set.hpp, строка 51 · prototype

```
ASIO_DECL void asio::detail::timer_queue_set::get_all_timers(op_queue<operation> & ops)
```

Комментарий исходника

```
Dequeue all timers.
```

<a id="sym-2075797"></a>

## asio::detail::tss_ptr::operator =

Source/ThirdParty/asio/1.30.2/asio/detail/tss_ptr.hpp, строка 50 · function

```
void asio::detail::tss_ptr::operator =(T * value)
```

AST · строки 50–61

```
52 Ветка препроцессора — #if !defined(ASIO_HAS_THREADS)
53   Вызывает null_tss_ptr<T>::operator=(value)
54   Ветка препроцессора — #elif defined(ASIO_HAS_THREAD_KEYWORD_EXTENSION)
55     Вызывает keyword_tss_ptr<T>::operator=(value)
56     Ветка препроцессора — #elif defined(ASIO_WINDOWS)
57       Вызывает win_tss_ptr<T>::operator=(value)
58       Ветка препроцессора — #elif defined(ASIO_HAS_PTHREADS)
59         Вызывает posix_tss_ptr<T>::operator=(value)
```

<a id="sym-2075798"></a>

## asio::defaulted_constraint::defaulted_constraint

Source/ThirdParty/asio/1.30.2/asio/detail/type_traits.hpp, строка 161 · function

```
asio::defaulted_constraint::defaulted_constraint()
```

AST · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-2075799"></a>

## asio::detail::wait_handler::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/wait_handler.hpp, строка 35 · prototype

```
asio::detail::wait_handler::ASIO_DEFINE_HANDLER_PTR(wait_handler)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075800"></a>

## asio::detail::wait_handler::wait_handler

Source/ThirdParty/asio/1.30.2/asio/detail/wait_handler.hpp, строка 37 · function

```
asio::detail::wait_handler::wait_handler(Handler & h,const IoExecutor & io_ex)
```

AST · строки 37–42

```
38 Инициализирует — : wait_op(&wait_handler::do_complete), handler_(static_cast<Handler&&>(h)), work_(handler_, io_ex)
41 Пустое тело функции.
```

<a id="sym-2075801"></a>

## asio::detail::wait_handler::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/wait_handler.hpp, строка 44 · function

```
void asio::detail::wait_handler::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 44–78

```
49 Объявляет — wait_handler* h(static_cast<wait_handler*>(base));
50 Объявляет — ptr p = { asio::detail::addressof(h->handler_), h, h };
52 Вызывает ASIO_HANDLER_COMPLETION((*h))
55 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( h->work_));
65 Объявляет — detail::binder1<Handler, asio::error_code> handler(h->handler_, h->ec_);
67 Записывает в p.h значение asio::detail::addressof(handler.handler_)
68 Вызывает p.reset()
71 Если (owner)
73   Объявляет — fenced_block b(fenced_block::half);
74   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
75   Вызывает w.complete(handler, handler.handler_)
76   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075802"></a>

## asio::detail::wait_op::wait_op

Source/ThirdParty/asio/1.30.2/asio/detail/wait_op.hpp, строка 37 · function

```
asio::detail::wait_op::wait_op(func_type func)
```

AST · строки 37–41

```
38 Инициализирует — : operation(func), cancellation_key_(0)
40 Пустое тело функции.
```

<a id="sym-2075803"></a>

## asio::detail::win_event::win_event

Source/ThirdParty/asio/1.30.2/asio/detail/win_event.hpp, строка 37 · prototype

```
ASIO_DECL asio::detail::win_event::win_event()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075804"></a>

## asio::detail::win_event::~win_event

Source/ThirdParty/asio/1.30.2/asio/detail/win_event.hpp, строка 40 · prototype

```
ASIO_DECL asio::detail::win_event::~win_event()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2075805"></a>

## asio::detail::win_event::signal

Source/ThirdParty/asio/1.30.2/asio/detail/win_event.hpp, строка 44 · function

```
void asio::detail::win_event::signal(Lock & lock)
```

Передаёт управление this->signal_all с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает this->signal_all(lock)
```

<a id="sym-2075806"></a>

## asio::detail::win_event::signal_all

Source/ThirdParty/asio/1.30.2/asio/detail/win_event.hpp, строка 51 · function

```
void asio::detail::win_event::signal_all(Lock & lock)
```

AST · строки 51–57

```
53 Вызывает ASIO_ASSERT(lock.locked())
54 Операция — (void)lock
55 Обновляет state_ операцией |= с 1
56 Вызывает ::SetEvent(events_[0])
```

<a id="sym-2075807"></a>

## asio::detail::win_event::unlock_and_signal_one

Source/ThirdParty/asio/1.30.2/asio/detail/win_event.hpp, строка 61 · function

```
void asio::detail::win_event::unlock_and_signal_one(Lock & lock)
```

AST · строки 61–69

```
63 Вызывает ASIO_ASSERT(lock.locked())
64 Обновляет state_ операцией |= с 1
65 Объявляет — bool have_waiters = (state_ > 1);
66 Вызывает lock.unlock()
67 Если (have_waiters)
68   Вызывает ::SetEvent(events_[1])
```

<a id="sym-2075808"></a>

## asio::detail::win_event::unlock_and_signal_one_for_destruction

Source/ThirdParty/asio/1.30.2/asio/detail/win_event.hpp, строка 73 · function

```
void asio::detail::win_event::unlock_and_signal_one_for_destruction(Lock & lock)
```

AST · строки 73–81

```
75 Вызывает ASIO_ASSERT(lock.locked())
76 Обновляет state_ операцией |= с 1
77 Объявляет — bool have_waiters = (state_ > 1);
78 Если (have_waiters)
79   Вызывает ::SetEvent(events_[1])
80 Вызывает lock.unlock()
```

<a id="sym-2075809"></a>

## asio::detail::win_event::maybe_unlock_and_signal_one

Source/ThirdParty/asio/1.30.2/asio/detail/win_event.hpp, строка 85 · function

```
bool asio::detail::win_event::maybe_unlock_and_signal_one(Lock & lock)
```

AST · строки 85–96

```
87 Вызывает ASIO_ASSERT(lock.locked())
88 Обновляет state_ операцией |= с 1
89 Если (state_ > 1)
91   Вызывает lock.unlock()
92   Вызывает ::SetEvent(events_[1])
93   Возвращает true
95 Возвращает false
```

<a id="sym-2075810"></a>

## asio::detail::win_event::clear

Source/ThirdParty/asio/1.30.2/asio/detail/win_event.hpp, строка 100 · function

```
void asio::detail::win_event::clear(Lock & lock)
```

AST · строки 100–106

```
102 Вызывает ASIO_ASSERT(lock.locked())
103 Операция — (void)lock
104 Вызывает ::ResetEvent(events_[0])
105 Обновляет state_ операцией &= с ~std::size_t(1)
```

<a id="sym-2075811"></a>

## asio::detail::win_event::wait

Source/ThirdParty/asio/1.30.2/asio/detail/win_event.hpp, строка 110 · function

```
void asio::detail::win_event::wait(Lock & lock)
```

AST · строки 110–125

```
112 Вызывает ASIO_ASSERT(lock.locked())
113 Цикл с условием — while ((state_ & 1) == 0)
115   Обновляет state_ операцией += с 2
116   Вызывает lock.unlock()
117   Ветка препроцессора — #if defined(ASIO_WINDOWS_APP)
118     Вызывает ::WaitForMultipleObjectsEx(2, events_, false, INFINITE, false)
119     Ветка препроцессора — #else // defined(ASIO_WINDOWS_APP)
120       Вызывает ::WaitForMultipleObjects(2, events_, false, INFINITE)
122   Вызывает lock.lock()
123   Обновляет state_ операцией -= с 2
```

<a id="sym-2075812"></a>

## asio::detail::win_event::wait_for_usec

Source/ThirdParty/asio/1.30.2/asio/detail/win_event.hpp, строка 129 · function

```
bool asio::detail::win_event::wait_for_usec(Lock & lock,long usec)
```

AST · строки 129–146

```
131 Вызывает ASIO_ASSERT(lock.locked())
132 Если ((state_ & 1) == 0)
134   Обновляет state_ операцией += с 2
135   Вызывает lock.unlock()
136   Объявляет — DWORD msec = usec > 0 ? (usec < 1000 ? 1 : usec / 1000) : 0;
137   Ветка препроцессора — #if defined(ASIO_WINDOWS_APP)
138     Вызывает ::WaitForMultipleObjectsEx(2, events_, false, msec, false)
139     Ветка препроцессора — #else // defined(ASIO_WINDOWS_APP)
140       Вызывает ::WaitForMultipleObjects(2, events_, false, msec)
142   Вызывает lock.lock()
143   Обновляет state_ операцией -= с 2
145 Возвращает (state_ & 1) != 0
```

<a id="sym-2075813"></a>

## asio::detail::win_fd_set_adapter::win_fd_set_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/win_fd_set_adapter.hpp, строка 37 · function

```
asio::detail::win_fd_set_adapter::win_fd_set_adapter()
```

AST · строки 37–45

```
38 Инициализирует — : capacity_(default_fd_set_size), max_descriptor_(invalid_socket)
41 Записывает в fd_set_ значение static_cast<win_fd_set*>(::operator new( sizeof(win_fd_set) - sizeof(SOCKET) + sizeof(SOCKET) * (capacity_)))
44 Записывает в fd_set_->fd_count значение 0
```

<a id="sym-2075814"></a>

## asio::detail::win_fd_set_adapter::~win_fd_set_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/win_fd_set_adapter.hpp, строка 47 · function

```
asio::detail::win_fd_set_adapter::~win_fd_set_adapter()
```

AST · строки 47–50

```
49 Вызывает ::operator delete(fd_set_)
```

<a id="sym-2075815"></a>

## asio::detail::win_fd_set_adapter::reset

Source/ThirdParty/asio/1.30.2/asio/detail/win_fd_set_adapter.hpp, строка 52 · function

```
void asio::detail::win_fd_set_adapter::reset()
```

AST · строки 52–56

```
54 Записывает в fd_set_->fd_count значение 0
55 Записывает в max_descriptor_ значение invalid_socket
```

<a id="sym-2075816"></a>

## asio::detail::win_fd_set_adapter::set

Source/ThirdParty/asio/1.30.2/asio/detail/win_fd_set_adapter.hpp, строка 58 · function

```
bool asio::detail::win_fd_set_adapter::set(socket_type descriptor)
```

AST · строки 58–67

```
60 Цикл — for (u_int i = 0; i < fd_set_->fd_count; ++i)
61   Если (fd_set_->fd_array[i] == descriptor)
62     Возвращает true
64 Вызывает reserve(fd_set_->fd_count + 1)
65 Записывает в fd_set_->fd_array[fd_set_->fd_count++] значение descriptor
66 Возвращает true
```

<a id="sym-2075817"></a>

## asio::detail::win_fd_set_adapter::set

Source/ThirdParty/asio/1.30.2/asio/detail/win_fd_set_adapter.hpp, строка 69 · function

```
void asio::detail::win_fd_set_adapter::set(reactor_op_queue<socket_type> & operations,op_queue<operation> &)
```

AST · строки 69–78

```
71 Объявляет — reactor_op_queue<socket_type>::iterator i = operations.begin();
72 Цикл с условием — while (i != operations.end())
74   Объявляет — reactor_op_queue<socket_type>::iterator op_iter = i++;
75   Вызывает reserve(fd_set_->fd_count + 1)
76   Записывает в fd_set_->fd_array[fd_set_->fd_count++] значение op_iter->first
```

<a id="sym-2075818"></a>

## asio::detail::win_fd_set_adapter::is_set

Source/ThirdParty/asio/1.30.2/asio/detail/win_fd_set_adapter.hpp, строка 80 · function

```
bool asio::detail::win_fd_set_adapter::is_set(socket_type descriptor) const
```

AST · строки 80–84

```
82 Возвращает !!__WSAFDIsSet(descriptor, const_cast<fd_set*>(reinterpret_cast<const fd_set*>(fd_set_)))
```

<a id="sym-2075819"></a>

## asio::detail::win_fd_set_adapter::operator fd_set*

Source/ThirdParty/asio/1.30.2/asio/detail/win_fd_set_adapter.hpp, строка 86 · function

```
asio::detail::win_fd_set_adapter::operator fd_set*()
```

Границы Ctags · строки 86–89

```
88 Возвращает reinterpret_cast<fd_set*>(fd_set_)
```

<a id="sym-2075820"></a>

## asio::detail::win_fd_set_adapter::max_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/win_fd_set_adapter.hpp, строка 91 · function

```
socket_type asio::detail::win_fd_set_adapter::max_descriptor() const
```

AST · строки 91–94

```
93 Возвращает max_descriptor_
```

<a id="sym-2075821"></a>

## asio::detail::win_fd_set_adapter::perform

Source/ThirdParty/asio/1.30.2/asio/detail/win_fd_set_adapter.hpp, строка 96 · function

```
void asio::detail::win_fd_set_adapter::perform(reactor_op_queue<socket_type> & operations,op_queue<operation> & ops) const
```

AST · строки 96–101

```
99 Цикл — for (u_int i = 0; i < fd_set_->fd_count; ++i)
100   Вызывает operations.perform_operations(fd_set_->fd_array[i], ops)
```

<a id="sym-2075822"></a>

## asio::detail::win_fd_set_adapter::reserve

Source/ThirdParty/asio/1.30.2/asio/detail/win_fd_set_adapter.hpp, строка 115 · function

```
void asio::detail::win_fd_set_adapter::reserve(u_int n)
```

AST · строки 115–135

```
117 Если (n <= capacity_)
118   Завершает вызов без значения
120 Объявляет — u_int new_capacity = capacity_ + capacity_ / 2;
121 Если (new_capacity < n)
122   Записывает в new_capacity значение n
124 Объявляет — win_fd_set* new_fd_set = static_cast<win_fd_set*>(::operator new( sizeof(win_fd_set) - sizeof(SOCKET) + sizeof(SOCKET) * (new_capacity)));
128 Записывает в new_fd_set->fd_count значение fd_set_->fd_count
129 Цикл — for (u_int i = 0; i < fd_set_->fd_count; ++i)
130   Записывает в new_fd_set->fd_array[i] значение fd_set_->fd_array[i]
132 Вызывает ::operator delete(fd_set_)
133 Записывает в fd_set_ значение new_fd_set
134 Записывает в capacity_ значение new_capacity
```

<a id="sym-2075823"></a>

## asio::detail::win_global_impl::~win_global_impl

Source/ThirdParty/asio/1.30.2/asio/detail/win_global.hpp, строка 31 · function

```
asio::detail::win_global_impl::~win_global_impl()
```

AST · строки 31–34

```
33 Операция — delete ptr_
```

<a id="sym-2075824"></a>

## asio::detail::win_global

Source/ThirdParty/asio/1.30.2/asio/detail/win_global.hpp, строка 52 · function

```
T & asio::detail::win_global()
```

Границы Ctags · строки 52–64

```
54 Если (static_cast<T*>(win_global_impl<T>::tss_ptr_) == 0)
56   Вызывает win_global_impl<T>::mutex_.init()
57   Объявляет — static_mutex::scoped_lock lock(win_global_impl<T>::mutex_);
58   Если (win_global_impl<T>::instance_.ptr_ == 0)
59     Записывает в win_global_impl<T>::instance_.ptr_ значение new T
60   Записывает в win_global_impl<T>::tss_ptr_ значение win_global_impl<T>::instance_.ptr_
63 Возвращает *win_global_impl<T>::tss_ptr_
```

<a id="sym-2075825"></a>

## asio::detail::win_iocp_file_service::win_iocp_file_service

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 54 · prototype

```
ASIO_DECL asio::detail::win_iocp_file_service::win_iocp_file_service(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075826"></a>

## asio::detail::win_iocp_file_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 57 · prototype

```
ASIO_DECL void asio::detail::win_iocp_file_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2075827"></a>

## asio::detail::win_iocp_file_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 60 · function

```
void asio::detail::win_iocp_file_service::construct(implementation_type & impl)
```

AST · строки 60–65

```
62 Вызывает handle_service_.construct(impl)
63 Записывает в impl.offset_ значение 0
64 Записывает в impl.is_stream_ значение false
```

<a id="sym-2075828"></a>

## asio::detail::win_iocp_file_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 68 · function

```
void asio::detail::win_iocp_file_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 68–75

```
71 Вызывает handle_service_.move_construct(impl, other_impl)
72 Записывает в impl.offset_ значение other_impl.offset_
73 Записывает в impl.is_stream_ значение other_impl.is_stream_
74 Записывает в other_impl.offset_ значение 0
```

<a id="sym-2075829"></a>

## asio::detail::win_iocp_file_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 78 · function

```
void asio::detail::win_iocp_file_service::move_assign(implementation_type & impl,win_iocp_file_service & other_service,implementation_type & other_impl)
```

AST · строки 78–87

```
82 Вызывает handle_service_.move_assign(impl, other_service.handle_service_, other_impl)
84 Записывает в impl.offset_ значение other_impl.offset_
85 Записывает в impl.is_stream_ значение other_impl.is_stream_
86 Записывает в other_impl.offset_ значение 0
```

<a id="sym-2075830"></a>

## asio::detail::win_iocp_file_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 90 · function

```
void asio::detail::win_iocp_file_service::destroy(implementation_type & impl)
```

Передаёт управление handle_service_.destroy с аргументами impl. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает handle_service_.destroy(impl)
```

<a id="sym-2075831"></a>

## asio::detail::win_iocp_file_service::set_is_stream

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 96 · function

```
void asio::detail::win_iocp_file_service::set_is_stream(implementation_type & impl,bool is_stream)
```

Выполняет присваивание impl.is_stream_ из is_stream. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в impl.is_stream_ значение is_stream
```

<a id="sym-2075832"></a>

## asio::detail::win_iocp_file_service::open

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 102 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_file_service::open(implementation_type & impl,const char * path,file_base::flags open_flags,asio::error_code & ec)
```

Комментарий исходника

```
Open the file using the specified path name.
```

<a id="sym-2075833"></a>

## asio::detail::win_iocp_file_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 107 · function

```
asio::error_code asio::detail::win_iocp_file_service::assign(implementation_type & impl,const native_handle_type & native_handle,asio::error_code & ec)
```

Возвращает результат handle_service_.assign с аргументами impl, native_handle, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–112

```
111 Возвращает handle_service_.assign(impl, native_handle, ec)
```

<a id="sym-2075834"></a>

## asio::detail::win_iocp_file_service::is_open

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 115 · function

```
bool asio::detail::win_iocp_file_service::is_open(const implementation_type & impl) const
```

Возвращает результат handle_service_.is_open с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает handle_service_.is_open(impl)
```

<a id="sym-2075835"></a>

## asio::detail::win_iocp_file_service::close

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 121 · function

```
asio::error_code asio::detail::win_iocp_file_service::close(implementation_type & impl,asio::error_code & ec)
```

Возвращает результат handle_service_.close с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–125

```
124 Возвращает handle_service_.close(impl, ec)
```

<a id="sym-2075836"></a>

## asio::detail::win_iocp_file_service::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 128 · function

```
native_handle_type asio::detail::win_iocp_file_service::native_handle(const implementation_type & impl) const
```

Возвращает результат handle_service_.native_handle с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает handle_service_.native_handle(impl)
```

<a id="sym-2075837"></a>

## asio::detail::win_iocp_file_service::release

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 134 · function

```
native_handle_type asio::detail::win_iocp_file_service::release(implementation_type & impl,asio::error_code & ec)
```

Возвращает результат handle_service_.release с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–138

```
137 Возвращает handle_service_.release(impl, ec)
```

<a id="sym-2075838"></a>

## asio::detail::win_iocp_file_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 141 · function

```
asio::error_code asio::detail::win_iocp_file_service::cancel(implementation_type & impl,asio::error_code & ec)
```

Возвращает результат handle_service_.cancel с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–145

```
144 Возвращает handle_service_.cancel(impl, ec)
```

<a id="sym-2075839"></a>

## asio::detail::win_iocp_file_service::size

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 148 · prototype

```
ASIO_DECL uint64_t asio::detail::win_iocp_file_service::size(const implementation_type & impl,asio::error_code & ec) const
```

Комментарий исходника

```
Get the size of the file.
```

<a id="sym-2075840"></a>

## asio::detail::win_iocp_file_service::resize

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 152 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_file_service::resize(implementation_type & impl,uint64_t n,asio::error_code & ec)
```

Комментарий исходника

```
Alter the size of the file.
```

<a id="sym-2075841"></a>

## asio::detail::win_iocp_file_service::sync_all

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 156 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_file_service::sync_all(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Synchronise the file to disk.
```

<a id="sym-2075842"></a>

## asio::detail::win_iocp_file_service::sync_data

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 160 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_file_service::sync_data(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Synchronise the file data to disk.
```

<a id="sym-2075843"></a>

## asio::detail::win_iocp_file_service::seek

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 164 · prototype

```
ASIO_DECL uint64_t asio::detail::win_iocp_file_service::seek(implementation_type & impl,int64_t offset,file_base::seek_basis whence,asio::error_code & ec)
```

Комментарий исходника

```
Seek to a position in the file.
```

<a id="sym-2075844"></a>

## asio::detail::win_iocp_file_service::write_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 169 · function

```
size_t asio::detail::win_iocp_file_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 169–175

```
172 Объявляет — uint64_t offset = impl.offset_;
173 Обновляет impl.offset_ операцией += с asio::buffer_size(buffers)
174 Возвращает handle_service_.write_some_at(impl, offset, buffers, ec)
```

<a id="sym-2075845"></a>

## asio::detail::win_iocp_file_service::async_write_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 180 · function

```
void asio::detail::win_iocp_file_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 180–187

```
184 Объявляет — uint64_t offset = impl.offset_;
185 Обновляет impl.offset_ операцией += с asio::buffer_size(buffers)
186 Вызывает handle_service_.async_write_some_at(impl, offset, buffers, handler, io_ex)
```

<a id="sym-2075846"></a>

## asio::detail::win_iocp_file_service::write_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 192 · function

```
size_t asio::detail::win_iocp_file_service::write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат handle_service_.write_some_at с аргументами impl, offset, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–196

```
195 Возвращает handle_service_.write_some_at(impl, offset, buffers, ec)
```

<a id="sym-2075847"></a>

## asio::detail::win_iocp_file_service::async_write_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 201 · function

```
void asio::detail::win_iocp_file_service::async_write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление handle_service_.async_write_some_at с аргументами impl, offset, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 201–206

```
205 Вызывает handle_service_.async_write_some_at(impl, offset, buffers, handler, io_ex)
```

<a id="sym-2075848"></a>

## asio::detail::win_iocp_file_service::read_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 210 · function

```
size_t asio::detail::win_iocp_file_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 210–216

```
213 Объявляет — uint64_t offset = impl.offset_;
214 Обновляет impl.offset_ операцией += с asio::buffer_size(buffers)
215 Возвращает handle_service_.read_some_at(impl, offset, buffers, ec)
```

<a id="sym-2075849"></a>

## asio::detail::win_iocp_file_service::async_read_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 222 · function

```
void asio::detail::win_iocp_file_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 222–229

```
226 Объявляет — uint64_t offset = impl.offset_;
227 Обновляет impl.offset_ операцией += с asio::buffer_size(buffers)
228 Вызывает handle_service_.async_read_some_at(impl, offset, buffers, handler, io_ex)
```

<a id="sym-2075850"></a>

## asio::detail::win_iocp_file_service::read_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 233 · function

```
size_t asio::detail::win_iocp_file_service::read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат handle_service_.read_some_at с аргументами impl, offset, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–237

```
236 Возвращает handle_service_.read_some_at(impl, offset, buffers, ec)
```

<a id="sym-2075851"></a>

## asio::detail::win_iocp_file_service::async_read_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_file_service.hpp, строка 243 · function

```
void asio::detail::win_iocp_file_service::async_read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление handle_service_.async_read_some_at с аргументами impl, offset, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 243–248

```
247 Вызывает handle_service_.async_read_some_at(impl, offset, buffers, handler, io_ex)
```

<a id="sym-2075852"></a>

## asio::detail::win_iocp_handle_read_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_read_op.hpp, строка 41 · prototype

```
asio::detail::win_iocp_handle_read_op::ASIO_DEFINE_HANDLER_PTR(win_iocp_handle_read_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075853"></a>

## asio::detail::win_iocp_handle_read_op::win_iocp_handle_read_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_read_op.hpp, строка 43 · function

```
asio::detail::win_iocp_handle_read_op::win_iocp_handle_read_op(const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 43–50

```
45 Инициализирует — : operation(&win_iocp_handle_read_op::do_complete), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
49 Пустое тело функции.
```

<a id="sym-2075854"></a>

## asio::detail::win_iocp_handle_read_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_read_op.hpp, строка 52 · function

```
void asio::detail::win_iocp_handle_read_op::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 52–104

```
56 Объявляет — asio::error_code ec(result_ec);
59 Вызывает ASIO_ASSUME(base != 0)
60 Объявляет — win_iocp_handle_read_op* o(static_cast<win_iocp_handle_read_op*>(base));
61 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
63 Вызывает ASIO_HANDLER_COMPLETION((*o))
66 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
70 Ветка препроцессора — #if defined(ASIO_ENABLE_BUFFER_DEBUGGING)
71   Если (owner)
74     Вызывает buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::validate(o->buffers_)
80 Если (ec.value() == ERROR_HANDLE_EOF)
81   Записывает в ec значение asio::error::eof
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

<a id="sym-2075855"></a>

## asio::detail::win_iocp_handle_service::implementation_type::implementation_type

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 53 · function

```
asio::detail::win_iocp_handle_service::implementation_type::implementation_type()
```

AST · строки 53–59

```
54 Инициализирует — : handle_(INVALID_HANDLE_VALUE), safe_cancellation_thread_id_(0), next_(0), prev_(0)
58 Пустое тело функции.
```

<a id="sym-2075856"></a>

## asio::detail::win_iocp_handle_service::win_iocp_handle_service

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 79 · prototype

```
ASIO_DECL asio::detail::win_iocp_handle_service::win_iocp_handle_service(execution_context & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075857"></a>

## asio::detail::win_iocp_handle_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 82 · prototype

```
ASIO_DECL void asio::detail::win_iocp_handle_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2075858"></a>

## asio::detail::win_iocp_handle_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 85 · prototype

```
ASIO_DECL void asio::detail::win_iocp_handle_service::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new handle implementation.
```

<a id="sym-2075859"></a>

## asio::detail::win_iocp_handle_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 88 · prototype

```
ASIO_DECL void asio::detail::win_iocp_handle_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new handle implementation.
```

<a id="sym-2075860"></a>

## asio::detail::win_iocp_handle_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 92 · prototype

```
ASIO_DECL void asio::detail::win_iocp_handle_service::move_assign(implementation_type & impl,win_iocp_handle_service & other_service,implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another handle implementation.
```

<a id="sym-2075861"></a>

## asio::detail::win_iocp_handle_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 97 · prototype

```
ASIO_DECL void asio::detail::win_iocp_handle_service::destroy(implementation_type & impl)
```

Комментарий исходника

```
Destroy a handle implementation.
```

<a id="sym-2075862"></a>

## asio::detail::win_iocp_handle_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 100 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_handle_service::assign(implementation_type & impl,const native_handle_type & handle,asio::error_code & ec)
```

Комментарий исходника

```
Assign a native handle to a handle implementation.
```

<a id="sym-2075863"></a>

## asio::detail::win_iocp_handle_service::is_open

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 104 · function

```
bool asio::detail::win_iocp_handle_service::is_open(const implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.handle_ и правого операнда INVALID_HANDLE_VALUE.

AST · строки 104–107

```
106 Возвращает impl.handle_ != INVALID_HANDLE_VALUE
```

<a id="sym-2075864"></a>

## asio::detail::win_iocp_handle_service::close

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 110 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_handle_service::close(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Destroy a handle implementation.
```

<a id="sym-2075865"></a>

## asio::detail::win_iocp_handle_service::release

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 114 · prototype

```
ASIO_DECL native_handle_type asio::detail::win_iocp_handle_service::release(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Release ownership of a handle.
```

<a id="sym-2075866"></a>

## asio::detail::win_iocp_handle_service::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 118 · function

```
native_handle_type asio::detail::win_iocp_handle_service::native_handle(const implementation_type & impl) const
```

AST · строки 118–121

```
120 Возвращает impl.handle_
```

<a id="sym-2075867"></a>

## asio::detail::win_iocp_handle_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 124 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_handle_service::cancel(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the handle.
```

<a id="sym-2075868"></a>

## asio::detail::win_iocp_handle_service::write_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 129 · function

```
size_t asio::detail::win_iocp_handle_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат write_some_at с аргументами impl, 0, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–133

```
132 Возвращает write_some_at(impl, 0, buffers, ec)
```

<a id="sym-2075869"></a>

## asio::detail::win_iocp_handle_service::write_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 138 · function

```
size_t asio::detail::win_iocp_handle_service::write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 138–146

```
141 Объявляет — asio::const_buffer buffer = buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::first(buffers);
145 Возвращает do_write(impl, offset, buffer, ec)
```

<a id="sym-2075870"></a>

## asio::detail::win_iocp_handle_service::async_write_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 151 · function

```
void asio::detail::win_iocp_handle_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 151–176

```
155 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
159 Операция — typedef win_iocp_handle_write_op< ConstBufferSequence, Handler, IoExecutor> op;
161 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
163 Объявляет — operation* o = p.p = new (p.v) op(buffers, handler, io_ex);
165 Вызывает ASIO_HANDLER_CREATION((iocp_service_.context(), *p.p, "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "async_write_some"))
169 Если (slot.is_connected())
170   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.handle_, o)
172 Вызывает start_write_op(impl, 0, buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::first(buffers), o)
175 Записывает в p.v значение p.p = 0
```

<a id="sym-2075871"></a>

## asio::detail::win_iocp_handle_service::async_write_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 181 · function

```
void asio::detail::win_iocp_handle_service::async_write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 181–206

```
185 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
189 Операция — typedef win_iocp_handle_write_op< ConstBufferSequence, Handler, IoExecutor> op;
191 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
193 Объявляет — operation* o = p.p = new (p.v) op(buffers, handler, io_ex);
195 Вызывает ASIO_HANDLER_CREATION((iocp_service_.context(), *p.p, "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "async_write_some_at"))
199 Если (slot.is_connected())
200   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.handle_, o)
202 Вызывает start_write_op(impl, offset, buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::first(buffers), o)
205 Записывает в p.v значение p.p = 0
```

<a id="sym-2075872"></a>

## asio::detail::win_iocp_handle_service::read_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 210 · function

```
size_t asio::detail::win_iocp_handle_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат read_some_at с аргументами impl, 0, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–214

```
213 Возвращает read_some_at(impl, 0, buffers, ec)
```

<a id="sym-2075873"></a>

## asio::detail::win_iocp_handle_service::read_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 218 · function

```
size_t asio::detail::win_iocp_handle_service::read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 218–226

```
221 Объявляет — asio::mutable_buffer buffer = buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::first(buffers);
225 Возвращает do_read(impl, offset, buffer, ec)
```

<a id="sym-2075874"></a>

## asio::detail::win_iocp_handle_service::async_read_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 232 · function

```
void asio::detail::win_iocp_handle_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 232–257

```
236 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
240 Операция — typedef win_iocp_handle_read_op< MutableBufferSequence, Handler, IoExecutor> op;
242 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
244 Объявляет — operation* o = p.p = new (p.v) op(buffers, handler, io_ex);
246 Вызывает ASIO_HANDLER_CREATION((iocp_service_.context(), *p.p, "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "async_read_some"))
250 Если (slot.is_connected())
251   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.handle_, o)
253 Вызывает start_read_op(impl, 0, buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::first(buffers), o)
256 Записывает в p.v значение p.p = 0
```

<a id="sym-2075875"></a>

## asio::detail::win_iocp_handle_service::async_read_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 264 · function

```
void asio::detail::win_iocp_handle_service::async_read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 264–289

```
268 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
272 Операция — typedef win_iocp_handle_read_op< MutableBufferSequence, Handler, IoExecutor> op;
274 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
276 Объявляет — operation* o = p.p = new (p.v) op(buffers, handler, io_ex);
278 Вызывает ASIO_HANDLER_CREATION((iocp_service_.context(), *p.p, "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "async_read_some_at"))
282 Если (slot.is_connected())
283   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.handle_, o)
285 Вызывает start_read_op(impl, offset, buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::first(buffers), o)
288 Записывает в p.v значение p.p = 0
```

<a id="sym-2075876"></a>

## asio::detail::win_iocp_handle_service::write_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 293 · prototype

```
size_t asio::detail::win_iocp_handle_service::write_some(implementation_type & impl,const null_buffers & buffers,asio::error_code & ec)
```

Комментарий исходника

```
Prevent the use of the null_buffers type with this service.
```

<a id="sym-2075877"></a>

## asio::detail::win_iocp_handle_service::write_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 295 · prototype

```
size_t asio::detail::win_iocp_handle_service::write_some_at(implementation_type & impl,uint64_t offset,const null_buffers & buffers,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 132](symbols-2076.md#sym-2075868)

<a id="sym-2075878"></a>

## asio::detail::win_iocp_handle_service::async_write_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 298 · prototype

```
void asio::detail::win_iocp_handle_service::async_write_some(implementation_type & impl,const null_buffers & buffers,Handler & handler,const IoExecutor & io_ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075879"></a>

## asio::detail::win_iocp_handle_service::async_write_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 302 · prototype

```
void asio::detail::win_iocp_handle_service::async_write_some_at(implementation_type & impl,uint64_t offset,const null_buffers & buffers,Handler & handler,const IoExecutor & io_ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075880"></a>

## asio::detail::win_iocp_handle_service::read_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 304 · prototype

```
size_t asio::detail::win_iocp_handle_service::read_some(implementation_type & impl,const null_buffers & buffers,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075881"></a>

## asio::detail::win_iocp_handle_service::read_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 306 · prototype

```
size_t asio::detail::win_iocp_handle_service::read_some_at(implementation_type & impl,uint64_t offset,const null_buffers & buffers,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 213](symbols-2076.md#sym-2075872)

<a id="sym-2075882"></a>

## asio::detail::win_iocp_handle_service::async_read_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 309 · prototype

```
void asio::detail::win_iocp_handle_service::async_read_some(implementation_type & impl,const null_buffers & buffers,Handler & handler,const IoExecutor & io_ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075883"></a>

## asio::detail::win_iocp_handle_service::async_read_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 313 · prototype

```
void asio::detail::win_iocp_handle_service::async_read_some_at(implementation_type & impl,uint64_t offset,const null_buffers & buffers,Handler & handler,const IoExecutor & io_ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2075884"></a>

## asio::detail::win_iocp_handle_service::do_write

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 320 · prototype

```
ASIO_DECL size_t asio::detail::win_iocp_handle_service::do_write(implementation_type & impl,uint64_t offset,const asio::const_buffer & buffer,asio::error_code & ec)
```

Комментарий исходника

```
Helper function to perform a synchronous write operation.
```

<a id="sym-2075885"></a>

## asio::detail::win_iocp_handle_service::start_write_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 325 · prototype

```
ASIO_DECL void asio::detail::win_iocp_handle_service::start_write_op(implementation_type & impl,uint64_t offset,const asio::const_buffer & buffer,operation * op)
```

Комментарий исходника

```
Helper function to start a write operation.
```

<a id="sym-2075886"></a>

## asio::detail::win_iocp_handle_service::do_read

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 330 · prototype

```
ASIO_DECL size_t asio::detail::win_iocp_handle_service::do_read(implementation_type & impl,uint64_t offset,const asio::mutable_buffer & buffer,asio::error_code & ec)
```

Комментарий исходника

```
Helper function to perform a synchronous write operation.
```

<a id="sym-2075887"></a>

## asio::detail::win_iocp_handle_service::start_read_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 335 · prototype

```
ASIO_DECL void asio::detail::win_iocp_handle_service::start_read_op(implementation_type & impl,uint64_t offset,const asio::mutable_buffer & buffer,operation * op)
```

Комментарий исходника

```
Helper function to start a read operation.
```

<a id="sym-2075888"></a>

## asio::detail::win_iocp_handle_service::update_cancellation_thread_id

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 340 · prototype

```
ASIO_DECL void asio::detail::win_iocp_handle_service::update_cancellation_thread_id(implementation_type & impl)
```

Комментарий исходника

```
Update the ID of the thread from which cancellation is safe.
```

<a id="sym-2075889"></a>

## asio::detail::win_iocp_handle_service::close_for_destruction

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 344 · prototype

```
ASIO_DECL void asio::detail::win_iocp_handle_service::close_for_destruction(implementation_type & impl)
```

Комментарий исходника

```
Helper function to close a handle when the associated object is being
destroyed.
```

<a id="sym-2075890"></a>

## asio::detail::win_iocp_handle_service::get_nt_set_info

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 353 · prototype

```
ASIO_DECL nt_set_info_fn asio::detail::win_iocp_handle_service::get_nt_set_info()
```

Комментарий исходника

```
Helper function to get the NtSetInformationFile function pointer. If no
NtSetInformationFile pointer has been obtained yet, one is obtained using
GetProcAddress and the pointer is cached. Returns a null pointer if
NtSetInformationFile is not available.
```

<a id="sym-2075891"></a>

## asio::detail::win_iocp_handle_service::interlocked_compare_exchange_pointer

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 359 · prototype

```
ASIO_DECL void * asio::detail::win_iocp_handle_service::interlocked_compare_exchange_pointer(void ** dest,void * exch,void * cmp)
```

Комментарий исходника

```
Helper function to emulate InterlockedCompareExchangePointer functionality
for:
- very old Platform SDKs; and
- platform SDKs where MSVC's /Wp64 option causes spurious warnings.
```

<a id="sym-2075892"></a>

## asio::detail::win_iocp_handle_service::interlocked_exchange_pointer

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 365 · prototype

```
ASIO_DECL void * asio::detail::win_iocp_handle_service::interlocked_exchange_pointer(void ** dest,void * val)
```

Комментарий исходника

```
Helper function to emulate InterlockedExchangePointer functionality for:
- very old Platform SDKs; and
- platform SDKs where MSVC's /Wp64 option causes spurious warnings.
```

<a id="sym-2075893"></a>

## asio::detail::win_iocp_handle_service::iocp_op_cancellation::iocp_op_cancellation

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 371 · function

```
asio::detail::win_iocp_handle_service::iocp_op_cancellation::iocp_op_cancellation(HANDLE h,operation * target)
```

AST · строки 371–376

```
372 Инициализирует — : operation(&iocp_op_cancellation::do_complete), handle_(h), target_(target)
375 Пустое тело функции.
```

<a id="sym-2075894"></a>

## asio::detail::win_iocp_handle_service::iocp_op_cancellation::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 378 · function

```
void asio::detail::win_iocp_handle_service::iocp_op_cancellation::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 378–384

```
382 Объявляет — iocp_op_cancellation* o = static_cast<iocp_op_cancellation*>(base);
383 Вызывает o->target_->complete(owner, result_ec, bytes_transferred)
```

<a id="sym-2075895"></a>

## asio::detail::win_iocp_handle_service::iocp_op_cancellation::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_service.hpp, строка 386 · function

```
void asio::detail::win_iocp_handle_service::iocp_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 386–399

```
388 Ветка препроцессора — #if defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
389   Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
394     Вызывает ::CancelIoEx(handle_, this)
396   Ветка препроцессора — #else // defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
397     Операция — (void)type
```

<a id="sym-2075896"></a>

## asio::detail::win_iocp_handle_write_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_write_op.hpp, строка 41 · prototype

```
asio::detail::win_iocp_handle_write_op::ASIO_DEFINE_HANDLER_PTR(win_iocp_handle_write_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075897"></a>

## asio::detail::win_iocp_handle_write_op::win_iocp_handle_write_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_write_op.hpp, строка 43 · function

```
asio::detail::win_iocp_handle_write_op::win_iocp_handle_write_op(const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 43–50

```
45 Инициализирует — : operation(&win_iocp_handle_write_op::do_complete), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
49 Пустое тело функции.
```

<a id="sym-2075898"></a>

## asio::detail::win_iocp_handle_write_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_handle_write_op.hpp, строка 52 · function

```
void asio::detail::win_iocp_handle_write_op::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 52–99

```
55 Объявляет — asio::error_code ec(result_ec);
58 Вызывает ASIO_ASSUME(base != 0)
59 Объявляет — win_iocp_handle_write_op* o(static_cast<win_iocp_handle_write_op*>(base));
60 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
62 Вызывает ASIO_HANDLER_COMPLETION((*o))
65 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
69 Ветка препроцессора — #if defined(ASIO_ENABLE_BUFFER_DEBUGGING)
70   Если (owner)
73     Вызывает buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::validate(o->buffers_)
78 Вызывает ASIO_ERROR_LOCATION(ec)
86 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
88 Записывает в p.h значение asio::detail::addressof(handler.handler_)
89 Вызывает p.reset()
92 Если (owner)
94   Объявляет — fenced_block b(fenced_block::half);
95   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
96   Вызывает w.complete(handler, handler.handler_)
97   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075899"></a>

## asio::detail::win_iocp_io_context::win_iocp_io_context

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 50 · prototype

```
ASIO_DECL asio::detail::win_iocp_io_context::win_iocp_io_context(asio::execution_context & ctx,int concurrency_hint=-1,bool own_thread=true)
```

Комментарий исходника

```
Constructor. Specifies a concurrency hint that is passed through to the
underlying I/O completion port.
```

<a id="sym-2075900"></a>

## asio::detail::win_iocp_io_context::~win_iocp_io_context

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 54 · prototype

```
ASIO_DECL asio::detail::win_iocp_io_context::~win_iocp_io_context()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2075901"></a>

## asio::detail::win_iocp_io_context::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 57 · prototype

```
ASIO_DECL void asio::detail::win_iocp_io_context::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2075902"></a>

## asio::detail::win_iocp_io_context::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 60 · function

```
void asio::detail::win_iocp_io_context::init_task()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-2075903"></a>

## asio::detail::win_iocp_io_context::register_handle

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 65 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_io_context::register_handle(HANDLE handle,asio::error_code & ec)
```

Комментарий исходника

```
Register a handle with the IO completion port.
```

<a id="sym-2075904"></a>

## asio::detail::win_iocp_io_context::run

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 69 · prototype

```
ASIO_DECL size_t asio::detail::win_iocp_io_context::run(asio::error_code & ec)
```

Комментарий исходника

```
Run the event loop until stopped or no more work.
```

<a id="sym-2075905"></a>

## asio::detail::win_iocp_io_context::run_one

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 72 · prototype

```
ASIO_DECL size_t asio::detail::win_iocp_io_context::run_one(asio::error_code & ec)
```

Комментарий исходника

```
Run until stopped or one operation is performed.
```

<a id="sym-2075906"></a>

## asio::detail::win_iocp_io_context::wait_one

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 75 · prototype

```
ASIO_DECL size_t asio::detail::win_iocp_io_context::wait_one(long usec,asio::error_code & ec)
```

Комментарий исходника

```
Run until timeout, interrupted, or one operation is performed.
```

<a id="sym-2075907"></a>

## asio::detail::win_iocp_io_context::poll

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 78 · prototype

```
ASIO_DECL size_t asio::detail::win_iocp_io_context::poll(asio::error_code & ec)
```

Комментарий исходника

```
Poll for operations without blocking.
```

<a id="sym-2075908"></a>

## asio::detail::win_iocp_io_context::poll_one

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 81 · prototype

```
ASIO_DECL size_t asio::detail::win_iocp_io_context::poll_one(asio::error_code & ec)
```

Комментарий исходника

```
Poll for one operation without blocking.
```

<a id="sym-2075909"></a>

## asio::detail::win_iocp_io_context::stop

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 84 · prototype

```
ASIO_DECL void asio::detail::win_iocp_io_context::stop()
```

Комментарий исходника

```
Stop the event processing loop.
```

<a id="sym-2075910"></a>

## asio::detail::win_iocp_io_context::stopped

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 87 · function

```
bool asio::detail::win_iocp_io_context::stopped() const
```

AST · строки 87–90

```
89 Возвращает ::InterlockedExchangeAdd(&stopped_, 0) != 0
```

<a id="sym-2075911"></a>

## asio::detail::win_iocp_io_context::restart

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 93 · function

```
void asio::detail::win_iocp_io_context::restart()
```

AST · строки 93–96

```
95 Вызывает ::InterlockedExchange(&stopped_, 0)
```

<a id="sym-2075912"></a>

## asio::detail::win_iocp_io_context::work_started

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 99 · function

```
void asio::detail::win_iocp_io_context::work_started()
```

AST · строки 99–102

```
101 Вызывает ::InterlockedIncrement(&outstanding_work_)
```

<a id="sym-2075913"></a>

## asio::detail::win_iocp_io_context::work_finished

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 105 · function

```
void asio::detail::win_iocp_io_context::work_finished()
```

AST · строки 105–109

```
107 Если (::InterlockedDecrement(&outstanding_work_) == 0)
108   Вызывает stop()
```

<a id="sym-2075914"></a>

## asio::detail::win_iocp_io_context::can_dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 112 · prototype

```
ASIO_DECL bool asio::detail::win_iocp_io_context::can_dispatch()
```

Комментарий исходника

```
Return whether a handler can be dispatched immediately.
```

<a id="sym-2075915"></a>

## asio::detail::win_iocp_io_context::capture_current_exception

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 115 · prototype

```
ASIO_DECL void asio::detail::win_iocp_io_context::capture_current_exception()
```

Комментарий исходника

```
Capture the current exception so it can be rethrown from a run function.
```

<a id="sym-2075916"></a>

## asio::detail::win_iocp_io_context::post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 119 · function

```
void asio::detail::win_iocp_io_context::post_immediate_completion(win_iocp_operation * op,bool)
```

AST · строки 119–123

```
121 Вызывает work_started()
122 Вызывает post_deferred_completion(op)
```

<a id="sym-2075917"></a>

## asio::detail::win_iocp_io_context::post_deferred_completion

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 127 · prototype

```
ASIO_DECL void asio::detail::win_iocp_io_context::post_deferred_completion(win_iocp_operation * op)
```

Комментарий исходника

```
Request invocation of the given operation and return immediately. Assumes
that work_started() was previously called for the operation.
```

<a id="sym-2075918"></a>

## asio::detail::win_iocp_io_context::post_deferred_completions

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 131 · prototype

```
ASIO_DECL void asio::detail::win_iocp_io_context::post_deferred_completions(op_queue<win_iocp_operation> & ops)
```

Комментарий исходника

```
Request invocation of the given operation and return immediately. Assumes
that work_started() was previously called for the operations.
```

<a id="sym-2075919"></a>

## asio::detail::win_iocp_io_context::post_private_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 137 · function

```
void asio::detail::win_iocp_io_context::post_private_immediate_completion(win_iocp_operation * op)
```

Передаёт управление post_immediate_completion с аргументами op, false. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает post_immediate_completion(op, false)
```

<a id="sym-2075920"></a>

## asio::detail::win_iocp_io_context::post_private_deferred_completion

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 145 · function

```
void asio::detail::win_iocp_io_context::post_private_deferred_completion(win_iocp_operation * op)
```

Передаёт управление post_deferred_completion с аргументами op. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает post_deferred_completion(op)
```

<a id="sym-2075921"></a>

## asio::detail::win_iocp_io_context::do_dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 152 · function

```
void asio::detail::win_iocp_io_context::do_dispatch(operation * op)
```

Передаёт управление post_immediate_completion с аргументами op, false. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает post_immediate_completion(op, false)
```

<a id="sym-2075922"></a>

## asio::detail::win_iocp_io_context::abandon_operations

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 159 · prototype

```
ASIO_DECL void asio::detail::win_iocp_io_context::abandon_operations(op_queue<operation> & ops)
```

Комментарий исходника

```
Process unfinished operations as part of a shutdown operation. Assumes
that work_started() was previously called for the operations.
```

<a id="sym-2075923"></a>

## asio::detail::win_iocp_io_context::on_pending

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 164 · prototype

```
ASIO_DECL void asio::detail::win_iocp_io_context::on_pending(win_iocp_operation * op)
```

Комментарий исходника

```
Called after starting an overlapped I/O operation that did not complete
immediately. The caller must have already called work_started() prior to
starting the operation.
```

<a id="sym-2075924"></a>

## asio::detail::win_iocp_io_context::on_completion

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 169 · prototype

```
ASIO_DECL void asio::detail::win_iocp_io_context::on_completion(win_iocp_operation * op,DWORD last_error=0,DWORD bytes_transferred=0)
```

Комментарий исходника

```
Called after starting an overlapped I/O operation that completed
immediately. The caller must have already called work_started() prior to
starting the operation.
```

<a id="sym-2075925"></a>

## asio::detail::win_iocp_io_context::on_completion

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 175 · prototype

```
ASIO_DECL void asio::detail::win_iocp_io_context::on_completion(win_iocp_operation * op,const asio::error_code & ec,DWORD bytes_transferred=0)
```

Комментарий исходника

```
Called after starting an overlapped I/O operation that completed
immediately. The caller must have already called work_started() prior to
starting the operation.
```

<a id="sym-2075926"></a>

## asio::detail::win_iocp_io_context::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 180 · prototype

```
void asio::detail::win_iocp_io_context::add_timer_queue(timer_queue<Time_Traits> & timer_queue)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074455)

Комментарий исходника

```
Add a new timer queue to the service.
```

<a id="sym-2075927"></a>

## asio::detail::win_iocp_io_context::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 184 · prototype

```
void asio::detail::win_iocp_io_context::remove_timer_queue(timer_queue<Time_Traits> & timer_queue)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074456)

Комментарий исходника

```
Remove a timer queue from the service.
```

<a id="sym-2075928"></a>

## asio::detail::win_iocp_io_context::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 189 · prototype

```
void asio::detail::win_iocp_io_context::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074457)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-2075929"></a>

## asio::detail::win_iocp_io_context::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 196 · prototype

```
std::size_t asio::detail::win_iocp_io_context::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-2075.md#sym-2074458)

Комментарий исходника

```
Cancel the timer associated with the given token. Returns the number of
handlers that have been posted or dispatched.
```

<a id="sym-2075930"></a>

## asio::detail::win_iocp_io_context::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 202 · prototype

```
void asio::detail::win_iocp_io_context::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074459)

Комментарий исходника

```
Cancel the timer operations associated with the given key.
```

<a id="sym-2075931"></a>

## asio::detail::win_iocp_io_context::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 208 · prototype

```
void asio::detail::win_iocp_io_context::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & to,typename timer_queue<Time_Traits>::per_timer_data & from)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074460)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-2075932"></a>

## asio::detail::win_iocp_io_context::concurrency_hint

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 213 · function

```
int asio::detail::win_iocp_io_context::concurrency_hint() const
```

AST · строки 213–216

```
215 Возвращает concurrency_hint_
```

<a id="sym-2075933"></a>

## asio::detail::win_iocp_io_context::do_one

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 230 · prototype

```
ASIO_DECL size_t asio::detail::win_iocp_io_context::do_one(DWORD msec,win_iocp_thread_info & this_thread,asio::error_code & ec)
```

Комментарий исходника

```
Dequeues at most one operation from the I/O completion port, and then
executes it. Returns the number of operations that were dequeued (i.e.
either 0 or 1).
```

<a id="sym-2075934"></a>

## asio::detail::win_iocp_io_context::get_gqcs_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 234 · prototype

```
ASIO_DECL DWORD asio::detail::win_iocp_io_context::get_gqcs_timeout()
```

Комментарий исходника

```
Helper to calculate the GetQueuedCompletionStatus timeout.
```

<a id="sym-2075935"></a>

## asio::detail::win_iocp_io_context::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 237 · prototype

```
ASIO_DECL void asio::detail::win_iocp_io_context::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-2075936"></a>

## asio::detail::win_iocp_io_context::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 240 · prototype

```
ASIO_DECL void asio::detail::win_iocp_io_context::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-2075937"></a>

## asio::detail::win_iocp_io_context::update_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 243 · prototype

```
ASIO_DECL void asio::detail::win_iocp_io_context::update_timeout()
```

Комментарий исходника

```
Called to recalculate and update the timeout.
```

<a id="sym-2075938"></a>

## asio::detail::win_iocp_io_context::auto_handle::auto_handle

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 252 · function

```
asio::detail::win_iocp_io_context::auto_handle::auto_handle()
```

AST · строки 252–252

```
252 Инициализирует — : handle(0)
252 Пустое тело функции.
```

<a id="sym-2075939"></a>

## asio::detail::win_iocp_io_context::auto_handle::~auto_handle

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_io_context.hpp, строка 253 · function

```
asio::detail::win_iocp_io_context::auto_handle::~auto_handle()
```

AST · строки 253–253

```
253 Если (handle)
253   Вызывает ::CloseHandle(handle)
```

<a id="sym-2075940"></a>

## asio::detail::win_iocp_null_buffers_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_null_buffers_op.hpp, строка 40 · prototype

```
asio::detail::win_iocp_null_buffers_op::ASIO_DEFINE_HANDLER_PTR(win_iocp_null_buffers_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075941"></a>

## asio::detail::win_iocp_null_buffers_op::win_iocp_null_buffers_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_null_buffers_op.hpp, строка 42 · function

```
asio::detail::win_iocp_null_buffers_op::win_iocp_null_buffers_op(socket_ops::weak_cancel_token_type cancel_token,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 42–51

```
44 Инициализирует — : reactor_op(asio::error_code(), &win_iocp_null_buffers_op::do_perform, &win_iocp_null_buffers_op::do_complete), cancel_token_(cancel_token), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
50 Пустое тело функции.
```

<a id="sym-2075942"></a>

## asio::detail::win_iocp_null_buffers_op::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_null_buffers_op.hpp, строка 53 · function

```
status asio::detail::win_iocp_null_buffers_op::do_perform(reactor_op *)
```

AST · строки 53–56

```
55 Возвращает done
```

<a id="sym-2075943"></a>

## asio::detail::win_iocp_null_buffers_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_null_buffers_op.hpp, строка 58 · function

```
void asio::detail::win_iocp_null_buffers_op::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 58–114

```
62 Объявляет — asio::error_code ec(result_ec);
65 Вызывает ASIO_ASSUME(base != 0)
66 Объявляет — win_iocp_null_buffers_op* o(static_cast<win_iocp_null_buffers_op*>(base));
67 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
69 Вызывает ASIO_HANDLER_COMPLETION((*o))
72 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
77 Если (o->ec_)
78   Записывает в ec значение o->ec_
81 Если (ec.value() == ERROR_NETNAME_DELETED)
83   Если (o->cancel_token_.expired())
84     Записывает в ec значение asio::error::operation_aborted
85   Иначе
86     Записывает в ec значение asio::error::connection_reset
88 Иначе
88   Если (ec.value() == ERROR_PORT_UNREACHABLE)
90     Записывает в ec значение asio::error::connection_refused
93 Вызывает ASIO_ERROR_LOCATION(ec)
101 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
103 Записывает в p.h значение asio::detail::addressof(handler.handler_)
104 Вызывает p.reset()
107 Если (owner)
109   Объявляет — fenced_block b(fenced_block::half);
110   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
111   Вызывает w.complete(handler, handler.handler_)
112   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075944"></a>

## asio::detail::win_iocp_operation::complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_operation.hpp, строка 43 · function

```
void asio::detail::win_iocp_operation::complete(void * owner,const asio::error_code & ec,std::size_t bytes_transferred)
```

Передаёт управление func_ с аргументами owner, this, ec, bytes_transferred. Сам вызов записан как отдельная инструкция.

AST · строки 43–47

```
46 Вызывает func_(owner, this, ec, bytes_transferred)
```

<a id="sym-2075945"></a>

## asio::detail::win_iocp_operation::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_operation.hpp, строка 49 · function

```
void asio::detail::win_iocp_operation::destroy()
```

AST · строки 49–52

```
51 Вызывает func_(0, this, asio::error_code(), 0)
```

<a id="sym-2075946"></a>

## asio::detail::win_iocp_operation::reset

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_operation.hpp, строка 54 · function

```
void asio::detail::win_iocp_operation::reset()
```

AST · строки 54–62

```
56 Записывает в Internal значение 0
57 Записывает в InternalHigh значение 0
58 Записывает в Offset значение 0
59 Записывает в OffsetHigh значение 0
60 Записывает в hEvent значение 0
61 Записывает в ready_ значение 0
```

<a id="sym-2075947"></a>

## asio::detail::win_iocp_operation::win_iocp_operation

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_operation.hpp, строка 69 · function

```
asio::detail::win_iocp_operation::win_iocp_operation(func_type func)
```

AST · строки 69–74

```
70 Инициализирует — : next_(0), func_(func)
73 Вызывает reset()
```

<a id="sym-2075948"></a>

## asio::detail::win_iocp_operation::~win_iocp_operation

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_operation.hpp, строка 77 · function

```
asio::detail::win_iocp_operation::~win_iocp_operation()
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-2075949"></a>

## asio::detail::win_iocp_overlapped_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_op.hpp, строка 39 · prototype

```
asio::detail::win_iocp_overlapped_op::ASIO_DEFINE_HANDLER_PTR(win_iocp_overlapped_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075950"></a>

## asio::detail::win_iocp_overlapped_op::win_iocp_overlapped_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_op.hpp, строка 41 · function

```
asio::detail::win_iocp_overlapped_op::win_iocp_overlapped_op(Handler & handler,const IoExecutor & io_ex)
```

AST · строки 41–46

```
42 Инициализирует — : operation(&win_iocp_overlapped_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
45 Пустое тело функции.
```

<a id="sym-2075951"></a>

## asio::detail::win_iocp_overlapped_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_op.hpp, строка 48 · function

```
void asio::detail::win_iocp_overlapped_op::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 48–86

```
51 Объявляет — asio::error_code ec(result_ec);
54 Вызывает ASIO_ASSUME(base != 0)
55 Объявляет — win_iocp_overlapped_op* o(static_cast<win_iocp_overlapped_op*>(base));
56 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
58 Вызывает ASIO_HANDLER_COMPLETION((*o))
61 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
65 Вызывает ASIO_ERROR_LOCATION(ec)
73 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
75 Записывает в p.h значение asio::detail::addressof(handler.handler_)
76 Вызывает p.reset()
79 Если (owner)
81   Объявляет — fenced_block b(fenced_block::half);
82   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
83   Вызывает w.complete(handler, handler.handler_)
84   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075952"></a>

## asio::detail::win_iocp_overlapped_ptr::win_iocp_overlapped_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_ptr.hpp, строка 41 · function

```
asio::detail::win_iocp_overlapped_ptr::win_iocp_overlapped_ptr()
```

AST · строки 41–45

```
42 Инициализирует — : ptr_(0), iocp_service_(0)
44 Пустое тело функции.
```

<a id="sym-2075953"></a>

## asio::detail::win_iocp_overlapped_ptr::win_iocp_overlapped_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_ptr.hpp, строка 49 · function

```
asio::detail::win_iocp_overlapped_ptr::win_iocp_overlapped_ptr(const Executor & ex,Handler && handler)
```

AST · строки 49–55

```
51 Инициализирует — : ptr_(0), iocp_service_(0)
54 Вызывает this->reset(ex, static_cast<Handler&&>(handler))
```

<a id="sym-2075954"></a>

## asio::detail::win_iocp_overlapped_ptr::~win_iocp_overlapped_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_ptr.hpp, строка 58 · function

```
asio::detail::win_iocp_overlapped_ptr::~win_iocp_overlapped_ptr()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает reset()
```

<a id="sym-2075955"></a>

## asio::detail::win_iocp_overlapped_ptr::reset

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_ptr.hpp, строка 64 · function

```
void asio::detail::win_iocp_overlapped_ptr::reset()
```

AST · строки 64–73

```
66 Если (ptr_)
68   Вызывает ptr_->destroy()
69   Записывает в ptr_ значение 0
70   Вызывает iocp_service_->work_finished()
71   Записывает в iocp_service_ значение 0
```

<a id="sym-2075956"></a>

## asio::detail::win_iocp_overlapped_ptr::reset

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_ptr.hpp, строка 78 · function

```
void asio::detail::win_iocp_overlapped_ptr::reset(const Executor & ex,Handler handler)
```

AST · строки 78–95

```
80 Объявляет — win_iocp_io_context* iocp_service = this->get_iocp_service(ex);
82 Операция — typedef win_iocp_overlapped_op<Handler, Executor> op;
83 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
85 Записывает в p.p значение new (p.v) op(handler, ex)
87 Вызывает ASIO_HANDLER_CREATION((ex.context(), *p.p, "iocp_service", iocp_service, 0, "overlapped"))
90 Вызывает iocp_service->work_started()
91 Вызывает reset()
92 Записывает в ptr_ значение p.p
93 Записывает в p.v значение p.p = 0
94 Записывает в iocp_service_ значение iocp_service
```

<a id="sym-2075957"></a>

## asio::detail::win_iocp_overlapped_ptr::get

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_ptr.hpp, строка 98 · function

```
OVERLAPPED * asio::detail::win_iocp_overlapped_ptr::get()
```

AST · строки 98–101

```
100 Возвращает ptr_
```

<a id="sym-2075958"></a>

## asio::detail::win_iocp_overlapped_ptr::get

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_ptr.hpp, строка 104 · function

```
const OVERLAPPED * asio::detail::win_iocp_overlapped_ptr::get() const
```

AST · строки 104–107

```
106 Возвращает ptr_
```

<a id="sym-2075959"></a>

## asio::detail::win_iocp_overlapped_ptr::release

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_ptr.hpp, строка 110 · function

```
OVERLAPPED * asio::detail::win_iocp_overlapped_ptr::release()
```

AST · строки 110–119

```
112 Если (ptr_)
113   Вызывает iocp_service_->on_pending(ptr_)
115 Объявляет — OVERLAPPED* tmp = ptr_;
116 Записывает в ptr_ значение 0
117 Записывает в iocp_service_ значение 0
118 Возвращает tmp
```

<a id="sym-2075960"></a>

## asio::detail::win_iocp_overlapped_ptr::complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_ptr.hpp, строка 122 · function

```
void asio::detail::win_iocp_overlapped_ptr::complete(const asio::error_code & ec,std::size_t bytes_transferred)
```

AST · строки 122–132

```
125 Если (ptr_)
127   Вызывает iocp_service_->on_completion(ptr_, ec, static_cast<DWORD>(bytes_transferred))
129   Записывает в ptr_ значение 0
130   Записывает в iocp_service_ значение 0
```

<a id="sym-2075961"></a>

## asio::detail::win_iocp_overlapped_ptr::get_iocp_service

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_ptr.hpp, строка 136 · function

```
win_iocp_io_context * asio::detail::win_iocp_overlapped_ptr::get_iocp_service(const Executor & ex,enable_if_t<can_query<const Executor &,execution::context_t>::value> * =0)
```

AST · строки 136–143

```
141 Возвращает &use_service<win_iocp_io_context>( asio::query(ex, execution::context))
```

<a id="sym-2075962"></a>

## asio::detail::win_iocp_overlapped_ptr::get_iocp_service

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_ptr.hpp, строка 146 · function

```
win_iocp_io_context * asio::detail::win_iocp_overlapped_ptr::get_iocp_service(const Executor & ex,enable_if_t<!can_query<const Executor &,execution::context_t>::value> * =0)
```

AST · строки 146–152

```
151 Возвращает &use_service<win_iocp_io_context>(ex.context())
```

<a id="sym-2075963"></a>

## asio::detail::win_iocp_overlapped_ptr::get_iocp_service

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_overlapped_ptr.hpp, строка 154 · function

```
win_iocp_io_context * asio::detail::win_iocp_overlapped_ptr::get_iocp_service(const io_context::executor_type & ex)
```

AST · строки 154–158

```
157 Возвращает &asio::query(ex, execution::context).impl_
```

<a id="sym-2075964"></a>

## asio::detail::win_iocp_serial_port_service::win_iocp_serial_port_service

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 45 · prototype

```
ASIO_DECL asio::detail::win_iocp_serial_port_service::win_iocp_serial_port_service(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2075965"></a>

## asio::detail::win_iocp_serial_port_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 48 · prototype

```
ASIO_DECL void asio::detail::win_iocp_serial_port_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2075966"></a>

## asio::detail::win_iocp_serial_port_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 51 · function

```
void asio::detail::win_iocp_serial_port_service::construct(implementation_type & impl)
```

Передаёт управление handle_service_.construct с аргументами impl. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает handle_service_.construct(impl)
```

<a id="sym-2075967"></a>

## asio::detail::win_iocp_serial_port_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 57 · function

```
void asio::detail::win_iocp_serial_port_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Передаёт управление handle_service_.move_construct с аргументами impl, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 57–61

```
60 Вызывает handle_service_.move_construct(impl, other_impl)
```

<a id="sym-2075968"></a>

## asio::detail::win_iocp_serial_port_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 64 · function

```
void asio::detail::win_iocp_serial_port_service::move_assign(implementation_type & impl,win_iocp_serial_port_service & other_service,implementation_type & other_impl)
```

Передаёт управление handle_service_.move_assign с аргументами impl, other_service.handle_service_, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 64–70

```
68 Вызывает handle_service_.move_assign(impl, other_service.handle_service_, other_impl)
```

<a id="sym-2075969"></a>

## asio::detail::win_iocp_serial_port_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 73 · function

```
void asio::detail::win_iocp_serial_port_service::destroy(implementation_type & impl)
```

Передаёт управление handle_service_.destroy с аргументами impl. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает handle_service_.destroy(impl)
```

<a id="sym-2075970"></a>

## asio::detail::win_iocp_serial_port_service::open

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 79 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_serial_port_service::open(implementation_type & impl,const std::string & device,asio::error_code & ec)
```

Комментарий исходника

```
Open the serial port using the specified device name.
```

<a id="sym-2075971"></a>

## asio::detail::win_iocp_serial_port_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 83 · function

```
asio::error_code asio::detail::win_iocp_serial_port_service::assign(implementation_type & impl,const native_handle_type & handle,asio::error_code & ec)
```

Возвращает результат handle_service_.assign с аргументами impl, handle, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–87

```
86 Возвращает handle_service_.assign(impl, handle, ec)
```

<a id="sym-2075972"></a>

## asio::detail::win_iocp_serial_port_service::is_open

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 90 · function

```
bool asio::detail::win_iocp_serial_port_service::is_open(const implementation_type & impl) const
```

Возвращает результат handle_service_.is_open с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает handle_service_.is_open(impl)
```

<a id="sym-2075973"></a>

## asio::detail::win_iocp_serial_port_service::close

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 96 · function

```
asio::error_code asio::detail::win_iocp_serial_port_service::close(implementation_type & impl,asio::error_code & ec)
```

Возвращает результат handle_service_.close с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–100

```
99 Возвращает handle_service_.close(impl, ec)
```

<a id="sym-2075974"></a>

## asio::detail::win_iocp_serial_port_service::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 103 · function

```
native_handle_type asio::detail::win_iocp_serial_port_service::native_handle(implementation_type & impl)
```

Возвращает результат handle_service_.native_handle с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает handle_service_.native_handle(impl)
```

<a id="sym-2075975"></a>

## asio::detail::win_iocp_serial_port_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 109 · function

```
asio::error_code asio::detail::win_iocp_serial_port_service::cancel(implementation_type & impl,asio::error_code & ec)
```

Возвращает результат handle_service_.cancel с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–113

```
112 Возвращает handle_service_.cancel(impl, ec)
```

<a id="sym-2075976"></a>

## asio::detail::win_iocp_serial_port_service::set_option

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 117 · function

```
asio::error_code asio::detail::win_iocp_serial_port_service::set_option(implementation_type & impl,const SettableSerialPortOption & option,asio::error_code & ec)
```

Возвращает результат do_set_option с аргументами impl, &win_iocp_serial_port_service::store_option<SettableSerialPortOption>, &option, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–123

```
120 Возвращает do_set_option(impl, &win_iocp_serial_port_service::store_option<SettableSerialPortOption>, &option, ec)
```

<a id="sym-2075977"></a>

## asio::detail::win_iocp_serial_port_service::get_option

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 127 · function

```
asio::error_code asio::detail::win_iocp_serial_port_service::get_option(const implementation_type & impl,GettableSerialPortOption & option,asio::error_code & ec) const
```

Возвращает результат do_get_option с аргументами impl, &win_iocp_serial_port_service::load_option<GettableSerialPortOption>, &option, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–133

```
130 Возвращает do_get_option(impl, &win_iocp_serial_port_service::load_option<GettableSerialPortOption>, &option, ec)
```

<a id="sym-2075978"></a>

## asio::detail::win_iocp_serial_port_service::send_break

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 136 · function

```
asio::error_code asio::detail::win_iocp_serial_port_service::send_break(implementation_type &,asio::error_code & ec)
```

AST · строки 136–142

```
139 Записывает в ec значение asio::error::operation_not_supported
140 Вызывает ASIO_ERROR_LOCATION(ec)
141 Возвращает ec
```

<a id="sym-2075979"></a>

## asio::detail::win_iocp_serial_port_service::write_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 146 · function

```
size_t asio::detail::win_iocp_serial_port_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат handle_service_.write_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–150

```
149 Возвращает handle_service_.write_some(impl, buffers, ec)
```

<a id="sym-2075980"></a>

## asio::detail::win_iocp_serial_port_service::async_write_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 155 · function

```
void asio::detail::win_iocp_serial_port_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление handle_service_.async_write_some с аргументами impl, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 155–160

```
159 Вызывает handle_service_.async_write_some(impl, buffers, handler, io_ex)
```

<a id="sym-2075981"></a>

## asio::detail::win_iocp_serial_port_service::read_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 164 · function

```
size_t asio::detail::win_iocp_serial_port_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат handle_service_.read_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–168

```
167 Возвращает handle_service_.read_some(impl, buffers, ec)
```

<a id="sym-2075982"></a>

## asio::detail::win_iocp_serial_port_service::async_read_some

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 174 · function

```
void asio::detail::win_iocp_serial_port_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление handle_service_.async_read_some с аргументами impl, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 174–179

```
178 Вызывает handle_service_.async_read_some(impl, buffers, handler, io_ex)
```

<a id="sym-2075983"></a>

## asio::detail::win_iocp_serial_port_service::store_option

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 188 · function

```
asio::error_code asio::detail::win_iocp_serial_port_service::store_option(const void * option,::DCB & storage,asio::error_code & ec)
```

AST · строки 188–193

```
191 Вызывает static_cast<const SettableSerialPortOption*>(option)->store(storage, ec)
192 Возвращает ec
```

<a id="sym-2075984"></a>

## asio::detail::win_iocp_serial_port_service::do_set_option

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 196 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_serial_port_service::do_set_option(implementation_type & impl,store_function_type store,const void * option,asio::error_code & ec)
```

Комментарий исходника

```
Helper function to set a serial port option.
```

<a id="sym-2075985"></a>

## asio::detail::win_iocp_serial_port_service::load_option

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 206 · function

```
asio::error_code asio::detail::win_iocp_serial_port_service::load_option(void * option,const::DCB & storage,asio::error_code & ec)
```

AST · строки 206–211

```
209 Вызывает static_cast<GettableSerialPortOption*>(option)->load(storage, ec)
210 Возвращает ec
```

<a id="sym-2075986"></a>

## asio::detail::win_iocp_serial_port_service::do_get_option

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_serial_port_service.hpp, строка 214 · prototype

```
ASIO_DECL asio::error_code asio::detail::win_iocp_serial_port_service::do_get_option(const implementation_type & impl,load_function_type load,void * option,asio::error_code & ec) const
```

Комментарий исходника

```
Helper function to get a serial port option.
```

<a id="sym-2075987"></a>

## asio::detail::win_iocp_socket_accept_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 42 · prototype

```
asio::detail::win_iocp_socket_accept_op::ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_accept_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075988"></a>

## asio::detail::win_iocp_socket_accept_op::win_iocp_socket_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 44 · function

```
asio::detail::win_iocp_socket_accept_op::win_iocp_socket_accept_op(win_iocp_socket_service_base & socket_service,socket_type socket,Socket & peer,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,bool enable_connection_aborted,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 44–60

```
48 Инициализирует — : operation(&win_iocp_socket_accept_op::do_complete), socket_service_(socket_service), socket_(socket), peer_(peer), protocol_(protocol), peer_endpoint_(peer_endpoint), enable_connection_aborted_(enable_connection_aborted), proxy_op_(0), cancel_requested_(0), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
59 Пустое тело функции.
```

<a id="sym-2075989"></a>

## asio::detail::win_iocp_socket_accept_op::new_socket

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 62 · function

```
socket_holder & asio::detail::win_iocp_socket_accept_op::new_socket()
```

Границы Ctags · строки 62–65

```
64 Возвращает new_socket_
```

<a id="sym-2075990"></a>

## asio::detail::win_iocp_socket_accept_op::output_buffer

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 67 · function

```
void * asio::detail::win_iocp_socket_accept_op::output_buffer()
```

AST · строки 67–70

```
69 Возвращает output_buffer_
```

<a id="sym-2075991"></a>

## asio::detail::win_iocp_socket_accept_op::address_length

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 72 · function

```
DWORD asio::detail::win_iocp_socket_accept_op::address_length()
```

AST · строки 72–75

```
74 Возвращает sizeof(sockaddr_storage_type) + 16
```

<a id="sym-2075992"></a>

## asio::detail::win_iocp_socket_accept_op::enable_cancellation

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 77 · function

```
void asio::detail::win_iocp_socket_accept_op::enable_cancellation(long * cancel_requested,operation * proxy_op)
```

AST · строки 77–81

```
79 Записывает в cancel_requested_ значение cancel_requested
80 Записывает в proxy_op_ значение proxy_op
```

<a id="sym-2075993"></a>

## asio::detail::win_iocp_socket_accept_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 83 · function

```
void asio::detail::win_iocp_socket_accept_op::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t)
```

AST с фрагментами · строки 83–164

```
87 Объявляет — asio::error_code ec(result_ec);
90 Вызывает ASIO_ASSUME(base != 0)
91 Объявляет — win_iocp_socket_accept_op* o(static_cast<win_iocp_socket_accept_op*>(base));
92 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
94 Если (owner)
96   Объявляет — typename Protocol::endpoint peer_endpoint;
97   Объявляет — std::size_t addr_len = peer_endpoint.capacity();
98   Вызывает socket_ops::complete_iocp_accept(o->socket_, o->output_buffer(), o->address_length(), peer_endpoint.data(), &addr_len, o->new_socket_.get(), ec)
105   Если (ec == asio::error::connection_aborted && !o->enable_connection_aborted_)
108     Вызывает o->reset()
109     Если (o->proxy_op_)
110       Вызывает o->proxy_op_->reset()
111     Вызывает o->socket_service_.restart_accept_op(o->socket_, o->new_socket_, o->protocol_.family(), o->protocol_.type(), o->protocol_.protocol(), o->output_buffer(), o->address_length(), o->cancel_requested_, o->proxy_op_ ? o->proxy_op_ : o)
116     Записывает в p.v значение p.p = 0
117     Завершает вызов без значения
122   Если (!ec)
124     Вызывает o->peer_.assign(o->protocol_, typename Socket::native_handle_type( o->new_socket_.get(), peer_endpoint), ec)
127     Если (!ec)
128       Вызывает o->new_socket_.release()
132   Если (o->peer_endpoint_)
133     Записывает в *o->peer_endpoint_ значение peer_endpoint
136 Вызывает ASIO_HANDLER_COMPLETION((*o))
139 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
143 Вызывает ASIO_ERROR_LOCATION(ec)
151 Объявляет — detail::binder1<Handler, asio::error_code> handler(o->handler_, ec);
153 Записывает в p.h значение asio::detail::addressof(handler.handler_)
154 Вызывает p.reset()
157 Если (owner)
159   Объявляет — fenced_block b(fenced_block::half);
160   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
161   Вызывает w.complete(handler, handler.handler_)
162   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2075994"></a>

## asio::detail::win_iocp_socket_move_accept_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 186 · prototype

```
asio::detail::win_iocp_socket_move_accept_op::ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_move_accept_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2075995"></a>

## asio::detail::win_iocp_socket_move_accept_op::win_iocp_socket_move_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 188 · function

```
asio::detail::win_iocp_socket_move_accept_op::win_iocp_socket_move_accept_op(win_iocp_socket_service_base & socket_service,socket_type socket,const Protocol & protocol,const PeerIoExecutor & peer_io_ex,typename Protocol::endpoint * peer_endpoint,bool enable_connection_aborted,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 188–205

```
193 Инициализирует — : operation(&win_iocp_socket_move_accept_op::do_complete), socket_service_(socket_service), socket_(socket), peer_(peer_io_ex), protocol_(protocol), peer_endpoint_(peer_endpoint), enable_connection_aborted_(enable_connection_aborted), cancel_requested_(0), proxy_op_(0), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
204 Пустое тело функции.
```

<a id="sym-2075996"></a>

## asio::detail::win_iocp_socket_move_accept_op::new_socket

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 207 · function

```
socket_holder & asio::detail::win_iocp_socket_move_accept_op::new_socket()
```

Границы Ctags · строки 207–210

```
209 Возвращает new_socket_
```

<a id="sym-2075997"></a>

## asio::detail::win_iocp_socket_move_accept_op::output_buffer

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 212 · function

```
void * asio::detail::win_iocp_socket_move_accept_op::output_buffer()
```

AST · строки 212–215

```
214 Возвращает output_buffer_
```

<a id="sym-2075998"></a>

## asio::detail::win_iocp_socket_move_accept_op::address_length

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 217 · function

```
DWORD asio::detail::win_iocp_socket_move_accept_op::address_length()
```

AST · строки 217–220

```
219 Возвращает sizeof(sockaddr_storage_type) + 16
```

<a id="sym-2075999"></a>

## asio::detail::win_iocp_socket_move_accept_op::enable_cancellation

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 222 · function

```
void asio::detail::win_iocp_socket_move_accept_op::enable_cancellation(long * cancel_requested,operation * proxy_op)
```

AST · строки 222–226

```
224 Записывает в cancel_requested_ значение cancel_requested
225 Записывает в proxy_op_ значение proxy_op
```

<a id="sym-2076000"></a>

## asio::detail::win_iocp_socket_move_accept_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/win_iocp_socket_accept_op.hpp, строка 228 · function

```
void asio::detail::win_iocp_socket_move_accept_op::do_complete(void * owner,operation * base,const asio::error_code & result_ec,std::size_t)
```

AST с фрагментами · строки 228–312

```
232 Объявляет — asio::error_code ec(result_ec);
235 Вызывает ASIO_ASSUME(base != 0)
236 Объявляет — win_iocp_socket_move_accept_op* o( static_cast<win_iocp_socket_move_accept_op*>(base));
238 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
240 Если (owner)
242   Объявляет — typename Protocol::endpoint peer_endpoint;
243   Объявляет — std::size_t addr_len = peer_endpoint.capacity();
244   Вызывает socket_ops::complete_iocp_accept(o->socket_, o->output_buffer(), o->address_length(), peer_endpoint.data(), &addr_len, o->new_socket_.get(), ec)
251   Если (ec == asio::error::connection_aborted && !o->enable_connection_aborted_)
254     Вызывает o->reset()
255     Если (o->proxy_op_)
256       Вызывает o->proxy_op_->reset()
257     Вызывает o->socket_service_.restart_accept_op(o->socket_, o->new_socket_, o->protocol_.family(), o->protocol_.type(), o->protocol_.protocol(), o->output_buffer(), o->address_length(), o->cancel_requested_, o->proxy_op_ ? o->proxy_op_ : o)
262     Записывает в p.v значение p.p = 0
263     Завершает вызов без значения
268   Если (!ec)
270     Вызывает o->peer_.assign(o->protocol_, typename Protocol::socket::native_handle_type( o->new_socket_.get(), peer_endpoint), ec)
273     Если (!ec)
274       Вызывает o->new_socket_.release()
278   Если (o->peer_endpoint_)
279     Записывает в *o->peer_endpoint_ значение peer_endpoint
282 Вызывает ASIO_HANDLER_COMPLETION((*o))
285 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
289 Вызывает ASIO_ERROR_LOCATION(ec)
297 Объявляет — detail::move_binder2<Handler, asio::error_code, peer_socket_type> handler(0, static_cast<Handler&&>(o->handler_), ec, static_cast<peer_socket_type&&>(o->peer_));
301 Записывает в p.h значение asio::detail::addressof(handler.handler_)
302 Вызывает p.reset()
305 Если (owner)
307   Объявляет — fenced_block b(fenced_block::half);
308   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
309   Вызывает w.complete(handler, handler.handler_)
310   Операция — ASIO_HANDLER_INVOCATION_END
```

